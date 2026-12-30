<div align="center">

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/h-title-dark.png"><img src="docs/media/h-title-light.png" width="374" alt="MessagesBridge"></picture></p>

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/h-tagline-dark.png"><img src="docs/media/h-tagline-light.png" width="423" alt="Your iPhone’s texts. On your PC."></picture></p>

Read them, answer them, and keep the conversation going<br>without reaching for your phone.

[Watch the film](docs/media/Messages-demo.mp4) · [Releases](https://github.com/none2uJ/iMessage4Windows/releases) · [Report an issue](https://github.com/none2uJ/iMessage4Windows/issues)

<a href="docs/media/Messages-demo.mp4"><img src="docs/media/demo.webp" width="100%" alt="MessagesBridge demo, animated. Select to watch with sound."></a>

</div>

---

<div align="center">

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/h-conversation-dark.png"><img src="docs/media/h-conversation-light.png" width="453" alt="Conversation, front and center."></picture></p>

Your chats on the left. The one you’re in on the right.<br>Type a reply on a real keyboard and press Return.

<img src="docs/media/conversation.png" width="85%" alt="A conversation with the chat list beside it">

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/h-everyone-dark.png"><img src="docs/media/h-everyone-light.png" width="373" alt="Everyone, one click away."></picture></p>

Select a name to see contact details, silence alerts,<br>or place a call through your iPhone.

<img src="docs/media/contact-info.png" width="85%" alt="Contact info page for a demo contact">

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/h-favorites-dark.png"><img src="docs/media/h-favorites-light.png" width="307" alt="Keep favorites close."></picture></p>

Pin the people you talk to most. They stay at the top.

<img src="docs/media/pins.png" width="85%" alt="Three pinned conversations above the chat list">

</div>

<div align="center">

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/h-new-dark.png"><img src="docs/media/h-new-light.png" width="315" alt="Start something new."></picture></p>

Pick anyone from your iPhone’s contacts.

<img src="docs/media/contacts.png" width="85%" alt="Contacts list in a new message">

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/h-emoji-dark.png"><img src="docs/media/h-emoji-light.png" width="250" alt="Say it with emoji."></picture></p>

Search by word and find the right one.

<img src="docs/media/emoji.png" width="85%" alt="Emoji search">

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/h-call-dark.png"><img src="docs/media/h-call-light.png" width="205" alt="Make the call."></picture></p>

Calls start on your PC and run through your iPhone.

<img src="docs/media/call.png" width="85%" alt="Call bar while calling a demo contact">

</div>

<div align="center"><sub>Screens show demo contacts and messages.</sub></div>

## Also included

- **Search.** Find people and conversations as you type.
- **Recently Deleted.** Remove a conversation, and recover it if you change your mind.
- **Offline reading.** Saved conversations stay readable when your iPhone is away. Sending and calling wait until it’s back.

## The fine print, up front.

MessagesBridge is an independent project by **none2uJ**, with Claude used as an AI development assistant during parts of development. It is not made by Apple and does not connect to Apple’s iMessage or iCloud servers. It talks to a nearby iPhone over Bluetooth through a separately installed Python transport service. The desktop application, interface and Windows integration are maintained in this repository. What works depends on the Bluetooth services exposed by the phone. It is not a full iMessage implementation and does not sync your complete iPhone history. See [Known limitations](#known-limitations).

## How it works

MessagesBridge is made up of three layers:

1. **Windows application — Rust.** Creates the desktop window with [tao](https://github.com/tauri-apps/tao), hosts the interface with [wry](https://github.com/tauri-apps/wry), and renders it using Microsoft [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/).
2. **Interface — HTML, CSS and JavaScript.** The front end lives in `assets/screen.html`, `assets/setup.js` and `assets/adapter.js`. The build script combines these assets for the native host.
3. **Bluetooth transport — Python service.** The app starts the installed Python transport service and communicates with its local API at `127.0.0.1:8791`, using a per-run access token. The installer downloads a pinned compatible source revision recorded in `assets/install-bridge.ps1`.

This keeps the Windows presentation layer separate from the Bluetooth transport.

## Requirements

- Windows 11.
- An iPhone with Bluetooth enabled and nearby.
- Bluetooth hardware and a working driver on the PC.
- Microsoft Edge WebView2 Runtime. Install the [Evergreen WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if it is missing.
- Internet access during initial setup to download the pinned Python transport source and install its dependencies.
- Python 3.13 or 3.14. The setup script checks for these versions and can install Python 3.13 through `winget` when neither is registered for the current Windows user.

## Installation

The repository currently contains the source code and installer definitions; it does **not** contain a ready-to-run `MessagesSetup.exe`. Check [Releases](https://github.com/none2uJ/iMessage4Windows/releases) for a packaged build when one is published.

The full v0.18.3 source tree is already unpacked into the repository root. You can browse and build it directly without extracting a separate source ZIP.

### Connect your iPhone

1. Pair the iPhone with your PC in **Windows Settings → Bluetooth & devices**.
2. On the iPhone, open **Settings → Bluetooth**, select the paired PC and enable the available options for sharing notifications and syncing contacts/messages, if offered by your iOS version.
3. Keep Bluetooth enabled and the iPhone nearby.
4. Open MessagesBridge and complete the connection flow.
5. Select a conversation to view or reply.

**Connection note:** Close Microsoft Phone Link's iPhone connection while using MessagesBridge. The iPhone's Bluetooth Message Access connection may be occupied by another client, preventing the bridge from connecting.

## Build from source

All source files are in the repository root.

### Toolchain

- Rust and Cargo ([rustup](https://rustup.rs/) recommended).
- The `x86_64-pc-windows-gnu` Rust target.
- MinGW-w64, including `x86_64-w64-mingw32-gcc` and `x86_64-w64-mingw32-windres`.
- NSIS, if you want to build the installer.

### Compile the Windows host

From the repository root:

```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --release
```

The repository's `.cargo/config.toml` selects the `x86_64-pc-windows-gnu` target and its MinGW linker. The build script invokes `windres`; if the resource compiler is not detected automatically, set `WINDRES` to its executable path before building.

The native host is created at:

```text
target/x86_64-pc-windows-gnu/release/MessagesBridge.exe
```

The WebView2 loader DLL is produced under Cargo's `build/webview2-com-sys-*/out/x64` directory. Copy `WebView2Loader.dll` beside `MessagesBridge.exe` when assembling the app.

### Package the installer

Packaging is separate from compiling the Rust host.

- `open.nsi` builds the `dist/Messages.exe` launcher/repair helper.
- `setup.nsi` expects `dist/MessagesBridge.exe`, `dist/Messages.exe` and `dist/WebView2Loader.dll`.
- Install the NSIS compiler, place the required files in `dist/`, then run `makensis setup.nsi` from the repository root.

The alternate `patch_exe.py` path expects an original executable and matching `original-source` files. Those inputs are not included in the source archive.

## Known limitations

MessagesBridge inherits the capabilities and limitations of its Bluetooth transport layer.

- Group conversations are not currently supported by the Bluetooth message path.
- Image and other message attachments are not transferred as message attachments.
- Messages sent directly from the iPhone are not necessarily reflected in the PC conversation history by the Bluetooth service.
- This is not a complete import of the iPhone's historical message database. The phone initially exposes only a limited set of recent incoming messages over Bluetooth; the app then maintains its own local history as it runs.
- Bluetooth does not provide genuine iMessage read receipts. The UI's **Read** label means the other person has written back since the sent message; it should not be interpreted as Apple's read-receipt state.
- Sending and calling require an active iPhone connection. Offline mode is for viewing conversations already saved locally.

Transport behavior is constrained by the Bluetooth services and data that the iPhone makes available to a paired PC.

## Privacy and local data

- The Messages interface communicates with the local Bluetooth transport service through an endpoint bound to `127.0.0.1`, not a public network interface.
- The app reads a per-run access token from the bridge's data folder and sends it with local API requests.
- The Python transport service stores contacts, messages, settings and logs under `%USERPROFILE%\\iPhoneBridge\\app\\data`. This data is stored **unencrypted**. Anyone with access to that Windows account's files may be able to read it.
- Initial setup requires internet access to fetch the pinned transport source and install Python packages. This is separate from the local Bluetooth message transport.
- The Python transport service includes an optional file-drop feature that can open a temporary HTTP endpoint on the local network when enabled. Review its behavior carefully before enabling it.
- Never publish logs, database files, screenshots or support bundles containing real message contents, contact details or access tokens.

## Troubleshooting

| Issue | What to check |
| --- | --- |
| The window does not open | Confirm WebView2 Runtime is installed. Check `%USERPROFILE%\\MessagesBridge-start.log`. |
| Setup or repair fails | Check `%USERPROFILE%\\MessagesSetup.log`, internet access, `winget` and Python 3.13/3.14 availability. |
| The iPhone does not connect | Re-check Windows Bluetooth pairing and the iPhone's Bluetooth device-sharing options. Keep the phone nearby. |
| Messages stop updating | Close Phone Link's iPhone connection, then reconnect the phone. |
| Sending or calling is unavailable | Confirm the iPhone is connected. These actions are not available in offline mode. |
| The bridge starts but the UI is unavailable | Check the Python transport logs under `%USERPROFILE%\\iPhoneBridge\\app\\data`. |

## Project structure

| Path | Purpose |
| --- | --- |
| `src/main.rs` | Native window, WebView2 startup, bridge lifecycle, window events and logging. |
| `src/win.rs` | Windows account information, registry access and listener/process helpers. |
| `src/patch.rs` | Applies the Messages screen integration to the installed Bluetooth transport files. |
| `assets/screen.html` | Main Messages interface, styling and interaction logic. |
| `assets/setup.js` | First-run setup and reconnect flow. |
| `assets/adapter.js` | Connects the page to the local Bluetooth transport API. |
| `assets/install-bridge.ps1` | Downloads the pinned Python transport revision and installs its dependencies. |
| `build.rs` | Combines the front-end assets and embeds Windows resources. |
| `setup.nsi` | NSIS installer definition. |
| `open.nsi` | Launcher/repair helper build definition. |
| `patch_exe.py` | Alternate patching script for an existing native executable. |

## Support

For a useful bug report, include your Windows version, iOS version, Python version and a clear reproduction path. Before attaching diagnostics, redact phone numbers, contact names, message contents, access tokens and personal log data.

## Trademarks and affiliation

MessagesBridge is an independent community project. It is not affiliated with, endorsed by or sponsored by Apple Inc. or Microsoft. **iPhone**, **iMessage**, **Messages**, **Windows** and **Microsoft Edge WebView2** are names or marks belonging to their respective owners.

## License and reposting

MessagesBridge's original code, design, documentation and media are protected by the custom [No-Repost License](LICENSE). You may download and use a personal copy and inspect the source, but you may **not repost, mirror, re-upload, re-host, redistribute, sell or present this project or its original materials as your own** without prior written permission from the author.

This is a custom restrictive permission notice, not an OSI-approved open-source license. Third-party dependencies and upstream components remain subject to their own licenses and terms.

https://youtu.be/d7gk0dy90os?si=tnozLsk85gC7CEal
