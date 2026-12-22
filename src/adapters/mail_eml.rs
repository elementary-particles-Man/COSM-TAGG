use mail_parser::{MessageParser, MimeHeaders};

use crate::parser_contract::{
    NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits, SpanKind,
};

/// Safe offline EML / MIME mail adapter backed by `mail-parser` (0.9, MIT OR Apache-2.0).
///
/// - Zero network access, zero external image/link fetching, zero attachment execution.
/// - Email header claims (`Subject`, `From`, `To`, `Date`) are explicitly marked
///   `header_trust=unverified_email_header` so they are never conflated with authenticated truth.
pub struct MailParserAdapter;

impl ParserContract for MailParserAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "mail-parser",
            revision: "0.9",
            feature_set: "adapter-mail",
        }
    }

    fn span_kind(&self) -> SpanKind {
        SpanKind::Role
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        if input.is_empty() {
            return NormalizedObservation {
                meta,
                state: ParseState::Unsupported,
                source_sha256_hex: None,
                attributes: vec![("reason".to_string(), "empty_input".to_string())],
                spans: Vec::new(),
            };
        }

        let Some(msg) = MessageParser::default().parse(input) else {
            return NormalizedObservation {
                meta,
                state: ParseState::Corrupted,
                source_sha256_hex: None,
                attributes: vec![("error".to_string(), "mail_parse_failed".to_string())],
                spans: Vec::new(),
            };
        };

        let mut attributes = vec![
            ("header_trust".to_string(), "unverified_email_header".to_string()),
            ("attachments_executed".to_string(), "false".to_string()),
            ("external_links_followed".to_string(), "false".to_string()),
        ];

        if let Some(subject) = msg.subject() {
            attributes.push(("subject".to_string(), subject.to_string()));
        }
        if let Some(from) = msg.from().and_then(|a| a.first()).and_then(|f| f.address()) {
            attributes.push(("from".to_string(), from.to_string()));
        }
        if let Some(to) = msg.to().and_then(|a| a.first()).and_then(|t| t.address()) {
            attributes.push(("to".to_string(), to.to_string()));
        }
        if let Some(date) = msg.date() {
            attributes.push(("date_rfc3339".to_string(), date.to_rfc3339()));
        }

        let body_len = msg.body_text(0).map(|b| b.len()).unwrap_or(0);
        attributes.push(("body_text_bytes".to_string(), body_len.to_string()));

        let att_count = msg.attachment_count();
        attributes.push(("attachment_count".to_string(), att_count.to_string()));
        let mut limit_exceeded = body_len > limits.max_read_bytes || att_count > limits.max_results;

        for idx in 0..att_count.min(limits.max_results) {
            if let Some(att) = msg.attachment(idx) {
                let name = att.attachment_name().unwrap_or("unnamed");
                let size = att.contents().len();
                if size > limits.max_read_bytes {
                    limit_exceeded = true;
                }
                attributes.push((
                    format!("attachment_{idx}"),
                    format!("name={name};bytes={size}"),
                ));
            }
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
            spans: Vec::new(),
        }
    }
}
