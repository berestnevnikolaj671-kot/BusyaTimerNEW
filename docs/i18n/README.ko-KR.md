<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · **🇰🇷 한국어** · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer**는 Android용 미니멀하고 빠르며 개인정보 보호를 중시하는 타이머입니다.
인터페이스, 카운트다운 로직, 테마, 로컬라이제이션, 설정이 모두 **Rust(OpenGL ES 2.0 + NativeActivity)**로 재작성되었으며, 얇은 **Java** 계층은 시스템 권한, 백그라운드 서비스, 알림, 알람, 시스템 폰트만 담당합니다.

## 주요 기능

- **네이티브 Rust UI**: WebView와 외부 라이브러리 없이 OpenGL ES 2.0 기반 안티앨리어싱 SDF 지오메트리 렌더링.
- **백그라운드 실행**: `PARTIAL_WAKE_LOCK`이 적용된 Android `ForegroundService`, 실시간 카운트다운과 정지 버튼이 있는 상시 알림.
- **알람 소리 및 진동**: 0에 도달하면 백그라운드에서도 5펄스 `800 Hz` 신호음(원본과 동일)과 진동 발생.
- **스마트 시간 입력**: 시, 분, 초, `−`/`+` 버튼, 내장 숫자 키패드가 포함된 편리한 모달 다이얼로그.
- **3가지 테마**: 라이트 🌞, 다크 🌛, 블루 🔵.
- **33개 인터페이스 언어**: 키릴 문자, CJK, 히브리어, 아르메니아어, 조지아어, 이모지를 지원하는 모든 버튼, 설정, 테마, 법적 푸터의 완전 번역.
- **유연한 시간 단위**: 시, 분, 초, 밀리초 표시 전환 스위치.
- **설정 저장**: 테마, 언어, 시간 단위, 초기값이 기기에 로컬로 저장됩니다.
- **개인정보 보호**: 광고 0개, 추적기 0개, 인터넷 요청 0건.

## 프로젝트 구조

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # 프로젝트 문서
├── Cargo.toml                  # Rust 패키지 설정
├── .gitignore
├── .github/workflows/build.yml # CI 테스트
├── src/                        # Rust 소스 코드 (UI 및 로직)
│   ├── lib.rs                  # ANativeActivity 진입점 및 렌더 루프
│   ├── app.rs                  # 화면, 모달, 터치 및 설정 저장
│   ├── timer.rs                # 카운트다운 엔진 및 포맷팅
│   ├── theme.rs                # Light / Dark / Blue 팔레트
│   ├── i18n.rs                 # 33개 언어 번역
│   ├── renderer.rs             # OpenGL ES 2.0 SDF 렌더러 및 텍스트 텍스처 캐시
│   ├── jni_bridge.rs           # 시스템 호출용 JNI 래퍼
│   └── ffi.rs                  # Android NDK, EGL, GLES2, JNI FFI 바인딩
├── android/                    # Android 플랫폼 계층 (백그라운드 및 권한)
│   ├── AndroidManifest.xml     # 권한, MainActivity 및 TimerForegroundService
│   ├── res/                    # 리소스 및 앱 아이콘 (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity 하위 클래스, 권한, 시스템 바
│       ├── TimerForegroundService.java # 백그라운드 타이머, WakeLock, 알림 및 신호
│       └── TextRenderer.java           # 시스템 폰트 기반 UTF-8 및 이모지 래스터화
└── scripts/
    └── build-apk.sh            # 재현 가능한 APK 빌드 스크립트
```

## 빌드

### 요구 사항

- `aarch64-linux-android` 타깃이 있는 `rustc`
- `openjdk-21` (`javac`, `keytool`)
- `aapt2`, `d8`, `zipalign`, `apksigner`, `zip`

### 테스트 (Rust)

```bash
cargo test --lib
```

### APK 빌드

```bash
bash scripts/build-apk.sh
```

서명된 APK 파일이 `BusyaTimer.apk` 경로에 생성됩니다.

## 라이선스

이 프로젝트는 [Unlicense](../../LICENSE) 라이선스로 배포됩니다.

*BusyaTM — protect your privacy.*
