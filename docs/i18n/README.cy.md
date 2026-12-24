<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · **🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg** · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

Mae **BusyaTM Timer** yn amserydd minimalaidd, cyflym a phreifat ar gyfer Android.
Mae'r rhyngwyneb, rhesymeg y cyfrif i lawr, themâu, lleoleiddio a gosodiadau wedi'u hailysgrifennu'n llwyr yn **Rust (OpenGL ES 2.0 + NativeActivity)**, tra bod haen denau yn **Java** yn trin caniatadau system, gwasanaeth cefndir, hysbysiadau, larwm a ffontiau system yn unig.

## Nodweddion

- **UI Rust brodorol**: rendro â geometreg SDF llyfn ar OpenGL ES 2.0 heb WebView na llyfrgelloedd trydydd parti.
- **Gweithio yn y cefndir**: Android `ForegroundService` gyda `PARTIAL_WAKE_LOCK`, hysbysiad parhaus â chyfrif i lawr byw a botwm stopio.
- **Sain larwm a dirgryniad**: signal 5-pwls `800 Hz` (fel yn y fersiwn wreiddiol) a dirgryniad pan gyrhaeddir sero, hyd yn oed yn y cefndir.
- **Mewnbwn amser clyfar**: deialog gyfleus ag oriau, munudau, eiliadau, botymau `−`/`+` a bysellbad rhifol wedi'i gynnwys.
- **3 thema**: Golau 🌞, Tywyll 🌛 a Glas 🔵.
- **33 iaith rhyngwyneb**: cyfieithiad llawn o'r holl fotymau, gosodiadau, themâu a throedyn cyfreithiol gan gynnwys Cyrilig, CJK, Hebraeg, Armeneg, Georgeg ac emoji.
- **Unedau hyblyg**: switshis i ddangos neu guddio oriau, munudau, eiliadau a milieiliadau.
- **Cadw gosodiadau'n lleol**: caiff thema, iaith, unedau a gwerth cychwynnol eu cadw ar y ddyfais.
- **Preifatrwydd**: 0 hysbyseb, 0 olrheiniwr, 0 cais rhyngrwyd.

## Strwythur y Prosiect

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Dogfennaeth y prosiect
├── Cargo.toml                  # Ffurfweddiad pecyn Rust
├── .gitignore
├── .github/workflows/build.yml # Profion CI
├── src/                        # Cod ffynhonnell Rust (UI a rhesymeg)
│   ├── lib.rs                  # Pwynt mynediad ANativeActivity a dolen rendro
│   ├── app.rs                  # Sgrin, deialogau, cyffwrdd a storio gosodiadau
│   ├── timer.rs                # Peiriant cyfrif i lawr a fformatio
│   ├── theme.rs                # Paletau Light / Dark / Blue
│   ├── i18n.rs                 # Cyfieithiadau i 33 iaith
│   ├── renderer.rs             # Rendrwr OpenGL ES 2.0 SDF a storfa gweadau testun
│   ├── jni_bridge.rs           # Llapiwr JNI ar gyfer galwadau system
│   └── ffi.rs                  # Rhwymiadau FFI Android NDK, EGL, GLES2 a JNI
├── android/                    # Haen platfform Android (cefndir a chaniatadau)
│   ├── AndroidManifest.xml     # Caniatadau, MainActivity a TimerForegroundService
│   ├── res/                    # Adnoddau ac eiconau'r ap (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Is-ddosbarth NativeActivity, caniatadau, bariau
│       ├── TimerForegroundService.java # Amserydd cefndir, WakeLock, hysbysiadau a larwm
│       └── TextRenderer.java           # Rastereiddio UTF-8 ac emoji gyda ffontiau system
└── scripts/
    └── build-apk.sh            # Sgript adeiladu APK atgynhyrchadwy
```

## Adeiladu

### Gofynion

- `rustc` â tharged `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Profion (Rust)

```bash
cargo test --lib
```

### Adeiladu APK

```bash
bash scripts/build-apk.sh
```

Bydd y ffeil wedi'i llofnodi yn ymddangos yn `BusyaTimer.apk`.

## Trwydded

Wedi'i ryddhau o dan [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
