# ytm-rs の調査

[English](ytm-rs.md)

2026-12-10 に、`ytm-rs` 0.4.1 のコミット `6a53eb50697304be11dbd6a17b5277d15aa7570a` を確認した。GPL-3.0-only の音楽クライアントであり、VeyraMC の実装は独自に作成した。[対象コミット](https://github.com/grapedjuice/ytm-rs/tree/6a53eb50697304be11dbd6a17b5277d15aa7570a)

| 観点 | 調査結果 | VeyraMC への適用 |
| --- | --- | --- |
| 起動と依存関係 | Rust 2024 の単一バイナリ。起動時にウィンドウ、音声、通信、OS 統合を組み立てる。eframe 0.37 / egui、画像・コーデック、reqwest、Tokio、crossbeam-channel、OS 別のクレートを使用する。epaint、winit、souvlaki にはローカルパッチがある。 | 単一の Cargo パッケージを採用する。OS 統合、メディア処理、依存関係のフォークは、具体的な要件と再現条件がある段階で評価する。[マニフェスト](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/Cargo.toml) |
| UI 構造 | `ui/mod.rs` が `App` と `Page` を持ち、`logic` と `ui` を分ける。画面やシェルを別ファイルに分割し、非表示時に描画を省く。一部の一覧では `show_rows` で表示範囲に限って行を構築する。 | UI イベントと描画を整理し、必要時だけ再描画する。画面間の状態共有は小さく保ち、一覧の仮想化はデータ量に応じて追加する。独自タイトルバーやテーマ、アニメーションの構造は移植しない。[App](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/ui/mod.rs) · [一覧の実装](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/ui/transfer.rs) |
| 描画 | 既定は Glow/OpenGL。設定で wgpu（Vulkan、macOS は Metal）を選べる。初期化失敗時に別バックエンドで一度だけ再起動する。独自の描画処理も持つ。 | まず一つのバックエンドで運用し、ドライバー問題が再現したときに代替を比較する。参照元に記載されたメモリ差は、そのアプリと当時の測定条件に固有である。[レンダラー](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/renderer.rs) · [起動処理](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/main.rs) |
| バックグラウンド処理 | バックエンドは要求・応答型と Tokio のマルチスレッドランタイムを持つ。起動時に応答用の無制限チャネルと UI を起こすコールバックを渡す。多くのサービス処理を `backend.rs` に集約する。 | 型付きの要求・結果と、完了時に UI を起こす設計を参考にする。キューの上限と終了手順を先に決める。処理を追加するときは関連するサービス内に配置し、バックエンドに無関係な責務が集まるのを避ける。[バックエンド](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/backend.rs) |

## UI のソース調査

| 観点 | 確認した実装 |
| --- | --- |
| レイアウトと余白 | シェルがサイドバーと上部バーを担当する。利用できる領域にサイドバー幅を収め、コンパクト表示への切り替えをアニメーションにし、ナビゲーションの余白もシェルで調整する。共通の行ウィジェットは有効なプリセットから行高を取得する。[シェル](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/ui/shell.rs) · [ウィジェット](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/ui/widgets.rs) |
| テーマ・文字・アイコン | プリセットは各領域とウィジェットの外観を設定する。テーマ側でウェイト別のフォントファミリを定義し、Lucide の一部を使ってアイコンの見た目を統一する。フォントとアイコンには個別のライセンス表記がある。[プリセット](https://github.com/grapedjuice/ytm-rs/tree/6a53eb50697304be11dbd6a17b5277d15aa7570a/assets/themes/presets) · [テーマ](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/theme.rs) · [素材のライセンス表記](https://github.com/grapedjuice/ytm-rs/tree/6a53eb50697304be11dbd6a17b5277d15aa7570a/assets/fonts) |
| アニメーションと共通部品 | ページを開くと経過時間に応じて要素を滑らかに表示し、効果が続く間は再描画を要求する。アイコンボタンやピル型ボタンは描画と操作をまとめ、呼び出し側から操作名を受け取る。[ページ遷移](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/ui/arrive.rs) · [ウィジェット](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/ui/widgets.rs) |
| ウィンドウ操作 | タイトルバーはドラッグ、ダブルクリック、リサイズ、ウィンドウボタンの入力領域を定義し、viewport 操作に結びつける。OS 別の処理もあるため、ネイティブ操作は外観と別に検証する必要がある。[タイトルバー](https://github.com/grapedjuice/ytm-rs/blob/6a53eb50697304be11dbd6a17b5277d15aa7570a/src/ui/titlebar.rs) |

[VeyraMC の UI 設計](ui-design.ja.md) に、調査を踏まえた方針と受け入れ条件を記載する。
