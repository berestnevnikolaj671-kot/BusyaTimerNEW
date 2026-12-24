<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · **🇸🇮 Slovenščina** · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** je minimalističen, hiter in zasebnosti prijazen časovnik za Android.  
Vmesnik, logika odštevanja, teme, lokalizacija in nastavitve so v celoti na novo napisani v jeziku **Rust (OpenGL ES 2.0 + NativeActivity)**, tanka plast v jeziku **Java** pa skrbi samo za sistemska dovoljenja, storitev v ozadju, obvestila, alarm in sistemske pisave.

## Funkcije

- **Domorodni vmesnik Rust**: upodabljanje z zglajeno SDF-geometrijo v OpenGL ES 2.0 brez WebView in zunanjih knjižnic.
- **Delovanje v ozadju**: Android `ForegroundService` s `PARTIAL_WAKE_LOCK`, stalnim obvestilom z odštevanjem v živo in gumbom za ustavitev.
- **Zvočni signal in vibriranje**: 5-impulzni signal `800 Hz` (kot v izvirni različici) in vibriranje ob dosegu ničle, tudi v ozadju.
- **Pameten vnos časa**: priročno modalno okno z urami, minutami, sekundami, gumboma `−`/`+` in vgrajeno številčno tipkovnico.
- **3 teme videza**: Svetla 🌞, Temna 🌛 in Modra 🔵.
- **33 jezikov vmesnika**: popoln prevod vseh gumbov, nastavitev, tem in pravne noge s podporo za cirilico, CJK, hebrejščino, armenščino, gruzinščino in emodžije.
- **Prilagodljive časovne enote**: stikala za prikaz ur, minut, sekund in milisekund.
- **Shranjevanje nastavitev**: tema, jezik, časovne enote in začetna vrednost se shranjujejo lokalno v napravi.
- **Zasebnost**: 0 oglasov, 0 sledilnikov, 0 spletnih zahtevkov.

## Struktura projekta

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Dokumentacija projekta
├── Cargo.toml                  # Konfiguracija paketa Rust
├── .gitignore
├── .github/workflows/build.yml # Testi CI
├── src/                        # Izvorna koda Rust (vmesnik in logika)
│   ├── lib.rs                  # Vstopna točka ANativeActivity in zanka upodabljanja
│   ├── app.rs                  # Zaslon, modalna okna, dotik in shranjevanje nastavitev
│   ├── timer.rs                # Pogon za odštevanje in oblikovanje
│   ├── theme.rs                # Palete Light / Dark / Blue
│   ├── i18n.rs                 # Prevodi v 33 jezikov
│   ├── renderer.rs             # Upodabljalnik OpenGL ES 2.0 SDF in predpomnilnik tekstur besedila
│   ├── jni_bridge.rs           # Ovoj JNI za sistemske klice
│   └── ffi.rs                  # Povezave FFI za Android NDK, EGL, GLES2 in JNI
├── android/                    # Platformna plast Android (ozadje in dovoljenja)
│   ├── AndroidManifest.xml     # Dovoljenja, MainActivity in TimerForegroundService
│   ├── res/                    # Viri in ikone aplikacije (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Potomec NativeActivity, dovoljenja, sistemske vrstice
│       ├── TimerForegroundService.java # Časovnik v ozadju, WakeLock, obvestila in signal
│       └── TextRenderer.java           # Rastriranje UTF-8 in emodžijev s sistemskimi pisavami
└── scripts/
    └── build-apk.sh            # Ponovljiva gradnja končnega APK
```

## Gradnja

### Zahteve

- `rustc` s ciljem `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Testi (Rust)

```bash
cargo test --lib
```

### Gradnja APK

```bash
bash scripts/build-apk.sh
```

Končna podpisana datoteka bo ustvarjena na poti `BusyaTimer.apk`.

## Licenca

Projekt je na voljo pod licenco [Unlicense](../../LICENSE).

*BusyaTM — zaščitite svojo zasebnost.*
