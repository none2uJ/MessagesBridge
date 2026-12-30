# MessagesBridge

A native Windows window (Rust, tao + wry) that shows the Messages screen on top of a separately installed Python Bluetooth transport service.

Needs: Microsoft Edge WebView2 (part of Windows 11) and internet for setup. MessagesSetup.exe (setup.nsi) installs Messages
and the Python Bluetooth transport component (assets/install-bridge.ps1). Messages.exe (open.nsi) re-downloads deleted transport files before opening.
MessagesBridge.exe is the 0.17.17 build with only its embedded screen replaced (patch_exe.py).
Keep WebView2Loader.dll next to MessagesBridge.exe.

## Files
- src/main.rs          window, tray/pop-up hand-off, starting the Bluetooth transport service
- assets/screen.html   the Messages screen
- assets/adapter.js    connects the screen to the transport service's local API
- src/patch.rs         integrates the screen with the installed transport files (rustc --test with BRIDGE=checkout)
- src/win.rs           account name and picture, registry, restarting the old bridge
- build.rs             joins screen and adapter, adds the icon and manifest

## Behaviour
The sign in screen (assets/setup.js) shows on the first launch, before any messages load. After that it returns only when
the iPhone is disconnected; View Chats then shows saved chats, with sending and calling off until it reconnects.
Closing the window (red button, Alt+F4) also quits the Bluetooth transport service. Yellow minimizes and keeps it running.

## Build
On Windows with the GNU toolchain, or on Linux with mingw-w64 and the x86_64-pc-windows-gnu target:

    cargo build --release

The exe and WebView2Loader.dll end up under target/x86_64-pc-windows-gnu/release
(the dll is in the build/webview2-com-sys-*/out/x64 folder).
On Windows, set WINDRES=windres.
