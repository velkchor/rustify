# Spotirs 0.8.7

## What’s new

- **Faster Cold-Start Playback**: `fetch_decrypted_ogg()` now runs `audio_files_for_track()` and `client_token_cached()` concurrently with `tokio::join!`, overlaps PlayPlay license + CDN download for Ogg streams on the very first track, and persists the learned format hint across restarts so subsequent launches skip denied-format probing.
- **Zero-Wait Disk Cache Writes**: Freshly fetched tracks start decoding directly from memory while disk cache persistence runs on a background thread instead of blocking playback start.
- **Warmer HTTP Connections**: Enabled `tcp_nodelay`, a 90s idle connection pool (8 per host), and an 8s connect timeout in `reqwest` so track clicks reuse open TLS connections.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.8.7-windows-x86_64-Setup.exe`, `Spotirs-0.8.7-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.8.7#license-and-third-party-resources)
