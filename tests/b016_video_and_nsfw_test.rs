#![forbid(unsafe_code)]

#[cfg(all(feature = "adapter-video", feature = "adapter-image"))]
#[test]
fn b016_video_ffmpeg_real_inspect_and_frame_extraction() {
    use std::path::Path;

    use cosm_tagg::adapters::image_meta::ImageMetaAdapter;
    use cosm_tagg::adapters::video_ffmpeg::FfmpegVideoAdapter;
    use cosm_tagg::parser_contract::{run_isolated_slice, ParseState, ResourceLimits};

    let fix = Path::new("/mnt/thpdoc/dev_support/tagger-b015-fixtures");
    assert!(fix.exists(), "required B-015 fixture dir missing");

    let video = FfmpegVideoAdapter;
    let img_adapter = ImageMetaAdapter::default();
    let limits = ResourceLimits::default();

    for name in ["sample.mp4", "sample.mkv", "sample.webm"] {
        let p = fix.join(name);
        assert!(p.exists(), "required video fixture missing: {}", p.display());
        let obs = video.inspect_path(&p);
        assert_eq!(obs.state, ParseState::Confirmed, "inspect failed for {name}: {:?}", obs.attributes);
        let attr = |k: &str| {
            obs.attributes
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.as_str())
                .unwrap_or("")
        };
        assert_eq!(attr("video_track_count"), "1");
        assert_eq!(attr("audio_track_count"), "1");
        println!(
            "B016_VIDEO file={name} v_tracks={} a_tracks={} s_tracks={} fmt={}",
            attr("video_track_count"),
            attr("audio_track_count"),
            attr("subtitle_track_count"),
            attr("format_info")
        );

        let extracted = video
            .extract_frames_interval(&p, 250, 4, &limits)
            .expect("extract frames");
        assert!(!extracted.frames.is_empty(), "expected extracted frames for {name}");
        for f in &extracted.frames {
            let iobs = run_isolated_slice(&img_adapter, &f.png_bytes, &limits);
            assert_eq!(iobs.state, ParseState::Confirmed);
            let w = iobs
                .attributes
                .iter()
                .find(|(k, _)| k == "width")
                .map(|(_, v)| v.as_str())
                .unwrap_or("");
            let h = iobs
                .attributes
                .iter()
                .find(|(k, _)| k == "height")
                .map(|(_, v)| v.as_str())
                .unwrap_or("");
            assert_eq!((w, h), ("160", "120"));
        }
        println!(
            "B016_FRAMES file={name} count={} first_pts_ms={} truncated={}",
            extracted.frames.len(),
            extracted.frames[0].approx_pts_ms,
            extracted.truncated
        );
    }

    let missing = video.inspect_path(Path::new("/tmp/does-not-exist-cosm.mp4"));
    assert_eq!(missing.state, ParseState::Unsupported);
}

#[cfg(all(feature = "adapter-nsfw", feature = "adapter-video"))]
#[test]
fn b016_nsfw_ort_real_cpu_inference_on_image_and_video_frame() {
    use std::fs;
    use std::path::{Path, PathBuf};

    use cosm_tagg::adapters::nsfw_ort::OrtNsfwAdapter;
    use cosm_tagg::adapters::video_ffmpeg::FfmpegVideoAdapter;
    use cosm_tagg::nsfw_contract::{evaluate_video_nsfw, NsfwState};
    use cosm_tagg::parser_contract::ResourceLimits;

    let python_bin = PathBuf::from("/mnt/thpdoc/dev_support/nsfw-ort-venv/bin/python");
    let helper_script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/nsfw_infer_ort.py");
    let model_path = PathBuf::from(
        "/mnt/thpdoc/dev_support/oss-models/falconsai-nsfw-onnx/model.onnx",
    );
    let img_path = Path::new("/mnt/thpdoc/dev_support/tagger-b015-fixtures/sample.jpg");
    let vid_path = Path::new("/mnt/thpdoc/dev_support/tagger-b015-fixtures/sample.mp4");
    assert!(python_bin.exists(), "required ORT venv missing");
    assert!(model_path.exists(), "required NSFW ONNX model missing");
    assert!(img_path.exists(), "required sample.jpg missing");
    assert!(vid_path.exists(), "required sample.mp4 missing");

    let adapter = OrtNsfwAdapter {
        python_bin,
        helper_script,
        model_path,
        model_id: "onnx-community/nsfw_image_detection-ONNX".to_string(),
        model_revision: "1ceb3c7fe1e9f3f2507e6df577437f23a9149fd5".to_string(),
        model_sha256: "a4316a4fb750169ac4fcabaabee1fcbd982b0ee8c0cc63fe3e944954bb9a7d9c"
            .to_string(),
        input_size: 224,
        nsfw_threshold: 0.5,
    };

    let (a1, sfw1, nsfw1, load_ms, infer_ms) = adapter
        .classify_image_path(img_path)
        .expect("infer sample.jpg");
    let (a2, sfw2, nsfw2, _, _) = adapter
        .classify_image_path(img_path)
        .expect("infer sample.jpg 2nd");
    assert_eq!(a1.state, a2.state);
    assert!((sfw1 - sfw2).abs() < 1e-6 && (nsfw1 - nsfw2).abs() < 1e-6);
    println!(
        "B016_NSFW_IMG load_ms={load_ms:.1} infer_ms={infer_ms:.1} state={:?} sfw={sfw1:.4} nsfw={nsfw1:.4}",
        a1.state
    );

    // Real video frame extraction -> temp PNG -> real CPU ONNX inference -> non-SFW-defaulting aggregation
    let extracted = FfmpegVideoAdapter
        .extract_frames_interval(vid_path, 500, 1, &ResourceLimits::default())
        .expect("extract mp4 frame");
    let tmp_frame = PathBuf::from("/tmp/cosm_b016_mp4_frame0.png");
    fs::write(&tmp_frame, &extracted.frames[0].png_bytes).expect("write tmp frame");
    let (af, sfw_f, nsfw_f, _, infer_f_ms) = adapter
        .classify_image_path(&tmp_frame)
        .expect("infer mp4 frame");
    let _ = fs::remove_file(&tmp_frame);

    let agg = evaluate_video_nsfw(
        &[af.state],
        10,
        Some("onnx-community/nsfw_image_detection-ONNX"),
        Some("1ceb3c7fe1e9f3f2507e6df577437f23a9149fd5"),
    );
    assert_ne!(agg.state, NsfwState::SafeCandidate);
    println!(
        "B016_NSFW_VID infer_ms={infer_f_ms:.1} frame_state={:?} sfw={sfw_f:.4} nsfw={nsfw_f:.4} agg_partial={:?}",
        af.state, agg.state
    );
}
