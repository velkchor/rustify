# Spotirs 0.8.6

## What’s new

- **Reliable Track Loading & Format Fallback**: Fixed `fetch_decrypted_ogg()` aborting immediately when the preferred format's CDN download fails or when a single format returns `404`/`5xx`; Spotirs now retries transient metadata/CDN failures once and falls through to all remaining Ogg/FLAC candidates.
- **Automatic Corrupted Cache Recovery**: When a cached track fails to decode, Spotirs now evicts the broken cache entry and re-fetches a fresh stream from Spotify automatically.
- **Accurate Playback Error Diagnostics**: `friendly()` now distinguishes `xmeta` / missing stream, CDN failures, decode errors, and `5xx` server errors instead of collapsing them into a generic toast.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.8.6-windows-x86_64-Setup.exe`, `Spotirs-0.8.6-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.8.6#license-and-third-party-resources)
