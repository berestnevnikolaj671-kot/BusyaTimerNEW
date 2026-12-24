<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · **🇺🇦 Українська** · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** — мінімалістичний, швидкий і приватний таймер для Android.
Інтерфейс, логіка відліку, теми, локалізація та налаштування повністю переписані на **Rust (OpenGL ES 2.0 + NativeActivity)**, а тонкий шар на **Java** відповідає лише за системні дозволи, фоновий сервіс, сповіщення, будильник і системні шрифти.

## Можливості

- **Нативний Rust UI**: рендеринг з anti-aliased SDF-геометрією на OpenGL ES 2.0 без WebView і сторонніх бібліотек.
- **Робота у фоні**: Android `ForegroundService` із `PARTIAL_WAKE_LOCK`, постійним сповіщенням із живим зворотним відліком і кнопкою зупинки.
- **Звуковий сигнал і вібрація**: 5-імпульсний сигнал `800 Hz` (як в оригінальній версії) та вібрація при досягненні нуля навіть у фоні.
- **Розумне введення часу**: зручне модальне вікно з годинами, хвилинами, секундами, кнопками `−`/`+` і вбудованою цифровою клавіатурою.
- **3 теми оформлення**: Світла 🌞, Темна 🌛 та Синя 🔵.
- **33 мови інтерфейсу**: повний переклад усіх кнопок, налаштувань, тем і юридичного футера з підтримкою кирилиці, CJK, івриту, вірменської, грузинської та емодзі.
- **Гнучкі одиниці вимірювання**: перемикачі відображення годин, хвилин, секунд і мілісекунд.
- **Збереження налаштувань**: тема, мова, одиниці часу та початкове значення зберігаються локально на пристрої.
- **Приватність**: 0 реклами, 0 трекерів, 0 інтернет-запитів.

## Структура проєкту

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Документація проєкту
├── Cargo.toml                  # Конфігурація Rust-пакета
├── .gitignore
├── .github/workflows/build.yml # CI-тести
├── src/                        # Вихідні коди на Rust (інтерфейс і логіка)
│   ├── lib.rs                  # Точка входу ANativeActivity і цикл рендеру
│   ├── app.rs                  # Екран, модальні вікна, touch і збереження налаштувань
│   ├── timer.rs                # Рушій зворотного відліку й форматування
│   ├── theme.rs                # Палітри Light / Dark / Blue
│   ├── i18n.rs                 # Переклади на 33 мови
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендерер і кеш текстур тексту
│   ├── jni_bridge.rs           # Обгортка JNI для системних викликів
│   └── ffi.rs                  # FFI-біндинги Android NDK, EGL, GLES2 і JNI
├── android/                    # Платформний шар Android (фонова робота й дозволи)
│   ├── AndroidManifest.xml     # Дозволи, MainActivity і TimerForegroundService
│   ├── res/                    # Ресурси та іконки застосунку (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Спадкоємець NativeActivity, дозволи, бари
│       ├── TimerForegroundService.java # Фоновий таймер, WakeLock, сповіщення й сигнал
│       └── TextRenderer.java           # Растеризація UTF-8 та емодзі системними шрифтами
└── scripts/
    └── build-apk.sh            # Відтворювана збірка готового APK
```

## Збірка

### Вимоги

- `rustc` із таргетом `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тести (Rust)

```bash
cargo test --lib
```

### Збірка APK

```bash
bash scripts/build-apk.sh
```

Готовий підписаний файл з'явиться за шляхом `BusyaTimer.apk`.

## Ліцензія

Проєкт поширюється під ліцензією [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
