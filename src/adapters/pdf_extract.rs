use pdf_oxide::document::PdfDocument;

use crate::parser_contract::{
    NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits,
};

/// PDF text & logical coordinate extractor adapter backed by `pdf_oxide` (0.3.79, default-features = false).
///
/// License NOTICE preservation requirement:
/// - Adobe CMap/CID-to-Unicode & Glyph List (BSD-3-Clause)
/// - Adobe Core 14 AFM font metrics notice
/// - See `ACKNOWLEDGEMENTS.md` and upstream `NOTICE` file.
///
/// STRICT BOUNDARY:
/// Extracted text offsets/pages are logical coordinates and are NEVER placed into
/// `NormalizedObservation::spans` as raw PDF byte ranges.
pub struct PdfOxideAdapter {
    pub max_pages: usize,
}

impl Default for PdfOxideAdapter {
    fn default() -> Self {
        Self { max_pages: 64 }
    }
}

impl PdfOxideAdapter {
    pub fn new(max_pages: usize) -> Self {
        Self { max_pages }
    }
}

impl ParserContract for PdfOxideAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "pdf_oxide",
            revision: "0.3.78 (crates.io; staged_git=affb3356)",
            feature_set: "adapter-pdf (default-features=false,legacy-crypto)",
        }
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        if !input.starts_with(b"%PDF-") {
            return NormalizedObservation {
                meta,
                state: ParseState::Unsupported,
                source_sha256_hex: None,
                attributes: vec![("reason".to_string(), "missing_pdf_header".to_string())],
                spans: Vec::new(),
            };
        }

        let doc = match PdfDocument::from_bytes(input.to_vec()) {
            Ok(d) => d,
            Err(err) => {
                let msg = err.to_string();
                let state = if msg.to_lowercase().contains("encrypt")
                    || msg.to_lowercase().contains("password")
                {
                    ParseState::Unsupported
                } else {
                    ParseState::Corrupted
                };
                return NormalizedObservation {
                    meta,
                    state,
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), msg)],
                    spans: Vec::new(),
                };
            }
        };

        let page_count = match doc.page_count() {
            Ok(c) => c,
            Err(err) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Corrupted,
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), err.to_string())],
                    spans: Vec::new(),
                };
            }
        };

        let mut attributes = vec![
            ("page_count".to_string(), page_count.to_string()),
            ("coordinate_space".to_string(), "logical_page_text".to_string()),
        ];

        let mut total_chars = 0usize;
        let limit_pages = page_count.min(self.max_pages);
        let mut hit_limit = page_count > self.max_pages;
        let mut analyzed_pages = 0usize;
        let mut page_errors = 0usize;

        for page_idx in 0..limit_pages {
            match doc.extract_text(page_idx) {
                Ok(text) => {
                    let trimmed = text.trim();
                    total_chars += trimmed.chars().count();
                    analyzed_pages += 1;
                    if total_chars > limits.max_read_bytes {
                        hit_limit = true;
                        break;
                    }
                    attributes.push((
                        format!("page_{page_idx}_text_len"),
                        trimmed.len().to_string(),
                    ));
                }
                Err(err) => {
                    page_errors += 1;
                    attributes.push((
                        format!("page_{page_idx}_error"),
                        err.to_string(),
                    ));
                }
            }
        }

        let unanalyzed_pages = page_count.saturating_sub(analyzed_pages);
        attributes.push(("analyzed_pages".to_string(), analyzed_pages.to_string()));
        attributes.push(("unanalyzed_pages".to_string(), unanalyzed_pages.to_string()));
        attributes.push(("page_errors".to_string(), page_errors.to_string()));
        attributes.push((
            "partial_extraction".to_string(),
            (unanalyzed_pages > 0).to_string(),
        ));
        attributes.push(("extracted_char_count".to_string(), total_chars.to_string()));

        let state = if hit_limit {
            ParseState::ResourceLimitExceeded
        } else if total_chars == 0 {
            // Image-only or empty PDF: deterministic Undetermined state.
            ParseState::Undetermined
        } else {
            ParseState::Confirmed
        };

        NormalizedObservation {
            meta,
            state,
            source_sha256_hex: None,
            attributes,
            // Never emit extracted text offsets as raw PDF byte ranges.
            spans: Vec::new(),
        }
    }
}
