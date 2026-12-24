<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · **🇹🇼 繁體中文** · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · [🇯🇵 日本語](README.ja.md) · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** 是一款簡潔、快速且注重隱私的 Android 計時器。
介面、倒數邏輯、主題、本地化與設定全部以 **Rust（OpenGL ES 2.0 + NativeActivity）** 重寫，僅以精簡的 **Java** 層負責系統權限、背景服務、通知、鬧鈴與系統字型。

## 功能特色

- **原生 Rust UI**：以 OpenGL ES 2.0 搭配抗鋸齒 SDF 幾何渲染，不使用 WebView 或第三方程式庫。
- **背景執行**：Android `ForegroundService` 搭配 `PARTIAL_WAKE_LOCK`，並提供含即時倒數與停止按鈕的常駐通知。
- **提示音與震動**：歸零時發出 5 脈衝 `800 Hz` 提示音（與原版相同）並震動，背景狀態亦正常運作。
- **智慧時間輸入**：便利的對話方塊，支援時、分、秒、`−`/`+` 按鈕及內建數字鍵盤。
- **3 種外觀主題**：淺色 🌞、深色 🌛 與藍色 🔵。
- **33 種介面語言**：完整翻譯所有按鈕、設定、主題與法務頁尾，支援西里爾字母、CJK、希伯來文、亞美尼亞文、喬治亞文與表情符號。
- **彈性時間單位**：可切換顯示小時、分鐘、秒與毫秒。
- **設定本機保存**：主題、語言、時間單位與初始數值皆保存在裝置本機。
- **隱私保護**：0 廣告、0 追蹤器、0 網路請求。

## 專案結構

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense 授權
├── README.md                   # 專案文件
├── Cargo.toml                  # Rust 套件設定
├── .gitignore
├── .github/workflows/build.yml # CI 測試
├── src/                        # Rust 原始碼（介面與邏輯）
│   ├── lib.rs                  # ANativeActivity 進入點與渲染迴圈
│   ├── app.rs                  # 畫面、對話方塊、觸控與設定保存
│   ├── timer.rs                # 倒數計時引擎與格式化
│   ├── theme.rs                # Light / Dark / Blue 配色
│   ├── i18n.rs                 # 33 種語言翻譯
│   ├── renderer.rs             # OpenGL ES 2.0 SDF 渲染器與文字貼圖快取
│   ├── jni_bridge.rs           # 系統呼叫的 JNI 封裝
│   └── ffi.rs                  # Android NDK、EGL、GLES2 與 JNI FFI 繫結
├── android/                    # Android 平台層（背景運作與權限）
│   ├── AndroidManifest.xml     # 權限、MainActivity 與 TimerForegroundService
│   ├── res/                    # 資源與應用程式圖示 (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity 子類、權限、系統列
│       ├── TimerForegroundService.java # 背景計時器、WakeLock、通知與提示音
│       └── TextRenderer.java           # 使用系統字型點陣化 UTF-8 與表情符號
└── scripts/
    └── build-apk.sh            # 可重現的 APK 建置腳本
```

## 建置方式

### 需求

- 具備 `aarch64-linux-android` 目標的 `rustc`
- `openjdk-21`（`javac`、`keytool`）
- `aapt2`、`d8`、`zipalign`、`apksigner`、`zip`

### 測試 (Rust)

```bash
cargo test --lib
```

### 建置 APK

```bash
bash scripts/build-apk.sh
```

簽章完成的檔案將輸出至 `BusyaTimer.apk`。

## 授權條款

本專案依據 [Unlicense](../../LICENSE) 釋出。

*BusyaTM — protect your privacy.*
