# COSM-TAGGER-B-012 実施報告 (REPORT_B012)

- **Work ID**: `COSM-TAGGER-B-012`
- **Status**: `PARTIAL`（`adapter-office`・`adapter-mail` 実装、`vibrato`/`vaporetto` 欠落語分析・相補性実証、全42テスト/`unshare -r -n`/Clippy 0警告完了。実Office/EPUBコーパス、`Lindera`/`Charabia` 実機比較、`cargo-deny` バイナリ導入は未実施）
- **Head Before**: `87b055e9edceaed1035f76b7a549952350cb8bb7`

## 1. T-000 B-011 成果保全
- `HEAD` と `origin/main` 一致、`git status --short` クリーン。
- `ipadic-mecab-2_7_0/system.dic.zst` (`82a6da70...`) および `vaporetto-bccwj-suw_c1.0.model.zst` (`87a9226c...`) の SHA-256 一致を再確認。

## 2. T-001 Office文書 Adapter (`adapter-office`)
- [`src/adapters/office_doc.rs`](../src/adapters/office_doc.rs): `office_oxide 0.1.17`（`MIT OR Apache-2.0`, **既存 `Cargo.lock` 再利用で新規依存ゼロ**）。
- インメモリ `Document::from_reader` で DOCX/XLSX/PPTX（ZIP）および DOC/XLS/PPT（CFB）に対応。
- マクロ・数式・外部リンク非実行（`macros_executed=false`, `external_links_followed=false`）、論理座標と原本ByteRangeを厳格分離（`spans` 空、`SpanKind::Role`）。非Office・破損ZIP・破損CFBの安全隔離を確認。

## 3. T-002 メール Adapter (`adapter-mail`)
- [`src/adapters/mail_eml.rs`](../src/adapters/mail_eml.rs): `mail-parser 0.9.4`（`Apache-2.0 OR MIT`, **1クレート追加のみ**）。
- 日本語 UTF-8 multipart EML + 添付ファイル（`Subject`, `From`, `To`, `Date`, `body_text_bytes`, `attachment_0`）を安全に抽出。
- ヘッダ値を認証済み事実と混同しない（`header_trust=unverified_email_header`）、添付非実行・外部リンク非取得を明示。

## 4. T-004 日本語解析器 欠落語分析 & 相補性実証
同一文（`決定論的データタガーはRustとPDF解析を活用し、原本バイト位置を保持します。`）に対する `vibrato`（IPADIC）と `vaporetto`（`bccwj-suw_c1.0`）の実測結果:
- 両解析器とも **完全に同一の21トークン** を出力。
- 欠落語（`5/6`）: **両者とも `"データ"` のみ欠落**（和集合も `5/6`）。
- **原因**: `"データタガー"` が単一の複合カタカナトークンとして保持されたため。
- **結論**: 形態素分割器（`vibrato`/`vaporetto`）とトライ木辞書照合（`adapter-dict`: `daachorse`+`aho-corasick`）は**本質的に相補的**であり、併用により複合語・部分語の両方を取りこぼさず捕捉可能。

## 5. 回帰試験・オフライン・ライセンス・Rollback
- `cargo test --offline --no-default-features`: **PASS `21`**, FAIL `0`, SKIP `0`
- `unshare -r -n cargo test --offline --all-features`: **PASS `42`** (16 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 + 3 B-011 + 2 B-011-ext + 3 B-012), FAIL `0`, SKIP `0`
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**
- ライセンス確認: `office_oxide 0.1.17` (`MIT OR Apache-2.0`), `mail-parser 0.9.4` (`Apache-2.0 OR MIT`), `quick-xml 0.42.0` (`MIT`), `vaporetto 0.7.0` (`MIT OR Apache-2.0`)。`COSM-TAGG/LICENSE` は通常の `MIT License`（`MIT+NC` ではない）。
- 依存変更: `mail-parser 0.9.4` 1クレートのみ追加。`default = []` ゼロ依存コア維持。
- Rollback: `git revert HEAD` または `Cargo.toml` feature 無効化。

## 6. 未解決事項・次工程
- 実 DOCX/XLSX/PPTX/DOC/XLS/PPT および EPUB/非整形式 HTML コーパス検証。
- `Lindera 7.4.2` / `Charabia 0.10.0`（`default-features = false`）の隔離PoC比較。
- `cargo-deny` バイナリ導入。
- 正式 COSM-OS/DB Authority・BASIS属性接続（`WAIT_UPSTREAM`）。
