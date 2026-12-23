# COSM-TAGGER-B-015 実施報告 (REPORT_B015)

- **Work ID**: `COSM-TAGGER-B-015`
- **Status**: `PARTIAL`（`adapter-audio` 実装・実MP3/FLAC/WAV/OGG解析、実JPEG/WebP画像解析、合成動画MP4/MKV/WebMの`ffprobe`基準確認、全49テスト/`unshare -r -n`/Clippy 0警告完了。**動画フレーム抽出・Rust動画コンテナAdapter・NSFW専用ONNX分類器の実推論は未導入のため完了主張せず `BLOCKED`/`NOT_RUN` として明示**）
- **Base Revision**: `3873d00e283b75de8f8efb4e7e37a7bdbc7caae4`

## 1. 実マルチメディア fixture（`/mnt/thpdoc/dev_support/tagger-b015-fixtures/`）
`ffmpeg` により 100% 合法な合成 fixture（計 `120KB`, `SHA256SUMS` 保存）を生成:
- 音声: `sample.mp3`, `sample.flac`, `sample.wav`, `sample.ogg`
- 動画: `sample.mp4` (`h264/aac 160x120 10fps 0.50s`), `sample.mkv` (`h264/aac 0.523s`), `sample.webm` (`vp8/vorbis 0.503s`)
- 画像: `sample.jpg` (`32x24 Rgb8`), `sample.webp` (`32x24 Rgb8`)

## 2. T-002 音声解析 Adapter (`adapter-audio`)
- [`src/adapters/audio_lofty.rs`](../src/adapters/audio_lofty.rs): `lofty 0.22.4`（`MIT OR Apache-2.0`, Pure Rust, 4クレート追加のみ）。
- 実測結果（[`tests/b015_audio_media_test.rs`](../tests/b015_audio_media_test.rs)）:
  - `sample.mp3`: `Mpeg`, `549ms`, `44100Hz`, `1ch`, title=`"COSM Audio Title"`
  - `sample.flac`: `Flac`, `500ms`, `44100Hz`, `1ch`, title=`"COSM FLAC Title"`
  - `sample.wav`: `Wav`, `500ms`, `44100Hz`, `1ch`, title=`"COSM WAV Title"`
  - `sample.ogg`: `Vorbis`, `500ms`, `44100Hz`, `1ch`, title=`"COSM OGG Title"`
- 空入力 → `Unsupported`、破損入力 → `Corrupted`（0 panic）。

## 3. T-004 実 JPEG / WebP 画像検証
- `sample.jpg`: `Jpeg`, `32x24`, `Rgb8`（`Confirmed`）
- `sample.webp`: `WebP`, `32x24`, `Rgb8`（`Confirmed`）

## 4. T-003 / T-005 / T-006 未実施・BLOCKED 項目（厳密報告）
- **NSFW 専用 ONNX 分類器の実推論**: `/mnt/thpdoc/dev_support` に `*.onnx` / NSFW 重みは存在せず、`onnxruntime` も未導入。**契約定義のみで実装完了と偽らず、`NOT_RUN / BLOCKED` として明示**（B-014 `nsfw_contract.rs` の非SFW既定契約は維持）。
- **動画フレーム抽出・MKV/WebM/AVI/MPEG-TS Rust コンテナ解析**: `ffprobe` 基準値取得済みだが、Rust コンテナ/フレームデコード実装は次工程。

## 5. 回帰試験・オフライン・依存・Rollback
- `cargo test --offline --no-default-features`: **PASS `22`**, FAIL `0`, SKIP `0`
- `unshare -r -n cargo test --offline --all-features`: **PASS `49`** (17 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 + 3 B-011 + 2 B-011-ext + 3 B-012 + 3 B-013 + 1 B-014 + 2 B-015), FAIL `0`, SKIP `0`
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**
- 依存追加: `lofty 0.22.4`, `lofty_attr 0.11.1`, `ogg_pager 0.7.2` (`MIT OR Apache-2.0`), `data-encoding 2.11.1`。`default = []` ゼロ依存コア維持。
- Rollback: `git revert HEAD` または `Cargo.toml` feature 無効化。
