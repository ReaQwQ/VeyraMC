# VeyraMC

[English](README.md)

[![CERTIFIED AI SLOP — PRO MAX](https://narusenia.github.io/ai-slop-badge/badges/ai-slop-deluxe-clean.svg)](https://github.com/narusenia/ai-slop-badge#4-deluxe-seal-clean)
[![CI](https://github.com/ReaQwQ/VeyraMC/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ReaQwQ/VeyraMC/actions/workflows/ci.yml)

VeyraMC は、Minecraft Java Edition のヘッドレスクライアントを管理・調査するための軽量な Rust 製デスクトップアプリです。

## 開発状況

現在はアプリのウィンドウを表示するところまで実装しています。

## ロードマップ

- Java Edition 1.21 と 1.21.1 への接続を実装し、その後 1.20〜1.20.6 に対応する。
- クライアントの接続管理、チャットの送受信、インベントリとワールドの閲覧に対応する。
- ナビゲーション、クライアント用のユーティリティ、調査用のパケットログを追加する。

[実装計画](docs/implementation-plan.ja.md)

## 対応環境

Windows x64。アプリの実行には OpenGL 対応のグラフィックスドライバーが必要です。

## ビルドと実行

[Windows の開発環境](docs/development.ja.md#開発環境とセットアップ)を用意し、リポジトリのルートで実行します。

```powershell
cargo build --locked
cargo run --locked
```

## 利用上の注意

自分で管理するサーバー、またはヘッドレスクライアントの使用を許可されたテスト環境で利用してください。

## ドキュメント

[製品仕様](docs/product-specification.ja.md) · [プロトコル互換性](docs/protocol-compatibility.ja.md) · [基本設計](docs/architecture.ja.md)

各ガイドに英語版と日本語版があります。

## コントリビューション

不具合の報告や提案は [Issues](https://github.com/ReaQwQ/VeyraMC/issues) へ。プルリクエストの手順は [コントリビューションガイド](CONTRIBUTING.ja.md) を参照してください。

## クレジット

バナーの出典とライセンスは [クレジット](docs/credits.ja.md) に記載しています。
