<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · **🇨🇳 简体中文** · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** 是一款简洁、快速且注重隐私的 Android 计时器。
界面、倒计时逻辑、主题、本地化与设置完全使用 **Rust（OpenGL ES 2.0 + NativeActivity）** 重写，轻量级 **Java** 层仅负责系统权限、后台服务、通知、闹铃与系统字体。

## 功能特性

- **原生 Rust UI**：基于 OpenGL ES 2.0 的抗锯齿 SDF 几何渲染，无需 WebView 或第三方库。
- **后台运行**：Android `ForegroundService` 配合 `PARTIAL_WAKE_LOCK`，提供带实时倒计时与停止按钮的常驻通知。
- **声音提示与震动**：归零时发出 5 脉冲 `800 Hz` 提示音（与原版一致）并震动，后台也能正常触发。
- **智能时间输入**：便捷弹窗支持时、分、秒、`−`/`+` 按钮及内置数字键盘。
- **3 套外观主题**：浅色 🌞、深色 🌛 与蓝色 🔵。
- **33 种界面语言**：完整翻译所有按钮、设置、主题与法务页脚，支持西里尔字母、CJK、希伯来语、亚美尼亚语、格鲁吉亚语与表情符号。
- **灵活时间单位**：可切换显示小时、分钟、秒和毫秒。
- **本地保存设置**：主题、语言、时间单位与初始值保存在设备本地。
- **隐私保护**：0 广告、0 追踪器、0 网络请求。

## 项目结构

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense 许可
├── README.md                   # 项目文档
├── Cargo.toml                  # Rust 包配置
├── .gitignore
├── .github/workflows/build.yml # CI 测试
├── src/                        # Rust 源码（界面与逻辑）
│   ├── lib.rs                  # ANativeActivity 入口与渲染循环
│   ├── app.rs                  # 画面、弹窗、触控与设置保存
│   ├── timer.rs                # 倒计时引擎与格式化
│   ├── theme.rs                # Light / Dark / Blue 配色方案
│   ├── i18n.rs                 # 33 种语言翻译
│   ├── renderer.rs             # OpenGL ES 2.0 SDF 渲染器与文字纹理缓存
│   ├── jni_bridge.rs           # 系统调用的 JNI 封装
│   └── ffi.rs                  # Android NDK、EGL、GLES2 与 JNI FFI 绑定
├── android/                    # Android 平台层（后台运行与权限）
│   ├── AndroidManifest.xml     # 权限、MainActivity 与 TimerForegroundService
│   ├── res/                    # 资源与应用图标 (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity 子类、权限、系统栏
│       ├── TimerForegroundService.java # 后台计时器、WakeLock、通知与提示音
│       └── TextRenderer.java           # 使用系统字体光栅化 UTF-8 与表情符号
└── scripts/
    └── build-apk.sh            # 可复现的 APK 构建脚本
```

## 构建方法

### 环境要求

- 支持 `aarch64-linux-android` 目标的 `rustc`
- `openjdk-21`（`javac`、`keytool`）
- `aapt2`、`d8`、`zipalign`、`apksigner`、`zip`

### 测试 (Rust)

```bash
cargo test --lib
```

### 构建 APK

```bash
bash scripts/build-apk.sh
```

已签名的 APK 将输出至 `BusyaTimer.apk`。

## 许可证

本项目遵循 [Unlicense](../../LICENSE) 许可发布。

*BusyaTM — protect your privacy.*
