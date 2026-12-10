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
