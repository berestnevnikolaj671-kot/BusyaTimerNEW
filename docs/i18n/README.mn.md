<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · **🇲🇳 Монгол** · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** нь Android-д зориулсан энгийн, хурдан, нууцлалтай таймер юм.
Интерфейс, тоолох логик, загвар, орчуулга, тохиргоо бүгд **Rust (OpenGL ES 2.0 + NativeActivity)** дээр бүрэн дахин бичигдсэн бол жижиг **Java** давхарга нь зөвхөн системийн зөвшөөрөл, ард талын үйлчилгээ, мэдэгдэл, дохио болон системийн фонтыг хариуцна.

## Боломжууд

- **Уугуул Rust UI**: WebView болон гадны сангүйгээр OpenGL ES 2.0 дээрх anti-aliased SDF-геометрийн рендеринг.
- **Ард талд ажиллах**: `PARTIAL_WAKE_LOCK` бүхий Android `ForegroundService`, амьд тоолол болон зогсоох товчтой байнгын мэдэгдэл.
- **Дуут дохио ба чичиргээ**: тэгд хүрэхэд (ард талд ч мөн адил) 5 импульст `800 Hz` дохио (эх хувилбарын адил) болон чичиргээ.
- **Ухаалаг цаг оруулах**: цаг, минут, секунд, `−`/`+` товч болон суурилуулсан тоон гартай тохиромжтой цонх.
- **3 загвар**: Цайвар 🌞, Бараан 🌛, Цэнхэр 🔵.
- **Интерфейсийн 33 хэл**: кирилл, CJK, еврей, армян, гүрж, эмодзи дэмжлэгтэйгээр бүх товч, тохиргоо, загвар, хууль эрх зүйн хөл мөрийн бүрэн орчуулга.
- **Уян хатан нэгжүүд**: цаг, минут, секунд, миллисекундийг харуулах/нуух сэлгэгчүүд.
- **Тохиргоо хадгалах**: загвар, хэл, нэгж, эхлэх утга төхөөрөмж дээр орон нутагт хадгалагдана.
- **Нууцлал**: 0 зар сурталчилгаа, 0 мөрдөгч, 0 интернэт хүсэлт.

## Төслийн бүтэц

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Төслийн баримт бичиг
├── Cargo.toml                  # Rust багцын тохиргоо
├── .gitignore
├── .github/workflows/build.yml # CI тестүүд
├── src/                        # Rust эх код (UI ба логик)
│   ├── lib.rs                  # ANativeActivity орох цэг ба рендер давталт
│   ├── app.rs                  # Дэлгэц, цонхнууд, мэдрэгч, тохиргоо хадгалах
│   ├── timer.rs                # Ухрах тооллын хөдөлгүүр ба форматлалт
│   ├── theme.rs                # Light / Dark / Blue өнгөний загвар
│   ├── i18n.rs                 # 33 хэлний орчуулга
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-рендерер ба текстийн кэш
│   ├── jni_bridge.rs           # Системийн дуудлагад зориулсан JNI бүрхүүл
│   └── ffi.rs                  # Android NDK, EGL, GLES2, JNI FFI холболтууд
├── android/                    # Android платформын давхарга (ард тал ба эрх)
│   ├── AndroidManifest.xml     # Зөвшөөрөл, MainActivity, TimerForegroundService
│   ├── res/                    # Нөөц ба аппын дүрс (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity удам, зөвшөөрөл, барууд
│       ├── TimerForegroundService.java # Ард талын таймер, WakeLock, мэдэгдэл, дохио
│       └── TextRenderer.java           # Системийн фонтоор UTF-8, эмодзи зурах
└── scripts/
    └── build-apk.sh            # Давтагдах боломжтой APK угсрах скрипт
```

## Угсралт

### Шаардлага

- `aarch64-linux-android` зорилттой `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Тестүүд (Rust)

```bash
cargo test --lib
```

### APK угсрах

```bash
bash scripts/build-apk.sh
```

Гарын үсэгтэй бэлэн файл `BusyaTimer.apk` замд үүснэ.

## Лиценз

Төсөл нь [Unlicense](../../LICENSE) лицензээр түгээгддэг.

*BusyaTM — protect your privacy.*
