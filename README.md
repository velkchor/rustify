<p align="center">
  <img src="assets/spotirs_logo.png" width="108" alt="Spotirs logo">
</p>

<h1 align="center">Spotirs — Native Rust Spotify Desktop Client</h1>

<p align="center">
  <strong>The ultra-fast, zero-Electron open-source Spotify client written in Rust — 30 Aeri themes, Instant Wrapped + Last.fm/ListenBrainz scrobbling, Playlist Deduplicator &amp; Backups, 12-band Pro EQ, offline downloads, and 20 languages.</strong>
</p>

<p align="center">
  <a href="https://github.com/velkchor/spotirs/stargazers"><img src="https://img.shields.io/github/stars/velkchor/spotirs?style=flat-square&color=2EE89B&label=stars" alt="GitHub stars"></a>
  <a href="https://github.com/velkchor/spotirs/releases/latest"><img src="https://img.shields.io/github/v/release/velkchor/spotirs?style=flat-square&label=release&color=38BDF8" alt="Latest release"></a>
  <a href="https://github.com/velkchor/spotirs/releases"><img src="https://img.shields.io/github/downloads/velkchor/spotirs/total?style=flat-square&label=downloads&color=8B5CF6" alt="Total downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-5A67D8?style=flat-square" alt="Platforms: Windows, Linux">
  <img src="https://img.shields.io/badge/arch-x86__64%20%7C%20ARM64-2EA043?style=flat-square" alt="Architectures: x86_64, ARM64">
  <img src="https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust 2021">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/velkchor/spotirs?style=flat-square" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a>
  &nbsp;·&nbsp;
  <a href="#package-managers">Package Managers</a>
  &nbsp;·&nbsp;
  <a href="#why-choose-spotirs">Why Spotirs?</a>
  &nbsp;·&nbsp;
  <a href="#sha-256-verification">SHA-256 Verification</a>
  &nbsp;·&nbsp;
  <a href="LINUX.md">Linux Guide</a>
</p>

<p align="center">
  <img src="docs/screenshots/home.png" alt="Spotirs Liquid Glass home screen" width="100%">
</p>

> **Spotirs** (`Spotify` + `.rs`) is a lightweight, zero-Electron **Spotify desktop alternative built in Rust** (`wgpu` + `cpal` + native Ogg Vorbis / FLAC playback). It is an independent open-source project and is not affiliated with Spotify AB. No Electron, no Chromium, and no official Spotify client installation required.

## Why Choose Spotirs?

| Feature | Spotirs (Native Rust) | Official Electron Client |
| --- | --- | --- |
| **Engine & UI** | Native Rust + `wgpu` 60 FPS GPU UI | Chromium / Electron web wrapper |
| **30 Aeri Themes & Customization** | 30 deeply styled Aeri themes with miniature preview cards, HSV accent picker, surface/blur/glow/corner/font/sidebar/bar controls | Fixed dark theme |
| **Instant Wrapped & Scrobbling** | Daily / Weekly / Monthly / Yearly / All-time local stats, 24h rhythm, streak + built-in Last.fm & ListenBrainz scrobbling | Wrapped once a year only |
| **Playlist Power Tools** | One-click Duplicate Cleaner (exact URI + re-release detection) & `.json` / `.m3u8` / `.csv` Backup & Restore | Manual only |
| **Audio & Pro EQ** | 6/12-band Basic & Pro EQ, live spectrum, auto preamp, limiter & 7 DSP effects | Basic 6-band EQ |
| **Offline Downloads & 20 Languages** | Permanent offline track/playlist cache + 20 languages with OS & Spotify market auto-sync | Restricted |
| **Packaging & Auto-Updates** | Windows (`x64`/`ARM64`), Linux (`DEB`/`RPM`/`Arch`/`AppImage`/`tar.gz`), `winget`, `Scoop`, `AUR`, `Flatpak` + SHA-256 verified in-app updater | Heavy updater |

## Package Managers

Ready-to-use manifests live under [`packaging/`](packaging/) for fast installation on Windows and Linux:

**Windows (`winget`)**
```powershell
# Using the bundled manifest (or once merged into winget-pkgs):
winget install -m .\packaging\winget
# winget install velkchor.Spotirs
```

**Windows (`Scoop`)**
```powershell
scoop install https://raw.githubusercontent.com/velkchor/spotirs/main/packaging/scoop/spotirs.json
```

**Arch Linux / Manjaro / EndeavourOS (`AUR` — `spotirs-bin`)**
```sh
# Install directly from the bundled PKGBUILD:
cd packaging/aur && makepkg -si
# Or via AUR helper once published:
# yay -S spotirs-bin
```

**Linux (`Flatpak`)**
```sh
flatpak-builder --user --install --force-clean build-dir packaging/flatpak/io.github.velkchor.Spotirs.yml
flatpak run io.github.velkchor.Spotirs
```

## Download

<!-- downloads:start -->
<table align="center">
  <tr>
    <td align="center" valign="top" width="44%">
      <br>
      <img src="docs/downloads/windows.svg" width="60" alt=""><br>
      <strong>Windows</strong><br>
      <sub>x64 · Setup</sub><br><br>
      <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-windows-x86_64-Setup.exe"><img src="docs/downloads/download.svg" width="154" alt="Download Spotirs for Windows"></a>
      <br><br>
      <b>Setup Installer</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-windows-x86_64-Setup.exe">x64</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-windows-arm64-Setup.exe">ARM64</a><br>
      <b>Portable EXE</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-windows-x86_64.exe">x64</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-windows-arm64.exe">ARM64</a><br><br>
      <a href="#windows-installation">How to install</a>
    </td>
    <td align="center" valign="top" width="56%">
      <br>
      <img src="docs/downloads/linux.svg" width="60" alt=""><br>
      <strong>Linux</strong><br>
      <sub>x86_64 &amp; ARM64 (aarch64) · glibc 2.39+</sub><br><br>
      <b>Ubuntu / Debian / Mint / Pop!_OS</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs_0.2.0_amd64.deb">x64 DEB</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs_0.2.0_arm64.deb">ARM64 DEB</a><br>
      <b>Fedora / RHEL / openSUSE</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-1.x86_64.rpm">x64 RPM</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-1.aarch64.rpm">ARM64 RPM</a><br>
      <b>Arch / Manjaro / EndeavourOS</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-1-x86_64.pkg.tar.zst">x64 PKG</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-1-aarch64.pkg.tar.zst">ARM64 PKG</a><br>
      <b>Universal (All Distros)</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-x86_64.AppImage">x64 AppImage</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-aarch64.AppImage">ARM64 AppImage</a><br>
      <b>Portable + install.sh</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-linux-x86_64.tar.gz">x64 tar.gz</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-linux-aarch64.tar.gz">ARM64 tar.gz</a><br>
      <b>Standalone Binary</b> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-linux-x86_64">x64</a> · <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-linux-aarch64">ARM64</a>
    </td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/velkchor/spotirs/releases/tag/v0.2.0">Spotirs 0.2.0</a>
  &nbsp;·&nbsp; <a href="https://github.com/velkchor/spotirs/releases/download/v0.2.0/SHA256SUMS.txt">SHA-256 checksums</a>
</p>

<details>
<summary><strong>Linux terminal commands</strong> · Download and install by distribution (x86_64 &amp; ARM64)</summary>

Choose your distribution and architecture. All packages add Spotirs to your application menu; AppImage runs directly from any folder.

**Ubuntu 24.04+ / Debian 13+ / Linux Mint / Pop!_OS**

```sh
# x86_64 (64-bit PC)
curl -fLO https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs_0.2.0_amd64.deb &&
sudo apt install ./spotirs_0.2.0_amd64.deb

# ARM64 (Raspberry Pi 4/5, ARM laptops)
curl -fLO https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs_0.2.0_arm64.deb &&
sudo apt install ./spotirs_0.2.0_arm64.deb
```

**Fedora / RHEL / Rocky / openSUSE**

```sh
# x86_64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-1.x86_64.rpm &&
sudo dnf install ./spotirs-0.2.0-1.x86_64.rpm

# ARM64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-1.aarch64.rpm &&
sudo dnf install ./spotirs-0.2.0-1.aarch64.rpm
```

**Arch Linux / Manjaro / EndeavourOS / CachyOS**

```sh
# x86_64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-1-x86_64.pkg.tar.zst &&
sudo pacman -U ./spotirs-0.2.0-1-x86_64.pkg.tar.zst

# ARM64
curl -fLO https://github.com/velkchor/spotirs/releases/download/v0.2.0/spotirs-0.2.0-1-aarch64.pkg.tar.zst &&
sudo pacman -U ./spotirs-0.2.0-1-aarch64.pkg.tar.zst
```

**AppImage (Any distro — no root required)**

```sh
# x86_64
curl -fLo Spotirs.AppImage https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-x86_64.AppImage &&
chmod +x Spotirs.AppImage && ./Spotirs.AppImage

# ARM64
curl -fLo Spotirs.AppImage https://github.com/velkchor/spotirs/releases/download/v0.2.0/Spotirs-0.2.0-aarch64.AppImage &&
chmod +x Spotirs.AppImage && ./Spotirs.AppImage
```

**Portable archive (`install.sh` per-user setup)**

```sh
# Extract spotirs-0.2.0-linux-x86_64.tar.gz (or aarch64) and run:
./install.sh
```

See the [Linux guide](LINUX.md) for runtime dependencies and build instructions.

</details>
<!-- downloads:end -->

## Screenshots

<table>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/don-toliver.png" alt="Artist page — Don Toliver">
      <br>
      <sub><b>Artist &amp; Cinema Views</b> — top tracks, albums, singles, bios, synced lyrics, and playlist membership badges</sub>
    </td>
    <td width="50%">
      <img src="docs/screenshots/equalizer.png" alt="Equalizer — 12-band Pro mode with DSP effects">
      <br>
      <sub><b>Pro Equalizer &amp; DSP</b> — 6/12 bands, custom presets, auto preamp, live spectrum, Underwater / Lo-Fi / Reverb / Chorus / Echo</sub>
    </td>
  </tr>
</table>

## SHA-256 Verification

Every release publishes a verified `SHA256SUMS.txt` manifest covering all Windows and Linux packages across every supported architecture. Spotirs's built-in updater also verifies SHA-256 automatically before applying any update.

**Linux:**
```sh
curl -fLO https://github.com/velkchor/spotirs/releases/latest/download/SHA256SUMS.txt
sha256sum -c --ignore-missing SHA256SUMS.txt
```

**Windows (PowerShell):**
```powershell
Get-FileHash .\Spotirs-0.2.0-windows-x86_64-Setup.exe -Algorithm SHA256
# Compare with the matching entry in SHA256SUMS.txt
```

## Features

- **Native Rust Audio Engine**: Incremental playback of Ogg Vorbis, FLAC, and local files with disk cache and ultra-low memory footprint;
- **30 Deeply Customized Aeri Themes**: Includes all 30 Aeri themes (`Aeri`, `Classic`, `Apple Music`, `Apple Music Refine`, `AppleTify`, `Burn`, `Clarity`, `Colorful Vocals`, `Darky`, `Dynamic Background`, `Even Better Lyrics Plus`, `Expressive`, `Fluent`, `Glassy Blur`, `Lucid`, `Lyric Glow`, `Material 3`, `Minimal`, `Minimalism Music`, `ModernPlayer`, `Opacity Based Karaoke`, `reCover`, `Spicy for YouTube Music`, `Spinning Record`, `Spotifont`, `Spotlight`, `Sustain`, `EqualTweaks`, `Better-YTM`, `YouTube TV`) with live miniature UI preview cards plus full per-control customization;
- **Instant Wrapped & Scrobbling**: Real-time local listening stats (Daily, Weekly, Monthly, Yearly, All-time — top artists, top tracks, 24h listening rhythm, day streak) paired with native **Last.fm** and **ListenBrainz** scrobbling;
- **Playlist Deduplicator & Backup/Restore**: Scan playlists for exact and re-release duplicates and remove them in one click; export/backup playlists to `.json`, `.m3u8`, or `.csv` and restore any backup straight back into Spotify;
- **Offline Downloads**: One-click permanent downloads for individual tracks and entire playlists with automatic offline session fallback;
- **20 Languages with Auto-Detection**: Detects your OS and Spotify account locale automatically and forwards `Accept-Language` to Spotify;
- **Pro Equalizer & DSP**: 6-band Basic / 12-band Pro EQ, presets, auto preamp, limiter, live spectrum analyzer, and 7 effects (Underwater, Underwater Wave, Lo-Fi, Telephone, Echo, Chorus, Reverb);
- **Ecosystem Integrations**: Discord Rich Presence, system media keys (SMTC on Windows, MPRIS2 on Linux), Spotify DJ, and Spotify Connect (beta);
- **Zero-Glitch In-App Auto-Updater**: Checks `https://github.com/velkchor/spotirs/releases/latest`, downloads the exact build for your OS & CPU architecture, verifies SHA-256 against `SHA256SUMS.txt`, cleanly releases the tray & single-instance lock, and relaunches automatically.

## Discord Rich Presence

Open the Discord desktop app and enable **Settings → Discord Rich Presence → Share listening activity** in Spotirs. The **GitHub** button opens the [Spotirs repository](https://github.com/velkchor/spotirs).

## Windows installation

Run the portable `.exe` directly, install via **winget** / **Scoop**, or use **Setup** (`x64` or `ARM64`) to install Spotirs for your Windows account (`%LOCALAPPDATA%\Programs\Spotirs`).

## Platforms

| OS | Architectures | Packages |
| --- | --- | --- |
| Windows | `x86_64` (x64), `arm64` | Per-user `Setup.exe`, Portable `.exe`, `winget`, `Scoop` |
| Linux (glibc 2.39+) | `x86_64` (`amd64`), `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (`install.sh`), standalone binary, `AUR` (`spotirs-bin`), `Flatpak` |

## Building from source

You need Rust (edition 2021) and the system audio/graphics libraries:

- Linux: `libasound2-dev`, `libssl-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libvulkan-dev`, `libzstd-dev`, `zlib1g-dev`, `pkg-config`;
- Windows: MSVC toolchain and Windows SDK.

```sh
cargo build --release --workspace
cargo test --offline --workspace
```

## Data and privacy

Tokens, stats, playlist backups, and settings are stored locally and never committed:

- Windows: `%LOCALAPPDATA%\spotirs` (auto-migrates from legacy `rustify`)
- Linux: `~/.local/share/spotirs` (`$XDG_DATA_HOME/spotirs`)

## License and third-party resources

The project code is licensed under [MIT](LICENSE). The binary embeds clean-room PlayPlay resources from [SpotiRip-Lossless](https://github.com/mcbabel/SpotiRip-Lossless), licensed under CC BY-NC-SA 4.0; see `crates/spotirs-core/src/playplay/data/NOTICE.md` for details.
