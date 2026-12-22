# EX-00 資産台帳

対象: `COSM-TAGGER-EXEC-001` / `EX-00`, `EX-01`

| 資産 | 固定 revision / hash | 状態 | 今回の扱い |
|---|---|---|---|
| COSM-TAGG | `230ae607b4f141de03b633b42ebd9fd6208cc91a` | 初期 commit | 本 repository の実装基点 |
| COSM-OS main | `7b03cf9f651e4b16ffb4d953a0aa1a682adc4511` | remote 読戻し済み | gitlink は変更しない |
| COSM-OS feature worktree | `f5caeffcac0bfd6d59f431591cc1ce9aa9cf0898` | dirty | 既存変更を保全、書込み禁止 |
| 旧 `tuff-tagger` | `7a88f2e5cd2c804d1040bdc19316e98f81078f79` | GitHub 読取・隔離 test 済み | 機構のみ再利用、無条件復元/mergeなし |
| 依頼記載の旧 branch ref | `2bf84be7a846b776d00e04d584875e40ac0f5830` | docs commit、Tagger treeなし | 旧実装の基点には不使用 |
| Tagger3 handoff | `COSM-Docs@5b9f70a74cf0466e06c25fdf791452ea3f033999` | 読取済み | 調査・設計整理として参照 |
| TUFF-DB | `b5d2be1682a8da3fcc7c721f2221e38753b94263` | local clean | 正本ではなく実装局所資料 |
| 共通 AGENTS/SKILLS | Rev.2、2026-11-28配置 | 読取済み | 依頼文 Rev.3は未反映として差分記録 |
| ADMIN-004研究資料 | Google Drive document `1MbvD6ZHASP-7FsUsVWonRT1IxF1G-77SCjAcI0ckpfY` / revision `AIABs581UdaEt6Z1dTlXjcFF7DuFEqHcHveQZOIDKnGt5G9xO6400ltkYi4iLCxdPZz0mEe-SuL77Q-NokGTRwHQKaZLyfMbueYMy1c_6zw` | 参照資料として読取済み | `docs/ADMIN_004_INHERITANCE.md` に責任境界・後工程接続候補を記録。正式仕様・実装開始条件にはしない |
| `deep-research-report (11).md` | local path 未発見 | NOT_READ | 依頼記載名のみ、内容を推測しない |
| `deep-research-report (12).md` | local path 未発見 | NOT_READ | 依頼記載名のみ、内容を推測しない |

## 再利用区分

- 再利用: `TagPair` の `repr(C)` u32+u32、BTreeMap による既存辞書照合、Unicode lowercase と空白/`_`/`-` の正規化、同一表記の衝突拒否、決定論的整列。
- 新規実装: 実バイト形式判定、内部構造検証、JSON parser、SQLite header 検証、MP4 track 判定、JPEG EXIF marker 判定、SHA-256、source anchor/hash、dictionary generation、Authority readback verifier、benchmark。
- 不採用: 旧 `ModelAdapter`、confidence threshold、`max_tags` truncation、永続化、Authority/DB 書込み、AI/LLM、外部 crate。

---

## B-006 取得済み外部OSS開発支援資産台帳 (`COSM-TAGGER-B-006`)

格納先: `/mnt/thpdoc/dev_support/oss-sources/`（合計容量: `150M`、マニフェスト: `/mnt/thpdoc/dev_support/oss-sources/OSS_SOURCE_MANIFEST.tsv`）
取得方式: `GIT_LFS_SKIP_SMUDGE=1 git clone --no-tags --depth 1 --single-branch --filter=blob:none` 後、固定SHAで detached HEAD 化（辞書・モデル自動取得なし、既存worktree変更なし）。

| リポジトリ | 上流URL | 固定SHA | 容量 | Crate version / edition / MSRV | コードLicense表示 | 辞書・データ・推移依存・NOTICE確認状況 |
|---|---|---|---|---|---|---|
| `charabia` | https://github.com/meilisearch/charabia.git | `bc63b9860434f06cf78b51bb0eab00aaefb69f15` | `6.4M` | `0.10.0` / `2021` / - | `MIT` (`LICENSE`) | **要注意**: `default` feature が `lindera` (`5.1.0`, `embed-unidic`/`embed-ko-dic`) と `jieba-rs` (`0.10.3`) を有効化。採用時は `default-features = false` と辞書権利の個別確認が必須 |
| `vibrato` | https://github.com/daac-tools/vibrato.git | `45c7570c240a2a4b1f03e1320a5dfd277c690e94` | `1.3M` | `0.5.3` / `2021` / `1.88` | `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`) | 辞書データ未同梱。外部辞書（IPADIC/UniDic等）のライセンス・SHA-256固定が必要 |
| `rs-keyword-tools` | https://github.com/akitenkrad/rs-keyword-tools.git | `ac87155939ecabff6c8e1cea16cf68a29873bfb6` | `968K` | `2.1.0` / `2021` / `1.88` | `MIT` (`LICENSE`) | **要注意**: 同梱 scored keyword DB の出典・権利未確認。`keyword-tools/Cargo.toml` が `reqwest` と `vibrato` に直接依存（オフライン化要確認） |
| `yake-rust` | https://github.com/quesurifn/yake-rust.git | `af346ef7c7336e899c6fec43e6448c34c928bd2f` | `1.2M` | `1.0.3` / `2021` / - | `MIT` (`LICENSE`, `python/LICENSE`) | Pure Rust（`regex`, `streaming-stats`, `hashbrown`, `segtok`, `levenshtein`, `indexmap`, `itertools`）。推移依存ライセンス個別監査は未実施 |
| `strsim-rs` | https://github.com/rapidfuzz/strsim-rs.git | `186d59bb71c7797915f9113f86489c9a4bf4268a` | `344K` | `0.11.1` / `2021` / `1.56` | `MIT` (`LICENSE`) | 依存最小の文字列類似度ライブラリ。推移依存確認は軽量 |
| `vaporetto` | https://github.com/daac-tools/vaporetto.git | `ea801a5fe05fb81d60339f88c7f739ca0cbd71ff` | `1.4M` | `0.7.0` / `2021` / `1.88` | `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`) | 軽量日本語分割の比較候補。モデル・辞書の権利は別途確認必要 |
| `pdf_oxide` | https://github.com/yfedoseev/pdf_oxide.git | `affb3356d5ea5640f6bb4af884955d0f712deb19` | `109M` | `0.3.79` / `2021` / `1.92` | `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`) | **NOTICE要保持**: Adobe CMap/CID-to-Unicode & Glyph List (BSD-3-Clause), Core 14 AFM font metrics notice, `TRADEMARKS.md`, C++ binding同梱 `nlohmann/json` (MIT)。Rust以外のバインディング用LICENSEも多数存在 |
| `lindera` | https://github.com/lindera/lindera.git | `d69797e4dea10be41563159a614c7b3acd4a1ee6` | `30M` | `7.4.2` / `2024` / `1.89` | `MIT` (`LICENSE`) | **NOTICE要保持**: 11種の `NOTICE.txt` を含む（`ipadic`, `ipadic-neologd`, `unidic` [BSD/GPL/LGPL], `unidic-csj`, `unidic-cwj`, `sudachidict` [Apache-2.0 + UniDic由来BSD表記], `jumandic`, `ko-dic`, `cc-cedict`, `jieba`, `lindera-dependency` [CaboCha `normalizer.rule` BSD]） |

### 既存資産の再利用状況
- 再利用（変更なし）: `COSM-TAGG` B-005 実装（`src/parser_contract.rs`, `src/adapters/*`, `Cargo.lock` 98 packages）、`/mnt/thpdoc/dev_support/TAGGER_OSS_EVALUATION.md`、`/mnt/thpdoc/dev_support/TAGGER_OSS_POC_RESULTS.md`、`/mnt/thpdoc/dev_support/TAGGER_OSS_POC_SUPPLEMENT.md`、`/mnt/thpdoc/dev_support/tagger_b003_poc_preserved`。
- 重複clone回避: `/mnt/thpdoc/dev_support` 全体を事前スキャンし、優先8候補がいずれも未取得であることを確認した上で新規隔離フォルダ `oss-sources/` へ1回のみ取得。
