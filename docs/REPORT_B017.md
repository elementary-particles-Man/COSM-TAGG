# COSM-TAGGER-B-017 実施報告 (REPORT_B017)

- **Work ID**: `COSM-TAGGER-B-017`
- **Status**: `PARTIAL`（常駐ORT推論セッション `OrtNsfwSession` 実装、MP4連続フレーム＋アニメーションGIF連続フレーム実推論、MOV/AVI/MPEG-TS/字幕付きMKV実検証、`-` 先頭パス拒否ガード、全53テスト/`unshare -r -n`/Clippy 0警告完了。**合法な成人NSFW陽性評価資料による混同行列計測・RustネイティブORT（`ort`クレート）・`COSM-GPGPU` GPU経路は未実施**）
- **Base Revision**: `47d9b4d08222d4ee511346d811a92b1272566582`

## 1. T-003 常駐推論セッション (`OrtNsfwSession`) & T-005 連続動画・アニメーションGIF推論
- [`scripts/nsfw_infer_ort.py`](../scripts/nsfw_infer_ort.py) に `--serve` JSONL モードを追加し、[`src/adapters/nsfw_ort.rs`](../src/adapters/nsfw_ort.rs) に `OrtNsfwSession`（起動時1回ロード、逐次再利用、`Drop` 時に子プロセス回収）を実装。
- 実測（[`tests/b017_session_and_media_test.rs`](../tests/b017_session_and_media_test.rs), `unshare -r -n` 下）:
  - モデルロード（1回のみ）: **`414.8 ms`**
  - `sample.mp4` 連続3フレーム: 計 **`228.2 ms`**（`76.1 ms/frame`）
  - `sample_anim.gif` 連続3フレーム: 計 **`177.2 ms`**（`59.1 ms/frame`）
  - **E2E合計（起動＋ロード＋ffmpeg抽出＋6回ONNX推論＋IPC）: `1,098 ms`**
  - 部分動画判定: `PartialFrameAnalysis`（動画全体のSFW確定禁止）

## 2. T-006 動画形式・字幕トラック拡張
- `sample.mov`: `v=1, a=1, s=0` (`Confirmed`)
- `sample.avi`: `v=1, a=1, s=0` (`Confirmed`)
- `sample.ts`: `v=1, a=2, s=0` (`Confirmed`)
- `sample_sub.mkv`: **`v=1, a=1, s=1`**（埋込 SRT 字幕トラック識別 `Confirmed`）
- [`src/adapters/video_ffmpeg.rs`](../src/adapters/video_ffmpeg.rs) に `-` 先頭パス拒否ガードを追加（CLIオプションインジェクション対策）。

## 3. T-002 / T-004 / T-007 残存項目（厳密報告）
- **NSFW陽性評価・混同行列 (`TP/FP/TN/FN`)**: 合法に事前ラベル付けされた成人NSFW陽性評価資料がローカル未配置のため `BLOCKED / NOT_RUN`。陰性合成資料のみの検証を精度保証とは報告しない。
- **Rustネイティブ `ort` クレート連携**: 現行隔離Python ORT経路を保持したまま次工程候補として維持。
- **`COSM-GPGPU` GPU経路**: `WAIT_UPSTREAM`。

## 4. T-001 Glimmer 独立監査指摘（`task-565`）
- **修正済 (HIGH)**: `video_ffmpeg.rs` での `-` 先頭パス拒否ガード、`OrtNsfwSession::drop` での `kill()+wait()` 回収。
- **次工程へ記録 (CRITICAL/HIGH)**: `Command::output()` のタイムアウト付与・ストリーミング読み取り化、`ffmpeg`/`ffprobe` 絶対パス固定、モデル SHA-256 実行時検証、`PIL.Image.MAX_IMAGE_PIXELS` 設定、PNG `IEND`/CRC検証、`parse_json_f32` の空白許容/厳密化、`r_frame_rate` vs `avg_frame_rate` 有理数比較。

## 4. 回帰試験・オフライン・依存・Rollback
- `cargo test --offline --no-default-features`: **PASS `22`**, FAIL `0`, SKIP `0`
- `unshare -r -n cargo test --offline --all-features`: **PASS `53`** (17 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 + 3 B-011 + 2 B-011-ext + 3 B-012 + 3 B-013 + 1 B-014 + 2 B-015 + 2 B-016 + 2 B-017), FAIL `0`, SKIP `0`
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**
- 依存変更: **なし**（ゼロ依存コア維持）。Rollback: `git revert HEAD`
