# Minecraft Java Edition のプロトコル互換性

[English](protocol-compatibility.md)

## 対応範囲

対象版が正式版であることを Mojang の配布マニフェストで確認し、プロトコル番号はバージョン表と固定コミットのデータを照合した。下表は実装目標と調査結果であり、接続検証済みの版はない。[Mojang 配布マニフェスト](https://piston-meta.mojang.com/mc/game/version_manifest_v2.json) · [Minecraft Wiki の番号表](https://minecraft.wiki/w/Protocol_version) · [minecraft-data の固定版](https://github.com/PrismarineJS/minecraft-data/blob/dc5597dcd0ac36a9e5c89c69667c0e09708d5f91/data/pc/common/protocolVersions.json)

| 優先度 | Java Edition | 番号 | 設計に影響する差分 |
| --- | --- | --- | --- |
| 初期 | 1.21 / 1.21.1 | 767 | 同じ wire 実装を出発点とし、公式の各サーバー版で個別に検証する。Configuration のレジストリ、コンポーネント形式のアイテム、チャット、Play のワールド同期が初期基準。[1.21](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21) · [1.21.1](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-1) |
| 拡張 | 1.20.5 / 1.20.6 | 766 | アイテムスタックが従来の `tag` NBT から構造化されたコンポーネントに移行。Configuration の Known Packs やレジストリ交換を版別に照合する。767 と概念が同じでも ID・項目・レジストリを流用しない。[1.20.5](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-20-5) · [1.20.5 スキーマ](https://github.com/PrismarineJS/minecraft-data/blob/dc5597dcd0ac36a9e5c89c69667c0e09708d5f91/data/pc/1.20.5/protocol.json) |
| 拡張 | 1.20.3 / 1.20.4 | 765 | ネットワーク上の Text Component が NBT 化。リソースパックの複数管理・応答が変わる。アイテムは従来の NBT 系。[1.20.3](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-20-3) |
| 拡張 | 1.20.2 | 764 | Login と Play の間に Configuration を導入。サーバーから Play 後に再設定を要求される場合も扱う。ネットワーク上の Text Component は 765 以前の表現。[1.20.2](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-20-2) |
| 拡張 | 1.20 / 1.20.1 | 763 | Configuration がなく Login から Play へ進む。初期化情報を得る段階が 764 以降と異なる。チャット・アイテムの古い表現は版別のデコード境界に閉じ込める。[1.20 スキーマ](https://github.com/PrismarineJS/minecraft-data/blob/dc5597dcd0ac36a9e5c89c69667c0e09708d5f91/data/pc/1.20/protocol.json) |
| 将来候補 | 1.21.2 以降の 1.21 系、26.x 以降 | 例 768（1.21.2）、775（26.1） | 1.21.2 で Play のクライアント tick 終了通知などが追加された。26.x は年ベースの配布版名。配布版名の並びや範囲から wire 互換性を推定せず、追加時に版単位で調査する。[1.21.2](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-2) · [版番号体系](https://www.minecraft.net/en-us/article/minecraft-new-version-numbering-system) |

## セッションと版別の境界

- TCP の上に Handshake を置き、Status と Login は別セッションとして扱う。Status は任意の情報取得であり、応答の版名・番号は参考情報に留める。接続に使う版はサーバープロファイルから明示的に選び、不一致や否認時は理由を返す。別プロトコルや別の認証方式で自動再試行しない。
- 766 以降でサーバーから転送要求が届いても、新しい接続先へ自動接続しない。利用者が登録した接続先を選んで接続する範囲とし、転送が必要な構成は対応範囲に含めない。[1.20.5 の変更点](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-20-5)
- 764〜767 の基本遷移は Login → Configuration → Play。Configuration の終了と再設定は双方向の確認を含めて版別の状態機械で扱う。763 の Login → Play は別経路。UI では認証待ちと wire 上の状態を区別する。Play を離れたらゲーム内操作を停止し、再度 Play に入り必要な状態が揃ってから操作を受け付ける。
- 共通化する範囲はフレーミング、上限付きデコード、圧縮・暗号の境界、寿命管理。具体的なパケットは `(protocol, phase, direction, id)` で解決し、版別のデコードとゲーム向け型への変換を一箇所に置く。長さと展開後サイズ、文字列・配列、NBT の深さを検査し、部分読み取り・壊れた入力・未知パケットでパニックしない。安全にスキップできることを版の仕様で確認した場合だけスキップし、状態・同期に関わる場合はエラーで終える。
- レジストリとタグはセッション単位で管理する。Known Packs 応答では保持データと内容の一致を確認できたパックだけを申告し、必要なレジストリを取得する。バージョン間で数値 ID を使い回さない。リソースパック要求は、対応できる処理と拒否時の扱いを明示し、必要な機能を満たせないサーバーは対応外または部分対応として扱う。暗号、圧縮、Configuration、Keep Alive、位置補正などの必須応答を実際の接続で検証する。[Java Edition protocol](https://minecraft.wiki/w/Java_Edition_protocol) · [767 のスキーマ](https://github.com/PrismarineJS/minecraft-data/blob/dc5597dcd0ac36a9e5c89c69667c0e09708d5f91/data/pc/1.21.1/protocol.json)

## 認証とサーバーポリシー

M0-02 の調査で、Microsoft は個人アカウントを使うデスクトップのパブリッククライアントに Authorization Code + PKCE を提供していると確認した。候補はシステムブラウザを使い、アプリにクライアントシークレットを同梱しない方式とする。Mojang が公開した方針では、Java Edition Game Service API の新規連携には別途審査と許可リストへの登録が必要。現行の申請窓口と VeyraMC の承認は未確認のため、合成試験と隔離環境でのオフライン作業を先に進める。オンライン試験には VeyraMC 自身の承認済みクライアント ID とサポートされたトークンフローを使う。他製品のクライアント ID や手作業で抽出したトークンは VeyraMC に持ち込まない。[Microsoft のデスクトップ認証](https://learn.microsoft.com/en-us/entra/identity-platform/authentication-flows-app-scenarios) · [パブリッククライアント](https://learn.microsoft.com/en-us/entra/identity-platform/msal-client-applications) · [Mojang の API 審査案内](https://help.minecraft.net/hc/es-es/articles/16254801392141-New-Java-Edition-Game-Service-API-Review-or-Application-Process)

標準の認可コード交換と更新には Rust の `oauth2` を候補とし、モックのエンドポイントで評価する。Xbox と Minecraft 固有の認可と利用資格の確認は別に扱う。承認後は、同意を得た Java Edition の利用資格がある試験アカウントと、許可されたサーバーを使う。同意、プロファイルと利用資格、サーバー参加、期限切れと更新、失効と再認証は別々に記録する。承認された認証フローの検証は M1-03 で行う。[Rust の oauth2 ライブラリ](https://github.com/ramosbugs/oauth2-rs)

接続基盤は自前の合成 fixture で先に検証できる。公式サーバーとのローカル相互接続は M0-01 で管理者が用意した隔離環境で行い、公式オンライン認証が必要な試験は M1-03 に割り当てる。検証記録には双方の結果を別々に残す。公式認証と署名が必要なチャット・コマンドは、必要な鍵とセッション状態を取得できた場合だけ有効化する。サーバーが拒否した送信は理由を表示する。

## 実装方式の判断

Minecraft Console Client は、版・接続段階・通信方向ごとにパケット型を整理する方法の比較対象とする。MCC の 1.21 のパケット表は Configuration と Play、受信と送信を分けている。上流の README では、ソースのヘッダーに個別の表記がある場合を除き、コードのライセンスを CDDL-1.0 としている。VeyraMC のパケット ID、フィールド、状態遷移は版別のプロトコル資料を根拠とし、合成 fixture と対象版ごとの公式 vanilla サーバーで確認する。結果が一致しない項目は解決まで未検証とする。[MCC の 1.21 パケット表](https://github.com/MCCTeam/Minecraft-Console-Client/blob/0ae127bd2fd4f7e4b651cad6895726b40feb0db6/MinecraftClient/Protocol/Handlers/PacketPalettes/PacketPalette121.cs) · [MCC のライセンス](https://github.com/MCCTeam/Minecraft-Console-Client/blob/0ae127bd2fd4f7e4b651cad6895726b40feb0db6/LICENSE.md)

初期案は、既存 stable toolchain のまま 767 の必要範囲を版別アダプターで実装し、合成 fixture と公式サーバーで検証する方式。保守範囲を明確にできる一方、チャット、レジストリ、物理、アイテムの分を自分たちで検証する必要がある。Azalea の 1.21.1 対応タグは比較対象として確認したが、その `azalea-protocol` は nightly のフィーチャーを使用する。複数版の並行サポートも上流の主目的ではない。既存の stable と対応範囲を優先し、依存へ追加する場合は別途、版固定、ライセンス、依存、テスト範囲を評価する。[Azalea の方針](https://github.com/azalea-rs/azalea) · [1.21.1 対応タグのソース](https://github.com/azalea-rs/azalea/blob/abc7b43b8c641b6dc4b107bb9624b86235bd36db/azalea-protocol/src/lib.rs)

## 対応の判定

バージョン単位で接続・認証・チャット・インベントリ・World・Navigation・Utility の検証結果を残す。同番号の二つの版も各公式サーバーで実行し、サーバー版、プロファイル条件、再現手順、結果を記録する。UI の能力表示はセッションの実際の状態と検証済み対応範囲の両方に従う。`未実装`、`未検証`、`部分対応`、`対応済み`、製品範囲外の `対象外` を区別する。初期の検証対象は許可された vanilla サーバー。プロキシ、プラグイン、MOD を含む構成は個別の検証結果がない限り未検証とする。
