# Spotirs 8.0.0 — Android, Tablet & Android TV Release

Spotirs 8.0.0 brings the exact same GPU-rendered Liquid Glass engine (`rust-glass` + Vulkan/WGSL) to **Android phones (portrait & landscape), tablets, and Android TV (Leanback)**.

## What's New in 8.0.0
- **Universal Android Support (All 4 ABIs)**: `arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`, and `universal.apk`.
- **Same Liquid Glass Engine on Mobile & TV**: `wgpu` Vulkan rendering, `cpal` AAudio/Oboe audio, native Ogg Vorbis / FLAC / MP3 / AAC decoding, zero Electron/WebView.
- **Responsive Mobile & TV Layouts**: Floating Liquid Glass bottom navigation bar and compact mini player on portrait phones (`w < 640pt`); full desktop sidebar layout on tablets and landscape screens; Leanback TV launcher banner and overscan safe-area margins.
- **Dynamic App Icon & Name Switcher on Android**: Switch between 10 launcher icons & names (`Spotirs`, `Spotify`, `Signal`, `Gear`, `Boombox`, `Equalizer`, `Headphones`, `Starburst`, `Cassette`, `Crescent`) using Android `<activity-alias>`.
- **Background Playback & MediaSession**: `ForegroundService` (`mediaPlayback`), lock screen & notification controls, artwork, seek bar, audio focus, becoming-noisy headphone pause, and WakeLock.
- **GitHub Auto-Update Check on Android**: Automatically detects new releases from `velkchor/spotirs`, surfaces the update dialog in-app, and opens the matching ABI APK download URL while keeping your session & settings intact.
- **Fixes & Polish**:
  - Fixed Android startup font crash (`no default font found`) by loading `/system/fonts` in `rust-glass`.
  - Fixed missing glyphs / white square logo after switching to the browser by restoring GPU images and resetting the glyph atlas on resume.
  - Fixed touch click handling in `rust-glass` so taps always trigger immediately.
  - Fixed **Likes** route in mobile bottom navigation (`Route::item(LIKED)`).
  - Added a large **Clear (`×`)** button inside the Search bar.
  - Fixed **Library** filter tabs (2-row responsive pill grid on narrow phones) and widened item titles.
  - Made **Customization & Appearance** collapsible in Settings and hid desktop-only rows on mobile portrait.
  - Fixed **Corner roundness** (`Sharp`, `Balanced`, `Round`, `Dock`) on mobile mini player & bottom bar, including a true centered macOS-style floating **Dock** capsule.
  - Added live **Album cover style** (`Square`, `Triangle`, `CD`, `Circle`) rendering with proper clipping to the mobile mini player.
