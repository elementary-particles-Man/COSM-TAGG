use crate::parser_contract::{NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits};

pub struct InferFormatAdapter;

impl ParserContract for InferFormatAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "infer",
            revision: "0.16",
            feature_set: "adapter-infer",
        }
    }

    fn parse_slice(&self, input: &[u8], _limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        if input.is_empty() {
            return NormalizedObservation {
                meta,
                state: ParseState::Undetermined,
                source_sha256_hex: None,
                attributes: Vec::new(),
                spans: Vec::new(),
            };
        }
        match infer::get(input) {
            Some(kind) => NormalizedObservation {
                meta,
                // Magic一致は観測候補であり、内部構造妥当性とは分離する
                state: ParseState::Undetermined,
                source_sha256_hex: None,
                attributes: vec![
                    ("magic_mime_candidate".to_string(), kind.mime_type().to_string()),
                    ("magic_ext_candidate".to_string(), kind.extension().to_string()),
                ],
                spans: Vec::new(),
            },
            None => NormalizedObservation {
                meta,
                state: ParseState::Unknown,
                source_sha256_hex: None,
                attributes: Vec::new(),
                spans: Vec::new(),
            },
        }
    }
}
