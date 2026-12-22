#![forbid(unsafe_code)]

#[cfg(all(
    feature = "adapter-infer",
    feature = "adapter-markdown",
    feature = "adapter-dict",
    feature = "adapter-yake",
    feature = "adapter-fuzzy"
))]
#[test]
fn integrated_pipeline_quality_eval_and_determinism_1000x() {
    use cosm_tagg::adapters::dict_matcher::DeterministicDictAdapter;
    use cosm_tagg::adapters::format_infer::InferFormatAdapter;
    use cosm_tagg::adapters::fuzzy_strsim::FuzzyStrsimAdapter;
    use cosm_tagg::adapters::keyword_yake::YakeAdapter;
    use cosm_tagg::adapters::markdown_pageindex::PageIndexMarkdownAdapter;
    use cosm_tagg::parser_contract::ResourceLimits;
    use cosm_tagg::pipeline::{run_pipeline, PipelineAdapters};
    use cosm_tagg::tag_quality::{evaluate_quality, CandidateOrigin, QualityExpectation};
    use cosm_tagg::{DictionaryEntry, DictionaryVersion, TagPair, Vocabulary};

    // Test-only dictionary (NOT a formal COSM-OS dictionary).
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
    .expect("test vocab");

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
    .expect("dict adapter");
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

    let limits = ResourceLimits::default();
    let baseline = run_pipeline(
        input,
        &limits,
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

    // Every single required label must be present as ConfirmedObservation with exact TagPair.
    for req in &["rust", "deterministic", "byte range"] {
        assert!(
            baseline.candidates.iter().any(|c| {
                c.origin == CandidateOrigin::ConfirmedObservation
                    && c.normalized_label == *req
                    && c.resolved_tag.is_some()
            }),
            "missing confirmed tag for {req}"
        );
    }

    // Statistical candidates must never carry a resolved TagPair.
    for c in &baseline.candidates {
        if c.origin != CandidateOrigin::ConfirmedObservation {
            assert_eq!(c.resolved_tag, None);
        }
    }

    let metrics = evaluate_quality(&baseline.candidates, &expectation);
    assert_eq!(metrics.fn_count, 0);
    assert_eq!(metrics.missing_required_rate, 0.0);
    assert_eq!(metrics.missing_provenance_rate, 0.0);
    assert!(metrics.recall == 1.0);
    println!(
        "B008_QUALITY_METRICS tp={} fp={} fn={} precision={:.3} recall={:.3} f1={:.3} redundant={:.3} missing_prov={:.3}",
        metrics.tp,
        metrics.fp,
        metrics.fn_count,
        metrics.precision,
        metrics.recall,
        metrics.f1,
        metrics.redundant_rate,
        metrics.missing_provenance_rate
    );

    // 1000x determinism check across integrated pipeline output.
    for _ in 0..1000 {
        let again = run_pipeline(
            input,
            &limits,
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
        assert_eq!(baseline, again);
    }
}

#[cfg(feature = "adapter-pdf")]
#[test]
fn real_pdf_corpus_evaluation_no_panic_no_byte_range_confusion() {
    use std::fs;
    use std::path::Path;
    use std::time::Instant;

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
    let cases = [
        ("hello_structure.pdf", "en_structure"),
        ("multi_column_table.pdf", "multi_column_table"),
        ("merged_cell_table.pdf", "merged_cell_table"),
        ("vertical_cjk/kampo.pdf", "vertical_cjk_jp"),
        ("vertical_cjk/jo.pdf", "vertical_cjk_jp2"),
        ("encrypted_needs_password.pdf", "encrypted"),
        ("password_locked.pdf", "password_locked"),
        ("image_placements.pdf", "image_placements"),
        ("1008.3918v2.pdf", "long_en_paper"),
    ];

    for (rel, label) in cases {
        let p = root.join(rel);
        assert!(p.exists(), "required PDF fixture missing: {}", p.display());
        let bytes = fs::read(&p).expect("read pdf fixture");
        let start = Instant::now();
        let obs = run_isolated_slice(&adapter, &bytes, &limits);
        let elapsed_us = start.elapsed().as_micros();
        // STRICT INVARIANT: extracted text spans are NEVER emitted as raw PDF byte ranges.
        assert!(obs.spans.is_empty(), "pdf span leaked for {rel}");
        let pages = obs
            .attributes
            .iter()
            .find(|(k, _)| k == "page_count")
            .map(|(_, v)| v.as_str())
            .unwrap_or("n/a");
        let chars = obs
            .attributes
            .iter()
            .find(|(k, _)| k == "extracted_char_count")
            .map(|(_, v)| v.as_str())
            .unwrap_or("0");
        println!(
            "B008_PDF_EVAL file={rel} category={label} bytes={} state={:?} pages={pages} chars={chars} elapsed_us={elapsed_us}",
            bytes.len(),
            obs.state
        );
    }
}

#[cfg(feature = "adapter-vibrato")]
#[test]
fn vibrato_rejects_corrupt_dict_gracefully() {
    use cosm_tagg::adapters::ja_vibrato::VibratoAdapter;
    let err = match VibratoAdapter::from_zst_reader(&b"not-a-valid-zst-dict"[..], "bad", "0000") {
        Ok(_) => panic!("corrupt zst dict must be rejected"),
        Err(e) => e,
    };
    assert!(!err.trim().is_empty(), "error detail must be non-empty");
}
