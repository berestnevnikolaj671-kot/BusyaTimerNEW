<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · **🇷🇺 Татарча** · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** — Android өчен минималистик, тиз һәм хосусый таймер.  
Интерфейс, кире санау логикасы, темалар, локализация һәм көйләүләр тулысынча **Rust (OpenGL ES 2.0 + NativeActivity)** телендә яңадан язылган, ә юка **Java** катламы бары тик система рөхсәтләре, фон сервисы, белдерүләр, будильник һәм система шрифтлары өчен җавап бирә.

## Мөмкинлекләр

- **Натив Rust UI**: WebView һәм чит китапханәләрсез OpenGL ES 2.0 нигезендә anti-aliased SDF-геометрия белән рендеринг.
- **Фонда эшләү**: `PARTIAL_WAKE_LOCK` белән Android `ForegroundService`, тере кире санау һәм туктату төймәсе булган даими белдерү.
- **Тавыш сигналы һәм тибрәнеш**: нульгә җиткәндә хәтта фонда да `800 Hz` 5-импульслы сигнал (оригиналь версиядәге кебек) һәм тибрәнеш.
- **Акыллы вакыт кертү**: сәгатьләр, минутлар, секундлар, `−`/`+` төймәләре һәм урнаштырылган цифрлы клавиатура белән уңайлы модаль тәрәзә.
- **Бизәлешнең 3 темасы**: Якты 🌞, Караңгы 🌛 һәм Зәңгәр 🔵.
- **Интерфейсның 33 теле**: кириллица, CJK, иврит, әрмән, грузин язуларын һәм эмодзины хуплап, барлык төймәләрне, көйләүләрне, темаларны һәм юридик футерны тулысынча тәрҗемә итү.
- **Сыгылмалы үлчәү берәмлекләре**: сәгать, минут, секунд һәм миллисекундларны күрсәтү күчергечләре.
- **Көйләүләрне саклау**: тема, тел, вакыт берәмлекләре һәм башлангыч кыйммәт җайланмада локаль рәвештә саклана.
- **Хосусыйлык**: 0 реклама, 0 трекер, 0 интернет-сорау.

## Проект структурасы

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Проект документациясе
├── Cargo.toml                  # Rust пакеты конфигурациясе
├── .gitignore
├── .github/workflows/build.yml # CI тестлары
├── src/                        # Rust чыганак кодлары (интерфейс һәм логика)
│   ├── lib.rs                  # ANativeActivity керү ноктасы һәм рендер циклы
│   ├── app.rs                  # Экран, модаль тәрәзәләр, touch һәм көйләүләрне саклау
│   ├── timer.rs                # Кире санау движогы һәм форматлау
│   ├── theme.rs                # Light / Dark / Blue палитралары
│   ├── i18n.rs                 # 33 телгә тәрҗемәләр
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендереры һәм текст текстуралары кэшы
│   ├── jni_bridge.rs           # Система чакырулары өчен JNI тышчасы
│   └── ffi.rs                  # Android NDK, EGL, GLES2 һәм JNI FFI-биндинглары
├── android/                    # Android платформа катламы (фон эше һәм рөхсәтләр)
│   ├── AndroidManifest.xml     # Рөхсәтләр, MainActivity һәм TimerForegroundService
│   ├── res/                    # Ресурслар һәм кушымта иконкалары (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity варисы, рөхсәтләр, система панельләре
│       ├── TimerForegroundService.java # Фон таймеры, WakeLock, белдерүләр һәм сигнал
│       └── TextRenderer.java           # Система шрифтлары белән UTF-8 һәм эмодзи растеризациясе
└── scripts/
    └── build-apk.sh            # Әзер APK-ны кабатланырлык җыю
```

## Җыю

### Таләпләр

- `aarch64-linux-android` таргеты белән `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тестлар (Rust)

```bash
cargo test --lib
```

### APK җыю

```bash
bash scripts/build-apk.sh
```

Әзер имзаланган файл `BusyaTimer.apk` юлында барлыкка киләчәк.

## Лицензия

Проект [Unlicense](../../LICENSE) лицензиясе астында таратыла.

*BusyaTM — хосусыйлыгыгызны саклагыз.*
