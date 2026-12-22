use strsim::jaro_winkler;

use crate::normalize_label;
use crate::parser_contract::{
    ByteSpan, NormalizedObservation, ParseState, ParserContract, ParserMeta, ResourceLimits,
    SpanKind,
};

/// Deterministic fuzzy string similarity adapter backed by `strsim-rs` (0.11.1, MIT).
///
/// Similarity scores are NEVER treated as semantic identity or exact dictionary matches.
/// Exact normalized matches are always marked explicitly (`match_kind=exact`) and
/// fuzzy matches are marked as candidate hints (`match_kind=fuzzy_candidate`).
pub struct FuzzyStrsimAdapter {
    pub dict_revision: &'static str,
    known_labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FuzzyMatch {
    pub candidate_label: String,
    pub exact_match: bool,
    pub jaro_winkler_bps: u32,
}

impl FuzzyStrsimAdapter {
    pub fn new(dict_revision: &'static str, known_labels: Vec<String>) -> Self {
        let mut normalized: Vec<String> = known_labels
            .into_iter()
            .map(|l| normalize_label(&l))
            .filter(|l| !l.is_empty())
            .collect();
        normalized.sort();
        normalized.dedup();
        Self {
            dict_revision,
            known_labels: normalized,
        }
    }

    /// Returns all known labels ranked deterministically against `query`.
    /// Does NOT truncate by top-K or drop by an arbitrary confidence threshold;
    /// callers may filter or inspect the full sorted list as needed.
    pub fn compare_all(&self, query: &str, max_results: usize) -> (Vec<FuzzyMatch>, bool) {
        let q = normalize_label(query);
        if q.is_empty() {
            return (Vec::new(), false);
        }

        let mut matches: Vec<FuzzyMatch> = self
            .known_labels
            .iter()
            .map(|label| {
                let exact = *label == q;
                let score = if exact { 1.0 } else { jaro_winkler(&q, label) };
                let bps = (score.clamp(0.0, 1.0) * 10_000.0).round() as u32;
                FuzzyMatch {
                    candidate_label: label.clone(),
                    exact_match: exact,
                    jaro_winkler_bps: bps,
                }
            })
            .collect();

        matches.sort_by(|a, b| {
            b.exact_match
                .cmp(&a.exact_match)
                .then_with(|| b.jaro_winkler_bps.cmp(&a.jaro_winkler_bps))
                .then_with(|| a.candidate_label.cmp(&b.candidate_label))
        });

        let truncated = matches.len() > max_results;
        if truncated {
            matches.truncate(max_results);
        }
        (matches, truncated)
    }
}

impl ParserContract for FuzzyStrsimAdapter {
    fn meta(&self) -> ParserMeta {
        ParserMeta {
            parser_id: "strsim",
            revision: "0.11.1+186d59bb",
            feature_set: "adapter-fuzzy",
        }
    }

    fn span_kind(&self) -> SpanKind {
        SpanKind::Role
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        let meta = self.meta();
        let query = match std::str::from_utf8(input) {
            Ok(s) => s,
            Err(_) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::Corrupted,
                    source_sha256_hex: None,
                    attributes: Vec::new(),
                    spans: Vec::new(),
                };
            }
        };

        let (matches, truncated) = self.compare_all(query, limits.max_results);
        let mut attrs = vec![
            ("dict_revision".to_string(), self.dict_revision.to_string()),
            ("semantic_identity".to_string(), "false".to_string()),
        ];
        for m in &matches {
            let kind = if m.exact_match {
                "exact"
            } else {
                "fuzzy_candidate"
            };
            attrs.push((
                format!("{kind}:{}", m.candidate_label),
                format!("jw_bps={}", m.jaro_winkler_bps),
            ));
        }
        let spans = ByteSpan::checked_new(0, input.len(), input.len())
            .into_iter()
            .map(|sp| ("query".to_string(), sp))
            .collect();

        let state = if truncated {
            ParseState::ResourceLimitExceeded
        } else if matches.iter().any(|m| m.exact_match) {
            ParseState::Confirmed
        } else {
            ParseState::Undetermined
        };

        NormalizedObservation {
            meta,
            state,
            source_sha256_hex: None,
            attributes: attrs,
            spans,
        }
    }
}
