# 開発手順

開発環境と初回セットアップは [README](../README.md#開発環境) を参照。IDE では同じ Cargo プロジェクトを開き、rustup 管理のツールチェーンを使用する。

| 環境 | 実行方法 |
| --- | --- |
| CLI | [README のコマンド](../README.md#開発と検証) をリポジトリのルートで実行する。 |
| CLion | Rust プラグインを有効にしてリポジトリのルートを開く。共有構成の `Cargo Run` と `Cargo Build` が利用できる。一括検証は内蔵ターミナルで CLI と同じコマンドを実行する。 |
| VS Code | リポジトリのルートを開き、推奨の rust-analyzer 拡張機能を有効にする。`Tasks: Run Task` で `Cargo: Run` または `Cargo: Verify` を実行する。 |
| GitHub Actions | `main` への PR と push で、Windows x64 の [CI](../.github/workflows/ci.yml) が同じスクリプトを実行する。 |

## 検証

[tools/verify.ps1](../tools/verify.ps1) が Format、Check、Clippy、Test、Build を順に実行し、最初の失敗で終了する。Cargo の依存解決はロック済みの構成を使う。Clippy は [Cargo エイリアス](../.cargo/config.toml) で全ターゲットを対象にし、警告をエラーとして扱う。変更前の状態に問題がある場合も、実際の結果と影響範囲を PR に記載する。

ウィンドウ起動や描画を変えた場合は、[基本設計の検証方針](architecture.md#変更の検証) に従って手動で確認する。一括検証の Build は開発プロファイルを使う。配布用の Build は [リリース手順](release.md) に従う。
