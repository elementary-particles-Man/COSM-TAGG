# COSM-OS `THANKS.md` 統括引継ぎ情報（COSM-TAGG B-011）

親リポジトリ `COSM-OS` は直接変更せず、統括側で `THANKS.md` へ転記するための確定情報のみ整理します。

## COSM-TAGG 本体ライセンス（B-013 正式本文整合済）
- `COSM-TAGG/LICENSE`: **MIT + NO CLAUDE License (MITNC-1.0)**（`SPDX-License-Identifier: LicenseRef-MITNC-1.0`, `Copyright (c) 2026 THP Labs (sole proprietorship)`, SHA-256 `ebadb4fd5e6420cc5498a59bfe8cf27472b005476760ae58561975ca1e5842b8`）。親 `COSM-OS/LICENSE` より無改変転記。既存のMIT許諾の遡及的取消しは主張せず、第三者OSSの原ライセンスはそのまま保全。

## 組み込み済み外部 OSS（optional feature）

| ライブラリ / 開発元 | 版 / 固定参照 | 原ライセンス | 用途 |
|---|---|---|---|
| **infer** (`bojand/infer`) | `0.16` | MIT | Magic byte 形式推定 (`adapter-infer`) |
| **pulldown-cmark** (`pulldown-cmark/pulldown-cmark`) | `0.13` | MIT | Markdown 構造・位置 (`adapter-markdown`) |
| **sha2** (`RustCrypto/hashes`) | `0.10` | MIT OR Apache-2.0 | SHA-256 (`adapter-markdown`) |
| **nom-exif** (`mindeng/nom-exif`) | `2.5` (`Cargo.lock 2.8.1`) | MIT | EXIF・メディア属性 (`adapter-media`) |
| **daachorse** (`daac-tools/daachorse`) | `1.0` | MIT OR Apache-2.0 | Double-Array Trie 照合 (`adapter-dict`) |
| **aho-corasick** (`BurntSushi/aho-corasick`) | `1.1` | Unlicense OR MIT | 多パターン照合 (`adapter-dict`) |
| **zip** (`zip-rs/zip2`) | `2.2` (`Cargo.lock 2.6.1`) | MIT | ZIP 構造観測 (`adapter-archive`) |
| **tar** (`alexcrichton/tar-rs`) | `0.4` | MIT OR Apache-2.0 | TAR 構造観測 (`adapter-archive`) |
| **strsim** (`rapidfuzz/strsim-rs`) | `0.11.1` (`186d59bb`) | MIT | 文字列類似度 (`adapter-fuzzy`) |
| **yake-rust** (`quesurifn/yake-rust`) | `1.0.3` (`af346ef7`) | MIT | 統計的キーフレーズ抽出 (`adapter-yake`) |
| **pdf_oxide** (`yfedoseev/pdf_oxide`) | `0.3.78` (`affb3356` git) | MIT OR Apache-2.0 + `NOTICE` | PDF テキスト・論理座標 (`adapter-pdf`) |
| **md-5** (`RustCrypto/hashes`) | `0.11.0` | MIT OR Apache-2.0 | `pdf_oxide` RC4 読取用 (`legacy-crypto`) |
| **vibrato** (`daac-tools/vibrato`) | `0.5.3` (`45c7570c`) | MIT OR Apache-2.0 | オフライン日本語形態素解析 (`adapter-vibrato`) |
| **vaporetto** (`daac-tools/vaporetto`) | `0.7.0` (`ea801a5f`) | MIT OR Apache-2.0 | 軽量オフライン日本語分割 (`adapter-vaporetto`) |
| **quick-xml** (`tafia/quick-xml`) | `0.42.0` | MIT | ストリーミング XML/XHTML (`adapter-xml`) |
| **office_oxide** | `0.1.17` | MIT OR Apache-2.0 | Office文書論理抽出 (`adapter-office`) |
| **mail-parser** (`stalwartlabs/mail-parser`) | `0.9.4` | Apache-2.0 OR MIT | オフライン EML/MIME 解析 (`adapter-mail`) |
| **image** (`image-rs/image`) | `0.25.10` | MIT OR Apache-2.0 | 画像寸法・色空間・透過 (`adapter-image`) |
| **lofty** (`Serial-ATA/lofty-rs`) | `0.22.4` | MIT OR Apache-2.0 | オフライン音声メタデータ/タグ (`adapter-audio`) |
| **FFmpeg / ffprobe** (external CLI) | `7.1.5` | GPL (`--enable-gpl`, 非リンク) | 動画トラック解析・フレーム抽出 (`adapter-video`) |
| **ONNX Runtime** + **Falconsai NSFW ONNX** | `1.32.0` / `1ceb3c7f` | MIT / Apache-2.0 | オフラインCPU NSFW推論 (`adapter-nsfw`) |
| **zstd** / **zstd-sys** | `0.13.6` / `2.2.0+zstd.1.6.0` | `BSD-3-Clause` / `BSD-3-Clause AND BSD-2-Clause` | 辞書展開（C FFI 含む） |

## 外部辞書・第三者 NOTICE
- **ipadic-mecab-2_7_0**（`daac-tools/vibrato` v0.5.0 release, archive SHA-256 `4764f983...`, dict SHA-256 `82a6da70...`）: NAIST + ICOT Free Software + LegalOn Technologies, Inc.（BCCWJ CORE data connection id remapping 注記を保持）
- **pdf_oxide `NOTICE`**: Adobe CMap / Glyph List (BSD-3-Clause), Core 14 AFM font metrics notice, `TRADEMARKS.md`

## 権利者・著作者からの連絡窓口
- X（旧Twitter）: [@ParticlesJapan](https://x.com/ParticlesJapan)（日英併記・随時受付）
