#![forbid(unsafe_code)]

use cosm_tagg::parser_contract::ByteSpan;
use cosm_tagg::tag_quality::{
    consolidate_candidates, evaluate_quality, CandidateOrigin, CandidateProvenance,
    QualityExpectation, RawTagCandidate,
};
use cosm_tagg::{DictionaryEntry, DictionaryVersion, TagPair, Vocabulary};

#[test]
fn b011_consolidate_demotes_before_grouping_and_is_order_independent() {
    let v = DictionaryVersion::new("test.b011", 1, "r1");
    let vocab = Vocabulary::new(
        v.clone(),
        vec![DictionaryEntry {
            version: v,
            tag: TagPair {
                group_id: 1,
                tag_id: 10,
            },
            labels: vec!["rust".to_string()],
        }],
    )
    .expect("vocab");

    let mk = |label: &str, origin: CandidateOrigin, start: usize, end: usize, rule: &str| {
        RawTagCandidate {
            surface_label: label.to_string(),
            origin,
            provenance: CandidateProvenance {
                parser_id: "test".to_string(),
                parser_revision: "1".to_string(),
                source_sha256_hex: Some("deadbeef".to_string()),
                span: ByteSpan { start, end },
                rule: rule.to_string(),
            },
        }
    };

    // Unmatched ConfirmedObservation and UnresolvedCandidate with the SAME label
    // must merge into a SINGLE UnresolvedCandidate preserving ALL provenances.
    let items = [
        mk("unknown-x", CandidateOrigin::ConfirmedObservation, 0, 9, "r1"),
        mk("unknown_x", CandidateOrigin::UnresolvedCandidate, 10, 19, "r2"),
        mk("rust", CandidateOrigin::ConfirmedObservation, 20, 24, "r3"),
    ];

    let perms: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];

    let baseline = consolidate_candidates(
        perms[0].iter().map(|&i| items[i].clone()).collect(),
        Some(&vocab),
    );
    assert_eq!(baseline.len(), 2, "same-label unmatched confirmed and unresolved must merge");
    let unresolved = baseline
        .iter()
        .find(|c| c.normalized_label == "unknown x")
        .expect("merged unresolved");
    assert_eq!(unresolved.origin, CandidateOrigin::UnresolvedCandidate);
    assert_eq!(unresolved.resolved_tag, None);
    assert_eq!(unresolved.dict_version, None);
    assert_eq!(unresolved.provenances.len(), 2);

    for perm in &perms[1..] {
        let out = consolidate_candidates(
            perm.iter().map(|&i| items[i].clone()).collect(),
            Some(&vocab),
        );
        assert_eq!(out, baseline, "output must be identical across input permutations");
    }
}

#[test]
fn b011_empty_expectation_is_not_vacuously_perfect() {
    let empty_exp = QualityExpectation {
        required_labels: Vec::new(),
        allowed_labels: Vec::new(),
        forbidden_labels: Vec::new(),
    };
    let m = evaluate_quality(&[], &empty_exp);
    assert!(!m.precision_defined);
    assert!(!m.recall_defined);
    assert_eq!(m.precision, 0.0);
    assert_eq!(m.recall, 0.0);
    assert_eq!(m.forbidden_hits, 0);
    assert_eq!(m.extra_unlisted, 0);
}

#[cfg(feature = "adapter-pdf")]
#[test]
fn b011_kampo_pdf_non_ws_chars_and_key_japanese_terms() {
    use std::fs;
    use std::path::Path;
    use pdf_oxide::document::PdfDocument;

    let path = Path::new(
        "/mnt/thpdoc/dev_support/oss-sources/pdf_oxide/tests/fixtures/vertical_cjk/kampo.pdf",
    );
    assert!(path.exists(), "required kampo.pdf fixture missing");

    let data = fs::read(path).expect("read kampo.pdf");
    let doc = PdfDocument::from_bytes(data).expect("open kampo.pdf");
    let text = doc.extract_text(0).expect("extract page 0");
    let non_ws: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let fffd = text.chars().filter(|&c| c == '\u{FFFD}').count();
    let newlines = text.chars().filter(|&c| c == '\n').count();
    println!(
        "B011_KAMPO_DIFF pdf_oxide_chars={} non_ws_chars={} newlines={} fffd={}",
        text.chars().count(),
        non_ws.chars().count(),
        newlines,
        fffd
    );

    let key_terms = [
        "平成",
        "金曜日",
        "進行することができること",
        "道路を横断してはならないこと",
        "歩行者は",
    ];
    let mut hits = 0usize;
    for t in key_terms {
        let found = non_ws.contains(t);
        if found {
            hits += 1;
        }
        println!("B011_KAMPO_TERM term={t} found={found}");
    }
    assert!(hits >= 4, "expected most key Japanese terms in kampo.pdf, got {hits}/5");
}
