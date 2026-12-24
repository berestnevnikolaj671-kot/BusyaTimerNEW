<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · **🇰🇿 Қазақша** · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** — Android-қа арналған минималистік, жылдам және құпия таймер.
Интерфейс, кері санау логикасы, тақырыптар, локализация және баптаулар толығымен **Rust (OpenGL ES 2.0 + NativeActivity)** тілінде қайта жазылды, ал шағын **Java** қабаты тек жүйелік рұқсаттар, фондық қызмет, хабарламалар, дабыл және жүйелік қаріптерге жауап береді.

## Мүмкіндіктер

- **Нативті Rust UI**: WebView және бөгде кітапханаларсыз OpenGL ES 2.0-дегі anti-aliased SDF-геометрия рендерингі.
- **Фонда жұмыс**: `PARTIAL_WAKE_LOCK` бар Android `ForegroundService`, тікелей кері санау мен тоқтату батырмасы бар тұрақты хабарлама.
- **Дыбыстық сигнал және діріл**: нөлге жеткенде, тіпті фонда да 5 импульсті `800 Hz` сигнал (түпнұсқадағыдай) және діріл.
- **Уақытты ақылды енгізу**: сағат, минут, секунд, `−`/`+` батырмалары және кірістірілген сандық пернетақтасы бар ыңғайлы терезе.
- **3 безендіру тақырыбы**: Ашық 🌞, Қараңғы 🌛 және Көк 🔵.
- **Интерфейстің 33 тілі**: кириллица, CJK, иврит, армян, грузин және эмодзи қолдауымен барлық батырмалар, баптаулар, тақырыптар және заңды футердің толық аудармасы.
- **Икемді өлшем бірліктері**: сағат, минут, секунд және миллисекундты көрсету қосқыштары.
- **Баптауларды сақтау**: тақырып, тіл, бірліктер және бастапқы мән құрылғыда локальды сақталады.
- **Құпиялылық**: 0 жарнама, 0 трекер, 0 интернет сұраныс.

## Жоба құрылымы

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Жоба құжаттамасы
├── Cargo.toml                  # Rust пакетінің конфигурациясы
├── .gitignore
├── .github/workflows/build.yml # CI тесттері
├── src/                        # Rust бастапқы кодтары (UI және логика)
│   ├── lib.rs                  # ANativeActivity кіру нүктесі және рендер циклі
│   ├── app.rs                  # Экран, модальды терезелер, touch және баптаулар
│   ├── timer.rs                # Кері санау қозғалтқышы және пішімдеу
│   ├── theme.rs                # Light / Dark / Blue палитралары
│   ├── i18n.rs                 # 33 тілге аудармалар
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендерер және мәтін кэші
│   ├── jni_bridge.rs           # Жүйелік шақыруларға арналған JNI қабығы
│   └── ffi.rs                  # Android NDK, EGL, GLES2 және JNI FFI байланыстары
├── android/                    # Android платформа қабаты (фон және рұқсаттар)
│   ├── AndroidManifest.xml     # Рұқсаттар, MainActivity және TimerForegroundService
│   ├── res/                    # Ресурстар және қолданба белгішелері (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity мұрагері, рұқсаттар, жолақтар
│       ├── TimerForegroundService.java # Фондық таймер, WakeLock, хабарламалар
│       └── TextRenderer.java           # Жүйелік қаріптермен UTF-8 және эмодзи салу
└── scripts/
    └── build-apk.sh            # Дайын APK қайталанатын жинау скрипті
```

## Жинау

### Талаптар

- `aarch64-linux-android` нысанасы бар `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тесттер (Rust)

```bash
cargo test --lib
```

### APK жинау

```bash
bash scripts/build-apk.sh
```

Дайын қол қойылған файл `BusyaTimer.apk` жолында пайда болады.

## Лицензия

Жоба [Unlicense](../../LICENSE) лицензиясымен таратылады.

*BusyaTM — protect your privacy.*
