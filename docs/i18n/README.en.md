<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · **🇬🇧 English** · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** is a minimalist, fast, and private timer for Android.
The UI, countdown engine, themes, localization, and settings are completely rewritten in **Rust (OpenGL ES 2.0 + NativeActivity)**, while a thin **Java** layer handles only system permissions, the background service, notifications, alarm sound, and system fonts.

## Features

- **Native Rust UI**: rendering with anti-aliased SDF geometry on OpenGL ES 2.0 with no WebView and no third-party libraries.
- **Background operation**: Android `ForegroundService` with `PARTIAL_WAKE_LOCK`, persistent notification with live countdown and stop button.
- **Sound alert & vibration**: 5-pulse `800 Hz` tone (matching the original version) and vibration when reaching zero, even in the background.
- **Smart time input**: convenient modal dialog with hours, minutes, seconds, `−`/`+` buttons, and a built-in numeric keypad.
- **3 themes**: Light 🌞, Dark 🌛, and Blue 🔵.
- **33 interface languages**: full translation of all buttons, settings, themes, and legal footer with support for Cyrillic, CJK, Hebrew, Armenian, Georgian, and emoji.
- **Flexible time units**: toggles to show or hide hours, minutes, seconds, and milliseconds.
- **Persistent settings**: theme, language, time units, and initial value are saved locally on the device.
- **Privacy**: 0 ads, 0 trackers, 0 internet requests.

## Project Structure

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Project documentation
├── Cargo.toml                  # Rust package configuration
├── .gitignore
├── .github/workflows/build.yml # CI tests
├── src/                        # Rust source code (UI and logic)
│   ├── lib.rs                  # ANativeActivity entry point and render loop
│   ├── app.rs                  # Screen, modals, touch input, and settings storage
│   ├── timer.rs                # Countdown engine and formatting
│   ├── theme.rs                # Light / Dark / Blue palettes
│   ├── i18n.rs                 # Translations into 33 languages
│   ├── renderer.rs             # OpenGL ES 2.0 SDF renderer and text texture cache
│   ├── jni_bridge.rs           # JNI wrapper for system calls
│   └── ffi.rs                  # Android NDK, EGL, GLES2, and JNI FFI bindings
├── android/                    # Android platform layer (background service & permissions)
│   ├── AndroidManifest.xml     # Permissions, MainActivity, and TimerForegroundService
│   ├── res/                    # App resources and icons (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity subclass, permissions, system bars
│       ├── TimerForegroundService.java # Background timer, WakeLock, notifications, and alarm
│       └── TextRenderer.java           # UTF-8 and emoji rasterization via system fonts
└── scripts/
    └── build-apk.sh            # Reproducible APK build script
```

## Build

### Requirements

- `rustc` with target `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Tests (Rust)

```bash
cargo test --lib
```

### Build APK

```bash
bash scripts/build-apk.sh
```

The signed output file will be created at `BusyaTimer.apk`.

## License

Released under the [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
