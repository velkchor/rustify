# Spotirs for Linux

Download a package for `x86_64` or `arm64` (`aarch64`) from [Releases](https://github.com/velkchor/spotirs/releases/latest).
See the [installation commands](https://github.com/velkchor/spotirs#download) for Debian/Ubuntu, Fedora, Arch (including AUR `spotirs-bin`), Flatpak, AppImage, and SHA-256 verification.

## Building from source

You need Rust (edition 2021), `pkg-config`, and the development packages:

```sh
sudo apt install build-essential pkg-config libasound2-dev libssl-dev \
  libxkbcommon-dev libwayland-dev libx11-dev libvulkan-dev libzstd-dev zlib1g-dev
cargo build --locked --release --workspace
./target/release/Spotirs
```

Prebuilt packages are published to GitHub Releases by
`.github/workflows/release.yml`. You can also build them locally:

```sh
sudo apt install rpm libarchive-tools file curl zstd
bash scripts/package-linux.sh
# outputs in dist/linux: .deb, .rpm, Arch .pkg.tar.zst, AppImage, .tar.gz,
# raw binary for the in-app updater, and SHA256SUMS.txt
```

## Runtime dependencies (Ubuntu/Debian)

```sh
sudo apt install libasound2t64 libssl3t64 libxkbcommon0 libwayland-client0 \
  libx11-6 libvulkan1 libzstd1 zlib1g zenity xdg-utils
```

## Data

Settings, session, listening stats, playlist backups, and cache: `~/.local/share/spotirs` (`$XDG_DATA_HOME/spotirs`). Existing `rustify` data migrates automatically on first launch.
Login uses the in-app OAuth device flow.

## What works

- catalog, search, library, playlists, likes, queue, autoplay, and lyrics;
- Instant Wrapped local statistics + Last.fm / ListenBrainz scrobbling;
- Playlist Deduplicator & `.json` / `.m3u8` / `.csv` backup/restore;
- 30 deeply customized Aeri themes + full UI appearance controls;
- Spotify Connect (beta): control playback and switch devices from the player bar;
- Ogg/FLAC/local file playback via ALSA (`cpal`);
- Basic/Pro equalizer and effects Underwater, Underwater Wave, Lo-Fi, Telephone, Echo, Chorus, Reverb;
- glass UI (Vulkan via wgpu, Wayland/X11 via winit);
- media keys and headphone controls via MPRIS2 (`org.mpris.MediaPlayer2.spotirs`);
- opening links via `xdg-open` and file/folder picking via `zenity`/`kdialog`;
- Discord Rich Presence via Unix sockets (`$XDG_RUNTIME_DIR`/`$TMPDIR`/`/tmp`).

## Limitations

- Canvas video (MP4) is not decoded yet (stub instead of Windows Media Foundation);
- Widevine / MP4 video tracks are not supported;
- CI packages are built on Ubuntu 24.04 (glibc ≥ 2.39); local builds require the glibc of the build distribution.
