<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · **🇦🇿 Azərbaycanca** · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** Android üçün minimalist, sürətli və məxfiliyi qoruyan taymerdir.
İnterfeys, gerisayım məntiqi, mövzular, lokallaşdırma və parametrlər tamamilə **Rust (OpenGL ES 2.0 + NativeActivity)** dilində yenidən yazılıb; incə **Java** qatı isə yalnız sistem icazələri, arxa plan xidməti, bildirişlər, zəng və sistem şriftlərinə cavabdehdir.

## Xüsusiyyətlər

- **Yerli Rust UI**: WebView və xarici kitabxanalar olmadan OpenGL ES 2.0 üzərində hamarlaşdırılmış SDF-həndəsə renderinqi.
- **Arxa planda iş**: `PARTIAL_WAKE_LOCK` ilə Android `ForegroundService`, canlı gerisayım və dayandırma düyməsi olan daimi bildiriş.
- **Səsli siqnal və titrəmə**: sıfıra çatanda (arxa planda da) 5 impulslu `800 Hz` siqnal (orijinal versiyadakı kimi) və titrəmə.
- **Ağıllı vaxt daxiletmə**: saat, dəqiqə, saniyə, `−`/`+` düymələri və daxili rəqəm klaviaturası olan rahat modal pəncərə.
- **3 mövzu**: Açıq 🌞, Tünd 🌛 və Mavi 🔵.
- **33 interfeys dili**: kiril, CJK, ivrit, erməni, gürcü və emoji dəstəyi ilə bütün düymələrin, parametrlərin, mövzuların və hüquqi altlığın tam tərcüməsi.
- **Çevik vahidlər**: saat, dəqiqə, saniyə və millisaniyəni göstərmək üçün açarlar.
- **Yerli saxlama**: mövzu, dil, vahidlər və başlanğıc dəyər cihazda lokal olaraq saxlanılır.
- **Məxfilik**: 0 reklam, 0 izləyici, 0 internet sorğusu.

## Layihənin strukturu

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Layihə sənədləri
├── Cargo.toml                  # Rust paket konfiqurasiyası
├── .gitignore
├── .github/workflows/build.yml # CI testləri
├── src/                        # Rust mənbə kodu (UI və məntiq)
│   ├── lib.rs                  # ANativeActivity giriş nöqtəsi və render dövrü
│   ├── app.rs                  # Ekran, modallar, toxunuş və parametrlər
│   ├── timer.rs                # Gerisayım mühərriki və formatlama
│   ├── theme.rs                # Light / Dark / Blue palitraları
│   ├── i18n.rs                 # 33 dilə tərcümələr
│   ├── renderer.rs             # OpenGL ES 2.0 SDF-renderer və mətn keşi
│   ├── jni_bridge.rs           # Sistem çağırışları üçün JNI örtüyü
│   └── ffi.rs                  # Android NDK, EGL, GLES2 və JNI FFI bağlamaları
├── android/                    # Android platforma qatı (arxa plan və icazələr)
│   ├── AndroidManifest.xml     # İcazələr, MainActivity və TimerForegroundService
│   ├── res/                    # Resurslar və tətbiq ikonları (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity törəməsi, icazələr, çubuqlar
│       ├── TimerForegroundService.java # Arxa plan taymeri, WakeLock, bildirişlər
│       └── TextRenderer.java           # Sistem şriftləri ilə UTF-8 və emoji rasterizasiyası
└── scripts/
    └── build-apk.sh            # Təkrarlanabilir APK yığma skripti
```

## Yığma

### Tələblər

- `aarch64-linux-android` hədəfi ilə `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Testlər (Rust)

```bash
cargo test --lib
```

### APK yığmaq

```bash
bash scripts/build-apk.sh
```

İmzalanmış fayl `BusyaTimer.apk` yolunda yaradılacaq.

## Lisenziya

Layihə [Unlicense](../../LICENSE) lisenziyası ilə yayılır.

*BusyaTM — protect your privacy.*
