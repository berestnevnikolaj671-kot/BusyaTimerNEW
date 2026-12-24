<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · **🇷🇸 Српски** · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** је минималистички, брз и приватан тајмер за Android.  
Интерфејс, логика одбројавања, теме, локализација и подешавања потпуно су преписани на **Rust (OpenGL ES 2.0 + NativeActivity)**, док танак слој на **Java** одговара само за системске дозволе, позадински сервис, обавештења, аларм и системске фонтове.

## Могућности

- **Изворни Rust UI**: рендеровање са anti-aliased SDF-геометријом на OpenGL ES 2.0 без WebView и спољних библиотека.
- **Рад у позадини**: Android `ForegroundService` са `PARTIAL_WAKE_LOCK`, сталним обавештењем са одбројавањем уживо и дугметом за заустављање.
- **Звучни сигнал и вибрација**: 5-импулсни сигнал `800 Hz` (као у оригиналној верзији) и вибрација при достизању нуле, чак и у позадини.
- **Паметан унос времена**: практичан модални прозор са сатима, минутима, секундама, дугмадима `−`/`+` и уграђеном нумеричком тастатуром.
- **3 теме изгледа**: Светла 🌞, Тамна 🌛 и Плава 🔵.
- **33 језика интерфејса**: потпун превод свих дугмади, подешавања, тема и правног подножја уз подршку за ћирилицу, CJK, хебрејски, јерменски, грузијски и емоџије.
- **Флексибилне јединице мерења**: прекидачи за приказ сати, минута, секунди и милисекунди.
- **Чување подешавања**: тема, језик, јединице времена и почетна вредност чувају се локално на уређају.
- **Приватност**: 0 реклама, 0 трагача, 0 интернет захтева.

## Структура пројекта

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Документација пројекта
├── Cargo.toml                  # Конфигурација Rust пакета
├── .gitignore
├── .github/workflows/build.yml # CI тестови
├── src/                        # Изворни код на Rust (интерфејс и логика)
│   ├── lib.rs                  # Улазна тачка ANativeActivity и петља рендеровања
│   ├── app.rs                  # Екран, модални прозори, touch и чување подешавања
│   ├── timer.rs                # Погон одбројавања и форматирање
│   ├── theme.rs                # Палете Light / Dark / Blue
│   ├── i18n.rs                 # Преводи на 33 језика
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендерер и кеш текстура текста
│   ├── jni_bridge.rs           # JNI омотач за системске позиве
│   └── ffi.rs                  # FFI повезивања за Android NDK, EGL, GLES2 и JNI
├── android/                    # Платформски слој Android (позадина и дозволе)
│   ├── AndroidManifest.xml     # Дозволе, MainActivity и TimerForegroundService
│   ├── res/                    # Ресурси и иконице апликације (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Наследник NativeActivity, дозволе, системске траке
│       ├── TimerForegroundService.java # Позадински тајмер, WakeLock, обавештења и сигнал
│       └── TextRenderer.java           # Растеризација UTF-8 и емоџија системским фонтовима
└── scripts/
    └── build-apk.sh            # Поновљива изградња готовог APK-а
```

## Изградња

### Захтеви

- `rustc` са циљем `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тестови (Rust)

```bash
cargo test --lib
```

### Изградња APK-а

```bash
bash scripts/build-apk.sh
```

Готова потписана датотека појавиће се на путањи `BusyaTimer.apk`.

## Лиценца

Пројекат се дистрибуира под лиценцом [Unlicense](../../LICENSE).

*BusyaTM — заштитите своју приватност.*
