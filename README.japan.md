# open-diag

[English](README.md)

自分のPCで起きるカクつき・動画の乱れ・音質低下の原因を調べるコマンドラインツールです。GPU/CPUの情報取得に [x3mem](https://github.com/aon-co-jp/x3mem) を使います。

## ビルド

このリポジトリの隣（`../x3mem`）に `x3mem` が必要です。

```
cargo build --release
```

## コマンド

| コマンド | 内容 |
|---|---|
| `open-diag check` | 1回診断する |
| `open-diag watch [sec]` | 繰り返し診断する（既定10秒、最小2秒） |
| `open-diag boost <PID> [--calm]` | 再生アプリの優先度を上げる。`--calm` は重い他プロセスを一段下げる |
| `open-diag restore` | 変更した優先度を元に戻す |
| `open-diag run -- <cmd>` | 優先度を上げた状態でコマンドを実行する |
| `open-diag noise` | 音のノイズ対策チェックリストを表示する |

## できないこと・注意

- ソフトウェアでは電気的なノイズは除去できず、フレーム落ちがないことも保証できません。
- 変更するのはプロセスの優先度だけです。Linuxで優先度を上げるにはroot権限が必要です。
- WindowsではCPU温度を取得できません。一部のGPU（GT 730など）は温度・電力を返しません。
- サーバーやVPSの監視・修復は行いません。
- Windows実機で確認済み: `check`、`noise`、`boost`（Enterで元に戻る）、`restore`（戻す対象がない場合）、`run`。`watch` と `boost --calm` は未確認です。

## ライセンス

Apache-2.0
