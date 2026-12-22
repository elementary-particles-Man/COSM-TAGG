//! Deterministic, authority-free Tagger pipeline (COSM-TAGGER-B-008 T-001).
//!
//! Orchestrates optional adapters behind `ParserContract` + `run_isolated_slice`,
//! aggregates observations through `tag_quality::consolidate_candidates`, and
//! explicitly reports:
//! - `analyzed_ranges` vs `unanalyzed_ranges` (exact complement in `0..input.len()`)
//! - `step_reports` (including absent/skipped/failed adapters)
//! - `source_sha256_hex` and `dict_version`
//!
//! Zero external dependencies when `default = []`. Never allocates TagIDs or writes to Authority/DB.

use crate::parser_contract::{
    run_isolated_slice, ByteSpan, NormalizedObservation, ParseState, ParserContract,
    ResourceLimits, SpanKind,
};
use crate::tag_quality::{
    consolidate_candidates, CandidateOrigin, CandidateProvenance, ControlledTagCandidate,
    RawTagCandidate,
};
use crate::{sha256, DictionaryVersion, Vocabulary};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineStepReport {
    pub parser_id: String,
    pub revision: String,
    pub feature_set: String,
    pub state: Option<ParseState>,
    pub skipped_reason: Option<String>,
    pub emitted_candidates: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineResult {
    pub source_sha256_hex: String,
    pub input_len: usize,
    pub dict_version: Option<DictionaryVersion>,
    pub analyzed_ranges: Vec<ByteSpan>,
    pub unanalyzed_ranges: Vec<ByteSpan>,
    pub step_reports: Vec<PipelineStepReport>,
    pub candidates: Vec<ControlledTagCandidate>,
}

/// Optional borrowed references to adapters for a single pipeline execution.
/// Callers may pass `None` for any unavailable or undesired adapter/dictionary.
#[derive(Default)]
pub struct PipelineAdapters<'a> {
    pub format_detector: Option<&'a dyn ParserContract>,
    pub structured_parser: Option<&'a dyn ParserContract>,
    pub ja_tokenizer: Option<&'a dyn ParserContract>,
    pub dict_matcher: Option<&'a dyn ParserContract>,
    pub keyphrase_extractor: Option<&'a dyn ParserContract>,
    pub fuzzy_matcher: Option<&'a dyn ParserContract>,
    pub vocab: Option<&'a Vocabulary>,
}

fn hex_sha256(bytes: &[u8]) -> String {
    let digest = sha256(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Merges overlapping/adjacent byte spans and computes the exact unanalyzed complement.
pub fn partition_ranges(spans: &[ByteSpan], total_len: usize) -> (Vec<ByteSpan>, Vec<ByteSpan>) {
    let mut valid: Vec<ByteSpan> = spans
        .iter()
        .copied()
        .filter_map(|sp| ByteSpan::checked_new(sp.start, sp.end, total_len))
        .filter(|sp| sp.start < sp.end)
        .collect();
    valid.sort_by_key(|sp| (sp.start, sp.end));

    let mut merged: Vec<ByteSpan> = Vec::new();
    for sp in valid {
        if let Some(last) = merged.last_mut() {
            if sp.start <= last.end {
                last.end = last.end.max(sp.end);
                continue;
            }
        }
        merged.push(sp);
    }

    let mut unanalyzed: Vec<ByteSpan> = Vec::new();
    let mut cursor = 0usize;
    for sp in &merged {
        if cursor < sp.start {
            unanalyzed.push(ByteSpan {
                start: cursor,
                end: sp.start,
            });
        }
        cursor = sp.end;
    }
    if cursor < total_len {
        unanalyzed.push(ByteSpan {
            start: cursor,
            end: total_len,
        });
    }

    (merged, unanalyzed)
}

/// Wrapper implementing `ParserContract` for `&dyn ParserContract` so `run_isolated_slice` works uniformly.
struct DynParser<'a>(&'a dyn ParserContract);

impl<'a> ParserContract for DynParser<'a> {
    fn meta(&self) -> crate::parser_contract::ParserMeta {
        self.0.meta()
    }

    fn span_kind(&self) -> SpanKind {
        self.0.span_kind()
    }

    fn parse_slice(&self, input: &[u8], limits: &ResourceLimits) -> NormalizedObservation {
        self.0.parse_slice(input, limits)
    }
}

struct PipelineContext<'a> {
    input: &'a [u8],
    source_sha: &'a str,
    limits: &'a ResourceLimits,
    all_spans: Vec<ByteSpan>,
    raw_candidates: Vec<RawTagCandidate>,
    reports: Vec<PipelineStepReport>,
}

impl<'a> PipelineContext<'a> {
    fn collect_step(
        &mut self,
        name: &'static str,
        adapter: Option<&dyn ParserContract>,
        default_origin: CandidateOrigin,
    ) {
        let Some(parser) = adapter else {
            self.reports.push(PipelineStepReport {
                parser_id: name.to_string(),
                revision: "absent".to_string(),
                feature_set: "unavailable".to_string(),
                state: None,
                skipped_reason: Some("adapter_not_configured".to_string()),
                emitted_candidates: 0,
            });
            return;
        };

        let obs = run_isolated_slice(&DynParser(parser), self.input, self.limits);
        let span_kind = parser.span_kind();
        let mut emitted = 0usize;

        for (label, sp) in &obs.spans {
            if let Some(checked) = ByteSpan::checked_new(sp.start, sp.end, self.input.len()) {
                self.all_spans.push(checked);
                // Only emit content spans as semantic tag candidates; structural role spans
                // still contribute to analyzed_ranges without leaking role names into candidates.
                if span_kind == SpanKind::Content && !label.trim().is_empty() {
                    let origin = if obs.state == ParseState::Confirmed {
                        default_origin
                    } else {
                        match default_origin {
                            CandidateOrigin::ConfirmedObservation => {
                                CandidateOrigin::UnresolvedCandidate
                            }
                            other => other,
                        }
                    };
                    self.raw_candidates.push(RawTagCandidate {
                        surface_label: label.clone(),
                        origin,
                        provenance: CandidateProvenance {
                            parser_id: obs.meta.parser_id.to_string(),
                            parser_revision: obs.meta.revision.to_string(),
                            source_sha256_hex: Some(self.source_sha.to_string()),
                            span: checked,
                            rule: name.to_string(),
                        },
                    });
                    emitted += 1;
                }
            }
        }

        for (k, v) in &obs.attributes {
            if k.starts_with("exact:") || k.starts_with("fuzzy_candidate:") {
                let label = k.split_once(':').map(|(_, rest)| rest).unwrap_or("");
                if !label.is_empty() {
                    let origin = if k.starts_with("exact:") && obs.state == ParseState::Confirmed {
                        CandidateOrigin::ConfirmedObservation
                    } else {
                        CandidateOrigin::UnresolvedCandidate
                    };
                    self.raw_candidates.push(RawTagCandidate {
                        surface_label: label.to_string(),
                        origin,
                        provenance: CandidateProvenance {
                            parser_id: obs.meta.parser_id.to_string(),
                            parser_revision: obs.meta.revision.to_string(),
                            source_sha256_hex: Some(self.source_sha.to_string()),
                            span: ByteSpan { start: 0, end: 0 },
                            rule: format!("{name}:{v}"),
                        },
                    });
                    emitted += 1;
                }
            }
        }

        self.reports.push(PipelineStepReport {
            parser_id: obs.meta.parser_id.to_string(),
            revision: obs.meta.revision.to_string(),
            feature_set: obs.meta.feature_set.to_string(),
            state: Some(obs.state),
            skipped_reason: None,
            emitted_candidates: emitted,
        });
    }
}

/// Runs the deterministic pipeline across whichever adapters are provided.
/// Missing or failing adapters are isolated per step and never abort remaining steps.
pub fn run_pipeline(
    input: &[u8],
    limits: &ResourceLimits,
    adapters: &PipelineAdapters<'_>,
) -> PipelineResult {
    let source_sha = hex_sha256(input);
    let mut ctx = PipelineContext {
        input,
        source_sha: &source_sha,
        limits,
        all_spans: Vec::new(),
        raw_candidates: Vec::new(),
        reports: Vec::new(),
    };

    ctx.collect_step(
        "format_detector",
        adapters.format_detector,
        CandidateOrigin::ConfirmedObservation,
    );
    ctx.collect_step(
        "structured_parser",
        adapters.structured_parser,
        CandidateOrigin::ConfirmedObservation,
    );
    ctx.collect_step(
        "ja_tokenizer",
        adapters.ja_tokenizer,
        CandidateOrigin::ConfirmedObservation,
    );
    ctx.collect_step(
        "dict_matcher",
        adapters.dict_matcher,
        CandidateOrigin::ConfirmedObservation,
    );
    ctx.collect_step(
        "keyphrase_extractor",
        adapters.keyphrase_extractor,
        CandidateOrigin::StatisticalCandidate,
    );
    ctx.collect_step(
        "fuzzy_matcher",
        adapters.fuzzy_matcher,
        CandidateOrigin::UnresolvedCandidate,
    );

    let (analyzed_ranges, unanalyzed_ranges) = partition_ranges(&ctx.all_spans, input.len());
    let candidates = consolidate_candidates(ctx.raw_candidates, adapters.vocab);
    let step_reports = ctx.reports;

    PipelineResult {
        source_sha256_hex: source_sha,
        input_len: input.len(),
        dict_version: adapters.vocab.map(|v| v.version().clone()),
        analyzed_ranges,
        unanalyzed_ranges,
        step_reports,
        candidates,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser_contract::ParserMeta;

    struct PanicParser;
    impl ParserContract for PanicParser {
        fn meta(&self) -> ParserMeta {
            ParserMeta {
                parser_id: "panic-test",
                revision: "0",
                feature_set: "test",
            }
        }
        fn parse_slice(&self, _input: &[u8], _limits: &ResourceLimits) -> NormalizedObservation {
            panic!("simulated adapter failure");
        }
    }

    #[test]
    fn partitions_ranges_and_isolates_panicking_adapter() {
        let (merged, unanalyzed) = partition_ranges(
            &[
                ByteSpan { start: 2, end: 5 },
                ByteSpan { start: 4, end: 8 },
                ByteSpan { start: 10, end: 12 },
            ],
            15,
        );
        assert_eq!(
            merged,
            vec![
                ByteSpan { start: 2, end: 8 },
                ByteSpan { start: 10, end: 12 }
            ]
        );
        assert_eq!(
            unanalyzed,
            vec![
                ByteSpan { start: 0, end: 2 },
                ByteSpan { start: 8, end: 10 },
                ByteSpan { start: 12, end: 15 }
            ]
        );

        let panic_adapter = PanicParser;
        let result = run_pipeline(
            b"hello world",
            &ResourceLimits::default(),
            &PipelineAdapters {
                format_detector: Some(&panic_adapter),
                ..PipelineAdapters::default()
            },
        );
        assert_eq!(result.step_reports[0].state, Some(ParseState::ParserFailure));
        assert_eq!(
            result.step_reports[1].skipped_reason.as_deref(),
            Some("adapter_not_configured")
        );
        assert_eq!(result.unanalyzed_ranges, vec![ByteSpan { start: 0, end: 11 }]);
    }
}
