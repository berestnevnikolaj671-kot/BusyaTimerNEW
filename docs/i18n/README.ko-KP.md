<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · **🇰🇵 조선말** · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer**는 Android용 간결하고 빠르며 사생활보호를 중시하는 계시계입니다.
대면부, 거꾸로세기 론리, 주제, 지역화 및 설정이 모두 **Rust(OpenGL ES 2.0 + NativeActivity)**로 새로 작성되였으며 얇은 **Java** 층은 체계권한, 배후봉사, 알림, 자명종 및 체계서체만을 담당합니다.

## 기능

- **본래의 Rust UI**: WebView나 외부 서고 없이 OpenGL ES 2.0에서 매끄러운 SDF 기하묘사 수행.
- **배후동작**: `PARTIAL_WAKE_LOCK`가 있는 Android `ForegroundService`, 실시간 거꾸로세기와 중지단추가 있는 상시 알림.
- **음향신호 및 진동**: 령에 도달하면 배후에서도 5펄스 `800 Hz` 신호(원판과 동일)와 진동 발생.
- **지능형 시간입력**: 시간, 분, 초, `−`/`+` 단추 및 내장 수자건반이 있는 편리한 대화창.
- **3가지 주제**: 밝음 🌞, 어두움 🌛, 파랑 🔵.
- **33개 대면부 언어**: 키릴문자, CJK, 히브리어, 아르메니아어, 그루지야어 및 에모지를 지원하는 모든 단추, 설정, 주제, 법적 하단부 완전번역.
- **유연한 시간단위**: 시간, 분, 초, 밀리초 표시 전환기.
- **설정 보관**: 주제, 언어, 단위, 초기값은 장치 본기에 보관됩니다.
- **사생활보호**: 광고 0, 추적기 0, 인터네트 요청 0.

## 과제구조

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # 과제 문서
├── Cargo.toml                  # Rust 꾸러미 구성
├── .gitignore
├── .github/workflows/build.yml # CI 시험
├── src/                        # Rust 원시코드 (UI 및 론리)
│   ├── lib.rs                  # ANativeActivity 진입점 및 묘사 순환
│   ├── app.rs                  # 화면, 대화창, 접촉 및 설정 보관
│   ├── timer.rs                # 거꾸로세기 기관 및 서식지정
│   ├── theme.rs                # Light / Dark / Blue 색조
│   ├── i18n.rs                 # 33개 언어 번역
│   ├── renderer.rs             # OpenGL ES 2.0 SDF 묘사기 및 본문 캐시
│   ├── jni_bridge.rs           # 체계 호출용 JNI 포장
│   └── ffi.rs                  # Android NDK, EGL, GLES2 및 JNI FFI 결합
├── android/                    # Android 기반층 (배후동작 및 권한)
│   ├── AndroidManifest.xml     # 권한, MainActivity 및 TimerForegroundService
│   ├── res/                    # 자원 및 상징 (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity 파생, 권한, 체계막대
│       ├── TimerForegroundService.java # 배후 계시계, WakeLock, 알림 및 신호
│       └── TextRenderer.java           # 체계서체로 UTF-8 및 에모지 래스터화
└── scripts/
    └── build-apk.sh            # 재현 가능한 APK 구축 각본
```

## 구축

### 요구사항

- `aarch64-linux-android` 대상을 갖춘 `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### 시험 (Rust)

```bash
cargo test --lib
```

### APK 구축

```bash
bash scripts/build-apk.sh
```

수표된 완성 화일은 `BusyaTimer.apk` 경로에 생성됩니다.

## 사용허가

[The Unlicense](../../LICENSE)에 따라 배포됩니다.

*BusyaTM — protect your privacy.*
