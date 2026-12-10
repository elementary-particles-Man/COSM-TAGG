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
