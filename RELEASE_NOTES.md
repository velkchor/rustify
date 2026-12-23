# Spotirs 0.6.0

## What’s new

- Real native **Rust Android & Android TV engine** (`libspotirs_android.so` via `cargo-ndk`) compiled for all 4 ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) with persistent **Spotirs AI** memory & AutoEQ integrated into the mobile/TV app
- Added **Spotirs AI** tab in Android & Android TV, full v1/v2/v3 APK signing with persistent GitHub Secret keystore support, and restored the real Spotirs logo adaptive icon
- Cross-platform stability and packaging updates across Windows, Linux, Android, and Android TV

## Updating

Choose **Update Now** when prompted or open **Settings → Check for updates**. Spotirs automatically fetches the right binary for your OS & architecture from GitHub Releases, verifies it against `SHA256SUMS.txt`, and relaunches cleanly.

## Downloads

| Platform | Architectures | Files |
| --- | --- | --- |
| Windows | `x86_64` (x64) & `arm64` | `Spotirs-0.6.0-windows-x86_64-Setup.exe`, `Spotirs-0.6.0-windows-arm64-Setup.exe`, portable `.exe` builds |
| Linux (glibc 2.39+) | `x86_64` (`amd64`) & `aarch64` (`arm64`) | `.deb`, `.rpm`, `.pkg.tar.zst`, `.AppImage`, `.tar.gz` (with `install.sh`), and standalone binaries |
| Android | `arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`, `universal` | `Spotirs-0.6.0-android-*.apk` |
| Android TV | `universal` (Leanback + DPAD) | `Spotirs-0.6.0-android-tv.apk` |
| Verification | All platforms | `SHA256SUMS.txt` |

[License and third-party resources](https://github.com/velkchor/spotirs/tree/v0.6.0#license-and-third-party-resources)
