use cosm_tagg::{inspect_bytes, SourceAnchor, SourceEvidence};
use std::time::Instant;

fn main() {
    let iterations = 2_000usize;
    let input = br#"{"items":[true,null,3.5],"name":"cosm-tagg"}"#;
    let unknown_input = b"\x00\x01not-a-known-format";
    let evidence = SourceEvidence {
        object_id: Some(1),
        anchor: SourceAnchor {
            source_id: "bench".into(),
            offset: 0,
            length: input.len() as u64,
        },
        expected_hash: None,
    };
    let mut samples = Vec::with_capacity(iterations);
    let started = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..iterations {
        let sample_started = Instant::now();
        let observation =
            inspect_bytes(input, evidence.clone()).expect("benchmark fixture must parse");
        checksum ^= observation.evidence.content_hash[0] as u64;
        samples.push(sample_started.elapsed().as_nanos() as u64);
    }
    let elapsed = started.elapsed();
    samples.sort_unstable();
    let percentile = |percent: usize| samples[(samples.len() - 1) * percent / 100];
    let unknown_evidence = SourceEvidence {
        object_id: Some(2),
        anchor: SourceAnchor {
            source_id: "bench-unknown".into(),
            offset: 0,
            length: unknown_input.len() as u64,
        },
        expected_hash: None,
    };
    let mut unknown_samples = Vec::with_capacity(iterations);
    let unknown_started = Instant::now();
    for _ in 0..iterations {
        let sample_started = Instant::now();
        let observation = inspect_bytes(unknown_input, unknown_evidence.clone())
            .expect("unknown benchmark fixture must be readable");
        assert_eq!(observation.state, cosm_tagg::DetectionState::Unknown);
        unknown_samples.push(sample_started.elapsed().as_nanos() as u64);
    }
    let unknown_elapsed = unknown_started.elapsed();
    unknown_samples.sort_unstable();
    let unknown_percentile =
        |percent: usize| unknown_samples[(unknown_samples.len() - 1) * percent / 100];
    let seconds = elapsed.as_secs_f64();
    let unknown_seconds = unknown_elapsed.as_secs_f64();
    let rss_kib = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("VmHWM:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|value| value.parse::<u64>().ok())
        });
    println!(
        "{{\"iterations\":{},\"input_bytes\":{},\"bytes_per_sec\":{:.3},\"objects_per_sec\":{:.3},\"p50_ns\":{},\"p95_ns\":{},\"p99_ns\":{},\"peak_rss_kib\":{},\"read_bytes\":{},\"cache_mode\":\"in_memory_only\",\"cold_warm_cache\":\"NOT_APPLICABLE_IN_MEMORY\",\"unknown_input\":{{\"input_bytes\":{},\"bytes_per_sec\":{:.3},\"objects_per_sec\":{:.3},\"p50_ns\":{},\"p95_ns\":{},\"p99_ns\":{}}},\"checksum\":{}}}",
        iterations,
        input.len(),
        (iterations * input.len()) as f64 / seconds,
        iterations as f64 / seconds,
        percentile(50),
        percentile(95),
        percentile(99),
        rss_kib.map_or_else(|| "null".into(), |value| value.to_string()),
        iterations * input.len(),
        unknown_input.len(),
        (iterations * unknown_input.len()) as f64 / unknown_seconds,
        iterations as f64 / unknown_seconds,
        unknown_percentile(50),
        unknown_percentile(95),
        unknown_percentile(99),
        checksum
    );
}
