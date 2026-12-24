<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · **🇷🇺 Башҡортса** · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** — Android өсөн минималистик, тиҙ һәм хосусый таймер.  
Интерфейс, кире һанау логикаһы, темалар, локализация һәм көйләүҙәр тулыһынса **Rust (OpenGL ES 2.0 + NativeActivity)** телендә яңынан яҙылған, ә йоҡа **Java** ҡатламы тик система рөхсәттәре, фон сервисы, белдереүҙәр, будильник һәм система шрифттары өсөн яуап бирә.

## Мөмкинлектәр

- **Натив Rust UI**: WebView һәм сит китапханаларһыҙ OpenGL ES 2.0 нигеҙендә anti-aliased SDF-геометрия менән рендеринг.
- **Фонда эшләү**: `PARTIAL_WAKE_LOCK` менән Android `ForegroundService`, тере кире һанау һәм туҡтатыу төймәһе булған даими белдереү.
- **Тауыш сигналы һәм тибрәнеш**: нулгә еткәндә хатта фонда ла `800 Hz` 5-импульслы сигнал (оригиналь версиялағы кеүек) һәм тибрәнеш.
- **Аҡыллы ваҡыт индереү**: сәғәттәр, минуттар, секундтар, `−`/`+` төймәләре һәм урынлаштырылған һанлы клавиатура менән уңайлы модаль тәҙрә.
- **Биҙәлештең 3 темаһы**: Яҡты 🌞, Ҡараңғы 🌛 һәм Зәңгәр 🔵.
- **Интерфейстың 33 теле**: кириллица, CJK, иврит, әрмән, грузин яҙыуҙарын һәм эмодзины хуплап, бөтә төймәләрҙе, көйләүҙәрҙе, темаларҙы һәм юридик футерҙы тулыһынса тәржемә итеү.
- **Һығылмалы үлсәү берәмектәре**: сәғәт, минут, секунд һәм миллисекундтарҙы күрһәтеү күсергестәре.
- **Көйләүҙәрҙе һаҡлау**: тема, тел, ваҡыт берәмектәре һәм башланғыс ҡиммәт ҡоролмала локаль рәүештә һаҡлана.
- **Хосусыйлыҡ**: 0 реклама, 0 трекер, 0 интернет-һорау.

## Проект структураһы

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Проект документацияһы
├── Cargo.toml                  # Rust пакеты конфигурацияһы
├── .gitignore
├── .github/workflows/build.yml # CI тесттары
├── src/                        # Rust сығанаҡ кодтары (интерфейс һәм логика)
│   ├── lib.rs                  # ANativeActivity инеү нөктәһе һәм рендер циклы
│   ├── app.rs                  # Экран, модаль тәҙрәләр, touch һәм көйләүҙәрҙе һаҡлау
│   ├── timer.rs                # Кире һанау движогы һәм форматлау
│   ├── theme.rs                # Light / Dark / Blue палитралары
│   ├── i18n.rs                 # 33 телгә тәржемәләр
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендереры һәм текст текстуралары кэшы
│   ├── jni_bridge.rs           # Система саҡырыуҙары өсөн JNI ҡабы
│   └── ffi.rs                  # Android NDK, EGL, GLES2 һәм JNI FFI-биндингтары
├── android/                    # Android платформа ҡатламы (фон эше һәм рөхсәттәр)
│   ├── AndroidManifest.xml     # Рөхсәттәр, MainActivity һәм TimerForegroundService
│   ├── res/                    # Ресурстар һәм ҡушымта иконкалары (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity вариҫы, рөхсәттәр, система панелдәре
│       ├── TimerForegroundService.java # Фон таймеры, WakeLock, белдереүҙәр һәм сигнал
│       └── TextRenderer.java           # Система шрифттары менән UTF-8 һәм эмодзи растеризацияһы
└── scripts/
    └── build-apk.sh            # Әҙер APK-ны ҡабатланырлыҡ йыйыу
```

## Йыйыу

### Талаптар

- `aarch64-linux-android` таргеты менән `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тесттар (Rust)

```bash
cargo test --lib
```

### APK йыйыу

```bash
bash scripts/build-apk.sh
```

Әҙер ҡул ҡуйылған файл `BusyaTimer.apk` юлында барлыҡҡа киләсәк.

## Лицензия

Проект [Unlicense](../../LICENSE) лицензияһы аҫтында таратыла.

*BusyaTM — хосусыйлығығыҙҙы һаҡлағыҙ.*
