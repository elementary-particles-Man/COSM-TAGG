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
        // Resolve & demote BEFORE grouping so unmatched ConfirmedObservation merges
        // cleanly with UnresolvedCandidate of the same label regardless of input order.
        let effective_origin = match cand.origin {
            CandidateOrigin::ConfirmedObservation => {
                if vocab.and_then(|v| v.resolve(&normalized)).is_some() {
                    CandidateOrigin::ConfirmedObservation
                } else {
                    CandidateOrigin::UnresolvedCandidate
                }
            }
            other => other,
        };
        grouped
            .entry((effective_origin, normalized))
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

        let (resolved_tag, dict_version) = match origin {
            CandidateOrigin::ConfirmedObservation => {
                let tag = vocab.and_then(|v| v.resolve(&normalized_label));
                let ver = tag.as_ref().and_then(|_| vocab.map(|v| v.version().clone()));
                (tag, ver)
            }
            // Never attach resolved TagPair or misleading dict_version to non-confirmed origins.
            _ => (None, None),
        };

        out.push(ControlledTagCandidate {
            normalized_label,
            origin,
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
    pub forbidden_hits: usize,
    pub extra_unlisted: usize,
    pub precision: f64,
    pub precision_defined: bool,
    pub recall: f64,
    pub recall_defined: bool,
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

    let precision_defined = tp + fp > 0;
    let recall_defined = tp + fn_count > 0;
    let precision = if !precision_defined {
        0.0
    } else {
        tp as f64 / (tp + fp) as f64
    };
    let recall = if !recall_defined {
        0.0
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
        forbidden_hits,
        extra_unlisted,
        precision,
        precision_defined,
        recall,
        recall_defined,
        f1,
        missing_required_rate,
        redundant_rate,
        missing_provenance_rate,
    }
}

/// Non-destructive grouped view over consolidated candidates (COSM-TAGGER-B-009 T-002).
///
/// Zero information loss: every candidate, origin, and provenance span is retained verbatim.
/// Hierarchy pruning, fixed top-K, and uniform threshold truncation are forbidden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateGroup {
    pub canonical_tag: Option<TagPair>,
    pub group_key: String,
    pub members: Vec<ControlledTagCandidate>,
    pub related_fuzzy_labels: Vec<String>,
    pub contained_in_longer_labels: Vec<String>,
    pub has_conflicting_origins: bool,
    pub total_provenances: usize,
}

/// Groups candidates non-destructively by `TagPair` (when confirmed) or normalized label.
/// Records fuzzy associations, compound-word containment, and origin conflicts without
/// promoting statistical/unresolved candidates or dropping any evidence.
pub fn group_candidates(candidates: &[ControlledTagCandidate]) -> Vec<CandidateGroup> {
    let mut by_key: BTreeMap<String, Vec<ControlledTagCandidate>> = BTreeMap::new();
    let mut fuzzy_labels: Vec<String> = Vec::new();
    let mut all_labels: Vec<String> = Vec::new();

    for c in candidates {
        let key = match c.resolved_tag {
            Some(tag) => format!("tag:{}:{}", tag.group_id, tag.tag_id),
            None => format!("label:{}", c.normalized_label),
        };
        by_key.entry(key).or_default().push(c.clone());
        if c.origin == CandidateOrigin::UnresolvedCandidate {
            fuzzy_labels.push(c.normalized_label.clone());
        }
        all_labels.push(c.normalized_label.clone());
    }
    fuzzy_labels.sort();
    fuzzy_labels.dedup();
    all_labels.sort();
    all_labels.dedup();

    let mut groups = Vec::with_capacity(by_key.len());
    for (group_key, members) in by_key {
        let canonical_tag = members.iter().find_map(|m| m.resolved_tag);
        let member_labels: Vec<String> = members
            .iter()
            .map(|m| m.normalized_label.clone())
            .collect();
        let total_provenances: usize = members.iter().map(|m| m.provenances.len()).sum();

        let first_origin = members.first().map(|m| m.origin);
        let has_conflicting_origins = members.iter().any(|m| Some(m.origin) != first_origin);

        let mut related_fuzzy_labels: Vec<String> = fuzzy_labels
            .iter()
            .filter(|f| member_labels.iter().any(|ml| *f != ml && (f.contains(ml.as_str()) || ml.contains(f.as_str()))))
            .cloned()
            .collect();
        related_fuzzy_labels.sort();
        related_fuzzy_labels.dedup();

        let mut contained_in_longer_labels: Vec<String> = all_labels
            .iter()
            .filter(|longer| {
                member_labels
                    .iter()
                    .any(|ml| longer.len() > ml.len() && longer.contains(ml.as_str()))
            })
            .cloned()
            .collect();
        contained_in_longer_labels.sort();
        contained_in_longer_labels.dedup();

        groups.push(CandidateGroup {
            canonical_tag,
            group_key,
            members,
            related_fuzzy_labels,
            contained_in_longer_labels,
            has_conflicting_origins,
            total_provenances,
        });
    }
    groups
}

/// Evaluates confirmed-only exact tags separately from the full candidate pool.
pub fn evaluate_quality_by_origin(
    candidates: &[ControlledTagCandidate],
    expectation: &QualityExpectation,
) -> (QualityMetrics, QualityMetrics) {
    let confirmed_only: Vec<ControlledTagCandidate> = candidates
        .iter()
        .filter(|c| c.origin == CandidateOrigin::ConfirmedObservation)
        .cloned()
        .collect();
    (
        evaluate_quality(&confirmed_only, expectation),
        evaluate_quality(candidates, expectation),
    )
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
