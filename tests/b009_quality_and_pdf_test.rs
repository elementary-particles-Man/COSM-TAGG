#![forbid(unsafe_code)]

#[cfg(all(
    feature = "adapter-infer",
    feature = "adapter-markdown",
    feature = "adapter-dict",
    feature = "adapter-yake",
    feature = "adapter-fuzzy"
))]
#[test]
fn b009_fp_breakdown_and_non_destructive_grouping() {
    use std::collections::BTreeSet;

    use cosm_tagg::adapters::dict_matcher::DeterministicDictAdapter;
    use cosm_tagg::adapters::format_infer::InferFormatAdapter;
    use cosm_tagg::adapters::fuzzy_strsim::FuzzyStrsimAdapter;
    use cosm_tagg::adapters::keyword_yake::YakeAdapter;
    use cosm_tagg::adapters::markdown_pageindex::PageIndexMarkdownAdapter;
    use cosm_tagg::normalize_label;
    use cosm_tagg::parser_contract::ResourceLimits;
    use cosm_tagg::pipeline::{run_pipeline, PipelineAdapters};
    use cosm_tagg::tag_quality::{
        evaluate_quality_by_origin, group_candidates, QualityExpectation,
    };
    use cosm_tagg::{DictionaryEntry, DictionaryVersion, TagPair, Vocabulary};

    // Identical B-008 fixture and expectation (NEVER altered to game Precision).
    let version = DictionaryVersion::new("test.b008", 1, "fixture-r1");
    let vocab = Vocabulary::new(
        version.clone(),
        vec![
            DictionaryEntry {
                version: version.clone(),
                tag: TagPair {
                    group_id: 100,
                    tag_id: 1,
                },
                labels: vec!["rust".to_string()],
            },
            DictionaryEntry {
                version: version.clone(),
                tag: TagPair {
                    group_id: 100,
                    tag_id: 2,
                },
                labels: vec!["deterministic".to_string()],
            },
            DictionaryEntry {
                version,
                tag: TagPair {
                    group_id: 100,
                    tag_id: 3,
                },
                labels: vec!["byte range".to_string()],
            },
        ],
    )
    .expect("vocab");

    let infer = InferFormatAdapter;
    let md = PageIndexMarkdownAdapter;
    let dict = DeterministicDictAdapter::new(
        "fixture-r1",
        vec![
            "rust".to_string(),
            "deterministic".to_string(),
            "byte range".to_string(),
        ],
    )
    .expect("dict");
    let yake = YakeAdapter::new("en", 2);
    let fuzzy = FuzzyStrsimAdapter::new(
        "fixture-r1",
        vec!["rust".to_string(), "deterministic".to_string()],
    );

    let input = b"# Deterministic Rust Tagger\n\nThis deterministic rust tool preserves byte range provenance.\n";
    let expectation = QualityExpectation {
        required_labels: vec![
            "rust".to_string(),
            "deterministic".to_string(),
            "byte range".to_string(),
        ],
        allowed_labels: vec![
            "deterministic rust tagger".to_string(),
            "rust tool".to_string(),
            "tool".to_string(),
            "tagger".to_string(),
            "preserves".to_string(),
            "provenance".to_string(),
            "byte".to_string(),
            "range".to_string(),
        ],
        forbidden_labels: vec!["forbidden-label".to_string()],
    };

    let result = run_pipeline(
        input,
        &ResourceLimits::default(),
        &PipelineAdapters {
            format_detector: Some(&infer),
            structured_parser: Some(&md),
            dict_matcher: Some(&dict),
            keyphrase_extractor: Some(&yake),
            fuzzy_matcher: Some(&fuzzy),
            vocab: Some(&vocab),
            ..PipelineAdapters::default()
        },
    );

    // Enumerate every single FP label from the full candidate pool.
    let known: BTreeSet<String> = expectation
        .required_labels
        .iter()
        .chain(expectation.allowed_labels.iter())
        .map(|s| normalize_label(s))
        .collect();
    let mut fp_labels: BTreeSet<String> = BTreeSet::new();
    for c in &result.candidates {
        if !known.contains(&c.normalized_label) {
            fp_labels.insert(c.normalized_label.clone());
            println!(
                "B009_FP_DETAIL label={:?} origin={:?} parsers={:?}",
                c.normalized_label,
                c.origin,
                c.provenances
                    .iter()
                    .map(|p| format!("{}:{}", p.parser_id, p.rule))
                    .collect::<Vec<_>>()
            );
        }
    }
    assert_eq!(
        fp_labels.len(),
        5,
        "after B-010 SpanKind::Role fix, only the 5 statistical bigrams remain"
    );
    assert!(!fp_labels.contains("heading"));
    assert!(!fp_labels.contains("query"));

    // Confirmed-only vs full pool evaluation.
    let (confirmed_m, full_m) = evaluate_quality_by_origin(&result.candidates, &expectation);
    println!(
        "B009_QUALITY_CONFIRMED tp={} fp={} fn={} precision={:.3} recall={:.3} f1={:.3} redundant={:.3}",
        confirmed_m.tp,
        confirmed_m.fp,
        confirmed_m.fn_count,
        confirmed_m.precision,
        confirmed_m.recall,
        confirmed_m.f1,
        confirmed_m.redundant_rate
    );
    println!(
        "B009_QUALITY_FULL      tp={} fp={} fn={} precision={:.3} recall={:.3} f1={:.3} redundant={:.3}",
        full_m.tp, full_m.fp, full_m.fn_count, full_m.precision, full_m.recall, full_m.f1, full_m.redundant_rate
    );
    assert_eq!(confirmed_m.tp, 3);
    assert_eq!(confirmed_m.fn_count, 0);
    assert_eq!(confirmed_m.precision, 1.0);
    assert_eq!(confirmed_m.recall, 1.0);
    assert_eq!(full_m.fp, 5);

    // Non-destructive grouping invariant: ZERO information loss.
    let groups = group_candidates(&result.candidates);
    let grouped_members: usize = groups.iter().map(|g| g.members.len()).sum();
    let grouped_provs: usize = groups.iter().map(|g| g.total_provenances).sum();
    let orig_provs: usize = result.candidates.iter().map(|c| c.provenances.len()).sum();
    assert_eq!(grouped_members, result.candidates.len());
    assert_eq!(grouped_provs, orig_provs);
    println!(
        "B009_GROUPING candidates={} groups={} provenances={} info_loss=0",
        result.candidates.len(),
        groups.len(),
        grouped_provs
    );
}

#[cfg(feature = "adapter-pdf")]
#[test]
fn b009_pdf_legacy_crypto_and_partial_page_tracking() {
    use std::fs;
    use std::path::Path;

    use cosm_tagg::adapters::pdf_extract::PdfOxideAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ResourceLimits};

    let root = Path::new("/mnt/thpdoc/dev_support/oss-sources/pdf_oxide/tests/fixtures");
    assert!(
        root.exists(),
        "required PDF fixture root missing (no vacuous pass): {}",
        root.display()
    );

    let adapter = PdfOxideAdapter::new(16);
    let limits = ResourceLimits::default();

    let kampo = fs::read(root.join("vertical_cjk/kampo.pdf")).expect("kampo");
    let obs_k = run_isolated_slice(&adapter, &kampo, &limits);
    assert!(obs_k.spans.is_empty());
    let k_chars = obs_k
        .attributes
        .iter()
        .find(|(k, _)| k == "extracted_char_count")
        .map(|(_, v)| v.as_str())
        .unwrap_or("0");
    println!(
        "B009_KAMPO_LEGACY_CRYPTO state={:?} chars={k_chars} attrs={:?}",
        obs_k.state,
        obs_k
            .attributes
            .iter()
            .filter(|(k, _)| !k.starts_with("page_"))
            .collect::<Vec<_>>()
    );

    let long_pdf = fs::read(root.join("1008.3918v2.pdf")).expect("long pdf");
    let obs_l = run_isolated_slice(&adapter, &long_pdf, &limits);
    assert!(obs_l.spans.is_empty());
    let attr = |key: &str| {
        obs_l
            .attributes
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    };
    assert_eq!(attr("partial_extraction"), "true");
    assert_eq!(attr("analyzed_pages"), "16");
    assert_eq!(attr("unanalyzed_pages"), "13");
    println!(
        "B009_PARTIAL_PDF state={:?} pages={} analyzed={} unanalyzed={} partial={}",
        obs_l.state,
        attr("page_count"),
        attr("analyzed_pages"),
        attr("unanalyzed_pages"),
        attr("partial_extraction")
    );
}
