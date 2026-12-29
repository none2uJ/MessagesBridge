//! The edits that put our screen into an installed iPhone Bridge. Text in, text out, so it can be tested anywhere.

const MARK: &str = "messages-ui";

pub struct Files {
    pub launcher: String,
    pub server: String,
    pub index: String,
    /// Their original page, only when it still has to be saved.
    pub classic: Option<String>,
}

fn changed(what: &str) -> String {
    format!("iPhone Bridge has changed ({what} not found). Nothing was changed.")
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
        fail("Quit iPhone Bridge from the icon by the clock and start it again.")
        return
    ctypes.windll.user32.AllowSetForegroundWindow(-1)
    subprocess.Popen(["{exe}", f"http://127.0.0.1:{{PORT}}/#t={{token}}{{extra}}"])


def open_all_controls():
    exe = next((b for b in BROWSERS if os.path.exists(b)), None)
    url = f"http://127.0.0.1:{{PORT}}/classic#t={{TOKEN_FILE.read_text(encoding='utf-8').strip()}}"
    if exe:
        subprocess.Popen([exe, f"--app={{url}}", f"--user-data-dir={{HERE / 'data' / 'window-profile'}}"])


"#
    )
}

fn strip_skin(page: &str) -> String {
    match page.find("<style id=\"ourskin\">") {
        Some(start) => match page[start..].find("</style>") {
            Some(end) => format!("{}{}", &page[..start], &page[start + end + "</style>".len()..]),
            None => page.to_string(),
        },
        None => page.to_string(),
    }
}

pub fn apply(launcher: &str, server: &str, index: &str, screen: &str, exe: &str) -> Result<Files, String> {
    let classic = (!index.contains(MARK)).then(|| strip_skin(index));

    // replace from our earlier block (or their original function) up to the next function
    let start = launcher
        .find("# messages-ui")
        .or_else(|| launcher.find("def open_window(extra=\"\"):"))
        .ok_or_else(|| changed("window code"))?;
    let end = start + launcher[start..].find("def already_running").ok_or_else(|| changed("window code"))?;
    let mut launcher = format!("{}{}{}", &launcher[..start], window_code(exe), &launcher[end..]);
    if !launcher.contains("lambda: open_all_controls()") {
        launcher = once(
            &launcher,
            "pystray.MenuItem(\"Quit\"",
            "pystray.MenuItem(\"Calls, settings and file drop\", lambda: open_all_controls()),\n        pystray.MenuItem(\"Quit\"",
            "tray menu",
        )?;
    }

    // closing our window asks the bridge to quit the same way its own Quit menu item does
    if !launcher.contains("server.quit_hook") {
        launcher = once(
            &launcher,
            "server.open_window_hook = open_window",
            "server.open_window_hook = open_window\n    server.quit_hook = lambda: (stop.set(), icon.stop())",
            "window hook",
        )?;
    }

    let mut server = server.to_string();
    if !server.contains(MARK) {
        server = once(
            &server,
            "async def photo(request):",
            "# messages-ui\nasync def classic(request):\n    return web.FileResponse(HERE / \"static\" / \"classic.html\")\n\n\nasync def photo(request):",
            "photo handler",
        )?;
        server = once(&server, "web.get(\"/\", index),", "web.get(\"/\", index), web.get(\"/classic\", classic),", "routes")?;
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

    Ok(Files { launcher, server, index: screen.to_string(), classic })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(name: &str) -> String {
        let root = std::env::var("BRIDGE").expect("set BRIDGE to an iPhone Bridge checkout");
        std::fs::read_to_string(format!("{root}/app/{name}")).unwrap()
    }

    #[test]
    fn patches_once_and_stays_put() {
        let screen = "<!-- messages-ui -->";
        let page = read("static/index.html").replace("</head>", "<style id=\"ourskin\">x{}</style></head>");
        let exe = r"C:\Users\a b\Messages\MessagesBridge.exe";
        let a = apply(&read("launch.pyw"), &read("server.py"), &page, screen, exe).unwrap();
        assert!(a.classic.as_ref().is_some_and(|c| !c.contains("ourskin") && c.contains("b-drop")));
        let b = apply(&a.launcher, &a.server, &a.index, screen, exe).unwrap();
        assert!(b.classic.is_none());
        assert_eq!((&a.launcher, &a.server), (&b.launcher, &b.server));
        let c = apply(&a.launcher, &a.server, &a.index, screen, r"D:\new\MessagesBridge.exe").unwrap();
        assert!(c.launcher.contains(r"D:\\new\\MessagesBridge.exe") && !c.launcher.contains("a b"));
        assert_eq!(c.launcher.matches("def open_window").count(), 1);
        assert_eq!(c.launcher.matches("lambda: open_all_controls()").count(), 1);
        assert_eq!(c.launcher.matches("server.quit_hook").count(), 1);
        assert_eq!(c.server.matches("def api_quit").count(), 1);
        if let Ok(out) = std::env::var("OUT") {
            std::fs::write(format!("{out}/launch.pyw"), &c.launcher).unwrap();
            std::fs::write(format!("{out}/server.py"), &c.server).unwrap();
        }
    }
}
