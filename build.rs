use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    // the page iPhone Bridge serves: the Messages screen followed by the adapter
    let screen = fs::read_to_string("assets/screen.html").unwrap();
    let adapter = fs::read_to_string("assets/adapter.js").unwrap();
    let setup = fs::read_to_string("assets/setup.js").unwrap();
    fs::write(out.join("messages.html"), format!("{screen}\n<!-- messages-ui -->\n<script>\n{setup}</script>\n<script>\n{adapter}</script>\n")).unwrap();

    // exe icon
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let rc = out.join("app.rc");
    fs::write(&rc, format!("1 ICON \"{root}/assets/messages.ico\"\n1 24 \"{root}/assets/app.manifest\"\n")).unwrap();
    let res = out.join("app.res.o");
    let windres = env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".into());
    assert!(Command::new(windres).arg(&rc).arg("-o").arg(&res).status().unwrap().success());
    println!("cargo:rustc-link-arg-bins={}", res.display());
}
