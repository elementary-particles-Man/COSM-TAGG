use aho_corasick::AhoCorasick;
use daachorse::DoubleArrayAhoCorasick;
use crate::parser_contract::{ByteSpan, NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits};

pub struct DeterministicDictAdapter {
    pub revision: &'static str,
    patterns: Vec<String>,
    dc: DoubleArrayAhoCorasick<u32>,
    ac: AhoCorasick,
}

impl DeterministicDictAdapter {
    pub fn new(revision: &'static str, patterns: Vec<String>) -> Result<Self, &'static str> {
        let dc = DoubleArrayAhoCorasick::<u32>::new(&patterns).map_err(|_| "daachorse_build_err")?;
        let ac = AhoCorasick::new(&patterns).map_err(|_| "aho_corasick_build_err")?;
        Ok(Self { revision, patterns, dc, ac })
    }

    pub fn match_both(&self, text: &str, limits: &ResourceLimits) -> (NormalizedObservation, Vec<(usize, usize)>) {
        let meta = self.meta();
        let mut spans = Vec::new();
        let mut ac_pairs = Vec::new();

        for m in self.dc.find_overlapping_iter(text) {
            if spans.len() >= limits.max_results {
                return (
                    NormalizedObservation {
                        meta,
                        state: ParseState::ResourceLimitExceeded,
                        source_sha256_hex: None,
                        attributes: Vec::new(),
                        spans,
                    },
                    ac_pairs,
                );
            }
            if let Some(span) = ByteSpan::checked_new(m.start(), m.end(), text.len()) {
                let idx = m.value() as usize;
                let label = self.patterns.get(idx).cloned().unwrap_or_default();
                spans.push((label, span));
            }
        }
        for m in self.ac.find_overlapping_iter(text) {
            ac_pairs.push((m.start(), m.end()));
        }
        spans.sort_by_key(|(lbl, sp)| (sp.start, sp.end, lbl.clone()));
        ac_pairs.sort();

        (
            NormalizedObservation {
                meta,
                state: ParseState::Confirmed,
                source_sha256_hex: None,
                attributes: vec![("dict_revision".to_string(), self.revision.to_string())],
                spans,
            },
            ac_pairs,
        )
    }
}

impl ParserContract for DeterministicDictAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "daachorse+aho-corasick",
            revision: self.revision,
            feature_set: "adapter-dict",
        }
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        match std::str::from_utf8(input) {
            Ok(s) => self.match_both(s, limits).0,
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
