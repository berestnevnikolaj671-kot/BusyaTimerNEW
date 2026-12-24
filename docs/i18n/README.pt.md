<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · **🇵🇹 Português** · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** é um temporizador minimalista, rápido e privado para Android.
A interface, a lógica de contagem regressiva, os temas, a localização e as definições foram totalmente reescritos em **Rust (OpenGL ES 2.0 + NativeActivity)**, enquanto uma camada leve em **Java** trata apenas das permissões do sistema, serviço em segundo plano, notificações, alarme e tipos de letra do sistema.

## Funcionalidades

- **UI nativa em Rust**: renderização com geometria SDF suavizada em OpenGL ES 2.0, sem WebView nem bibliotecas externas.
- **Execução em segundo plano**: Android `ForegroundService` com `PARTIAL_WAKE_LOCK`, notificação persistente com contagem em tempo real e botão de parar.
- **Alerta sonoro e vibração**: sinal de 5 impulsos a `800 Hz` (como na versão original) e vibração ao chegar a zero, mesmo em segundo plano.
- **Entrada inteligente de tempo**: janela modal prática com horas, minutos, segundos, botões `−`/`+` e teclado numérico integrado.
- **3 temas**: Claro 🌞, Escuro 🌛 e Azul 🔵.
- **33 idiomas de interface**: tradução completa de todos os botões, definições, temas e rodapé legal com suporte para cirílico, CJK, hebraico, arménio, georgiano e emojis.
- **Unidades flexíveis**: seletores para mostrar ou ocultar horas, minutos, segundos e milissegundos.
- **Persistência local**: tema, idioma, unidades e valor inicial são guardados localmente no dispositivo.
- **Privacidade**: 0 anúncios, 0 rastreadores, 0 pedidos de rede.

## Estrutura do Projeto

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # Documentação do projeto
├── Cargo.toml                  # Configuração do pacote Rust
├── .gitignore
├── .github/workflows/build.yml # Testes de CI
├── src/                        # Código fonte em Rust (UI e lógica)
│   ├── lib.rs                  # Ponto de entrada ANativeActivity e ciclo de renderização
│   ├── app.rs                  # Ecrã, modais, toque e armazenamento de definições
│   ├── timer.rs                # Motor de contagem regressiva e formatação
│   ├── theme.rs                # Paletas Light / Dark / Blue
│   ├── i18n.rs                 # Traduções para 33 idiomas
│   ├── renderer.rs             # Renderizador OpenGL ES 2.0 SDF e cache de texturas
│   ├── jni_bridge.rs           # Wrapper JNI para chamadas do sistema
│   └── ffi.rs                  # Bindings FFI para Android NDK, EGL, GLES2 e JNI
├── android/                    # Camada da plataforma Android (segundo plano e permissões)
│   ├── AndroidManifest.xml     # Permissões, MainActivity e TimerForegroundService
│   ├── res/                    # Recursos e ícones da aplicação (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # Subclasse de NativeActivity, permissões, barras
│       ├── TimerForegroundService.java # Temporizador em segundo plano, WakeLock e som
│       └── TextRenderer.java           # Rasterização UTF-8 e emojis com fontes do sistema
└── scripts/
    └── build-apk.sh            # Script de compilação reprodutível do APK
```

## Compilação

### Requisitos

- `rustc` com o alvo `aarch64-linux-android`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### Testes (Rust)

```bash
cargo test --lib
```

### Compilar APK

```bash
bash scripts/build-apk.sh
```

O ficheiro assinado final será criado em `BusyaTimer.apk`.

## Licença

Distribuído sob a licença [Unlicense](../../LICENSE).

*BusyaTM — protect your privacy.*
