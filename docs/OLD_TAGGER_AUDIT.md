# 旧 Tagger 監査

## 対象

- Repository: `elementary-particles-Man/COSM-OS`
- Implementation commit: `7a88f2e5cd2c804d1040bdc19316e98f81078f79`
- Path: `tuff-tagger`
- Supplied branch ref `2bf84be7a846b776d00e04d584875e40ac0f5830` は docs commit で、`tuff-tagger` tree は存在しなかった。

## 観測

- `Cargo.toml`: Rust 2021、外部 dependency なし、crate `tuff-os-tagger`。
- `src/lib.rs`: `TagPair` は `repr(C)` の `u32 + u32` で 8 bytes。
- `Vocabulary`: BTreeMap で existing labels/aliases を照合し、empty/duplicate/ambiguous を拒否。
- `normalize_label`: lowercase と whitespace/underscore/hyphen の separator 畳み込み。
- `ModelAdapter`: 外部推論境界を型として受けるが、旧実装は推論/永続化/Authorityを実装しない。
- `Tagger::select`: confidence、重複排除、整列、`max_tags` truncation、unknown/invalid counters を持つ。
- 旧 source tree は `Cargo.toml`、`README.md`、`src/lib.rs` の3ファイルのみ。
- 旧 root に `LICENSE`/`COPYING` は確認できず、旧 Cargo.toml に license field はない。旧コードを verbatim port せず、今回の crate は新規 MIT repository として独立管理する。

## 実測

read-only temporary clone を `7a88f2e5...` に detached checkout し、次を実行した。

```text
cargo test --manifest-path tuff-tagger/Cargo.toml --offline
6 passed; 0 failed
doc-tests: 0 passed; 0 failed
```

## 再利用判断

再利用したのはデータ表現・lookup normalization・collision rejection・deterministic ordering の機構だけ。confidence/max_tags は今回の確定属性契約に反するため不採用。旧 source の無条件 checkout/merge/reset/restore は行っていない。
