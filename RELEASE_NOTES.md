# Spotirs 0.8.5

## What’s new

- **Lyrics Sources in Settings**: Added a dedicated **Lyrics sources** section under **Settings -> Lyrics** with live toggles for **Spotify (official)**, **LRCLIB (exact + fuzzy synced/plain fallback)**, and **NetEase Cloud Music (synced fallback)**.
- **Improved Multi-Source Lyrics Fallback**: Automatically falls back to LRCLIB fuzzy search and NetEase Cloud Music when Spotify returns unavailable/empty lyrics, and localizes the empty/retry state.
- **Cleaner Home Screen**: Automatically removes repetitive `"More like ..."` / `"Similar to ..."` / `"... ile benzer diğer müzikler"` shelves from Home so playlists, mixes, albums, and artists take center stage.
- **Clearer Playback Errors**: Improved `friendly()` error classification to distinguish `404`, timeouts, network/DNS issues, audio device errors, and stream/key decryption failures instead of always showing a generic message.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.8.5-windows-x86_64-Setup.exe`, `Spotirs-0.8.5-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.8.5#license-and-third-party-resources)
