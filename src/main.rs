//! Messages: a native Windows client for the Bluetooth transport service.
//! The Python service runs in the background and provides the local messaging API.
#![windows_subsystem = "windows"]

mod patch;
mod win;

use std::{
    env, fs,
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::WindowExtWindows,
    window::{ResizeDirection, WindowBuilder},
};
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Dwm::DwmSetWindowAttribute,
    UI::{Shell::SetCurrentProcessExplicitAppUserModelID, WindowsAndMessaging as wm},
};
use wry::{WebContext, WebViewBuilder};

const ICON: &[u8] = include_bytes!("../assets/messages.png");
const DING: &[u8] = include_bytes!("../assets/ding.wav");
const PAGE: &str = include_str!(concat!(env!("OUT_DIR"), "/messages.html"));
const ORIGIN: &str = "http://127.0.0.1:8791/";

/// Each startup step, kept in MessagesBridge-start.log in the user's folder.
fn note(step: &str) {
    use std::io::Write;
    let Some(home) = env::var_os("USERPROFILE") else { return };
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(PathBuf::from(home).join("MessagesBridge-start.log")) {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let _ = writeln!(f, "{secs} {step}");
    }
}

fn alert(text: &str) {
    unsafe {
        wm::MessageBoxW(std::ptr::null_mut(), win::wide(text).as_ptr(), win::wide("Messages").as_ptr(), wm::MB_ICONERROR);
    }
}

/// The Python runtime registered by the Bluetooth transport installer.
fn pythonw() -> Result<PathBuf, String> {
    // The transport service registers this command for sms: links: "pythonw.exe" "launch.pyw" "%1"
    let linked = win::user_registry(r"Software\Classes\iPhoneBridge.url\shell\open\command", "")
        .and_then(|c| c.split('"').nth(1).map(PathBuf::from));
    let installed = ["3.14", "3.13"].iter().filter_map(|v| {
        win::user_registry(&format!(r"Software\Python\PythonCore\{v}\InstallPath"), "WindowedExecutablePath").map(PathBuf::from)
    });
    linked
        .into_iter()
        .chain(installed)
        .find(|p| p.is_file())
        .ok_or_else(|| "Python was not found. Run the Bluetooth component installer again.".into())
}

fn running() -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], 8791));
    TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_ok()
}

/// Integrate this build's screen with the local Bluetooth service and route its pop-ups to this exe.
/// Stops the service cleanly, letting a text that is being sent finish.
fn stop_bridge(app: &Path) {
    use std::io::{Read, Write};
    let addr = SocketAddr::from(([127, 0, 0, 1], 8791));
    let token = fs::read_to_string(app.join("data/token.txt")).unwrap_or_default();
    if let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) {
        // long enough for a text that is still being sent
        let _ = s.set_read_timeout(Some(Duration::from_secs(20)));
        let ask = format!(
            "POST /api/quit HTTP/1.1\r\nHost: 127.0.0.1:8791\r\nX-Bridge-Token: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            token.trim()
        );
        if s.write_all(ask.as_bytes()).is_ok() {
            let _ = s.read(&mut [0; 512]);
        }
        let began = Instant::now();
        while running() && began.elapsed() < Duration::from_secs(4) {
            thread::sleep(Duration::from_millis(200));
        }
    }
    win::stop_listener(8791); // does nothing if it has already gone
    note("Bluetooth transport service stopped");
}

/// The transport installer leaves shortcuts that would open or auto-start the service.
fn remove_shortcuts() {
    let var = |name: &str| env::var_os(name).map(PathBuf::from);
    let menu = var("APPDATA").map(|d| d.join(r"Microsoft\Windows\Start Menu\Programs"));
    let folders = [
        menu.as_ref().map(|d| d.join("Startup")),
        menu,
        var("USERPROFILE").map(|d| d.join("Desktop")),
        var("OneDrive").map(|d| d.join("Desktop")),
    ];
    for folder in folders.into_iter().flatten() {
        let _ = fs::remove_file(folder.join("iPhone Bridge.lnk"));
    }
}

fn set_up(app: &Path) -> Result<(), String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.to_str().ok_or("The exe's folder has a name Windows cannot pass on. Move it.")?;
    let read = |name: &str| fs::read_to_string(app.join(name)).map_err(|e| format!("{name}: {e}"));
    let (launcher, server, index) = (read("launch.pyw")?, read("server.py")?, read("static/index.html")?);
    let new = patch::apply(&launcher, &server, &index, PAGE, exe)?;
    let popups = read("toast.py")?;
    let new_popups = patch::toast(&popups)?;
    let code_changed = new.launcher != launcher || new.server != server || new_popups != popups;
    for (name, old, text) in [
        ("launch.pyw", &launcher, &new.launcher),
        ("server.py", &server, &new.server),
        ("static/index.html", &index, &new.index),
    ] {
        if old != text {
            fs::write(app.join(name), text).map_err(|e| format!("{name}: {e}"))?;
        }
    }
    let _ = fs::remove_file(app.join("messages_window.py")); // the earlier Python window
    let _ = fs::remove_file(app.join("static/classic.html")); // the old screen cannot be opened
    if new_popups != popups {
        fs::write(app.join("toast.py"), &new_popups).map_err(|e| format!("toast.py: {e}"))?;
    }
    fs::write(app.join("static/ding.wav"), DING).map_err(|e| format!("ding.wav: {e}"))?;
    fs::write(app.join("static/messages.png"), ICON).map_err(|e| format!("messages.png: {e}"))?;
    remove_shortcuts();
    if code_changed {
        win::stop_listener(8791); // restarted below with the new files
    }
    Ok(())
}

/// Name and picture of the Windows (Microsoft) account, as a line of JavaScript.
fn account() -> String {
    format!(
        "window.ME={{n:\"{}\",p:\"{}\"}};",
        win::base64(win::display_name().as_bytes()),
        win::base64(&win::picture().unwrap_or_default())
    )
}

/// An older build's window would otherwise just be brought forward, so it is closed once.
fn replace_older(handle: &Path) -> bool {
    let note = handle.with_file_name("messages-version.txt");
    let changed = fs::read_to_string(&note).map_or(true, |v| v != env!("CARGO_PKG_VERSION"));
    let _ = fs::write(note, env!("CARGO_PKG_VERSION"));
    changed
}

/// Make sure the Bluetooth transport service is running and return the address of our page.
fn start_bridge(app: &Path) -> Result<String, String> {
    if !app.join("launch.pyw").is_file() {
        return Err("The Bluetooth transport component is not installed. Run the setup installer to repair it.".into());
    }
    set_up(app)?;
    if !running() {
        Command::new(pythonw()?)
            .arg(app.join("launch.pyw"))
            .arg("--background")
            .current_dir(app)
            .spawn()
            .map_err(|e| format!("The Bluetooth transport service did not start: {e}"))?;
        let began = Instant::now();
        while !running() {
            if began.elapsed() > Duration::from_secs(30) {
                return Err("The Bluetooth transport service did not start. See app\\data\\bridge.log.".into());
            }
            thread::sleep(Duration::from_millis(300));
        }
    }
    thread::sleep(Duration::from_millis(400)); // the access key is written just after the port opens
    let token = fs::read_to_string(app.join("data/token.txt")).map_err(|e| format!("No access key: {e}"))?;
    Ok(format!("{ORIGIN}#t={}", token.trim()))
}

/// If a window is already open, bring it forward (or close it, to reopen on a clicked number).
fn already_open(handle: &Path, reopen: bool) -> bool {
    let Some(h) = fs::read_to_string(handle).ok().and_then(|s| s.trim().parse::<isize>().ok()) else {
        return false;
    };
    let h = h as HWND;
    let mut title = [0u16; 32];
    unsafe {
        if wm::IsWindow(h) == 0 {
            return false;
        }
        let n = wm::GetWindowTextW(h, title.as_mut_ptr(), title.len() as i32);
        if String::from_utf16_lossy(&title[..n as usize]) != "Messages" {
            return false;
        }
        if wm::IsWindowVisible(h) == 0 {
            // it is closing and stopping the bridge: let it finish before starting a new one
            let began = Instant::now();
            while wm::IsWindow(h) != 0 && began.elapsed() < Duration::from_secs(25) {
                thread::sleep(Duration::from_millis(200));
            }
            return false;
        }
        if reopen {
            let _ = fs::write(handle.with_file_name("messages-reopen.txt"), "");
            wm::PostMessageW(h, wm::WM_CLOSE, 0, 0);
            return false;
        }
        if wm::IsIconic(h) != 0 {
            wm::ShowWindow(h, wm::SW_RESTORE);
        }
        wm::SetForegroundWindow(h);
    }
    true
}

/// `--background` (at sign-in) starts the Bluetooth transport service with no window; `--stop` (uninstall) ends it.
fn run() -> Result<(), String> {
    unsafe { SetCurrentProcessExplicitAppUserModelID(win::wide("Messages.iPhoneBridge").as_ptr()) };
    let home = env::var_os("USERPROFILE").ok_or("USERPROFILE is not set")?;
    let app = PathBuf::from(home).join("iPhoneBridge").join("app");
    match env::args().nth(1).as_deref() {
        Some("--stop") => {
            stop_bridge(&app);
            return Ok(());
        }
        Some("--background") => {
            // nobody asked for a window, so a problem only goes to the log
            if let Err(problem) = start_bridge(&app) {
                note(&format!("background start failed: {problem}"));
            }
            return Ok(());
        }
        _ => {}
    }
    let handle = app.join("data").join("messages-window.txt");
    // the tray icon and pop-ups pass the address to open; only our own server is accepted
    let asked = env::args().nth(1).filter(|a| a.starts_with(ORIGIN));
    let reopen = replace_older(&handle) || asked.as_deref().is_some_and(|a| a.contains("&to="));
    if already_open(&handle, reopen) {
        note("a Messages window is already open, brought it forward");
        return Ok(());
    }
    note("starting the Bluetooth transport service");
    let fresh = start_bridge(&app)?;
    note("bridge ready, making the window");
    let url = asked.unwrap_or(fresh);

    let events = EventLoopBuilder::<String>::with_user_event().build();
    let window = WindowBuilder::new()
        .with_title("Messages")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(820.0, 612.0))
        .with_min_inner_size(LogicalSize::new(640.0, 480.0))
        .build(&events)
        .map_err(|e| e.to_string())?;
    let hwnd = window.hwnd() as HWND;
    unsafe {
        let round: i32 = 2;
        DwmSetWindowAttribute(hwnd, 33, (&round as *const i32).cast(), 4);
        // the icon built into the exe
        let module = own_module();
        for (size, px) in [(0usize, 16), (1usize, 48)] {
            let icon = wm::LoadImageW(module, 1 as *const u16, wm::IMAGE_ICON, px, px, 0);
            wm::SendMessageW(hwnd, wm::WM_SETICON, size, icon as isize);
        }
    }
    let _ = fs::write(&handle, (hwnd as isize).to_string());

    let proxy = events.create_proxy();
    let mut context = WebContext::new(Some(app.join("data").join("messages-rust")));
    let view = WebViewBuilder::new_with_web_context(&mut context)
        .with_initialization_script(&account())
        .with_url(&url)
        .with_background_color((253, 253, 253, 255))
        .with_navigation_handler(|to| to.starts_with(ORIGIN))
        .with_ipc_handler(move |message| {
            let _ = proxy.send_event(message.body().clone());
        })
        .build(&window)
        .map_err(|e| format!("The web view did not start (is Microsoft Edge WebView2 installed?): {e}"))?;

    note("window open");
    let _ = fs::remove_file(handle.with_file_name("messages-reopen.txt"));
    let mut view = Some(view);
    // a page that has not started by then is loaded again, at most twice
    let (mut ready, mut retries, mut deadline) = (false, 0, Instant::now() + Duration::from_secs(8));
    events.run(move |event, _, flow| {
        if !ready && retries < 2 && Instant::now() >= deadline {
            retries += 1;
            deadline = Instant::now() + Duration::from_secs(8);
            note("the page did not start, loading it again");
            if let Some(v) = &view {
                // the query makes this a real load, not a jump within the same address
                let _ = v.load_url(&url.replacen("/#", &format!("/?again={retries}#"), 1));
            }
        }
        *flow = if ready || retries >= 2 { ControlFlow::Wait } else { ControlFlow::WaitUntil(deadline) };
        match event {
            Event::UserEvent(what) if what == "ready" => ready = true,
            Event::UserEvent(what) if what == "drag" => {
                let _ = window.drag_window();
            }
            Event::UserEvent(what) if what == "size" => {
                let _ = window.drag_resize_window(ResizeDirection::SouthEast);
            }
            Event::UserEvent(what) if what == "bt" => {
                let _ = Command::new("explorer").arg("ms-settings:bluetooth").spawn();
            }
            Event::UserEvent(what) if what == "setup" || what == "main" => {
                // the setup screen has its own size, shrunk if the monitor is too small
                let (w, h) = if what == "setup" { (816.0, 792.0) } else { (820.0, 612.0) };
                window.set_maximized(false);
                if let Some(m) = window.current_monitor() {
                    let scale = m.scale_factor();
                    let area = m.size().to_logical::<f64>(scale);
                    let k = f64::min(1.0, (area.height - 60.0) / h);
                    window.set_inner_size(LogicalSize::new(w * k, h * k));
                    let at = m.position().to_logical::<f64>(scale);
                    window.set_outer_position(tao::dpi::LogicalPosition::new(at.x + (area.width - w * k) / 2.0, at.y + (area.height - 48.0 - h * k) / 2.0));
                }
            }
            Event::UserEvent(what) if what == "min" => window.set_minimized(true),
            Event::UserEvent(what) if what == "max" => window.set_maximized(!window.is_maximized()),
            Event::UserEvent(ref what) if what == "close" => *flow = ControlFlow::Exit,
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *flow = ControlFlow::Exit,
            _ => {}
        }
        // The Bluetooth transport service keeps running, so texts and calls still pop up
        if *flow == ControlFlow::Exit {
            window.set_visible(false);
            // close the web view properly, or the next window can come up blank
            view.take();
        }
    });
}

/// Handle of this exe, for loading its own resources.
fn own_module() -> *mut core::ffi::c_void {
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut core::ffi::c_void;
    }
    unsafe { GetModuleHandleW(std::ptr::null()) }
}

/// A native fault skips the panic hook, so it is written to the log here.
unsafe extern "system" fn crashed(info: *const Info) -> i32 {
    let r = &*(*info).record;
    let offset = (r.address as usize).wrapping_sub(own_module() as usize);
    note(&format!("native crash: code {:#010x}, address {:p}, exe offset {offset:#x}", r.code, r.address));
    0 // let Windows carry on reporting it
}
#[repr(C)]
struct Record { code: u32, flags: u32, next: *const u8, address: *const u8 }
#[repr(C)]
struct Info { record: *const Record, context: *const u8 }
extern "system" {
    fn SetUnhandledExceptionFilter(f: unsafe extern "system" fn(*const Info) -> i32) -> *const u8;
}

fn main() {
    unsafe { SetUnhandledExceptionFilter(crashed) };
    note(concat!("launched, version ", env!("CARGO_PKG_VERSION")));
    // the release build would otherwise vanish without a word
    std::panic::set_hook(Box::new(|p| {
        note(&format!("crashed: {p}"));
        alert(&format!("Messages stopped: {p}"));
    }));
    if let Err(problem) = run() {
        note(&format!("error: {problem}"));
        alert(&problem);
    }
}
