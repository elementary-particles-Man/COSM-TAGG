# COSM-TAGGER-B-013 実施報告 (REPORT_B013)

- **Work ID**: `COSM-TAGGER-B-013`
- **Status**: `PARTIAL`（`MITNC-1.0` 正式本文整合、`6/6` Key Hits 実証、実インメモリ DOCX 抽出、`ISO-2022-JP` メール復号、全45テスト/`unshare -r -n`/Clippy 0警告完了。実XLSX/PPTX/DOC/XLS/PPT/EPUBコーパス、`Lindera`/`Charabia` 比較、`cargo-deny` バイナリ導入は未実施）
- **Head Before**: `96f65603702a74f1a1f870d8102253174f8e01ed`

## 1. T-001 COSMライセンス不整合是正（`MITNC-1.0`）
- 親 `/mnt/thpdoc/Develop/COSM-OS/LICENSE` に正式本文 **`MIT + NO CLAUDE License (MITNC-1.0)`**（`SPDX-License-Identifier: LicenseRef-MITNC-1.0`, `Copyright (c) 2026 THP Labs (sole proprietorship)`）が存在することを確認。
- 無改変で `COSM-TAGG/LICENSE` へ整合（SHA-256: `ebadb4fd5e6420cc5498a59bfe8cf27472b005476760ae58561975ca1e5842b8`）。
- `Cargo.toml` を `license-file = "LICENSE"` へ更新し、`README.md` / `ACKNOWLEDGEMENTS.md` / `docs/THANKS_HANDOFF_B011.md` を整合。
- **適用境界**: 本整合は `B-013` コミット以降に適用し、既存の MIT 許諾の遡及的取消しは主張しない。外部 OSS・辞書・モデルはそれぞれの原ライセンスをそのまま維持。

## 2. T-002 日本語解析 + 直接辞書照合の統合 (`6/6` 実証)
- B-012 の同一文（期待値不変）を `run_pipeline` で `vibrato`/`vaporetto` + **`DeterministicDictAdapter`（原文への直接トライ照合）** 併用で実行:
  - `vibrato + dict`: **`6 / 6` Confirmed**（`"データタガー"` 内の `"データ"` を捕捉）
  - `vaporetto + dict`: **`6 / 6` Confirmed**
  - 複合語 `"データタガー"` も `UnresolvedCandidate` として**情報損失ゼロで保持**（`compound_preserved=true`）。

## 3. T-004 実インメモリ DOCX 検証 & T-006 `ISO-2022-JP` メール検証
- **実 DOCX**（`zip` で最小 OOXML `.docx` をメモリ生成し `OfficeOxideAdapter` で解析）:
  - `state=Confirmed`, `office_format=Docx`, `extracted_char_count=41`, `macros_executed=false`, `spans=[]`（論理座標と原本ByteRange分離）。
- **`ISO-2022-JP` + `multipart/alternative` メール**:
  - `state=Confirmed`, `body_text_bytes=9`（`"テスト"` UTF-8復号）, `header_trust=unverified_email_header`, `attachments_executed=false`。

## 4. 回帰試験・オフライン・依存変更・Rollback
- `cargo test --offline --no-default-features`: **PASS `21`**, FAIL `0`, SKIP `0`
- `unshare -r -n cargo test --offline --all-features`: **PASS `45`** (16 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 + 3 B-011 + 2 B-011-ext + 3 B-012 + 3 B-013), FAIL `0`, SKIP `0`
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**
- 依存変更: なし（`license-file = "LICENSE"` 変更のみ）。`default = []` ゼロ依存コア維持。
- Rollback: `git revert HEAD`

## 5. 未解決事項・次工程
- 実 XLSX/PPTX/DOC/XLS/PPT/ODT/ODS/ODP・EPUB・非整形式 HTML コーパス検証。
- `Lindera 7.4.2` / `Charabia 0.10.0`（`default-features = false`）の隔離PoC比較。
- `cargo-deny` バイナリ導入。
- 正式 COSM-OS/DB Authority・BASIS属性接続（`WAIT_UPSTREAM`）。
