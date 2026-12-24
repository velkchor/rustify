# Spotirs 0.8.0

## What’s new

- **36 Original Spotirs Themes**: Renamed all presets to original Spotirs names (removed third-party branding) and added 6 new community-inspired presets (**Slate Cobalt**, **Noir Vinyl**, **Sunset Horizon**, **Obsidian Twin**, **Ultraviolet**, **Seafoam Deck**).
- **Persistent App Icon Switcher (Settings → App Icon)**: Choose from 10 crisp icons (**Spotirs**, **Signal**, **Pulse Ring**, **Gear**, **Waveform**, **Vinyl**, **Glow Bars**, **Duet**, **Prism**, **Fluent**) with live taskbar & tray preview. Applies immediately at runtime and persists across updates.
- **Upgraded Discord Rich Presence Panel**: Added **Show when paused**, **Hide details**, and a live **Profile Card + Member List** preview wired directly to Discord RPC output.
- **Windows Taskbar Progress Bar**: Native `ITaskbarList3` progress & paused-state bar on the taskbar icon alongside Thumbnail Toolbar buttons.
- **Audio Device Hot-Swap Recovery**: Automatically switches to the default OS output and resumes playback when headphones/DACs disconnect.
- **Track Notes, Tags & 1–5 Star Ratings**: Persistent local per-track notes, comma-separated tags, and star ratings.
- **Multi-Format Playlist Importer & MusicBrainz Auto-Fill**: Parse M3U/M3U8, PLS, XSPF, YouTube Music JSON, and Apple Music TSV/CSV; fetch missing local metadata & Cover Art Archive covers via MusicBrainz.
- **Stream Deck / Touch Portal / Waybar / Polybar Bridge & OBS Alerts**: Extended `:9999` with `/api/control?cmd=...`, `/api/waybar`, custom `/api/song` template support, and track-change alert motion in `/overlay`.
- **Smart Lights (WLED / Home Assistant / Hue)**: Live cover RGB color sync webhook.
- **CLI Shell Completions & Anonymized Debug Bundle**: Added `spotirs-cli completions <bash|zsh|fish|powershell>` and one-click anonymized diagnostic bundle export.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.8.0-windows-x86_64-Setup.exe`, `Spotirs-0.8.0-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.8.0#license-and-third-party-resources)
