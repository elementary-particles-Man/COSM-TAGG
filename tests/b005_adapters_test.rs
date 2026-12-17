use cosm_tagg::parser_contract::{run_isolated_slice, ByteSpan, ParseState, ParserContract, ParserMeta, ResourceLimits};

struct PanicParser;
impl ParserContract for PanicParser {
    fn meta(&self) -> ParserMeta {
        ParserMeta { parser_id: "panic-test", revision: "0.1", feature_set: "core" }
    }
    fn parse_slice(&self, _input: &[u8], _limits: &ResourceLimits) -> cosm_tagg::parser_contract::NormalizedObservation {
        panic!("simulated parser panic");
    }
}

#[test]
fn core_isolation_catches_panic_and_size_limit() {
    let limits = ResourceLimits { max_input_bytes: 8, ..Default::default() };
    let over = run_isolated_slice(&PanicParser, b"123456789", &limits);
    assert_eq!(over.state, ParseState::ResourceLimitExceeded);

    let panicked = run_isolated_slice(&PanicParser, b"ok", &limits);
    assert_eq!(panicked.state, ParseState::ParserFailure);
    assert!(ByteSpan::checked_new(2, 1, 5).is_none());
    assert!(ByteSpan::checked_new(1, 6, 5).is_none());
}

#[cfg(feature = "adapter-infer")]
#[test]
fn infer_separates_magic_from_confirmed() {
    use cosm_tagg::adapters::format_infer::InferFormatAdapter;
    let obs = run_isolated_slice(&InferFormatAdapter, b"\xFF\xD8\xFF", &ResourceLimits::default());
    assert_eq!(obs.state, ParseState::Undetermined);
    let unk = run_isolated_slice(&InferFormatAdapter, b"COSM_UNKNOWN", &ResourceLimits::default());
    assert_eq!(unk.state, ParseState::Unknown);
}

#[cfg(feature = "adapter-markdown")]
#[test]
fn markdown_preserves_byte_range_and_filters_codeblock() {
    use cosm_tagg::adapters::markdown_pageindex::PageIndexMarkdownAdapter;
    let md = "\u{FEFF}# S1\r\n## Prompt\r\n🚀\r\n```\r\n## Fake\r\n```\r\n## Response\r\n";
    let obs = run_isolated_slice(&PageIndexMarkdownAdapter, md.as_bytes(), &ResourceLimits::default());
    assert_eq!(obs.state, ParseState::Confirmed);
    assert!(obs.source_sha256_hex.is_some());
    assert_eq!(obs.spans.len(), 2);
    for (_, sp) in &obs.spans {
        assert!(!md[sp.start..sp.end].contains("Fake"));
    }
}

#[cfg(feature = "adapter-media")]
#[test]
fn media_corrupt_jpeg_does_not_panic() {
    use cosm_tagg::adapters::media_exif::NomExifMediaAdapter;
    let obs = run_isolated_slice(&NomExifMediaAdapter, b"\xFF\xD8\xFF\xE1\x00\x10Exif\x00\x00BAD", &ResourceLimits::default());
    assert_eq!(obs.state, ParseState::Corrupted);
}

#[cfg(feature = "adapter-dict")]
#[test]
fn dict_deterministic_overlapping_matches() {
    use cosm_tagg::adapters::dict_matcher::DeterministicDictAdapter;
    let adapter = DeterministicDictAdapter::new("v1", vec!["決定論".into(), "決定論的".into()]).unwrap();
    let (obs, ac) = adapter.match_both("決定論的実装", &ResourceLimits::default());
    assert_eq!(obs.state, ParseState::Confirmed);
    assert_eq!(obs.spans.len(), 2);
    assert_eq!(ac.len(), 2);
}

#[cfg(feature = "adapter-archive")]
#[test]
fn archive_rejects_unsupported_without_panic() {
    use cosm_tagg::adapters::archive_guard::SafeArchiveGuardAdapter;
    let obs = run_isolated_slice(&SafeArchiveGuardAdapter, b"NOT_AN_ARCHIVE", &ResourceLimits::default());
    assert_eq!(obs.state, ParseState::Unsupported);
}
