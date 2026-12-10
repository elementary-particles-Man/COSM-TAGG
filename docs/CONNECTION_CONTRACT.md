# 接続契約台帳

## 成立している接続点

1. `inspect_bytes` / `inspect_reader`: caller が許可した byte列/read handle を受け、source anchor と optional OBJ-ID を保持する。
2. `sha256`: 実バイト列の hash を計算し、caller supplied expected hash があれば一致しない入力を拒否する。
3. `Vocabulary`: 既存 dictionary version（namespace/generation/revision）と既存 `TagPair` の projection だけを受ける。ID発行なし。
4. `Tagger::propose`: confirmed deterministic observation だけを候補化し、unknown label は件数として残す。confidence/max_tagsによる確定属性の破棄なし。
5. `AuthorityReadbackProvider` / `verify_readback`: 正式 OS/DB adapter を将来接続する型境界。readback の OBJ-ID と content hash を独立検証する。

## 成立していない接続

- COSM-OS Authority/OS API: BLOCKED（正式 API/契約の実体が今回の target/parent read scope にない）。
- COSM-DB/TUFF-DB persistent index: BLOCKED（Tagger から DB を正本化しない契約を維持）。
- Tag search -> OBJ-ID -> original readback E2E: BLOCKED（adapter/runtime が未接続）。`verify_readback` の supplied readback 単体試験のみ PASS。
- FMC/DataID/SECID/S/N/J mutation: NOT_APPLICABLE to deterministic proposal slice、実装していない。
- Semantic claims/negation/condition/contradiction: NOT_RUN。Semantic Tagger の責務であり EX-01 の deterministic parser に重複実装していない。
- Relay: FORBIDDEN / NOT_USED。

正式接続が承認された場合も、候補生成と正式適用を別工程にし、readback/hash/世代検証なしに PASS としない。

## V3正式仕様確認後の接続境界（EXEC-003）

### 正本と派生物

- 正式なObject Tag関連付けは `Current FMC.Tag[]` の `(GroupID:u32, TagID:u32)[]`。
- `Tag DB` は `(GroupID, TagID) -> DataID集合` の派生索引であり、正本ではない。
- Tag DBの再構築論理は `TOD -> DataID -> Current FMC -> FMC.Tag[]`。再構築権能と通常Subjectの検索可視範囲を混同しない。
- Tag辞書は独立したDataID管理の3N正本Object。GroupID/TagIDの採番・再利用はTaggerの責務ではない。

### COSM-TAGGから正式OS/DBへの予定境界

1. Taggerは実バイトから決定論的な観測と、供給された既存辞書IDの候補を生成する。
2. 外部の承認済みadapterが、callerのSubject Authorityを検査したうえで正式ObjectRef `(FS_UUID, DataID:u64)` とCurrent FMCを読み出す。
3. adapter側が `Current FMC.Tag[]` または認可済みTagQuery結果を返す。Tag DBの直接書込みは行わない。
4. 原本readbackとcontent hashの照合を行う。現行 `verify_readback` はSHA-256を検証するが、V3原典から正式content-hashフィールド／ABIは未確定である。
5. 正式適用・FMC/TOD publication・永続化・再起動整合性はOS/DB側の権限経路で実施する。Taggerは候補生成に留まる。

### ID・表現の非統合

- 現行 `SourceEvidence.object_id: Option<u64>` はopaque参照であり、正式 `(FS_UUID, DataID)` ではない。
- `DataID`、OBJ-ID、TagID、GroupID、辞書ID、SemanticTagSet要素を同一化しない。
- `SemanticTagSet:u16[]` とCanonical `TagPair`の射影は原典で未決のため実装しない。
- `BasisFormat` と `Format:u8`の対応も未決のため、現在の形式判定結果を正式BASIS属性へ自動適用しない。

### EXEC-003判定

- V3正本契約の確認: `PASS`
- 実行可能な正式adapterの確認: `BLOCKED`
- Native Tag検索、ObjectRef readback、原本hash一致、永続化・再起動: `BLOCKED / NOT_RUN`
- 代替Mock、架空Authority、親OS/DB変更: 実施しない。
