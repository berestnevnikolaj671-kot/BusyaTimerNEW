<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · **🇷🇺 Саха тыла** · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** — Android-ка аналлаах минималистичнай, түргэн уонна тус билиини харыстыыр таймер.  
Интерфейс, төттөрү ааҕыы логиката, тиэмэлэр, локализация уонна туруоруулар бүтүннүү **Rust (OpenGL ES 2.0 + NativeActivity)** тылыгар саҥаттан суруллубуттара, оттон чараас **Java** араҥата система көҥүллэригэр, кэтэх үлэ сервиһигэр, биллэриилэргэ, будильникка уонна система шрифтэригэр эрэ эппиэттиир.

## Кыахтара

- **Нативнай Rust UI**: WebView уонна туора библиотекалар суох OpenGL ES 2.0 үрдүгэр anti-aliased SDF-геометриялаах рендеринг.
- **Кэтэх үлэ (фон)**: `PARTIAL_WAKE_LOCK` кытта Android `ForegroundService`, тыыннаах төттөрү ааҕыы уонна тохтотор кунуопкалаах куруук көстөр биллэрии.
- **Тыас бэлиэтэ уонна вибрация**: нуулга тиийдэҕинэ кэтэххэ да үлэлиир `800 Hz` 5-импульстаах тыас (маҥнайгы версияҕа курдук) уонна вибрация.
- **Өйдөөх бириэмэ киллэрии**: чаастардаах, мүнүүтэлэрдээх, сөкүүндэлэрдээх, `−`/`+` кунуопкалардаах уонна иһигэр киллэриллибит сыыппара клавиатуралаах табыгастаах модаль түннүк.
- **3 киэргэтии тиэмэтэ**: Сырдык 🌞, Хараҥа 🌛 уонна Күөх 🔵.
- **Интерфейс 33 тыла**: кириллица, CJK, иврит, армян, грузин суруктарын уонна эмодзины өйөөн, бары кунуопкалары, туруоруулары, тиэмэлэри уонна юридическэй футеры толору тылбаастааһын.
- **Уларыйар кээмэй биирдикэлэрэ**: чааһы, мүнүүтэни, сөкүүндэни уонна миллисөкүүндэни көрдөрөр уларытааччылар.
- **Туруоруулары харайыы**: тиэмэ, тыл, бириэмэ биирдикэлэрэ уонна саҕалыыр суолта тэрилгэ олохтоохтук хараллаллар.
- **Тус билии харыстабыла**: 0 реклама, 0 трекер, 0 интернет-ыйытык.

## Бырайыак тутула

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Бырайыак документацията
├── Cargo.toml                  # Rust пакетын конфигурацията
├── .gitignore
├── .github/workflows/build.yml # CI тестэр
├── src/                        # Rust төрүт кодтара (интерфейс уонна логика)
│   ├── lib.rs                  # ANativeActivity киирии туочуката уонна рендер цикла
│   ├── app.rs                  # Экран, модаль түннүктэр, touch уонна туруоруулары харайыы
│   ├── timer.rs                # Төттөрү ааҕыы движога уонна форматтааһын
│   ├── theme.rs                # Light / Dark / Blue палитралара
│   ├── i18n.rs                 # 33 тылга тылбаастар
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендерер уонна тиэкис текстураларын кэһа
│   ├── jni_bridge.rs           # Система ыҥырыыларыгар аналлаах JNI хах
│   └── ffi.rs                  # Android NDK, EGL, GLES2 уонна JNI FFI-биндиннара
├── android/                    # Android платформа араҥата (кэтэх үлэ уонна көҥүллэр)
│   ├── AndroidManifest.xml     # Көҥүллэр, MainActivity уонна TimerForegroundService
│   ├── res/                    # Ресурсалар уонна сыһыарыы иконкалара (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity удьуора, көҥүллэр, система панеллара
│       ├── TimerForegroundService.java # Кэтэх таймер, WakeLock, биллэриилэр уонна тыас
│       └── TextRenderer.java           # Система шрифтэринэн UTF-8 уонна эмодзи растеризацията
└── scripts/
    └── build-apk.sh            # Бэлэм APK хатыланар хомуйуута
```

## Хомуйуу

### Ирдэбиллэр

- `aarch64-linux-android` таргеттаах `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тестэр (Rust)

```bash
cargo test --lib
```

### APK хомуйуу

```bash
bash scripts/build-apk.sh
```

Бэлэм илии баттаммыт файл `BusyaTimer.apk` аадырыска баар буолуо.

## Лицензия

Бырайыак [Unlicense](../../LICENSE) лицензиянан тарҕанар.

*BusyaTM — тус билиигитин харыстааҥ.*
