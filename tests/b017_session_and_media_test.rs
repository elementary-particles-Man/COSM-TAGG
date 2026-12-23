#![forbid(unsafe_code)]

#[cfg(feature = "adapter-video")]
#[test]
fn b017_video_mov_avi_ts_and_subtitle_track_inspection() {
    use std::path::Path;

    use cosm_tagg::adapters::video_ffmpeg::FfmpegVideoAdapter;
    use cosm_tagg::parser_contract::ParseState;

    let fix = Path::new("/mnt/thpdoc/dev_support/tagger-b015-fixtures");
    assert!(fix.exists(), "required fixture dir missing");

    let video = FfmpegVideoAdapter;
    for (name, expect_sub) in [
        ("sample.mov", "0"),
        ("sample.avi", "0"),
        ("sample.ts", "0"),
        ("sample_sub.mkv", "1"),
    ] {
        let p = fix.join(name);
        assert!(p.exists(), "required video fixture missing: {}", p.display());
        let obs = video.inspect_path(&p);
        assert_eq!(obs.state, ParseState::Confirmed, "failed for {name}: {:?}", obs.attributes);
        let attr = |k: &str| {
            obs.attributes
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.as_str())
                .unwrap_or("")
        };
        assert_eq!(attr("video_track_count"), "1");
        assert_eq!(attr("subtitle_track_count"), expect_sub, "sub count mismatch for {name}");
        println!(
            "B017_VIDEO file={name} v={} a={} s={}",
            attr("video_track_count"),
            attr("audio_track_count"),
            attr("subtitle_track_count")
        );
    }
}

#[cfg(all(feature = "adapter-nsfw", feature = "adapter-video"))]
#[test]
fn b017_persistent_ort_session_continuous_video_and_animated_gif() {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use cosm_tagg::adapters::nsfw_ort::{OrtNsfwAdapter, OrtNsfwSession};
    use cosm_tagg::adapters::video_ffmpeg::FfmpegVideoAdapter;
    use cosm_tagg::nsfw_contract::{evaluate_video_nsfw, NsfwState};
    use cosm_tagg::parser_contract::ResourceLimits;

    let fix = Path::new("/mnt/thpdoc/dev_support/tagger-b015-fixtures");
    let adapter = OrtNsfwAdapter {
        python_bin: PathBuf::from("/mnt/thpdoc/dev_support/nsfw-ort-venv/bin/python"),
        helper_script: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/nsfw_infer_ort.py"),
        model_path: PathBuf::from(
            "/mnt/thpdoc/dev_support/oss-models/falconsai-nsfw-onnx/model.onnx",
        ),
        model_id: "onnx-community/nsfw_image_detection-ONNX".to_string(),
        model_revision: "1ceb3c7fe1e9f3f2507e6df577437f23a9149fd5".to_string(),
        model_sha256: "a4316a4fb750169ac4fcabaabee1fcbd982b0ee8c0cc63fe3e944954bb9a7d9c"
            .to_string(),
        input_size: 224,
        nsfw_threshold: 0.5,
    };

    let t_e2e = Instant::now();
    let mut session = OrtNsfwSession::spawn(&adapter).expect("spawn persistent ORT session");
    let limits = ResourceLimits::default();

    // 1. Continuous video frames from sample.mp4
    let vid_frames = FfmpegVideoAdapter
        .extract_frames_interval(&fix.join("sample.mp4"), 200, 3, &limits)
        .expect("extract mp4 frames");
    let mut vid_states = Vec::new();
    let mut vid_infer_ms = 0.0f32;
    for (i, f) in vid_frames.frames.iter().enumerate() {
        let tmp = PathBuf::from(format!("/tmp/cosm_b017_mp4_{i}.png"));
        fs::write(&tmp, &f.png_bytes).unwrap();
        let (a, _sfw, _nsfw, ms) = session.classify_next(&tmp).expect("infer mp4 frame");
        let _ = fs::remove_file(&tmp);
        vid_states.push(a.state);
        vid_infer_ms += ms;
    }
    let vid_agg = evaluate_video_nsfw(&vid_states, vid_states.len() + 2, Some(&adapter.model_id), Some(&adapter.model_revision));
    assert_eq!(vid_agg.state, NsfwState::PartialFrameAnalysis);

    // 2. Animated GIF multi-frame inference through the SAME resident session (no reload!)
    let gif_frames = FfmpegVideoAdapter
        .extract_frames_interval(&fix.join("sample_anim.gif"), 200, 3, &limits)
        .expect("extract gif frames");
    assert!(gif_frames.frames.len() >= 2, "expected multiple frames from animated gif");
    let mut gif_states = Vec::new();
    let mut gif_infer_ms = 0.0f32;
    for (i, f) in gif_frames.frames.iter().enumerate() {
        let tmp = PathBuf::from(format!("/tmp/cosm_b017_gif_{i}.png"));
        fs::write(&tmp, &f.png_bytes).unwrap();
        let (a, _sfw, _nsfw, ms) = session.classify_next(&tmp).expect("infer gif frame");
        let _ = fs::remove_file(&tmp);
        gif_states.push(a.state);
        gif_infer_ms += ms;
    }
    let e2e_ms = t_e2e.elapsed().as_millis();
    println!(
        "B017_SESSION load_ms={:.1} mp4_frames={} mp4_infer_sum_ms={vid_infer_ms:.1} gif_frames={} gif_infer_sum_ms={gif_infer_ms:.1} e2e_ms={e2e_ms} partial_vid={:?}",
        session.load_ms,
        vid_states.len(),
        gif_states.len(),
        vid_agg.state
    );
}
