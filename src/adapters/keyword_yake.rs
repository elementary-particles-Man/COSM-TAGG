use yake_rust::{get_n_best, Config, StopWords};

use crate::parser_contract::{
    ByteSpan, NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits,
};

/// Statistical keyphrase extractor adapter backed by `yake-rust` (1.0.3, MIT).
///
/// Output is explicitly marked as `statistical_candidate` (never `Confirmed` factual observation).
/// Exact UTF-8 byte spans are located in the original input slice when present.
pub struct YakeAdapter {
    pub lang: &'static str,
    pub ngrams: usize,
}

impl Default for YakeAdapter {
    fn default() -> Self {
        Self {
            lang: "en",
            ngrams: 3,
        }
    }
}

impl YakeAdapter {
    pub fn new(lang: &'static str, ngrams: usize) -> Self {
        Self {
            lang,
            ngrams: ngrams.clamp(1, 5),
        }
    }

    pub fn extract(&self, text: &str, limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        if text.trim().is_empty() {
            return NormalizedObservation {
                meta,
                state: ParseState::Undetermined,
                source_sha256_hex: None,
                attributes: vec![("origin".to_string(), "statistical_candidate".to_string())],
                spans: Vec::new(),
            };
        }

        let stopwords = StopWords::predefined(self.lang).unwrap_or_default();
        let config = Config {
            ngrams: self.ngrams,
            ..Config::default()
        };

        // Request bounded by limits.max_results to avoid unbounded memory;
        // no hidden low-number top-K truncation beyond the caller's resource limit.
        let mut items = get_n_best(limits.max_results, text, &stopwords, &config);
        // Canonical deterministic tie-break: score ascending (lower = more important in YAKE),
        // then keyword string ascending.
        items.sort_by(|a, b| {
            a.score
                .partial_cmp(&b.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.keyword.cmp(&b.keyword))
        });

        let mut attributes = vec![
            ("origin".to_string(), "statistical_candidate".to_string()),
            ("lang".to_string(), self.lang.to_string()),
        ];
        let mut spans = Vec::new();
        let lower_text = text.to_lowercase();

        for item in items {
            let kw = item.keyword;
            let score_str = format!("{:.6}", item.score);
            attributes.push((format!("yake_candidate:{kw}"), score_str));

            if let Some(pos) = text.find(&kw).or_else(|| lower_text.find(&kw.to_lowercase())) {
                if let Some(sp) = ByteSpan::checked_new(pos, pos + kw.len(), text.len()) {
                    spans.push((kw, sp));
                }
            }
        }
        spans.sort_by_key(|(lbl, sp)| (sp.start, sp.end, lbl.clone()));

        NormalizedObservation {
            meta,
            // Statistical extraction is always Undetermined as a factual observation.
            state: ParseState::Undetermined,
            source_sha256_hex: None,
            attributes,
            spans,
        }
    }
}

impl ParserContract for YakeAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "yake-rust",
            revision: "1.0.3+af346ef7",
            feature_set: "adapter-yake",
        }
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        match std::str::from_utf8(input) {
            Ok(s) => self.extract(s, limits),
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
