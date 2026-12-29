//! The Windows calls: the account's name and picture, registry values and the old bridge process.

use std::{fs, ptr::null_mut};

use windows_sys::Win32::{
    Foundation::{CloseHandle, LocalFree, HANDLE},
    NetworkManagement::{
        IpHelper::{GetExtendedTcpTable, MIB_TCPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER},
        NetManagement::{NetApiBufferFree, NetUserGetInfo, USER_INFO_2},
    },
    Security::{Authorization::ConvertSidToStringSidW, GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER},
    System::{
        Registry::{RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ},
        Threading::{
            GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW, TerminateProcess,
            WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        },
        WindowsProgramming::GetUserNameW,
    },
};

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// # Safety
/// `p` is null or points to a zero terminated string.
unsafe fn text(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let len = (0..).take_while(|&i| *p.add(i) != 0).count();
    String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
}

fn registry(root: HKEY, key: &str, value: &str) -> Option<String> {
    let (key, value) = (wide(key), wide(value));
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let code = unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ, // also accepts expandable strings, expanded
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    let found = (code == 0).then(|| unsafe { text(buf.as_ptr()) })?;
    (!found.is_empty()).then_some(found)
}

pub fn user_registry(key: &str, value: &str) -> Option<String> {
    registry(HKEY_CURRENT_USER, key, value)
}

/// The signed in user's security identifier, as text.
fn sid() -> Option<String> {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let mut buf = [0u64; 32]; // aligned room for TOKEN_USER and its SID
        let mut used = 0;
        let ok = GetTokenInformation(token, TokenUser, buf.as_mut_ptr().cast(), std::mem::size_of_val(&buf) as u32, &mut used);
        CloseHandle(token);
        if ok == 0 {
            return None;
        }
        let user = &*buf.as_ptr().cast::<TOKEN_USER>();
        let mut out = null_mut();
        if ConvertSidToStringSidW(user.User.Sid, &mut out) == 0 {
            return None;
        }
        let sid = text(out);
        LocalFree(out.cast());
        Some(sid)
    }
}

fn user_name() -> String {
    let mut buf = [0u16; 257];
    let mut len = buf.len() as u32;
    if unsafe { GetUserNameW(buf.as_mut_ptr(), &mut len) } == 0 {
        return String::new();
    }
    unsafe { text(buf.as_ptr()) }
}

/// The name Windows shows for the account. For a Microsoft account this is the person's name.
pub fn display_name() -> String {
    let user = user_name();
    let mut info: *mut u8 = null_mut();
    let mut name = String::new();
    unsafe {
        if NetUserGetInfo(std::ptr::null(), wide(&user).as_ptr(), 2, &mut info) == 0 && !info.is_null() {
            name = text((*info.cast::<USER_INFO_2>()).usri2_full_name);
            NetApiBufferFree(info.cast());
        }
    }
    if name.is_empty() {
        let logon = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Authentication\LogonUI";
        if registry(HKEY_LOCAL_MACHINE, logon, "LastLoggedOnUserSID") == sid() {
            name = registry(HKEY_LOCAL_MACHINE, logon, "LastLoggedOnDisplayName").unwrap_or_default();
        }
    }
    if name.is_empty() {
        user
    } else {
        name
    }
}

/// The account picture's file contents, or Windows' default picture.
pub fn picture() -> Option<Vec<u8>> {
    let key = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users\{}", sid()?);
    [448, 240, 208, 1080, 192, 96]
        .iter()
        .filter_map(|size| registry(HKEY_LOCAL_MACHINE, &key, &format!("Image{size}")))
        .find_map(|path| fs::read(path).ok())
        .or_else(|| {
            let data = std::env::var("ProgramData").ok()?;
            fs::read(format!(r"{data}\Microsoft\User Account Pictures\user-192.png")).ok()
        })
}

/// Stop the Python process listening on the port, so it restarts with the new files.
pub fn stop_listener(port: u16) {
    let mut size = 0u32;
    let mut table: Vec<u32> = Vec::new();
    let mut code = 1;
    for _ in 0..3 {
        let buf = if table.is_empty() { null_mut() } else { table.as_mut_ptr().cast() };
        code = unsafe { GetExtendedTcpTable(buf, &mut size, 0, 2 /* IPv4 */, TCP_TABLE_OWNER_PID_LISTENER, 0) };
        if code == 0 && !table.is_empty() {
            break;
        }
        table = vec![0; (size as usize).div_ceil(4) + 1];
    }
    if code != 0 || table.is_empty() {
        return;
    }
    let pids: Vec<u32> = unsafe {
        let head = table.as_ptr().cast::<MIB_TCPTABLE_OWNER_PID>();
        let rows = std::ptr::addr_of!((*head).table).cast::<windows_sys::Win32::NetworkManagement::IpHelper::MIB_TCPROW_OWNER_PID>();
        (0..(*head).dwNumEntries as usize)
            .map(|i| &*rows.add(i))
            .filter(|row| u16::from_be(row.dwLocalPort as u16) == port)
            .map(|row| row.dwOwningPid)
            .collect()
    };
    for pid in pids {
        unsafe {
            // 0x00100000 is SYNCHRONIZE, needed to wait for it to go
            let process = OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION | 0x0010_0000, 0, pid);
            if process.is_null() {
                continue;
            }
            let mut path = [0u16; 1024];
            let mut len = path.len() as u32;
            if QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len) != 0 {
                let path = text(path.as_ptr()).to_lowercase();
                if path.ends_with("\\pythonw.exe") || path.ends_with("\\python.exe") {
                    TerminateProcess(process, 0);
                    WaitForSingleObject(process, 5000);
                }
            }
            CloseHandle(process);
        }
    }
}

pub fn base64(data: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { SET[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}
