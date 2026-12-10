# VeyraMC の開発規約

- Cargo と `Cargo.lock` を CLI、IDE、CI で共用する。変更後は [開発手順](docs/development.md#検証) に従って `tools/verify.ps1` を実行する。
- UI イベントループをブロックしない。[基本設計](docs/architecture.md) と [Rust コード規約](docs/coding-standards.md) に従い、依存関係や対応環境の重要な変更は [技術選定](docs/technology.md) に記録する。
- 認証情報、実運用のサーバー設定、ユーザー固有のパス、IDE のローカル設定をコミットしない。外部から追加するアセットには出典とライセンスを添える。
- ReaQwQ が指示したエージェント作業には [オーナーの運用](docs/repository.md#オーナーと外部-contributor) を適用する。コミット前にステージ済み差分を確認し、英語の Conventional Commits で変更内容を記述する。履歴整理や force push にはオーナーの明示承認が必要。
- リリースを行う場合は [リリース手順](docs/release.md) に従う。
