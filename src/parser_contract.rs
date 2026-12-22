use std::io::{Read, Seek};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// 原本の参照位置（Byte Range）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ByteSpan {
    pub start: usize,
    pub end: usize,
}

impl ByteSpan {
    pub fn checked_new(start: usize, end: usize, total_len: usize) -> Option<Self> {
        if start <= end && end <= total_len {
            Some(Self { start, end })
        } else {
            None
        }
    }
}

/// 解析器の識別子・Revision・Feature構成
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserMeta {
    pub parser_id: &'static str,
    pub revision: &'static str,
    pub feature_set: &'static str,
}

/// 解析状態の厳密な分離（T-001）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseState {
    Confirmed,
    Unknown,
    Undetermined,
    Corrupted,
    Unsupported,
    ResourceLimitExceeded,
    ParserFailure,
}

/// 資源・境界制限（T-002）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceLimits {
    pub max_input_bytes: usize,
    pub max_read_bytes: usize,
    pub max_depth: usize,
    pub max_results: usize,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 16 * 1024 * 1024,
            max_read_bytes: 16 * 1024 * 1024,
            max_depth: 32,
            max_results: 4096,
        }
    }
}

/// 共通観測結果（OSS固有型を露出しない）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedObservation {
    pub meta: ParserMeta,
    pub state: ParseState,
    pub source_sha256_hex: Option<String>,
    pub attributes: Vec<(String, String)>,
    pub spans: Vec<(String, ByteSpan)>,
}

/// 許可済み Read + Seek 入力境界
pub trait ReadSeek: Read + Seek {}
impl<T: Read + Seek> ReadSeek for T {}

/// Distinguishes whether a parser's `spans` labels represent semantic/content terms
/// or structural/role markers (e.g. `"heading"`, `"query"`).
/// Prevents structural role labels from leaking into semantic tag candidates without
/// using string blacklists (COSM-TAGGER-B-010 T-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanKind {
    Content,
    Role,
}

/// 決定論的 Parser 委託契約
pub trait ParserContract {
    fn meta(&self) -> ParserMeta;
    fn span_kind(&self) -> SpanKind {
        SpanKind::Content
    }
    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation;
}

/// unwind 可能な panic のみを隔離するラッパー（OOM/abort/timeout 隔離とは称さない）
pub fn run_isolated_slice<P: ParserContract>(
    parser: &P,
    input: &[u8],
    limits: &ResourceLimits,
) -> NormalizedObservation {
    let meta = parser.meta();
    if input.len() > limits.max_input_bytes {
        return NormalizedObservation {
            meta,
            state: ParseState::ResourceLimitExceeded,
            source_sha256_hex: None,
            attributes: Vec::new(),
            spans: Vec::new(),
        };
    }

    match catch_unwind(AssertUnwindSafe(|| parser.parse_slice(input, limits))) {
        Ok(obs) => obs,
        Err(_) => NormalizedObservation {
            meta,
            state: ParseState::ParserFailure,
            source_sha256_hex: None,
            attributes: vec![("isolation".to_string(), "panic_caught".to_string())],
            spans: Vec::new(),
        },
    }
}
