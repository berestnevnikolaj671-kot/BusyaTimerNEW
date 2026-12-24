<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · **🇸🇰 Slovenčina** · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** je minimalistický, rýchly a súkromný časovač pre Android.
Rozhranie, logika odpočítavania, motívy, lokalizácia a nastavenia sú kompletne prepísané v **Rust (OpenGL ES 2.0 + NativeActivity)**, zatiaľ čo tenká vrstva v **Jave** rieši len systémové povolenia, službu na pozadí, upozornenia, budík a systémové písma.

## Funkcie

- **Natívne UI v Rust**: vykresľovanie s vyhladenou SDF geometriou v OpenGL ES 2.0 bez WebView a externých knižníc.
- **Beh na pozadí**: Android `ForegroundService` s `PARTIAL_WAKE_LOCK`, trvalým upozornením so živým odpočítavaním a tlačidlom zastavenia.
- **Zvukový signál a vibrácie**: 5-pulzný signál `800 Hz` (ako v pôvodnej verzii) a vibrácie po dosiahnutí nuly aj na pozadí.
- **Inteligentné zadanie času**: pohodlné modálne okno s hodinami, minútami, sekundami, tlačidlami `−`/`+` a vstavanou numerickou klávesnicou.
- **3 motívy**: Svetlý 🌞, Tmavý 🌛 a Modrý 🔵.
- **33 jazykov rozhrania**: úplný preklad všetkých tlačidiel, nastavení, motívov a právnej päty s podporou cyriliky, CJK, hebrejčiny, arménčiny, gruzínčiny a emoji.
- **Flexibilné jednotky**: prepínače zobrazenia hodín, minút, sekúnd a milisekúnd.
- **Ukladanie nastavení**: motív, jazyk, jednotky a počiatočná hodnota sa ukladajú lokálne v zariadení.
- **Súkromie**: 0 reklám, 0 sledovačov, 0 internetových požiadaviek.

## Štruktúra projektu

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Dokumentácia projektu
├── Cargo.toml                  # Konfigurácia balíka Rust
├── .gitignore
├── .github/workflows/build.yml # CI testy
├── src/                        # Zdrojový kód v Rust (UI a logika)
│   ├── lib.rs                  # Vstupný bod ANativeActivity a vykresľovacia slučka
│   ├── app.rs                  # Obrazovka, modály, dotyk a ukladanie nastavení
│   ├── timer.rs                # Engine odpočítavania a formátovanie
│   ├── theme.rs                # Palety Light / Dark / Blue
│   ├── i18n.rs                 # Preklady do 33 jazykov
│   ├── renderer.rs             # OpenGL ES 2.0 SDF renderer a vyrovnávacia pamäť textu
│   ├── jni_bridge.rs           # JNI obal pre systémové volania
│   └── ffi.rs                  # FFI väzby pre Android NDK, EGL, GLES2 a JNI
├── android/                    # Platformová vrstva Android (pozadie a povolenia)
│   ├── AndroidManifest.xml     # Povolenia, MainActivity a TimerForegroundService
│   ├── res/                    # Zdroje a ikony aplikácie (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Potomok NativeActivity, povolenia, lišty
│       ├── TimerForegroundService.java # Časovač na pozadí, WakeLock, upozornenia
│       └── TextRenderer.java           # Rasterizácia UTF-8 a emoji systémovým písmom
└── scripts/
    └── build-apk.sh            # Reprodukovateľný skript zostavenia APK
```

## Zostavenie

### Požiadavky

- `rustc` s cieľom `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Testy (Rust)

```bash
cargo test --lib
```

### Zostavenie APK

```bash
bash scripts/build-apk.sh
```

Hotový podpísaný súbor sa objaví v ceste `BusyaTimer.apk`.

## Licencia

Projekt sa šíri pod licenciou [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
