# バージョンとリリース

[English](release.md)

## バージョン

`Cargo.toml` の `package.version` をアプリのバージョンの定義元とし、`MAJOR.MINOR.PATCH` を使う。1.0.0 以降は公開仕様の非互換変更で MAJOR、後方互換の機能追加で MINOR、後方互換の修正で PATCH を上げる。初期開発の `0.y.z` では機能追加や非互換変更で MINOR、互換性のある修正で PATCH を上げる。非互換変更は変更履歴に影響と移行方法を記す。[Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)

タグは公開するリリースに限り、リリースごとに `vMAJOR.MINOR.PATCH` 形式で一つ作る。タグ作成と公開には明示の指示が必要。

## リリース手順

1. リリースの変更で `Cargo.toml` の版を確定し、`cargo update --workspace` でロックファイルを同期する。差分に意図しない依存更新がないことを確認する。初回リリースの版として現在の開発版の番号を使う場合は、その番号を確認する。
2. [CHANGELOG.md](../CHANGELOG.md) の公開対象を `## MAJOR.MINOR.PATCH - YYYY-MM-DD` へ移し、今後の変更用に `Unreleased` を残す。リリースノートはこの節から作る。
3. [通常の検証](development.ja.md#検証) と CI を通す。リリースするコミットで `cargo build --release --locked` を実行し、対象環境で配布用の実行ファイルを起動・終了できることを確認する。
4. リリースの変更が `main` に入った後、公開権限を持つメンテナーが、対象コミット上のマニフェスト、Cargo.lock のアプリの版、変更履歴の見出しを照合する。対象コミットに注釈付きの `vMAJOR.MINOR.PATCH` タグを作成し、同じタグで GitHub Release を公開する。配布物があれば、検証したリリースビルドを添付する。
5. 公開したタグと成果物は固定する。訂正が必要な場合は、修正内容に応じた新しいバージョンを発行する。
