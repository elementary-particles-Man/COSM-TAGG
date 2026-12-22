# COSM-TAGGER-B-011 実施報告 (REPORT_B011)

- **Work ID**: `COSM-TAGGER-B-011`
- **Status**: `PARTIAL`（vacuous pass排除、Glimmer P1指摘4件修正、6順列順序独立性、`kampo.pdf` 非空白文字差1文字・主要5語100% Recall実証、`LICENSE`本文確認、`THANKS.md`引継ぎ資料、全37テスト/`unshare -r -n`/Clippy 0警告完了。`Vaporetto`/`Lindera`/`Charabia`横並び比較・`cargo-deny`導入・Office/XML/HTML/EML/EPUB Adapter化は未実施）
- **Head Before**: `061df7827a663bb27a49223752471d3251623038`

## 1. T-001 検証信頼性の確立（vacuous pass 排除）
- [`tests/b008_pipeline_and_eval_test.rs`](../tests/b008_pipeline_and_eval_test.rs) と [`tests/b009_quality_and_pdf_test.rs`](../tests/b009_quality_and_pdf_test.rs) の `if !root.exists() { return; }` / `continue` を明示的な `assert!` へ置換。必須fixture欠落時は確実にFAILし、`vacuous_pass = 0`。

## 2. T-002 Glimmer 残存 P1 指摘4件の修正
1. **`consolidate_candidates` グループ化前降格**: [`src/tag_quality.rs`](../src/tag_quality.rs) で `Vocabulary::resolve` 判定と未一致 `ConfirmedObservation → UnresolvedCandidate` 降格をグループ化前に実施し、非確定候補への `dict_version` 付与を抑止。6順列すべてで同一出力・情報損失ゼロを実証（[`tests/b011_verification_test.rs`](../tests/b011_verification_test.rs)）。
2. **`evaluate_quality` ゼロ分母厳密化**: `forbidden_hits`, `extra_unlisted`, `precision_defined`, `recall_defined` を追加し、空期待値時に `precision_defined = false, recall_defined = false` を返す（vacuous `1.0` 排除）。
3. **`vibrato_rejects_corrupt_dict_gracefully` 強化**: `Err` の非空メッセージ検証を追加。
4. **`b008`/`b009` PDFテスト早期 return 排除**: 上記 T-001 参照。

## 3. T-006 `vertical_cjk/kampo.pdf` 抽出差分検証（`pdf_oxide` vs `poppler pdftotext`）
| 指標 | `pdf_oxide` (`legacy-crypto`) | `poppler pdftotext` | 差分 |
|---|---:|---:|---:|
| trimmed chars | `3,884` | `4,171` | `-287` |
| newlines | `0` | `1,459` | 改行レイアウト差 |
| **non-whitespace chars** | **`2,634`** | **`2,635`** | **`-1` (99.96% 一致)** |
| U+FFFD (文字化け) | `0` | `0` | `0` |
| 主要日本語5語 Recall | **`5 / 5 (100%)`** | **`5 / 5 (100%)`** | 一致 |

確認語句: `平成`, `金曜日`, `進行することができること`, `道路を横断してはならないこと`, `歩行者は`（全件 `found=true`）。

## 4. T-007 ライセンス実本文確認 & `THANKS.md` 引継ぎ
- **`COSM-TAGG/LICENSE` 実本文**: **通常の `MIT License`**（`Copyright (c) 2026 elementary-particles-Man`）。`MIT+NC` 表記ではない事実を確認。
- **`cargo-deny`**: `cargo deny --version` 実行結果 `no such command: deny`（未インストール）。
- 親 `COSM-OS/THANKS.md` 向け引継ぎ情報を [`docs/THANKS_HANDOFF_B011.md`](THANKS_HANDOFF_B011.md) に保存（親 `COSM-OS` は非変更）。

## 5. 回帰試験・オフライン・集計（PASS / FAIL / SKIP / NOT_RUN）
- `--offline --no-default-features`: **PASS `21`** (16 unit + 5 integration), FAIL `0`, SKIP `0`
- `unshare -r -n cargo test --offline --all-features`: **PASS `39`** (16 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 + 3 B-011 + 2 B-011-ext), FAIL `0`, SKIP `0`
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**

## 6. 追補実装（T-004 `vibrato` vs `vaporetto` 比較 & T-005 `quick-xml`）
- **新規 optional Adapter**:
  - `adapter-vaporetto`（[`src/adapters/ja_vaporetto.rs`](../src/adapters/ja_vaporetto.rs)）: `vaporetto 0.7.0` + 固定 `bccwj-suw_c1.0` (`364KB`, `MIT OR Apache-2.0`, SHA-256 `87a9226c0628d1f14b328dd35d598450a193f5f1fa7d917328fdf39121bc1c5a`)。
  - `adapter-xml`（[`src/adapters/xml_stream.rs`](../src/adapters/xml_stream.rs)）: `quick-xml 0.42.0`（`MIT`, 既存 `Cargo.lock` 再利用・新規依存ゼロ）。`<script>`/`<style>` 除外、`max_depth` 制御、0 panic。
- **実測比較（同一日本語・日英混在文）**:
  - `vibrato 0.5.3 + ipadic-mecab-2_7_0` (`7.7MB`): cold `888ms` / warm `147µs` / tokens `21` / key_hits **`5/6`**
  - `vaporetto 0.7.0 + bccwj-suw_c1.0` (`364KB`): cold **`471ms`** / warm **`51µs`** / tokens `21` / key_hits **`5/6`**
- **新規追加推移依存（7件、すべて許容系）**: `vaporetto 0.7.0`, `postcard 1.2.0`, `cobs 0.3.0`, `embedded-io 0.4.0/0.6.1`, `daachorse 5.1.0` (`MIT OR Apache-2.0`), `foldhash 0.2.0` (`Zlib`)。
- `NOT_RUN`: `Lindera`/`Charabia` 実機比較、`cargo-deny` バイナリ実行、Office/EML/EPUB Adapter 試験。
- Rollback: `git revert HEAD` または `Cargo.toml` feature 無効化。
