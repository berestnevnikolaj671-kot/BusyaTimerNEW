<!-- busya-lang-switcher:start -->
[🏠 README](../../README.md) | [🇷🇺 Русский](README.ru.md) · [🇬🇧 English](README.en.md) · [🇹🇼 繁體中文](README.zh-Hant.md) · [🇨🇳 简体中文](README.zh-Hans.md) · [🇸🇦 العربية](README.ar.md) · [🇧🇾 Беларуская](README.be.md) · [🇩🇪 Deutsch](README.de.md) · [🇫🇮 Suomi](README.fi.md) · [🇵🇹 Português](README.pt.md) · [🇪🇸 Español](README.es.md) · [🏴󠁧󠁢󠁷󠁬󠁳󠁿 Cymraeg](README.cy.md) · [🇺🇦 Українська](README.uk.md) · [🏴󠁧󠁢󠁳󠁣󠁴󠁿 Gàidhlig](README.gd.md) · [🇫🇴 Føroyskt](README.fo.md) · [🇲🇰 Македонски](README.mk.md) · [🇷🇺 Татарча](README.tt.md) · [🇷🇺 Башҡортса](README.ba.md) · [🇷🇺 Саха тыла](README.sah.md) · [🇰🇿 Қазақша](README.kk.md) · [🇦🇿 Azərbaycanca](README.az.md) · [🇲🇳 Монгол](README.mn.md) · [🇮🇪 Gaeilge](README.ga.md) · [🇪🇬 مصري](README.ar-EG.md) · [🇮🇹 Italiano](README.it.md) · [🇮🇷 فارسی](README.fa.md) · [🇰🇵 조선말](README.ko-KP.md) · [🇰🇷 한국어](README.ko-KR.md) · **🇯🇵 日本語** · [🇸🇪 Svenska](README.sv.md) · [🇵🇱 Polski](README.pl.md) · [🇸🇮 Slovenščina](README.sl.md) · [🇷🇸 Српски](README.sr.md) · [🇸🇰 Slovenčina](README.sk.md) · [🇹🇷 Türkçe](README.tr.md)
<!-- busya-lang-switcher:end -->

---

# BusyaTimerNEW

**BusyaTM Timer** は、Android 向けのミニマルで高速・プライバシー重視のタイマーです。
UI・カウントダウン処理・テーマ・ローカライズ・設定はすべて **Rust（OpenGL ES 2.0 + NativeActivity）** で全面的に書き直され、薄い **Java** レイヤーがシステム権限・バックグラウンドサービス・通知・アラーム・システムフォントのみを担当します。

## 主な機能

- **ネイティブ Rust UI**：WebView や外部ライブラリを使わず、OpenGL ES 2.0 のアンチエイリアス SDF ジオメトリで描画。
- **バックグラウンド動作**：`PARTIAL_WAKE_LOCK` 付き Android `ForegroundService`、リアルタイムのカウントダウンと停止ボタンを備えた常駐通知。
- **アラーム音とバイブレーション**：0 になったときバックグラウンドでも 5 パルスの `800 Hz` 信号（オリジナル版と同じ）とバイブレーションでお知らせ。
- **スマートな時間入力**：時・分・秒、`−`/`+` ボタン、内蔵テンキーを備えた使いやすいモーダル。
- **3 種類のテーマ**：ライト 🌞、ダーク 🌛、ブルー 🔵。
- **33 言語のインターフェース**：キリル文字・CJK・ヘブライ語・アルメニア語・ジョージア語・絵文字に対応し、ボタン・設定・テーマ・法的フッターを完全翻訳。
- **柔軟な時間単位**：時・分・秒・ミリ秒の表示を自由に切り替え。
- **設定のローカル保存**：テーマ・言語・単位・初期値をデバイス内にローカル保存。
- **プライバシー**：広告 0・トラッカー 0・インターネット通信 0。

## プロジェクト構成

```text
BusyaTimerNEW/
├── LICENSE                     # Unlicense
├── README.md                   # プロジェクトドキュメント
├── Cargo.toml                  # Rust パッケージ設定
├── .gitignore
├── .github/workflows/build.yml # CI テスト
├── src/                        # Rust ソースコード（UI・ロジック）
│   ├── lib.rs                  # ANativeActivity エントリポイントと描画ループ
│   ├── app.rs                  # 画面・モーダル・タッチ・設定保存
│   ├── timer.rs                # カウントダウンエンジンとフォーマット
│   ├── theme.rs                # Light / Dark / Blue パレット
│   ├── i18n.rs                 # 33 言語の翻訳
│   ├── renderer.rs             # OpenGL ES 2.0 SDF レンダラーとテキストキャッシュ
│   ├── jni_bridge.rs           # システム呼び出し用 JNI ラッパー
│   └── ffi.rs                  # Android NDK・EGL・GLES2・JNI の FFI バインディング
├── android/                    # Android プラットフォーム層（バックグラウンド・権限）
│   ├── AndroidManifest.xml     # 権限・MainActivity・TimerForegroundService
│   ├── res/                    # リソースとアプリアイコン (mipmap)
│   └── java/org/busya/timer/
│       ├── MainActivity.java           # NativeActivity 継承・権限・システムバー
│       ├── TimerForegroundService.java # バックグラウンドタイマー・WakeLock・通知
│       └── TextRenderer.java           # システムフォントによる UTF-8・絵文字描画
└── scripts/
    └── build-apk.sh            # 再現可能な APK ビルドスクリプト
```

## ビルド方法

### 必要な環境

- `aarch64-linux-android` ターゲット入りの `rustc`
- `openjdk-21`（`javac`、`keytool`）
- `aapt2`、`d8`、`zipalign`、`apksigner`、`zip`

### テスト (Rust)

```bash
cargo test --lib
```

### APK のビルド

```bash
bash scripts/build-apk.sh
```

署名済みの完成ファイルが `BusyaTimer.apk` に出力されます。

## ライセンス

[Unlicense](../../LICENSE) の下で配布されています。

*BusyaTM — protect your privacy.*
