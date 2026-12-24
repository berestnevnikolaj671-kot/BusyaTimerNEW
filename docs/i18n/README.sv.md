<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · **🇸🇪 Svenska** · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** är en minimalistisk, snabb och privat timer för Android.
Gränssnittet, nedräkningslogiken, teman, lokalisering och inställningar är helt omskrivna i **Rust (OpenGL ES 2.0 + NativeActivity)**, medan ett tunt **Java**-lager endast hanterar systembehörigheter, bakgrundstjänst, aviseringar, ljudsignal och systemteckensnitt.

## Funktioner

- **Nativt Rust-gränssnitt**: rendering med kantutjämnad SDF-geometri i OpenGL ES 2.0 utan WebView eller externa bibliotek.
- **Bakgrundskörning**: Android `ForegroundService` med `PARTIAL_WAKE_LOCK`, beständig avisering med direktnedräkning och stoppknapp.
- **Ljudsignal och vibration**: 5-pulsers `800 Hz`-signal (som i originalversionen) och vibration vid noll, även i bakgrunden.
- **Smart tidsinmatning**: smidig dialog med timmar, minuter, sekunder, `−`/`+`-knappar och inbyggd sifferknappsats.
- **3 teman**: Ljust 🌞, Mörkt 🌛 och Blått 🔵.
- **33 gränssnittsspråk**: fullständig översättning av alla knappar, inställningar, teman och juridisk sidfot med stöd för kyrilliska, CJK, hebreiska, armeniska, georgiska och emoji.
- **Flexibla tidsenheter**: växlare för att visa eller dölja timmar, minuter, sekunder och millisekunder.
- **Lokal lagring**: tema, språk, tidsenheter och startvärde sparas lokalt på enheten.
- **Integritet**: 0 annonser, 0 spårare, 0 internetförfrågningar.

## Projektstruktur

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Projektdokumentation
├── Cargo.toml                  # Rust-paketkonfiguration
├── .gitignore
├── .github/workflows/build.yml # CI-tester
├── src/                        # Rust-källkod (UI och logik)
│   ├── lib.rs                  # ANativeActivity-startpunkt och renderingsloop
│   ├── app.rs                  # Skärm, dialoger, touch och inställningslagring
│   ├── timer.rs                # Nedräkningsmotor och formatering
│   ├── theme.rs                # Light / Dark / Blue-paletter
│   ├── i18n.rs                 # Översättningar till 33 språk
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-renderare och textcache
│   ├── jni_bridge.rs           # JNI-omslag för systemanrop
│   └── ffi.rs                  # FFI-bindningar för Android NDK, EGL, GLES2 och JNI
├── android/                    # Android-plattformslager (bakgrund och behörigheter)
│   ├── AndroidManifest.xml     # Behörigheter, MainActivity och TimerForegroundService
│   ├── res/                    # Resurser och appikoner (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity-subklass, behörigheter, systemfälter
│       ├── TimerForegroundService.java # Bakgrundstimer, WakeLock, aviseringar & ljud
│       └── TextRenderer.java           # UTF-8- och emoji-rasterisering med systemteckensnitt
└── scripts/
    └── build-apk.sh            # Reproducerbart APK-byggskript
```

## Bygg

### Krav

- `rustc` med målet `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Tester (Rust)

```bash
cargo test --lib
```

### Bygg APK

```bash
bash scripts/build-apk.sh
```

Den signerade filen skapas på `BusyaTimer.apk`.

## Licens

Projektet distribueras under [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
