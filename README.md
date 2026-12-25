<p align="center">
  <img src="assets/spotirs_logo.png" width="96" alt="Spotirs icon">
</p>

<p align="center">
  <img src="docs/banner.svg" width="100%" alt="Spotirs — Native Rust Spotify Desktop Client">
</p>

<p align="center">
  <a href="https://github.com/velkchor/spotirs/stargazers"><img src="https://img.shields.io/github/stars/velkchor/spotirs?style=for-the-badge&color=2EE89B&labelColor=111615&label=STARS" alt="GitHub stars"></a>
  <a href="https://github.com/velkchor/spotirs/releases/latest"><img src="https://img.shields.io/github/v/release/velkchor/spotirs?style=for-the-badge&color=10B981&labelColor=111615&label=RELEASE" alt="Latest release"></a>
  <a href="https://github.com/velkchor/spotirs/releases"><img src="https://img.shields.io/github/downloads/velkchor/spotirs/total?style=for-the-badge&color=0EA5E9&labelColor=111615&label=DOWNLOADS" alt="Total downloads"></a>
  <img src="https://img.shields.io/badge/PLATFORMS-WINDOWS%20%7C%20LINUX%20%7C%20MACOS%20%7C%20ANDROID-1E293B?style=for-the-badge&labelColor=111615" alt="Platforms: Windows, Linux, macOS, Android">
  <img src="https://img.shields.io/badge/ARCH-x86__64%20%7C%20ARM64%20%7C%20ARMv7-1E293B?style=for-the-badge&labelColor=111615" alt="Architectures: x86_64, ARM64, ARMv7">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/velkchor/spotirs?style=for-the-badge&color=2EE89B&labelColor=111615&label=LICENSE" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="#package-managers"><strong>Package Managers</strong></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="#highlights"><strong>Highlights</strong></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="#comparison"><strong>Spotirs vs Official</strong></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="#sha-256-verification"><strong>SHA-256</strong></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="LINUX.md"><strong>Linux Guide</strong></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="MACOS.md"><strong>macOS Guide</strong></a>
</p>

<br>

<p align="center">
  <img src="docs/screenshots/home.png" alt="Spotirs Liquid Glass Home Screen" width="100%">
</p>

<p align="center">
  <sub><strong>Spotirs</strong> (<code>Spotify</code> + <code>.rs</code>) is an independent, zero-Electron Spotify desktop client built from the ground up in Rust (<code>wgpu</code> + <code>cpal</code> + native Ogg Vorbis / FLAC decoding). No Chromium, no Electron, no official Spotify app required.</sub>
</p>

---

## Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>36 Original Themes &amp; Persistent App Icons</h3>
      Includes 36 distinct Spotirs themes (<code>Velvet Haze</code>, <code>Slate Cobalt</code>, <code>Noir Vinyl</code>, <code>Sunset Horizon</code>, <code>Ultraviolet</code>, <code>Seafoam Deck</code>, and 30 more) with miniature live preview cards, HSV accent picker, custom backgrounds, plus a 10-icon <strong>App Icon Switcher</strong> that persists across updates.
    </td>
    <td width="50%" valign="top">
      <h3>Instant Wrapped &amp; Real-Time Scrobbling</h3>
      Never wait until December. Track Daily, Weekly, Monthly, Yearly, and All-time listening time, streaks, 24-hour rhythm, top artists, and top tracks locally — paired with built-in <strong>Last.fm</strong> and <strong>ListenBrainz</strong> real-time Now Playing and scrobbling.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Playlist Deduplicator &amp; Backups</h3>
      Scan any owned playlist for exact URI and re-release duplicates and remove them in one click. Export single playlists or your entire library to <code>.json</code>, <code>.m3u8</code>, or <code>.csv</code>, and restore backups directly back into Spotify.
    </td>
    <td width="50%" valign="top">
      <h3>12-Band Pro Equalizer &amp; 7 DSP Effects</h3>
      Switch between 6-band Basic and 12-band Pro parametric modes with real-time FFT spectrum, auto-preamp, limiter, custom presets, and 7 studio effects (Underwater, Underwater Wave, Lo-Fi, Telephone, Echo, Chorus, Reverb).
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Multi-Account Switcher &amp; 81 World Languages</h3>
      Save multiple Spotify accounts locally and switch in one click from Settings or the Sign-in screen with automatic token rotation sync. Auto-detects OS + Spotify market locale across <strong>81 world languages</strong> with live search filtering.
    </td>
    <td width="50%" valign="top">
      <h3>Dual-Language Lyrics &amp; OBS Overlay (<code>:9999</code>)</h3>
      Translate synced lyrics line-by-line with automatic romanization (Romaji / Pinyin / Cyrillic) and disk caching. Built-in transparent OBS Browser Source at <code>http://localhost:9999/overlay</code> (Glass, Minimal, Vinyl, Pill) + <code>/api/now-playing</code> JSON.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Listen Together &amp; Live Room Chat</h3>
      Host or join serverless WebSocket listening rooms (<code>spotirs://join/...</code> or room code) with drift-tolerant synchronized playback and built-in live chat — no external server required.
    </td>
    <td width="50%" valign="top">
      <h3>System Tray, Global Hotkeys &amp; Taskbar Controls</h3>
      Minimize to tray with full playback/volume/like menu actions, customize system-wide hotkeys with conflict detection, and control music straight from the <strong>Windows Taskbar Thumbnail Toolbar</strong>.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Crossfade, Gapless, AutoEQ &amp; Sleep Timer</h3>
      Equal-power crossfade (0–12s), gapless album transitions, EBU R128 loudness normalization, headphone AutoEQ profiles, ID3/FLAC tag editor, and fade-out/close/sleep timer actions.
    </td>
    <td width="50%" valign="top">
      <h3>Personalized Spotirs AI &amp; Profile Sync</h3>
      Zero-bloat local assistant with persistent memory of your playlists, folders, and commands, plus single-file <code>.spotirs-profile</code> backup/restore and Twitch/Kick <code>!sr</code> song request bot.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Offline Mode &amp; Zero-Glitch Auto-Updater</h3>
      Download tracks and full playlists permanently for zero-network playback with offline session fallback, plus SHA-256 verified in-app updates from GitHub Releases.
    </td>
    <td width="50%" valign="top">
      <h3>Native Ecosystem Integrations</h3>
      Discord Rich Presence (with live preview, Show-when-paused, Hide-details), Windows Taskbar Progress Bar &amp; Thumbnail Toolbar, audio hot-swap recovery, Track Notes/Tags/1–5★ ratings, M3U/PLS/XSPF/YTM/Apple import, MusicBrainz auto-fill, Stream Deck / Waybar API, WLED/Home Assistant RGB sync, shell completions, and anonymized debug bundle export.
    </td>
  </tr>
</table>

## Android, Tablet & Android TV (`v8.0.0`)

Spotirs `v8.0.0` runs the exact same native Rust **Liquid Glass** engine (`rust-glass` + `wgpu` Vulkan + `cpal` AAudio/Oboe) across **phones (portrait & landscape), tablets, and Android TV (Leanback)** — zero Electron, zero WebView.

<table>
  <tr>
    <td width="50%" valign="top">
      <ul>
        <li><b>All 4 ABIs + Universal APK</b>: <code>arm64-v8a</code>, <code>armeabi-v7a</code>, <code>x86_64</code>, <code>x86</code>, and <code>universal</code>.</li>
        <li><b>Responsive Portrait, Landscape &amp; TV</b>: Floating Liquid Glass bottom nav bar and compact mini player on phones; full desktop sidebar layout on tablets &amp; landscape; Leanback TV launcher banner and overscan margins.</li>
        <li><b>Background Playback &amp; MediaSession</b>: Foreground playback service, lock screen &amp; notification controls, album art, seek bar, audio focus, headphone unplug pause, and WakeLock.</li>
        <li><b>Dynamic App Icon &amp; Name Switcher</b>: Switch between 10 adaptive launcher icons &amp; names (<code>Spotirs</code>, <code>Spotify</code>, <code>Signal</code>, <code>Gear</code>, <code>Boombox</code>, <code>Equalizer</code>, <code>Headphones</code>, <code>Starburst</code>, <code>Cassette</code>, <code>Crescent</code>).</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <ul>
        <li><b>GitHub Auto-Update Check</b>: Automatically checks <code>velkchor/spotirs</code> for newer releases, displays the in-app update sheet, and downloads the matching ABI APK while preserving your login session &amp; settings.</li>
        <li><b>Mobile UX Fixes in v8.0.0</b>: Collapsible <i>Customization &amp; Appearance</i> section, desktop-only rows hidden on mobile portrait, fixed <b>Likes</b> route, crisp <b>Clear (×)</b> button inside Search, responsive 2-row <b>Library</b> filter pills, live <b>Album cover styles</b> (Square / Triangle / CD / Circle), and true centered floating macOS-style <b>Dock</b> mode.</li>
        <li><b>Stability Fixes</b>: Bundled <code>/system/fonts</code> loader for Android, full GPU image &amp; glyph atlas restoration on app resume, and fixed touch click handling.</li>
      </ul>
    </td>
  </tr>
</table>

<table align="center">
  <tr>
    <td width="33%" align="center">
      <img src="docs/screenshots/android-home.png" alt="Spotirs Android Home Screen" width="100%">
      <br><sub><b>Android Home</b> — Liquid Glass bottom nav &amp; mini player</sub>
    </td>
    <td width="33%" align="center">
      <img src="docs/screenshots/android-dock.png" alt="Spotirs Android Dock Mode" width="100%">
      <br><sub><b>Dock Mode</b> — Centered macOS-style floating capsule</sub>
    </td>
    <td width="33%" align="center">
      <img src="docs/screenshots/android-settings.png" alt="Spotirs Android Settings" width="100%">
      <br><sub><b>Settings &amp; Themes</b> — 36 live preview cards &amp; Triangle cover</sub>
    </td>
  </tr>
</table>

## Interface Preview

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/screenshots/don-toliver.png" alt="Spotirs Artist View — Don Toliver" width="100%">
      <br>
      <sub><b>Artist &amp; Cinema Views</b> — top tracks, albums, bios, synced lyrics, and playlist membership badges</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/screenshots/equalizer.png" alt="Spotirs 12-Band Pro Equalizer and DSP" width="100%">
      <br>
      <sub><b>Pro Equalizer &amp; DSP Engine</b> — 6/12 bands, live spectrum, auto preamp, limiter, and 7 audio effects</sub>
    </td>
  </tr>
</table>

---

## Download

<!-- downloads:start -->
<table align="center">
  <tr>
    <td align="center" valign="top" width="24%">
      <br>
      <img src="docs/downloads/windows.svg" width="56" alt=""><br>
      <strong>Windows</strong><br>
      <sub>x64 · Setup</sub><br><br>
      <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-windows-x86_64-Setup.exe"><img src="docs/downloads/download.svg" width="148" alt="Download Spotirs for Windows"></a>
      <br><br>
      <b>Setup Installer</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-windows-x86_64-Setup.exe">x64</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-windows-arm64-Setup.exe">ARM64</a><br>
      <b>Portable EXE</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-windows-x86_64.exe">x64</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-windows-arm64.exe">ARM64</a><br><br>
      <a href="#package-managers">Install via Scoop / winget</a>
    </td>
    <td align="center" valign="top" width="32%">
      <br>
      <img src="docs/downloads/linux.svg" width="56" alt=""><br>
      <strong>Linux</strong><br>
      <sub>x86_64 &amp; ARM64 (aarch64) · glibc 2.39+</sub><br><br>
      <b>Ubuntu / Debian</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs_8.0.0_amd64.deb">x64 DEB</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs_8.0.0_arm64.deb">ARM64 DEB</a><br>
      <b>Fedora / RHEL</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-1.x86_64.rpm">x64 RPM</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-1.aarch64.rpm">ARM64 RPM</a><br>
      <b>Arch / Manjaro</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-1-x86_64.pkg.tar.zst">x64 PKG</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-1-aarch64.pkg.tar.zst">ARM64 PKG</a><br>
      <b>Universal</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-x86_64.AppImage">x64 AppImage</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-aarch64.AppImage">ARM64 AppImage</a><br>
      <b>Portable</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-linux-x86_64.tar.gz">x64 tar.gz</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-linux-aarch64.tar.gz">ARM64 tar.gz</a><br>
      <b>Binary</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-linux-x86_64">x64</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-linux-aarch64">ARM64</a>
    </td>
    <td align="center" valign="top" width="21%">
      <br>
      <img src="docs/downloads/macos.svg" width="56" alt=""><br>
      <strong>macOS</strong><br>
      <sub>12.0+ · Apple Silicon &amp; Intel</sub><br><br>
      <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-macos-universal.dmg"><img src="docs/downloads/download.svg" width="148" alt="Download Spotirs for macOS"></a><br><br>
      <b>Universal</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-macos-universal.dmg">DMG</a><br>
      <b>Apple Silicon</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-macos-arm64.dmg">M1–M4</a><br>
      <b>Intel Mac</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-macos-x86_64.dmg">x86_64</a><br><br>
      <sub>Built via <a href="codemagic.yaml">Codemagic M2</a><br><a href="MACOS.md">macOS Guide</a></sub>
    </td>
    <td align="center" valign="top" width="23%">
      <br>
      <img src="docs/downloads/android.svg" width="56" alt=""><br>
      <strong>Android v8.0.0</strong><br>
      <sub>8.0+ · Phone, Tablet &amp; TV</sub><br><br>
      <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-android-arm64-v8a.apk"><img src="docs/downloads/download.svg" width="148" alt="Download Spotirs for Android"></a>
      <br><br>
      <b>ARM64</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-android-arm64-v8a.apk">arm64-v8a</a><br>
      <b>ARMv7</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-android-armeabi-v7a.apk">armeabi-v7a</a><br>
      <b>x86_64</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-android-x86_64.apk">x86_64</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-android-x86.apk">x86</a><br>
      <b>Universal</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-android-universal.apk">All ABIs</a><br><br>
      <sub>Portrait · Landscape · Leanback TV</sub>
    </td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/velkchor/spotirs/releases/tag/v8.0.0"><strong>Spotirs 8.0.0</strong></a>
  &nbsp;·&nbsp; <a href="https://github.com/velkchor/spotirs/releases/download/v8.0.0/SHA256SUMS.txt">SHA-256 checksums</a>
</p>

<details>
<summary><strong>Linux terminal one-liners</strong> · Debian/Ubuntu, Fedora, Arch, AppImage, Portable (x86_64 &amp; ARM64)</summary>

**Ubuntu 24.04+ / Debian 13+ / Linux Mint / Pop!_OS**

```sh
# x86_64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs_8.0.0_amd64.deb && sudo apt install ./spotirs_8.0.0_amd64.deb

# ARM64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs_8.0.0_arm64.deb && sudo apt install ./spotirs_8.0.0_arm64.deb
```

**Fedora / RHEL / Rocky / openSUSE**

```sh
# x86_64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-1.x86_64.rpm && sudo dnf install ./spotirs-8.0.0-1.x86_64.rpm

# ARM64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-1.aarch64.rpm && sudo dnf install ./spotirs-8.0.0-1.aarch64.rpm
```

**Arch Linux / Manjaro / EndeavourOS / CachyOS**

```sh
# x86_64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-1-x86_64.pkg.tar.zst && sudo pacman -U ./spotirs-8.0.0-1-x86_64.pkg.tar.zst

# ARM64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v8.0.0/spotirs-8.0.0-1-aarch64.pkg.tar.zst && sudo pacman -U ./spotirs-8.0.0-1-aarch64.pkg.tar.zst
```

**AppImage (Any distro — no root required)**

```sh
# x86_64
curl -fLo Spotirs.AppImage https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-x86_64.AppImage && chmod +x Spotirs.AppImage && ./Spotirs.AppImage

# ARM64
curl -fLo Spotirs.AppImage https://github.com/velkchor/spotirs/releases/download/v8.0.0/Spotirs-8.0.0-aarch64.AppImage && chmod +x Spotirs.AppImage && ./Spotirs.AppImage
```

**Portable archive (`install.sh` per-user setup)**

```sh
# Extract spotirs-8.0.0-linux-x86_64.tar.gz (or aarch64) and run:
./install.sh
```

See [LINUX.md](LINUX.md) for runtime dependencies and local build steps.

</details>
<!-- downloads:end -->

## Package Managers

Verified manifests with up-to-date SHA-256 hashes are included in [`packaging/`](packaging/):

<table>
  <tr>
    <td width="50%" valign="top">
      <strong>Scoop (Windows — Instant)</strong>
      <pre lang="powershell">scoop install https://raw.githubusercontent.com/velkchor/spotirs/main/packaging/scoop/spotirs.json</pre>
      <strong>winget (Windows)</strong>
      <pre lang="powershell">winget install -m .\packaging\winget
# winget install velkchor.Spotirs</pre>
    </td>
    <td width="50%" valign="top">
      <strong>AUR (Arch / Manjaro — <code>spotirs-bin</code>)</strong>
      <pre lang="sh">cd packaging/aur && makepkg -si
# yay -S spotirs-bin</pre>
      <strong>Flatpak (Linux)</strong>
      <pre lang="sh">flatpak-builder --user --install --force-clean build-dir packaging/flatpak/io.github.velkchor.Spotirs.yml</pre>
    </td>
  </tr>
</table>

---

## Comparison

| Capability | Spotirs (Native Rust) | Official Spotify Client |
| :--- | :--- | :--- |
| **Runtime & GPU** | Native Rust + `wgpu` GPU UI (30 / 60 / 144 / **Unlimited** FPS + Auto Game Mode Eco 30 FPS) | Electron / Chromium wrapper |
| **Themes & Layout** | 30 Aeri themes + full surface, blur, glow, radius, font, sidebar & bar controls | Fixed dark theme |
| **Listening Stats** | Instant Wrapped (Daily / Weekly / Monthly / Yearly / All-time) | Annual Wrapped only |
| **Scrobbling** | Built-in Last.fm & ListenBrainz (Now Playing + Scrobble) | External tools required |
| **Playlist Maintenance** | One-click Deduplicator + `.json` / `.m3u8` / `.csv` Backup & Restore | Manual only |
| **Equalizer & DSP** | 6/12-band Pro EQ, live FFT spectrum, auto preamp, limiter & 7 effects | Basic 6-band EQ |
| **Multi-Account &amp; Offline** | Instant multi-account switcher + permanent offline cache | Single active session, restricted cache |
| **Lyrics &amp; OBS Streaming** | Dual-language translated lyrics + romanization + built-in `localhost:9999/overlay` | Single-language lyrics, no OBS server |
| **Localization** | 81 world languages with OS + Spotify market auto-sync &amp; live filter | Limited language set |
| **Social &amp; Remote** | Serverless **Listen Together** WebSocket rooms + live chat + Twitch/Kick `!sr` bot | External Jam / no built-in chat |
| **Desktop Ergonomics** | System tray menu, customizable global hotkeys &amp; Windows Taskbar Thumbnail Toolbar | Limited tray / fixed keys |
| **Audio Engine Extras** | 0–12s equal-power crossfade, gapless, EBU R128 loudness, AutoEQ headphone profiles | Basic crossfade only |
| **Updates &amp; Security** | SHA-256 verified in-app updater + `SHA256SUMS.txt` on every release | Heavy background updater |

---

## SHA-256 Verification

Every release ships a unified `SHA256SUMS.txt` covering all 16 Windows and Linux builds. Spotirs's built-in updater verifies SHA-256 automatically before applying any update.

```sh
# Linux
curl -fLO https://github.com/velkchor/spotirs/releases/latest/download/SHA256SUMS.txt
sha256sum -c --ignore-missing SHA256SUMS.txt
```

```powershell
# Windows (PowerShell)
Get-FileHash .\Spotirs-8.0.0-windows-x86_64-Setup.exe -Algorithm SHA256
```

## Keyboard Shortcuts & Building from Source

<details>
<summary><strong>Keyboard shortcuts</strong></summary>

| Shortcut | Action |
| :--- | :--- |
| `Space` | Play / Pause |
| `Ctrl` + `←` / `→` | Previous / Next track |
| `Ctrl` + `↑` / `↓` | Volume up / down |
| `Ctrl` + `F` or `Ctrl` + `K` | Focus Search |
| `L` | Toggle Synced Lyrics |
| `Q` | Toggle Queue |
| `M` | Mute / Unmute |
| `F11` | Cinema Fullscreen |
| `Esc` | Close active overlay / pane |

</details>

<details>
<summary><strong>Build from source (Windows &amp; Linux)</strong></summary>

Requires Rust (edition 2021):
- **Windows**: MSVC toolchain and Windows SDK
- **Linux**: `libasound2-dev`, `libssl-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libvulkan-dev`, `libzstd-dev`, `zlib1g-dev`, `pkg-config`

```sh
cargo build --release --workspace
cargo test --offline --workspace
```

</details>

## Data & Privacy

Tokens, listening stats, playlist backups, and preferences are stored strictly locally and never leave your machine (legacy `rustify` data migrates automatically on first launch):

- **Windows**: `%LOCALAPPDATA%\spotirs`
- **Linux**: `~/.local/share/spotirs` (`$XDG_DATA_HOME/spotirs`)

## Contributors

- **[velkchor](https://github.com/velkchor)** — Creator & maintainer
- **Gemini** (Google DeepMind) — Engineering & UI co-author
- **Claude** (Anthropic) — Engineering co-author

## License & Third-Party Notices

Licensed under [MIT](LICENSE). Spotirs is an independent open-source project and is not affiliated with Spotify AB. The compiled binary embeds clean-room PlayPlay resources from [SpotiRip-Lossless](https://github.com/mcbabel/SpotiRip-Lossless) under CC BY-NC-SA 4.0; see [`crates/spotirs-core/src/playplay/data/NOTICE.md`](crates/spotirs-core/src/playplay/data/NOTICE.md).
