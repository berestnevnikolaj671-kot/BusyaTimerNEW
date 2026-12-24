<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · **🇲🇰 Македонски** · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** е минималистичен, брз и приватен тајмер за Android.
Интерфејсот, логиката за одбројување, темите, локализацијата и поставките се целосно препишани на **Rust (OpenGL ES 2.0 + NativeActivity)**, а тенок слој на **Java** одговара само за системски дозволи, позадински сервис, известувања, аларм и системски фонтови.

## Можности

- **Нативен Rust UI**: рендерирање со anti-aliased SDF-геометрија на OpenGL ES 2.0 без WebView и без надворешни библиотеки.
- **Работа во позадина**: Android `ForegroundService` со `PARTIAL_WAKE_LOCK`, постојано известување со живо одбројување и копче за стопирање.
- **Звучен сигнал и вибрација**: 5-импулсен сигнал `800 Hz` (како во оригиналната верзија) и вибрација при достигнување нула, дури и во позадина.
- **Паметен внес на време**: удобен прозорец со часови, минути, секунди, копчиња `−`/`+` и вградена нумеричка тастатура.
- **3 теми**: Светла 🌞, Темна 🌛 и Сина 🔵.
- **33 јазици на интерфејсот**: целосен превод на сите копчиња, поставки, теми и правен футер со поддршка за кирилица, CJK, хебрејски, ерменски, грузиски и емоџи.
- **Флексибилни единици**: прекинувачи за прикажување часови, минути, секунди и милисекунди.
- **Зачувување поставки**: темата, јазикот, единиците и почетната вредност се чуваат локално на уредот.
- **Приватност**: 0 реклами, 0 следачи, 0 интернет-барања.

## Структура на проектот

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Документација на проектот
├── Cargo.toml                  # Конфигурација на Rust-пакетот
├── .gitignore
├── .github/workflows/build.yml # CI-тестови
├── src/                        # Изворен код на Rust (UI и логика)
│   ├── lib.rs                  # Влезна точка ANativeActivity и циклус на рендер
│   ├── app.rs                  # Екран, модали, допир и зачувување поставки
│   ├── timer.rs                # Мотор за одбројување и форматирање
│   ├── theme.rs                # Палитри Light / Dark / Blue
│   ├── i18n.rs                 # Преводи на 33 јазици
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендерер и кеш на текстури
│   ├── jni_bridge.rs           # JNI-обвивка за системски повици
│   └── ffi.rs                  # FFI-врски за Android NDK, EGL, GLES2 и JNI
├── android/                    # Платформски слој Android (позадина и дозволи)
│   ├── AndroidManifest.xml     # Дозволи, MainActivity и TimerForegroundService
│   ├── res/                    # Ресурси и икони на апликацијата (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Наследник на NativeActivity, дозволи, барови
│       ├── TimerForegroundService.java # Позадински тајмер, WakeLock, известувања
│       └── TextRenderer.java           # Растеризација на UTF-8 и емоџи со фонтови
└── scripts/
    └── build-apk.sh            # Скрипта за репродуцибилно градење на APK
```

## Градење

### Барања

- `rustc` со цел `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тестови (Rust)

```bash
cargo test --lib
```

### Градење APK

```bash
bash scripts/build-apk.sh
```

Потпишаната датотека ќе се појави на патеката `BusyaTimer.apk`.

## Лиценца

Проектот се дистрибуира под лиценцата [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
