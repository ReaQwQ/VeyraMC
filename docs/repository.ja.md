# リポジトリ運用

[English](repository.md)

## 言語方針

リポジトリの標準言語は英語。`README.md`、`docs/` 内の通常の Markdown、`CONTRIBUTING.md`、`SECURITY.md` は対応する日本語の `.ja.md` と組で管理する。相互にリンクし、両言語を同じ変更で更新する。仕様、技術的判断、制約、開発状況を揃え、対応する言語の文書をリンクする。言語に依存しないファイルは共用する。

`AGENTS.md`、`CHANGELOG.md`、Issue・PR テンプレート、コミットメッセージ、ソースコード内のコメントは英語を基本とする。AI エージェントからオーナーへの作業報告は日本語とする。

## オーナーと外部 Contributor

- **オーナー（ReaQwQ）** は `main` に直接コミットし、通常の fast-forward push ができる。Issue、作業ブランチ、PR は任意。オーナーが依頼したエージェント作業も同じ運用に従う。
- **外部 Contributor** は fork または書き込み権限のある作業ブランチから `main` 向けの PR を作る。GitHub は PR、CI の成功、[CODEOWNERS](../.github/CODEOWNERS) によるオーナー承認を要求する。`main` への直接 push の例外はオーナーのみ。
- 作業ブランチを使う場合は最新の `main` を基点とし、`<type>/<番号>-<短い英語の説明>` を使う。Issue に紐づかない場合は番号を省略できる。例は `fix/42-handle-timeout` と `docs/update-setup`。

## オーナー作業の完了手順

1. 依頼された変更を行い、差分を確認する。
2. [ローカル検証](development.ja.md#検証) と変更に必要な検証を行う。ステージ済み差分を確認し、Conventional Commits に従ってコミットする。
3. リモートの対象ブランチが想定どおりの fast-forward の基点であることを確認する。オーナーからの依頼には、原則として個別の指示なしで `origin` への通常 push まで含まれる。
4. push したコミットの GitHub Actions の結果を確認し、報告する。

機密情報の露出、公開権限の不足、検証失敗、リモートとの競合があれば push を保留し、理由を報告する。ローカルに留める明示指示には従う。履歴の書き換え、force push、タグ作成、リリース公開は別途明示の指示が必要。

## コミット

[Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) を採用する。件名は英語の `<type>(<scope>): <description>` 形式とし、例は `fix(config): preserve unknown settings`。種類は `feat`、`fix`、`docs`、`refactor`、`test`、`build`、`ci`、`chore` などから変更に合うものを使う。互換性を壊す変更は `BREAKING CHANGE:` フッターに影響と移行手順を英語で記す。

1 コミットを 1 つの論理的な変更にまとめ、変更そのものを簡潔に記述する。Phase 番号、作業段階、AI への指示は件名に入れない。コミット前に `git diff --cached` とローカル検証結果を確認する。ロックファイルや設定の差分も確認する。利用者や開発者に影響する変更は [CHANGELOG.md](../CHANGELOG.md) の `Unreleased` に追記する。

## PR、レビュー、マージ

1. PR の英語タイトルはコミット件名の形式に揃える。関連 Issue がある場合は本文に `Closes #42` または `Refs #42` の形式で記載する。
2. テンプレートに変更理由、検証結果、互換性への影響を記入する。レビューでは意図した動作、回帰、テスト、依存関係や互換性の変化を確認する。
3. 外部 Contributor の PR は `Verify (Windows x64)` の成功、オーナー承認、レビュー指摘の解決を経て、オーナーが squash merge する。squash 後の件名も規約に従い、必要なフッターを引き継ぐ。マージ後は作業ブランチを削除する。

## 履歴の保護

通常運用では公開済み履歴を維持する。独立した GitHub Ruleset により、オーナーを含む全員の `main` への force push と削除を禁止する。明示指示のある保守上の例外では、復元可能なローカルバックアップを作成し、最終ツリーの一致を確認し、整理後の履歴を提示してリモート更新前にオーナーの最終承認を得る。確認済みリモート SHA を指定する `--force-with-lease` を使用し、直後に通常の保護へ戻す。通常開発ではこの例外を使わない。

## 依存関係と CI

Dependabot は Cargo と GitHub Actions を週次で確認する。その PR も手動変更と同様に、互換性、ロックファイルまたは Action 参照、CI 結果をレビューする。ワークフローのトークンは読み取りに限定し、外部 Action は完全なコミット SHA に固定する。

Dependabot alerts が有効な場合は脆弱性の確認に使う。定期検査は、監視するリスクと通知先が決まった時点で検討する。非公開の報告手順は [SECURITY.ja.md](../SECURITY.ja.md) を参照。
