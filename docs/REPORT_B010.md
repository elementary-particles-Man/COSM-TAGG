# COSM-TAGGER-B-010 実施報告 (REPORT_B010)

- **Work ID**: `COSM-TAGGER-B-010`
- **Status**: `PARTIAL`（独立検証・Glimmerレビュー・`SpanKind::{Content, Role}` 型レベル修正・日英二言語同一`TagPair`試験・権限境界監査・9件PDFの`pdftotext`独立照合・境界/異常系テスト・全34テスト/Clippy 0警告完了。`Vaporetto`/`Lindera`/`Charabia` 実機比較、`cargo-deny` バイナリ導入、Office/XML/EPUB Adapter化は未実施）
- **Head Before**: `ec965a072a1456399dc666ac0133a296486b94ee`

## 1. T-000 独立検証・Glimmerレビュー
- `HEAD` と `origin/main` の一致を確認（`ec965a072a1456399dc666ac0133a296486b94ee`）。
- Glimmer（`muse-glimmer-1.5-30b`）へ `src/parser_contract.rs`, `src/pipeline.rs`, `src/tag_quality.rs`, `tests/b008_*.rs`, `tests/b009_*.rs` の独立レビューを委任。
  - **P0 (本工程で修正済)**: `spans` が無型で構造ロール名（`heading`, `query`）が候補へ混入 → `SpanKind::{Content, Role}` で型レベル分離。
  - **P1 (次工程へ記録)**: `b008`/`b009` PDFテストが fixture 不在時に `return` で vacuous pass する点、`consolidate_candidates` で未一致 `ConfirmedObservation` の降格がグルーピング後に起きる点、`evaluate_quality` が空期待値で `1.0` を返す点、`vibrato_rejects_corrupt_dict_gracefully` の `is_err()` 単一検証。
- 権限変更経路スキャン（`chmod` / `set_permissions` / `chown` / `Executable`）: **`NO_PERMISSION_MUTATION_PATHS`**。

## 2. T-001 Spanロール名混入バグ修正（型レベル分離）
- **修正前（B-009）**: `pulldown-cmark` の `"heading"` と `strsim` の `"query"` が `RawTagCandidate` へ混入（FP 7件中2件）。
- **修正**: [`src/parser_contract.rs`](../src/parser_contract.rs) に `SpanKind::{Content, Role}` と `ParserContract::span_kind()`（既定 `Content`）を追加。文字列ブラックリスト不使用・`NormalizedObservation` 破壊的変更なし。
  - `PageIndexMarkdownAdapter`: `SpanKind::Role`
  - `FuzzyStrsimAdapter`: `SpanKind::Role`
  - [`src/pipeline.rs`](../src/pipeline.rs): `Role` span も `analyzed_ranges` には計上し、意味候補への変換のみ抑止。本文に実在する `"heading"` / `"query"` は `DeterministicDictAdapter`（`SpanKind::Content`）から正しく候補出力されることを実証（[`tests/b010_verification_test.rs`](../tests/b010_verification_test.rs)）。
- **結果（B-008 期待値不変）**:
  - `CONFIRMED ONLY`: `tp=3, fp=0, fn=0, precision=1.000, recall=1.000, f1=1.000`
  - `FULL POOL`: **`fp=7 → fp=5`**（統計的 bigram 5件はそのまま保持、構造ロール混入 0件）。

## 3. T-003 日英二言語辞書対応 & T-004 権限境界
- 標準辞書言語 `ja` / `en` の同一概念（`"決定論的"` / `"deterministic"`）が**同一の言語非依存 `TagPair { group_id: 10, tag_id: 77 }`** へ解決されること、同形異義語衝突（`AmbiguousLabel`）および辞書世代不一致（`EntryVersionMismatch`）を拒否することを実証。
- 権限変更経路なし、追加実行許可フラグなし、`SEC` アカウント権限領域への侵害なし。正式 OS 接続は `WAIT_UPSTREAM`。

## 4. T-006 PDF抽出品質の独立検証（`pdf_oxide` vs `poppler pdftotext`）

| ファイル | `pdf_oxide` chars | `pdftotext` chars | `pdftotext` bytes | 評価 |
|---|---:|---:|---:|---|
| `hello_structure.pdf` | 57 | 59 | 64 | 一致（空白差） |
| `multi_column_table.pdf` | 480 | 498 | 501 | 一致 |
| `merged_cell_table.pdf` | 71 | 78 | 81 | 一致 |
| `vertical_cjk/kampo.pdf` | **3,884** | **4,171** | 9,439 | RC4空PW復号・高一致 |
| `vertical_cjk/jo.pdf` | 857 | 995 | 2,758 | 高一致 |
| `encrypted_needs_password.pdf` | 0 (`Undetermined`) | ERROR: Incorrect password | - | 一致（認証必須を区別） |
| `password_locked.pdf` | 0 (`Undetermined`) | ERROR: Incorrect password | - | 一致（認証必須を区別） |
| `image_placements.pdf` | 0 (`Undetermined`) | 0 | 1 | 一致（画像主体を未確定維持） |
| `1008.3918v2.pdf` | 47,265 (16/29p, `partial=true`) | 83,098 (全29p) | 83,941 | ページ比と整合 |

全9件で 0 panic・論理座標と原本 ByteRange の混同ゼロ（`spans` 空）。

## 5. T-009 回帰試験・オフライン・依存・Rollback
- `cargo test --offline --no-default-features`: `16 unit + 3 integration = 19 PASS`
- `unshare -r -n cargo test --offline --all-features`: `16 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 = 34 PASS`
- `cargo clippy --offline --all-features --tests -- -D warnings`: `0 warnings`
- 依存変更: なし（`default = []` ゼロ外部依存コア維持）。
- Rollback: `git revert HEAD`。

## 6. 未解決事項・次工程
- `Vaporetto` / `Lindera` / `Charabia` vs `Vibrato` 横並び実測（`NOT_VERIFIED`）。
- `cargo-deny` バイナリ導入による自動ライセンス監査。
- `office_oxide` / `calamine` / `quick-xml` / `mail-parser` の optional Adapter 評価。
- 正式 COSM-OS/DB Authority・BASIS属性・12基本意味軸の確定接続（`WAIT_UPSTREAM`）。
