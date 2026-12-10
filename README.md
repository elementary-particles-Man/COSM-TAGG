# COSM-TAGG

COSM-OS に正式接続する、独立した Tagger 開発リポジトリです。現在は起動時の最小文書だけを保持し、旧 Tagger 実装を自動復元・merge しません。

## 起動契約

- GitHub: <https://github.com/elementary-particles-Man/COSM-TAGG>
- 可視性: private
- 既定ブランチ: `main`
- 親リポジトリ: <https://github.com/elementary-particles-Man/COSM-OS>
- 親でのサブモジュールパス: `COSM-TAGG`
- 起動時に照合した親 main baseline: `6c9af85744b1de2aed1553f4378b9cf8d13130b8`

## 統括指令

- 受領した管理指令: `COSM-ADMIN-EXEC-20261210-01`
- 作業 ID: `COSM-TAGG-INIT-001`
- 目的: COSM-TAGG を COSM-OS の正式サブモジュールとして独立運用する。
- 初回起動ではリポジトリ境界と参照先だけを固定し、COSM-OS の既存設計・既存サブモジュール・並行開発を変更しない。
- Tagger は OS 権限、原本、正式な権限の正本を持たず、候補生成と正式適用を分離する。

## Tagger3 引継ぎ

引継ぎ原典:

<https://github.com/elementary-particles-Man/COSM-Docs/blob/5b9f70a74cf0466e06c25fdf791452ea3f033999/ja/handoffs/COSM_TAGGER3_HANDOFF_20261210.md>

引継ぎ文書は調査・設計整理であり、正式設計改訂、採用決定、実装完了の証明ではありません。現在の継承方針は次のとおりです。

- 決定論 RustTagger を優先し、未知の対象は無理に処理しない。
- 実データのヘッダ、MIME、内部構造を検査し、拡張子や上位 OS の申告だけで確定しない。
- タグ文字列ではなく、正式仕様に従う正規化済み整数 ID を扱う。ID 幅や符号化は承認なしに変更しない。
- 候補生成、辞書、意味解析、正式適用、原本・権限・監査の責任境界を混同しない。
- 専門解析器、Ghost、BRG/PIG、COSM-GPGPU との接続は候補・段階接続として扱い、未確認の資産を採用済みとみなさない。

## 既存 Tagger 資産の参照先

以下は参照先であり、採用または実装済みを意味しません。

- 旧 Tagger 参照: `elementary-particles-Man/COSM-OS` の指定 commit `7a88f2e5cd2c804d1040bdc19316e98f81078f79`。この commit は現ローカル clone では未取得・未検証であり、無条件復元しません。
- Tagger2 引継ぎ原典: <https://drive.google.com/open?id=16kuEEcflIwu3mw6s7F_gAaOFU8qBUjcb>
- 旧 Rev0.7 原典: <https://drive.google.com/open?id=1mXZmrVrxP3IJflB19RSdou0MzArgiiQK>
- Tagger3 引継ぎ: 上記の COSM-Docs 固定 revision。
- GPGPU 接続候補: <https://github.com/elementary-particles-Man/COSM-GPGPU>
- 引継ぎ文書で挙げられた候補資産: `docling.rs`、`nom-exif` / `exiftool-rs`、Graphify、`rust-analyzer`、`rudof`、Oxigraph、SSSOM、Web Annotation、Nanopublication、`roaring-rs`、Differential Dataflow、`mcpfs`。

候補資産を取り込む場合は、公式ソース、固定 revision、ライセンス、推移依存、互換境界、実測、rollback を確認してから、COSM-TAGG の変更として明示します。

## 初回起動の非目標

- 旧 Tagger 実装の復元・merge
- COSM-OS の設計変更
- 既存サブモジュールの変更
- Tagger による OS 権限、原本、FMC、OBJ の無権限変更
- LLM/LoRA を Rust コアの必須経路にすること

実装・仕様変更・正式適用は、別途承認された作業指令と受入試験に従います。

## EX-00 / EX-01 現行 slice

`COSM-TAGGER-EXEC-001` では、依存ゼロの Rust 2021 crate として次を実装しています。

- PNG、JPEG/EXIF、MP4 の video/audio track、JSON、SQLite の magic/header/internal structure 判定
- 未知形式・破損形式・未確定の audio-only を安全に no-op とする経路
- SHA-256、source anchor、OBJ-ID の不透明な参照、辞書 namespace/generation/revision の保持
- 既存 `TagPair { GroupID: u32, TagID: u32 }` の照合、別名正規化、衝突拒否、候補生成
- confidence threshold、`max_tags`、ID発行、Authority/DB書込み、AI/LLM、永続化なし
- Authority readback と OBJ-ID/hash 一致を検証する接続点。ただし正式 OS/DB 接続は未成立

実行:

```sh
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo run --release --bin cosm-tagg-bench
```

監査・試験・未接続範囲は `docs/REPORT_EX00_EX01.md` と `docs/RESULT_EX00_EX01.json` に固定します。
