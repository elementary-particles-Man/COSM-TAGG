# COSM-TAGGER-B-014 実施報告 (REPORT_B014)

- **Work ID**: `COSM-TAGGER-B-014`
- **Status**: `PARTIAL`（現行マルチメディア棚卸し、`adapter-image` 実装・PNG/GIF/BMP/TIFF実検証、`src/nsfw_contract.rs` ゼロ依存契約、`nom-exif 2.8.1` LICENSE直接確認、全47テスト/`unshare -r -n`/Clippy 0警告完了。動画/音声コンテナ専用Adapter（`lofty`/`Symphonia`）・映像フレーム抽出・NSFW分類モデル実評価は後工程）
- **Base Revision**: `a8a48cf06804e122a22460254f99d2530c14e820`

## 1. T-001 現行マルチメディア実装棚卸し
- **形式識別**: コア `src/lib.rs`（PNG/JPEG/MP4/JSON/SQLite）+ `adapter-infer` (`infer 0.16`)。
- **EXIF**: `adapter-media` (`nom-exif 2.8.1`)。`Cargo.toml` metadata は `license=None` だったが、キャッシュ済み `LICENSE` 原文で **`MIT License` (`Copyright (c) 2024 Min Deng`)** を直接確認。
- **NSFW**: 既存リポジトリ内に NSFW/SFW 実装参照なし（`NO_NSFW_REFS_IN_COSM_TAGG`）。本工程で契約モジュールのみゼロ依存実装。

## 2. T-003 画像解析拡張 (`adapter-image`)
- [`src/adapters/image_meta.rs`](../src/adapters/image_meta.rs): `image 0.25.10`（`MIT OR Apache-2.0`）。
- 実インメモリ検証（PNG / GIF / BMP / TIFF、8x6 `Rgba8`, `has_alpha=true`, `content_analysis=metadata_only_no_ai`）全件 PASS。
- 破損PNG → `Corrupted`、未知入力 → `Unsupported`、寸法上限超過（`max_dimension=4`） → `ResourceLimitExceeded`。

## 3. T-005 NSFW判定基盤（非SFW既定契約）
- [`src/nsfw_contract.rs`](../src/nsfw_contract.rs)（ゼロ依存、`#![forbid(unsafe_code)]`）を実装。
- ハード不変条件:
  - フレーム未解析 / 0フレーム → `Undetermined`（**絶対に `SafeCandidate` にしない**）
  - 部分フレーム解析 / `Undetermined` 混在 → `PartialFrameAnalysis`（**動画全体のSFW確定禁止**）
  - 1フレームでも `NsfwCandidate` → 動画全体を `NsfwCandidate`
  - AI/ONNXモデル未導入時は `ModelUnavailable`。正式TagID発行・権限変更経路なし。

## 4. 回帰試験・オフライン・依存・Rollback
- `cargo test --offline --no-default-features`: **PASS `22`**, FAIL `0`, SKIP `0`
- `unshare -r -n cargo test --offline --all-features`: **PASS `47`** (17 unit + 6 B-005 + 4 B-007 + 3 B-008 + 2 B-009 + 3 B-010 + 3 B-011 + 2 B-011-ext + 3 B-012 + 3 B-013 + 1 B-014), FAIL `0`, SKIP `0`
- `cargo clippy --offline --all-features --tests -- -D warnings`: **0 warnings**
- 依存変更: `image 0.25.10`（optional feature `adapter-image`, default features により `gif`, `image-webp`, `qoi`, `ravif`, `exr` 等49クレート lock 追加）。`default = []` ゼロ依存コアは維持。
- Rollback: `git revert HEAD` または `Cargo.toml` feature 無効化。

## 5. 残存 NOT_RUN / 後工程
- 音声メタデータ（`lofty` / `Symphonia`）・動画コンテナ（MKV/WebM/AVI/MPEG-TS）・字幕トラック・フレーム抽出基盤。
- NSFW 非生成型分類器モデル評価（`small_ai_deferred: true`）。
- 正式 COSM-OS/DB Authority 接続（`WAIT_UPSTREAM`）。
