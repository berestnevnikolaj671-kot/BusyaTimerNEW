<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · **🇮🇪 Gaeilge** · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

Is uaineadóir íostach, tapa agus príobháideach do Android é **BusyaTM Timer**.
Athscríobhadh an comhéadan, an loighic chomhairimh síos, na téamaí, an logánú agus na socruithe go hiomlán i **Rust (OpenGL ES 2.0 + NativeActivity)**, agus ní dhéileálann ciseal tanaí **Java** ach le ceadanna córais, an tseirbhís chúlra, fógraí, aláram agus clónna córais.

## Gnéithe

- **UI dúchasach Rust**: rindreáil le céimseata SDF frith-ailiasáilte ar OpenGL ES 2.0 gan WebView agus gan leabharlanna tríú páirtí.
- **Oibriú sa chúlra**: Android `ForegroundService` le `PARTIAL_WAKE_LOCK`, fógra buan le comhaireamh síos beo agus cnaipe stad.
- **Comhartha fuaime agus creathadh**: fuaim 5-bhíog `800 Hz` (cosúil leis an mbunleagan) agus creathadh nuair a shroichtear náid, fiú sa chúlra.
- **Ionchur cliste ama**: dialóg áisiúil le huaireanta, nóiméid, soicindí, cnaipí `−`/`+` agus eochaircheap uimhriúil ionsuite.
- **3 théama**: Geal 🌞, Dorcha 🌛 agus Gorm 🔵.
- **33 teanga comhéadain**: aistriúchán iomlán ar na cnaipí, socruithe, téamaí agus buntásc dlíthiúil go léir le tacaíocht don Choireallach, CJK, Eabhrais, Airméinis, Seoirsis agus emoji.
- **Aonaid sholúbtha**: scoránaigh chun uaireanta, nóiméid, soicindí agus milleasoicindí a thaispeáint nó a cheilt.
- **Sábháil áitiúil**: sábháiltear an téama, an teanga, na haonaid agus an luach tosaigh go háitiúil ar an ngléas.
- **Príobháideachas**: 0 fógra, 0 rianaire, 0 iarratas idirlín.

## Struchtúr an Tionscadail

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Doiciméadacht an tionscadail
├── Cargo.toml                  # Cumraíocht phacáiste Rust
├── .gitignore
├── .github/workflows/build.yml # Tástálacha CI
├── src/                        # Cód foinseach Rust (UI agus loighic)
│   ├── lib.rs                  # Pointe iontrála ANativeActivity agus lúb rindreála
│   ├── app.rs                  # Scáileán, dialóga, tadhall agus stóráil socruithe
│   ├── timer.rs                # Inneall comhairimh síos agus formáidiú
│   ├── theme.rs                # Pailéid Light / Dark / Blue
│   ├── i18n.rs                 # Aistriúcháin go 33 teanga
│   ├── renderer.rs             # Rindreálaí OpenGL ES 2.0 SDF agus taisce téacs
│   ├── jni_bridge.rs           # Fillteán JNI do ghlaonna córais
│   └── ffi.rs                  # Ceangail FFI Android NDK, EGL, GLES2 agus JNI
├── android/                    # Ciseal ardáin Android (cúlra agus ceadanna)
│   ├── AndroidManifest.xml     # Ceadanna, MainActivity agus TimerForegroundService
│   ├── res/                    # Acmhainní agus deilbhíní aipe (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Fo-aicme NativeActivity, ceadanna, barraí
│       ├── TimerForegroundService.java # Uaineadóir cúlra, WakeLock, fógraí, aláram
│       └── TextRenderer.java           # Rastaráil UTF-8 agus emoji le clónna córais
└── scripts/
    └── build-apk.sh            # Script tógála APK in-atáirgthe
```

## Tógáil

### Riachtanais

- `rustc` leis an sprioc `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Tástálacha (Rust)

```bash
cargo test --lib
```

### Tóg APK

```bash
bash scripts/build-apk.sh
```

Beidh an comhad sínithe le fáil ag `BusyaTimer.apk`.

## Ceadúnas

Dáiltear an tionscadal faoin gceadúnas [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
