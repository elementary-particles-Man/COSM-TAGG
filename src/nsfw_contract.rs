//! Zero-dependency NSFW classification boundary contract (COSM-TAGGER-B-014 T-005).
//!
//! Hard invariants:
//! 1. `Undetermined` is NEVER conflated with `SafeCandidate` (SFW).
//! 2. Partial-frame analysis of a video can NEVER declare the entire video `SafeCandidate` (SFW).
//! 3. Any single frame flagged as `NsfwCandidate` escalates the video result to `NsfwCandidate`.
//! 4. Never issues authoritative TagIDs and never mutates access permissions.
//! 5. Local AI/ONNX classifier models are deferred; when absent, returns `ModelUnavailable`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NsfwState {
    Undetermined,
    ModelUnavailable,
    PartialFrameAnalysis,
    SafeCandidate,
    NsfwCandidate,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NsfwAssessment {
    pub state: NsfwState,
    pub model_id: Option<String>,
    pub model_revision: Option<String>,
    pub analyzed_frames: usize,
    pub total_frames: Option<usize>,
    pub evidence: String,
}

impl NsfwAssessment {
    pub fn model_unavailable(reason: impl Into<String>) -> Self {
        Self {
            state: NsfwState::ModelUnavailable,
            model_id: None,
            model_revision: None,
            analyzed_frames: 0,
            total_frames: None,
            evidence: reason.into(),
        }
    }
}

/// Aggregates frame-level NSFW states for a video without ever falsely certifying SFW.
pub fn evaluate_video_nsfw(
    frame_states: &[NsfwState],
    total_frames: usize,
    model_id: Option<&str>,
    model_revision: Option<&str>,
) -> NsfwAssessment {
    let analyzed_frames = frame_states.len();
    let state = if total_frames == 0 || analyzed_frames == 0 {
        NsfwState::Undetermined
    } else if frame_states.contains(&NsfwState::NsfwCandidate) {
        NsfwState::NsfwCandidate
    } else if analyzed_frames < total_frames
        || frame_states.iter().any(|s| *s != NsfwState::SafeCandidate)
    {
        NsfwState::PartialFrameAnalysis
    } else {
        NsfwState::SafeCandidate
    };

    let evidence = match state {
        NsfwState::NsfwCandidate => "at_least_one_frame_flagged_nsfw_candidate",
        NsfwState::PartialFrameAnalysis => "incomplete_or_undetermined_frames_cannot_certify_sfw",
        NsfwState::SafeCandidate => "all_frames_evaluated_safe_candidate",
        _ => "no_frames_evaluated",
    };

    NsfwAssessment {
        state,
        model_id: model_id.map(str::to_string),
        model_revision: model_revision.map(str::to_string),
        analyzed_frames,
        total_frames: Some(total_frames),
        evidence: evidence.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_conflates_undetermined_or_partial_frames_with_sfw() {
        let empty = evaluate_video_nsfw(&[], 10, None, None);
        assert_eq!(empty.state, NsfwState::Undetermined);

        let partial = evaluate_video_nsfw(
            &[NsfwState::SafeCandidate, NsfwState::SafeCandidate],
            10,
            Some("test"),
            Some("0"),
        );
        assert_eq!(partial.state, NsfwState::PartialFrameAnalysis);

        let mixed = evaluate_video_nsfw(
            &[NsfwState::SafeCandidate, NsfwState::Undetermined],
            2,
            Some("test"),
            Some("0"),
        );
        assert_eq!(mixed.state, NsfwState::PartialFrameAnalysis);

        let flagged = evaluate_video_nsfw(
            &[NsfwState::SafeCandidate, NsfwState::NsfwCandidate],
            10,
            Some("test"),
            Some("0"),
        );
        assert_eq!(flagged.state, NsfwState::NsfwCandidate);

        let all_safe = evaluate_video_nsfw(
            &[NsfwState::SafeCandidate, NsfwState::SafeCandidate],
            2,
            Some("test"),
            Some("0"),
        );
        assert_eq!(all_safe.state, NsfwState::SafeCandidate);
    }
}
