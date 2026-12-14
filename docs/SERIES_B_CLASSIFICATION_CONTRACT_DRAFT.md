# 系列B 分類契約・OSS委託境界ドラフト (SERIES_B_CLASSIFICATION_CONTRACT_DRAFT)

- **Work ID**: `COSM-TAGGER-B-004`
- **対象**: `elementary-particles-Man/COSM-TAGG` 系列B（`admin_004`: `DEFERRED_INTEGRATION`, 系列A: `WAIT_UPSTREAM`）

## 1. 原典回収済み正式契約 (`FORMAL_REVISION_LEDGER.md` 継承)
- `TagPair`: `GroupID:u32` + `TagID:u32`（8byte固定整数ペア、Never-Reuse）。
- 予約帯域: System Reserved `0x00000000..0x00000FFF`, Default Semantic `0x00001000..0x00007FFF`, User Free開始 `0x80000000`, `HUMAN_NAME=0x0000100C`。
- 三段分類: `BasisDataType:u8 -> Format:u8 -> SemanticTagSet:u16[]` と正規 `TagPair` の併記契約。
- 権限境界: Taggerは既存辞書から整数Tagを選択する無権限worker。`Current FMC.Tag[]` が正本、`Tag DB` は派生転置索引。

## 2. 未解決契約（推測・独断制定禁止）
- 12基本意味軸の完全ID表
- `BasisFormat` と `Format:u8` の完全対応表
- `SemanticTagSet:u16[]` と 8byte 正規 `TagPair` の相互変換・共存方式（原典 `[R]` 未決）
- 正式 content hash readback 契約および Authority adapter/runtime

## 3. OSS委託・RustTagger統合契約案 (`T-005`)
- **Parser境界**: `ParserId`, `Revision`, `FeatureSet` を観測結果に必須付与し、OSS固有型を公開契約へ露出しない。
- **入力境界**: 許可済み `Read + Seek` ハンドル、原本SHA-256、`SourceAnchor` / `Range<usize>` をTagger側で管理・再検証する。
- **状態区別**: Magic識別と内部構造妥当性を分離し、`Unknown` / `Undetermined` / `Corrupted` / `Unsupported` を明確に区別する。
- **失敗隔離**: サイズ・深度・メモリ・時間上限と `catch_unwind` により、Worker異常終了時も他処理・原本へ影響させない。

## 4. B-005 実装開始可能範囲 (`T-006`)
正式ID未確定でも着手可能な決定論的コア範囲：
1. `ParserContract` trait・境界ガード（サイズ/深度/panic隔離）
2. `infer` + `pulldown-cmark` (`into_offset_iter`) による `PageIndex2GPT` 互換 Source Map 観測器
3. `nom-exif` による `Read + Seek` メディア属性観測器
4. `daachorse` / `aho-corasick` による決定論的辞書候補照合器
5. `zip` / `tar` の安全走査ガード
