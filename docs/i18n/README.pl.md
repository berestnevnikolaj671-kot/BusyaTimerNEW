<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · **🇵🇱 Polski** · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** to minimalistyczny, szybki i prywatny minutnik dla Androida.
Interfejs, logika odliczania, motywy, lokalizacja i ustawienia zostały całkowicie przepisane w **Rust (OpenGL ES 2.0 + NativeActivity)**, natomiast cienka warstwa w **Javie** odpowiada wyłącznie za uprawnienia systemowe, usługę w tle, powiadomienia, alarm i czcionki systemowe.

## Funkcje

- **Natywne UI w Rust**: renderowanie z wygładzoną geometrią SDF w OpenGL ES 2.0 bez WebView i zewnętrznych bibliotek.
- **Praca w tle**: Android `ForegroundService` z `PARTIAL_WAKE_LOCK`, stałym powiadomieniem z odliczaniem na żywo i przyciskiem zatrzymania.
- **Sygnał dźwiękowy i wibracja**: 5-impulsowy sygnał `800 Hz` (jak w oryginalnej wersji) oraz wibracja po dojściu do zera, także w tle.
- **Sprytne wprowadzanie czasu**: wygodne okno modalne z godzinami, minutami, sekundami, przyciskami `−`/`+` i wbudowaną klawiaturą numeryczną.
- **3 motywy**: Jasny 🌞, Ciemny 🌛 i Niebieski 🔵.
- **33 języki interfejsu**: pełne tłumaczenie wszystkich przycisków, ustawień, motywów i stopki prawnej z obsługą cyrylicy, CJK, hebrajskiego, ormiańskiego, gruzińskiego i emoji.
- **Elastyczne jednostki**: przełączniki wyświetlania godzin, minut, sekund i milisekund.
- **Zapisywanie ustawień**: motyw, język, jednostki czasu i wartość początkowa są przechowywane lokalnie na urządzeniu.
- **Prywatność**: 0 reklam, 0 trackerów, 0 zapytań sieciowych.

## Struktura projektu

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Dokumentacja projektu
├── Cargo.toml                  # Konfiguracja pakietu Rust
├── .gitignore
├── .github/workflows/build.yml # Testy CI
├── src/                        # Kod źródłowy w Rust (UI i logika)
│   ├── lib.rs                  # Punkt wejścia ANativeActivity i pętla renderowania
│   ├── app.rs                  # Ekran, okna modalne, dotyk i zapis ustawień
│   ├── timer.rs                # Silnik odliczania i formatowanie
│   ├── theme.rs                # Palety Light / Dark / Blue
│   ├── i18n.rs                 # Tłumaczenia na 33 języki
│   ├── renderer.rs             # Renderer OpenGL ES 2.0 SDF i pamięć podręczna tekstu
│   ├── jni_bridge.rs           # Wrapper JNI do wywołań systemowych
│   └── ffi.rs                  # Wiązania FFI dla Android NDK, EGL, GLES2 i JNI
├── android/                    # Warstwa platformy Android (tło i uprawnienia)
│   ├── AndroidManifest.xml     # Uprawnienia, MainActivity i TimerForegroundService
│   ├── res/                    # Zasoby i ikony aplikacji (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Podklasa NativeActivity, uprawnienia, paski
│       ├── TimerForegroundService.java # Minutnik w tle, WakeLock, powiadomienia
│       └── TextRenderer.java           # Rasteryzacja UTF-8 i emoji czcionkami systemu
└── scripts/
    └── build-apk.sh            # Odtwarzalny skrypt budowania APK
```

## Budowanie

### Wymagania

- `rustc` z celem `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Testy (Rust)

```bash
cargo test --lib
```

### Budowanie APK

```bash
bash scripts/build-apk.sh
```

Gotowy podpisany plik pojawi się pod ścieżką `BusyaTimer.apk`.

## Licencja

Projekt udostępniany na licencji [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
