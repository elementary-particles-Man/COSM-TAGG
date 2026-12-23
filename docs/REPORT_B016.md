# COSM-TAGGER-B-016 実施報告 (REPORT_B016)

- **Work ID**: `COSM-TAGGER-B-016`
- **Status**: `PARTIAL`（実動画コンテナ解析・フレーム実抽出・NSFW ONNXモデル2種実取得＆比較・実画像/実動画フレームへのCPU実推論・全51テスト/`unshare -r -n`/Clippy 0警告完了。陽性NSFW評価資料によるTP/FN計測および`COSM-GPGPU` GPU経路は未実施）
- **Base Revision**: `3e013f74cf4fcd6ef8b9fec48f25db521bff2a17`

## 1. T-001〜T-003 動画実解析 & フレーム実抽出 (`adapter-video`)
- [`src/adapters/video_ffmpeg.rs`](../src/adapters/video_ffmpeg.rs): システム `ffmpeg/ffprobe 7.1.5`（Debian `--enable-gpl`）を**非リンク外部サブプロセス**として呼び出し（新規Cargo依存ゼロ、GPL配布境界明示）。
- 実測（[`tests/b016_video_and_nsfw_test.rs`](../tests/b016_video_and_nsfw_test.rs)）:
  - `sample.mp4`: `v_tracks=1, a_tracks=1, s_tracks=0, tag:title="COSM MP4 Video"`, **PNGフレーム2枚抽出 (`160x120`)**
  - `sample.mkv`: `v_tracks=1, a_tracks=1, s_tracks=0, tag:title="COSM MKV Video"`, **PNGフレーム2枚抽出 (`160x120`)**
  - `sample.webm`: `v_tracks=1, a_tracks=1, s_tracks=0, tag:title="COSM WebM Video"`, **PNGフレーム2枚抽出 (`160x120`)**
  - 抽出フレームはそのまま `ImageMetaAdapter` へ接続・検証済み。

## 2. T-004〜T-006 NSFWモデル実取得・比較・実CPU推論 (`adapter-nsfw`)
### モデル台帳（`/mnt/thpdoc/dev_support/oss-models/`）
| モデル | HF Revision | ファイル / 容量 | SHA-256 | ライセンス | ORT Load | CPU Infer | `sample.jpg` 結果 |
|---|---|---|---|---|---:|---:|---|
| **`onnx-community/nsfw_image_detection-ONNX`** (採用) | `1ceb3c7fe1e9f3f2507e6df577437f23a9149fd5` | `model.onnx` (`328M`) | `a4316a4fb750169ac4fcabaabee1fcbd982b0ee8c0cc63fe3e944954bb9a7d9c` | `Apache-2.0` (base: Falconsai) | `387.9 ms` | **`81.0 ms`** | `normal=0.9976, nsfw=0.0024` |
| `AdamCodd/vit-base-nsfw-detector` (比較) | `8587de998f441aac03fdd57a85d2e4cb808c7d64` | `model_quantized.onnx` (`85M`) | `432763a6899ebc418c55f784b98f90565e5fc694c778d2ffcb0294b12f6a7404` | `Apache-2.0` | `94.1 ms` | `178.4 ms` | `sfw=0.8580, nsfw=0.1420` |

### ランタイム比較
- `tract-onnx 0.21.10`: Optimum 由来 ViT ONNX グラフでロード/最適化・実行が `>120s` 停滞したため不採用（`Cargo.toml` から除去）。
- **`onnxruntime 1.32.0` (`CPUExecutionProvider`, `/mnt/thpdoc/dev_support/nsfw-ort-venv`)**: [`src/adapters/nsfw_ort.rs`](../src/adapters/nsfw_ort.rs) + [`scripts/nsfw_infer_ort.py`](../scripts/nsfw_infer_ort.py)（新規Cargo依存ゼロ・通信ゼロ・実行時DLゼロ）。
- **実推論結果（`unshare -r -n` 下）**:
  - `sample.jpg`: `load_ms=387.9`, `infer_ms=81.0`, `state=SafeCandidate`, `sfw=0.9976`, `nsfw=0.0024`（2回反復一致）
  - `sample.mp4` 抽出フレーム0: `infer_ms=78.8`, `frame_state=SafeCandidate`, `sfw=0.9997`, `nsfw=0.0003` → **部分解析時は `agg_partial=PartialFrameAnalysis`（動画全体のSFW確定禁止を実証）**

## 3. 回帰試験・オフライン・依存・Rollback
- `cargo test --offline --no-default-features`: **PASS `22`**, FAIL `0`, SKIP `0`
- `unshare -r -n cargo test --offline --all-features`: **PASS `51`** (17 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 + 3 B-011 + 2 B-011-ext + 3 B-012 + 3 B-013 + 1 B-014 + 2 B-015 + 2 B-016), FAIL `0`, SKIP `0`
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**
- 依存変更: **Rust新規クレート追加ゼロ**（`tract-onnx` も除外しクリーン維持）。`default = []` ゼロ依存コア維持。
- Rollback: `git revert HEAD` または `Cargo.toml` feature 無効化。

## 4. 残存 NOT_RUN / 次工程
- 合法な NSFW 陽性評価資料による TP/FP/FN 混同行列計測（本工程は陰性合成資料のみ検証）。
- `COSM-GPGPU` GPU 推論経路接続、アニメーションGIF/WebP複数フレーム連続NSFW推論、AVI/MPEG-TS/字幕トラック実fixture検証。
- 正式 COSM-OS/DB Authority 接続（`WAIT_UPSTREAM`）。
