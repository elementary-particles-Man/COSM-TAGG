# COSM-TAGGER-B-006 実施報告 (REPORT_B006)

- **Work ID**: `COSM-TAGGER-B-006`
- **Status**: `PARTIAL`（全8候補の取得・台帳化・README/謝辞整備・スクリプト修正・回帰試験は完了。辞書/モデル/推移依存の完全法的監査、および本体 `Cargo.toml` への新規Adapter PoCは次工程）
- **Head Before (local)**: `f5a9307023d29fa0165e8c1546b652b2f52cc9da`
- **ADMIN Reference Head (`origin/main`)**: `1a81ca4a1d67a43cc9f85a0a8e83df2e5a901098`（`--ff-only` で取込後に監査・修正）

## 1. T-001 事前確認
- `git status --short`: クリーン。
- `COSM-TAGG/AGENTS.md` および B-005 成果（`docs/REPORT_B005.md`, `docs/RESULT_B005.json`, `Cargo.toml`）を確認。
- `/mnt/thpdoc/dev_support` を事前スキャン（空き `573G`）し、優先8候補が未取得であることを確認。既存評価台帳・PoC保全物（`TAGGER_OSS_EVALUATION.md`, `TAGGER_OSS_POC_RESULTS.md`, `TAGGER_OSS_POC_SUPPLEMENT.md`, `tagger_b003_poc_preserved`）を再利用対象として保全。

## 2. T-002 ADMIN先行変更の監査結果 (`1a81ca4`)
Glimmer（`muse-glimmer-1.5-30b`）に委任して4ファイルを監査し、以下の指摘を反映した。

- **CRITICAL (修正済)**: `scripts/import_oss_to_dev_support.sh` に優先候補 `daac-tools/vaporetto` を取得するグループが存在しなかった → `--group compare` を追加。
- **CRITICAL (修正済)**: `--group` の引数欠落時に `set -e` で usage を出さず終了する問題 → 引数チェックと usage 出力を追加。
- **CRITICAL (修正済)**: `mkdir -p -- "$BASE"` が `[[ -L "$BASE" ]]` チェックより前に実行されていた → `mkdir -p` 前に symlink チェックへ移動。
- **HIGH (修正済)**: `find -maxdepth 1 -printf '%f,'` ではサブディレクトリの `NOTICE.txt`（例: `lindera-*/NOTICE.txt`）を取りこぼし、相対パスも失われる → `-maxdepth 2`（`.git` 除外）＋相対パス `%P`＋決定的ソートへ改善。
- **HIGH (修正済)**: `ACKNOWLEDGEMENTS.md` で未確認候補のライセンス表記が先走り、固定SHAとの紐付けがなかった → 固定SHA・実確認した `Cargo.toml` / `LICENSE*` / `NOTICE*` 情報・要確認注記へ更新。
- **MEDIUM (修正済)**: `README.md` の候補名表記揺れ（`strsim` vs `strsim-rs`, `keyword-tools` vs `rs-keyword-tools`、`vaporetto` 欠落）を統一。
- **残存改善点（次工程）**: スクリプトの `flock` によるマニフェスト排他制御、TSV エスケープ、競合 `mv -T -n` の SKIP 扱い、`--filter=blob:none` のオフライン制限明記。

## 3. T-003 取得済みOSS一覧・固定SHA・容量・ライセンス確認結果
格納先: `/mnt/thpdoc/dev_support/oss-sources/`（合計 `150M`）
マニフェスト: `/mnt/thpdoc/dev_support/oss-sources/OSS_SOURCE_MANIFEST.tsv`

詳細は [`docs/ASSET_LEDGER.md`](ASSET_LEDGER.md) の「B-006 取得済み外部OSS開発支援資産台帳」を参照。主な確認結果：

| リポジトリ | 固定SHA | 容量 | Crate version / edition | コードLicense | 辞書・データ・推移依存の注意点 |
|---|---|---|---|---|---|
| `charabia` | `bc63b9860434f06cf78b51bb0eab00aaefb69f15` | `6.4M` | `0.10.0` / `2021` | `MIT` | `default` が `lindera` (`embed-unidic`/`embed-ko-dic`) と `jieba-rs` を有効化。`default-features = false` 必須 |
| `vibrato` | `45c7570c240a2a4b1f03e1320a5dfd277c690e94` | `1.3M` | `0.5.3` / `2021` | `MIT OR Apache-2.0` | 辞書未同梱。外部辞書ライセンス個別確認要 |
| `rs-keyword-tools` | `ac87155939ecabff6c8e1cea16cf68a29873bfb6` | `968K` | `2.1.0` / `2021` | `MIT` | 同梱 keyword DB 権利および `reqwest` / `vibrato` 依存要精査 |
| `yake-rust` | `af346ef7c7336e899c6fec43e6448c34c928bd2f` | `1.2M` | `1.0.3` / `2021` | `MIT` | Pure Rust。推移依存個別監査は未実施 |
| `strsim-rs` | `186d59bb71c7797915f9113f86489c9a4bf4268a` | `344K` | `0.11.1` / `2021` | `MIT` | 最小依存。推移依存確認は軽量 |
| `vaporetto` | `ea801a5fe05fb81d60339f88c7f739ca0cbd71ff` | `1.4M` | `0.7.0` / `2021` | `MIT OR Apache-2.0` | モデル・辞書の権利は別途 |
| `pdf_oxide` | `affb3356d5ea5640f6bb4af884955d0f712deb19` | `109M` | `0.3.79` / `2021` | `MIT OR Apache-2.0` + `NOTICE` | Adobe CMap/Glyph List (BSD-3-Clause), Core 14 AFM, `TRADEMARKS.md` |
| `lindera` | `d69797e4dea10be41563159a614c7b3acd4a1ee6` | `30M` | `7.4.2` / `2024` | `MIT` + 11 `NOTICE.txt` | IPADIC / UniDic / SudachiDict / CaboCha rule 等の権利を個別管理 |

## 4. T-004 / T-005 README・謝辞整備
- [`README.md`](../README.md): B-006 取得状況（8候補・約 `150M`・本体未組込）と命名表記を反映し、著作者への謝辞および `https://x.com/ParticlesJapan` 窓口（日英併記）を維持・整合。
- [`ACKNOWLEDGEMENTS.md`](../ACKNOWLEDGEMENTS.md): 優先8候補の固定SHA、確認済みライセンス表示、辞書/NOTICEの注意点を追記。著作者・権利者からの申立を随時受け付ける方針（可能であればX `@ParticlesJapan` で通知）を日英併記で整備。

## 5. T-006 次工程の実装計画（B-007 以降）
1. **軽量・低リスクから隔離PoC**: `strsim-rs`（表記揺れ照合）と `yake-rust`（統計的キーフレーズ抽出）を、既存B-005の `ParserContract` 準拠の optional Adapter として隔離PoCし、`cargo deny` 等で推移依存ライセンスを検査。
2. **PDF抽出 PoC**: `pdf_oxide` の `NOTICE` / Adobe データ条項 / `MSRV 1.92` 互換を確認の上、抽出テキスト Span と原本 Byte Range を厳格分離した Adapter を隔離検証。破損PDF・巨大PDFの資源上限を検証。
3. **日本語・多言語分割 PoC**: `vibrato` / `vaporetto` / `lindera` / `charabia`（`default-features = false`）について、辞書をコードと分離し、採用辞書の LICENSE 原文・SHA-256 を固定してから精度・速度・メモリを比較。
4. **`rs-keyword-tools` 精査**: 同梱 scored keyword DB の出典・権利および `reqwest` 依存（ネットワーク非使用境界）を確認してから採否判断。
5. **後工程（維持）**: 小型AI（PHOTON）連携・ONNX推論、MLA接続、正式COSM-OS/DB Authority接続、系列A（`WAIT_UPSTREAM`）は現行境界を維持。

## 6. 回帰試験結果
- `cargo test --no-default-features`: `14 unit + 1 integration passed`
- `cargo test --all-features`: `14 unit + 6 integration passed`
- `cargo clippy --all-features --tests -- -D warnings`: `0 warnings`
- （本作業では Rust ソースコード・`Cargo.toml`・`Cargo.lock` への変更なし）

## 7. 未解決事項
- 8候補の**全推移依存クレートのライセンス自動監査**（`cargo deny` / `cargo-about`）は未実施。
- 日本語辞書（IPADIC / UniDic / SudachiDict 等）は未取得・権利/SHA未固定のため実機形態素解析 PoC は保留。
- `rs-keyword-tools` 同梱DBおよび `reqwest` 依存の扱いは未決定。
- `xberg`, `docling.rs`, `gline-rs` は優先8候補外のため未取得。
