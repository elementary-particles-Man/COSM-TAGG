#![forbid(unsafe_code)]

#[cfg(feature = "adapter-video")]
#[test]
fn b018_vfr_rational_comparison_and_dash_path_rejection() {
    use std::path::Path;

    use cosm_tagg::adapters::video_ffmpeg::{is_vfr_ratio, FfmpegVideoAdapter};
    use cosm_tagg::parser_contract::{ParseState, ResourceLimits};

    assert!(!is_vfr_ratio("30/1", "60/2"));
    assert!(!is_vfr_ratio("30000/1001", "30000/1001"));
    assert!(is_vfr_ratio("30000/1001", "25/1"));
    assert!(!is_vfr_ratio("0/0", "30/1"));

    let bad = FfmpegVideoAdapter.inspect_path(Path::new("-evil-option"));
    assert_eq!(bad.state, ParseState::Unsupported);
    assert!(FfmpegVideoAdapter
        .extract_frames_interval(Path::new("-evil-option"), 200, 1, &ResourceLimits::default())
        .is_err());
}

#[cfg(feature = "adapter-nsfw")]
#[test]
fn b018_json_parser_and_runtime_model_sha256_check() {
    use std::path::PathBuf;

    use cosm_tagg::adapters::nsfw_ort::{parse_json_f32, OrtNsfwAdapter, OrtNsfwSession};

    assert_eq!(parse_json_f32(r#"{"sfw" : 0.99, "nsfw": 0.01}"#, "sfw"), Some(0.99));
    assert_eq!(parse_json_f32(r#"{"sfw": 1e}"#, "sfw"), None);
    assert_eq!(parse_json_f32(r#"{"sfw": NaN}"#, "sfw"), None);
    assert_eq!(parse_json_f32(r#"{"sfw": Infinity}"#, "sfw"), None);

    let bad_adapter = OrtNsfwAdapter {
        python_bin: PathBuf::from("/mnt/thpdoc/dev_support/nsfw-ort-venv/bin/python"),
        helper_script: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/nsfw_infer_ort.py"),
        model_path: PathBuf::from(
            "/mnt/thpdoc/dev_support/oss-models/falconsai-nsfw-onnx/model.onnx",
        ),
        model_id: "onnx-community/nsfw_image_detection-ONNX".to_string(),
        model_revision: "1ceb3c7fe1e9f3f2507e6df577437f23a9149fd5".to_string(),
        model_sha256: "0000000000000000000000000000000000000000000000000000000000000000"
            .to_string(),
        input_size: 224,
        nsfw_threshold: 0.5,
    };
    let err = match OrtNsfwSession::spawn(&bad_adapter) {
        Ok(_) => panic!("mismatched model SHA-256 must be rejected"),
        Err(e) => e,
    };
    assert!(err.contains("model_sha256_mismatch"), "unexpected err: {err}");
}
