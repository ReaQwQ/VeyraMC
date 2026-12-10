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

## ローカルの Vanilla サーバー試験

試験の基準環境は 64 ビット版 Java 21 とする。リポジトリの外にリリースごとの新しい作業ディレクトリを作り、公式リリースノートからサーバー JAR を取得する。Mojang のマニフェストからたどれる各バージョンのメタデータにある `downloads.server.sha1` と、取得したファイルのハッシュを照合する。[Java の要件](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-20-5) · [1.21 の配布元](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21) · [1.21.1 の配布元](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-1) · [Mojang マニフェスト](https://piston-meta.mojang.com/mc/game/version_manifest_v2.json)

1. 各ディレクトリに `server.jar` として保存し、そのディレクトリから `java -Xmx1G -jar server.jar nogui` を実行する。初回は `eula.txt` を生成して終了する。実行者が EULA を確認し、同意する場合に `eula=true` に設定する。[Minecraft EULA](https://www.minecraft.net/en-us/eula)
2. 再起動前に各ディレクトリの `server.properties` で `server-ip=127.0.0.1` を設定する。`server-port` は 1.21 を `25565`、1.21.1 を `25566` とする。Query、RCON、ポート転送は無効のままにする。`online-mode=false` を使うのは、この隔離環境でのオフライン相互接続試験に限る。M1-03 で正式なオンライン認証を試す際は `online-mode=true` を使う。[サーバー設定](https://minecraft.wiki/w/Server.properties) · [認証とサーバーポリシー](protocol-compatibility.ja.md#認証とサーバーポリシー)
3. 同じコマンドで再起動し、コンソールで対象リリースと `Done` の表示を確認する。`Get-NetTCPConnection -LocalPort <port> -State Listen` で対象サーバーが想定した IPv4 ループバックでのみ待ち受けていることを確認し、`127.0.0.1:<port>` を接続先にする。各バージョンは別々に試し、終了時はコンソールで `stop` を実行する。生成されたワールド、JAR、設定、ログは Git 管理外に置く。

フレーム試験では、合成パケット ID と繰り返しバイト列で入力をコードから生成する。1 回に 1 バイトを返す読み取り元を使い、複数バイトの長さプレフィックスとペイロードを分割する。連続するフレームの境界を検証し、プレフィックスとペイロードをそれぞれ途中で切って EOF 時の処理を確認する。設定上限の直前・一致・超過を試す。設定上限をプロトコルの上限 `2,097,151` バイトにした場合は、そのサイズのフレームを受け付け、4 バイト目を必要とする長さプレフィックスを拒否することを確認する。[Java Edition のフレーム形式](https://minecraft.wiki/w/Java_Edition_protocol/Packets)

VeyraMC のコミット、サーバーのリリースまたは合成ケース、サーバー試験時の Java と OS のバージョン、認証方式、設定上限、手順、期待する結果と実測結果を記録する。合成試験、ローカルのオフライン試験、正式なオンライン試験の結果は分けて記録する。共有するのは機密情報を除いた要約とし、パケットキャプチャやアカウント情報はリポジトリに入れない。
