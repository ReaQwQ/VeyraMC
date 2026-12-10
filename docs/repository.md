# リポジトリ運用

## オーナーと外部 Contributor

- **オーナー（ReaQwQ）** は `main` に直接コミットし、通常の fast-forward push ができる。Issue、作業ブランチ、PR は任意。コミット前の差分確認とローカル検証は必須で、オーナーが指示したエージェント作業にも同じ運用を適用する。直接 push 後も CI が実行される。
- **外部 Contributor** は fork または権限のある作業ブランチから `main` 向けの PR を作る。GitHub は PR、必須 CI、[CODEOWNERS](../.github/CODEOWNERS) のオーナー承認を要求する。リポジトリの書き込み権限があっても、オーナー以外の `main` への直接 push は不可。
- 作業ブランチを使う場合は最新の `main` を基点とし、`<type>/<番号>-<短い英語の説明>` を使う。Issue に紐づかない作業では番号を省略できる。例は `fix/42-handle-timeout` と `docs/update-setup`。

## コミット

Conventional Commits 1.0.0 を採用する。件名は英語の `<type>(<scope>): <description>` とし、`fix(config): preserve unknown settings` のように範囲と変更内容を明示する。種類は変更に合わせて `feat`、`fix`、`docs`、`refactor`、`test`、`build`、`ci`、`chore` などを使う。互換性を壊す変更は本文の末尾に `BREAKING CHANGE:` フッターを付け、影響と移行方法を英語で記す。[Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)

1 コミットを 1 つの論理的な変更にまとめる。件名は実際の変更を具体的かつ簡潔に記述し、Phase 番号、作業段階、AI への指示内容を入れない。コミット前に `git diff --cached` と [ローカル検証](development.md#検証) の結果を確認する。ロックファイルや設定を更新した場合は同じ差分で確認する。利用者や開発者に影響する変更は [CHANGELOG.md](../CHANGELOG.md) の `Unreleased` に追記する。

## PR、レビュー、マージ

1. PR の英語タイトルはコミット件名の形式に揃える。関連 Issue がある場合は、本文に `Closes #42` または `Refs #42` の形式で記載する。
2. PR テンプレートに変更理由、検証結果、互換性への影響を記入する。レビューでは意図した動作、回帰の範囲、テスト、依存関係や互換性の変化を確認する。
3. 外部 Contributor の PR は `Verify (Windows x64)` の成功、オーナーの承認、レビュー指摘の解決を経て squash merge する。squash 後の件名もコミット規約に合わせ、必要なフッターを引き継ぐ。マージ後は作業ブランチを削除する。

## 履歴の保護

通常運用では公開済みの履歴を書き換えず、force push を行わない。`main` の force push と削除は GitHub の独立した Ruleset でオーナーを含めて禁止する。履歴整理を例外として行う場合は、復元できるローカルバックアップと整理前後の差分を確認し、リモート更新前にオーナーの最終承認を得る。承認済みの更新は確認したリモート SHA を指定する `--force-with-lease` を使い、その直後に通常の保護へ戻す。

## 依存関係と CI

Dependabot は Cargo と GitHub Actions の更新を週次で確認する。更新 PR は手動変更と同様にレビューし、互換性、lockfile または Action の参照先、CI 結果を確認する。CI のトークン権限は読み取りに限定し、外部 Action は完全なコミット SHA で参照する。

公開後に GitHub の Dependabot alerts が有効な場合は、脆弱性の確認に使用する。定期検査を追加する判断は、検出したいリスクと通知の運用先が決まった時点で行う。[SECURITY.md](../SECURITY.md) に非公開の報告手順を記載する。
