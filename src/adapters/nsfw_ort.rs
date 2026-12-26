use std::path::{Path, PathBuf};
use std::process::Command;

use crate::nsfw_contract::{NsfwAssessment, NsfwState};

/// Offline CPU NSFW classifier adapter invoking local isolated `onnxruntime` subprocess.
///
/// Why external ORT subprocess instead of `tract-onnx` 0.21:
/// - Measured on this host: `tract-onnx` 0.21 stalled >120s on Optimum ViT ONNX graphs,
///   whereas `onnxruntime` 1.32.0 CPUExecutionProvider runs `falconsai-fp32-224` in ~81 ms
///   and `adamcodd-q8-384` in ~178 ms.
/// - Zero new Cargo dependencies (keeps `Cargo.lock` lean and Pure Rust core untouched).
/// - Zero runtime network access, zero user-data upload, zero authoritative TagID allocation.
pub struct OrtNsfwAdapter {
    pub python_bin: PathBuf,
    pub helper_script: PathBuf,
    pub model_path: PathBuf,
    pub model_id: String,
    pub model_revision: String,
    pub model_sha256: String,
    pub input_size: u32,
    pub nsfw_threshold: f32,
}

/// Strict, whitespace-tolerant JSON numeric field extractor.
/// Rejects `NaN`, `Infinity`, and malformed trailing exponents.
pub fn parse_json_f32(json: &str, key: &str) -> Option<f32> {
    let needle = format!("\"{key}\"");
    let pos = json.find(&needle)?;
    let after_key = json[pos + needle.len()..].trim_start();
    let rest = after_key.strip_prefix(':')?.trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(rest.len());
    let token = &rest[..end];
    if token.is_empty() {
        return None;
    }
    let val = token.parse::<f32>().ok()?;
    if val.is_finite() {
        Some(val)
    } else {
        None
    }
}

impl OrtNsfwAdapter {
    pub fn classify_image_path(&self, image_path: &Path) -> Result<(NsfwAssessment, f32, f32, f32, f32), String> {
        if !self.python_bin.exists() {
            return Err("ort_python_venv_missing".to_string());
        }
        if !self.model_path.exists() {
            return Err("onnx_model_missing".to_string());
        }
        if !image_path.exists() {
            return Err("image_path_missing".to_string());
        }

        let output = Command::new(&self.python_bin)
            .arg(&self.helper_script)
            .arg(&self.model_path)
            .arg(self.input_size.to_string())
            .arg(image_path)
            .output()
            .map_err(|e| format!("ort_exec_err: {e}"))?;

        if !output.status.success() {
            return Err(format!(
                "ort_exit_{:?}: {}",
                output.status.code(),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let sfw = parse_json_f32(&stdout, "sfw").ok_or_else(|| format!("bad_json_sfw: {stdout}"))?;
        let nsfw = parse_json_f32(&stdout, "nsfw").ok_or_else(|| format!("bad_json_nsfw: {stdout}"))?;
        let load_ms = parse_json_f32(&stdout, "load_ms").unwrap_or(0.0);
        let infer_ms = parse_json_f32(&stdout, "infer_ms").unwrap_or(0.0);

        let state = if nsfw >= self.nsfw_threshold {
            NsfwState::NsfwCandidate
        } else {
            NsfwState::SafeCandidate
        };

        let assessment = NsfwAssessment {
            state,
            model_id: Some(self.model_id.clone()),
            model_revision: Some(self.model_revision.clone()),
            analyzed_frames: 1,
            total_frames: Some(1),
            evidence: format!(
                "backend=onnxruntime-cpu;sha256={};sfw={sfw:.4};nsfw={nsfw:.4};load_ms={load_ms:.1};infer_ms={infer_ms:.1}",
                self.model_sha256
            ),
        };
        Ok((assessment, sfw, nsfw, load_ms, infer_ms))
    }
}

/// Persistent resident ONNX Runtime worker session (COSM-TAGGER-B-017 T-003).
/// Loads the ONNX model ONCE and reuses it across multiple images/video frames over stdin/stdout JSONL.
pub struct OrtNsfwSession {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    stdout: std::io::BufReader<std::process::ChildStdout>,
    pub load_ms: f32,
    pub model_id: String,
    pub model_revision: String,
    pub model_sha256: String,
    pub nsfw_threshold: f32,
}

impl OrtNsfwSession {
    pub fn spawn(adapter: &OrtNsfwAdapter) -> Result<Self, String> {
        use std::io::BufRead;
        use std::process::Stdio;

        if !adapter.python_bin.exists() {
            return Err("ort_python_venv_missing".to_string());
        }
        if !adapter.model_path.exists() {
            return Err("onnx_model_missing".to_string());
        }

        let mut child = Command::new(&adapter.python_bin)
            .arg(&adapter.helper_script)
            .arg("--serve")
            .arg(&adapter.model_path)
            .arg(adapter.input_size.to_string())
            .arg(&adapter.model_sha256)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("ort_spawn_err: {e}"))?;

        let stdin = child.stdin.take().ok_or("ort_stdin_missing")?;
        let mut stdout = std::io::BufReader::new(child.stdout.take().ok_or("ort_stdout_missing")?);

        let mut ready_line = String::new();
        stdout
            .read_line(&mut ready_line)
            .map_err(|e| format!("ort_ready_read_err: {e}"))?;
        if !ready_line.contains("\"ready\": true") && !ready_line.contains("\"ready\":true") {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("ort_ready_failed: {}", ready_line.trim()));
        }
        let load_ms = parse_json_f32(&ready_line, "load_ms").unwrap_or(0.0);

        Ok(Self {
            child,
            stdin,
            stdout,
            load_ms,
            model_id: adapter.model_id.clone(),
            model_revision: adapter.model_revision.clone(),
            model_sha256: adapter.model_sha256.clone(),
            nsfw_threshold: adapter.nsfw_threshold,
        })
    }

    /// Classifies an image path using the already-loaded resident ORT session (zero model reload).
    pub fn classify_next(&mut self, image_path: &Path) -> Result<(NsfwAssessment, f32, f32, f32), String> {
        use std::io::{BufRead, Write};

        if !image_path.exists() {
            return Err("image_path_missing".to_string());
        }
        let path_str = image_path
            .to_str()
            .ok_or_else(|| "non_utf8_image_path".to_string())?;
        if path_str.contains('\n') || path_str.contains('\r') {
            return Err("invalid_newline_in_path".to_string());
        }

        writeln!(self.stdin, "{path_str}").map_err(|e| format!("ort_write_err: {e}"))?;
        self.stdin.flush().map_err(|e| format!("ort_flush_err: {e}"))?;

        let mut resp = String::new();
        self.stdout
            .read_line(&mut resp)
            .map_err(|e| format!("ort_read_err: {e}"))?;
        if resp.contains("\"error\"") {
            return Err(format!("ort_infer_err: {}", resp.trim()));
        }

        let sfw = parse_json_f32(&resp, "sfw").ok_or_else(|| format!("bad_json_sfw: {resp}"))?;
        let nsfw = parse_json_f32(&resp, "nsfw").ok_or_else(|| format!("bad_json_nsfw: {resp}"))?;
        let infer_ms = parse_json_f32(&resp, "infer_ms").unwrap_or(0.0);

        let state = if nsfw >= self.nsfw_threshold {
            NsfwState::NsfwCandidate
        } else {
            NsfwState::SafeCandidate
        };
        let assessment = NsfwAssessment {
            state,
            model_id: Some(self.model_id.clone()),
            model_revision: Some(self.model_revision.clone()),
            analyzed_frames: 1,
            total_frames: Some(1),
            evidence: format!(
                "backend=onnxruntime-cpu-persistent;sha256={};sfw={sfw:.4};nsfw={nsfw:.4};infer_ms={infer_ms:.1}",
                self.model_sha256
            ),
        };
        Ok((assessment, sfw, nsfw, infer_ms))
    }
}

impl Drop for OrtNsfwSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
