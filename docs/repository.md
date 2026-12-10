# リポジトリ運用

## Issue とブランチ

作業には GitHub Flow を使う。対象を Issue で確認し、最新の `main` から `<type>/<番号>-<短い英語の説明>` のブランチを作る。例は `fix/42-handle-timeout`。Issue がない小さな変更は `docs/update-setup` のように番号を省略できる。[GitHub Flow](https://docs.github.com/en/get-started/using-github/github-flow)

## コミット

Conventional Commits 1.0.0 を採用する。件名は英語の `<type>(<scope>): <description>` とし、`fix(config): preserve unknown settings` のように範囲と変更内容を明示する。種類は変更に合わせて `feat`、`fix`、`docs`、`refactor`、`test`、`build`、`ci`、`chore` などを使う。互換性を壊す変更は本文の末尾に `BREAKING CHANGE:` フッターを付け、影響と移行方法を英語で記す。[Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)

1 コミットを 1 つの論理的な変更にまとめる。コミット前に `git diff --cached` と [ローカル検証](development.md#検証) の結果を確認する。ロックファイルや設定を更新した場合も、その差分を同じ変更として確認する。

## PR、レビュー、マージ

1. `main` 向けの PR を作り、英語のタイトルをコミット件名の形式に揃える。解決する Issue は本文に `Closes #42`、参照に留まる場合は `Refs #42` の形式で記載する。
2. PR テンプレートに変更理由、検証結果、互換性への影響を記入する。利用者や開発者に影響する変更は [CHANGELOG.md](../CHANGELOG.md) の `Unreleased` に追記する。
3. 作者は差分を確認し、レビューでは意図した動作、回帰の範囲、テスト、依存関係や互換性の変化を確認する。共同開発では他のメンテナーの承認を得る。
4. CI が成功し、レビューの指摘が解決したら squash merge する。squash 後の件名もコミット規約に合わせ、互換性を壊す場合はフッターを引き継ぐ。マージ後は作業ブランチを削除する。

## 依存関係と CI

Dependabot は Cargo と GitHub Actions の更新を週次で確認する。更新 PR は手動変更と同様にレビューし、互換性、lockfile または Action の参照先、CI 結果を確認する。CI のトークン権限は読み取りに限定し、外部 Action は完全なコミット SHA で参照する。

公開後に GitHub の Dependabot alerts が有効な場合は、脆弱性の確認に使用する。定期検査を追加する判断は、検出したいリスクと通知の運用先が決まった時点で行う。[SECURITY.md](../SECURITY.md) に非公開の報告手順を記載する。
