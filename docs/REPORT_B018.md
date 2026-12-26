# COSM-TAGGER-B-018 実施報告 (REPORT_B018)

- **Work ID**: `COSM-TAGGER-B-018`（指揮官上限下の自律硬化実装）
- **Status**: `PASS`（Glimmer B-017 監査指摘の実装反映・回帰試験・`unshare -r -n`・Clippy 0警告すべて完了。外部依存・上流待ち項目は従来の `NOT_RUN`/`WAIT_UPSTREAM` を維持）
- **Base Revision**: `b99d500ea5c6550c725dd7e856650bde6312ee6b`

## 1. 実装した硬化項目
1. **[`src/adapters/video_ffmpeg.rs`](../src/adapters/video_ffmpeg.rs)**:
   - `/usr/bin/ffprobe`・`/usr/bin/ffmpeg` の絶対パス優先解決（`PATH` ハイジャック耐性）。
   - `read_bounded` による stdout/stderr 上限読取（OOM 防止）。
   - `is_vfr_ratio`: `u128` 交差乗算による有理数 FPS 比較（`30/1 == 60/2` 誤判定解消、`0/0` 安全処理）。
   - `split_png_frames`: PNG magic + 12バイト `IEND` トレーラー境界分割。
   - `truncated = bounded > 0 && frames.len() >= bounded` 修正。
2. **[`scripts/nsfw_infer_ort.py`](../scripts/nsfw_infer_ort.py) & [`src/adapters/nsfw_ort.rs`](../src/adapters/nsfw_ort.rs)**:
   - `PIL.Image.MAX_IMAGE_PIXELS = 64_000_000`（圧縮爆弾対策）。
   - `--serve` 起動時の**実行時モデル SHA-256 検証**（不一致時は即起動拒否 `model_sha256_mismatch`）。
   - `parse_json_f32`: 空白許容・`NaN`/`Infinity`/不正指数拒否の厳密化。
3. **[`tests/b018_hardening_test.rs`](../tests/b018_hardening_test.rs)**:
   - 有理数 VFR 比較、`-` 先頭パス拒否、`parse_json_f32` 異常系、不正モデル SHA-256 拒否を自動検証。

## 2. 回帰試験・オフライン・依存・Rollback
- `cargo test --offline --no-default-features`: **PASS `22`**, FAIL `0`, SKIP `0`
- `unshare -r -n cargo test --offline --all-features`: **PASS `55`** (17 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 + 3 B-011 + 2 B-011-ext + 3 B-012 + 3 B-013 + 1 B-014 + 2 B-015 + 2 B-016 + 2 B-017 + 2 B-018), FAIL `0`, SKIP `0`
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**
- 依存変更: なし（ゼロ依存コア維持）。Rollback: `git revert HEAD`。
