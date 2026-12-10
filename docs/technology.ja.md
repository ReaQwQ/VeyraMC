# 技術選定

[English](technology.md)

調査日 2026-12-10。参照実装から得た判断は [ytm-rs の調査](ytm-rs.ja.md) に記録する。

## Rust と Cargo

[Rust 1.100.1](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/) の stable パッチ版と [Rust 2024 Edition](https://doc.rust-lang.org/edition-guide/rust-2024/index.html) を採用する。依存先の eframe 0.38.0 は Rust 1.95 以上を要求する。stable の固定版なら nightly 固有の変更を避けながら、同じコンパイラとツールで検証を再現できる。更新には toolchain と lockfile の差分確認および一式の再検証が伴う。[rustup の選択順](https://rust-lang.github.io/rustup/overrides.html) · [eframe のパッケージ情報](https://docs.rs/crate/eframe/0.38.0)

単一のバイナリパッケージで開始する。Edition 2024 の resolver 3 を利用し、`Cargo.lock` と `--locked` で解決済みバージョンを使う。複数パッケージの独立利用やビルド上の理由が生じた時点でワークスペースを検討する。Cargo の標準プロファイルを使い、起動時間、アイドル時の CPU・メモリ、配布サイズで課題が見つかった場合に最適化を測る。[Cargo の依存解決](https://doc.rust-lang.org/cargo/reference/resolver.html) · [Cargo のプロファイル](https://doc.rust-lang.org/cargo/reference/profiles.html)

## GUI と描画

| 候補 | 判断 |
| --- | --- |
| **egui / eframe 0.38** | 採用。immediate mode でツール画面の UI と状態を Rust 内で記述でき、eframe がウィンドウとイベントループを扱う。毎描画時に UI を組み立てるため、重い計算や大きなリストの走査をフレーム経路から外す。eframe の型を通じて egui を使う。パッチ更新は lockfile で管理し、0.x のマイナー更新時は変更履歴と API を確認する。MIT または Apache-2.0。[アーキテクチャ](https://github.com/emilk/egui/blob/0.38.0/ARCHITECTURE.md) · [リリース](https://github.com/emilk/egui/releases/tag/0.38.0) |
| iced | Elm 由来のメッセージと状態遷移が明示的。チームにその構成を導入するコストがあり、指定された egui と異なる。MIT。[公式リポジトリ](https://github.com/iced-rs/iced) |
| Slint | 宣言的な UI を別ファイルに置ける。UI と Rust の境界を持つ構成が必要で、組み込み用途を含む複数のライセンス条件も配布時に確認する必要がある。[公式リポジトリ](https://github.com/slint-ui/slint) |

eframe の既定フィーチャーを無効にして `glow` と `default_fonts` を選ぶ。Glow は OpenGL コンテキストを使い、2D 管理画面の基盤として追加の GPU API を持つ必要がない。代わりに利用可能な OpenGL ドライバーに依存する。eframe 既定の wgpu はプラットフォームに応じた複数の GPU API を利用できるが、バックエンドとシェーダー関連の依存が増える。対応機器で問題が再現した場合は、同じ画面で起動時間、メモリ、配布サイズ、描画の安定性を比較する。アクセシビリティ、クリップボード、日本語表示用フォントのフィーチャーや資産は、対象 UI と配布条件が決まった段階で検証する。[eframe の Cargo.toml](https://github.com/emilk/egui/blob/0.38.0/crates/eframe/Cargo.toml) · [glutin](https://docs.rs/glutin/0.32.3/glutin/) · [wgpu](https://github.com/gfx-rs/wgpu)

初期選定時に eframe 0.38.0 の既定フィーチャーを無効にし、`default_fonts` と描画フィーチャー一つずつを有効にして比較した。Windows x64 の `cargo tree` で重複を除いたクレートのバージョン数は Glow が 103、wgpu が 143 だった。いずれもアプリ本体を除き、ビルド依存を含む。実行時の性能は未計測。

## 機能追加時のライブラリ候補

以下は採用条件を定めた候補。Phase 1 の実行時の直接依存は eframe のみとする。

| 領域 | 選定方針 |
| --- | --- |
| 通信と非同期 | 少数のブロッキング処理には標準スレッドと有界チャネルを使える。複数接続、タイムアウト、キャンセルが必要なら Tokio を候補とし、必要な機能だけ有効にする。I/O が主体なら専用スレッド上の current-thread ランタイムで始め、並列処理の必要性を計測する。HTTP API が確定した場合に reqwest と TLS バックエンドを比較する。サーバー管理プロトコルの選定は対象サーバー側の要件に従う。[Tokio](https://docs.rs/tokio/latest/tokio/runtime/) · [reqwest](https://github.com/seanmonstar/reqwest) |
| 設定と資格情報 | 人が編集する設定には Serde + TOML、保存先には OS の標準ディレクトリを返す `directories::ProjectDirs` を候補とする。JSON は外部仕様や機械生成が主な場合に向く。認証情報を保存する場合は OS の資格情報ストアを使い、keyring の対象 OS 用バックエンドと失敗時の挙動を確認する。[Serde](https://github.com/serde-rs/serde) · [toml](https://github.com/toml-rs/toml) · [directories](https://docs.rs/directories/latest/directories/) · [keyring](https://github.com/open-source-cooperative/keyring-rs) |
| ログ | 単純な診断には `log` + `env_logger` を候補とする。非同期操作を識別子やスパンで追う要件には `tracing` + `tracing-subscriber` が適する。ログ出力先とフィルターはアプリ起動箇所で設定する。[env_logger](https://github.com/rust-cli/env_logger) · [tracing](https://github.com/tokio-rs/tracing) |
| エラー | 標準の `Result` と依存先の型で開始する。回復方法を区別する境界には型付きエラーを定義し、表示や変換の定型が増えたら thiserror を使う。トップレベルで異種のエラーに文脈を付ける必要があれば anyhow を検討する。[thiserror](https://github.com/dtolnay/thiserror) · [anyhow](https://github.com/dtolnay/anyhow) |

候補の追加時には、使用する版の MSRV、ライセンス、リリースと修正の状況、対象 OS での推移依存とネイティブ要件を確認する。特に TLS や資格情報ストアはフィーチャー選択で依存と配布要件が変わるため、実際の構成で確認する。

## 検証と開発ツール

rustfmt、Cargo Check、Clippy、標準の libtest、Cargo Build を採用する。CLion の Rust プラグインと VS Code の rust-analyzer は同じ Cargo マニフェストを読む。追加インストールを伴う nextest はテスト数や並列化要件が増えた時点、cargo-deny はライセンスやアドバイザリの方針を自動化する時点で評価する。依存関係の変更は `cargo tree --locked -e features` で確認できる。[Cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html) · [CLion](https://www.jetbrains.com/help/clion/rust-plugin.html) · [VS Code](https://code.visualstudio.com/docs/languages/rust) · [nextest](https://nexte.st/) · [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
