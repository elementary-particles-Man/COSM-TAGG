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
