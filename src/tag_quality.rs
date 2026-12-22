//! Zero-dependency, deterministic tag quality control foundation (COSM-TAGGER-B-007 T-007).
//!
//! Strictly separates:
//! - `ConfirmedObservation`: deterministic observed fact (format/EXIF/structure/exact dict match)
//! - `StatisticalCandidate`: statistical extraction (e.g. YAKE)
//! - `UnresolvedCandidate`: fuzzy match or unregistered concept not yet in Vocabulary
//!
//! Never allocates new `TagPair` IDs, never writes to Authority/DB, and never drops
//! candidates via fixed top-K or uniform confidence thresholds.

use std::collections::BTreeMap;

use crate::parser_contract::ByteSpan;
use crate::{normalize_label, DictionaryVersion, TagPair, Vocabulary};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CandidateOrigin {
    ConfirmedObservation,
    StatisticalCandidate,
    UnresolvedCandidate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateProvenance {
    pub parser_id: String,
    pub parser_revision: String,
    pub source_sha256_hex: Option<String>,
    pub span: ByteSpan,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawTagCandidate {
    pub surface_label: String,
    pub origin: CandidateOrigin,
    pub provenance: CandidateProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlledTagCandidate {
    pub normalized_label: String,
    pub origin: CandidateOrigin,
    pub resolved_tag: Option<TagPair>,
    pub dict_version: Option<DictionaryVersion>,
    pub provenances: Vec<CandidateProvenance>,
}

/// Consolidates raw candidates deterministically without top-K or threshold truncation.
///
/// Rules:
/// 1. Exact duplicates `(normalized_label, origin)` are merged while preserving all provenances.
/// 2. If `vocab` resolves `normalized_label` exactly, `resolved_tag` is attached ONLY for
///    `ConfirmedObservation` or promoted metadata while keeping the original `origin` intact
///    (statistical/fuzzy origins are never silently promoted to confirmed semantic identity).
/// 3. Output ordering is deterministic: `(origin, normalized_label)`.
pub fn consolidate_candidates(
    raw: Vec<RawTagCandidate>,
    vocab: Option<&Vocabulary>,
) -> Vec<ControlledTagCandidate> {
    let mut grouped: BTreeMap<(CandidateOrigin, String), Vec<CandidateProvenance>> =
        BTreeMap::new();

    for cand in raw {
        let normalized = normalize_label(&cand.surface_label);
        if normalized.is_empty() {
            continue;
        }
        grouped
            .entry((cand.origin, normalized))
            .or_default()
            .push(cand.provenance);
    }

    let mut out = Vec::with_capacity(grouped.len());
    for ((origin, normalized_label), mut provenances) in grouped {
        provenances.sort_by(|a, b| {
            (
                a.span.start,
                a.span.end,
                a.parser_id.as_str(),
                a.parser_revision.as_str(),
                a.rule.as_str(),
            )
                .cmp(&(
                    b.span.start,
                    b.span.end,
                    b.parser_id.as_str(),
                    b.parser_revision.as_str(),
                    b.rule.as_str(),
                ))
        });

        let exact_tag = vocab.and_then(|v| v.resolve(&normalized_label));
        let dict_version = vocab.map(|v| v.version().clone());
        let (final_origin, resolved_tag) = match (origin, exact_tag) {
            (CandidateOrigin::ConfirmedObservation, Some(tag)) => {
                (CandidateOrigin::ConfirmedObservation, Some(tag))
            }
            (CandidateOrigin::ConfirmedObservation, None) => {
                (CandidateOrigin::UnresolvedCandidate, None)
            }
            // Never silently promote statistical or unresolved candidates to ConfirmedObservation,
            // and never attach a resolved TagPair to non-confirmed origins.
            (other_origin, _) => (other_origin, None),
        };

        out.push(ControlledTagCandidate {
            normalized_label,
            origin: final_origin,
            resolved_tag,
            dict_version,
            provenances,
        });
    }

    out.sort_by(|a, b| {
        (a.origin, a.normalized_label.as_str()).cmp(&(b.origin, b.normalized_label.as_str()))
    });
    out
}

/// Independent ground-truth expectation for quality evaluation (T-002).
/// MUST be authored independently, never reverse-generated from Tagger output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualityExpectation {
    pub required_labels: Vec<String>,
    pub allowed_labels: Vec<String>,
    pub forbidden_labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QualityMetrics {
    pub tp: usize,
    pub fp: usize,
    pub fn_count: usize,
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
    pub missing_required_rate: f64,
    pub redundant_rate: f64,
    pub missing_provenance_rate: f64,
}

/// Computes Precision, Recall, F1, missing_required_rate, redundant_rate, and
/// missing_provenance_rate against an independent `QualityExpectation`.
pub fn evaluate_quality(
    candidates: &[ControlledTagCandidate],
    expectation: &QualityExpectation,
) -> QualityMetrics {
    use std::collections::BTreeSet;

    let required: BTreeSet<String> = expectation
        .required_labels
        .iter()
        .map(|s| normalize_label(s))
        .filter(|s| !s.is_empty())
        .collect();
    let allowed: BTreeSet<String> = expectation
        .allowed_labels
        .iter()
        .map(|s| normalize_label(s))
        .filter(|s| !s.is_empty())
        .collect();
    let forbidden: BTreeSet<String> = expectation
        .forbidden_labels
        .iter()
        .map(|s| normalize_label(s))
        .filter(|s| !s.is_empty())
        .collect();

    let produced: BTreeSet<String> = candidates
        .iter()
        .map(|c| c.normalized_label.clone())
        .collect();

    let tp = required.intersection(&produced).count();
    let fn_count = required.difference(&produced).count();
    let forbidden_hits = forbidden.intersection(&produced).count();
    let extra_unlisted = produced
        .iter()
        .filter(|lbl| !required.contains(*lbl) && !allowed.contains(*lbl) && !forbidden.contains(*lbl))
        .count();
    let fp = forbidden_hits + extra_unlisted;

    let precision = if tp + fp == 0 {
        1.0
    } else {
        tp as f64 / (tp + fp) as f64
    };
    let recall = if tp + fn_count == 0 {
        1.0
    } else {
        tp as f64 / (tp + fn_count) as f64
    };
    let f1 = if precision + recall == 0.0 {
        0.0
    } else {
        2.0 * precision * recall / (precision + recall)
    };
    let missing_required_rate = if required.is_empty() {
        0.0
    } else {
        fn_count as f64 / required.len() as f64
    };
    let redundant_rate = if produced.is_empty() {
        0.0
    } else {
        extra_unlisted as f64 / produced.len() as f64
    };
    let missing_prov = candidates.iter().filter(|c| c.provenances.is_empty()).count();
    let missing_provenance_rate = if candidates.is_empty() {
        0.0
    } else {
        missing_prov as f64 / candidates.len() as f64
    };

    QualityMetrics {
        tp,
        fp,
        fn_count,
        precision,
        recall,
        f1,
        missing_required_rate,
        redundant_rate,
        missing_provenance_rate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DictionaryEntry;

    fn sample_vocab() -> Vocabulary {
        let v = DictionaryVersion::new("test.ns", 1, "r1");
        Vocabulary::new(
            v.clone(),
            vec![DictionaryEntry {
                version: v,
                tag: TagPair {
                    group_id: 1,
                    tag_id: 42,
                },
                labels: vec!["Rust".to_string(), "rust-lang".to_string()],
            }],
        )
        .unwrap()
    }

    #[test]
    fn merges_duplicates_preserves_provenances_and_never_promotes_statistical() {
        let vocab = sample_vocab();
        let raw = vec![
            RawTagCandidate {
                surface_label: "Rust".to_string(),
                origin: CandidateOrigin::ConfirmedObservation,
                provenance: CandidateProvenance {
                    parser_id: "dict".to_string(),
                    parser_revision: "1.0".to_string(),
                    source_sha256_hex: Some("aa".to_string()),
                    span: ByteSpan { start: 0, end: 4 },
                    rule: "exact".to_string(),
                },
            },
            RawTagCandidate {
                surface_label: "rust".to_string(),
                origin: CandidateOrigin::ConfirmedObservation,
                provenance: CandidateProvenance {
                    parser_id: "dict".to_string(),
                    parser_revision: "1.0".to_string(),
                    source_sha256_hex: Some("aa".to_string()),
                    span: ByteSpan { start: 10, end: 14 },
                    rule: "exact".to_string(),
                },
            },
            RawTagCandidate {
                surface_label: "unknown-term".to_string(),
                origin: CandidateOrigin::ConfirmedObservation,
                provenance: CandidateProvenance {
                    parser_id: "obs".to_string(),
                    parser_revision: "1.0".to_string(),
                    source_sha256_hex: Some("aa".to_string()),
                    span: ByteSpan { start: 20, end: 32 },
                    rule: "header".to_string(),
                },
            },
            RawTagCandidate {
                surface_label: "Rust".to_string(),
                origin: CandidateOrigin::StatisticalCandidate,
                provenance: CandidateProvenance {
                    parser_id: "yake-rust".to_string(),
                    parser_revision: "1.0.3".to_string(),
                    source_sha256_hex: Some("aa".to_string()),
                    span: ByteSpan { start: 0, end: 4 },
                    rule: "yake".to_string(),
                },
            },
        ];

        let out = consolidate_candidates(raw, Some(&vocab));
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].origin, CandidateOrigin::ConfirmedObservation);
        assert_eq!(out[0].normalized_label, "rust");
        assert_eq!(
            out[0].resolved_tag,
            Some(TagPair {
                group_id: 1,
                tag_id: 42
            })
        );
        assert_eq!(out[0].provenances.len(), 2);

        assert_eq!(out[1].origin, CandidateOrigin::StatisticalCandidate);
        assert_eq!(out[1].normalized_label, "rust");

        assert_eq!(out[2].origin, CandidateOrigin::UnresolvedCandidate);
        assert_eq!(out[2].normalized_label, "unknown term");
        assert_eq!(out[2].resolved_tag, None);
    }
}
