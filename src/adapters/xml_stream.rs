use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::parser_contract::{
    ByteSpan, NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits,
};

/// Safe streaming XML/XHTML adapter backed by `quick-xml` (0.42.0, MIT).
///
/// - Zero external entity expansion, zero DTD fetch, zero script/style execution.
/// - Enforces `ResourceLimits::max_depth` and `ResourceLimits::max_results`.
/// - Emits only non-empty text content spans (`SpanKind::Content`) with raw UTF-8 byte ranges.
pub struct QuickXmlAdapter;

impl ParserContract for QuickXmlAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "quick-xml",
            revision: "0.42.0",
            feature_set: "adapter-xml",
        }
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        let mut reader = Reader::from_reader(input);
        reader.config_mut().trim_text(false);

        let mut buf = Vec::new();
        let mut depth = 0usize;
        let mut max_seen_depth = 0usize;
        let mut element_count = 0usize;
        let mut in_ignored_block = false;
        let mut root_name: Option<String> = None;
        let mut spans = Vec::new();
        let mut limit_exceeded = false;

        loop {
            let start_pos = reader.buffer_position() as usize;
            match reader.read_event_into(&mut buf) {
                Ok(Event::Eof) => break,
                Ok(Event::Start(e)) => {
                    depth = depth.saturating_add(1);
                    max_seen_depth = max_seen_depth.max(depth);
                    element_count = element_count.saturating_add(1);
                    if depth > limits.max_depth || element_count > limits.max_results {
                        limit_exceeded = true;
                        break;
                    }
                    let name = e.name().as_ref().to_lowercase();
                    if root_name.is_none() {
                        root_name = Some(name.clone());
                    }
                    if name == "script" || name == "style" {
                        in_ignored_block = true;
                    }
                }
                Ok(Event::End(e)) => {
                    let name = e.name().as_ref().to_lowercase();
                    if name == "script" || name == "style" {
                        in_ignored_block = false;
                    }
                    depth = depth.saturating_sub(1);
                }
                Ok(Event::Empty(e)) => {
                    element_count = element_count.saturating_add(1);
                    if element_count > limits.max_results {
                        limit_exceeded = true;
                        break;
                    }
                    if root_name.is_none() {
                        root_name = Some(e.name().as_ref().to_lowercase());
                    }
                }
                Ok(Event::Text(e)) => {
                    if in_ignored_block {
                        buf.clear();
                        continue;
                    }
                    let end_pos = reader.buffer_position() as usize;
                    let raw: &str = e.as_ref();
                    {
                        let trimmed = raw.trim();
                        if !trimmed.is_empty() {
                            if spans.len() >= limits.max_results {
                                limit_exceeded = true;
                                break;
                            }
                            if let Some(sp) = ByteSpan::checked_new(start_pos, end_pos, input.len())
                            {
                                spans.push((trimmed.to_string(), sp));
                            }
                        }
                    }
                }
                Err(err) => {
                    return NormalizedObservation {
                        meta,
                        state: ParseState::Corrupted,
                        source_sha256_hex: None,
                        attributes: vec![("error".to_string(), err.to_string())],
                        spans,
                    };
                }
                _ => {}
            }
            buf.clear();
        }

        let mut attributes = vec![
            ("element_count".to_string(), element_count.to_string()),
            ("max_depth".to_string(), max_seen_depth.to_string()),
            ("text_span_count".to_string(), spans.len().to_string()),
        ];
        if let Some(root) = root_name {
            attributes.push(("root_element".to_string(), root));
        }

        NormalizedObservation {
            meta,
            state: if limit_exceeded {
                ParseState::ResourceLimitExceeded
            } else {
                ParseState::Confirmed
            },
            source_sha256_hex: None,
            attributes,
            spans,
        }
    }
}
