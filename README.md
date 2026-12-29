<!--
  MessagesBridge — project overview
  GitHub renders README files with its own typography and styling.
-->

<div align="center">

# MessagesBridge

**Your iPhone conversations, on your Windows desktop.**

An independent Windows companion for viewing conversations, messaging and accessing contacts through a nearby iPhone.

[View source](https://github.com/none2uJ/iMessage4Windows) · [Releases](https://github.com/none2uJ/iMessage4Windows/releases) · [Report an issue](https://github.com/none2uJ/iMessage4Windows/issues)

</div>

---

MessagesBridge brings a focused, desktop-first Messages experience to Windows. It connects to an iPhone through the Bluetooth services exposed by iOS and the upstream [iPhone Bridge](https://github.com/geographerj/iphone-bridge) project.

It is an independent project created by **none2uJ**, with Claude used as an AI development assistant during parts of development. MessagesBridge is not made by Apple and does not connect to Apple's private iMessage or iCloud infrastructure. Its capabilities are determined by the Bluetooth bridge underneath it.

## The experience

MessagesBridge is designed to feel at home on the Windows desktop: a dedicated app window, a guided connection flow, a conversation list, message composition, contact details and available call actions.

| Conversations | Messaging | Contacts |
| --- | --- | --- |
| Browse conversations made available by the connected iPhone. | Compose and send supported text messages while connected. | Search contacts, view details and use available call actions. |

Additional capabilities include emoji search and insertion, reconnection handling, and local access to conversations already saved by the bridge when the iPhone is disconnected.

> **Preview media:** The latest product walkthrough is being prepared for the repository. No screenshot or video links are shown here until the corresponding media files are actually committed, so the front page does not display broken images.

## Capabilities and boundaries

| Feature | What to expect |
| --- | --- |
| Setup | Guided pairing and connection flow. |
| Conversations | Browse available conversations and switch between chats. |
| Messaging | Send supported text messages while connected. |
| Contacts | Search contacts, view details and access available call actions. |
| Emoji | Search for and insert emoji in the composer. |
| Offline access | Read conversations already saved locally. Sending and calling require an active connection. |

MessagesBridge is not a full iMessage implementation. It does not promise complete iPhone history synchronization or support for every Apple Messages feature.

## How it works

MessagesBridge is made up of three layers:

1. **Windows application — Rust.** Creates the desktop window with [tao](https://github.com/tauri-apps/tao), hosts the interface with [wry](https://github.com/tauri-apps/wry), and renders it using Microsoft [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/).
2. **Interface — HTML, CSS and JavaScript.** The front end lives in `assets/screen.html`, `assets/setup.js` and `assets/adapter.js`. The build script combines these assets for the native host.
3. **iPhone connection — iPhone Bridge.** The app starts the upstream Python bridge and communicates with its local API at `127.0.0.1:8791`, using a per-run access token. The installer uses a pinned upstream revision recorded in `assets/install-bridge.ps1`.

This keeps the Windows presentation layer separate from the Bluetooth transport.

## Requirements

- Windows 11.
- An iPhone with Bluetooth enabled and nearby.
- Bluetooth hardware and a working driver on the PC.
- Microsoft Edge WebView2 Runtime. Install the [Evergreen WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if it is missing.
- Internet access during initial setup to download the pinned iPhone Bridge source and install its Python dependencies.
- Python 3.13 or 3.14. The setup script checks for these versions and can install Python 3.13 through `winget` when neither is registered for the current Windows user.

## Installation

The repository currently contains the source code and installer definitions; it does **not** contain a ready-to-run `MessagesSetup.exe`. Check [Releases](https://github.com/none2uJ/iMessage4Windows/releases) for a packaged build when one is published.

The full v0.18.2 source tree is already unpacked into the repository root. You can browse and build it directly without extracting a separate source ZIP. The original archive is retained as an optional snapshot, with its README at [docs/SOURCE-ARCHIVE-README.md](docs/SOURCE-ARCHIVE-README.md).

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

MessagesBridge inherits the capabilities and limitations of the Bluetooth-based iPhone Bridge layer.

- Group conversations are not supported by the upstream Bluetooth message path.
- Image and other message attachments are not transferred as message attachments.
- Messages sent directly from the iPhone are not necessarily reflected in the PC conversation history by the Bluetooth service.
- This is not a complete import of the iPhone's historical message database. The upstream bridge documents that the phone initially exposes only a limited set of recent incoming messages; the app then maintains its own local history as it runs.
- Bluetooth does not provide genuine iMessage read receipts. The UI's **Read** label means the other person has written back since the sent message; it should not be interpreted as Apple's read-receipt state.
- Sending and calling require an active iPhone connection. Offline mode is for viewing conversations already saved locally.

For transport-level details, see the [iPhone Bridge documentation](https://github.com/geographerj/iphone-bridge).

## Privacy and local data

- The Messages interface communicates with iPhone Bridge through a local endpoint bound to `127.0.0.1`, not a public network interface.
- The app reads a per-run access token from the bridge's data folder and sends it with local API requests.
- iPhone Bridge stores contacts, messages, settings and logs under `%USERPROFILE%\\iPhoneBridge\\app\\data`. The upstream project documents that this data is stored **unencrypted**. Anyone with access to that Windows account's files may be able to read it.
- Initial setup requires internet access to fetch the pinned upstream source and install Python packages. This is separate from the local Bluetooth message transport.
- The upstream bridge has an optional file-drop feature that can open a temporary HTTP endpoint on the local network when enabled. Review the [upstream privacy notes](https://github.com/geographerj/iphone-bridge) before enabling it.
- Never publish logs, database files, screenshots or support bundles containing real message contents, contact details or access tokens.

## Troubleshooting

| Issue | What to check |
| --- | --- |
| The window does not open | Confirm WebView2 Runtime is installed. Check `%USERPROFILE%\\MessagesBridge-start.log`. |
| Setup or repair fails | Check `%USERPROFILE%\\MessagesSetup.log`, internet access, `winget` and Python 3.13/3.14 availability. |
| The iPhone does not connect | Re-check Windows Bluetooth pairing and the iPhone's Bluetooth device-sharing options. Keep the phone nearby. |
| Messages stop updating | Close Phone Link's iPhone connection, then reconnect the phone. |
| Sending or calling is unavailable | Confirm the iPhone is connected. These actions are not available in offline mode. |
| The bridge starts but the UI is unavailable | Check the iPhone Bridge logs under `%USERPROFILE%\\iPhoneBridge\\app\\data`. |

## Project structure

| Path | Purpose |
| --- | --- |
| `src/main.rs` | Native window, WebView2 startup, bridge lifecycle, window events and logging. |
| `src/win.rs` | Windows account information, registry access and listener/process helpers. |
| `src/patch.rs` | Applies the Messages screen integration to the installed iPhone Bridge files. |
| `assets/screen.html` | Main Messages interface, styling and interaction logic. |
| `assets/setup.js` | First-run setup and reconnect flow. |
| `assets/adapter.js` | Connects the page to iPhone Bridge's local API. |
| `assets/install-bridge.ps1` | Downloads the pinned upstream bridge revision and installs its Python dependencies. |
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
