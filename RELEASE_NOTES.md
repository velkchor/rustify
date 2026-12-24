# Spotirs 0.7.0

## What’s new

- **System Tray + Global Hotkey Customizer**: Minimize to tray on close (configurable toggle + quick button), enhanced tray menu with live track header, Volume Up/Down, Mute, and Like/Unlike actions, plus customizable system-wide hotkeys (`RegisterHotKey`) with conflict detection and Reset Defaults.
- **Windows Taskbar Thumbnail Toolbar**: Native `ITaskbarList3` hover preview controls (**Previous / Play-Pause / Next**) with crisp procedural 32×32 ARGB icons that update automatically with playback state.
- **Listen Together (Shared Rooms & Live Chat)**: Serverless WebSocket rooms (`tokio-tungstenite`) with room code & `spotirs://join/...` invite links, peer-name deduplication, drift-tolerant synchronized playback (`>2.5s` seek threshold), and real-time room chat.
- **Cleanup**: Removed Android/APK codebase, CI job, and release assets to keep Spotirs laser-focused as an ultra-fast Windows & Linux desktop client.
- **100x Audit**: Fixed peer-name collision edge case in Listen Together, eliminated remaining `dead_code` warnings in `model.rs`, and verified all 20 UI languages cover the new controls.

## Updating

Choose **Update Now** when prompted or open **Settings → Check for updates**. Spotirs automatically fetches the right binary for your OS & architecture from GitHub Releases, verifies it against `SHA256SUMS.txt`, and relaunches cleanly.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.7.0-windows-x86_64-Setup.exe`, `Spotirs-0.7.0-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.7.0#license-and-third-party-resources)
