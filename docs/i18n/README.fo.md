<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · **🇫🇴 Føroyskt** · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** er ein einfaldur, skjótur og privatlivsvinarligur teljari til Android.
Markamótið, niðurteljingarlogikkurin, tema, staðseting og stillingar eru fullkomiliga endurskrivað í **Rust (OpenGL ES 2.0 + NativeActivity)**, meðan eitt tunt lag í **Java** bert tekur sær av skipanarloyvum, bakgrundstænastu, fráboðanum, vekjara og skipanarskriftum.

## Eginleikar

- **Upprunaligt Rust UI**: myndgerð við útjavnaðari SDF-geometri á OpenGL ES 2.0 uttan WebView og uttan uttanhýsis bókasøvn.
- **Koyrir í bakgrundini**: Android `ForegroundService` við `PARTIAL_WAKE_LOCK`, støðugari fráboðan við livandi niðurteljing og steðgiknøtti.
- **Ljóðávaring og rist**: 5-impuls `800 Hz` ljóð (sum í upprunaútgávuni) og rist tá komið verður til null, eisini í bakgrundini.
- **Snild tíðarinntasting**: hent gluggi við tímum, minuttum, sekundum, `−`/`+`-knøttum og innbygdum taltastaborði.
- **3 tema**: Ljóst 🌞, Myrkt 🌛 og Blátt 🔵.
- **33 mál í markamótinum**: full týðing av øllum knøttum, stillingum, tema og løgfrøðiligum fóti við stuðli til kyrilliskt, CJK, hebraiskt, armenskt, georgiskt og emoji.
- **Liðiligar eindir**: skiftar til at vísa ella fjala tímar, minuttir, sekund og millisekund.
- **Lokal goyming**: tema, mál, tíðareindir og byrjanarvirði verða goymd lokalt á eindini.
- **Privatlív**: 0 lýsingar, 0 sporerar, 0 alnótsfyrispurningar.

## Verkætlanarbygnaður

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Skjalprógv fyri verkætlanina
├── Cargo.toml                  # Uppseting av Rust-pakka
├── .gitignore
├── .github/workflows/build.yml # CI-royndir
├── src/                        # Keldukota í Rust (UI og logikkur)
│   ├── lib.rs                  # ANativeActivity-byrjan og myndgerðarlykkja
│   ├── app.rs                  # Skíggi, gluggar, nerting og goymsla av stillingum
│   ├── timer.rs                # Niðurteljingarmotorur og sniðgevan
│   ├── theme.rs                # Light / Dark / Blue-palettir
│   ├── i18n.rs                 # Týðingar til 33 mál
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-myndgerðari og tekstkassi
│   ├── jni_bridge.rs           # JNI-hylki til skipanarkall
│   └── ffi.rs                  # FFI-bindingar til Android NDK, EGL, GLES2 og JNI
├── android/                    # Android-pallslag (bakgrund og loyvi)
│   ├── AndroidManifest.xml     # Loyvi, MainActivity og TimerForegroundService
│   ├── res/                    # Tilfeingi og app-ikonir (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Undirklassi av NativeActivity, loyvi, bjálkar
│       ├── TimerForegroundService.java # Bakgrundsteljari, WakeLock, fráboðanir & ljóð
│       └── TextRenderer.java           # UTF-8 og emoji myndgerð við skipanarskriftum
└── scripts/
    └── build-apk.sh            # Endurtakiligt APK-byggiskript
```

## Bygging

### Krøv

- `rustc` við máli `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Royndir (Rust)

```bash
cargo test --lib
```

### Bygg APK

```bash
bash scripts/build-apk.sh
```

Undirskrivaða fílan verður løgd á `BusyaTimer.apk`.

## Loyvi

Verkætlanin verður givin út undir [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
