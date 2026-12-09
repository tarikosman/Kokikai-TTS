use ort::environment::Environment;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::error::{Result, TtsError};
use crate::phonemizer::resolve_soname_or_path;

pub mod kokoro;
pub mod kokoro_tokenizer;
pub mod pocket;
pub mod safetensors;
pub mod sentencepiece;

pub use kokoro::KokoroEngine;
pub use pocket::PocketTtsEngine;

#[derive(Debug, Clone, Serialize)]
pub struct SynthesisStats {
    pub voice_id: String,
    pub ttfa_ms: u64,
    pub total_inference_ms: u64,
    pub audio_duration_ms: u64,
    pub rtf: f32,
    pub chunk_count: usize,
}

pub struct OrtEnvHolder {
    ort_env: OnceLock<Environment>,
    ort_dylib_path: PathBuf,
}

impl OrtEnvHolder {
    pub fn new(ort_dylib_path: impl AsRef<Path>) -> Self {
        Self {
            ort_env: OnceLock::new(),
            ort_dylib_path: ort_dylib_path.as_ref().to_path_buf(),
        }
    }

    pub fn ensure_env(&self) -> Result<&Environment> {
        if let Some(env) = self.ort_env.get() {
            return Ok(env);
        }
        let dylib_target = resolve_soname_or_path(&self.ort_dylib_path, "libonnxruntime.so");
        let builder = ort::init_from(&dylib_target).map_err(|e| {
            TtsError::Onnx(format!(
                "ort::init_from({}) failed: {e}",
                dylib_target.display()
            ))
        })?;
        let env = builder
            .with_name("kokikai_tts")
            .build()
            .map_err(|e| TtsError::Onnx(format!("ort env build failed: {e}")))?;
        let _ = self.ort_env.set(env);
        Ok(self.ort_env.get().expect("ort_env was just initialized"))
    }
}

/// Detect performance cores on big.LITTLE Android SoCs (e.g. Pixel 9 Tensor G4 has 4 fast cores).
/// Falls back to 4 threads (capped to `[2, 4]`) to avoid efficiency-core stalls.
pub fn detect_performance_core_count() -> usize {
    let mut freqs: Vec<u64> = Vec::new();
    for cpu in 0..16 {
        let path = format!("/sys/devices/system/cpu/cpu{cpu}/cpufreq/cpuinfo_max_freq");
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(khz) = raw.trim().parse::<u64>() {
                freqs.push(khz);
            }
        }
    }
    if let Some(&min_freq) = freqs.iter().min() {
        if let Some(&max_freq) = freqs.iter().max() {
            if max_freq > min_freq {
                let threshold = min_freq + (max_freq - min_freq) / 4;
                let fast_count = freqs.iter().filter(|&&f| f >= threshold).count();
                if fast_count >= 2 {
                    return fast_count.min(4);
                }
            }
        }
    }
    4
}
