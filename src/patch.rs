//! The edits that integrate our screen with the installed Bluetooth transport service. Text in, text out, so it can be tested anywhere.

const MARK: &str = "messages-ui";

pub struct Files {
    pub launcher: String,
    pub server: String,
    pub index: String,
}

fn changed(what: &str) -> String {
    format!("The Bluetooth transport component has changed ({what} not found). Nothing was changed.")
}

fn once(text: &str, old: &str, new: &str, what: &str) -> Result<String, String> {
    if !text.contains(old) {
        return Err(changed(what));
    }
    Ok(text.replacen(old, new, 1))
}

/// The window functions of launch.pyw, pointing straight at this exe.
fn window_code(exe: &str) -> String {
    let exe = exe.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        r#"# messages-ui: the window is the native app
def open_window(extra=""):
    try:
        token = TOKEN_FILE.read_text(encoding="utf-8").strip()
    except OSError:
        fail("Messages could not reconnect. Restart your PC and try again.")
        return
    ctypes.windll.user32.AllowSetForegroundWindow(-1)
    subprocess.Popen(["{exe}", f"http://127.0.0.1:{{PORT}}/#t={{token}}{{extra}}"])


"#
    )
}

/// No icon by the clock: the bridge only waits to be told to stop.
fn hide_tray(mut launcher: String) -> Result<String, String> {
    if let Some(start) = launcher.find("    icon = pystray.Icon(") {
        let end = start + launcher[start..].find("    if \"--background\"").ok_or_else(|| changed("tray icon"))?;
        launcher.replace_range(start..end, "");
        launcher = once(&launcher, "    icon.run()\n", "    stop.wait()\n", "tray loop")?;
    }
    Ok(launcher.replace("(stop.set(), icon.stop())", "stop.set()"))
}

/// Takes the old screen's address out of a server we patched earlier.
fn drop_classic(server: &str) -> String {
    server
        .replace("async def classic(request):\n    return web.FileResponse(HERE / \"static\" / \"classic.html\")\n\n\n", "")
        .replace(" web.get(\"/classic\", classic),", "")
}

/// Pop-ups and Windows settings say Messages. Folders and registry keys keep their names.
pub fn rename(text: &str) -> String {
    let mut text = text.to_string();
    for (old, new) in [
        ("toast.show(\"iPhone Bridge\"", "toast.show(\"Messages\""),
        ("\"DisplayName\", 0, winreg.REG_SZ, \"iPhone Bridge\"", "\"DisplayName\", 0, winreg.REG_SZ, \"Messages\""),
        ("\"ApplicationName\": \"iPhone Bridge\"", "\"ApplicationName\": \"Messages\""),
        ("\"URL:iPhone Bridge\"", "\"URL:Messages\""),
        ("MessageBoxW(0, text, \"iPhone Bridge\"", "MessageBoxW(0, text, \"Messages\""),
        ("fail(\"iPhone Bridge could not start.", "fail(\"Messages could not start."),
    ] {
        text = text.replace(old, new);
    }
    text
}

pub fn apply(launcher: &str, server: &str, _index: &str, screen: &str, exe: &str) -> Result<Files, String> {
    let launcher = launcher.replace("\r\n", "\n");
    let server = server.replace("\r\n", "\n");

    // replace from our earlier block (or their original function) up to the next function
    let start = launcher
        .find("# messages-ui")
        .or_else(|| launcher.find("def open_window(extra=\"\"):"))
        .ok_or_else(|| changed("window code"))?;
    let end = start + launcher[start..].find("def already_running").ok_or_else(|| changed("window code"))?;
    let mut launcher = format!("{}{}{}", &launcher[..start], window_code(exe), &launcher[end..]);
    // closing our window asks the bridge to quit the same way its own Quit menu item does
    if !launcher.contains("server.quit_hook") {
        launcher = once(
            &launcher,
            "server.open_window_hook = open_window",
            "server.open_window_hook = open_window\n    server.quit_hook = lambda: stop.set()",
            "window hook",
        )?;
    }

    launcher = rename(&hide_tray(launcher)?);

    let mut server = drop_classic(&server);
    if !server.contains(MARK) {
        server = once(&server, "async def photo(request):", "# messages-ui\nasync def photo(request):", "photo handler")?;
    }

    if !server.contains("api_quit") {
        server = once(
            &server,
            "async def photo(request):",
            "quit_hook = None\n\n\n@guard\nasync def api_quit(request):\n    async with bt_lock:  # a text being sent finishes first\n        pass\n    if quit_hook:\n        LOOP.call_later(0.2, quit_hook)\n    return {\"ok\": quit_hook is not None}\n\n\nasync def photo(request):",
            "photo handler",
        )?;
        server = once(&server, "web.get(\"/\", index),", "web.get(\"/\", index), web.post(\"/api/quit\", api_quit),", "routes")?;
    }

    let server = pictures(late_texts(rename(&server))?)?;

    Ok(Files { launcher, server, index: screen.to_string() })
}

/// New texts pop up however late the iPhone hands them over (up to a day), oldest first.
fn late_texts(mut server: String) -> Result<String, String> {
    if !server.contains("# messages-ding") {
        server = once(&server, "for m in new:\n", "for m in sorted(new, key=lambda m: m[\"ts\"]):  # messages-ding\n", "inbox loop")?;
        server = once(
            &server,
            "and poll[\"last\"] and time.time() - m[\"ts\"] < 600:",
            // at start-up only unread texts, and never on a first ever sync
            "and time.time() - m[\"ts\"] < 86400 and ((poll[\"last\"] and time.time() - m[\"ts\"] < 600) or (known and not m.get(\"read\"))):",
            "notification rule",
        )?;
    }
    Ok(server)
}

const PHOTO_FOR: &str = r#"# messages-photo
def photo_for(number):
    """The contact's picture as synced from the iPhone, or None."""
    try:
        key = phone.norm(number)
        for c in json.loads(phone.CONTACTS_FILE.read_text(encoding="utf-8")):
            if c.get("photo") and any(phone.norm(p["number"]) == key for p in c["phones"]):
                f = phone.PHOTOS / f"{c['photo']}.jpg"
                if f.exists():
                    return str(f)
    except (OSError, ValueError, KeyError, TypeError):
        pass
    return None


def notify_text(number, body):
    try:
        toast.show(name_for(number), body[:300], buttons=[("Open", "open:" + number)],
                   reply_arg="reply:" + number, on_action=toast_action, picture=photo_for(number))
    except Exception as e:
        print("notification failed:", repr(e))


"#;

/// Pop-ups name the sender, show the text and carry the contact's picture.
fn pictures(mut server: String) -> Result<String, String> {
    if !server.contains("# messages-photo") {
        let start = server.find("def notify_text(").ok_or_else(|| changed("text pop-up"))?;
        let end = start + server[start..].find("def notify_call(").ok_or_else(|| changed("call pop-up"))?;
        server.replace_range(start..end, PHOTO_FOR);
        server = once(&server, "on_action=toast_action, group=\"call\")", "on_action=toast_action, group=\"call\", picture=photo_for(number))", "call picture")?;
    }
    Ok(server)
}

const LOGO: &str = r#"# messages-photo: the contact's picture in a circle, else the Messages icon
FALLBACK = Path(__file__).parent / "static" / "messages.png"


def _logo(picture):
    crop = ' hint-crop="circle"' if picture else ""
    return f'<image placement="appLogoOverride"{crop} src={quoteattr(str(picture or FALLBACK))}/>'


def _show("#;

fn toast_pictures(mut text: String) -> Result<String, String> {
    if !text.contains("# messages-photo") {
        for (old, new) in [
            ("group=\"msg\"):\n    args = (title, body, buttons, reply_arg, on_action, group)", "group=\"msg\", picture=None):\n    args = (title, body, buttons, reply_arg, on_action, group, picture)"),
            ("def _show(title, body=\"\", buttons=(), reply_arg=None, on_action=None, group=\"msg\"):", "def _show(title, body=\"\", buttons=(), reply_arg=None, on_action=None, group=\"msg\", picture=None):"),
            ("<text>{escape(body)}</text></binding>", "<text>{escape(body)}</text>{_logo(picture)}</binding>"),
            ("str(appicon.path(\"png\"))", "str(Path(__file__).parent / \"static\" / \"messages.png\")"),
            ("def _show(", LOGO),
        ] {
            text = once(&text, old, new, "pop-up picture")?;
        }
    }
    Ok(text)
}

const QUEUE: &str = r#"# messages-ding: one pop-up at a time, each with the Messages sound
_queue = queue.Queue()


def _worker():
    while True:
        args = _queue.get()
        try:
            _show(*args)
            winsound.PlaySound(str(Path(__file__).parent / "static" / "ding.wav"),
                               winsound.SND_FILENAME | winsound.SND_ASYNC | winsound.SND_NODEFAULT)
        except Exception as e:
            print("notification failed:", repr(e))
        time.sleep(6)       # let this banner leave before the next one


threading.Thread(target=_worker, daemon=True).start()


def show(title, body="", buttons=(), reply_arg=None, on_action=None, group="msg"):
    args = (title, body, buttons, reply_arg, on_action, group)
    if group == "call":     # a call cannot wait, and keeps the Windows sound
        _show(*args)
    else:
        _queue.put(args)


def _show("#;

/// The edits to toast.py.
pub fn toast(text: &str) -> Result<String, String> {
    let mut text = rename(&text.replace("\r\n", "\n"));
    if !text.contains("# messages-ding") {
        text = once(&text, "import appicon\n", "import appicon\nimport queue\nimport threading\nimport time\nimport winsound\n", "pop-up imports")?;
        text = once(&text, "def show(", QUEUE, "pop-up function")?;
        text = once(
            &text,
            "+ (f\"<actions>{actions}</actions>\"",
            "+ (\"\" if group == \"call\" else '<audio silent=\"true\"/>')\n           + (f\"<actions>{actions}</actions>\"",
            "pop-up sound",
        )?;
    }
    toast_pictures(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(name: &str) -> String {
        let root = std::env::var("BRIDGE").expect("set BRIDGE to a Bluetooth transport source checkout");
        std::fs::read_to_string(format!("{root}/app/{name}")).unwrap()
    }

    #[test]
    fn patches_once_and_stays_put() {
        let screen = "<!-- messages-ui -->";
        let page = read("static/index.html");
        let exe = r"C:\Users\a b\Messages\MessagesBridge.exe";
        let a = apply(&read("launch.pyw"), &read("server.py"), &page, screen, exe).unwrap();
        assert!(!a.launcher.contains("pystray.Icon(") && !a.launcher.contains("icon.run()") && a.launcher.contains("stop.wait()"));
        assert!(!a.server.contains("/classic") && !a.launcher.contains("open_all_controls"));
        let b = apply(&a.launcher, &a.server, &a.index, screen, exe).unwrap();
        assert_eq!((&a.launcher, &a.server), (&b.launcher, &b.server));
        let c = apply(&a.launcher, &a.server, &a.index, screen, r"D:\new\MessagesBridge.exe").unwrap();
        assert!(c.launcher.contains(r"D:\\new\\MessagesBridge.exe") && !c.launcher.contains("a b"));
        assert_eq!(c.launcher.matches("def open_window").count(), 1);
        assert_eq!(c.launcher.matches("server.quit_hook").count(), 1);
        assert_eq!(c.server.matches("def api_quit").count(), 1);
        let t = toast(&read("toast.py")).unwrap();
        assert_eq!(t, toast(&t).unwrap());
        assert!(c.server.contains("< 86400"));
        if let Ok(out) = std::env::var("OUT") {
            std::fs::write(format!("{out}/launch.pyw"), &c.launcher).unwrap();
            std::fs::write(format!("{out}/server.py"), &c.server).unwrap();
            std::fs::write(format!("{out}/toast.py"), &t).unwrap();
        }
    }
}
