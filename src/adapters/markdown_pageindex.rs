use crate::parser_contract::{ByteSpan, NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits, SpanKind};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use sha2::{Digest, Sha256};

pub struct PageIndexMarkdownAdapter;

impl ParserContract for PageIndexMarkdownAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "pulldown-cmark",
            revision: "0.13",
            feature_set: "adapter-markdown",
        }
    }

    fn span_kind(&self) -> SpanKind {
        SpanKind::Role
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        let text = match std::str::from_utf8(input) {
            Ok(s) => s,
            Err(_) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Corrupted,
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), "invalid_utf8".to_string())],
                    spans: Vec::new(),
                };
            }
        };

        let mut hasher = Sha256::new();
        hasher.update(input);
        let sha_hex = format!("{:x}", hasher.finalize());

        let mut spans = Vec::new();
        let mut in_code_block = false;
        let mut in_heading = false;
        let mut heading_start = 0usize;

        for (event, range) in Parser::new(text).into_offset_iter() {
            match event {
                Event::Start(Tag::CodeBlock(_)) => in_code_block = true,
                Event::End(TagEnd::CodeBlock) => in_code_block = false,
                Event::Start(Tag::Heading { .. }) if !in_code_block => {
                    in_heading = true;
                    heading_start = range.start;
                }
                Event::End(TagEnd::Heading(_)) if in_heading => {
                    in_heading = false;
                    if spans.len() >= limits.max_results {
                        return NormalizedObservation {
                            meta,
                            state: ParseState::ResourceLimitExceeded,
                            source_sha256_hex: Some(sha_hex),
                            attributes: Vec::new(),
                            spans,
                        };
                    }
                    if let Some(span) = ByteSpan::checked_new(heading_start, range.end, input.len()) {
                        spans.push(("heading".to_string(), span));
                    }
                }
                _ => {}
            }
        }

        NormalizedObservation {
            meta,
            state: ParseState::Confirmed,
            source_sha256_hex: Some(sha_hex),
            attributes: vec![("heading_count".to_string(), spans.len().to_string())],
            spans,
        }
    }
}
