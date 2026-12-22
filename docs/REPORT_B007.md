# COSM-TAGGER-B-007 実施報告 (REPORT_B007)

- **Work ID**: `COSM-TAGGER-B-007`
- **Status**: `PARTIAL`（4つの新規 optional Adapter＋タグ品質制御基盤の実装・ライセンス監査・オフラインIPADIC取得・1000回決定論テスト・全25テスト PASS・Clippy 0警告完了。`charabia`/`lindera`/`vaporetto` 比較実測、および実日本語/暗号化/画像主体PDFコーパス評価は未実施）
- **Head Before**: `9063af7a54228efe479c90bb64d954631bdd7f24`

## 1. T-000 開始時確認・保全
- `git status --short`: クリーン。
- 取得済み8候補すべての固定 SHA が `/mnt/thpdoc/dev_support/oss-sources/OSS_SOURCE_MANIFEST.tsv` と一致することを確認。
- 既存 B-005/B-006 成果および親 `COSM-OS` への上書き・破壊なし。

## 2. T-001 ライセンス採用ゲート（推移依存監査）
- ツール: `cargo metadata --offline --features all-adapters --filter-platform x86_64-unknown-linux-gnu --format-version 1`（`cargo-deny` 未導入環境のため代替実施）。
- `Cargo.lock` 全パッケージ数: `274` / Linux `x86_64` `all-adapters` 解決パッケージ数: **`242`**。
- 結果: **GPL / AGPL / LGPL / SSPL / MISSING ゼロ**。
  - `MIT OR Apache-2.0` (138), `MIT` (37), `Apache-2.0 OR MIT` (15), `Unlicense OR MIT` (6), `MIT/Apache-2.0` (6), `BSD-3-Clause` (5), その他すべて許容系。
  - 要確認フラグ 3件: `slog 2.8.3`, `slog-async 2.8.0`, `slog-term 2.9.2`（いずれも **`MPL-2.0 OR MIT OR Apache-2.0`** トリプルライセンスのため MIT/Apache-2.0 を選択可能）。
- `pdf_oxide` 付帯 `NOTICE`（Adobe CMap/Glyph List [BSD-3-Clause], Core 14 AFM, `TRADEMARKS.md`）および `ipadic-mecab-2_7_0` の `COPYING`/`NOTICE` を保全対象として [`ACKNOWLEDGEMENTS.md`](../ACKNOWLEDGEMENTS.md) に明記。

## 3. 候補別結果 (`candidate_results`)

| 候補 | 判定 | 根拠・実装 |
|---|---|---|
| `strsim-rs` (`0.11.1`, `186d59bb`) | **ADOPTED (`adapter-fuzzy`)** | [`src/adapters/fuzzy_strsim.rs`](../src/adapters/fuzzy_strsim.rs)。完全一致優先・`semantic_identity=false`・1000回決定論テスト PASS |
| `yake-rust` (`1.0.3`, `af346ef7`) | **ADOPTED (`adapter-yake`)** | [`src/adapters/keyword_yake.rs`](../src/adapters/keyword_yake.rs)。`origin=statistical_candidate` / `ParseState::Undetermined` 固定・UTF-8 span 保持・1000回決定論テスト PASS |
| `pdf_oxide` (`0.3.78` crates.io; staged git `affb3356`) | **ADOPTED (`adapter-pdf`)** | [`src/adapters/pdf_extract.rs`](../src/adapters/pdf_extract.rs)。`default-features = false`、論理座標と原本 ByteRange の厳格分離（`spans` は空）、非PDF/破損PDF隔離テスト PASS |
| `vibrato` (`0.5.3`, `45c7570c`) + `zstd` (`0.13`) | **ADOPTED (`adapter-vibrato`)** | [`src/adapters/ja_vibrato.rs`](../src/adapters/ja_vibrato.rs)。実行時DLなし、ローカル固定 IPADIC でオフライン形態素解析 PASS（辞書不在時も他Adapter・コアへ波及せず） |
| `rs-keyword-tools` (`2.1.0`, `ac871559`) | **REJECTED** | README・`keyword-tools/Cargo.toml` 精査により、初回実行時に約66MBのMeCab辞書を自動ダウンロードする経路および `reqwest` / `tokio` / `liblzma` / `zstd` の必須依存（feature分離なし）を確認。「実行時自動ダウンロード禁止」「`runtime_network_dependency: 0`」制約に抵触 |
| `charabia` / `lindera` / `vaporetto` | **DEFERRED** | `dev_support` 取得・SHA固定済み。`vibrato` + IPADIC の先行統合を完了し、精度/速度/辞書権利の比較評価を次工程へ分離 |

## 4. 辞書マニフェスト (`T-005`)
- 格納先: `/mnt/thpdoc/dev_support/oss-dicts/`（[`DICTIONARY_MANIFEST.tsv`](file:///mnt/thpdoc/dev_support/oss-dicts/DICTIONARY_MANIFEST.tsv)）
- 配布元: `https://github.com/daac-tools/vibrato/releases/download/v0.5.0/ipadic-mecab-2_7_0.tar.xz`（`7,704,680 bytes`）
- Archive SHA-256: `4764f983b7c3a9e1cb6a5ee945e00558efd812980e0dad61224f63ee3b0475d9`
- `system.dic.zst` SHA-256: `82a6da70bb4a17be70f20ff44f650f9ad1d2b0b4fcb2f39c17fc797f92d0ab75`
- 権利・NOTICE: `COPYING` / `NOTICE`（NAIST + ICOT Free Software + LegalOn Technologies, Inc.、BCCWJ CORE dataによるconnection id remapping注記）。実行時自動ダウンロードなし。

## 5. タグ品質制御基盤 (`T-007`)
- [`src/tag_quality.rs`](../src/tag_quality.rs) をゼロ外部依存で実装。
- `CandidateOrigin`（`ConfirmedObservation` / `StatisticalCandidate` / `UnresolvedCandidate`）を厳密分離。
- `consolidate_candidates` は完全重複 `(origin, normalized_label)` を統合しつつ全 `CandidateProvenance`（`parser_id`, `parser_revision`, `source_sha256_hex`, `ByteSpan`, `rule`）を保持。
- `ConfirmedObservation` かつ `Vocabulary::resolve` 完全一致のみ `resolved_tag` を付与。統計的・未解決候補はスコアに関わらず `resolved_tag = None`。固定 top-K・一律閾値切捨てなし。

## 6. 開発支援資産管理の硬化 (`T-008`)
- [`scripts/import_oss_to_dev_support.sh`](../scripts/import_oss_to_dev_support.sh) に `flock` によるマニフェスト排他追記、重複行抑止、タブ/改行サニタイズ、並列 `mv -T -n` 競合時の `SKIP` 扱いを追加。`bash -n` OK。

## 7. 回帰試験・オフライン動作・実測結果 (`T-009`)
- `--offline --no-default-features`: `15 unit + 1 integration PASS`（ゼロ外部依存コア維持）
- `--offline --all-features`: `15 unit + 6 B-005 + 4 B-007 = 25 PASS`（`vibrato` オフライン IPADIC 実行含む）
- `cargo clippy --offline --all-features --tests -- -D warnings`: `0 warnings`
- 個別 feature `cargo check --offline --no-default-features --features <f>` 所要時間:
  - `adapter-fuzzy`: `0.21s` / `adapter-yake`: `1.94s` / `adapter-pdf`: `15.74s` / `adapter-vibrato`: `3.95s`
- リリースバイナリ `cosm-tagg-bench`（デフォルトゼロ依存）: `512K`（ビルド `0.59s`）
- ベンチマーク（2000 iterations, `input_bytes=44`）:
  - `p50_ns=371`, `p95_ns=621`, `p99_ns=641`, `peak_rss_kib=2116`
  - `bytes_per_sec=44,056,656.861`, `objects_per_sec=1,001,287.656`
  - `unknown_input (20 bytes)`: `p50_ns=300`, `p95_ns=301`, `p99_ns=301`

## 8. 変更点と Rollback 経路
- `Cargo.toml` の `default = []` は維持。任意の新規Adapterはfeature単位で無効化可能。
- `git revert HEAD` で B-007 全体を安全にロールバック可能。
- 親 `COSM-OS`、系列A (`WAIT_UPSTREAM`)、MLA、PHOTON/ONNX は非変更・未導入を維持。

## 9. 残存事項・次工程
- `pdf_oxide` における日本語PDF・複数段組・暗号化PDF・画像主体PDFのコーパス実測（`0.3.78` では `office_oxide` が推移依存に入っているため、`0.3.79` crates.io 公開後の `default-features = false` 最小化確認を含む）。
- `charabia`（`default-features = false`）・`lindera`・`vaporetto` と `vibrato` の同一日本語フィクスチャ比較実測。
- `cargo-deny` 導入による CI 互換ライセンス・advisory 自動ゲート。
- 12基本意味軸の確定ID表・三段分類契約・正式 COSM-OS/DB Authority 接続（上流待ち）。
