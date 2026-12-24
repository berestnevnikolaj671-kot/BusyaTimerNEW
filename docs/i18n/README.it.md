<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · **🇮🇹 Italiano** · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** è un timer minimalista, veloce e privato per Android.
Interfaccia, logica del conto alla rovescia, temi, localizzazione e impostazioni sono stati riscritti interamente in **Rust (OpenGL ES 2.0 + NativeActivity)**, mentre un sottile livello **Java** gestisce solo i permessi di sistema, il servizio in background, le notifiche, la sveglia e i font di sistema.

## Funzionalità

- **UI nativa in Rust**: rendering con geometria SDF smussata su OpenGL ES 2.0 senza WebView né librerie esterne.
- **Funzionamento in background**: Android `ForegroundService` con `PARTIAL_WAKE_LOCK`, notifica persistente con conto alla rovescia dal vivo e pulsante di arresto.
- **Segnale sonoro e vibrazione**: tono a 5 impulsi a `800 Hz` (come nella versione originale) e vibrazione allo zero, anche in background.
- **Inserimento smart del tempo**: finestra modale comoda con ore, minuti, secondi, pulsanti `−`/`+` e tastierino numerico integrato.
- **3 temi**: Chiaro 🌞, Scuro 🌛 e Blu 🔵.
- **33 lingue dell'interfaccia**: traduzione completa di pulsanti, impostazioni, temi e piè di pagina legale con supporto per cirillico, CJK, ebraico, armeno, georgiano ed emoji.
- **Unità flessibili**: interruttori per mostrare o nascondere ore, minuti, secondi e millisecondi.
- **Salvataggio locale**: tema, lingua, unità e valore iniziale vengono salvati localmente sul dispositivo.
- **Privacy**: 0 pubblicità, 0 tracker, 0 richieste di rete.

## Struttura del progetto

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Documentazione del progetto
├── Cargo.toml                  # Configurazione del pacchetto Rust
├── .gitignore
├── .github/workflows/build.yml # Test CI
├── src/                        # Codice sorgente Rust (UI e logica)
│   ├── lib.rs                  # Punto di ingresso ANativeActivity e ciclo di render
│   ├── app.rs                  # Schermata, modali, tocco e salvataggio impostazioni
│   ├── timer.rs                # Motore di conto alla rovescia e formattazione
│   ├── theme.rs                # Palette Light / Dark / Blue
│   ├── i18n.rs                 # Traduzioni in 33 lingue
│   ├── renderer.rs             # Renderer OpenGL ES 2.0 SDF e cache texture testo
│   ├── jni_bridge.rs           # Wrapper JNI per chiamate di sistema
│   └── ffi.rs                  # Binding FFI per Android NDK, EGL, GLES2 e JNI
├── android/                    # Livello piattaforma Android (background e permessi)
│   ├── AndroidManifest.xml     # Permessi, MainActivity e TimerForegroundService
│   ├── res/                    # Risorse e icone dell'app (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Sottoclasse NativeActivity, permessi, barre
│       ├── TimerForegroundService.java # Timer in background, WakeLock e allarme
│       └── TextRenderer.java           # Rasterizzazione UTF-8 ed emoji con font di sistema
└── scripts/
    └── build-apk.sh            # Script riproducibile per compilare l'APK
```

## Compilazione

### Requisiti

- `rustc` con target `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Test (Rust)

```bash
cargo test --lib
```

### Compilazione APK

```bash
bash scripts/build-apk.sh
```

Il file firmato pronto apparirà in `BusyaTimer.apk`.

## Licenza

Distribuito sotto licenza [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
