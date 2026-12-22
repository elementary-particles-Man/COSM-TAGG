#![forbid(unsafe_code)]

use cosm_tagg::parser_contract::ByteSpan;
use cosm_tagg::{
    inspect_reader, DictionaryEntry, DictionaryVersion, InspectionError, SourceAnchor,
    SourceEvidence, TagPair, Vocabulary, VocabularyError,
};

#[test]
fn b010_bilingual_ja_en_maps_to_same_tag_pair_and_rejects_mismatch() {
    let v = DictionaryVersion::new("cosm.std.bilingual", 1, "r1");
    let vocab = Vocabulary::new(
        v.clone(),
        vec![DictionaryEntry {
            version: v.clone(),
            tag: TagPair {
                group_id: 10,
                tag_id: 77,
            },
            labels: vec![
                "決定論的".to_string(),
                "deterministic".to_string(),
                "Deterministic".to_string(),
            ],
        }],
    )
    .expect("bilingual vocab");

    // Same concept in Japanese and English resolves to the EXACT same language-independent TagPair.
    let expected = Some(TagPair {
        group_id: 10,
        tag_id: 77,
    });
    assert_eq!(vocab.resolve("決定論的"), expected);
    assert_eq!(vocab.resolve("deterministic"), expected);
    assert_eq!(vocab.resolve("  DETERMINISTIC  "), expected);

    // Homonym collision across distinct TagPairs must be rejected.
    let collision = Vocabulary::new(
        v.clone(),
        vec![
            DictionaryEntry {
                version: v.clone(),
                tag: TagPair {
                    group_id: 1,
                    tag_id: 1,
                },
                labels: vec!["bank".to_string()],
            },
            DictionaryEntry {
                version: v.clone(),
                tag: TagPair {
                    group_id: 1,
                    tag_id: 2,
                },
                labels: vec!["bank".to_string()],
            },
        ],
    );
    assert_eq!(collision.unwrap_err(), VocabularyError::AmbiguousLabel);

    // Dictionary generation mismatch must be rejected.
    let other_v = DictionaryVersion::new("cosm.std.bilingual", 2, "r2");
    let mismatch = Vocabulary::new(
        v,
        vec![DictionaryEntry {
            version: other_v,
            tag: TagPair {
                group_id: 10,
                tag_id: 88,
            },
            labels: vec!["tagger".to_string()],
        }],
    );
    assert_eq!(mismatch.unwrap_err(), VocabularyError::EntryVersionMismatch);
}

#[test]
fn b010_byte_span_boundaries_and_sha_mismatch() {
    assert_eq!(ByteSpan::checked_new(0, 0, 0), Some(ByteSpan { start: 0, end: 0 }));
    assert_eq!(ByteSpan::checked_new(5, 4, 10), None);
    assert_eq!(ByteSpan::checked_new(0, 11, 10), None);
    assert_eq!(ByteSpan::checked_new(usize::MAX, usize::MAX, 10), None);

    let data = b"hello cosm";
    let ev = SourceEvidence {
        object_id: Some(1),
        anchor: SourceAnchor {
            source_id: "fixture-sha".to_string(),
            offset: 0,
            length: data.len() as u64,
        },
        expected_hash: Some([0xAA; 32]),
    };
    let err = inspect_reader(&data[..], ev).unwrap_err();
    assert!(matches!(err, InspectionError::HashMismatch { .. }));
}

#[cfg(all(
    feature = "adapter-infer",
    feature = "adapter-markdown",
    feature = "adapter-dict",
    feature = "adapter-fuzzy"
))]
#[test]
fn b010_span_role_does_not_leak_but_literal_content_words_are_preserved() {
    use cosm_tagg::adapters::dict_matcher::DeterministicDictAdapter;
    use cosm_tagg::adapters::format_infer::InferFormatAdapter;
    use cosm_tagg::adapters::fuzzy_strsim::FuzzyStrsimAdapter;
    use cosm_tagg::adapters::markdown_pageindex::PageIndexMarkdownAdapter;
    use cosm_tagg::parser_contract::ResourceLimits;
    use cosm_tagg::pipeline::{run_pipeline, PipelineAdapters};
    use cosm_tagg::tag_quality::CandidateOrigin;

    let infer = InferFormatAdapter;
    let md = PageIndexMarkdownAdapter;
    let fuzzy = FuzzyStrsimAdapter::new("r1", vec!["rust".to_string()]);
    let dict =
        DeterministicDictAdapter::new("r1", vec!["heading".to_string(), "query".to_string()])
            .expect("dict");

    // Case 1: Document does NOT contain "heading" or "query" -> must NOT leak from SpanKind::Role.
    let res1 = run_pipeline(
        b"# Rust Tagger\n\nPlain body text.\n",
        &ResourceLimits::default(),
        &PipelineAdapters {
            format_detector: Some(&infer),
            structured_parser: Some(&md),
            fuzzy_matcher: Some(&fuzzy),
            ..PipelineAdapters::default()
        },
    );
    assert!(!res1
        .candidates
        .iter()
        .any(|c| c.normalized_label == "heading" || c.normalized_label == "query"));
    // Structural span must still be accounted for in analyzed_ranges.
    assert!(!res1.analyzed_ranges.is_empty());

    // Case 2: Document ACTUALLY contains "heading" and "query" -> emitted properly by SpanKind::Content.
    let res2 = run_pipeline(
        b"# Title\n\nThe heading and query terms appear here.\n",
        &ResourceLimits::default(),
        &PipelineAdapters {
            format_detector: Some(&infer),
            structured_parser: Some(&md),
            dict_matcher: Some(&dict),
            fuzzy_matcher: Some(&fuzzy),
            ..PipelineAdapters::default()
        },
    );
    assert!(res2
        .candidates
        .iter()
        .any(|c| c.normalized_label == "heading"
            && c.origin == CandidateOrigin::UnresolvedCandidate
            && c.provenances.iter().any(|p| p.parser_id == "daachorse+aho-corasick")));
    assert!(res2
        .candidates
        .iter()
        .any(|c| c.normalized_label == "query"
            && c.origin == CandidateOrigin::UnresolvedCandidate
            && c.provenances.iter().any(|p| p.parser_id == "daachorse+aho-corasick")));
}
