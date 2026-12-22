use std::io::Cursor;

use office_oxide::{Document, DocumentFormat};

use crate::parser_contract::{
    NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits, SpanKind,
};

/// Safe Office document adapter backed by `office_oxide` (0.1.17, MIT OR Apache-2.0).
///
/// Supports DOCX, XLSX, PPTX, DOC, XLS, PPT in-memory without temp files.
/// Zero macro, formula, or external-link execution.
/// Logical document coordinates are strictly separated from raw byte ranges (`spans` is empty).
pub struct OfficeOxideAdapter;

impl ParserContract for OfficeOxideAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "office_oxide",
            revision: "0.1.17",
            feature_set: "adapter-office",
        }
    }

    fn span_kind(&self) -> SpanKind {
        SpanKind::Role
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        // Fast magic check: ZIP OOXML (PK\x03\x04) or OLE2 CFB (\xD0\xCF\x11\xE0)
        let is_zip = input.starts_with(b"PK\x03\x04");
        let is_cfb = input.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
        if !is_zip && !is_cfb {
            return NormalizedObservation {
                meta,
                state: ParseState::Unsupported,
                source_sha256_hex: None,
                attributes: vec![("reason".to_string(), "not_office_container".to_string())],
                spans: Vec::new(),
            };
        }

        let candidates: &[DocumentFormat] = if is_zip {
            &[
                DocumentFormat::Docx,
                DocumentFormat::Xlsx,
                DocumentFormat::Pptx,
            ]
        } else {
            &[
                DocumentFormat::Doc,
                DocumentFormat::Xls,
                DocumentFormat::Ppt,
            ]
        };

        let mut last_err = String::new();
        let mut opened: Option<Document> = None;
        for &fmt in candidates {
            match Document::from_reader(Cursor::new(input.to_vec()), fmt) {
                Ok(d) => {
                    opened = Some(d);
                    break;
                }
                Err(err) => {
                    last_err = err.to_string();
                }
            }
        }
        let doc = match opened {
            Some(d) => d,
            None => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Corrupted,
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), last_err)],
                    spans: Vec::new(),
                };
            }
        };

        let format = format!("{:?}", doc.format());
        let markdown = doc.to_markdown();
        let char_count = markdown.chars().count();
        let truncated = char_count > limits.max_read_bytes;

        let mut attributes = vec![
            ("office_format".to_string(), format),
            ("coordinate_space".to_string(), "logical_office_ir".to_string()),
            ("extracted_char_count".to_string(), char_count.to_string()),
            ("macros_executed".to_string(), "false".to_string()),
            ("external_links_followed".to_string(), "false".to_string()),
        ];
        if truncated {
            attributes.push(("partial_extraction".to_string(), "true".to_string()));
        }

        NormalizedObservation {
            meta,
            state: if truncated {
                ParseState::ResourceLimitExceeded
            } else if char_count == 0 {
                ParseState::Undetermined
            } else {
                ParseState::Confirmed
            },
            source_sha256_hex: None,
            attributes,
            // Logical Office IR offsets are never emitted as raw container byte ranges.
            spans: Vec::new(),
        }
    }
}
