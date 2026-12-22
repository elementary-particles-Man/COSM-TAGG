use std::io::Read;

use vaporetto::{Model, Predictor, Sentence};

use crate::parser_contract::{
    ByteSpan, NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits,
};

/// Offline lightweight Japanese word-segmentation adapter backed by `vaporetto` (0.7.0, MIT OR Apache-2.0).
///
/// Zero runtime network access: model data MUST be supplied externally by the caller
/// (e.g. pinned `vaporetto-bccwj-suw_c1.0/bccwj-suw_c1.0.model.zst` verified by SHA-256).
pub struct VaporettoAdapter {
    pub model_revision: &'static str,
    pub model_sha256: &'static str,
    predictor: Predictor,
}

impl VaporettoAdapter {
    pub fn from_zst_reader<R: Read>(
        reader: R,
        model_revision: &'static str,
        model_sha256: &'static str,
    ) -> Result<Self, String> {
        let decoder = zstd::stream::read::Decoder::new(reader).map_err(|e| e.to_string())?;
        let model = Model::read(decoder).map_err(|e| e.to_string())?;
        let predictor = Predictor::new(model, false).map_err(|e| e.to_string())?;
        Ok(Self {
            model_revision,
            model_sha256,
            predictor,
        })
    }

    pub fn tokenize_text(&self, text: &str, limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        if text.is_empty() {
            return NormalizedObservation {
                meta,
                state: ParseState::Confirmed,
                source_sha256_hex: None,
                attributes: vec![
                    ("model_revision".to_string(), self.model_revision.to_string()),
                    ("model_sha256".to_string(), self.model_sha256.to_string()),
                    ("token_count".to_string(), "0".to_string()),
                ],
                spans: Vec::new(),
            };
        }

        let mut sentence = match Sentence::from_raw(text) {
            Ok(s) => s,
            Err(e) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Corrupted,
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), e.to_string())],
                    spans: Vec::new(),
                };
            }
        };
        self.predictor.predict(&mut sentence);

        let mut spans = Vec::new();
        let mut cursor = 0usize;
        let mut limit_exceeded = false;

        for token in sentence.iter_tokens() {
            if spans.len() >= limits.max_results {
                limit_exceeded = true;
                break;
            }
            let surface = token.surface();
            let end = cursor.saturating_add(surface.len());
            if let Some(sp) = ByteSpan::checked_new(cursor, end, text.len()) {
                spans.push((surface.to_string(), sp));
            }
            cursor = end;
        }

        NormalizedObservation {
            meta,
            state: if limit_exceeded {
                ParseState::ResourceLimitExceeded
            } else {
                ParseState::Confirmed
            },
            source_sha256_hex: None,
            attributes: vec![
                ("model_revision".to_string(), self.model_revision.to_string()),
                ("model_sha256".to_string(), self.model_sha256.to_string()),
                ("token_count".to_string(), spans.len().to_string()),
            ],
            spans,
        }
    }
}

impl ParserContract for VaporettoAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "vaporetto",
            revision: "0.7.0+ea801a5f",
            feature_set: "adapter-vaporetto",
        }
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        match std::str::from_utf8(input) {
            Ok(s) => self.tokenize_text(s, limits),
            Err(_) => NormalizedObservation {
                meta: self.meta(),
                state: ParseState::Corrupted,
                source_sha256_hex: None,
                attributes: Vec::new(),
                spans: Vec::new(),
            },
        }
    }
}
