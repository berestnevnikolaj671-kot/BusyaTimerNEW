<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · **🇪🇸 Español** · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** es un temporizador minimalista, rápido y privado para Android.
La interfaz, la lógica de cuenta atrás, los temas, la localización y los ajustes se han reescrito por completo en **Rust (OpenGL ES 2.0 + NativeActivity)**, mientras que una fina capa en **Java** gestiona únicamente permisos del sistema, el servicio en segundo plano, notificaciones, alarma y fuentes del sistema.

## Características

- **UI nativa en Rust**: renderizado con geometría SDF suavizada en OpenGL ES 2.0 sin WebView ni bibliotecas externas.
- **Funcionamiento en segundo plano**: Android `ForegroundService` con `PARTIAL_WAKE_LOCK`, notificación persistente con cuenta atrás en vivo y botón de detención.
- **Señal sonora y vibración**: tono de 5 pulsos a `800 Hz` (igual que en la versión original) y vibración al llegar a cero, incluso en segundo plano.
- **Entrada inteligente de tiempo**: ventana modal cómoda con horas, minutos, segundos, botones `−`/`+` y teclado numérico integrado.
- **3 temas**: Claro 🌞, Oscuro 🌛 y Azul 🔵.
- **33 idiomas de interfaz**: traducción completa de botones, ajustes, temas y pie legal con soporte para cirílico, CJK, hebreo, armenio, georgiano y emojis.
- **Unidades flexibles**: interruptores para mostrar horas, minutos, segundos y milisegundos.
- **Guardado local**: tema, idioma, unidades y valor inicial se conservan localmente en el dispositivo.
- **Privacidad**: 0 anuncios, 0 rastreadores, 0 peticiones de red.

## Estructura del proyecto

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Documentación del proyecto
├── Cargo.toml                  # Configuración del paquete Rust
├── .gitignore
├── .github/workflows/build.yml # Pruebas CI
├── src/                        # Código fuente en Rust (UI y lógica)
│   ├── lib.rs                  # Punto de entrada ANativeActivity y bucle de renderizado
│   ├── app.rs                  # Pantalla, modales, toque y guardado de ajustes
│   ├── timer.rs                # Motor de cuenta atrás y formato
│   ├── theme.rs                # Paletas Light / Dark / Blue
│   ├── i18n.rs                 # Traducciones a 33 idiomas
│   ├── renderer.rs             # Renderizador OpenGL ES 2.0 SDF y caché de texturas
│   ├── jni_bridge.rs           # Envoltorio JNI para llamadas del sistema
│   └── ffi.rs                  # Enlaces FFI de Android NDK, EGL, GLES2 y JNI
├── android/                    # Capa de plataforma Android (segundo plano y permisos)
│   ├── AndroidManifest.xml     # Permisos, MainActivity y TimerForegroundService
│   ├── res/                    # Recursos e iconos de la app (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Subclase de NativeActivity, permisos, barras
│       ├── TimerForegroundService.java # Temporizador en segundo plano, WakeLock y alarma
│       └── TextRenderer.java           # Rasterización UTF-8 y emojis con fuentes del sistema
└── scripts/
    └── build-apk.sh            # Script reproducible de compilación del APK
```

## Compilación

### Requisitos

- `rustc` con el destino `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Pruebas (Rust)

```bash
cargo test --lib
```

### Compilar APK

```bash
bash scripts/build-apk.sh
```

El archivo firmado aparecerá en `BusyaTimer.apk`.

## Licencia

Publicado bajo la licencia [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
