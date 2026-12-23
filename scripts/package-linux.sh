#!/bin/bash
# Builds Linux release assets (deb, rpm, Arch package, AppImage, tar.gz and a
# raw binary for the in-app updater) for x86_64 or aarch64, with SHA-256
# generation and verification. Works on Ubuntu/Debian runners.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="${VERSION:-$(grep '^version = "' "$ROOT/Cargo.toml" | head -1 | cut -d'"' -f2)}"
GLIBC_MIN="${GLIBC_MIN:-2.39}"
ARCH="${ARCH:-$(uname -m)}"
case "$ARCH" in
    x86_64|amd64)
        ARCH="x86_64"
        DEB_ARCH="amd64"
        RPM_ARCH="x86_64"
        PACMAN_ARCH="x86_64"
        APPIMAGE_ARCH="x86_64"
        ;;
    aarch64|arm64)
        ARCH="aarch64"
        DEB_ARCH="arm64"
        RPM_ARCH="aarch64"
        PACMAN_ARCH="aarch64"
        APPIMAGE_ARCH="aarch64"
        ;;
    *)
        echo "Unsupported Linux architecture: $ARCH" >&2
        exit 1
        ;;
esac

TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
BIN="${1:-$TARGET/release/Spotirs}"
CLI="${2:-$TARGET/release/spotirs-cli}"
OUT="${OUT:-$ROOT/dist/linux}"

test -f "$BIN" || { echo "missing binary: $BIN"; exit 1; }
test -f "$CLI" || { echo "missing CLI: $CLI"; exit 1; }
mkdir -p "$OUT"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
COMMON="$WORK/common"
mkdir -p "$COMMON/usr/bin" "$COMMON/usr/share/applications" \
         "$COMMON/usr/share/icons/hicolor/512x512/apps" \
         "$COMMON/usr/share/doc/spotirs"

install -m 755 "$BIN" "$COMMON/usr/bin/Spotirs"
install -m 755 "$CLI" "$COMMON/usr/bin/spotirs-cli"
strip --strip-unneeded "$COMMON/usr/bin/Spotirs" "$COMMON/usr/bin/spotirs-cli" 2>/dev/null || true
install -m 755 "$COMMON/usr/bin/Spotirs" "$OUT/Spotirs-${VERSION}-linux-${ARCH}"
install -m 644 "$ROOT/assets/spotirs_logo.png" "$COMMON/usr/share/icons/hicolor/512x512/apps/spotirs.png"
install -m 644 "$ROOT/README.md" "$COMMON/usr/share/doc/spotirs/README.md"
install -m 644 "$ROOT/LINUX.md" "$COMMON/usr/share/doc/spotirs/LINUX.md"
install -m 644 "$ROOT/LICENSE" "$COMMON/usr/share/doc/spotirs/LICENSE"
if [ -f "$ROOT/crates/spotirs-core/src/playplay/data/NOTICE.md" ]; then
    install -m 644 "$ROOT/crates/spotirs-core/src/playplay/data/NOTICE.md" "$COMMON/usr/share/doc/spotirs/PLAYPLAY_NOTICE.md"
fi

cat > "$COMMON/usr/share/applications/spotirs.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Spotirs
GenericName=Music Player
Comment=Independent Spotify client
Exec=Spotirs
Icon=spotirs
Terminal=false
Categories=AudioVideo;Audio;Player;
Keywords=music;spotify;player;streaming;
StartupNotify=true
EOF

cat > "$COMMON/usr/share/doc/spotirs/copyright" <<EOF
Spotirs ${VERSION}
Copyright (c) 2026 Spotirs contributors

MIT License (full text in /usr/share/doc/spotirs/LICENSE)

Third-party notices:
The compiled binary embeds PlayPlay clean-room resources derived from
SpotiRip-Lossless (https://github.com/mcbabel/SpotiRip-Lossless), licensed
CC BY-NC-SA 4.0 (https://creativecommons.org/licenses/by-nc-sa/4.0/).
See PLAYPLAY_NOTICE.md.
EOF

# Debian / Ubuntu
cp -a "$COMMON" "$WORK/deb"
mkdir -p "$WORK/deb/DEBIAN"
SIZE=$(du -sk "$COMMON" | cut -f1)
cat > "$WORK/deb/DEBIAN/control" <<EOF
Package: spotirs
Version: ${VERSION}
Section: sound
Priority: optional
Architecture: ${DEB_ARCH}
Maintainer: Spotirs <spotirs@localhost>
Installed-Size: ${SIZE}
Depends: libc6 (>= ${GLIBC_MIN}), libasound2t64, libssl3t64, libgcc-s1, libzstd1, zlib1g, libxkbcommon0, libx11-6, libwayland-client0, libvulkan1
Recommends: xdg-utils, zenity | kdialog, mesa-vulkan-drivers
Description: Independent Spotify client with Liquid Glass UI
 Spotirs is a native Spotify client built in Rust with its own playback engine.
 It supports browsing, search, library, playlists, offline downloads, queue/autoplay,
 lyrics, 20 languages, equalizer with effects, local files and Discord Rich Presence.
EOF
dpkg-deb --build --root-owner-group "$WORK/deb" "$OUT/spotirs_${VERSION}_${DEB_ARCH}.deb" >/dev/null

# RPM
mkdir -p "$WORK/rpm-src/spotirs-${VERSION}" "$WORK/rpmbuild/SPECS" "$WORK/rpmbuild/SOURCES"
cp -a "$COMMON/." "$WORK/rpm-src/spotirs-${VERSION}/"
tar -C "$WORK/rpm-src" -czf "$WORK/rpmbuild/SOURCES/spotirs-${VERSION}.tar.gz" "spotirs-${VERSION}"
cat > "$WORK/rpmbuild/SPECS/spotirs.spec" <<EOF
%global debug_package %{nil}
Name: spotirs
Version: ${VERSION}
Release: 1
Summary: Independent Spotify client with Liquid Glass UI
License: MIT AND CC-BY-NC-SA-4.0
BuildArch: ${RPM_ARCH}
Source0: %{name}-%{version}.tar.gz
Requires: glibc >= ${GLIBC_MIN}, alsa-lib, openssl-libs, libgcc, zstd, zlib, libxkbcommon, libX11, wayland-client, vulkan-loader
%description
Spotirs is a native Spotify client built in Rust with its own playback engine.
It supports browsing, search, library, playlists, offline downloads, queue/autoplay,
lyrics, 20 languages, equalizer with effects, local files and Discord Rich Presence.
%prep
%setup -q
%build
%install
mkdir -p %{buildroot}/usr/bin %{buildroot}/usr/share/applications %{buildroot}/usr/share/icons/hicolor/512x512/apps %{buildroot}/usr/share/doc/spotirs
install -m 0755 usr/bin/Spotirs %{buildroot}/usr/bin/Spotirs
install -m 0755 usr/bin/spotirs-cli %{buildroot}/usr/bin/spotirs-cli
install -m 0644 usr/share/applications/spotirs.desktop %{buildroot}/usr/share/applications/spotirs.desktop
install -m 0644 usr/share/icons/hicolor/512x512/apps/spotirs.png %{buildroot}/usr/share/icons/hicolor/512x512/apps/spotirs.png
cp -a usr/share/doc/spotirs/. %{buildroot}/usr/share/doc/spotirs/
%files
/usr/bin/Spotirs
/usr/bin/spotirs-cli
/usr/share/applications/spotirs.desktop
/usr/share/icons/hicolor/512x512/apps/spotirs.png
/usr/share/doc/spotirs
%changelog
* Tue Dec 22 2026 Spotirs <spotirs@localhost> - ${VERSION}-1
- Spotirs ${VERSION} (${RPM_ARCH})
EOF
rpmbuild --define "_topdir $WORK/rpmbuild" -bb "$WORK/rpmbuild/SPECS/spotirs.spec" > "$WORK/rpmbuild.log" 2>&1 || { tail -60 "$WORK/rpmbuild.log"; exit 1; }
cp "$(find "$WORK/rpmbuild/RPMS" -name '*.rpm' | head -1)" "$OUT/spotirs-${VERSION}-1.${RPM_ARCH}.rpm"

# Portable tar.gz with per-user install.sh setup script
mkdir -p "$WORK/tar/spotirs-${VERSION}-linux-${ARCH}"
cp "$COMMON/usr/bin/Spotirs" "$COMMON/usr/bin/spotirs-cli" "$ROOT/assets/spotirs_logo.png" \
   "$ROOT/README.md" "$ROOT/LINUX.md" "$ROOT/LICENSE" "$COMMON/usr/share/doc/spotirs/copyright" \
   "$WORK/tar/spotirs-${VERSION}-linux-${ARCH}/"
if [ -f "$COMMON/usr/share/doc/spotirs/PLAYPLAY_NOTICE.md" ]; then
    cp "$COMMON/usr/share/doc/spotirs/PLAYPLAY_NOTICE.md" "$WORK/tar/spotirs-${VERSION}-linux-${ARCH}/"
fi
cat > "$WORK/tar/spotirs-${VERSION}-linux-${ARCH}/install.sh" <<'EOF'
#!/bin/sh
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
PREFIX="${PREFIX:-$HOME/.local}"
BIN="$PREFIX/bin"
DATA="${XDG_DATA_HOME:-$PREFIX/share}"
mkdir -p "$BIN" "$DATA/applications" "$DATA/icons/hicolor/512x512/apps"
install -m 755 "$DIR/Spotirs" "$BIN/Spotirs"
install -m 755 "$DIR/spotirs-cli" "$BIN/spotirs-cli"
install -m 644 "$DIR/spotirs_logo.png" "$DATA/icons/hicolor/512x512/apps/spotirs.png"
cat > "$DATA/applications/spotirs.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Spotirs
Comment=Independent Spotify client
Exec="$BIN/Spotirs"
Icon=spotirs
Terminal=false
Categories=AudioVideo;Audio;Player;
StartupNotify=true
DESKTOP
chmod 644 "$DATA/applications/spotirs.desktop"
echo "Installed: $BIN/Spotirs"
EOF
chmod 755 "$WORK/tar/spotirs-${VERSION}-linux-${ARCH}/Spotirs" "$WORK/tar/spotirs-${VERSION}-linux-${ARCH}/spotirs-cli" "$WORK/tar/spotirs-${VERSION}-linux-${ARCH}/install.sh"
tar -C "$WORK/tar" -czf "$OUT/spotirs-${VERSION}-linux-${ARCH}.tar.gz" "spotirs-${VERSION}-linux-${ARCH}"

# AppImage
APPDIR="$WORK/AppDir"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/512x512/apps" "$APPDIR/usr/share/doc/spotirs"
cp -a "$COMMON/." "$APPDIR/"
cp "$COMMON/usr/share/applications/spotirs.desktop" "$APPDIR/spotirs.desktop"
cp "$ROOT/assets/spotirs_logo.png" "$APPDIR/spotirs.png"
cp "$ROOT/assets/spotirs_logo.png" "$APPDIR/.DirIcon"
printf '#!/bin/sh\nset -e\nHERE="$(dirname "$(readlink -f "$0")")"\nexec "$HERE/usr/bin/Spotirs" "$@"\n' > "$APPDIR/AppRun"
chmod 755 "$APPDIR/AppRun"
TOOLS="${TOOLS:-$ROOT/dist/.cache-tools}"
mkdir -p "$TOOLS"
APPIMAGETOOL="${APPIMAGETOOL:-$TOOLS/appimagetool-${APPIMAGE_ARCH}.AppImage}"
if [ ! -x "$APPIMAGETOOL" ]; then
    curl -L --fail --retry 3 -m 180 -o "$APPIMAGETOOL" \
        "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-${APPIMAGE_ARCH}.AppImage"
    chmod +x "$APPIMAGETOOL"
fi
ARCH="${APPIMAGE_ARCH}" APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream "$APPDIR" "$OUT/Spotirs-${VERSION}-${APPIMAGE_ARCH}.AppImage" > "$WORK/appimagetool.log" 2>&1 || { cat "$WORK/appimagetool.log"; exit 1; }

# Arch Linux
AROOT="$WORK/arch"
mkdir -p "$AROOT/usr/bin" "$AROOT/usr/share/applications" "$AROOT/usr/share/icons/hicolor/512x512/apps" "$AROOT/usr/share/doc/spotirs"
cp "$COMMON/usr/bin/Spotirs" "$COMMON/usr/bin/spotirs-cli" "$AROOT/usr/bin/"
cp "$COMMON/usr/share/applications/spotirs.desktop" "$AROOT/usr/share/applications/"
cp "$COMMON/usr/share/icons/hicolor/512x512/apps/spotirs.png" "$AROOT/usr/share/icons/hicolor/512x512/apps/"
cp -a "$COMMON/usr/share/doc/spotirs/." "$AROOT/usr/share/doc/spotirs/"
BUILDDATE=$(date +%s)
SIZE=$(du -sb "$AROOT" | cut -f1)
cat > "$AROOT/.PKGINFO" <<EOF
# Generated by package script
pkgname = spotirs
pkgbase = spotirs
pkgver = ${VERSION}-1
pkgdesc = Independent Spotify client with Liquid Glass UI
builddate = ${BUILDDATE}
packager = Spotirs <spotirs@localhost>
size = ${SIZE}
arch = ${PACMAN_ARCH}
license = MIT
license = CC-BY-NC-SA-4.0
depend = glibc>=${GLIBC_MIN}
depend = alsa-lib
depend = openssl
depend = gcc-libs
depend = zstd
depend = zlib
depend = libxkbcommon
depend = libx11
depend = wayland
depend = vulkan-icd-loader
optdepend = xdg-utils: open links in browser
optdepend = zenity: folder picker
optdepend = kdialog: folder picker
optdepend = mesa: software Vulkan fallback
EOF
cat > "$AROOT/.BUILDINFO" <<EOF
format = 2
pkgname = spotirs
pkgbase = spotirs
pkgver = ${VERSION}-1
pkgarch = ${PACMAN_ARCH}
packager = Spotirs <spotirs@localhost>
builddate = ${BUILDDATE}
builddir = /build
EOF
(cd "$AROOT" && LC_ALL=C.UTF-8 bsdtar --format=mtree --options='!all,use-set,type,uid,gid,mode,time,size,md5,sha256,link' --uid 0 --gid 0 -czf "$WORK/mtree" .)
mv "$WORK/mtree" "$AROOT/.MTREE"
tar --zstd --numeric-owner --owner=0 --group=0 -cf "$OUT/spotirs-${VERSION}-1-${PACMAN_ARCH}.pkg.tar.zst" -C "$AROOT" .PKGINFO .BUILDINFO .MTREE usr

(
  cd "$OUT"
  sha256sum "spotirs_${VERSION}_${DEB_ARCH}.deb" \
            "spotirs-${VERSION}-1.${RPM_ARCH}.rpm" \
            "spotirs-${VERSION}-1-${PACMAN_ARCH}.pkg.tar.zst" \
            "spotirs-${VERSION}-linux-${ARCH}.tar.gz" \
            "Spotirs-${VERSION}-${APPIMAGE_ARCH}.AppImage" \
            "Spotirs-${VERSION}-linux-${ARCH}" > "SHA256SUMS-linux-${ARCH}.txt"
  sha256sum -c "SHA256SUMS-linux-${ARCH}.txt"
)
ls -lh "$OUT" | tail -14
