<p align="center">
  <img src="assets/rustify_logo.png" width="108" alt="Rustify logo">
</p>

<h1 align="center">Rustify — Native Rust Spotify Desktop Client</h1>

<p align="center">
  <strong>The ultra-fast, lightweight open-source Spotify client written in Rust — custom audio engine, 60 FPS Liquid Glass GPU UI, 12-band Pro Equalizer, offline downloads, 20 languages, synced lyrics &amp; Discord RPC.</strong>
</p>

<p align="center">
  <a href="https://github.com/velkchor/rustify/stargazers"><img src="https://img.shields.io/github/stars/velkchor/rustify?style=flat-square&color=2EE89B&label=stars" alt="GitHub stars"></a>
  <a href="https://github.com/velkchor/rustify/releases/latest"><img src="https://img.shields.io/github/v/release/velkchor/rustify?style=flat-square&label=release&color=38BDF8" alt="Latest release"></a>
  <a href="https://github.com/velkchor/rustify/releases"><img src="https://img.shields.io/github/downloads/velkchor/rustify/total?style=flat-square&label=downloads&color=8B5CF6" alt="Total downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-5A67D8?style=flat-square" alt="Platforms: Windows, Linux">
  <img src="https://img.shields.io/badge/arch-x86__64%20%7C%20ARM64-2EA043?style=flat-square" alt="Architectures: x86_64, ARM64">
  <img src="https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust 2021">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/velkchor/rustify?style=flat-square" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a>
  &nbsp;·&nbsp;
  <a href="#why-rustify">Why Rustify?</a>
  &nbsp;·&nbsp;
  <a href="#sha-256-verification">SHA-256 Verification</a>
  &nbsp;·&nbsp;
  <a href="LINUX.md">Linux Guide</a>
</p>

<p align="center">
  <img src="docs/screenshots/home.png" alt="Rustify Liquid Glass home screen" width="100%">
</p>

> **Rustify** is a lightweight, zero-Electron **Spotify desktop alternative built in Rust** (`wgpu` + `cpal` + native Ogg Vorbis / FLAC playback). It is an independent open-source project and is not affiliated with Spotify AB. No Electron, no Chromium, and no official Spotify client installation required.

## Why Choose Rustify? (Rust Spotify Client vs Official App)

| Feature | Rustify (Native Rust) | Official Electron Client |
| --- | --- | --- |
| **Engine & UI** | Native Rust + `wgpu` Liquid Glass GPU UI | Chromium / Electron web wrapper |
| **Customization** | Full themes, HSV accent picker, glass blur/opacity, corner radius, font scale, window controls | Fixed dark theme |
| **Audio & EQ** | 6/12-band Basic & Pro EQ, live spectrum, auto preamp, limiter & 7 DSP effects | Basic 6-band EQ (mobile only on many setups) |
| **Offline Downloads** | One-click permanent track & playlist offline cache with zero-network playback | Requires official app DRM container |
| **Languages** | 20 languages with automatic OS + Spotify account locale sync | Limited manual switching |
| **Packaging & Security** | Windows (`x64` & `ARM64`) + Linux (`DEB`, `RPM`, `Arch PKG`, `AppImage`, `tar.gz`) with `SHA256SUMS.txt` | Heavy updater |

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

## Download

<!-- downloads:start -->
<table align="center">
  <tr>
    <td align="center" valign="top" width="44%">
      <br>
      <img src="docs/downloads/windows.svg" width="60" alt=""><br>
      <strong>Windows</strong><br>
      <sub>x64 · Setup</sub><br><br>
      <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-windows-x86_64-Setup.exe"><img src="docs/downloads/download.svg" width="154" alt="Download Rustify for Windows"></a>
      <br><br>
      <b>Setup Installer</b> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-windows-x86_64-Setup.exe">x64</a> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-windows-arm64-Setup.exe">ARM64</a><br>
      <b>Portable EXE</b> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-windows-x86_64.exe">x64</a> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-windows-arm64.exe">ARM64</a><br><br>
      <a href="#windows-installation">How to install</a>
    </td>
    <td align="center" valign="top" width="56%">
      <br>
      <img src="docs/downloads/linux.svg" width="60" alt=""><br>
      <strong>Linux</strong><br>
      <sub>x86_64 &amp; ARM64 (aarch64) · glibc 2.39+</sub><br><br>
      <b>Ubuntu / Debian / Mint / Pop!_OS</b> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify_0.1.6_amd64.deb">x64 DEB</a> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify_0.1.6_arm64.deb">ARM64 DEB</a><br>
      <b>Fedora / RHEL / openSUSE</b> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-1.x86_64.rpm">x64 RPM</a> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-1.aarch64.rpm">ARM64 RPM</a><br>
      <b>Arch / Manjaro / EndeavourOS</b> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-1-x86_64.pkg.tar.zst">x64 PKG</a> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-1-aarch64.pkg.tar.zst">ARM64 PKG</a><br>
      <b>Universal (All Distros)</b> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-x86_64.AppImage">x64 AppImage</a> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-aarch64.AppImage">ARM64 AppImage</a><br>
      <b>Portable + install.sh</b> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-linux-x86_64.tar.gz">x64 tar.gz</a> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-linux-aarch64.tar.gz">ARM64 tar.gz</a><br>
      <b>Standalone Binary</b> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-linux-x86_64">x64</a> · <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-linux-aarch64">ARM64</a>
    </td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/velkchor/rustify/releases/tag/v0.1.6">Rustify 0.1.6</a>
  &nbsp;·&nbsp; <a href="https://github.com/velkchor/rustify/releases/download/v0.1.6/SHA256SUMS.txt">SHA-256 checksums</a>
</p>

<details>
<summary><strong>Linux terminal commands</strong> · Download and install by distribution (x86_64 &amp; ARM64)</summary>

Choose your distribution and architecture. All packages add Rustify to your application menu; AppImage runs directly from any folder.

**Ubuntu 24.04+ / Debian 13+ / Linux Mint / Pop!_OS**

```sh
# x86_64 (64-bit PC)
curl -fLO https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify_0.1.6_amd64.deb &&
sudo apt install ./rustify_0.1.6_amd64.deb

# ARM64 (Raspberry Pi 4/5, ARM laptops)
curl -fLO https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify_0.1.6_arm64.deb &&
sudo apt install ./rustify_0.1.6_arm64.deb
```

**Fedora / RHEL / Rocky / openSUSE**

```sh
# x86_64
curl -fLO https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-1.x86_64.rpm &&
sudo dnf install ./rustify-0.1.6-1.x86_64.rpm

# ARM64
curl -fLO https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-1.aarch64.rpm &&
sudo dnf install ./rustify-0.1.6-1.aarch64.rpm
```

**Arch Linux / Manjaro / EndeavourOS / CachyOS**

```sh
# x86_64
curl -fLO https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-1-x86_64.pkg.tar.zst &&
sudo pacman -U ./rustify-0.1.6-1-x86_64.pkg.tar.zst

# ARM64
curl -fLO https://github.com/velkchor/rustify/releases/download/v0.1.6/rustify-0.1.6-1-aarch64.pkg.tar.zst &&
sudo pacman -U ./rustify-0.1.6-1-aarch64.pkg.tar.zst
```

**AppImage (Any distro — no root required)**

```sh
# x86_64
curl -fLo Rustify.AppImage https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-x86_64.AppImage &&
chmod +x Rustify.AppImage && ./Rustify.AppImage

# ARM64
curl -fLo Rustify.AppImage https://github.com/velkchor/rustify/releases/download/v0.1.6/Rustify-0.1.6-aarch64.AppImage &&
chmod +x Rustify.AppImage && ./Rustify.AppImage
```

**Portable archive (`install.sh` per-user setup)**

```sh
# Extract rustify-0.1.6-linux-x86_64.tar.gz (or aarch64) and run:
./install.sh
```

See the [Linux guide](LINUX.md) for runtime dependencies and build instructions.

</details>
<!-- downloads:end -->

## SHA-256 Verification

Every release publishes a verified `SHA256SUMS.txt` manifest covering all Windows and Linux packages across every supported architecture. Rustify's built-in updater also verifies SHA-256 automatically before applying any update.

**Linux:**
```sh
curl -fLO https://github.com/velkchor/rustify/releases/latest/download/SHA256SUMS.txt
sha256sum -c --ignore-missing SHA256SUMS.txt
```

**Windows (PowerShell):**
```powershell
Get-FileHash .\Rustify-0.1.6-windows-x86_64-Setup.exe -Algorithm SHA256
# Compare with the matching entry in SHA256SUMS.txt
```

## Features

- **Native Rust Audio Engine**: Incremental playback of Ogg Vorbis, FLAC, and local files with disk cache and ultra-low memory footprint;
- **Liquid Glass GPU UI**: Powered by `wgpu` with deep theme customization — color presets, custom HSV accent picker, Liquid Glass / Frosted / Solid surfaces, corner roundness, font scale, sidebar side, player bar style, and macOS / Windows 11 window controls;
- **Offline Downloads**: One-click permanent downloads for individual tracks and entire playlists with automatic offline session fallback;
- **20 Languages with Auto-Detection**: Detects your OS and Spotify account locale automatically and forwards `Accept-Language` to Spotify;
- **Pro Equalizer & DSP**: 6-band Basic / 12-band Pro EQ, presets, auto preamp, limiter, live spectrum analyzer, and 7 effects (Underwater, Underwater Wave, Lo-Fi, Telephone, Echo, Chorus, Reverb);
- **Cinema Now Playing Stage**: Widescreen split stage for full-size Artwork & Canvas, synced lyrics, playlist membership badges, and dedicated Podcasts hub;
- **Ecosystem Integrations**: Discord Rich Presence, system media keys (SMTC on Windows, MPRIS2 on Linux), Spotify DJ, and Spotify Connect (beta);
- **Automatic In-App Updates**: Checks `https://github.com/velkchor/rustify/releases/latest`, downloads the exact build for your OS & CPU architecture, verifies SHA-256 against `SHA256SUMS.txt`, and installs seamlessly.

## Discord Rich Presence

Open the Discord desktop app and enable **Settings → Discord Rich Presence → Share listening activity** in Rustify. The **GitHub** button opens the [Rustify repository](https://github.com/velkchor/rustify).

## Windows installation

Run the portable `.exe` directly or use **Setup** (`x64` or `ARM64`) to install Rustify for your Windows account (`%LOCALAPPDATA%\Programs\Rustify`).

## Platforms

| OS | Architectures | Packages |
| --- | --- | --- |
| Windows | `x86_64` (x64), `arm64` | Per-user `Setup.exe` & Portable `.exe` |
| Linux (glibc 2.39+) | `x86_64` (`amd64`), `aarch64` (`arm64`) | `.deb` (Ubuntu/Debian/Mint/Pop!_OS), `.rpm` (Fedora/RHEL/openSUSE), `.pkg.tar.zst` (Arch/Manjaro), `.AppImage` (universal), `.tar.gz` (`install.sh`), standalone binary |

## Building from source

You need Rust (edition 2021) and the system audio/graphics libraries:

- Linux: `libasound2-dev`, `libssl-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libvulkan-dev`, `libzstd-dev`, `zlib1g-dev`, `pkg-config`;
- Windows: MSVC toolchain and Windows SDK.

```sh
cargo build --release --workspace
cargo test --offline --workspace
```

## Data and privacy

Tokens and settings are stored locally and never committed:

- Windows: `%LOCALAPPDATA%\rustify`
- Linux: `~/.local/share/rustify` (`$XDG_DATA_HOME/rustify`)

## License and third-party resources

The project code is licensed under [MIT](LICENSE). The binary embeds clean-room PlayPlay resources from [SpotiRip-Lossless](https://github.com/mcbabel/SpotiRip-Lossless), licensed under CC BY-NC-SA 4.0; see `crates/rustify-core/src/playplay/data/NOTICE.md` for details.
