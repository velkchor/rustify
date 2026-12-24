# Spotirs 7.0.1

## What’s new

- **Fixed False 403 Playback Restrictions & Wasted License Calls**: `fetch_decrypted_ogg()` now reuses an already-granted PlayPlay license if a speculative CDN fetch fails, retries once with a freshly refreshed `Client-Token` when `403` occurs on all formats (or a single-format track), and avoids prematurely losing candidates on retry.
- **Clearer 403 Diagnostics**: `friendly()` now distinguishes `clienttoken` / `storage-resolve` 403 errors from genuine track/region restrictions instead of always blaming Premium.
- **Version Reset to `7.0.x` Series**: Switched to `7.0.1` so future updates stay neatly on patch releases within the `7.0.x` line.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-7.0.1-windows-x86_64-Setup.exe`, `Spotirs-7.0.1-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v7.0.1#license-and-third-party-resources)
