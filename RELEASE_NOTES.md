# Spotirs 7.0.3

## What’s new

- **Fixed Automatic End-of-Track Volume Drop**: Removed the destructive `self.player.set_volume(eff)` ramp in the tail of a track so your volume slider is never lowered automatically when a song finishes.
- **Triangle Cover & Real Spinning CD / Circle**: Replaced `Vinyl` with a sharp **Triangle** cover frame, fixed **CD** and **Circle** spinning animations (now visibly rotating on both the stage and mini player bar with `request_repaint_after`), and moved **Spin cover / Spin speed** controls so they appear only when **CD** or **Circle** is selected.
- **8 Lyrics Sources & Auto-Restart App Icon/Name**: Expanded **Settings -> Lyrics sources** to 8 toggles (**Spotify**, **Better Lyrics**, **Unison**, **LRCLIB**, **NetEase Cloud Music**, **KuGou**, **QQ Music**, **YouTube Music**) with live Better Lyrics and KuGou fetching. Selecting an App Icon now updates the window title to match and restarts Spotirs immediately so the new icon and name take effect right away.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-7.0.3-windows-x86_64-Setup.exe`, `Spotirs-7.0.3-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| macOS (12.0+) | `arm64`, `x86_64` & `universal` | `Spotirs-7.0.3-macos-universal.dmg/.zip`, `arm64.dmg/.zip`, `x86_64.dmg/.zip` (published whenever a GitHub macOS runner is available) |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v7.0.3#license-and-third-party-resources)
