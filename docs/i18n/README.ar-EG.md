<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · **🇪🇬 مصري** · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

<div dir="rtl">

# BusyaTimerNEW

**BusyaTM Timer** هو تايمر بسيط وسريع وبيهتم بالخصوصية لأجهزة Android.
الواجهة ومنطق العدّ التنازلي والثيمات والترجمة والإعدادات اتكتبوا بالكامل من جديد بـ **Rust (OpenGL ES 2.0 + NativeActivity)**، وطبقة خفيفة من **Java** بتتولى بس صلاحيات النظام والخدمة في الخلفية والإشعارات والمنبّه وخطوط النظام.

## المميزات

- **واجهة Rust أصلية**: رسم بأشكال SDF ناعمة على OpenGL ES 2.0 من غير WebView ومن غير مكتبات خارجية.
- **بيشتغل في الخلفية**: خدمة Android `ForegroundService` مع `PARTIAL_WAKE_LOCK` وإشعار ثابت فيه عدّ تنازلي حي وزرار إيقاف.
- **صوت تنبيه واهتزاز**: نغمة من 5 نبضات بتردد `800 Hz` (زي النسخة الأصلية) واهتزاز لما يوصل لصفر، حتى في الخلفية.
- **إدخال وقت ذكي**: شاشة مريحة للساعات والدقايق والثواني مع زراير `−`/`+` ولوحة أرقام مدمجة.
- **3 ثيمات**: فاتح 🌞، غامق 🌛، وأزرق 🔵.
- **33 لغة للواجهة**: ترجمة كاملة لكل الزراير والإعدادات والثيمات والتذييل القانوني مع دعم السيريلية وCJK والعبري والأرمني والجورجي والإيموجي.
- **وحدات وقت مرنة**: مفاتيح لإظهار أو إخفاء الساعات والدقايق والثواني والملي ثانية.
- **حفظ الإعدادات محلياً**: الثيم واللغة والوحدات والقيمة الابتدائية بيتحفظوا على جهازك نفسه.
- **الخصوصية**: 0 إعلانات، 0 تتبع، 0 طلبات إنترنت.

## هيكل المشروع

```text
BusyaTimerNEW/
├── LICENSE                     # رخصة Unlicense
├── README.md                   # توثيق المشروع
├── Cargo.toml                  # إعدادات حزمة Rust
├── .gitignore
├── .github/workflows/build.yml # اختبارات CI
├── src/                        # السورس كود بـ Rust (الواجهة والمنطق)
│   ├── lib.rs                  # نقطة دخول ANativeActivity ودورة الرسم
│   ├── app.rs                  # الشاشة والنوافذ واللمس وحفظ الإعدادات
│   ├── timer.rs                # محرك العدّ التنازلي والتنسيق
│   ├── theme.rs                # ألوان Light / Dark / Blue
│   ├── i18n.rs                 # الترجمات لـ 33 لغة
│   ├── renderer.rs             # راسم OpenGL ES 2.0 SDF وكاش النصوص
│   ├── jni_bridge.rs           # غلاف JNI لنداءات النظام
│   └── ffi.rs                  # روابط FFI لـ Android NDK وEGL وGLES2 وJNI
├── android/                    # طبقة Android (الخلفية والصلاحيات)
│   ├── AndroidManifest.xml     # الصلاحيات وMainActivity وTimerForegroundService
│   ├── res/                    # الموارد وأيقونات التطبيق (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # ابن NativeActivity والصلاحيات وأشرطة النظام
│       ├── TimerForegroundService.java # تايمر الخلفية وWakeLock والإشعارات والمنبّه
│       └── TextRenderer.java           # رسم UTF-8 والإيموجي بخطوط النظام
└── scripts/
    └── build-apk.sh            # سكريبت بناء APK قابل للتكرار
```

## البناء

### المتطلبات

- `rustc` مع تارجت `aarch64-linux-android`
- `openjdk-21` (`javac`، `keytool`)
- `aapt2`، `d8`، `zipalign`، `apksigner`، `zip`

### الاختبارات (Rust)

```bash
cargo test --lib
```

### بناء APK

```bash
bash scripts/build-apk.sh
```

الملف الجاهز المتوقّع هيظهر في المسار `BusyaTimer.apk`.

## الرخصة

المشروع متوزّع تحت رخصة [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*

</div>
