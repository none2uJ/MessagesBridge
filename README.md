# MessagesBridge

**Your iPhone's texts, in a native Windows desktop window.**

MessagesBridge is an independent project created by **none2uJ**, with Claude used as an AI development assistant during parts of development. It is a Windows desktop front end for [iPhone Bridge](https://github.com/geographerj/iphone-bridge). It wraps the Messages interface in a native Rust window using [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) and uses iPhone Bridge for the underlying Bluetooth communication with an iPhone.

> **Important:** MessagesBridge is not Apple's official Messages app and does not provide full iMessage or iCloud synchronization. It is an independent Windows client built on the Bluetooth services made available by iOS and the upstream iPhone Bridge project. See [What it does not support](#what-it-does-not-support) before installing.

## Screenshots

The following frames are taken from the project's product showcase video. Names, avatars, and message text visible in the demo are sample content.

| Setup | Messages window |
| --- | --- |
| ![MessagesBridge setup](docs/images/setup.jpg) | ![MessagesBridge inbox](docs/images/main-window.jpg) |

| Conversation and reply | Contact details |
| --- | --- |
| ![Conversation view](docs/images/keyboard-reply.jpg) | ![Contact details](docs/images/contact-details.jpg) |

## Highlights

- **Native Windows window** — a frameless desktop window with custom window controls, resizing, minimize/maximize behavior, and the Messages app icon.
- **iPhone setup flow** — a guided first-run screen for pairing the phone and enabling the required Bluetooth sharing options.
- **Inbox and conversations** — view conversations, switch between chats, and search the available message/contact data.
- **Compose and reply** — start a conversation, select a contact, and send a text from the PC while the iPhone is connected.
- **Contact information** — open a contact's details and use the available call/contact actions.
- **Emoji picker** — search and insert emoji from the message composer.
- **Offline reading** — when the iPhone disconnects, the setup/reconnect screen can offer access to chats already saved by iPhone Bridge. Sending and calling remain unavailable while disconnected.
- **Desktop integration** — native window events are passed to the Rust host, while the local bridge provides message updates and call actions.

The underlying iPhone Bridge project supplies the Bluetooth features. Its capabilities and limits are not the same as Apple's private iMessage service.

## How it works

MessagesBridge is made of three parts:

1. **MessagesBridge (Rust)** creates the Windows window with [tao](https://github.com/tauri-apps/tao) and hosts the page using [wry](https://github.com/tauri-apps/wry) and Microsoft WebView2.
2. **The Messages front end** is embedded from `assets/screen.html`, `assets/setup.js`, and `assets/adapter.js`. The build script joins these files into the page loaded by the app.
3. **iPhone Bridge (Python)** handles the Bluetooth connection and the local API. MessagesBridge starts it in the background and connects to its loopback endpoint at `127.0.0.1:8791` using a per-run access token.

The installer downloads a pinned revision of iPhone Bridge rather than an arbitrary moving branch. The pinned revision is recorded in `assets/install-bridge.ps1`.

## Requirements

- Windows 11 (the project is built around Windows desktop APIs).
- An iPhone with Bluetooth enabled.
- Bluetooth hardware and a working Bluetooth driver on the PC.
- Microsoft Edge WebView2 Runtime. It is included with many Windows installations; install the [Evergreen WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if it is missing.
- Internet access during initial setup so the installer can download the pinned iPhone Bridge source and install its Python dependencies.
- Python 3.13 or 3.14. The setup script looks for these versions and can install Python 3.13 through `winget` when neither is registered for the current Windows user.

## Installation and first connection

### Source files and installer

The complete v0.18.2 source tree is unpacked directly into this repository. You can browse `src/`, `assets/`, `Cargo.toml`, `Cargo.lock`, and the packaging scripts on GitHub; **you do not need to download or extract the ZIP to build from source**. `MessagesBridge-source-v0_18_2.zip` remains in the repository as an optional original archive snapshot, and its original README is preserved at [`docs/SOURCE-ARCHIVE-README.md`](docs/SOURCE-ARCHIVE-README.md).

This repository contains the installer definitions and source code, but it does **not** currently contain a ready-to-run `MessagesSetup.exe` release. Build the binaries and package them as described below, or check the repository's Releases page for a compiled release when one is published.

The intended installer/package outputs are:

- `MessagesSetup.exe` — installs MessagesBridge and sets up iPhone Bridge for the current Windows user.
- `Messages.exe` — a small launcher/repair helper that checks the bridge installation before opening the native window.
- `MessagesBridge.exe` — the Rust/WebView2 desktop host.
- `WebView2Loader.dll` — keep this beside `MessagesBridge.exe`.

### Pair your iPhone

1. Install and open MessagesBridge.
2. Pair the iPhone with the PC in **Windows Settings → Bluetooth & devices**.
3. On the iPhone, open **Settings → Bluetooth**, tap the information button next to the paired PC, and enable the options for sharing notifications and syncing contacts/messages when those options are offered by your iOS version.
4. Keep the iPhone nearby and Bluetooth enabled, then return to MessagesBridge and complete the sign-in/connect step.
5. Open Messages and select a conversation to view or reply.

**Close Microsoft Phone Link's iPhone connection while using MessagesBridge.** The iPhone's Bluetooth Message Access connection may be occupied by another client, preventing MessagesBridge/iPhone Bridge from connecting at the same time.

## Building from source

Run these commands from the repository root. The source files are already present in the main branch; there is no separate extraction step. The Cargo project is configured for the `x86_64-pc-windows-gnu` target. You need:

- Rust and Cargo (`rustup` is recommended).
- The `x86_64-pc-windows-gnu` Rust target.
- MinGW-w64, including `x86_64-w64-mingw32-gcc` and `x86_64-w64-mingw32-windres`.
- Microsoft WebView2 support supplied by the `wry`/WebView2 dependencies at build/runtime.

From the extracted source directory:

```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --release
```

The repository's `.cargo/config.toml` selects `x86_64-pc-windows-gnu` and its MinGW linker. The build script invokes `windres`; if your resource compiler is not found automatically, set `WINDRES` to its executable path before building.

The Cargo build creates the native host at `target/x86_64-pc-windows-gnu/release/MessagesBridge.exe`. The WebView2 loader DLL is produced under Cargo's `build/webview2-com-sys-*/out/x64` directory; copy `WebView2Loader.dll` beside `MessagesBridge.exe` when assembling the app. **Creating the complete installer is a separate packaging step.** `setup.nsi` expects `dist/MessagesBridge.exe`, `dist/Messages.exe`, and `dist/WebView2Loader.dll`, and requires the NSIS compiler (`makensis`). `open.nsi` builds the `dist/Messages.exe` launcher/repair helper. After placing the two executables and the WebView2 loader in `dist/`, run `makensis setup.nsi` to create `MessagesSetup.exe`. `patch_exe.py` is an alternate executable-patching path and expects an original executable and matching `original-source` files; those inputs are not included in the source archive by themselves.

## What it does not support

MessagesBridge inherits the capabilities of the Bluetooth-based iPhone Bridge layer. It is **not** a full iMessage implementation.

- Group conversations are not supported by the upstream Bluetooth message path.
- Image and other message attachments are not transferred as message attachments.
- Messages sent directly from the iPhone are not necessarily reflected in the PC conversation history by the Bluetooth service.
- This is not a complete import of the iPhone's historical message database. The upstream bridge documents that the phone initially exposes only a limited set of recent incoming messages; the app then maintains its own local history as it runs.
- Bluetooth carries no genuine iMessage read receipts. The UI's **Read** label means the other person has written back since the sent message; it should not be treated as Apple's actual read-receipt state.
- Sending and calling require the iPhone to be connected. Offline mode is for viewing conversations already saved locally.

For a fuller description of the transport-level limitations, see the [iPhone Bridge documentation](https://github.com/geographerj/iphone-bridge).

## Privacy and local data

- The Messages screen talks to iPhone Bridge through a local endpoint bound to `127.0.0.1`, not a public network interface.
- The app reads a per-run access token from the bridge's data folder and sends it with local API requests.
- iPhone Bridge stores contacts, messages, settings, and logs under `%USERPROFILE%\\iPhoneBridge\\app\\data`. The upstream project documents that this data is stored **unencrypted**. Anyone with access to that Windows account's files may be able to read it.
- Initial setup requires internet access to fetch the pinned upstream source and install Python packages. This should not be confused with the local Bluetooth message transport.
- The upstream bridge has an optional file-drop feature that can open a temporary HTTP endpoint on the local network when enabled. Review the [upstream privacy notes](https://github.com/geographerj/iphone-bridge) before using that feature.
- Do not publish logs, database files, screenshots, or support bundles containing real message contents or contact details.

## Troubleshooting

| Problem | What to check |
| --- | --- |
| The window does not open | Confirm WebView2 Runtime is installed. Check `%USERPROFILE%\\MessagesBridge-start.log`. |
| Setup or repair fails | Check `%USERPROFILE%\\MessagesSetup.log`, internet access, `winget`, and Python 3.13/3.14 availability. |
| iPhone does not connect | Re-check Windows Bluetooth pairing and the iPhone's Bluetooth device-sharing options. Keep the phone nearby. |
| Messages are not updating | Close Phone Link's iPhone connection and reconnect the phone. |
| Sending or calling is disabled | The app may be offline. Reconnect the iPhone first. |
| Bridge starts but the UI is unavailable | Check the iPhone Bridge logs under `%USERPROFILE%\\iPhoneBridge\\app\\data`. |

## Source layout

| Path | Purpose |
| --- | --- |
| `src/main.rs` | Native window, WebView2 startup, bridge process lifecycle, window events, and logging. |
| `src/win.rs` | Windows account information, registry access, and listener/process helpers. |
| `src/patch.rs` | Applies the Messages screen integration to the installed iPhone Bridge files. |
| `assets/screen.html` | Main Messages interface and its styling/interaction logic. |
| `assets/setup.js` | First-run setup and reconnect flow. |
| `assets/adapter.js` | Connects the page to iPhone Bridge's local API. |
| `assets/install-bridge.ps1` | Downloads the pinned upstream bridge revision and installs its Python dependencies. |
| `build.rs` | Combines the front-end assets and embeds Windows resources. |
| `setup.nsi` | NSIS installer definition. |
| `open.nsi` | Builds the launcher/repair helper. |
| `patch_exe.py` | Alternate patching script for an existing native executable. |

## Reporting issues and contributing

Bug reports and pull requests are welcome. Include the Windows version, iOS version, Python version, and a clear reproduction path. Remove or redact phone numbers, contact names, message contents, access tokens, and personal log data before attaching diagnostics.

## Trademarks and affiliation

MessagesBridge is an independent community project and is not affiliated with, endorsed by, or sponsored by Apple Inc. or Microsoft. **iPhone**, **iMessage**, **Messages**, **Windows**, and **Microsoft Edge WebView2** are names or marks belonging to their respective owners.

## License and reposting

MessagesBridge's original code, design, documentation, and media are protected by the custom [No-Repost License](LICENSE). You may download and use a personal copy and inspect the source, but you may **not repost, mirror, re-upload, re-host, redistribute, sell, or present this project or its original materials as your own** without prior written permission from the author.

This is not an OSI-approved open-source license. Third-party dependencies and upstream components are subject to their own licenses and terms.