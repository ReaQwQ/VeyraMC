# VeyraMC

![CERTIFIED AI SLOP — PRO MAX](assets/certified-ai-slop-pro-max.png)

VeyraMC は、管理権限のあるサーバーや許可されたテスト環境で、Minecraft Java Edition のヘッドレスクライアントを管理・操作・監視・デバッグするデスクトップアプリです。現在は、起動と描画を確認できる最小のネイティブウィンドウを提供します。サーバー接続と管理画面は後続フェーズの対象です。

## 開発環境

- 検証対象は Windows x64（`x86_64-pc-windows-msvc`）です。
- [rustup](https://rustup.rs/) と Git を用意し、PATH にある rustup の Cargo を使います。
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio) の「C++ によるデスクトップ開発」で MSVC x64 ビルドツールと Windows SDK を導入します。ウィンドウの起動には OpenGL 対応のグラフィックスドライバーが必要です。
- 検証スクリプトには Windows PowerShell を使います。

## セットアップと実行

リポジトリのルートで実行します。初回は [rust-toolchain.toml](rust-toolchain.toml) に指定された Rust とコンポーネント、およびロック済み依存関係の取得にネットワーク接続が必要です。

```powershell
rustup show
cargo build --locked
cargo run --locked
```

`rustup show` の Active toolchain がプロジェクト指定のバージョンを選んでいることを確認します。起動するとタイトルが「VeyraMC」のウィンドウが開きます。

## 開発と検証

```powershell
powershell.exe -NoProfile -File ./tools/verify.ps1
```

検証項目と IDE・CI での実行方法は [開発手順](docs/development.md)、Issue と PR の入口は [CONTRIBUTING.md](CONTRIBUTING.md) を参照してください。

## 設計資料

- [製品仕様](docs/product-specification.md)
- [Minecraft Java Edition のプロトコル互換性](docs/protocol-compatibility.md)
- [UI 設計](docs/ui-design.md)
- [実装計画と受け入れ基準](docs/implementation-plan.md)
- [ytm-rs の調査](docs/ytm-rs.md)
- [技術選定とトレードオフ](docs/technology.md)
- [基本設計と開発方針](docs/architecture.md)
- [Rust コード規約](docs/coding-standards.md)
- [リポジトリ運用](docs/repository.md)と[リリース手順](docs/release.md)
