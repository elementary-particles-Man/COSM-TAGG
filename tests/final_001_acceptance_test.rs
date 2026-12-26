#![forbid(unsafe_code)]

#[cfg(all(feature = "adapter-video", feature = "adapter-dict"))]
#[test]
fn final_001_subtitle_text_connects_to_tag_pipeline() {
    use std::path::Path;

    use cosm_tagg::adapters::dict_matcher::DeterministicDictAdapter;
    use cosm_tagg::adapters::video_ffmpeg::FfmpegVideoAdapter;
    use cosm_tagg::parser_contract::ResourceLimits;
    use cosm_tagg::pipeline::{run_pipeline, PipelineAdapters};
    use cosm_tagg::tag_quality::CandidateOrigin;
    use cosm_tagg::{DictionaryEntry, DictionaryVersion, TagPair, Vocabulary};

    let sub_mkv = Path::new("/mnt/thpdoc/dev_support/tagger-b015-fixtures/sample_sub.mkv");
    assert!(sub_mkv.exists(), "required sample_sub.mkv fixture missing");

    let limits = ResourceLimits::default();
    let srt = FfmpegVideoAdapter
        .extract_subtitle_text(sub_mkv, &limits)
        .expect("extract embedded SRT subtitle");
    assert!(srt.contains("COSM deterministic subtitle test"), "got: {srt}");

    let v = DictionaryVersion::new("test.final001", 1, "r1");
    let vocab = Vocabulary::new(
        v.clone(),
        vec![DictionaryEntry {
            version: v,
            tag: TagPair {
                group_id: 300,
                tag_id: 1,
            },
            labels: vec!["deterministic".to_string(), "subtitle".to_string()],
        }],
    )
    .expect("vocab");
    let dict = DeterministicDictAdapter::new(
        "r1",
        vec!["deterministic".to_string(), "subtitle".to_string()],
    )
    .expect("dict");

    let result = run_pipeline(
        srt.as_bytes(),
        &limits,
        &PipelineAdapters {
            dict_matcher: Some(&dict),
            vocab: Some(&vocab),
            ..PipelineAdapters::default()
        },
    );
    assert!(result.candidates.iter().any(|c| {
        c.origin == CandidateOrigin::ConfirmedObservation
            && c.normalized_label == "deterministic"
            && c.resolved_tag == Some(TagPair { group_id: 300, tag_id: 1 })
    }));
    println!("FINAL_001_SUB_PIPELINE srt_bytes={} confirmed_hits={}", srt.len(), result.candidates.len());
}
