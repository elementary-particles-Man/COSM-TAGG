use std::path::Path;
use std::process::Command;

use crate::parser_contract::{
    NormalizedObservation, ParseState, ParserMeta, ResourceLimits,
};

/// Real video container analysis & streaming frame extraction via external `ffprobe`/`ffmpeg` CLI.
///
/// Distribution boundary note:
/// - System `ffmpeg 7.1.5` (Debian `--enable-gpl`) is invoked as an external subprocess,
///   NOT statically or dynamically linked into `cosm-tagg`.
/// - Zero new Cargo dependencies (uses `std::process::Command` + `serde_json` or minimal line parsing).
/// - Never modifies original video files. Never holds all video frames in memory at once.
pub struct FfmpegVideoAdapter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedFrame {
    pub index: usize,
    pub approx_pts_ms: u64,
    pub png_bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameExtractionResult {
    pub frames: Vec<ExtractedFrame>,
    pub interval_ms: u64,
    pub truncated: bool,
}

impl FfmpegVideoAdapter {
    pub fn meta() -> ParserMeta {
        ParserMeta {
            parser_id: "ffmpeg+ffprobe",
            revision: "7.1.5-external-cli",
            feature_set: "adapter-video",
        }
    }

    /// Inspects real video/audio/subtitle tracks using `ffprobe -of compact`.
    /// Detects VFR when `r_frame_rate != avg_frame_rate`.
    pub fn inspect_path(&self, path: &Path) -> NormalizedObservation {
        let meta = Self::meta();
        if !path.exists() {
            return NormalizedObservation {
                meta,
                state: ParseState::Unsupported,
                source_sha256_hex: None,
                attributes: vec![("error".to_string(), "file_not_found".to_string())],
                spans: Vec::new(),
            };
        }
        // Reject paths starting with '-' to prevent CLI option injection.
        if path
            .to_str()
            .map(|s| s.starts_with('-'))
            .unwrap_or(false)
        {
            return NormalizedObservation {
                meta,
                state: ParseState::Unsupported,
                source_sha256_hex: None,
                attributes: vec![("error".to_string(), "unsafe_option_prefix_path".to_string())],
                spans: Vec::new(),
            };
        }

        let output = match Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=index,codec_type,codec_name,width,height,r_frame_rate,avg_frame_rate:format=format_name,duration:format_tags=title",
                "-of",
                "compact",
            ])
            .arg(path)
            .output()
        {
            Ok(o) => o,
            Err(err) => {
                return NormalizedObservation {
                    meta,
                    state: ParseState::ParserFailure,
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), err.to_string())],
                    spans: Vec::new(),
                };
            }
        };

        if !output.status.success() {
            return NormalizedObservation {
                meta,
                state: ParseState::Corrupted,
                source_sha256_hex: None,
                attributes: vec![(
                    "stderr".to_string(),
                    String::from_utf8_lossy(&output.stderr).trim().to_string(),
                )],
                spans: Vec::new(),
            };
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut attributes = Vec::new();
        let mut video_tracks = 0usize;
        let mut audio_tracks = 0usize;
        let mut subtitle_tracks = 0usize;

        for line in stdout.lines() {
            if line.starts_with("stream|") {
                if line.contains("codec_type=video") {
                    video_tracks += 1;
                    let mut r_fps = "";
                    let mut avg_fps = "";
                    for part in line.split('|').skip(1) {
                        if let Some(v) = part.strip_prefix("r_frame_rate=") {
                            r_fps = v;
                        } else if let Some(v) = part.strip_prefix("avg_frame_rate=") {
                            avg_fps = v;
                        }
                    }
                    if !r_fps.is_empty() && !avg_fps.is_empty() && r_fps != avg_fps {
                        attributes.push((format!("video_{video_tracks}_vfr"), "true".to_string()));
                    }
                    attributes.push((format!("video_track_{video_tracks}"), line.to_string()));
                } else if line.contains("codec_type=audio") {
                    audio_tracks += 1;
                    attributes.push((format!("audio_track_{audio_tracks}"), line.to_string()));
                } else if line.contains("codec_type=subtitle") {
                    subtitle_tracks += 1;
                    attributes.push((format!("subtitle_track_{subtitle_tracks}"), line.to_string()));
                }
            } else if line.starts_with("format|") {
                attributes.push(("format_info".to_string(), line.to_string()));
            }
        }

        attributes.push(("video_track_count".to_string(), video_tracks.to_string()));
        attributes.push(("audio_track_count".to_string(), audio_tracks.to_string()));
        attributes.push(("subtitle_track_count".to_string(), subtitle_tracks.to_string()));

        NormalizedObservation {
            meta,
            state: ParseState::Confirmed,
            source_sha256_hex: None,
            attributes,
            spans: Vec::new(),
        }
    }

    /// Extracts PNG frames at fixed intervals (`interval_ms`) up to `max_frames` using `ffmpeg`.
    /// Original file is read-only. Never keeps unbounded frames in memory.
    pub fn extract_frames_interval(
        &self,
        path: &Path,
        interval_ms: u64,
        max_frames: usize,
        limits: &ResourceLimits,
    ) -> Result<FrameExtractionResult, String> {
        if !path.exists() {
            return Err("file_not_found".to_string());
        }
        if path
            .to_str()
            .map(|s| s.starts_with('-'))
            .unwrap_or(false)
        {
            return Err("unsafe_option_prefix_path".to_string());
        }
        let safe_interval = interval_ms.max(100);
        let fps_expr = format!("fps=1000/{safe_interval}");
        let bounded = max_frames.min(limits.max_results);

        let output = Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-i"])
            .arg(path)
            .args([
                "-vf",
                &fps_expr,
                "-frames:v",
                &bounded.to_string(),
                "-f",
                "image2pipe",
                "-vcodec",
                "png",
                "-",
            ])
            .output()
            .map_err(|e| e.to_string())?;

        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }

        // Split concatenated PNG stream on PNG magic signature + IEND chunk boundary.
        let mut frames = Vec::new();
        let bytes = &output.stdout;
        const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
        let mut start = 0usize;
        let mut idx = 0usize;
        while start < bytes.len() {
            let Some(rel) = bytes[start..].windows(8).position(|w| w == PNG_MAGIC) else {
                break;
            };
            let img_start = start + rel;
            let next_start = bytes[img_start + 8..]
                .windows(8)
                .position(|w| w == PNG_MAGIC)
                .map(|r| img_start + 8 + r)
                .unwrap_or(bytes.len());
            frames.push(ExtractedFrame {
                index: idx,
                approx_pts_ms: (idx as u64).saturating_mul(safe_interval),
                png_bytes: bytes[img_start..next_start].to_vec(),
            });
            idx += 1;
            start = next_start;
        }

        let truncated = frames.len() >= bounded;
        Ok(FrameExtractionResult {
            frames,
            interval_ms: safe_interval,
            truncated,
        })
    }
}
