<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · **🇸🇦 العربية** · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

<div dir="rtl">

# BusyaTimerNEW

**BusyaTM Timer** مؤقت بسيط وسريع ويحترم الخصوصية لأجهزة Android.
أُعيدت كتابة الواجهة ومنطق العدّ التنازلي والسمات والترجمة والإعدادات بالكامل بلغة **Rust (OpenGL ES 2.0 + NativeActivity)**، بينما تتولى طبقة رقيقة من **Java** صلاحيات النظام والخدمة الخلفية والإشعارات والمنبّه وخطوط النظام فقط.

## الميزات

- **واجهة Rust أصلية**: تصيير هندسي SDF مضاد للتعرّج على OpenGL ES 2.0 دون WebView ودون مكتبات خارجية.
- **العمل في الخلفية**: خدمة Android `ForegroundService` مع `PARTIAL_WAKE_LOCK` وإشعار دائم يعرض العدّ التنازلي المباشر وزر الإيقاف.
- **تنبيه صوتي واهتزاز**: نغمة من 5 نبضات بتردد `800 Hz` (كما في النسخة الأصلية) مع اهتزاز عند الوصول إلى الصفر، حتى في الخلفية.
- **إدخال ذكي للوقت**: نافذة مريحة للساعات والدقائق والثواني مع أزرار `−`/`+` ولوحة أرقام مدمجة.
- **3 سمات مظهر**: فاتحة 🌞، داكنة 🌛، وزرقاء 🔵.
- **33 لغة واجهة**: ترجمة كاملة لجميع الأزرار والإعدادات والسمات والتذييل القانوني مع دعم السيريلية وCJK والعبرية والأرمنية والجورجية والرموز التعبيرية.
- **وحدات زمنية مرنة**: مفاتيح لإظهار أو إخفاء الساعات والدقائق والثواني والأجزاء من الألف من الثانية.
- **حفظ الإعدادات محلياً**: تُحفظ السمة واللغة والوحدات والقيمة الابتدائية على الجهاز نفسه.
- **الخصوصية**: 0 إعلانات، 0 متعقبات، 0 طلبات إنترنت.

## بنية المشروع

```text
BusyaTimerNEW/
├── LICENSE                     # رخصة Unlicense
├── README.md                   # توثيق المشروع
├── Cargo.toml                  # إعداد حزمة Rust
├── .gitignore
├── .github/workflows/build.yml # اختبارات التكامل المستمر (CI)
├── src/                        # الشيفرة المصدرية بلغة Rust (الواجهة والمنطق)
│   ├── lib.rs                  # نقطة دخول ANativeActivity وحلقة التصيير
│   ├── app.rs                  # الشاشة والنوافذ واللمس وحفظ الإعدادات
│   ├── timer.rs                # محرك العدّ التنازلي والتنسيق
│   ├── theme.rs                # لوحات ألوان Light / Dark / Blue
│   ├── i18n.rs                 # الترجمات إلى 33 لغة
│   ├── renderer.rs             # مُصيّر OpenGL ES 2.0 SDF وذاكرة تخزين النصوص
│   ├── jni_bridge.rs           # غلاف JNI لاستدعاءات النظام
│   └── ffi.rs                  # روابط FFI لـ Android NDK وEGL وGLES2 وJNI
├── android/                    # طبقة منصة Android (الخلفية والصلاحيات)
│   ├── AndroidManifest.xml     # الأذونات وMainActivity وTimerForegroundService
│   ├── res/                    # الموارد وأيقونات التطبيق (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # وريث NativeActivity والأذونات وأشرطة النظام
│       ├── TimerForegroundService.java # مؤقت الخلفية وWakeLock والإشعارات والمنبّه
│       └── TextRenderer.java           # تصيير UTF-8 والرموز التعبيرية بخطوط النظام
└── scripts/
    └── build-apk.sh            # سكربت بناء APK قابل للتكرار
```

## البناء

### المتطلبات

- `rustc` مع الهدف `aarch64-linux-android`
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

سيظهر الملف الموقّع الجاهز في المسار `BusyaTimer.apk`.

## الرخصة

المشروع موزّع بموجب رخصة [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*

</div>
