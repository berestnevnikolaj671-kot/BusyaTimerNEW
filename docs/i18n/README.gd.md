<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · **🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig** · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

'S e timer sìmplidh, luath agus prìobhaideach airson Android a th' ann am **BusyaTM Timer**.
Chaidh an eadar-aghaidh, an loidsig cunntaidh sìos, na cuspairean, an eadar-theangachadh agus na roghainnean ath-sgrìobhadh gu tur ann an **Rust (OpenGL ES 2.0 + NativeActivity)**, fhad 's nach eil sreath tana **Java** a' dèiligeadh ach ri ceadan siostaim, seirbheis cùlaibh, brathan, clag-rabhaidh agus cruthan-clò an t-siostaim.

## Feartan

- **UI tùsail ann an Rust**: riochdachadh geoimeatraidh SDF rèidh air OpenGL ES 2.0 gun WebView agus gun leabharlannan treas-phàrtaidh.
- **Ruith sa chùlaibh**: Android `ForegroundService` le `PARTIAL_WAKE_LOCK`, brath leantainneach le cunntadh sìos beò agus putan stad.
- **Fuaim is crith**: comharra 5-cuisle `800 Hz` (mar anns an dreach thùsail) agus crith nuair a ruigear neoni, eadhon sa chùlaibh.
- **Cur-a-steach ùine snasail**: uinneag ghoireasach le uairean, mionaidean, diogan, putanan `−`/`+` agus meur-chlàr àireamhan togte.
- **3 cuspairean**: Solas 🌞, Dorcha 🌛 agus Gorm 🔵.
- **33 cànan eadar-aghaidh**: eadar-theangachadh iomlan de gach putan, roghainn, cuspair agus bun-sgrìobhadh laghail le taic do Chirileach, CJK, Eabhra, Airmeinis, Cairtbheilis agus emoji.
- **Aonadan sùbailte**: suidsichean gus uairean, mionaidean, diogan agus mìle-diogan a shealltainn no fhalach.
- **Sàbhaladh ionadail**: tha cuspair, cànan, aonadan agus luach tòiseachaidh air an sàbhaladh air an inneal.
- **Prìobhaideachd**: 0 sanas, 0 neach-leantainn, 0 iarrtas eadar-lìon.

## Structar a' Phròiseict

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Sgrìobhainnean a' phròiseict
├── Cargo.toml                  # Rèiteachadh pacaid Rust
├── .gitignore
├── .github/workflows/build.yml # Deuchainnean CI
├── src/                        # Còd tùsail Rust (UI agus loidsig)
│   ├── lib.rs                  # Àite inntrigidh ANativeActivity agus lùb riochdachaidh
│   ├── app.rs                  # Sgrìn, uinneagan, suathadh agus sàbhaladh roghainnean
│   ├── timer.rs                # Einnsean cunntaidh sìos agus cruthachadh
│   ├── theme.rs                # Paileatan Light / Dark / Blue
│   ├── i18n.rs                 # Eadar-theangachaidhean gu 33 cànan
│   ├── renderer.rs             # Riochdaire OpenGL ES 2.0 SDF agus tasgadan teacsa
│   ├── jni_bridge.rs           # Còmhdach JNI airson gairmean siostaim
│   └── ffi.rs                  # Ceanglaichean FFI Android NDK, EGL, GLES2 agus JNI
├── android/                    # Sreath àrd-ùrlair Android (cùlaibh is ceadan)
│   ├── AndroidManifest.xml     # Ceadan, MainActivity agus TimerForegroundService
│   ├── res/                    # Goireasan agus ìomhaighean (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Fo-chlas NativeActivity, ceadan, bàraichean
│       ├── TimerForegroundService.java # Timer cùlaibh, WakeLock, brathan is fuaim
│       └── TextRenderer.java           # Rasterachadh UTF-8 is emoji le cruthan-clò
└── scripts/
    └── build-apk.sh            # Sgriobt togail APK ath-riochdaichte
```

## Togail

### Riatanasan

- `rustc` leis an targaid `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Deuchainnean (Rust)

```bash
cargo test --lib
```

### Tog APK

```bash
bash scripts/build-apk.sh
```

Nochdaidh am faidhle soidhnichte aig `BusyaTimer.apk`.

## Ceadachas

Air fhoillseachadh fo cheadachas [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
