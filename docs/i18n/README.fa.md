<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · **🇮🇷 فارسی** · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

<div dir="rtl">

# BusyaTimerNEW

**BusyaTM Timer** یک تایمر مینیمال، سریع و خصوصی برای Android است.
رابط کاربری، منطق شمارش معکوس، پوسته‌ها، بومی‌سازی و تنظیمات به‌طور کامل با **Rust (OpenGL ES 2.0 + NativeActivity)** بازنویسی شده‌اند و یک لایه نازک **Java** فقط مسئول مجوزهای سیستم، سرویس پس‌زمینه، اعلان‌ها، زنگ هشدار و فونت‌های سیستم است.

## ویژگی‌ها

- **رابط کاربری بومی Rust**: رندر با هندسه SDF هموار در OpenGL ES 2.0 بدون WebView و بدون کتابخانه خارجی.
- **اجرا در پس‌زمینه**: Android `ForegroundService` همراه با `PARTIAL_WAKE_LOCK`، اعلان دائمی با شمارش معکوس زنده و دکمه توقف.
- **هشدار صوتی و لرزش**: بوق ۵‌پالسی `800 Hz` (مانند نسخه اصلی) و لرزش هنگام رسیدن به صفر، حتی در پس‌زمینه.
- **ورود هوشمند زمان**: پنجره راحت شامل ساعت، دقیقه، ثانیه، دکمه‌های `−`/`+` و صفحه‌کلید عددی داخلی.
- **۳ پوسته ظاهری**: روشن 🌞، تاریک 🌛 و آبی 🔵.
- **۳۳ زبان رابط کاربری**: ترجمه کامل تمام دکمه‌ها، تنظیمات، پوسته‌ها و پاورقی حقوقی با پشتیبانی از سیریلیک، CJK، عبری، ارمنی، گرجی و ایموجی.
- **واحدهای منعطف**: کلیدهای نمایش یا پنهان‌سازی ساعت، دقیقه، ثانیه و میلی‌ثانیه.
- **ذخیره محلی تنظیمات**: پوسته، زبان، واحدها و مقدار شروع به‌صورت محلی روی دستگاه ذخیره می‌شوند.
- **حریم خصوصی**: ۰ تبلیغ، ۰ ردیاب، ۰ درخواست اینترنتی.

## ساختار پروژه

```text
BusyaTimerNEW/
├── LICENSE                     # مجوز Unlicense
├── README.md                   # مستندات پروژه
├── Cargo.toml                  # پیکربندی بسته Rust
├── .gitignore
├── .github/workflows/build.yml # آزمون‌های CI
├── src/                        # کد منبع Rust (رابط کاربری و منطق)
│   ├── lib.rs                  # نقطه ورود ANativeActivity و حلقه رندر
│   ├── app.rs                  # صفحه، پنجره‌ها، لمس و ذخیره تنظیمات
│   ├── timer.rs                # موتور شمارش معکوس و قالب‌بندی
│   ├── theme.rs                # پالت‌های Light / Dark / Blue
│   ├── i18n.rs                 # ترجمه به ۳۳ زبان
│   ├── renderer.rs             # رندرر OpenGL ES 2.0 SDF و حافظه پنهان متن
│   ├── jni_bridge.rs           # پوشش JNI برای فراخوانی‌های سیستم
│   └── ffi.rs                  # پیوندهای FFI برای Android NDK، EGL، GLES2 و JNI
├── android/                    # لایه پلتفرم Android (پس‌زمینه و مجوزها)
│   ├── AndroidManifest.xml     # مجوزها، MainActivity و TimerForegroundService
│   ├── res/                    # منابع و آیکون‌های برنامه (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # زیرکلاس NativeActivity، مجوزها، نوارها
│       ├── TimerForegroundService.java # تایمر پس‌زمینه، WakeLock، اعلان‌ها و زنگ
│       └── TextRenderer.java           # رستر کردن UTF-8 و ایموجی با فونت سیستم
└── scripts/
    └── build-apk.sh            # اسکریپت ساخت تکرارپذیر APK
```

## ساخت

### پیش‌نیازها

- `rustc` با هدف `aarch64-linux-android`
- `openjdk-21` (`javac`، `keytool`)
- `aapt2`، `d8`، `zipalign`، `apksigner`، `zip`

### آزمون‌ها (Rust)

```bash
cargo test --lib
```

### ساخت APK

```bash
bash scripts/build-apk.sh
```

فایل امضاشده نهایی در مسیر `BusyaTimer.apk` ساخته می‌شود.

## مجوز

این پروژه تحت مجوز [Unlicense](../../LICENSE) منتشر می‌شود.

*BusyaTM — protect your privacy.*

</div>
