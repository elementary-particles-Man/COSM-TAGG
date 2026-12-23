# OSS Acknowledgements / オープンソースへの謝辞

COSM-TAGG は、公開された知識と実装を積み重ねて開発されています。各プロジェクトの著作者・貢献者・メンテナの皆様に深く感謝します。

**この文書は感謝と出典の案内です。法的なLICENSE/NOTICEの再配布に代わるものではありません。** 実際の使用版、Git SHA、Cargo.lock、推移依存、辞書・モデルのライセンスを別途確認します。掲載は、各上流作者によるCOSM-TAGGの推薦・承認・提携を意味しません。

## A. 現行COSM-TAGGに組み込んだライブラリ

以下は `COSM-TAGG@f5a9307` の `Cargo.toml` にoptional dependencyとして登録され、B-005でAdapter化されたものです。featureを有効にしないビルドでは含まれない場合があります。

| OSS | 開発元リンク | 使用目的 | 現状 |
|---|---|---|---|
| **infer** | https://github.com/bojand/infer | Magic byte形式推定 | 実装済み `adapter-infer` |
| **pulldown-cmark** | https://github.com/pulldown-cmark/pulldown-cmark | Markdown構造・位置追跡 | 実装済み `adapter-markdown` |
| **RustCrypto sha2** | https://github.com/RustCrypto/hashes | SHA-256ハッシュ | 実装済み `adapter-markdown` |
| **nom-exif** | https://github.com/mindeng/nom-exif | EXIF・メディア属性 | 実装済み `adapter-media` |
| **daachorse** | https://github.com/daac-tools/daachorse | 高速辞書フレーズ照合 | 実装済み `adapter-dict` |
| **aho-corasick** | https://github.com/BurntSushi/aho-corasick | 決定論的多パターン照合 | 実装済み `adapter-dict` |
| **zip** | https://github.com/zip-rs/zip2 | ZIP構造の安全な観測 | 実装済み `adapter-archive` |
| **tar** | https://github.com/alexcrichton/tar-rs | TAR構造の安全な観測 | 実装済み `adapter-archive` |
| **strsim** | https://github.com/rapidfuzz/strsim-rs | 文字列距離・表記揺れ候補（0.11.1, MIT, `186d59bb`） | 実装済み `adapter-fuzzy` (B-007) |
| **yake-rust** | https://github.com/quesurifn/yake-rust | 統計的キーフレーズ抽出（1.0.3, MIT, `af346ef7`） | 実装済み `adapter-yake` (B-007) |
| **pdf_oxide** | https://github.com/yfedoseev/pdf_oxide | PDFテキスト・論理座標抽出（0.3.78 crates.io; staged git `affb3356`, MIT OR Apache-2.0 + `NOTICE`, `legacy-crypto`/`md-5` 0.11.0 MIT OR Apache-2.0） | 実装済み `adapter-pdf` (B-007 / B-009) |
| **vibrato** | https://github.com/daac-tools/vibrato | オフライン日本語形態素解析（0.5.3, MIT OR Apache-2.0, `45c7570c`）+ `zstd` 0.13.6 (`BSD-3-Clause`; `zstd-sys` `BSD-3-Clause AND BSD-2-Clause`) | 実装済み `adapter-vibrato` (B-007) |
| **vaporetto** | https://github.com/daac-tools/vaporetto | 軽量オフライン日本語分割（0.7.0, MIT OR Apache-2.0, `ea801a5f`）+ `bccwj-suw_c1.0` (`364KB`, MIT OR Apache-2.0) | 実装済み `adapter-vaporetto` (B-011) |
| **quick-xml** | https://github.com/tafia/quick-xml | 安全なストリーミング XML/XHTML 抽出（0.42.0, MIT） | 実装済み `adapter-xml` (B-011) |
| **office_oxide** | https://crates.io/crates/office_oxide | Office文書（DOCX/XLSX/PPTX/DOC/XLS/PPT）論理抽出（0.1.17, MIT OR Apache-2.0） | 実装済み `adapter-office` (B-012) |
| **mail-parser** | https://github.com/stalwartlabs/mail-parser | オフライン EML/MIME メール解析（0.9.4, Apache-2.0 OR MIT） | 実装済み `adapter-mail` (B-012) |
| **image** | https://github.com/image-rs/image | 画像形式・解像度・色空間・透過抽出（0.25.10, MIT OR Apache-2.0） | 実装済み `adapter-image` (B-014) |
| **lofty** | https://github.com/Serial-ATA/lofty-rs | オフライン音声メタデータ/タグ抽出（0.22.4, MIT OR Apache-2.0） | 実装済み `adapter-audio` (B-015) |
| **FFmpeg / ffprobe** | https://ffmpeg.org/ | 外部CLIによる動画トラック解析・フレーム抽出（Debian 7.1.5, `--enable-gpl`、非リンク呼び出し） | 実装済み `adapter-video` (B-016) |
| **ONNX Runtime + Falconsai NSFW** | https://github.com/microsoft/onnxruntime / https://huggingface.co/onnx-community/nsfw_image_detection-ONNX | オフラインCPU NSFW分類（ORT 1.32.0 MIT / モデル `Apache-2.0`、`1ceb3c7f`） | 実装済み `adapter-nsfw` (B-016) |

### 外部辞書資産（コード非同梱・ローカル固定検証済）

| 辞書 | 配布元 | SHA-256（archive / `system.dic.zst`） | 著作権・NOTICE |
|---|---|---|---|
| **ipadic-mecab-2_7_0** | `daac-tools/vibrato` v0.5.0 release (`7,704,680 bytes`) | archive: `4764f983b7c3a9e1cb6a5ee945e00558efd812980e0dad61224f63ee3b0475d9` / dict: `82a6da70bb4a17be70f20ff44f650f9ad1d2b0b4fcb2f39c17fc797f92d0ab75` | NAIST + ICOT Free Software + LegalOn Technologies, Inc.。`COPYING` / `NOTICE`（BCCWJ CORE dataによるconnection id remapping注記）を保全 |

`pdf_oxide` の `NOTICE`（Adobe CMap/CID-to-Unicode & Glyph List [BSD-3-Clause]、Core 14 AFM font metrics notice、`TRADEMARKS.md`）を別途保全対象とします。

**重要：** ここでの「実装済み」はAdapterコードの存在とB-005の報告を意味し、全フォーマット対応、完全な安全隔離、正式COSM-OS/DB接続を意味しません。個々のライセンス原文・著作権表示は取得する固定revisionで確認し、必要に応じて別のthird-party noticesへ転記します。

## B. 新規PoC・今後の導入候補（現行本体には未組込）

以下にも感謝を申し上げますが、**まだCOSM-TAGGに組み込んだと主張しません。** 先に開発支援フォルダで原LICENSE、辞書・データ、依存、資源負荷を調査します。

| OSS / 作者・開発コミュニティ | 上流リポジトリ | 固定SHA（`dev_support` 取得済） | コードライセンス表示（個別確認状況） | Taggerへの期待／注意 |
|---|---|---|---|---|
| **PDF Oxide** | https://github.com/yfedoseev/pdf_oxide | `affb3356d5ea5640f6bb4af884955d0f712deb19` | `MIT OR Apache-2.0` + `NOTICE` | PDF抽出。Adobe CMap/Glyph List（BSD-3-Clause）、Core 14 AFM notice、TRADEMARKS.md を個別保持 |
| **Charabia / Meilisearch** | https://github.com/meilisearch/charabia | `bc63b9860434f06cf78b51bb0eab00aaefb69f15` | `MIT` | 多言語正規化。`default` feature が `lindera/embed-unidic`・`embed-ko-dic`・`jieba-rs` を引くため、`default-features = false` と辞書権利確認が必須 |
| **Lindera** | https://github.com/lindera/lindera | `d69797e4dea10be41563159a614c7b3acd4a1ee6` | `MIT` + 11種の `NOTICE.txt` | 日本語形態素解析（edition 2024）。IPADIC / UniDic / SudachiDict / CaboCha rule 等の権利は別途確認必須 |
| **Vibrato / daac-tools** | https://github.com/daac-tools/vibrato | `45c7570c240a2a4b1f03e1320a5dfd277c690e94` | `MIT OR Apache-2.0` | 日本語形態素解析。辞書データ未同梱・別途権利確認必須 |
| **Vaporetto / daac-tools** | https://github.com/daac-tools/vaporetto | `ea801a5fe05fb81d60339f88c7f739ca0cbd71ff` | `MIT OR Apache-2.0` | 軽量日本語分割の比較候補。モデル・辞書の権利は別途 |
| **keyword-tools / Aki** | https://github.com/akitenkrad/rs-keyword-tools | `ac87155939ecabff6c8e1cea16cf68a29873bfb6` | `MIT` | キーフレーズ抽出候補。同梱キーワードDB権利および `reqwest` / `vibrato` 依存要精査 |
| **yake-rust / Kyle Fahey** | https://github.com/quesurifn/yake-rust | `af346ef7c7336e899c6fec43e6448c34c928bd2f` | `MIT` | Rust実装のYAKE系候補 |
| **strsim-rs / RapidFuzz community** | https://github.com/rapidfuzz/strsim-rs | `186d59bb71c7797915f9113f86489c9a4bf4268a` | `MIT` | 文字列距離、表記揺れ候補 |
| **Xberg / Kreuzberg** | https://github.com/xberg-io/xberg | 未取得 | 未確認 | 統合文書解析の設計・部分クレート比較。全体採用は予定せず |
| **docling.rs / Docling community** | https://github.com/docling-project/docling.rs | 未取得 | 未確認 | 複雑文書・表・PDF構造解析の比較候補 |
| **gline-rs** | https://github.com/fbilhaut/gline-rs | 未取得 | 未確認 | 後工程の任意意味解析候補。現時点では小型AI関連を後回し |

### 辞書・モデル・追加データに関する注意

コード自体がMIT系であっても、**IPADIC、UniDic、SudachiDict、各種ONNXモデル、テストコーパス等のライセンスまでMITになるわけではありません**。事前承認なしの自動取得、LICENSE未確認の埋込、再配布条件の推測は行いません。取得後には元のLICENSE/NOTICE/著作権表示を保持します。必要に応じて `cargo deny check licenses` などで推移依存も検査します。

## Contact / 著作者・権利者からのご連絡

私たちは、作者の方からの著作権、ライセンス、帰属表示、著作者名、引用、名称表記、利用範囲などに関するご意見・申立てを**随時受け付けます**。

**できればX（旧Twitter）の [@ParticlesJapan](https://x.com/ParticlesJapan) へのメンションでご連絡ください。** リポジトリのGitHub Issuesはアクセス権限をお持ちの方に限って利用できます（現時点でprivateです）。個々の申立てを確認し、適切な修正、表示追加、採用停止等を検討します。

*We gratefully acknowledge the upstream authors. Rights holders are welcome to contact us about licensing, attribution or usage. If possible, please mention [@ParticlesJapan](https://x.com/ParticlesJapan) on X. No endorsement from upstream maintainers is implied.*

---

**License notice:** COSM-TAGG本体の **MIT + NO CLAUDE License (MITNC-1.0)**（`LicenseRef-MITNC-1.0`、`B-013` 以降整合）は、第三者の資産へ適用範囲を拡張しません。外部OSSそのものの著作権・ライセンス・NOTICE条件を必ず優先します。
