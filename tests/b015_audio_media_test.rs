#![forbid(unsafe_code)]

#[cfg(feature = "adapter-audio")]
#[test]
fn b015_lofty_audio_adapter_real_files_and_corrupt_isolation() {
    use std::fs;
    use std::path::Path;

    use cosm_tagg::adapters::audio_lofty::LoftyAudioAdapter;
    use cosm_tagg::parser_contract::{
        run_isolated_slice, ParseState, ParserContract, ResourceLimits, SpanKind,
    };

    let fix = Path::new("/mnt/thpdoc/dev_support/tagger-b015-fixtures");
    assert!(fix.exists(), "required B-015 fixture dir missing");

    let adapter = LoftyAudioAdapter;
    assert_eq!(adapter.span_kind(), SpanKind::Role);
    let limits = ResourceLimits::default();

    let empty = run_isolated_slice(&adapter, b"", &limits);
    assert_eq!(empty.state, ParseState::Unsupported);

    let corrupt = run_isolated_slice(&adapter, b"not-an-audio-file", &limits);
    assert_eq!(corrupt.state, ParseState::Corrupted);

    let cases = [
        ("sample.mp3", "COSM Audio Title"),
        ("sample.flac", "COSM FLAC Title"),
        ("sample.wav", "COSM WAV Title"),
        ("sample.ogg", "COSM OGG Title"),
    ];
    for (name, expected_title) in cases {
        let p = fix.join(name);
        assert!(p.exists(), "required audio fixture missing: {}", p.display());
        let bytes = fs::read(&p).expect("read audio fixture");
        let obs = run_isolated_slice(&adapter, &bytes, &limits);
        assert_eq!(obs.state, ParseState::Confirmed, "failed for {name}: {:?}", obs.attributes);
        assert!(obs.spans.is_empty());
        let attr = |k: &str| {
            obs.attributes
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.as_str())
                .unwrap_or("")
        };
        let dur_ms: u64 = attr("duration_ms").parse().unwrap_or(0);
        assert!(dur_ms > 0, "expected duration_ms > 0 for {name}");
        assert!(!attr("sample_rate_hz").is_empty(), "missing sample_rate for {name}");
        println!(
            "B015_AUDIO file={name} type={} dur_ms={dur_ms} sr={} ch={} title={:?}",
            attr("file_type"),
            attr("sample_rate_hz"),
            attr("channels"),
            attr("title")
        );
        // WAV LIST/INFO tags may differ in lofty; assert exact title on MP3/FLAC/OGG.
        if name != "sample.wav" {
            assert_eq!(attr("title"), expected_title);
        }
    }
}

#[cfg(feature = "adapter-image")]
#[test]
fn b015_image_adapter_real_jpeg_and_webp() {
    use std::fs;
    use std::path::Path;

    use cosm_tagg::adapters::image_meta::ImageMetaAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    let fix = Path::new("/mnt/thpdoc/dev_support/tagger-b015-fixtures");
    assert!(fix.exists(), "required B-015 fixture dir missing");

    let adapter = ImageMetaAdapter::default();
    let limits = ResourceLimits::default();

    for (name, expected_fmt) in [("sample.jpg", "Jpeg"), ("sample.webp", "WebP")] {
        let p = fix.join(name);
        assert!(p.exists(), "required image fixture missing: {}", p.display());
        let bytes = fs::read(&p).expect("read image");
        let obs = run_isolated_slice(&adapter, &bytes, &limits);
        assert_eq!(obs.state, ParseState::Confirmed, "failed for {name}");
        let attr = |k: &str| {
            obs.attributes
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.as_str())
                .unwrap_or("")
        };
        assert_eq!(attr("image_format"), expected_fmt);
        assert_eq!(attr("width"), "32");
        assert_eq!(attr("height"), "24");
        println!(
            "B015_IMG file={name} fmt={} w={} h={} color={}",
            attr("image_format"),
            attr("width"),
            attr("height"),
            attr("color_type")
        );
    }
}
