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

const DEFAULT_FFPROBE_BIN: &str = "/usr/bin/ffprobe";
const DEFAULT_FFMPEG_BIN: &str = "/usr/bin/ffmpeg";
const MAX_FFPROBE_OUTPUT_BYTES: u64 = 4 * 1024 * 1024;
const DEFAULT_SUBPROCESS_TIMEOUT_MS: u64 = 30_000;
const PNG_IEND_TRAILER: &[u8; 12] = b"\x00\x00\x00\x00IEND\xAE\x42\x60\x82";

fn wait_with_timeout(
    child: &mut std::process::Child,
    timeout_ms: u64,
) -> Result<std::process::ExitStatus, String> {
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let limit = Duration::from_millis(timeout_ms);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                if start.elapsed() >= limit {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("subprocess_timeout_killed".to_string());
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.to_string());
            }
        }
    }
}

/// Compares two `num/den` rational frame rates exactly using u128 cross-multiplication.
/// Returns `true` when both are valid non-zero rationals and represent different rates (VFR).
pub fn is_vfr_ratio(r_fps: &str, avg_fps: &str) -> bool {
    let parse = |s: &str| -> Option<(u128, u128)> {
        let (n, d) = s.split_once('/')?;
        let num = n.parse::<u128>().ok()?;
        let den = d.parse::<u128>().ok()?;
        if num == 0 || den == 0 {
            None
        } else {
            Some((num, den))
        }
    };
    match (parse(r_fps), parse(avg_fps)) {
        (Some((n1, d1)), Some((n2, d2))) => n1.saturating_mul(d2) != n2.saturating_mul(d1),
        _ => false,
    }
}

fn read_bounded<R: std::io::Read>(reader: R, max_bytes: u64) -> Vec<u8> {
    use std::io::Read;
    let mut out = Vec::new();
    let _ = reader.take(max_bytes).read_to_end(&mut out);
    out
}

/// Splits concatenated PNG frames strictly by PNG magic header and 12-byte IEND trailer.
pub fn split_png_frames(bytes: &[u8]) -> Vec<Vec<u8>> {
    const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    let mut frames = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let Some(rel_start) = bytes[pos..].windows(8).position(|w| w == PNG_MAGIC) else {
            break;
        };
        let img_start = pos + rel_start;
        let search_from = img_start + 8;
        if search_from >= bytes.len() {
            break;
        }
        let Some(rel_end) = bytes[search_from..]
            .windows(PNG_IEND_TRAILER.len())
            .position(|w| w == PNG_IEND_TRAILER)
        else {
            break;
        };
        let img_end = search_from + rel_end + PNG_IEND_TRAILER.len();
        frames.push(bytes[img_start..img_end].to_vec());
        pos = img_end;
    }
    frames
}

impl FfmpegVideoAdapter {
    pub fn meta() -> ParserMeta {
        ParserMeta {
            parser_id: "ffmpeg+ffprobe",
            revision: "7.1.5-external-cli",
            feature_set: "adapter-video",
        }
    }

    fn ffprobe_bin() -> &'static str {
        if Path::new(DEFAULT_FFPROBE_BIN).exists() {
            DEFAULT_FFPROBE_BIN
        } else {
            "ffprobe"
        }
    }

    fn ffmpeg_bin() -> &'static str {
        if Path::new(DEFAULT_FFMPEG_BIN).exists() {
            DEFAULT_FFMPEG_BIN
        } else {
            "ffmpeg"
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

        let mut child = match Command::new(Self::ffprobe_bin())
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=index,codec_type,codec_name,width,height,r_frame_rate,avg_frame_rate:format=format_name,duration:format_tags=title",
                "-of",
                "compact",
            ])
            .arg(path)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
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
        let stdout_bytes = child
            .stdout
            .take()
            .map(|r| read_bounded(r, MAX_FFPROBE_OUTPUT_BYTES))
            .unwrap_or_default();
        let stderr_bytes = child
            .stderr
            .take()
            .map(|r| read_bounded(r, 64 * 1024))
            .unwrap_or_default();
        let status = match wait_with_timeout(&mut child, DEFAULT_SUBPROCESS_TIMEOUT_MS) {
            Ok(s) => s,
            Err(err) => {
                return NormalizedObservation {
                    meta,
                    state: if err == "subprocess_timeout_killed" {
                        ParseState::ResourceLimitExceeded
                    } else {
                        ParseState::ParserFailure
                    },
                    source_sha256_hex: None,
                    attributes: vec![("error".to_string(), err)],
                    spans: Vec::new(),
                };
            }
        };

        if !status.success() {
            return NormalizedObservation {
                meta,
                state: ParseState::Corrupted,
                source_sha256_hex: None,
                attributes: vec![(
                    "stderr".to_string(),
                    String::from_utf8_lossy(&stderr_bytes).trim().to_string(),
                )],
                spans: Vec::new(),
            };
        }

        let stdout = String::from_utf8_lossy(&stdout_bytes);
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
                    if is_vfr_ratio(r_fps, avg_fps) {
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

        let mut child = Command::new(Self::ffmpeg_bin())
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
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;

        let bytes = child
            .stdout
            .take()
            .map(|r| read_bounded(r, limits.max_read_bytes as u64))
            .unwrap_or_default();
        let stderr_bytes = child
            .stderr
            .take()
            .map(|r| read_bounded(r, 64 * 1024))
            .unwrap_or_default();
        let status = wait_with_timeout(&mut child, DEFAULT_SUBPROCESS_TIMEOUT_MS)?;

        if !status.success() {
            return Err(String::from_utf8_lossy(&stderr_bytes).trim().to_string());
        }

        let frames: Vec<ExtractedFrame> = split_png_frames(&bytes)
            .into_iter()
            .enumerate()
            .map(|(idx, png_bytes)| ExtractedFrame {
                index: idx,
                approx_pts_ms: (idx as u64).saturating_mul(safe_interval),
                png_bytes,
            })
            .collect();

        let truncated = bounded > 0 && frames.len() >= bounded;
        Ok(FrameExtractionResult {
            frames,
            interval_ms: safe_interval,
            truncated,
        })
    }

    /// Extracts embedded subtitle stream 0 as UTF-8 SRT text (bounded + timeout).
    pub fn extract_subtitle_text(
        &self,
        path: &Path,
        limits: &ResourceLimits,
    ) -> Result<String, String> {
        if !path.exists() {
            return Err("file_not_found".to_string());
        }
        if path.to_str().map(|s| s.starts_with('-')).unwrap_or(false) {
            return Err("unsafe_option_prefix_path".to_string());
        }

        let mut child = Command::new(Self::ffmpeg_bin())
            .args(["-hide_banner", "-loglevel", "error", "-i"])
            .arg(path)
            .args(["-map", "0:s:0", "-f", "srt", "-"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;

        let bytes = child
            .stdout
            .take()
            .map(|r| read_bounded(r, limits.max_read_bytes as u64))
            .unwrap_or_default();
        let stderr_bytes = child
            .stderr
            .take()
            .map(|r| read_bounded(r, 64 * 1024))
            .unwrap_or_default();
        let status = wait_with_timeout(&mut child, DEFAULT_SUBPROCESS_TIMEOUT_MS)?;
        if !status.success() {
            return Err(String::from_utf8_lossy(&stderr_bytes).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
