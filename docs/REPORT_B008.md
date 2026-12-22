# COSM-TAGGER-B-008 実施報告 (REPORT_B008)

- **Work ID**: `COSM-TAGGER-B-008`
- **Status**: `PARTIAL`（決定論的統合パイプライン、独立fixture品質評価、実PDF 9件評価、`unshare -r -n` 通信遮断実証、1000回統合決定論テスト、全29テスト/Clippy 0警告、ライセンス補完監査完了。`Vaporetto`/`Lindera`/`Charabia` の実機比較、`cargo-deny` バイナリ導入は未実施）
- **Head Before**: `6a05c01054849a65b0ac636ab0d3d15017635064`

## 1. T-000 B-007成果保全
- `git status --short`: クリーン。
- ローカル固定 IPADIC の SHA-256 を再照合し、`DICTIONARY_MANIFEST.tsv` と完全一致（archive: `4764f983...`, `system.dic.zst`: `82a6da70...`）。
- 既存 B-007 25テスト全件 PASS。親 `COSM-OS`・既存PoC・取得済みOSSへの変更なし。

## 2. T-001 決定論的解析パイプライン統合
- [`src/pipeline.rs`](../src/pipeline.rs)（ゼロ外部依存、`#![forbid(unsafe_code)]`）を実装。
- 形式判定 / 構造解析 / 日本語形態素解析 / 辞書完全一致 / 統計的キーフレーズ抽出 / 類似照合の6ステップを `ParserContract` + `run_isolated_slice` で統一実行し、`tag_quality::consolidate_candidates` へ集約。
- `analyzed_ranges` と `unanalyzed_ranges`（`0..input.len()` の厳密な補集合）、`step_reports`（不在/スキップ/失敗理由）、`source_sha256_hex`、`dict_version` を明示出力。
- 任意の Adapter 不在・辞書不在・panic 時は当該ステップのみ隔離し、他ステップを継続。

## 3. T-002 独立 fixture によるタグ品質評価
- [`src/tag_quality.rs`](../src/tag_quality.rs) に `QualityExpectation` / `QualityMetrics` / `evaluate_quality` を追加。
- 試験用辞書 `test.b008`（正式 COSM-OS 辞書とは厳格分離）と独立期待値 fixture による統合パイプライン実測結果:
  - `tp=3, fp=7, fn=0`
  - `precision=0.300, recall=1.000, f1=0.462`
  - `missing_required_rate=0.000, redundant_rate=0.412, missing_provenance_rate=0.000`
- **解釈**: 必須タグ欠落ゼロ・根拠欠落ゼロ・確定/統計の誤昇格ゼロを達成。一方、固定 top-K / 閾値切捨てをしない方針の下では統計的候補（YAKE）と Markdown 見出し由来の余剰候補により `precision=0.300` / `redundant=0.412` となることを隠さず記録した。

## 4. T-003 実 PDF コーパス評価（`pdf_oxide` 0.3.78）
`/mnt/thpdoc/dev_support/oss-sources/pdf_oxide/tests/fixtures/` のライセンス確認済み9件を直接評価（リポジトリへのコピーなし）。**全件 0 panic・原本 ByteRange 混同ゼロ（`spans` 空）**。

| ファイル | 分類 | サイズ | 状態 | ページ | 抽出文字数 | 所要時間 |
|---|---|---:|---|---:|---:|---:|
| `hello_structure.pdf` | 英語・構造 | 2,641 B | `Confirmed` | 2 | 57 | 5.11 ms |
| `multi_column_table.pdf` | 複数段組・表 | 1,870 B | `Confirmed` | 1 | 480 | 7.03 ms |
| `merged_cell_table.pdf` | 結合セル表 | 1,054 B | `Confirmed` | 1 | 71 | 2.35 ms |
| `vertical_cjk/kampo.pdf` | 日本語縦書き | 28,241 B | `Undetermined` | 1 | 0 | 2.00 ms |
| `vertical_cjk/jo.pdf` | 日本語縦書き | 3,373 B | `Confirmed` | 1 | 857 | 7.16 ms |
| `encrypted_needs_password.pdf` | 暗号化 | 1,026 B | `Undetermined` | 1 | 0 | 1.45 ms |
| `password_locked.pdf` | パスワード保護 | 1,314 B | `Undetermined` | 1 | 0 | 67.26 ms |
| `image_placements.pdf` | 画像主体 | 1,012 B | `Undetermined` | 1 | 0 | 1.62 ms |
| `1008.3918v2.pdf` | 長文英語論文 | 4,143,486 B | `ResourceLimitExceeded` | 29（上限16） | 47,265 | 1,305.93 ms |

## 5. T-004 日本語解析器比較
- **ベースライン**: `vibrato 0.5.3` + 固定 `ipadic-mecab-2_7_0`（オフライン実行・破損辞書エラー隔離ともに PASS）。
- **`vaporetto` / `lindera` / `charabia`**: `dev_support` 取得・SHA固定済み。本工程では同一日本語フィクスチャによる横並び比較ベンチマークは未実施（`DEFERRED`）。Vibrato は無条件置換しない。

## 6. T-006 ライセンス監査補完（重要訂正含む）
- ツール: `cargo metadata --offline --features all-adapters --filter-platform x86_64-unknown-linux-gnu --format-version 1`（`cargo-deny` 未導入）。
- **訂正・確定情報**:
  - `zstd 0.13.6`: **`BSD-3-Clause`**（B-007 報告の `MIT` 表記を訂正し [`ACKNOWLEDGEMENTS.md`](../ACKNOWLEDGEMENTS.md) へ反映）
  - `zstd-sys 2.2.0+zstd.1.6.0`（C FFI）: **`BSD-3-Clause AND BSD-2-Clause`**
  - `office_oxide 0.1.17`: `MIT OR Apache-2.0`
  - `pdf_oxide 0.3.78`: `MIT OR Apache-2.0`（staged git `affb3356` は `0.3.79` のため差分を明記）
  - `slog 2.8.3` / `slog-async 2.8.0` / `slog-term 2.9.2`: `MPL-2.0 OR MIT OR Apache-2.0`（MIT または Apache-2.0 を選択可能）
  - `strsim 0.11.1` / `yake-rust 1.0.3`: `MIT` / `vibrato 0.5.3`: `MIT OR Apache-2.0`
- 監査対象外プラットフォーム: Windows / macOS / Android / Wasm 固有依存（`--filter-platform x86_64-unknown-linux-gnu` のため）。

## 7. T-007 オフライン・資源境界の実証
- **ビルド/テスト通信遮断**: `cargo test --offline --no-default-features`（16 unit + 1 integration PASS）
- **実行時ネットワーク名前空間遮断**: `unshare -r -n cargo test --offline --all-features`（**29 PASS**）
- **破損辞書**: `VibratoAdapter::from_zst_reader` が不正 zstd バイト列を安全に `Err` 返却。
- **panic 隔離**: `src/pipeline.rs` 単体テストにて panic Adapter のみ `ParseState::ParserFailure` として隔離し、後続ステップが正常完了することを確認（※プロセス強制終了・OOM隔離は未実証）。

## 8. T-008 統合ベンチマーク・決定論
- 統合パイプライン（`infer` + `markdown` + `dict` + `yake` + `fuzzy`）**1000回反復出力完全一致 PASS**。
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**。
- `cosm-tagg-bench`（release, ゼロ依存コア, `512K` バイナリ）は B-007 と同水準のサブマイクロ秒性能を維持。

## 9. 残存事項・次工程
- `vaporetto` / `lindera` / `charabia`（`default-features = false`）と `vibrato` の同一日本語フィクスチャ横並び比較（速度・RSS・辞書容量・タグ寄与）。
- 冗長候補率（`0.412`）を改善する品質制御ルール（根拠重複・統計スコア提示の分離UI/表現）の設計（※一律 top-K 切捨て禁止）。
- `vertical_cjk/kampo.pdf` の抽出 0 文字原因（CMap/縦書きエンコーディング）調査、`pdf_oxide 0.3.79` crates.io 公開後の再検証。
- `cargo-deny` バイナリ導入による自動監査。
- 12基本意味軸・正式 COSM-OS/DB Authority 接続（上流待ち / 系列A `WAIT_UPSTREAM`）。
