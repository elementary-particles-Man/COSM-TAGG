# ADMIN-004 継承・後工程接続台帳

対象 WORK_ID: `COSM-TAGGER-EXEC-002`  
対象 repository: `elementary-particles-Man/COSM-TAGG`  
基準 HEAD: `9ef826ff4e38dd433d3e5518ca0229ad0b36739d`

## 資料の読取状態

- 資料: [既存LLM活用極小bit AI通信研究](https://docs.google.com/document/d/1MbvD6ZHASP-7FsUsVWonRT1IxF1G-77SCjAcI0ckpfY/edit)
- Google Drive document ID: `1MbvD6ZHASP-7FsUsVWonRT1IxF1G-77SCjAcI0ckpfY`
- 取得タイトル: `既存LLM活用極小bit AI通信研究`
- 取得 revision: `AIABs581UdaEt6Z1dTlXjcFF7DuFEqHcHveQZOIDKnGt5G9xO6400ltkYi4iLCxdPZz0mEe-SuL77Q-NokGTRwHQKaZLyfMbueYMy1c_6zw`
- 取得時点の段落数: `506`
- 状態: `READ_AS_REFERENCE_ONLY`

資料は、既存LLMの英語語彙・フレーズ資産、辞書検索、可逆圧縮、Merkle DAG、
Boundary-Aware Tokenizer、PHOTON、GPU高速化を将来候補として比較している。
資料自身も、THP-TCP、PIG、Tagger、PHの内部ソースは外部から取得できず未確認としている。
資料中の性能値・採用候補・AI独自意味体系は、COSMの正式仕様、Authority、受入判定、または
今回の実装許可へ昇格させない。

## 責任境界と接続候補

| 境界 | ADMIN-004から継承する接続候補 | COSM-TAGGの現行扱い |
|---|---|---|
| PIG | 原本、解像度、部分取得、可逆圧縮、供給 | `SourceAnchor` / `SourceEvidence` の入力源候補。原本の生成・変更・保存はしない |
| THP-TCP | AI間通信、辞書交換、差分伝達 | 通信層を実装せず、Taggerの候補を通信ID・Token IDへ変換しない |
| Tagger | 分類、形式・表記の正規化、既存辞書照合、候補生成 | 現行の決定論RustTaggerを維持。正式適用、ID発行、AI意味体系の形成はしない |
| BRG | 根拠、事実、仮説、認識状態、矛盾等の管理 | `TagCandidate` / `ProposalSet` は将来の根拠接続候補。BRGの状態機構を重複実装しない |
| OS/DB | 正式仕様に基づく永続化、認可、適用、readback | `AuthorityReadbackProvider` は接続点のみ。正式adapter未確認のため接続しない |
| PH/PHOTON | AI実行、推論入力、協働、学習 | EX-01ではLLMを起動しない。PHOTON直接接続は後工程 |
| GPGPU | 共通演算の物理高速化 | SIMD/ASM/GPGPU最適化は後工程。今回の既存実装を変更しない |

## 辞書・証拠・候補の接続要件

### Vocabulary / 共通辞書 Projection

将来の共通辞書Projectionは、現行 `Vocabulary` の既存辞書照合境界へ接続する。
`DictionaryVersion` の namespace、generation、revision、hash は、それぞれ独立した値として
保持し、辞書間の同表記異義、世代不一致、revision/hash不一致を暗黙に統合しない。
既存 `TagPair { group_id: u32, tag_id: u32 }` は供給された既存IDの射影に限り、
TaggerがGroupID/TagIDや辞書IDを発行・変更しない。現在の公開APIを変更せず、共通辞書の
実体・正式revision・hashが提示されるまで接続を開始しない。

### SourceAnchor / SourceEvidence

`SourceAnchor` と `SourceEvidence` は、PIGの原本または許可された部分取得を検証する接続候補である。
現行実装のsource ID、offset、length、SHA-256、任意のopaque OBJ-IDを保全する。
SHA-256原本hashと将来のBLAKE3 CID／Merkle DAG参照は別フィールド・別責務とし、相互変換や
同一化をしない。派生索引や通信参照だけから原本属性を確定しない。

### TagCandidate / ProposalSet

`TagCandidate` と `ProposalSet` は、確定可能な観測からの候補生成結果としてBRGへ渡す候補であり、
正式な事実・主張・推論・否定・条件・矛盾の確定結果ではない。OS/DBの永続化、認可、正式適用は
Taggerの外側に置く。候補生成と正式適用、意味確定とOBJ保存条件を混同しない。

## 後工程へ延期する項目

以下はADMIN-004の接続候補として台帳化するが、今回の開始条件・完了条件にはしない。

- PIG/THP-TCP共通辞書資産
- FST / Double-Array Aho-Corasick
- Wavelet Tree / Wavelet Matrix / Rank / Select / Access
- FSST / OnPair16、および圧縮状態での照合・集合演算
- PIG部分取得と原本検証、Merkle DAG共有参照・差分取得
- 複数語意味単位と意味関係、AI自律名前空間
- PHOTON境界考慮型Tokenizer直接接続
- COSM-GPGPU共通演算高速化
- 圧縮状態演算、DAG参照、AI独自意味体系

## 今回の判定と禁止事項

- T-001（ADMIN-004継承記録）: `PASS`
- 追加統合: `DEFERRED`。既存EX-00/EX-01成果の再実装・API変更・依存追加は行わない。
- ADMIN-004資料の性能値は、今回のCOSM-TAGG実測値へ混入させない。
- 独立圧縮エンジン、辞書、DAGストレージ、Tokenizer bridge、推論エンジン、RAG、Relayは実装・起動しない。
- 正式COSM-OS/DB Authority adapter、Basis定義、SemanticTagSetの正式revisionが確認できないため、
  T-002の正式接続は `BLOCKED`。このBLOCKEDは追加研究統合ではなく、既存の正式接続契約の欠如による局所判定である。

