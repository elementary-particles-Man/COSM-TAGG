#![forbid(unsafe_code)]

#[cfg(feature = "adapter-image")]
#[test]
fn b014_image_meta_adapter_handles_multiple_formats_and_corrupt_inputs() {
    use std::io::Cursor;

    use cosm_tagg::adapters::image_meta::ImageMetaAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ParserContract, ResourceLimits, SpanKind};
    use image::{ImageFormat, RgbaImage};

    let adapter = ImageMetaAdapter::default();
    assert_eq!(adapter.span_kind(), SpanKind::Role);
    let limits = ResourceLimits::default();

    let unknown = run_isolated_slice(&adapter, b"not-an-image", &limits);
    assert_eq!(unknown.state, ParseState::Unsupported);

    let corrupt_png = run_isolated_slice(&adapter, b"\x89PNG\r\n\x1a\ncorrupt", &limits);
    assert_eq!(corrupt_png.state, ParseState::Corrupted);

    let img = RgbaImage::new(8, 6);
    let formats = [
        (ImageFormat::Png, "Png"),
        (ImageFormat::Gif, "Gif"),
        (ImageFormat::Bmp, "Bmp"),
        (ImageFormat::Tiff, "Tiff"),
    ];
    for (fmt, expected_name) in formats {
        let mut buf = Vec::new();
        img.write_to(&mut Cursor::new(&mut buf), fmt)
            .expect("encode test image");
        let obs = run_isolated_slice(&adapter, &buf, &limits);
        assert_eq!(obs.state, ParseState::Confirmed, "failed for {expected_name}");
        assert!(obs.spans.is_empty());
        let attr = |k: &str| {
            obs.attributes
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.as_str())
                .unwrap_or("")
        };
        assert_eq!(attr("image_format"), expected_name);
        assert_eq!(attr("width"), "8");
        assert_eq!(attr("height"), "6");
        assert_eq!(attr("content_analysis"), "metadata_only_no_ai");
        println!(
            "B014_IMG fmt={expected_name} bytes={} color={} alpha={}",
            buf.len(),
            attr("color_type"),
            attr("has_alpha")
        );
    }

    // Dimension limit guard
    let mut png = Vec::new();
    img.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).unwrap();
    let tiny = ImageMetaAdapter { max_dimension: 4 };
    let over = run_isolated_slice(&tiny, &png, &limits);
    assert_eq!(over.state, ParseState::ResourceLimitExceeded);
}
