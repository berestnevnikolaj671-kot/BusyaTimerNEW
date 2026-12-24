<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · **🇹🇷 Türkçe**
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer**, Android için minimalist, hızlı ve gizlilik odaklı bir zamanlayıcıdır.
Arayüz, geri sayım mantığı, temalar, yerelleştirme ve ayarlar tamamen **Rust (OpenGL ES 2.0 + NativeActivity)** ile yeniden yazıldı; ince **Java** katmanı yalnızca sistem izinleri, arka plan servisi, bildirimler, alarm ve sistem yazı tiplerinden sorumludur.

## Özellikler

- **Yerel Rust UI**: WebView veya harici kütüphane olmadan OpenGL ES 2.0 üzerinde kenar yumuşatmalı SDF geometri işleme.
- **Arka planda çalışma**: `PARTIAL_WAKE_LOCK` destekli Android `ForegroundService`, canlı geri sayım ve durdurma düğmeli kalıcı bildirim.
- **Sesli uyarı ve titreşim**: sıfıra ulaştığında arka planda bile 5 darbeli `800 Hz` sinyal (orijinal sürümdeki gibi) ve titreşim.
- **Akıllı zaman girişi**: saat, dakika, saniye, `−`/`+` düğmeleri ve dahili sayısal tuş takımına sahip kullanışlı pencere.
- **3 tema**: Açık 🌞, Koyu 🌛 ve Mavi 🔵.
- **33 arayüz dili**: Kiril, CJK, İbranice, Ermenice, Gürcüce ve emoji desteğiyle tüm düğmeler, ayarlar, temalar ve yasal altbilginin tam çevirisi.
- **Esnek birimler**: saat, dakika, saniye ve milisaniyeyi gösterip gizleme anahtarları.
- **Yerel ayar kaydı**: tema, dil, birimler ve başlangıç değeri cihazda yerel olarak saklanır.
- **Gizlilik**: 0 reklam, 0 izleyici, 0 internet isteği.

## Proje Yapısı

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Proje dokümantasyonu
├── Cargo.toml                  # Rust paket yapılandırması
├── .gitignore
├── .github/workflows/build.yml # CI testleri
├── src/                        # Rust kaynak kodları (UI ve mantık)
│   ├── lib.rs                  # ANativeActivity giriş noktası ve çizim döngüsü
│   ├── app.rs                  # Ekran, pencereler, dokunma ve ayar kaydı
│   ├── timer.rs                # Geri sayım motoru ve biçimlendirme
│   ├── theme.rs                # Light / Dark / Blue paletleri
│   ├── i18n.rs                 # 33 dile çeviriler
│   ├── renderer.rs             # OpenGL ES 2.0 SDF çizici ve metin önbelleği
│   ├── jni_bridge.rs           # Sistem çağrıları için JNI sarmalayıcı
│   └── ffi.rs                  # Android NDK, EGL, GLES2 ve JNI FFI bağlamaları
├── android/                    # Android platform katmanı (arka plan ve izinler)
│   ├── AndroidManifest.xml     # İzinler, MainActivity ve TimerForegroundService
│   ├── res/                    # Kaynaklar ve uygulama simgeleri (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity alt sınıfı, izinler, çubuklar
│       ├── TimerForegroundService.java # Arka plan zamanlayıcı, WakeLock, bildirimler
│       └── TextRenderer.java           # Sistem yazı tipleriyle UTF-8 ve emoji çizimi
└── scripts/
    └── build-apk.sh            # Tekrarlanabilir APK derleme betiği
```

## Derleme

### Gereksinimler

- `aarch64-linux-android` hedefli `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Testler (Rust)

```bash
cargo test --lib
```

### APK Derleme

```bash
bash scripts/build-apk.sh
```

İmzalı dosya `BusyaTimer.apk` yolunda oluşturulacaktır.

## Lisans

Proje [Unlicense](../../LICENSE) lisansı altında dağıtılmaktadır.

*BusyaTM — protect your privacy.*
