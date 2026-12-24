# Spotirs 0.8.4

## What’s new

- **Closing Spotirs Now Stops Music & Exits Cleanly**: Changed `close_to_tray` default from `true` to `false` so clicking `X` fully closes Spotirs and stops playback (you can still opt in to Minimize-to-Tray in Settings).
- **Stopped Automatic Volume Lowering**: Changed `normalize_loudness` default from `true` to `false` so Spotirs never reduces your volume automatically unless you enable loudness normalization yourself.
- **Automatic Synced Lyrics Fallback (Spotify -> LRCLIB)**: When Spotify returns `"Lyrics unavailable"` or empty lyrics, Spotirs now automatically fetches synced `[mm:ss.xx]` lyrics (or plain lyrics fallback) from **LRCLIB** and syncs them live with playback.
- **Album Art Thumbnail in Windows Media Overlay (SMTC)**: Added `SetThumbnail(RandomAccessStreamReference::CreateFromUri)` in Windows System Media Transport Controls so the volume flyout, lock screen, and media overlay display the active song's album cover.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.8.4-windows-x86_64-Setup.exe`, `Spotirs-0.8.4-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.8.4#license-and-third-party-resources)
