<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · **🇧🇾 Беларуская** · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** — мінімалістычны, хуткі і прыватны таймер для Android.
Інтэрфейс, логіка адліку, тэмы, лакалізацыя і налады цалкам перапісаны на **Rust (OpenGL ES 2.0 + NativeActivity)**, а тонкі слой на **Java** адказвае толькі за сістэмныя дазволы, фонавы сэрвіс, апавяшчэнні, будзільнік і сістэмныя шрыфты.

## Магчымасці

- **Натыўны Rust UI**: рэндэрынг з anti-aliased SDF-геаметрыяй на OpenGL ES 2.0 без WebView і старонніх бібліятэк.
- **Праца ў фоне**: Android `ForegroundService` з `PARTIAL_WAKE_LOCK`, пастаянным апавяшчэннем з жывым зваротным адлікам і кнопкай прыпынення.
- **Гукавы сігнал і вібрацыя**: 5-імпульсны сігнал `800 Hz` (як у арыгінальнай версіі) і вібрацыя пры дасягненні нуля, нават у фоне.
- **Разумны ўвод часу**: зручнае мадальнае акно з гадзінамі, хвілінамі, секундамі, кнопкамі `−`/`+` і ўбудаванай лічбавай клавіятурай.
- **3 тэмы афармлення**: Светлая 🌞, Цёмная 🌛 і Сіняя 🔵.
- **33 мовы інтэрфейсу**: поўны пераклад усіх кнопак, налад, тэм і юрыдычнага футара з падтрымкай кірыліцы, CJK, іўрыту, армянскай, грузінскай і эмодзі.
- **Гнуткія адзінкі вымярэння**: пераключальнікі адлюстравання гадзін, хвілін, секунд і мілісекунд.
- **Захаванне налад**: тэма, мова, адзінкі часу і стартавае значэнне захоўваюцца лакальна на прыладзе.
- **Прыватнасць**: 0 рэкламы, 0 трэкераў, 0 інтэрнэт-запытаў.

## Структура праекта

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Дакументацыя праекта
├── Cargo.toml                  # Канфігурацыя Rust-пакета
├── .gitignore
├── .github/workflows/build.yml # CI-тэсты
├── src/                        # Зыходнікі на Rust (інтэрфейс і логіка)
│   ├── lib.rs                  # Кропка ўваходу ANativeActivity і цыкл рэндэру
│   ├── app.rs                  # Экран, мадальныя вокны, touch і захаванне налад
│   ├── timer.rs                # Рухавік зваротнага адліку і фарматаванне
│   ├── theme.rs                # Палітры Light / Dark / Blue
│   ├── i18n.rs                 # Пераклады на 33 мовы
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рэндэрар і кэш тэкстур тэксту
│   ├── jni_bridge.rs           # Абгортка JNI для сістэмных выклікаў
│   └── ffi.rs                  # FFI-біндзінгі Android NDK, EGL, GLES2 і JNI
├── android/                    # Платформавы слой Android (фонавая праца і правы)
│   ├── AndroidManifest.xml     # Дазволы, MainActivity і TimerForegroundService
│   ├── res/                    # Рэсурсы і іконкі дадатку (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Нашчадак NativeActivity, дазволы, сістэмныя бары
│       ├── TimerForegroundService.java # Фонавы таймер, WakeLock, апавяшчэнні і сігнал
│       └── TextRenderer.java           # Растэрызацыя UTF-8 і эмодзі сістэмнымі шрыфтамі
└── scripts/
    └── build-apk.sh            # Узнаўляльная зборка гатовага APK
```

## Зборка

### Патрабаванні

- `rustc` з таргетам `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тэсты (Rust)

```bash
cargo test --lib
```

### Зборка APK

```bash
bash scripts/build-apk.sh
```

Гатовы падпісаны файл з'явіцца па шляху `BusyaTimer.apk`.

## Ліцэнзія

Праект распаўсюджваецца па ліцэнзіі [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
