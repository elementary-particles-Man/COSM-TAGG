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

fn parse_json_f32(json: &str, key: &str) -> Option<f32> {
    let needle = format!("\"{key}\":");
    let pos = json.find(&needle)?;
    let rest = json[pos + needle.len()..].trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(rest.len());
    rest[..end].parse::<f32>().ok()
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
