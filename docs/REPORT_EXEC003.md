# COSM-TAGGER-EXEC-003 実行報告

## Status

`PARTIAL`: V3原典の取得・確認とAuthority境界の限定は成立した。実行可能な正式adapter、ObjectRef変換、Native readback runtimeは現物確認できず、残存BLOCKEDはその境界に限定した。実装・API・依存・親COSM-OSは変更していない。

- `head_before`: `1712be4df473db2e4275e42c9a775b1d5f6952b9`
- `head_after`（V3契約台帳コミット）: `5a86b16adf333afbe503994cae4c484f65b27bda`
- `report_commit`: この報告・証跡自体は後続の証跡コミットで固定する
- 親観測HEAD: `7b03cf9f651e4b16ffb4d953a0aa1a682adc4511`（origin/main）、作業中feature worktreeはdirtyのまま保全

## 新たに確認した正式契約

- ObjectへのTag関連付けの正本は `Current FMC.Tag[]`。
- `Tag DB` は `(GroupID, TagID) -> DataID集合` の派生索引であり、全損時は `TOD -> DataID -> Current FMC -> FMC.Tag[]` から再構築する。
- Tag辞書は独立したDataID管理の3N正本Object。GroupID/TagIDはNever-Reuse。
- System Reserved `0x00000000..0x00000FFF`、Default Semantic `0x00001000..0x00007FFF`、User Free `0x80000000`開始、`HUMAN_NAME=0x0000100C`を確認。
- Taggerは既存辞書から整数Tagを選択する無権限workerであり、ID発行、SECID変更、N/J書込み、Authority昇格を行わない。
- 正式Object identityは `(FS_UUID, DataID:u64)`。現行Taggerのopaque `u64 OBJ-ID`とは別空間である。
- `SemanticTagSet:u16[]` とCanonical `TagPair (u32,u32)=8byte`の射影・共存方式は原典で未決。`BasisFormat` と `Format:u8`の対応も未決。

## Adapter現物確認

COSM-TAGGには `AuthorityReadbackProvider` traitとhash/OBJ-ID検証関数のみが存在する。親 `origin/main`、登録TUFF-DB `402ac150...`、登録TUFF-OS-BAREMETAL `5a2c881...`の読み取り範囲に、正式Current FMC/Tag[]読戻し、Subject Authority付きTagQuery、ObjectRef変換、Native readback、永続化・再起動fixtureへ接続する実行可能adapterは見つからなかった。

したがって、残存BLOCKEDは以下に限定する。

1. `(FS_UUID, DataID)`を受ける承認済みRust adapter/API/ABI。
2. Subject Authorityを維持したCurrent FMC.Tag[]／TagQuery readback。
3. opaque OBJ-IDとの正式対応、原本content hashのreadback契約。
4. Native runtimeおよび永続化・再起動の隔離fixture。

架空Authority、代替Mock、DataIDとOBJ-IDの同一化、SemanticTagSetとTagPairの無断射影は行っていない。

## 検証

- 原典3件の取得・revision・対象section記録: PASS
- `git diff --check`: PASS
- 新規JSON/JSONL構文検証: PASS
- Rust回帰: NOT_RUN（Rustコード変更なし。EXEC-002の14/14結果を新規実測と称さず継承）
- Native Authority readback / persistence restart: BLOCKED / NOT_RUN
- Relay / RAG: 未使用

## 次の実行可能境界

上流から承認済みadapter、ObjectRef変換、Authority-filtered Current FMC/Tag[] readback、content-hash契約、隔離fixtureが供給された場合に限り、既存 `AuthorityReadbackProvider` 接続点を利用してNative Tag検索、原本hash一致、権限境界、永続化・再起動を検証する。ADMIN-004追加統合は引き続き後工程とする。
