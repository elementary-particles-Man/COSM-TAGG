# COSM-TAGGER-B-009 実施報告 (REPORT_B009)

- **Work ID**: `COSM-TAGGER-B-009`
- **Status**: `PARTIAL`（B-008 FP 7件の完全原因分解、非破壊候補グループ化/Origin別品質評価、`kampo.pdf` の0→3,884文字抽出改善、PDF部分抽出範囲の厳密化、全31テスト PASS/Clippy 0警告完了。`Vaporetto`/`Lindera`/`Charabia` 実機横並び比較、`cargo-deny` バイナリ導入、Office/XML/EPUB Adapter化は次工程）
- **Head Before**: `8d19dff18faa53a685235b106afc8d87b65cb195`

## 1. T-001 B-008 品質評価 FP 7件の完全原因分解
既存 B-008 の期待値を一切変更せず `tp=3, fp=7, fn=0` を再現し、全7件を列挙した：

| # | label | origin | parser:rule | 原因分類 |
|---|---|---|---|---|
| 1 | `deterministic rust` | `StatisticalCandidate` | `yake-rust:keyphrase_extractor` | 統計的 bigram 候補（許容一覧外） |
| 2 | `preserves byte` | `StatisticalCandidate` | `yake-rust:keyphrase_extractor` | 統計的 bigram 候補（許容一覧外） |
| 3 | `range provenance` | `StatisticalCandidate` | `yake-rust:keyphrase_extractor` | 統計的 bigram 候補（許容一覧外） |
| 4 | `rust tagger` | `StatisticalCandidate` | `yake-rust:keyphrase_extractor` | 統計的 bigram 候補（許容一覧外） |
| 5 | `tool preserves` | `StatisticalCandidate` | `yake-rust:keyphrase_extractor` | 統計的 bigram 候補（許容一覧外） |
| 6 | `heading` | `UnresolvedCandidate` | `pulldown-cmark:structured_parser` | **構造Spanのロール名が誤って候補labelへ混入** |
| 7 | `query` | `UnresolvedCandidate` | `strsim:fuzzy_matcher` | **検索Spanのロール名が誤って候補labelへ混入** |

**Origin別分離評価（期待値不変・候補削除なし）**:
- `CONFIRMED ONLY`: `tp=3, fp=0, fn=0, precision=1.000, recall=1.000, f1=1.000, redundant=0.000`
- `FULL POOL (B-008 同一基準)`: `tp=3, fp=7, fn=0, precision=0.300, recall=1.000, f1=0.462, redundant=0.412`

## 2. T-002 非破壊的候補グループ化 (`src/tag_quality.rs`)
- `CandidateGroup`, `group_candidates`, `evaluate_quality_by_origin` をゼロ外部依存で追加。
- 実測（B-008 fixture）: `candidates=22 -> groups=20`, **`provenances=22`, `info_loss=0`**（情報損失ゼロ）。
- 類似ラベル関連付け（`related_fuzzy_labels`）、複合語包含関係（`contained_in_longer_labels`）、Origin 矛盾検出（`has_conflicting_origins`）を非破壊保持。階層枝刈り・top-K・一律閾値切捨てなし。

## 3. T-004 日本語PDF抽出補完（`vertical_cjk/kampo.pdf`）
- **原因特定**: `pdfinfo` / `pdftotext` で確認した結果、`kampo.pdf` は画像主体ではなく **RC4暗号化（空パスワード、`print:yes copy:yes`）された日本語縦書きテキストPDF**（`pdftotext` で `9,439 bytes` 抽出）。
- **修正**: `pdf_oxide` の `features` を `default-features = false, features = ["legacy-crypto"]` へ最小拡張（追加依存は RustCrypto **`md-5 v0.11.0` (`MIT OR Apache-2.0`)** 1クレートのみ）。
- **実測改善**:
  - 修正前（B-008）: `state=Undetermined, chars=0`
  - **修正後（B-009）: `state=Confirmed, chars=3,884`, `analyzed_pages=1`, `unanalyzed_pages=0`, `partial_extraction=false`**
  - 原本 ByteRange 混同ゼロ（`spans` 空）。

## 4. T-005 部分解析・解析範囲の厳密化
- [`src/adapters/pdf_extract.rs`](../src/adapters/pdf_extract.rs) に `analyzed_pages`, `unanalyzed_pages`, `page_errors`, `partial_extraction` を追加。
- `1008.3918v2.pdf`（29ページ, 上限16）実測: `state=ResourceLimitExceeded, pages=29, analyzed=16, unanalyzed=13, partial=true`。部分解析を全文完了扱いしない。

## 5. 回帰試験・オフライン実証・ライセンス・依存変更
- `cargo test --offline --no-default-features`: `16 unit + 1 integration PASS`
- `unshare -r -n cargo test --offline --all-features`: `16 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 = 31 PASS`
- `cargo clippy --offline --all-features --tests -- -D warnings`: `0 warnings`
- 依存変更: `Cargo.lock` に `md-5 v0.11.0`（1件のみ）追加。`default = []` ゼロ依存コアは維持。
- Rollback: `git revert HEAD` または `Cargo.toml` feature 無効化。

## 6. 未解決事項・次工程（B-010以降）
- `pipeline.rs` の Span ロール名（`"heading"`, `"query"`）とコンテンツラベルを型レベルで分離し、2件の不要 FP を根本修正（B-008 期待値は維持しつつ回帰テスト化）。
- `Vaporetto 0.7.0` / `Lindera 7.4.2` / `Charabia 0.10.0`（`default-features = false`）と `Vibrato 0.5.3` の同一日本語フィクスチャ横並び比較。
- `cargo-deny` バイナリ導入による自動監査。
- `office_oxide` / `quick-xml` / `calamine` / `mail-parser` 等の optional Adapter 評価。
