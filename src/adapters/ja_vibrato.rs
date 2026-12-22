use std::io::Read;

use vibrato::{Dictionary, Tokenizer};

use crate::parser_contract::{
    ByteSpan, NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits,
};

/// Offline Japanese morphological tokenizer adapter backed by `vibrato` (0.5.3, MIT OR Apache-2.0).
///
/// Zero runtime network access: dictionary data MUST be supplied externally by the caller
/// (e.g. pinned `ipadic-mecab-2_7_0/system.dic.zst` verified by SHA-256).
pub struct VibratoAdapter {
    pub dict_revision: &'static str,
    pub dict_sha256: &'static str,
    tokenizer: Tokenizer,
}

impl VibratoAdapter {
    pub fn from_zst_reader<R: Read>(
        reader: R,
        dict_revision: &'static str,
        dict_sha256: &'static str,
    ) -> Result<Self, String> {
        let decoder = zstd::stream::read::Decoder::new(reader).map_err(|e| e.to_string())?;
        let dict = Dictionary::read(decoder).map_err(|e| e.to_string())?;
        Ok(Self {
            dict_revision,
            dict_sha256,
            tokenizer: Tokenizer::new(dict),
        })
    }

    pub fn tokenize_text(&self, text: &str, limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        let mut worker = self.tokenizer.new_worker();
        worker.reset_sentence(text);
        worker.tokenize();

        let mut attributes = vec![
            ("dict_revision".to_string(), self.dict_revision.to_string()),
            ("dict_sha256".to_string(), self.dict_sha256.to_string()),
        ];
        let mut spans = Vec::new();
        let mut limit_exceeded = false;

        for token in worker.token_iter() {
            if spans.len() >= limits.max_results {
                limit_exceeded = true;
                break;
            }
            let range = token.range_byte();
            if let Some(sp) = ByteSpan::checked_new(range.start, range.end, text.len()) {
                spans.push((token.surface().to_string(), sp));
            }
        }
        attributes.push(("token_count".to_string(), spans.len().to_string()));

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

impl ParserContract for VibratoAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "vibrato",
            revision: "0.5.3+45c7570c",
            feature_set: "adapter-vibrato",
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
