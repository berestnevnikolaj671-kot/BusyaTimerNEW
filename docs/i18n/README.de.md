<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · **🇩🇪 Deutsch** · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** ist ein minimalistischer, schneller und datenschutzfreundlicher Timer für Android.
Oberfläche, Countdown-Logik, Designs, Lokalisierung und Einstellungen wurden vollständig in **Rust (OpenGL ES 2.0 + NativeActivity)** neu geschrieben; eine schlanke **Java**-Schicht kümmert sich ausschließlich um Systemberechtigungen, Hintergrunddienst, Benachrichtigungen, Alarmton und Systemschriften.

## Funktionen

- **Native Rust-UI**: Rendering mit kantengeglätteter SDF-Geometrie unter OpenGL ES 2.0 ohne WebView und ohne Drittbibliotheken.
- **Hintergrundbetrieb**: Android `ForegroundService` mit `PARTIAL_WAKE_LOCK`, dauerhafter Benachrichtigung mit Live-Countdown und Stopp-Taste.
- **Signalton & Vibration**: 5-Puls-Ton mit `800 Hz` (wie in der Originalversion) und Vibration bei Null, auch im Hintergrund.
- **Smarte Zeiteingabe**: komfortabler Dialog mit Stunden, Minuten, Sekunden, `−`/`+`-Tasten und integriertem Ziffernblock.
- **3 Designs**: Hell 🌞, Dunkel 🌛 und Blau 🔵.
- **33 Oberflächensprachen**: vollständige Übersetzung aller Schaltflächen, Einstellungen, Designs und rechtlichen Hinweise mit Unterstützung für Kyrillisch, CJK, Hebräisch, Armenisch, Georgisch und Emojis.
- **Flexible Zeiteinheiten**: Schalter zum Ein- oder Ausblenden von Stunden, Minuten, Sekunden und Millisekunden.
- **Lokale Speicherung**: Design, Sprache, Zeiteinheiten und Startwert werden lokal auf dem Gerät gespeichert.
- **Privatsphäre**: 0 Werbung, 0 Tracker, 0 Internetanfragen.

## Projektstruktur

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Projektdokumentation
├── Cargo.toml                  # Rust-Paketkonfiguration
├── .gitignore
├── .github/workflows/build.yml # CI-Tests
├── src/                        # Rust-Quelltext (UI und Logik)
│   ├── lib.rs                  # ANativeActivity-Einstiegspunkt und Render-Schleife
│   ├── app.rs                  # Bildschirm, Dialoge, Touch und Einstellungsspeicher
│   ├── timer.rs                # Countdown-Engine und Formatierung
│   ├── theme.rs                # Light / Dark / Blue-Paletten
│   ├── i18n.rs                 # Übersetzungen in 33 Sprachen
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-Renderer und Text-Textur-Cache
│   ├── jni_bridge.rs           # JNI-Wrapper für Systemaufrufe
│   └── ffi.rs                  # FFI-Bindings für Android NDK, EGL, GLES2 und JNI
├── android/                    # Android-Plattformschicht (Hintergrund & Rechte)
│   ├── AndroidManifest.xml     # Berechtigungen, MainActivity und TimerForegroundService
│   ├── res/                    # Ressourcen und App-Symbole (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity-Unterklasse, Rechte, Systemleisten
│       ├── TimerForegroundService.java # Hintergrund-Timer, WakeLock, Meldungen & Signal
│       └── TextRenderer.java           # UTF-8- und Emoji-Rasterung mit Systemschriften
└── scripts/
    └── build-apk.sh            # Reproduzierbares APK-Build-Skript
```

## Build

### Anforderungen

- `rustc` mit Target `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Tests (Rust)

```bash
cargo test --lib
```

### APK erstellen

```bash
bash scripts/build-apk.sh
```

Die fertige signierte Datei erscheint unter `BusyaTimer.apk`.

## Lizenz

Veröffentlicht unter der [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
