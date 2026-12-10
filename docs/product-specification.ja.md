# VeyraMC 製品仕様

[English](product-specification.md)

添付の製品仕様を統合した要件。実装方法は [基本設計](architecture.ja.md)、対応判定は [プロトコル互換性](protocol-compatibility.ja.md)、作業順と受け入れ条件は [実装計画](implementation-plan.ja.md) に記録する。

## 目的と対象

VeyraMC は Minecraft Java Edition のヘッドレスクライアントを管理・操作・監視・デバッグする Windows x64 向けネイティブデスクトップアプリ。利用対象は自身が管理するサーバーと、所有者から許可を受けたテスト環境とする。Minecraft 本体を起動せずに利用できるものとし、言語、GUI、レンダラー、開発環境は [既存の技術選定](technology.ja.md) に従う。

初期対応目標は Java Edition 1.21 と 1.21.1。1.20 系を拡張対象、1.21.2 以降の 1.21 系および 26.x 以降を将来候補とする。対応版と機能の状態を UI に示し、実装・検証状況はバージョンごとに判定する。範囲と番号の一覧は [対応範囲](protocol-compatibility.ja.md#対応範囲) を正とする。

## 画面と操作

画面は Title Bar、Sidebar、Workspace、Inspector、Activity Panel、Status Bar からなる。Inspector と Activity Panel は折りたたみ可能とする。カスタムタイトルバー、ダーク・ライトテーマ、アクセント色、DPI と UI スケール、共通部品、控えめなアニメーション、ショートカット、コンテキストメニュー、ウィンドウ状態の保存に対応する。

クライアントは単体、Ctrl による複数、Shift による範囲、Ctrl+A による全選択を行える。検索と絞り込みがあり、ページを移っても選択を維持する。詳細を表示中の対象と操作を送る対象を UI 上で明示する。[UI 設計](ui-design.ja.md)

| 区分 | ページ | 要件 |
| --- | --- | --- |
| Workspace | Overview | 接続状態の集計、クライアント状態一覧、最近のアクティビティ、エラー・警告、リソース使用状況を表示する。 |
| Workspace | Clients | 登録・削除、接続・切断、接続段階と切断理由の表示。ユーザー名、UUID、バージョン、HP、満腹度、経験値、座標、ディメンション、個別の設定とログを確認できる。 |
| Workspace | Chat | クライアント別の受信ログ、チャット・コマンド入力、入力履歴、検索・絞り込み。文字装飾と Text Component の詳細、clickEvent・hoverEvent の内容、許可された Raw データの表示とコピーに対応する。 |
| Workspace | Navigation | MoveCoords で障害物を避けて指定座標まで歩く。現在・目的座標、経路プレビュー、進捗・状態を表示し、中断、到達不能、探索失敗を扱う。通常の移動と衝突判定に従う。 |
| Workspace | Inventory | インベントリ、ホットバー、防具、オフハンド、開いているウィンドウを表示する。アイテム名、数量、耐久値、詳細をサーバーの状態と同期する。 |
| Workspace | Utility | モジュールをカテゴリ、検索、お気に入りで探せる。クライアントごとに有効化・無効化、詳細設定、実行状態とエラーを確認できる。 |
| Workspace | World | 現在のディメンション、周囲のブロック・チャンク、エンティティとプレイヤー一覧、簡易可視化、経路探索のデバッグ表示を提供する。 |
| Developer | Packet Log | 方向、時刻、クライアント、プロトコル番号、接続状態、パケット名・ID・サイズ、デコード結果、許可された Raw / Hex を表示する。検索、絞り込み、記録の開始・停止、エクスポートを提供し、件数とメモリを制限する。 |
| Developer | Inspector | クライアントの内部状態とデータ構造を閲覧する。レイアウトの Inspector パネルは現在の詳細対象、Developer ページは内部状態の調査を扱う。 |
| Developer | Console | アプリ・クライアントログ、レベル別の絞り込み、検索、コピー、エクスポート、エラーの詳細表示。 |
| Developer | Profiler | プロセス CPU・メモリ、UI フレーム時間、バックグラウンド処理時間と使用状況の推移。計測オーバーヘッドを抑える。 |
| Management | Servers | 接続先の登録・編集・削除、ホスト・ポート・対象版、接続履歴、許可されたテスト環境の識別。 |
| Management | Accounts | 利用を許可されたアカウントの登録・編集・削除、認証状態の表示と認証情報の保護。 |
| Management | Profiles | Utility 設定の保存・読み込み、複製・編集・削除、インポート・エクスポート。 |
| Management | Settings | General、Appearance、Keybindings、Logging、Performance、Advanced、About。 |

## Utility

| カテゴリ | モジュール |
| --- | --- |
| Survival | AutoRespawn、AutoEat、MobDefense（許可環境内の敵対 Mob に限定）、AutoEquip |
| Movement | AutoJump、Sprint、Sneak |
| Player | AutoTool |
| Misc | HealthAlert、DeathLogger |

設定・状態はクライアント単位。適用結果と競合時に実行できない理由を表示する。既存モジュールや UI 全体への変更を抑えて追加できる構造とする。[Utility の設計](architecture.ja.md#utility)

## 品質と受け入れ

- UI の操作を通信や計算で止めず、再描画・割り当て・複製を必要な範囲に絞る。ログとキャッシュに上限を持たせ、性能は測定条件を揃えて評価する。
- 失敗、切断、タイムアウトを表示し、クライアント間で障害を隔離する。実行中の操作は停止でき、終了時はリソースを解放する。UI 表示は実際に確認できた状態を反映する。
- アプリ設定、ウィンドウ状態、サーバープロファイル、アカウント情報、Utility 設定、ユーザー設定プロファイルを保存・復元する。破損・不正値を明示し、認証情報をログ、Raw 表示、エクスポートに含めない。
- 初期対象の各版で、許可されたローカルサーバーとの相互接続と公式オンライン認証をそれぞれ検証する。定義した機能の動作、画面の一貫性、選択の明確さ、異常系、保存・復元を確認し、リポジトリの共通検証を通す。未実装、未検証、部分対応を区別し、fixture やダミー表示を製品実績に数えない。

## 対象外

Bedrock Edition、Java Edition 1.19.x 以前、Snapshot、Pre-release、完全な 3D ゲーム描画、プレイヤーを対象とした自動戦闘、MoveCoords でのテレポートや不正座標変更、チート検知やアクセス・認証・利用制限の回避、無許可の負荷テスト、不要なクラウドサービスやテレメトリは対象外とする。
