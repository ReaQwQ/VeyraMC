# 開発手順

[English](development.md)

## 開発環境とセットアップ

検証環境は Windows x64（`x86_64-pc-windows-msvc`）。Git、[rustup](https://rustup.rs/) と、MSVC x64 ビルドツールおよび Windows SDK を含む [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio) の「C++ によるデスクトップ開発」を用意する。実行には OpenGL 対応のドライバー、共通検証には Windows PowerShell が必要。

リポジトリのルートで `rustup show` を実行し、[rust-toolchain.toml](../rust-toolchain.toml) で指定したツールチェーンが選ばれていることを確認する。初回は Rust とコンポーネント、ロック済み依存関係の取得にネットワーク接続が必要。IDE でも同じ Cargo プロジェクトと rustup 管理のツールチェーンを使用する。[ビルド・実行コマンド](../README.ja.md#ビルドと実行)

## 開発ツール

| 環境 | 実行方法 |
| --- | --- |
| CLI | 下記の共通検証コマンドをリポジトリのルートで実行する。 |
| CLion | Rust プラグインを有効にしてリポジトリのルートを開く。共有構成の `Cargo Run` と `Cargo Build` が利用できる。一括検証は内蔵ターミナルで CLI と同じコマンドを実行する。 |
| VS Code | リポジトリのルートを開き、推奨の rust-analyzer 拡張機能を有効にする。`Tasks: Run Task` で `Cargo: Run` または `Cargo: Verify` を実行する。 |
| GitHub Actions | `main` への PR と push で、Windows x64 の [CI](../.github/workflows/ci.yml) が同じスクリプトを実行する。 |

## 検証

```powershell
powershell.exe -NoProfile -File ./tools/verify.ps1
```

[tools/verify.ps1](../tools/verify.ps1) が Format、Check、Clippy、Test、Build を順に実行し、最初の失敗で終了する。Cargo の依存解決はロック済みの構成を使う。Clippy は [Cargo エイリアス](../.cargo/config.toml) で全ターゲットを対象にし、警告をエラーとして扱う。変更前の状態に問題がある場合も、実際の結果と影響範囲を報告する。PR を使う場合は本文にも記載する。

ウィンドウ起動や描画を変えた場合は、[基本設計の検証方針](architecture.ja.md#変更の検証) に従って手動で確認する。一括検証の Build は開発プロファイルを使う。配布用の Build は [リリース手順](release.ja.md) に従う。
