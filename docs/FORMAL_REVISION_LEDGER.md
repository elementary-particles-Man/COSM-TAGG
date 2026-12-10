# 正式仕様 revision 台帳

## 確認済み

- 親 `COSM-OS/main` の登録後 HEAD は `7b03cf9f651e4b16ffb4d953a0aa1a682adc4511`。
- `origin/main` の登録直前 baseline は `6c9af85744b1de2aed1553f4378b9cf8d13130b8`。
- `TUFF-DB` README は、TUFF-DB 自体を truth source とせず、authoritative state は TUFF-FS/TUFF-Core committed metadata に残すと定義している。
- 親 `tuff-core/src/tag_manager.rs` は `u16 -> u16` の cache と chunk mutation を含むが、今回の Tagger はこれを呼ばず、u16 SemanticTagSet と Canonical u32+u32 TagPair を統合しない。

## 未確認・採用しないもの

- COSM-TAGG の正式 Basis 定義、SemanticTagSet、Canonical TagPair の最新正式仕様 revision は、対象 repository と親 `origin/main` の確認範囲では見つからなかった。
- Tagger3 handoff は自らを正式設計改訂・採用決定・実装完了の証明ではないと定義しているため、提案を正式仕様へ昇格していない。
- `deep-research-report (11).md` / `(12).md` は local path がなく、内容・hash・license を未確認のまま採用していない。
- 親の current feature に未追跡で存在する後日作成文書は、既存 dirty worktree のユーザー変更として保全し、今回の正式正本には採用していない。

## 実装上の境界

今回の crate は「既存辞書 projection を入力として候補を生成する deterministic hosted slice」としてのみ実装した。正式 Authority、OBJ persistence、FMC/DataID/SECID/S/N/J、BASIS更新は未接続であり、仕様を推測していない。

## COSM-TAGGER-EXEC-003 V3原典確認

### 取得した原典

| 原典 | revision / 取得状態 | 対象箇所 |
|---|---|---|
| [【V3】TUFF-OS総合基本設計書](https://docs.google.com/document/d/1ZxSCcm2FHj6rjQo4GXATxggqDgMxHE0g/edit) | V3.0、Google Drive revision `AHj4eMQPqnmqRcriIJZVqu6Rvm4uVurACdnyEWPG4taFRlOKeNdAmDBiyuEvG4uNXcHtC9VlgByT19w10Ta8aISYiMVXmNnkJig`、270段落、読取済み | §8 Tag Dictionary / Tag DB、§9 Open Authority |
| [【V3】TUFF-OS総合詳細設計書](https://docs.google.com/document/d/1nMMOBZ0xrUsVXrfyQNlz_d8McKN2GYEO/edit) | V3.0、Google Drive revision `AIABs5-rEOlxsfn3-ah_WUtEQq_7_XftYB8eCQ76chfRlxlBVxVU1tlvQzSXDlGRP6XxVfSeJrgSvjF0zZRLhXoKWRv1tHnM8Gw`、741段落、読取済み | §13 Tag Dictionary / Tag DB / Tagger、§16 Native接続境界、§19受入シナリオ |
| [TUFF-Tag 開発基本設計書](https://docs.google.com/document/d/1mXZmrVrxP3IJflB19RSdou0MzArgiiQK/edit) | Rev.0.7-Draft、Google Drive revision `AIABs59dJdNMDMeKJTqgM_MBh_QCEfk77wlJtvdbQ4tnCfoTY9bO0S93OoSrlhHsAfiPVm7u0MM4E2WszCuPMKRBxBi7VJh-x7E`、348段落、読取済み | §4 BASIS、§5 SemanticTagSet / 正規Tag Pair、§6辞書 / Tag DB |

### V3原典から確認できた契約

- `GroupID:u32` と `TagID:u32` の `TagPair` は8byte固定整数ペアである。
- `Current FMC.Tag[]` がObjectへのTag関連付けの正本であり、`Tag DB` は `(GroupID, TagID) -> DataID集合` の派生転置索引である。
- Tag辞書は独立した `DataID` 管理の3N永続正本Objectであり、Group-local辞書とTag関連付けを混同しない。
- `GroupID` / `TagID` はNever-Reuse。System Reserved `0x00000000..0x00000FFF`、Default Semantic `0x00001000..0x00007FFF`、User Free開始 `0x80000000`、`HUMAN_NAME=0x0000100C` を確認した。
- Tag DB全損時の論理再構築順序は `TOD -> DataID -> Current FMC -> FMC.Tag[] -> derived index`。通常Subjectへ全DataIDを公開する走査APIではない。
- Taggerは既存辞書から整数Tagを選択する無権限workerであり、辞書採番、SECID変更、N/J書込み、Authority昇格を行わない。
- Object identityは `(FS_UUID, DataID:u64)`、存在正本は `TOD[DataID] -> Current FMC Locator`。`DataID`はNever-Reuseである。
- `BasisDataType:u8 -> Format:u8 -> SemanticTagSet:u16[]` の三段分類と、`GroupID:u32 + TagID:u32` の正規TagPairは併記された別契約である。
- `SemanticTagSet:u16[]` と8byte正規TagPairの相互変換・共存方式は原典自身が未決 `[R]` としており、独断で射影しない。
- TUFF-Tag保有コードはRust。LLMはTUFF-OS通常プロセスシーケンスに入れず、候補結果はAuthorityでも正本更新でもない。

### 実コードとの照合と残存BLOCKED

- COSM-TAGGには `AuthorityReadbackProvider` trait と supplied readbackのOBJ-ID/hash検証関数があるが、OS/DBへ接続するadapterではない。
- 現行 `SourceEvidence.object_id: Option<u64>` はopaqueな接続点であり、正式な `(FS_UUID, DataID:u64)` と同一化しない。
- `origin/main` の親COSM-OS、登録済みTUFF-DB gitlink `402ac150b57602fd13059666eb5372602fc217f9`、登録済みTUFF-OS-BAREMETAL gitlink `5a2c881f439a40f2e80236c94c297ba201e1a37c` の読み取り範囲に、Taggerから正式Current FMC/Tag DBへ接続するRust adapter、具体ABI、Native readback runtimeは見つからなかった。
- `TagQuery` は詳細設計上の論理面として確認できるが、実行可能なAPI、Subject Authority付きの可視DataID絞り込み、Current FMC読戻し、原本content hash読戻し、永続化・再起動fixtureは未供給である。
- 親の `u16` 系 `tag_manager` は別のcache/mutation責務であり、V3の`SemanticTagSet`やCOSM-TAGGのCanonical `TagPair`へ接続しない。

したがって、Authority接続の残存BLOCKEDは「正式adapter/runtimeと、opaque OBJ-IDを正式ObjectRefへ結ぶ契約が未供給」という境界に限定する。12基本意味軸の完全ID表、BasisFormatとFormat:u8の対応、SemanticTagSet射影、正式content hash readback契約も未確定のため、今回の実装・ID発行・API変更は行わない。
