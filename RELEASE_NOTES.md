# Spotirs 0.2.0

## What’s new

- Renamed to **Spotirs** (`Spotify` + `.rs`) with reliable in-app auto-updating (fixes tray close interception, read-only directory fallback, and Windows file-lock retry swap) plus automatic session/settings migration
- Instant **Wrapped** local listening statistics (Daily / Weekly / Monthly / Yearly / All-time top artists, top tracks, 24h rhythm, streak) with built-in **Last.fm** and **ListenBrainz** real-time scrobbling
- Deeply upgraded **30 Aeri themes** (per-theme surfaces, borders, sidebars, Now Playing stage, and live miniature preview cards) + **Playlist Deduplicator** & **`.json` / `.m3u8` / `.csv` Backup & Restore** + **winget / Scoop / AUR / Flatpak** manifests

## Updating

Choose **Update Now** when prompted or open **Settings → Check for updates**. Spotirs automatically fetches the right binary for your OS & architecture from GitHub Releases, verifies it against `SHA256SUMS.txt`, and relaunches cleanly.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.2.0-windows-x86_64-Setup.exe`, `Spotirs-0.2.0-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb` (Ubuntu/Debian/Mint/Pop!_OS), `.rpm` (Fedora/RHEL/openSUSE), `.pkg.tar.zst` (Arch/Manjaro), `.AppImage` (universal), `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.2.0#license-and-third-party-resources)
