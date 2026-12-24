<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | **🇷🇺 Русский** · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** — минималистичный, быстрый и приватный таймер для Android.
Интерфейс, логика отсчёта, темы, локализация и настройки полностью переписаны на **Rust (OpenGL ES 2.0 + NativeActivity)**, а тонкий слой на **Java** отвечает только за системные разрешения, фоновый сервис, уведомления, будильник и системные шрифты.

## Возможности

- **Нативный Rust UI**: рендеринг с anti-aliased SDF-геометрией на OpenGL ES 2.0 без WebView и сторонних библиотек.
- **Работа в фоне**: Android `ForegroundService` с `PARTIAL_WAKE_LOCK`, постоянным уведомлением с живым обратным отсчётом и кнопкой остановки.
- **Звуковой сигнал и вибрация**: 5-импульсный сигнал `800 Hz` (как в оригинальной версии) и вибрация при достижении нуля, даже в фоне.
- **Умный ввод времени**: удобное модальное окно с часами, минутами, секундами, кнопками `−`/`+` и встроенной цифровой клавиатурой.
- **3 темы оформления**: Светлая 🌞, Тёмная 🌛 и Синяя 🔵.
- **33 языка интерфейса**: полный перевод всех кнопок, настроек, тем и юридического футера с поддержкой кириллицы, CJK, иврита, армянского, грузинского и эмодзи.
- **Гибкие единицы измерения**: переключатели отображения часов, минут, секунд и миллисекунд.
- **Сохранение настроек**: тема, язык, единицы времени и стартовое значение сохраняются локально на устройстве.
- **Приватность**: 0 рекламы, 0 трекеров, 0 интернет-запросов.

## Структура проекта

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Документация проекта
├── Cargo.toml                  # Конфигурация Rust-пакета
├── .gitignore
├── .github/workflows/build.yml # CI-тесты
├── src/                        # Исходники на Rust (интерфейс и логика)
│   ├── lib.rs                  # Точка входа ANativeActivity и цикл рендера
│   ├── app.rs                  # Экран, модальные окна, touch и сохранение настроек
│   ├── timer.rs                # Движок обратного отсчёта и форматирование
│   ├── theme.rs                # Палитры Light / Dark / Blue
│   ├── i18n.rs                 # Переводы на 33 языка
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендерер и кэш текстур текста
│   ├── jni_bridge.rs           # Обёртка JNI для системных вызовов
│   └── ffi.rs                  # FFI-биндинги Android NDK, EGL, GLES2 и JNI
├── android/                    # Платформенный слой Android (фоновая работа и права)
│   ├── AndroidManifest.xml     # Разрешения, MainActivity и TimerForegroundService
│   ├── res/                    # Ресурсы и иконки приложения (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Наследник NativeActivity, разрешения, системные бары
│       ├── TimerForegroundService.java # Фоновый таймер, WakeLock, уведомления и сигнал
│       └── TextRenderer.java           # Растеризация UTF-8 и эмодзи системными шрифтами
└── scripts/
    └── build-apk.sh            # Воспроизводимая сборка готового APK
```

## Сборка

### Требования

- `rustc` с таргетом `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тесты (Rust)

```bash
cargo test --lib
```

### Сборка APK

```bash
bash scripts/build-apk.sh
```

Готовый подписанный файл появится по пути `BusyaTimer.apk`.

## Лицензия

Проект распространяется под лицензией [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
