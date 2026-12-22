# OSS取り込み計画 — COSM-TAGG / dev_support

- **目標**：既存の実装を壊さず、ライセンスを守り、最新OSSによってTaggerの自前実装量を減らす。
- **ローカル開発支援ルート**：`/mnt/thpdoc/dev_support`（**GitHubからは操作・存在確認できないホスト専用パス**）。
- **外部資産格納先**：`/mnt/thpdoc/dev_support/oss-sources/<repository-name>`。
- **取り込み結果**：`/mnt/thpdoc/dev_support/oss-sources/OSS_SOURCE_MANIFEST.tsv` にURL・SHAを追記。
- **コード本体への組込**：別のPoC・採用判断。ソースを取り込むだけで実行・再配布・依存登録しない。
- **AI推論**：PHOTONやONNXは今回の先行取り込み対象外。

## 0. 既存実装を確認

`COSM-TAGG@f5a9307` のB-005では、infer、pulldown-cmark、sha2、nom-exif、daachorse、aho-corasick、zip、tarをCargoのoptional dependencyとして実装済みです。**既存B-003/004/005、ローカルPoC、Cargo.lockを上書きしないこと**。

## 1. 小規模・先行取り込み対象

| クローン名 | 上流リポジトリ | 目的 | 先行する理由 |
|---|---|---|---|
| `charabia` | https://github.com/meilisearch/charabia | Unicode・多言語分割 | 正規化を自前実装しない |
| `vibrato` | https://github.com/daac-tools/vibrato | 日本語形態素解析 | 辞書をコードと別管理できる |
| `rs-keyword-tools` | https://github.com/akitenkrad/rs-keyword-tools | キーワード・キーフレーズ抽出 | 決定論的候補生成 |
| `yake-rust` | https://github.com/quesurifn/yake-rust | YAKE系抽出比較 | 統計的候補の精度比較 |
| `strsim-rs` | https://github.com/rapidfuzz/strsim-rs | 文字列類似度 | 辞書別名・重複候補評価 |

これらのリポジトリのGitHub実在を2026-12-22に確認しました。ライセンス確認は各リポジトリの原文を固定SHAで再検査する必要があります。**辞書・モデルはこの取得操作に含めません**。

## 2. 大規模・個別取得対象

| 取り込み対象 | 上流 | 理由 |
|---|---|---|
| `pdf_oxide` | https://github.com/yfedoseev/pdf_oxide | PDFテキスト・スパン。外部OSSソース一式が大きいため独立した浅いクローンで評価 |
| `lindera` | https://github.com/lindera/lindera | 統合辞書の入手経路・容量・featureを調査。リポジトリが非常に大きいため別枠 |
| `vaporetto` | https://github.com/daac-tools/vaporetto | 軽量日本語分割の比較。先行採用ではない |
| `xberg` | https://github.com/xberg-io/xberg | 統合本体は採用しない。必要な独立部品・SecurityLimitsの調査に絞る |
| `docling.rs` | https://github.com/docling-project/docling.rs | 複雑文書・表の比較。高コスト経路は後回し |

*GitHubリポジトリの公表サイズ指標はCloneによる実転送量ではありません。クローン前に開発ホストの空き領域・通信コスト・残りビルド資源を確認します。*

## 3. ローカル実行

先行候補だけを安全に取得する手順：

```sh
bash scripts/import_oss_to_dev_support.sh --group core --dry-run
bash scripts/import_oss_to_dev_support.sh --group core
```

PDF、Lindera、および軽量比較候補 `vaporetto` を追加取得する場合は、資源確認後に以下を個別実行します。

```sh
bash scripts/import_oss_to_dev_support.sh --group pdf
bash scripts/import_oss_to_dev_support.sh --group japanese
bash scripts/import_oss_to_dev_support.sh --group compare
```

`COSM-TAGGER-B-006` では上記4グループ（計8リポジトリ、合計約 `150M`）を開発ホスト `/mnt/thpdoc/dev_support/oss-sources/` へ取得済みです。固定SHAとライセンスファイル一覧は `docs/ASSET_LEDGER.md` および `docs/REPORT_B006.md` を参照してください。

**注意**：このスクリプトは現地開発ホスト向けです。ChatGPT/GitHub経由で上記パスの実行はできません。既存フォルダに同名ターゲットがある場合はSKIPし、clone後のSHAを記録して、勝手にpull/reset/clean/上書きをしません。

## 4. 実装・採用判定ゲート

1. 取り込んだ各OSSのコミットSHA、ソースURL、コードLICENSE、NOTICE、辞書／モデルLICENSE、推移依存を確認する。
2. ドキュメントを読むだけでなくCargo.toml / 実装 / テストで、Rust・FFI・ネットワーク通信・利用API・ライセンス混在を検証する。
3. オフラインで再現できる小さなPoCを作り、入力のSHA・原本Range・抽出後Span・論理座標・Revisionを区別する。
4. 日本語辞書は別途、配布元、LICENSE原文、SHA-256、明示的配置パスを固定する。勝手にネットワーク取得しない。
5. 正常入力だけでなく破損PDF、書庫圧縮爆弾、XML entity expansion、UTF-8異常、巨大入力、panic・abort・OOM境界も検証する。
6. **適切十分なタグ品質**を、Precision/Recall、階層冗長性、分類軸欠落、未登録概念の処理、根拠追跡で比較する。
7. 採用する場合のみ、固定バージョン・feature・LICENSE/NOTICEを `Cargo.toml` / `Cargo.lock` / 台帳に反映し、従来テストと比較する。

## 5. 運用上の境界

- 対象外：他PJのリポジトリ／原本／辞書正本／正式IDの編集、親COSM-OS gitlink更新、無確認の巨大モデル取得、外部OSSの自動フォーク・再公開。
- **B-005は報告上PASS**。次の追補PoCとREADME刷新は、B-005の実装を白紙に戻すものではありません。
- 外部著作者からの申立は [`ACKNOWLEDGEMENTS.md`](../ACKNOWLEDGEMENTS.md) 記載の [@ParticlesJapan](https://x.com/ParticlesJapan) で随時受け付けます。
