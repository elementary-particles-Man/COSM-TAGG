#![forbid(unsafe_code)]

#[cfg(all(feature = "adapter-vibrato", feature = "adapter-vaporetto"))]
#[test]
fn b011_side_by_side_vibrato_vs_vaporetto_comparison() {
    use std::fs::File;
    use std::path::Path;
    use std::time::Instant;

    use cosm_tagg::adapters::ja_vaporetto::VaporettoAdapter;
    use cosm_tagg::adapters::ja_vibrato::VibratoAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    let vib_path = Path::new("/mnt/thpdoc/dev_support/oss-dicts/ipadic-mecab-2_7_0/system.dic.zst");
    let vap_path = Path::new(
        "/mnt/thpdoc/dev_support/oss-dicts/vaporetto-bccwj-suw_c1.0/bccwj-suw_c1.0/bccwj-suw_c1.0.model.zst",
    );
    assert!(vib_path.exists(), "required vibrato IPADIC missing");
    assert!(vap_path.exists(), "required vaporetto model missing");

    let t_vib_load = Instant::now();
    let vib = VibratoAdapter::from_zst_reader(
        File::open(vib_path).expect("open ipadic"),
        "ipadic-mecab-2_7_0",
        "82a6da70bb4a17be70f20ff44f650f9ad1d2b0b4fcb2f39c17fc797f92d0ab75",
    )
    .expect("load vibrato");
    let vib_cold_ms = t_vib_load.elapsed().as_millis();

    let t_vap_load = Instant::now();
    let vap = VaporettoAdapter::from_zst_reader(
        File::open(vap_path).expect("open vaporetto model"),
        "bccwj-suw_c1.0",
        "87a9226c0628d1f14b328dd35d598450a193f5f1fa7d917328fdf39121bc1c5a",
    )
    .expect("load vaporetto");
    let vap_cold_ms = t_vap_load.elapsed().as_millis();

    let text = "決定論的データタガーはRustとPDF解析を活用し、原本バイト位置を保持します。";
    let bytes = text.as_bytes();
    let limits = ResourceLimits::default();

    let t_vib_run = Instant::now();
    let vib_obs = run_isolated_slice(&vib, bytes, &limits);
    let vib_warm_us = t_vib_run.elapsed().as_micros();

    let t_vap_run = Instant::now();
    let vap_obs = run_isolated_slice(&vap, bytes, &limits);
    let vap_warm_us = t_vap_run.elapsed().as_micros();

    assert_eq!(vib_obs.state, ParseState::Confirmed);
    assert_eq!(vap_obs.state, ParseState::Confirmed);

    // Every emitted token span must slice back identically to the original UTF-8 input.
    for (surf, sp) in &vib_obs.spans {
        assert_eq!(&bytes[sp.start..sp.end], surf.as_bytes());
    }
    for (surf, sp) in &vap_obs.spans {
        assert_eq!(&bytes[sp.start..sp.end], surf.as_bytes());
    }

    let key_terms = ["データ", "Rust", "PDF", "原本", "バイト", "位置"];
    let vib_hits = key_terms
        .iter()
        .filter(|t| vib_obs.spans.iter().any(|(s, _)| s == *t))
        .count();
    let vap_hits = key_terms
        .iter()
        .filter(|t| vap_obs.spans.iter().any(|(s, _)| s == *t))
        .count();

    println!(
        "B011_JA_CMP vibrato cold_ms={vib_cold_ms} warm_us={vib_warm_us} tokens={} key_hits={vib_hits}/{}",
        vib_obs.spans.len(),
        key_terms.len()
    );
    println!(
        "B011_JA_CMP vaporetto cold_ms={vap_cold_ms} warm_us={vap_warm_us} tokens={} key_hits={vap_hits}/{}",
        vap_obs.spans.len(),
        key_terms.len()
    );
    assert!(vib_hits >= 5 && vap_hits >= 4);
}

#[cfg(feature = "adapter-xml")]
#[test]
fn b011_quick_xml_extracts_text_ignores_scripts_and_guards_depth() {
    use cosm_tagg::adapters::xml_stream::QuickXmlAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    let adapter = QuickXmlAdapter;
    let xml = b"<html><head><title>COSM Doc</title><script>evil()</script></head><body><p>Deterministic XML</p></body></html>";
    let obs = run_isolated_slice(&adapter, xml, &ResourceLimits::default());
    assert_eq!(obs.state, ParseState::Confirmed);
    assert!(obs.spans.iter().any(|(t, _)| t == "COSM Doc"));
    assert!(obs.spans.iter().any(|(t, _)| t == "Deterministic XML"));
    assert!(!obs.spans.iter().any(|(t, _)| t.contains("evil")));

    // Depth limit guard
    let deep = b"<a><b><c><d>x</d></c></b></a>";
    let shallow_limits = ResourceLimits {
        max_depth: 2,
        ..ResourceLimits::default()
    };
    let obs_deep = run_isolated_slice(&adapter, deep, &shallow_limits);
    assert_eq!(obs_deep.state, ParseState::ResourceLimitExceeded);

    // Malformed XML isolation
    let bad = b"<a><b>unclosed";
    let obs_bad = run_isolated_slice(&adapter, bad, &ResourceLimits::default());
    assert_eq!(obs_bad.state, ParseState::Confirmed); // quick-xml streaming accepts EOF without strict validation unless configured; ensure no panic
    assert!(!obs_bad.spans.is_empty());
}
