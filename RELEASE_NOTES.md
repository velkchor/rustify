# Spotirs 0.8.2

## What’s new

- **Your Exact Spotify Icon + 6 Brand-New Unique Icons**: Cut out the black background from the provided Spotify icon (`assets/icon_spotify.png`, smooth anti-aliased edge) and placed it at slot **`1: Spotify`** right after **`0: Spotirs`**, followed by **`2: Signal`** and **`3: Gear`**. Replaced all remaining icons with 6 genuinely distinct designs: **`Boombox`**, **`Equalizer`**, **`Headphones`**, **`Starburst`**, **`Cassette`**, and **`Crescent`**.
- **Parallax Live Cover**: Breathing depth drift, subtle scale zoom, and sweeping specular light sheen for static album covers when no Canvas video is active (toggleable in Settings).
- **Lower RAM Usage (Zero Features Removed)**: Tightened in-memory cover art cache budget (`48 MB → 28 MB`, max `160 → 96` decoded images, pending queue `24 → 12`), tightened page cache (`48 → 20`), and added `shrink_to_fit()` after eviction so unused memory is returned immediately.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.8.2-windows-x86_64-Setup.exe`, `Spotirs-0.8.2-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.8.2#license-and-third-party-resources)
