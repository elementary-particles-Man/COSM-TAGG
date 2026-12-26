# COSM-TAGG 最終引継ぎバトン（COSM-TAGGER-FINAL-001）

- **対象リポジトリ**: `elementary-particles-Man/COSM-TAGG`
- **本体ライセンス**: `MIT + NO CLAUDE License (MITNC-1.0)`（`SPDX-License-Identifier: LicenseRef-MITNC-1.0`, `B-013` 以降整合。外部OSS・辞書・モデルは原ライセンスを維持）
- **ステータス**: **`PARTIAL`**（単体開発のローカル解決可能項目はすべて実装・検証済み。陽性成人NSFW評価資料、および上流 `COSM-OS/DB Authority`・`COSM-TASM`・`COSM-GPGPU` 接続は未実施 / `WAIT_UPSTREAM`）

## 1. アーキテクチャ・公開モジュール
- **ゼロ依存コア** (`default = []`, `#![forbid(unsafe_code)]`):
  - `src/lib.rs`: `TagPair` (8B固定, Never-Reuse), `DictionaryVersion`, `Vocabulary`, `inspect_reader`, `sha256`
  - `src/parser_contract.rs`: `ParserContract`, `SpanKind::{Content, Role}`, `ByteSpan::checked_new`, `ResourceLimits`, `run_isolated_slice`
  - `src/tag_quality.rs`: `CandidateOrigin`, `consolidate_candidates`（グループ化前降格・6順列順序独立性）, `group_candidates`（非破壊, `info_loss=0`）, `evaluate_quality`（ゼロ分母区別）
  - `src/pipeline.rs`: 6ステップ決定論パイプライン（`analyzed_ranges`/`unanalyzed_ranges` 厳密補集合・部分実行隔離）
  - `src/nsfw_contract.rs`: `NsfwState` / `evaluate_video_nsfw`（未判定・部分動画のSFW誤確定禁止）
- **全17 optional Adapter feature（全件単独ビルド確認済）**:
  - `adapter-infer` (`infer 0.16`)
  - `adapter-markdown` (`pulldown-cmark 0.13` + `sha2 0.10`)
  - `adapter-media` (`nom-exif 2.8.1`, MIT)
  - `adapter-dict` (`daachorse 1.0` + `aho-corasick 1.1`)
  - `adapter-archive` (`zip 2.2` + `tar 0.4`)
  - `adapter-fuzzy` (`strsim 0.11.1`, MIT)
  - `adapter-yake` (`yake-rust 1.0.3`, MIT)
  - `adapter-pdf` (`pdf_oxide 0.3.78`, `legacy-crypto`/`md-5 0.11.0`, `NOTICE` 要保持)
  - `adapter-vibrato` (`vibrato 0.5.3` + `zstd 0.13.6` `BSD-3-Clause` + 固定 IPADIC)
  - `adapter-vaporetto` (`vaporetto 0.7.0` + `zstd 0.13.6` + 固定 `bccwj-suw_c1.0`)
  - `adapter-xml` (`quick-xml 0.42.0`, MIT)
  - `adapter-office` (`office_oxide 0.1.17`, `MIT OR Apache-2.0`)
  - `adapter-mail` (`mail-parser 0.9.4`, `Apache-2.0 OR MIT`)
  - `adapter-image` (`image 0.25.10`, `MIT OR Apache-2.0`)
  - `adapter-audio` (`lofty 0.22.4`, `MIT OR Apache-2.0`)
  - `adapter-video` (`ffmpeg`/`ffprobe 7.1.5` 外部CLI, 非リンクGPL, 絶対パス優先・30sタイムアウト・stdout/stderr上限・`u128`有理数VFR・PNG `IEND`分割・字幕抽出)
  - `adapter-nsfw` (`onnxruntime 1.32.0 CPU` 常駐 `--serve` セッション, `Falconsai` `Apache-2.0` ONNX, 実行時SHA-256検証・`MAX_IMAGE_PIXELS=64M`)

## 2. ビルド・検証コマンド
```sh
cargo test --offline --no-default-features          # 22 PASS (zero-dep core)
unshare -r -n cargo test --offline --all-features   # 56 PASS (network-isolated)
cargo clippy --offline --all-features --tests -- -D warnings  # 0 warnings
```

## 3. 上流接続境界（`WAIT_UPSTREAM`）
- **`COSM-OS / TUFF-DB Authority`**: Tagger は正式 ID 発行・永続化・権限変更経路を一切持たない（無権限Worker）。
- **`COSM-TASM`**: 上流インターフェース確定後に接続。
- **`COSM-GPGPU`**: CPU ORT 経路を維持したまま、上流契約確定後に GPU バックエンド接続。

## 4. 権利者・著作者窓口
- X（旧Twitter）: [@ParticlesJapan](https://x.com/ParticlesJapan)（日英併記・随時受付）
- 詳細謝辞: [`ACKNOWLEDGEMENTS.md`](../ACKNOWLEDGEMENTS.md) / 統括転記用: [`docs/THANKS_HANDOFF_B011.md`](THANKS_HANDOFF_B011.md)

## 5. 残存 `NOT_RUN` / 次期統合時確認事項
- 合法な成人 NSFW 陽性評価資料による混同行列（TP/FP/TN/FN）計測。
- Rust ネイティブ `ort` クレート連携評価。
- `Lindera 7.4.2` / `Charabia 0.10.0`（`default-features = false`）実機比較、`cargo-deny` バイナリ導入。
- 実 XLSX/PPTX/DOC/XLS/PPT/ODT/ODS/ODP・EPUB・非整形式 HTML コーパス検証。
- `COSM-OS/DB Authority`・`COSM-TASM`・`COSM-GPGPU` 統合試験。
