#![forbid(unsafe_code)]

#[cfg(feature = "adapter-fuzzy")]
#[test]
fn fuzzy_strsim_prioritizes_exact_and_is_deterministic_1000x() {
    use cosm_tagg::adapters::fuzzy_strsim::FuzzyStrsimAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    let adapter = FuzzyStrsimAdapter::new(
        "dict-r1",
        vec![
            "deterministic".to_string(),
            "determinism".to_string(),
            "tagger".to_string(),
        ],
    );
    let limits = ResourceLimits::default();
    let baseline = run_isolated_slice(&adapter, b"deterministic", &limits);
    assert_eq!(baseline.state, ParseState::Confirmed);
    assert!(baseline
        .attributes
        .iter()
        .any(|(k, v)| k == "semantic_identity" && v == "false"));
    assert!(baseline
        .attributes
        .iter()
        .any(|(k, _)| k == "exact:deterministic"));

    for _ in 0..1000 {
        let again = run_isolated_slice(&adapter, b"deterministic", &limits);
        assert_eq!(baseline, again);
    }

    let fuzzy = run_isolated_slice(&adapter, b"deterministc", &limits);
    assert_eq!(fuzzy.state, ParseState::Undetermined);
    assert!(fuzzy
        .attributes
        .iter()
        .any(|(k, _)| k.starts_with("fuzzy_candidate:")));
}

#[cfg(feature = "adapter-yake")]
#[test]
fn yake_rust_marks_statistical_and_is_deterministic_1000x() {
    use cosm_tagg::adapters::keyword_yake::YakeAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    let adapter = YakeAdapter::new("en", 3);
    let limits = ResourceLimits::default();
    let sample = b"Deterministic data tagging preserves source byte ranges and avoids unauthorized tag ID allocation.";
    let baseline = run_isolated_slice(&adapter, sample, &limits);
    assert_eq!(baseline.state, ParseState::Undetermined);
    assert!(baseline
        .attributes
        .iter()
        .any(|(k, v)| k == "origin" && v == "statistical_candidate"));
    assert!(!baseline.spans.is_empty());
    for (_, sp) in &baseline.spans {
        assert!(sp.start <= sp.end && sp.end <= sample.len());
    }

    for _ in 0..1000 {
        let again = run_isolated_slice(&adapter, sample, &limits);
        assert_eq!(baseline, again);
    }

    let corrupt = run_isolated_slice(&adapter, &[0xff, 0xfe, 0xfd], &limits);
    assert_eq!(corrupt.state, ParseState::Corrupted);
}

#[cfg(feature = "adapter-pdf")]
#[test]
fn pdf_oxide_isolates_corrupt_and_non_pdf_and_separates_spans() {
    use cosm_tagg::adapters::pdf_extract::PdfOxideAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    let adapter = PdfOxideAdapter::new(8);
    let limits = ResourceLimits::default();

    let non_pdf = run_isolated_slice(&adapter, b"not a pdf", &limits);
    assert_eq!(non_pdf.state, ParseState::Unsupported);
    assert!(non_pdf.spans.is_empty());

    let corrupt = run_isolated_slice(&adapter, b"%PDF-1.7\ngarbage-truncated", &limits);
    assert_eq!(corrupt.state, ParseState::Corrupted);
    assert!(corrupt.spans.is_empty());

    // Minimal valid single-page PDF with text "Hello COSM"
    let minimal_pdf = b"%PDF-1.4\n1 0 obj<< /Type /Catalog /Pages 2 0 R >>endobj\n2 0 obj<< /Type /Pages /Kids [3 0 R] /Count 1 >>endobj\n3 0 obj<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>endobj\n4 0 obj<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>endobj\n5 0 obj<< /Length 44 >>stream\nBT /F1 12 Tf 50 100 Td (Hello COSM) Tj ET\nendstream\nendobj\ntrailer<< /Root 1 0 R >>\n%%EOF\n";
    let parsed = run_isolated_slice(&adapter, minimal_pdf, &limits);
    // Regardless of whether parser recovers missing xref table, it MUST NOT panic
    // and MUST NOT emit extracted text spans as raw PDF byte ranges.
    assert!(parsed.spans.is_empty());
    assert!(matches!(
        parsed.state,
        ParseState::Confirmed | ParseState::Undetermined | ParseState::Corrupted
    ));
}

#[cfg(feature = "adapter-vibrato")]
#[test]
fn vibrato_offline_with_local_ipadic_when_present() {
    use std::fs::File;
    use std::path::Path;

    use cosm_tagg::adapters::ja_vibrato::VibratoAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    let dict_path = Path::new("/mnt/thpdoc/dev_support/oss-dicts/ipadic-mecab-2_7_0/system.dic.zst");
    if !dict_path.exists() {
        // Dictionary absent must not break other adapters or core.
        return;
    }

    let file = File::open(dict_path).expect("open local IPADIC");
    let adapter = VibratoAdapter::from_zst_reader(
        file,
        "ipadic-mecab-2_7_0",
        "82a6da70bb4a17be70f20ff44f650f9ad1d2b0b4fcb2f39c17fc797f92d0ab75",
    )
    .expect("load vibrato dict");

    let text = "決定論的データタガーは原本バイト位置を保持し、未承認IDを発行しません。".as_bytes();
    let limits = ResourceLimits::default();
    let obs = run_isolated_slice(&adapter, text, &limits);
    assert_eq!(obs.state, ParseState::Confirmed);
    assert!(!obs.spans.is_empty());
    for (surface, sp) in &obs.spans {
        assert_eq!(&text[sp.start..sp.end], surface.as_bytes());
    }
}
