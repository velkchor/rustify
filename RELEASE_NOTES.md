# Spotirs 0.8.3

## What’s new

- **Fixed Spotirs AI Panel**: Clicking suggestion chips and hitting Enter now always route straight to the local **Spotirs AI** engine (with persistent memory) instead of triggering the region-locked Spotify DJ endpoint. Background DJ checks no longer overwrite your chat with `"DJ is unavailable for this account or region."`.
- **Fixed F11 Fullscreen**: Cleanly unmaximizes before entering `Fullscreen::Borderless(current_monitor)` so F11 expands smoothly with zero layout glitch.
- **Fixed Bottom Player Bar Cover & Dock Mode**: Selecting **Vinyl**, **CD** (metallic sheen + transparent ring), or **Circle** now updates the **bottom player bar mini cover** as well as Now Playing. **`Dock`** corner style now shrinks the floating player bar into a true centered macOS-style dock pill.
- **Fixed Star Rating UI**: Replaced duplicated icon+glyph buttons that clipped the 5th star with 5 crisp, single-glyph golden clickable stars (`★` / `☆`).
- **Removed Remaining Purple/Blue Hardcoded Tints**: Switched Setup, Login, and wallpaper fallback glows from hardcoded purple (`#8056fa` / `#9a60ac`) to emerald / active theme accent.
- **27 New 20-Language Translations**: Translated `App Icon`, `Discord` options, `Album cover style`, `Spin speed`, `Parallax live cover`, `Dynamic Bass Boost`, `AI Smart Discovery`, `Track Notes & Ratings`, `Playlist Import`, `Smart Lights`, `Global Hotkeys`, and audio hot-swap toasts across all 20 UI languages.
- **Further RAM Tuning**: Lowered in-memory cover cache budget (`28 MB → 24 MB`, max `96 → 80` images, pending `12 → 10`) with immediate `shrink_to_fit()`.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.8.3-windows-x86_64-Setup.exe`, `Spotirs-0.8.3-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.8.3#license-and-third-party-resources)
