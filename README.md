# COSM-TAGG — Deterministic Data Tagger for COSM

> **使命：「データに適切十分なタグをつける」。**  
> Mission: assign **appropriate and sufficient tags to data**, with traceable evidence, reproducible results, and clearly separated authority.

COSM-TAGG は COSM のデータ分類・タグ候補生成を担う Rust プロジェクトです。ファイル形式、文書構造、メディア属性、語句、意味的関係を観測し、根拠を保持したタグ候補を生成します。**タグ数を増やすこと**も、独自のAIや原本保存基盤を増設することも目的ではありません。

最新の技術調査 `COSM-TAGGER-DR-002` を踏まえ、**まず既存OSSをライセンス範囲内で最大限再利用して決定論的な実装を進めます。軽量小型AI（PHOTON）連携・ONNX推論は後工程であり、必須経路にはしません。**

## 現在の到達点

- 基盤：Rust 2021 / `cosm-tagg` / `default = []`。既存コアはゼロ外部依存を維持します。
- B-005：`ParserContract`、境界ガード、および5群のoptional OSS Adapterを実装済み（`docs/REPORT_B005.md`）。
- B-007：以下を追加実装・検証済み（`docs/REPORT_B007.md` / `docs/RESULT_B007.json`）。
  - `src/tag_quality.rs`（ゼロ依存タグ品質制御基盤：確定観測・統計的候補・未確定候補の分離、出典保持重複統合、TagID非発行、top-K/閾値切捨てなし）
  - `adapter-fuzzy`（`strsim` 0.11.1）、`adapter-yake`（`yake-rust` 1.0.3）、`adapter-pdf`（`pdf_oxide` 0.3.78, `default-features = false`）、`adapter-vibrato`（`vibrato` 0.5.3 + `zstd` 0.13, 実行時ダウンロードなし・ローカル固定IPADICでオフライン動作確認）
  - 推移依存ライセンス監査：`x86_64-unknown-linux-gnu` / `all-adapters` 全242クレート中 GPL/AGPL/LGPL/MISSING ゼロ（`slog`系3件は `MPL-2.0 OR MIT OR Apache-2.0`）。
  - 不採用：`rs-keyword-tools`（実行時の辞書自動ダウンロード＋`reqwest`/`tokio` 必須依存のため）。
- B-008：決定論的統合パイプライン [`src/pipeline.rs`](src/pipeline.rs)、独立 fixture 品質評価（`evaluate_quality`）、実PDFコーパス評価（9件、0 panic・0 ByteRange混同）、Linux `unshare -r -n` 通信遮断実証を完了（`docs/REPORT_B008.md` / `docs/RESULT_B008.json`）。
  - `zstd 0.13.6`（`BSD-3-Clause`）および `zstd-sys 2.2.0+zstd.1.6.0`（`BSD-3-Clause AND BSD-2-Clause`）の正確なライセンス表記を監査反映。
- B-009：FP 7件の完全原因分解、非破壊候補グループ化（`group_candidates` / `evaluate_quality_by_origin`、`info_loss=0`）、`vertical_cjk/kampo.pdf` の0文字抽出原因特定（RC4暗号化）および `pdf_oxide` `legacy-crypto`（`md-5 v0.11.0`, `MIT OR Apache-2.0`）有効化による **0文字 → 3,884文字抽出改善**、PDF部分抽出の明示化（`analyzed_pages`/`unanalyzed_pages`/`partial_extraction`）を完了（`docs/REPORT_B009.md` / `docs/RESULT_B009.json`）。
- B-010：独立検証（Glimmerレビュー・9件PDFの`pdftotext`独立照合・権限変更経路不在確認）、型レベル `SpanKind::{Content, Role}` 導入による `"heading"`/`"query"` ロール名混入バグの根本修正（文字列ブラックリスト不使用、本文実在語は保持）、日英二言語同一 `TagPair` 照合・SHA/辞書世代不一致・`ByteSpan` 境界テストを追加（`docs/REPORT_B010.md` / `docs/RESULT_B010.json`）。
- B-011：Glimmer P1 指摘4件を解消（vacuous pass 排除、`consolidate_candidates` グループ化前降格・6順列順序独立性、`evaluate_quality` ゼロ分母区別、`vibrato` 破損辞書エラー詳細検証）、`kampo.pdf` の非空白文字数差分検証（**`pdf_oxide` `2,634` vs `pdftotext` `2,635`、差1文字・主要日本語5語 5/5=100%**）、`COSM-OS/THANKS.md` 引継ぎ資料（`docs/THANKS_HANDOFF_B011.md`）整備、`COSM-TAGG/LICENSE` 実本文（通常 MIT License）確認を完了（`docs/REPORT_B011.md` / `docs/RESULT_B011.json`）。
- B-011（追補完了）：`adapter-vaporetto`（`vaporetto 0.7.0` + 固定 `bccwj-suw_c1.0` `364KB` モデル）と `adapter-xml`（`quick-xml 0.42.0`, 既存 `Cargo.lock` 再利用・新規依存ゼロ）を実装。`vibrato` vs `vaporetto` 実機横並び比較完了（`vibrato`: cold `888ms` / warm `147µs` / `5/6`, `vaporetto`: cold `471ms` / warm `51µs` / `5/6`）。
- B-012：`adapter-office`（`office_oxide 0.1.17`, 既存 `Cargo.lock` 再利用・新規依存ゼロ、DOCX/XLSX/PPTX/DOC/XLS/PPT対応）と `adapter-mail`（`mail-parser 0.9.4`, `Apache-2.0 OR MIT`, 1クレート追加のみ、日本語multipart EML・添付観測・`header_trust=unverified_email_header`）を実装。`vibrato` vs `vaporetto` 欠落語分析完了（両者とも `"データタガー"` を複合カタカナ語として保持するため `"データ"` が欠落、`adapter-dict` との相補性を実証）。
- B-013：正式 **`MIT + NO CLAUDE License (MITNC-1.0)`**（親 `COSM-OS/LICENSE` SHA-256 `ebadb4fd...`）へ `COSM-TAGG/LICENSE` と `Cargo.toml`（`license-file = "LICENSE"`）を整合。直接辞書照合＋形態素解析の統合で **`6/6` Key Hits 実証**（`"データタガー"` 内の `"データ"` 捕捉と複合語保持を両立）、実インメモリ DOCX 抽出（`41 chars`）、`ISO-2022-JP` + `multipart/alternative` メール復号（`9 bytes`）を完了（`docs/REPORT_B013.md` / `docs/RESULT_B013.json`）。
- B-014：マルチメディア棚卸し・実装完了。`adapter-image`（`image 0.25.10`, `MIT OR Apache-2.0`, PNG/GIF/BMP/TIFF/WebP/AVIF等、寸法・割当制限付き）、ゼロ依存 NSFW 判定境界契約 [`src/nsfw_contract.rs`](src/nsfw_contract.rs)（未判定・部分フレーム動画のSFW誤確定禁止、AIモデル後工程）、`nom-exif 2.8.1` 原 LICENSE（MIT, Min Deng）直接確認を完了（`docs/REPORT_B014.md` / `docs/RESULT_B014.json`）。
- B-015：`adapter-audio`（`lofty 0.22.4`, `MIT OR Apache-2.0`, 4クレート追加）を実装し、`ffmpeg` 生成の実ファイルで **MP3/FLAC/WAV/OGG（タイトル/再生時間/サンプルレート/ch数）** および **JPEG/WebP（`32x24 Rgb8`）** の実解析を実証。動画コンテナ（MP4/MKV/WebM）は `ffprobe` 基準確認済み。NSFW専用ONNX分類器はローカル未配置のため未導入（`PARTIAL`、`docs/REPORT_B015.md` / `docs/RESULT_B015.json`）。
- B-016：`adapter-video`（`ffmpeg`/`ffprobe 7.1.5` 外部CLI連携、MP4/MKV/WebM実解析・VFR検出・PNGフレーム実抽出）と `adapter-nsfw`（`onnxruntime 1.32.0 CPU` 隔離サブプロセス、`Falconsai` `224x224` `Apache-2.0` ONNXモデル実取得・SHA-256固定）を実装。**実画像（`81.0ms`, `sfw=0.9976`）と実動画抽出フレーム（`78.8ms`, `sfw=0.9997`, 部分動画=`PartialFrameAnalysis`）への `unshare -r -n` 実CPU推論を完了**（`docs/REPORT_B016.md` / `docs/RESULT_B016.json`）。
- B-017：常駐推論セッション **`OrtNsfwSession`**（`--serve` JSONLワーカー）を実装。**1回ロード（`414.8ms`）で MP4 3フレーム（計 `228.2ms`）＋ アニメーションGIF 3フレーム（計 `177.2ms`）を E2E `1,098ms` で連続推論**。動画コンテナ検証を **MOV / AVI / MPEG-TS / 字幕付きMKV（`s=1`）** へ拡張し、`-` 先頭パス拒否ガードを追加（`docs/REPORT_B017.md` / `docs/RESULT_B017.json`）。
- B-018：Glimmer B-017 監査の CRITICAL/HIGH/MEDIUM 指摘を硬化実装（`video_ffmpeg.rs`: 絶対パス `/usr/bin/ffprobe`・`/usr/bin/ffmpeg` 優先、stdout/stderr 上限読取、`u128` 有理数 VFR 比較、PNG `IEND` 境界分割、`bounded==0` 修正 / `nsfw_ort.rs`・`nsfw_infer_ort.py`: 実行時モデル SHA-256 検証、`PIL.Image.MAX_IMAGE_PIXELS=64M`、`parse_json_f32` 空白許容・`NaN`/`Inf`/不正指数拒否、`docs/REPORT_B018.md` / `docs/RESULT_B018.json`）。
- **FINAL-001（単体開発最終統合・引継ぎ）**：`video_ffmpeg.rs` の 30s サブプロセスタイムアウト回収（`wait_with_timeout`）および埋込字幕抽出 → `run_pipeline` E2E 統合を完了。全17 optional feature 単独ビルド **17/17 OK**。最終引継ぎバトンは [`docs/FINAL_HANDOFF_001.md`](docs/FINAL_HANDOFF_001.md)（`docs/REPORT_FINAL_001.md` / `docs/RESULT_FINAL_001.json`）。
- テスト：`--offline --no-default-features`（22 PASS）、`unshare -r -n` 隔離下 `--offline --all-features`（56 PASS）、Clippy 0警告。
- 未実装／未確定：正式COSM-OS/DB Authority接続、12基本意味軸の未確定ID表、三段分類とCanonical TagPairの正式変換、`charabia` / `lindera` / `vaporetto` 本体統合比較、任意AI意味解析。
- 系列Aは `WAIT_UPSTREAM`、系列Bを独立して進めます。既存の結果・正式契約・未確認事項を勝手に改訂しません。

## 設計原則

1. **原本を改変しない。** 原本のSHA-256、原本Byte Range、抽出テキスト内のオフセット、PDFページ/BBox等の論理座標を混同しません。
2. **決定論を標準にする。** 同一入力、辞書Revision、Parser Revision、設定から再現可能な結果を得ます。未知／根拠不足／破損／未対応／資源超過を別状態で示します。
3. **正式なIDを発行しない。** Taggerは辞書の既存IDを選ぶ無権限Workerです。正規 `TagPair { GroupID: u32, TagID: u32 }` は8バイト固定、Never-Reuseを尊重します。
4. **タグの適切性・十分性を重視する。** 根拠、粒度、重複、階層、分類軸の欠落、矛盾を確認し、根拠のない推測タグを確定事実に昇格させません。
5. **外部OSSを利用する。** 自前の汎用パーサ、形態素解析器、PDF抽出器を無用に重複開発しません。Adapterで隔離し、featureごとの無効化・交換を可能にします。
6. **権限・責務を越えない。** 原本、正式辞書、`Current FMC.Tag[]`、永続化、正式適用、認可は各Authority側に属します。OSS採用によって既存の責務境界を変更しません。
7. **ライセンス・帰属・再配布義務を守る。** コード、辞書、モデル、学習データ、推移依存をそれぞれ確認し、原LICENSE・NOTICE・著作権表示を保持します。

## 構造と現行OSS

```text
原本・認可済みデータ参照
  └─ ParserContract / ResourceLimits / ParserId・Revision・FeatureSet
       ├─ 形式判定           infer                         [B-005 実装]
       ├─ Markdown構造       pulldown-cmark + sha2         [B-005 実装]
       ├─ メディア属性       nom-exif                      [B-005 実装]
       ├─ 辞書フレーズ照合   daachorse + aho-corasick      [B-005 実装]
       ├─ 書庫観測           zip + tar                     [B-005 実装]
       ├─ PDF解析            pdf_oxide (0.3.78)            [B-007 実装 / adapter-pdf]
       ├─ 日本語形態素解析   vibrato (0.5.3) + 固定IPADIC  [B-007 実装 / adapter-vibrato]
       ├─ 多言語・比較候補   charabia / lindera / vaporetto [dev_support 取得済 / PoC予定]
       ├─ キーフレーズ抽出   yake-rust (1.0.3)             [B-007 実装 / adapter-yake]
       ├─ 統計抽出不採用     rs-keyword-tools              [B-007 不採用: 実行時DL依存]
       └─ 表記揺れ照合       strsim-rs (0.11.1)            [B-007 実装 / adapter-fuzzy]
                  ↓
        出典・原本位置・Revision付き候補
                  ↓
    正式辞書との照合／適切性・十分性の品質制御
                  ↓
           無権限のTagPair候補
           （正式適用はCOSM-OS/DB側）
```

**「実装済み」「PoC対象」「参考資料」を混同しません。** PDF等の原本バイナリにおいて抽出後文字列のByte Spanを原本のByte Rangeとみなすことは禁止します。将来の軽量小型AI（PHOTON）による意味候補生成は任意の独立経路とし、ここに示す決定論コアを停止させません。

### 責務の境界

- **COSM-TAGG**：データ観測、構造・語句解析、タグ候補、適切性・十分性の評価。
- **MLA（MemoryLibrary2AI、旧PIG／PageIndex2GPT関連の旧称・文脈を含む）**：独立して開発されている記憶・原本・索引基盤。第一弾クローズ。現行API詳細の未確認部分は独自実装で補いません。
- **COSM-OS / TUFF-DB**：正式な権限、オブジェクト・辞書・タグ適用・永続化のAuthority。
- **PHOTON**：軽量小型AI。意味解析で利用する場合も後工程・非必須。
- 他PJとの正式接続は、その時点の検証済み契約に従います。

## ビルド・テスト

```sh
cargo fmt --all -- --check
cargo test --no-default-features
cargo test --all-features
cargo clippy --all-features --tests -- -D warnings
cargo run --release --bin cosm-tagg-bench
```

各Adapterは `Cargo.toml` のoptional featureとして選択できます。上記コマンドは開発用です。外部依存を追加する場合は `Cargo.lock`、LICENSE、推移依存、実装上の原本追跡、資源上限およびrollback経路を確認してください。`catch_unwind` はpanicの一部のみを捕捉します。プロセスabort、OOM、硬いタイムアウトまで隔離したという意味ではありません。

## OSS-first 開発・開発支援フォルダ

必要な外部リポジトリは、**開発ホスト上の** `/mnt/thpdoc/dev_support` へ隔離取得・固定revisionで管理します。このフォルダは実行コードを無条件に組み込む場所ではなく、調査・比較・再現可能PoCのための開発支援資産です。

- 推奨取り込み候補と状態の詳細は [OSS取り込み計画](docs/OSS_IMPORT_PLAN.md) を参照してください。開発ホスト向けスクリプトは [`scripts/import_oss_to_dev_support.sh`](scripts/import_oss_to_dev_support.sh) です。
- `COSM-TAGGER-B-006` にて、優先8候補（`charabia`, `vibrato`, `rs-keyword-tools`, `yake-rust`, `strsim-rs`, `vaporetto`, `pdf_oxide`, `lindera`）を `/mnt/thpdoc/dev_support/oss-sources/` へ浅い detach clone（合計約 `150M`）で隔離取得し、固定 SHA と LICENSE/NOTICE ファイル有無を台帳へ記録済みです。**本体 `Cargo.toml` への組込や辞書・モデルの自動取得は未実施です。**

初期段階は軽量な言語処理・辞書照合候補を優先し、巨大な履歴やモデル・辞書を含むPDF/統合OSSは容量・ライセンス確認後に個別取得します。追加OSSが適切十分なタグ品質を改善するか、同一フィクスチャで比較して採否を決めます。

## 先行開発・引継ぎ

- 初回起動契約と旧実装の調査は `docs/REPORT_EX00_EX01.md`。
- 系列Bの分類境界は `docs/SERIES_B_CLASSIFICATION_CONTRACT_DRAFT.md`。
- B-004成果は `docs/REPORT_B004.md`。
- B-005成果は `docs/REPORT_B005.md` と `docs/RESULT_B005.json`。
- ソース資産の既存台帳は `docs/ASSET_LEDGER.md`。
- Tagger3引継ぎ原典：[COSM-Docs 固定revision](https://github.com/elementary-particles-Man/COSM-Docs/blob/5b9f70a74cf0466e06c25fdf791452ea3f033999/ja/handoffs/COSM_TAGGER3_HANDOFF_20261210.md)。
- 親プロジェクト：[COSM-OS](https://github.com/elementary-particles-Man/COSM-OS)。本リポジトリの更新により親のgitlinkを自動更新しません。

## 開発者・著作者の皆様へ — 謝辞と申立窓口

COSM-TAGGは多数のOSS開発者・メンテナの成果の上に成り立っています。**作者の皆様に敬意と感謝を表します。** 現在使用する各OSSと検討中のOSSの開発元を [`ACKNOWLEDGEMENTS.md`](ACKNOWLEDGEMENTS.md) に区別して掲載しています。記載は支援・推奨・提携の表明を意味しません。

著作権表示、ライセンス条件、謝辞、利用方法、出典、名称表記などについての**著作者・権利者からのご指摘・申立てを随時受け付けます**。可能であれば X（旧Twitter）で **[@ParticlesJapan](https://x.com/ParticlesJapan)** にメンションして通知してください。GitHub Issuesも、閲覧・投稿権限がある方には利用可能です。現在このリポジトリはprivateであるため、外部著作者の方にはXが実際的な連絡経路です。申立内容を確認し、必要な訂正・帰属追加・利用停止等を個別に検討します。

*English: We sincerely thank all upstream authors and maintainers. We welcome copyright, licensing, attribution, and usage concerns at any time. If possible, please notify [@ParticlesJapan on X](https://x.com/ParticlesJapan). We will review concerns and address warranted corrections. This does not imply endorsement by any upstream project.*

## License

COSM-TAGG自身のコードは [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)（`SPDX-License-Identifier: LicenseRef-MITNC-1.0`、`COSM-TAGGER-B-013` 以降に整合。既存のMIT許諾の遡及的取消しは主張しません）です。**第三者のコード・辞書・モデル・データのライセンスを上書きするものではありません。** 各上流プロジェクトの著作権、LICENSE、NOTICE、帰属要件、推移依存の条件が別途適用されます。
