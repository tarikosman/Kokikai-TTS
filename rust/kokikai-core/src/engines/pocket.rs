use ort::session::builder::GraphOptimizationLevel;
use ort::session::{Session, SessionInputValue};
use ort::value::{DynValue, Tensor};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, RwLock};
use std::time::Instant;

use super::safetensors::SafeTensorsFile;
use super::sentencepiece::SentencePieceTokenizer;
use super::{detect_performance_core_count, OrtEnvHolder, SynthesisStats};
use crate::audio::{f32_to_pcm16_le, SAMPLE_RATE};
use crate::catalog::{find_voice, ModelPackId, ModelPrecision, VoiceSpec};
use crate::error::{Result, TtsError};
use crate::storage::StorageManager;
use tts_normalizer::{Language as NormLanguage, Normalizer};

static DEFAULT_POCKET_NORMALIZER: LazyLock<Normalizer> = LazyLock::new(Normalizer::default);

const PCM_STREAM_FRAME_BYTES: usize = 4096;
const FIRST_DECODE_FRAMES: usize = 2; // 160 ms ultra-low TTFA
const STREAM_DECODE_FRAMES: usize = 4; // 320 ms steady-state streaming blocks
const CHUNK_EDGE_FADE_SAMPLES: usize = 120; // 5 ms smooth fade at chunk boundaries (24 kHz)
const DEFAULT_TEMPERATURE: f32 = 0.3;
const EOS_LOGIT_THRESHOLD: f32 = -4.0;
const MIN_FRAMES_BEFORE_EOS: usize = 6;

#[derive(Debug, Clone, Deserialize)]
pub struct StateManifestEntry {
    pub index: usize,
    pub input_name: String,
    pub output_name: String,
    pub module: String,
    pub key: String,
    pub dtype: String,
    pub shape: Vec<usize>,
    pub fill: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PocketBundleMeta {
    #[serde(default)]
    pub language: String,
    pub sample_rate: u32,
    pub frame_rate: f32,
    pub samples_per_frame: usize,
    pub latent_dim: usize,
    pub conditioning_dim: usize,
    #[serde(default)]
    pub pad_with_spaces_for_short_inputs: bool,
    #[serde(default)]
    pub remove_semicolons: bool,
    #[serde(default)]
    pub model_recommended_frames_after_eos: Option<usize>,
    #[serde(default = "default_max_token_per_chunk")]
    pub max_token_per_chunk: usize,
    pub flow_lm_state_manifest: Vec<StateManifestEntry>,
    pub mimi_state_manifest: Vec<StateManifestEntry>,
}

fn default_max_token_per_chunk() -> usize {
    50
}

#[derive(Debug, Clone)]
pub enum StateTensorTemplate {
    F32(Vec<usize>, Vec<f32>),
    I64(Vec<usize>, Vec<i64>),
    Bool(Vec<usize>, Vec<bool>),
}

impl StateTensorTemplate {
    pub fn from_manifest(entry: &StateManifestEntry) -> Result<Self> {
        let total: usize = entry.shape.iter().product();
        match entry.dtype.as_str() {
            "float32" => {
                let fill_val = if entry.fill == "nan" {
                    f32::NAN
                } else if entry.fill == "ones" {
                    1.0
                } else {
                    0.0
                };
                Ok(Self::F32(entry.shape.clone(), vec![fill_val; total]))
            }
            "int64" => {
                let fill_val = if entry.fill == "ones" { 1 } else { 0 };
                Ok(Self::I64(entry.shape.clone(), vec![fill_val; total]))
            }
            "bool" => {
                let fill_val = entry.fill == "ones";
                Ok(Self::Bool(entry.shape.clone(), vec![fill_val; total]))
            }
            other => Err(TtsError::Onnx(format!(
                "unsupported Pocket TTS state dtype '{other}'"
            ))),
        }
    }

    pub fn to_dyn_value(&self) -> Result<DynValue> {
        match self {
            Self::F32(shape, data) => Tensor::from_array((shape.clone(), data.clone()))
                .map(|t| t.into_dyn())
                .map_err(|e| TtsError::Onnx(format!("state F32 tensor error: {e}"))),
            Self::I64(shape, data) => Tensor::from_array((shape.clone(), data.clone()))
                .map(|t| t.into_dyn())
                .map_err(|e| TtsError::Onnx(format!("state I64 tensor error: {e}"))),
            Self::Bool(shape, data) => Tensor::from_array((shape.clone(), data.clone()))
                .map(|t| t.into_dyn())
                .map_err(|e| TtsError::Onnx(format!("state Bool tensor error: {e}"))),
        }
    }
}

/// Copy row-major N-dimensional `src` (`src_shape`) into the overlapping prefix region of `dst`
/// (`dst_shape`), matching NumPy's `dst[slices] = src[slices]`.
pub fn copy_subtensor<T: Copy>(
    src: &[T],
    src_shape: &[usize],
    dst: &mut [T],
    dst_shape: &[usize],
) {
    if src_shape.len() != dst_shape.len() {
        return;
    }
    if src_shape == dst_shape && src.len() == dst.len() {
        dst.copy_from_slice(src);
        return;
    }
    let total_src: usize = src_shape.iter().product();
    let total_dst: usize = dst_shape.iter().product();
    if src_shape.contains(&0)
        || dst_shape.contains(&0)
        || src.len() != total_src
        || dst.len() != total_dst
    {
        return;
    }

    let copy_dims: Vec<usize> = src_shape
        .iter()
        .zip(dst_shape.iter())
        .map(|(&s, &d)| s.min(d))
        .collect();
    let src_strides = compute_strides(src_shape);
    let dst_strides = compute_strides(dst_shape);

    #[allow(clippy::too_many_arguments)]
    fn recurse<T: Copy>(
        dim: usize,
        src: &[T],
        dst: &mut [T],
        copy_dims: &[usize],
        src_strides: &[usize],
        dst_strides: &[usize],
        src_off: usize,
        dst_off: usize,
    ) {
        if dim + 1 == copy_dims.len() {
            let len = copy_dims[dim];
            dst[dst_off..dst_off + len].copy_from_slice(&src[src_off..src_off + len]);
            return;
        }
        for i in 0..copy_dims[dim] {
            recurse(
                dim + 1,
                src,
                dst,
                copy_dims,
                src_strides,
                dst_strides,
                src_off + i * src_strides[dim],
                dst_off + i * dst_strides[dim],
            );
        }
    }

    recurse(0, src, dst, &copy_dims, &src_strides, &dst_strides, 0, 0);
}

fn compute_strides(shape: &[usize]) -> Vec<usize> {
    let mut strides = vec![1usize; shape.len()];
    for i in (0..shape.len().saturating_sub(1)).rev() {
        strides[i] = strides[i + 1] * shape[i + 1];
    }
    strides
}

struct LoadedPocketBundle {
    pack_id: ModelPackId,
    bundle_dir: PathBuf,
    meta: PocketBundleMeta,
    tokenizer: SentencePieceTokenizer,
    text_conditioner: Session,
    flow_lm_main: Session,
    flow_lm_flow: Session,
    mimi_decoder: Session,
    mimi_template: Vec<StateTensorTemplate>,
}

struct LoadedPocketVoice {
    pack_id: ModelPackId,
    flow_state_template: Vec<StateTensorTemplate>,
}

pub struct PocketTtsEngine {
    env_holder: Arc<OrtEnvHolder>,
    bundle_state: Arc<Mutex<Option<LoadedPocketBundle>>>,
    voice_cache: Arc<Mutex<HashMap<String, LoadedPocketVoice>>>,
    normalizer: Arc<RwLock<Normalizer>>,
    perf_threads: usize,
}

impl PocketTtsEngine {
    pub fn new(env_holder: Arc<OrtEnvHolder>) -> Self {
        Self {
            env_holder,
            bundle_state: Arc::new(Mutex::new(None)),
            voice_cache: Arc::new(Mutex::new(HashMap::new())),
            normalizer: Arc::new(RwLock::new(Normalizer::default())),
            perf_threads: detect_performance_core_count(),
        }
    }

    /// Loads custom pronunciation lexicon entries from a JSON string at runtime.
    pub fn load_lexicon_json(&self, json: &str) -> Result<usize> {
        let mut guard = self
            .normalizer
            .write()
            .map_err(|_| TtsError::Lexicon("normalizer lock poisoned".to_string()))?;
        guard
            .load_lexicon_json(json)
            .map_err(|e| TtsError::Lexicon(e.to_string()))
    }

    /// Replaces the active text normalizer configuration/lexicon.
    pub fn set_normalizer(&self, normalizer: Normalizer) {
        if let Ok(mut guard) = self.normalizer.write() {
            *guard = normalizer;
        }
    }

    pub fn unload(&self) {
        *self.bundle_state.lock().unwrap() = None;
        self.voice_cache.lock().unwrap().clear();
    }

    pub fn load_voice(&self, storage: &StorageManager, voice_id: &str) -> Result<()> {
        let spec =
            find_voice(voice_id).ok_or_else(|| TtsError::UnknownVoice(voice_id.to_string()))?;
        let mut bguard = self.bundle_state.lock().unwrap();
        let meta = self.ensure_bundle_loaded_locked(storage, spec.model_pack, &mut bguard)?;
        self.ensure_voice_loaded(storage, spec, meta)?;
        Ok(())
    }

    fn ensure_bundle_loaded_locked(
        &self,
        storage: &StorageManager,
        pack_id: ModelPackId,
        bguard: &mut Option<LoadedPocketBundle>,
    ) -> Result<PocketBundleMeta> {
        let (_, bundle_dir) = storage
            .resolve_installed_model(pack_id, ModelPrecision::Q8)
            .ok_or_else(|| TtsError::ModelMissing(pack_id.as_str().to_string()))?;

        let already = bguard
            .as_ref()
            .map(|b| b.pack_id == pack_id && b.bundle_dir == bundle_dir)
            .unwrap_or(false);

        if !already {
            *bguard = None;
            self.voice_cache.lock().unwrap().clear();
            let env = self.env_holder.ensure_env()?;

            let meta_raw = fs::read_to_string(bundle_dir.join("bundle.json"))?;
            let meta: PocketBundleMeta = serde_json::from_str(&meta_raw)?;
            let tokenizer = SentencePieceTokenizer::from_file(&bundle_dir.join("tokenizer.model"))?;

            let text_conditioner = build_cpu_session(
                env,
                &bundle_dir.join("text_conditioner.onnx"),
                self.perf_threads,
            )?;
            let flow_lm_main = build_cpu_session(
                env,
                &bundle_dir.join("flow_lm_main_int8.onnx"),
                self.perf_threads,
            )?;
            let flow_lm_flow = build_cpu_session(
                env,
                &bundle_dir.join("flow_lm_flow_int8.onnx"),
                self.perf_threads,
            )?;
            let mimi_decoder = build_cpu_session(
                env,
                &bundle_dir.join("mimi_decoder_int8.onnx"),
                self.perf_threads,
            )?;

            let mut mimi_template = Vec::with_capacity(meta.mimi_state_manifest.len());
            for entry in &meta.mimi_state_manifest {
                mimi_template.push(StateTensorTemplate::from_manifest(entry)?);
            }

            *bguard = Some(LoadedPocketBundle {
                pack_id,
                bundle_dir,
                meta,
                tokenizer,
                text_conditioner,
                flow_lm_main,
                flow_lm_flow,
                mimi_decoder,
                mimi_template,
            });
        }

        Ok(bguard.as_ref().unwrap().meta.clone())
    }

    fn ensure_voice_loaded(
        &self,
        storage: &StorageManager,
        spec: &'static VoiceSpec,
        meta: PocketBundleMeta,
    ) -> Result<Vec<StateTensorTemplate>> {
        {
            let vguard = self.voice_cache.lock().unwrap();
            if let Some(cached) = vguard.get(spec.id) {
                if cached.pack_id == spec.model_pack {
                    return Ok(cached.flow_state_template.clone());
                }
            }
        }

        let voice_path = storage
            .voice_file_path(spec.id)
            .ok_or_else(|| TtsError::VoiceNotInstalled(spec.id.to_string()))?;

        let sf = SafeTensorsFile::from_file(&voice_path)?;
        let mut flow_state_template = Vec::with_capacity(meta.flow_lm_state_manifest.len());

        for entry in &meta.flow_lm_state_manifest {
            let mut tpl = StateTensorTemplate::from_manifest(entry)?;
            let tensor_key = format!("{}/{}", entry.module, entry.key);
            let offset_key = format!("{}/offset", entry.module);

            match &mut tpl {
                StateTensorTemplate::F32(dst_shape, dst_data) => {
                    if let Some((src_shape, src_data)) = sf.get_f32(&tensor_key) {
                        copy_subtensor(&src_data, &src_shape, dst_data, dst_shape);
                    }
                }
                StateTensorTemplate::I64(dst_shape, dst_data) => {
                    if let Some((src_shape, src_data)) = sf.get_i64(&tensor_key) {
                        copy_subtensor(&src_data, &src_shape, dst_data, dst_shape);
                    } else if entry.key == "step" {
                        if let Some((src_shape, src_data)) = sf.get_i64(&offset_key) {
                            copy_subtensor(&src_data, &src_shape, dst_data, dst_shape);
                        }
                    }
                }
                StateTensorTemplate::Bool(_, _) => {}
            }
            flow_state_template.push(tpl);
        }

        let mut vguard = self.voice_cache.lock().unwrap();
        vguard.insert(
            spec.id.to_string(),
            LoadedPocketVoice {
                pack_id: spec.model_pack,
                flow_state_template: flow_state_template.clone(),
            },
        );

        Ok(flow_state_template)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn synthesize_streaming<F>(
        &self,
        storage: &StorageManager,
        text: &str,
        requested_voice: &str,
        lang: &str,
        country: &str,
        speed: f32,
        cancel: Arc<AtomicBool>,
        mut on_pcm_chunk: F,
    ) -> Result<SynthesisStats>
    where
        F: FnMut(&[u8]) -> bool,
    {
        let start_all = Instant::now();
        let spec = storage
            .resolve_voice_for_request(requested_voice, lang, country)
            .ok_or_else(|| TtsError::VoiceNotInstalled(requested_voice.to_string()))?;

        let mut bguard = self.bundle_state.lock().unwrap();
        let meta = self.ensure_bundle_loaded_locked(storage, spec.model_pack, &mut bguard)?;
        let voice_flow_template = self.ensure_voice_loaded(storage, spec, meta.clone())?;
        let bundle = bguard
            .as_mut()
            .ok_or_else(|| TtsError::ModelMissing(spec.id.to_string()))?;

        let normalized_text = {
            let norm_guard = self.normalizer.read().ok();
            let norm_ref = norm_guard.as_deref().unwrap_or(&DEFAULT_POCKET_NORMALIZER);
            normalize_for_pocket_meta(text, &bundle.meta, spec.iso3_lang, norm_ref)
        };
        let (prepared, _) = finalize_pocket_chunk_prompt(&normalized_text, &bundle.meta);
        let prepared = sanitize_for_pocket_tokenizer(&prepared, &bundle.tokenizer);
        if prepared.is_empty() {
            return Ok(SynthesisStats {
                voice_id: spec.id.to_string(),
                ttfa_ms: 0,
                total_inference_ms: 0,
                audio_duration_ms: 0,
                rtf: 0.0,
                chunk_count: 0,
            });
        }

        let effective_max_tokens = if !bundle.meta.language.is_empty()
            && !bundle.meta.language.starts_with("english")
        {
            bundle.meta.max_token_per_chunk.min(36)
        } else {
            bundle.meta.max_token_per_chunk
        };
        let text_chunks = split_pocket_chunks(&prepared, &bundle.tokenizer, effective_max_tokens);
        let speed_clamped = speed.clamp(0.5, 2.0);
        let mut ttfa_ms: Option<u64> = None;
        let mut total_inference_ms: u64 = 0;
        let mut total_pcm_bytes: usize = 0;
        let mut emitted_chunks: usize = 0;

        let mut rng = FastRng::new(0x9E37_79B9_7F4A_7C15 ^ text.len() as u64);
        let chunk_count = text_chunks.len();

        for (chunk_idx, chunk_text) in text_chunks.into_iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Err(TtsError::SynthesisCancelled);
            }

            let is_first_chunk = chunk_idx == 0;
            let is_last_chunk = chunk_idx + 1 == chunk_count;
            let mut smoother = ChunkAudioSmoother::new(!is_first_chunk, !is_last_chunk);

            // Reset Mimi decoder state alongside flow_state at every chunk boundary so
            // Chunk N+1's first latent never collides with Chunk N's residual conv/KV state.
            let mut mimi_state: Vec<DynValue> = bundle
                .mimi_template
                .iter()
                .map(|t| t.to_dyn_value())
                .collect::<Result<Vec<_>>>()?;

            let (raw_prompt, eos_guess) = finalize_pocket_chunk_prompt(&chunk_text, &bundle.meta);
            let prompt = sanitize_for_pocket_tokenizer(&raw_prompt, &bundle.tokenizer);
            let default_tail = if eos_guess >= 3 {
                eos_guess + 3
            } else {
                eos_guess + 2
            };
            let frames_after_eos = bundle
                .meta
                .model_recommended_frames_after_eos
                .unwrap_or(default_tail);
            let token_ids = bundle.tokenizer.encode(&prompt);
            if token_ids.is_empty() {
                continue;
            }
            log::info!(
                "Pocket chunk {}/{}: {} tokens, frames_after_eos={}, text={:?}",
                chunk_idx + 1,
                chunk_count,
                token_ids.len(),
                frames_after_eos,
                prompt
            );

            let mut flow_state: Vec<DynValue> = voice_flow_template
                .iter()
                .map(|t| t.to_dyn_value())
                .collect::<Result<Vec<_>>>()?;

            // 1. Text conditioner
            let t_cond_start = Instant::now();
            let token_len = token_ids.len();
            let tok_tensor = Tensor::from_array(([1usize, token_len], token_ids))
                .map_err(|e| TtsError::Onnx(format!("token_ids tensor error: {e}")))?;
            let cond_outs = bundle
                .text_conditioner
                .run(ort::inputs!["token_ids" => tok_tensor])
                .map_err(|e| TtsError::Onnx(format!("text_conditioner.run failed: {e}")))?;
            let (emb_shape, emb_slice) = cond_outs[0]
                .try_extract_tensor::<f32>()
                .map_err(|e| TtsError::Onnx(format!("extract text_embeddings failed: {e}")))?;
            let emb_dims: Vec<usize> = emb_shape.iter().map(|&d| d as usize).collect();
            let emb_data = emb_slice.to_vec();
            let emb_3d = if emb_dims.len() == 2 {
                vec![1, emb_dims[0], emb_dims[1]]
            } else {
                emb_dims
            };

            // 2. Prefill flow_lm_main with text_embeddings + empty sequence
            let empty_seq = Tensor::from_array(([1usize, 0usize, bundle.meta.latent_dim], Vec::<f32>::new()))
                .map_err(|e| TtsError::Onnx(format!("empty_seq error: {e}")))?;
            let text_emb_val = Tensor::from_array((emb_3d, emb_data))
                .map_err(|e| TtsError::Onnx(format!("text_emb error: {e}")))?;

            let mut prefill_inputs: Vec<(String, SessionInputValue<'_>)> =
                Vec::with_capacity(2 + flow_state.len());
            prefill_inputs.push(("sequence".to_string(), empty_seq.into()));
            prefill_inputs.push(("text_embeddings".to_string(), text_emb_val.into()));
            for (entry, val) in bundle
                .meta
                .flow_lm_state_manifest
                .iter()
                .zip(flow_state)
            {
                prefill_inputs.push((entry.input_name.clone(), val.into()));
            }
            let mut prefill_outs = bundle
                .flow_lm_main
                .run(prefill_inputs)
                .map_err(|e| TtsError::Onnx(format!("flow_lm_main prefill failed: {e}")))?;

            flow_state = extract_state_outputs(&mut prefill_outs, &bundle.meta.flow_lm_state_manifest)?;
            drop(prefill_outs);
            total_inference_ms += t_cond_start.elapsed().as_millis() as u64;

            // 3. Autoregressive frame-by-frame streaming loop
            let frame_limit = estimate_max_frames(token_len, bundle.meta.frame_rate);
            let min_eos_step = estimate_min_eos_step(&prompt, bundle.meta.frame_rate, frame_limit);
            let mut curr_latent = vec![f32::NAN; bundle.meta.latent_dim];
            let mut eos_step: Option<usize> = None;
            let mut eos_consecutive: usize = 0;
            let mut pending_latents: Vec<f32> = Vec::new();
            let mut pending_count: usize = 0;
            let mut first_emitted = false;

            let s_val_data = vec![0.0f32];
            let t_val_data = vec![1.0f32];

            for step in 0..frame_limit {
                if cancel.load(Ordering::Relaxed) {
                    return Err(TtsError::SynthesisCancelled);
                }

                let t_frame = Instant::now();
                let seq_tensor = Tensor::from_array((
                    [1usize, 1usize, bundle.meta.latent_dim],
                    curr_latent.clone(),
                ))
                .map_err(|e| TtsError::Onnx(format!("seq tensor error: {e}")))?;
                let empty_text = Tensor::from_array((
                    [1usize, 0usize, bundle.meta.conditioning_dim],
                    Vec::<f32>::new(),
                ))
                .map_err(|e| TtsError::Onnx(format!("empty_text error: {e}")))?;

                let mut step_inputs: Vec<(String, SessionInputValue<'_>)> =
                    Vec::with_capacity(2 + flow_state.len());
                step_inputs.push(("sequence".to_string(), seq_tensor.into()));
                step_inputs.push(("text_embeddings".to_string(), empty_text.into()));
                for (entry, val) in bundle
                    .meta
                    .flow_lm_state_manifest
                    .iter()
                    .zip(flow_state)
                {
                    step_inputs.push((entry.input_name.clone(), val.into()));
                }

                let mut step_outs = bundle
                    .flow_lm_main
                    .run(step_inputs)
                    .map_err(|e| TtsError::Onnx(format!("flow_lm_main step failed: {e}")))?;

                let (_, cond_slice) = step_outs[0]
                    .try_extract_tensor::<f32>()
                    .map_err(|e| TtsError::Onnx(format!("extract conditioning failed: {e}")))?;
                let cond_vec = cond_slice.to_vec();

                let (_, eos_slice) = step_outs[1]
                    .try_extract_tensor::<f32>()
                    .map_err(|e| TtsError::Onnx(format!("extract eos_logit failed: {e}")))?;
                let eos_logit = eos_slice.first().copied().unwrap_or(-10.0);

                flow_state = extract_state_outputs(&mut step_outs, &bundle.meta.flow_lm_state_manifest)?;
                drop(step_outs);

                if step >= min_eos_step {
                    if eos_logit > EOS_LOGIT_THRESHOLD {
                        eos_consecutive += 1;
                    } else {
                        eos_consecutive = 0;
                    }
                    if eos_step.is_none() && (eos_consecutive >= 2 || eos_logit > 0.0) {
                        eos_step = Some(step);
                    }
                }
                if let Some(es) = eos_step {
                    if step >= es + frames_after_eos {
                        total_inference_ms += t_frame.elapsed().as_millis() as u64;
                        break;
                    }
                }

                // 1-step Euler flow integration (s=0 -> t=1, dt=1)
                let std_dev = DEFAULT_TEMPERATURE.sqrt();
                let mut x_vec: Vec<f32> = (0..bundle.meta.latent_dim)
                    .map(|_| rng.next_gaussian() * std_dev)
                    .collect();

                let c_tensor = Tensor::from_array(([1usize, bundle.meta.conditioning_dim], cond_vec))
                    .map_err(|e| TtsError::Onnx(format!("flow c tensor error: {e}")))?;
                let s_tensor = Tensor::from_array(([1usize, 1usize], s_val_data.clone()))
                    .map_err(|e| TtsError::Onnx(format!("flow s tensor error: {e}")))?;
                let t_tensor = Tensor::from_array(([1usize, 1usize], t_val_data.clone()))
                    .map_err(|e| TtsError::Onnx(format!("flow t tensor error: {e}")))?;
                let x_tensor = Tensor::from_array(([1usize, bundle.meta.latent_dim], x_vec.clone()))
                    .map_err(|e| TtsError::Onnx(format!("flow x tensor error: {e}")))?;

                let flow_outs = bundle
                    .flow_lm_flow
                    .run(ort::inputs![
                        "c" => c_tensor,
                        "s" => s_tensor,
                        "t" => t_tensor,
                        "x" => x_tensor,
                    ])
                    .map_err(|e| TtsError::Onnx(format!("flow_lm_flow.run failed: {e}")))?;
                let (_, flow_slice) = flow_outs[0]
                    .try_extract_tensor::<f32>()
                    .map_err(|e| TtsError::Onnx(format!("extract flow delta failed: {e}")))?;
                for (xi, &fi) in x_vec.iter_mut().zip(flow_slice.iter()) {
                    *xi += fi;
                }

                curr_latent.copy_from_slice(&x_vec);
                pending_latents.extend_from_slice(&x_vec);
                pending_count += 1;

                let threshold = if !first_emitted {
                    FIRST_DECODE_FRAMES
                } else {
                    STREAM_DECODE_FRAMES
                };

                if pending_count >= threshold {
                    let (samples, next_mimi) = decode_mimi_chunk(
                        &mut bundle.mimi_decoder,
                        &bundle.meta,
                        &pending_latents,
                        pending_count,
                        mimi_state,
                        speed_clamped,
                    )?;
                    mimi_state = next_mimi;
                    pending_latents.clear();
                    pending_count = 0;
                    total_inference_ms += t_frame.elapsed().as_millis() as u64;

                    let pcm = smoother.push_block(&samples);
                    if !pcm.is_empty() {
                        first_emitted = true;
                        emitted_chunks += 1;
                        if ttfa_ms.is_none() {
                            ttfa_ms = Some(start_all.elapsed().as_millis() as u64);
                        }
                        if !emit_pcm_frames(&pcm, &cancel, &mut on_pcm_chunk) {
                            return Err(TtsError::SynthesisCancelled);
                        }
                        total_pcm_bytes += pcm.len();
                    }
                } else {
                    total_inference_ms += t_frame.elapsed().as_millis() as u64;
                }
            }

            if pending_count > 0 && !cancel.load(Ordering::Relaxed) {
                let t_tail = Instant::now();
                let (samples, _next_mimi) = decode_mimi_chunk(
                    &mut bundle.mimi_decoder,
                    &bundle.meta,
                    &pending_latents,
                    pending_count,
                    mimi_state,
                    speed_clamped,
                )?;
                total_inference_ms += t_tail.elapsed().as_millis() as u64;
                let pcm = smoother.push_block(&samples);
                if !pcm.is_empty() {
                    emitted_chunks += 1;
                    if ttfa_ms.is_none() {
                        ttfa_ms = Some(start_all.elapsed().as_millis() as u64);
                    }
                    if !emit_pcm_frames(&pcm, &cancel, &mut on_pcm_chunk) {
                        return Err(TtsError::SynthesisCancelled);
                    }
                    total_pcm_bytes += pcm.len();
                }
            }

            if !cancel.load(Ordering::Relaxed) {
                let tail_pcm = smoother.finish();
                if !tail_pcm.is_empty() {
                    if ttfa_ms.is_none() {
                        ttfa_ms = Some(start_all.elapsed().as_millis() as u64);
                    }
                    if !emit_pcm_frames(&tail_pcm, &cancel, &mut on_pcm_chunk) {
                        return Err(TtsError::SynthesisCancelled);
                    }
                    total_pcm_bytes += tail_pcm.len();
                }

                if !is_last_chunk {
                    let pause_samples = inter_chunk_pause_samples(&chunk_text, speed_clamped);
                    if pause_samples > 0 {
                        let silence = vec![0u8; pause_samples * 2];
                        if !emit_pcm_frames(&silence, &cancel, &mut on_pcm_chunk) {
                            return Err(TtsError::SynthesisCancelled);
                        }
                        total_pcm_bytes += silence.len();
                    }
                }
            }
        }

        let total_samples = total_pcm_bytes / 2;
        let audio_duration_ms = ((total_samples as u64) * 1000) / (SAMPLE_RATE as u64);
        let rtf = if audio_duration_ms > 0 {
            total_inference_ms as f32 / audio_duration_ms as f32
        } else {
            0.0
        };

        Ok(SynthesisStats {
            voice_id: spec.id.to_string(),
            ttfa_ms: ttfa_ms.unwrap_or(0),
            total_inference_ms,
            audio_duration_ms,
            rtf,
            chunk_count: emitted_chunks,
        })
    }
}

fn decode_mimi_chunk(
    mimi_decoder: &mut Session,
    meta: &PocketBundleMeta,
    latents: &[f32],
    frame_count: usize,
    mimi_state: Vec<DynValue>,
    speed: f32,
) -> Result<(Vec<f32>, Vec<DynValue>)> {
    let latent_tensor = Tensor::from_array(([1usize, frame_count, meta.latent_dim], latents.to_vec()))
        .map_err(|e| TtsError::Onnx(format!("mimi latent tensor error: {e}")))?;

    let mut inputs: Vec<(String, SessionInputValue<'_>)> =
        Vec::with_capacity(1 + mimi_state.len());
    inputs.push(("latent".to_string(), latent_tensor.into()));
    for (entry, val) in meta.mimi_state_manifest.iter().zip(mimi_state) {
        inputs.push((entry.input_name.clone(), val.into()));
    }

    let mut outs = mimi_decoder
        .run(inputs)
        .map_err(|e| TtsError::Onnx(format!("mimi_decoder.run failed: {e}")))?;

    let (_, audio_slice) = outs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| TtsError::Onnx(format!("extract mimi audio failed: {e}")))?;

    let samples = if (speed - 1.0).abs() > 0.05 {
        linear_speed_resample(audio_slice, speed)
    } else {
        audio_slice.to_vec()
    };

    let next_state = extract_state_outputs(&mut outs, &meta.mimi_state_manifest)?;
    Ok((samples, next_state))
}

struct ChunkAudioSmoother {
    fade_in_pending: bool,
    fade_out_at_end: bool,
    held_tail: Vec<f32>,
}

impl ChunkAudioSmoother {
    fn new(fade_in_at_start: bool, fade_out_at_end: bool) -> Self {
        Self {
            fade_in_pending: fade_in_at_start,
            fade_out_at_end,
            held_tail: Vec::new(),
        }
    }

    fn push_block(&mut self, samples: &[f32]) -> Vec<u8> {
        if samples.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(self.held_tail.len() + samples.len());
        if !self.held_tail.is_empty() {
            out.append(&mut self.held_tail);
        }

        let mut cur = samples.to_vec();
        if self.fade_in_pending {
            apply_fade_in(&mut cur);
            self.fade_in_pending = false;
        }

        if self.fade_out_at_end {
            let hold = CHUNK_EDGE_FADE_SAMPLES.min(cur.len());
            let split = cur.len() - hold;
            out.extend_from_slice(&cur[..split]);
            self.held_tail.extend_from_slice(&cur[split..]);
        } else {
            out.extend_from_slice(&cur);
        }

        f32_to_pcm16_le(&out)
    }

    fn finish(&mut self) -> Vec<u8> {
        if self.held_tail.is_empty() {
            return Vec::new();
        }
        if self.fade_out_at_end {
            apply_fade_out(&mut self.held_tail);
        }
        let pcm = f32_to_pcm16_le(&self.held_tail);
        self.held_tail.clear();
        pcm
    }
}

fn apply_fade_in(samples: &mut [f32]) {
    let fade = CHUNK_EDGE_FADE_SAMPLES.min(samples.len());
    for (i, s) in samples.iter_mut().take(fade).enumerate() {
        let gain = (i + 1) as f32 / (fade + 1) as f32;
        *s *= gain;
    }
}

fn apply_fade_out(samples: &mut [f32]) {
    let fade = CHUNK_EDGE_FADE_SAMPLES.min(samples.len());
    let len = samples.len();
    for i in 0..fade {
        let gain = (i + 1) as f32 / (fade + 1) as f32;
        samples[len - 1 - i] *= gain;
    }
}

fn inter_chunk_pause_samples(prev_chunk_text: &str, speed: f32) -> usize {
    let base_pause_ms = match prev_chunk_text.trim().chars().last() {
        Some(',' | ';' | ':') => 50.0,
        Some('.' | '!' | '?' | '…') => 120.0,
        _ => 0.0,
    };
    if base_pause_ms <= 0.0 {
        return 0;
    }
    let pause_ms = base_pause_ms / speed.clamp(0.5, 2.0);
    ((pause_ms / 1000.0) * SAMPLE_RATE as f32) as usize
}

fn extract_state_outputs(
    outputs: &mut ort::session::SessionOutputs<'_>,
    manifest: &[StateManifestEntry],
) -> Result<Vec<DynValue>> {
    let mut next_state = Vec::with_capacity(manifest.len());
    for entry in manifest {
        let val = outputs.remove(&entry.output_name).ok_or_else(|| {
            TtsError::Onnx(format!("missing state output '{}'", entry.output_name))
        })?;
        next_state.push(val);
    }
    Ok(next_state)
}

fn linear_speed_resample(samples: &[f32], speed: f32) -> Vec<f32> {
    let speed = speed.clamp(0.5, 2.0);
    let out_len = ((samples.len() as f32) / speed).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f32 * speed;
        let idx = pos.floor() as usize;
        let frac = pos - idx as f32;
        let s0 = samples.get(idx).copied().unwrap_or(0.0);
        let s1 = samples.get(idx + 1).copied().unwrap_or(s0);
        out.push(s0 + (s1 - s0) * frac);
    }
    out
}

fn emit_pcm_frames<F>(pcm: &[u8], cancel: &AtomicBool, on_pcm_chunk: &mut F) -> bool
where
    F: FnMut(&[u8]) -> bool,
{
    for frame in pcm.chunks(PCM_STREAM_FRAME_BYTES) {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        if !on_pcm_chunk(frame) {
            return false;
        }
    }
    true
}

fn build_cpu_session(
    env: &ort::environment::Environment,
    model_path: &Path,
    perf_threads: usize,
) -> Result<Session> {
    Session::builder(env)
        .map_err(|e| TtsError::Onnx(format!("Session::builder failed: {e}")))?
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(|e| TtsError::Onnx(format!("with_optimization_level failed: {e}")))?
        .with_intra_threads(perf_threads)
        .map_err(|e| TtsError::Onnx(format!("with_intra_threads failed: {e}")))?
        .with_inter_threads(1)
        .map_err(|e| TtsError::Onnx(format!("with_inter_threads failed: {e}")))?
        .commit_from_file(model_path)
        .map_err(|e| TtsError::Onnx(format!("failed to load {}: {e}", model_path.display())))
}

fn replace_colons_digit_aware(input: &str, is_german: bool) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    let chars: Vec<char> = input.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        if ch == ':' {
            let prev_digit = idx > 0 && chars[idx - 1].is_ascii_digit();
            let next_digit = idx + 1 < chars.len() && chars[idx + 1].is_ascii_digit();
            if prev_digit && next_digit {
                out.push_str(if is_german { " Uhr " } else { " " });
            } else {
                out.push(',');
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn normalize_for_pocket_meta(
    raw: &str,
    meta: &PocketBundleMeta,
    iso3_lang: &str,
    normalizer: &Normalizer,
) -> String {
    let pre = raw
        .trim()
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace(['’', '‘'], "'")
        .replace('…', "...");
    if pre.is_empty() {
        return String::new();
    }
    let normalized = if let Some(lang) =
        NormLanguage::from_code(&meta.language).or_else(|| NormLanguage::from_code(iso3_lang))
    {
        normalizer.normalize(&pre, lang)
    } else {
        let cleaned = tts_normalizer::cleanup::pre_clean(&pre, normalizer.config().emoji_strategy);
        let cased = tts_normalizer::cleanup::lowercase_all_caps_lines(&cleaned, |_| false);
        tts_normalizer::cleanup::final_cleanup(&cased)
    };
    normalized.replace('\n', " ")
}

/// Sanitizes normalized text against a Pocket TTS `SentencePieceTokenizer` vocabulary so
/// out-of-vocabulary characters (such as Spanish `Á/É/Í/Ó/Ú/Ñ`, `ü`, `-`, `'`, or stray
/// non-vocabulary symbols) never trigger raw UTF-8 byte-fallback `<0x..>` tokens while preserving
/// all native diacritics (`á`, `é`, `í`, `ó`, `ú`, `ñ`, `¿`, `ä`, `ö`, `ü`, `ß`) intact.
pub fn sanitize_for_pocket_tokenizer(text: &str, tokenizer: &SentencePieceTokenizer) -> String {
    let no_invis: String = text
        .chars()
        .filter(|&ch| !tts_normalizer::cleanup::is_invisible_or_control(ch))
        .collect();
    let deconfusable = tts_normalizer::cleanup::normalize_unicode_confusables(&no_invis, true);
    let composed = tts_normalizer::cleanup::compose_latin_nfc(&deconfusable);
    let mut out = String::with_capacity(composed.len());

    for ch in composed.chars() {
        if ch.is_whitespace() || tokenizer.contains_char(ch) {
            out.push(ch);
        } else if ch.is_uppercase() {
            let lower: String = ch.to_lowercase().collect();
            if !lower.is_empty() && lower.chars().all(|lc| tokenizer.contains_char(lc)) {
                out.push_str(&lower);
            } else {
                push_oov_latin_fallback(&mut out, ch, tokenizer);
            }
        } else if ch == '-' {
            out.push(' ');
        } else if ch == '\'' {
            // Omit apostrophes when absent from the tokenizer vocabulary to avoid <0x27> fallback.
        } else {
            push_oov_latin_fallback(&mut out, ch, tokenizer);
        }
    }

    let mut collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    loop {
        let next = collapsed
            .replace(" ,", ",")
            .replace(" .", ".")
            .replace(" ?", "?");
        if next == collapsed {
            break;
        }
        collapsed = next;
    }
    collapsed
}

fn push_ascii_or_lower_if_known(
    out: &mut String,
    upper: char,
    lower: char,
    tokenizer: &SentencePieceTokenizer,
) {
    if tokenizer.contains_char(upper) {
        out.push(upper);
    } else if tokenizer.contains_char(lower) {
        out.push(lower);
    }
}

fn push_str_if_known(out: &mut String, s: &str, tokenizer: &SentencePieceTokenizer) {
    for c in s.chars() {
        if tokenizer.contains_char(c) {
            out.push(c);
        } else if c.is_uppercase() {
            for lc in c.to_lowercase() {
                if tokenizer.contains_char(lc) {
                    out.push(lc);
                }
            }
        }
    }
}

fn push_oov_latin_fallback(out: &mut String, ch: char, tokenizer: &SentencePieceTokenizer) {
    match ch {
        'á' | 'à' | 'â' | 'ã' | 'å' | 'ä' | 'ā' | 'ă' | 'ą' => {
            if tokenizer.contains_char('a') {
                out.push('a');
            }
        }
        'Á' | 'À' | 'Â' | 'Ã' | 'Å' | 'Ä' | 'Ā' | 'Ă' | 'Ą' => {
            push_ascii_or_lower_if_known(out, 'A', 'a', tokenizer);
        }
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => {
            if tokenizer.contains_char('e') {
                out.push('e');
            }
        }
        'É' | 'È' | 'Ê' | 'Ë' | 'Ē' | 'Ė' | 'Ę' | 'Ě' => {
            push_ascii_or_lower_if_known(out, 'E', 'e', tokenizer);
        }
        'í' | 'ì' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => {
            if tokenizer.contains_char('i') {
                out.push('i');
            }
        }
        'Í' | 'Ì' | 'Î' | 'Ï' | 'Ī' | 'Į' | 'İ' => {
            push_ascii_or_lower_if_known(out, 'I', 'i', tokenizer);
        }
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => {
            if tokenizer.contains_char('o') {
                out.push('o');
            }
        }
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ő' => {
            push_ascii_or_lower_if_known(out, 'O', 'o', tokenizer);
        }
        'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => {
            if tokenizer.contains_char('u') {
                out.push('u');
            }
        }
        'Ú' | 'Ù' | 'Û' | 'Ü' | 'Ū' | 'Ů' | 'Ű' => {
            push_ascii_or_lower_if_known(out, 'U', 'u', tokenizer);
        }
        'ý' | 'ÿ' => {
            if tokenizer.contains_char('y') {
                out.push('y');
            }
        }
        'Ý' | 'Ÿ' => push_ascii_or_lower_if_known(out, 'Y', 'y', tokenizer),
        'ñ' | 'ń' | 'ň' => {
            if tokenizer.contains_char('n') {
                out.push('n');
            }
        }
        'Ñ' | 'Ń' | 'Ň' => push_ascii_or_lower_if_known(out, 'N', 'n', tokenizer),
        'ç' | 'ć' | 'č' => {
            if tokenizer.contains_char('c') {
                out.push('c');
            }
        }
        'Ç' | 'Ć' | 'Č' => push_ascii_or_lower_if_known(out, 'C', 'c', tokenizer),
        'š' | 'ś' | 'ş' | 'ș' => {
            if tokenizer.contains_char('s') {
                out.push('s');
            }
        }
        'Š' | 'Ś' | 'Ş' | 'Ș' => push_ascii_or_lower_if_known(out, 'S', 's', tokenizer),
        'ž' | 'ź' | 'ż' => {
            if tokenizer.contains_char('z') {
                out.push('z');
            }
        }
        'Ž' | 'Ź' | 'Ż' => push_ascii_or_lower_if_known(out, 'Z', 'z', tokenizer),
        'ł' | 'ľ' => {
            if tokenizer.contains_char('l') {
                out.push('l');
            }
        }
        'Ł' | 'Ľ' => push_ascii_or_lower_if_known(out, 'L', 'l', tokenizer),
        'ř' => {
            if tokenizer.contains_char('r') {
                out.push('r');
            }
        }
        'Ř' => push_ascii_or_lower_if_known(out, 'R', 'r', tokenizer),
        'ď' | 'đ' | 'ð' => {
            if tokenizer.contains_char('d') {
                out.push('d');
            }
        }
        'Ď' | 'Đ' | 'Ð' => push_ascii_or_lower_if_known(out, 'D', 'd', tokenizer),
        'ť' | 'ţ' | 'ț' => {
            if tokenizer.contains_char('t') {
                out.push('t');
            }
        }
        'Ť' | 'Ţ' | 'Ț' => push_ascii_or_lower_if_known(out, 'T', 't', tokenizer),
        'ğ' => {
            if tokenizer.contains_char('g') {
                out.push('g');
            }
        }
        'Ğ' => push_ascii_or_lower_if_known(out, 'G', 'g', tokenizer),
        'œ' => push_str_if_known(out, "oe", tokenizer),
        'Œ' => push_str_if_known(out, "Oe", tokenizer),
        'æ' => push_str_if_known(out, "ae", tokenizer),
        'Æ' => push_str_if_known(out, "Ae", tokenizer),
        'ß' | 'ẞ' => push_str_if_known(out, "ss", tokenizer),
        'þ' => push_str_if_known(out, "th", tokenizer),
        'Þ' => push_str_if_known(out, "Th", tokenizer),
        '/' | '\\' | '|' | '_' | '–' | '—' | '•' | '·' | '~' | '+' | '=' | '→' | '←' | '↔' => {
            out.push(' ');
        }
        // Drop any remaining OOV character so Pocket TTS never receives raw <0x..> byte-fallback tokens.
        _ => {}
    }
}

/// Applies Pocket-TTS-specific punctuation framing and short-input padding after normalization.
pub fn finalize_pocket_chunk_prompt(normalized: &str, meta: &PocketBundleMeta) -> (String, usize) {
    let mut text = normalized
        .trim()
        .replace(['\n', '\r'], " ")
        .replace(['’', '‘'], "'")
        .replace('…', "...");

    if text.is_empty() {
        return (String::new(), 1);
    }

    let apply_multilingual_cleanup =
        meta.remove_semicolons || (!meta.language.is_empty() && !meta.language.starts_with("english"));
    if apply_multilingual_cleanup {
        text = replace_colons_digit_aware(&text, meta.language.starts_with("german"));
        text = text
            .replace('!', ".")
            .replace([';', '–', '—'], ",")
            .replace('/', " ");
        let preserve_inverted_q = meta.language.starts_with("spanish");
        text.retain(|c| {
            !matches!(
                c,
                '"' | '“' | '”' | '„' | '«' | '»' | '(' | ')' | '[' | ']' | '¡' | '*'
            ) && (c != '¿' || preserve_inverted_q)
        });
    }

    if meta.remove_semicolons {
        text = text.replace(';', ",");
    }

    text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    loop {
        let next = text
            .replace(" ,", ",")
            .replace(" .", ".")
            .replace(" ?", "?")
            .replace(",,", ",")
            .replace(".,", ".")
            .replace(",.", ".")
            .replace("?,", "?")
            .replace("?.", "?")
            .replace("!,", "!");
        if next == text {
            break;
        }
        text = next;
    }
    text = text.trim().to_string();
    if text.is_empty() {
        return (String::new(), 1);
    }

    let word_count = text.split_whitespace().count();
    let frames_after_eos_guess = if word_count <= 4 { 3 } else { 1 };

    let mut chars = text.chars();
    if let Some(first) = chars.next() {
        if first.is_lowercase() {
            let upper: String = first.to_uppercase().collect();
            text = format!("{upper}{}", chars.as_str());
        }
    }
    if text.ends_with(',') {
        text.pop();
        text.push('.');
    } else if let Some(last) = text.chars().last() {
        if last.is_alphanumeric() {
            text.push('.');
        }
    }
    if meta.pad_with_spaces_for_short_inputs && word_count < 5 {
        text = format!("        {text}");
    }
    (text, frames_after_eos_guess)
}

pub fn prepare_text_prompt(raw: &str, meta: &PocketBundleMeta) -> (String, usize) {
    prepare_text_prompt_for_lang(raw, meta, "")
}

pub fn prepare_text_prompt_for_lang(
    raw: &str,
    meta: &PocketBundleMeta,
    iso3_lang: &str,
) -> (String, usize) {
    let normalized = normalize_for_pocket_meta(raw, meta, iso3_lang, &DEFAULT_POCKET_NORMALIZER);
    finalize_pocket_chunk_prompt(&normalized, meta)
}

fn split_digit_aware(text: &str, delimiters: &[char], protected: &[char]) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut parts = Vec::new();
    let mut buf = String::new();

    for (idx, &ch) in chars.iter().enumerate() {
        buf.push(ch);
        if delimiters.contains(&ch) {
            let prev_digit = idx > 0 && chars[idx - 1].is_ascii_digit();
            let next_digit = idx + 1 < chars.len() && chars[idx + 1].is_ascii_digit();
            if protected.contains(&ch) && prev_digit && next_digit {
                continue;
            }
            let trimmed = buf.trim();
            if !trimmed.is_empty() {
                parts.push(trimmed.to_string());
            }
            buf.clear();
        }
    }

    let trimmed = buf.trim();
    if !trimmed.is_empty() {
        parts.push(trimmed.to_string());
    }
    parts
}

fn split_clause_by_words(
    clause: &str,
    tokenizer: &SentencePieceTokenizer,
    max_tok: usize,
) -> Vec<String> {
    if tokenizer.encode(clause).len() <= max_tok {
        return vec![clause.to_string()];
    }
    let mut pieces = Vec::new();
    let mut cur = String::new();
    for word in clause.split_whitespace() {
        let candidate = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{cur} {word}")
        };
        if tokenizer.encode(&candidate).len() > max_tok && !cur.is_empty() {
            pieces.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = candidate;
        }
    }
    if !cur.is_empty() {
        pieces.push(cur);
    }
    pieces
}

fn split_pocket_chunks(
    text: &str,
    tokenizer: &SentencePieceTokenizer,
    max_tokens: usize,
) -> Vec<String> {
    let max_tok = max_tokens.max(16);
    if tokenizer.encode(text).len() <= max_tok {
        return vec![text.to_string()];
    }

    // Split along sentence punctuation first, then clause punctuation if still over max_tok,
    // without breaking inside numeric literals such as `3.14`, `64.441`, `2,000`, or `14:30`.
    let mut chunks = Vec::new();
    let mut current = String::new();
    for s in split_digit_aware(text, &['.', '!', '?', '…'], &['.']) {
        if tokenizer.encode(&s).len() > max_tok {
            if !current.is_empty() {
                chunks.push(std::mem::take(&mut current));
            }
            let mut sub = String::new();
            for c in split_digit_aware(&s, &[',', ';', ':'], &[',', ':']) {
                for piece in split_clause_by_words(&c, tokenizer, max_tok) {
                    let candidate = if sub.is_empty() {
                        piece.clone()
                    } else {
                        format!("{sub} {piece}")
                    };
                    if tokenizer.encode(&candidate).len() > max_tok && !sub.is_empty() {
                        chunks.push(std::mem::take(&mut sub));
                        sub = piece;
                    } else {
                        sub = candidate;
                    }
                }
            }
            if !sub.is_empty() {
                chunks.push(sub);
            }
            continue;
        }

        let candidate = if current.is_empty() {
            s.clone()
        } else {
            format!("{current} {s}")
        };
        if tokenizer.encode(&candidate).len() > max_tok && !current.is_empty() {
            chunks.push(std::mem::take(&mut current));
            current = s;
        } else {
            current = candidate;
        }
    }

    if !current.is_empty() {
        chunks.push(current);
    }
    if chunks.is_empty() {
        vec![text.to_string()]
    } else {
        chunks
    }
}

fn estimate_max_frames(token_count: usize, frame_rate: f32) -> usize {
    let sec = (token_count as f32 / 3.0) + 2.5;
    ((sec * frame_rate).ceil() as usize).clamp(16, 450)
}

pub fn estimate_min_eos_step(prompt: &str, frame_rate: f32, frame_limit: usize) -> usize {
    let alnum_chars = prompt.chars().filter(|c| c.is_alphanumeric()).count();
    let min_from_text = ((alnum_chars as f32 / 26.0) * frame_rate).floor() as usize;
    MIN_FRAMES_BEFORE_EOS
        .max(min_from_text)
        .min((frame_limit / 2).max(MIN_FRAMES_BEFORE_EOS))
}

struct FastRng {
    state: u64,
}

impl FastRng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x1234_5678_9ABC_DEF0 } else { seed },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn next_uniform_open01(&mut self) -> f32 {
        let v = (self.next_u64() >> 40) as u32;
        ((v as f32) + 0.5) / ((1u32 << 24) as f32)
    }

    fn next_gaussian(&mut self) -> f32 {
        let u1 = self.next_uniform_open01().max(1e-7);
        let u2 = self.next_uniform_open01();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_subtensor_copies_kv_cache_prefix_into_1000_slot_buffer() {
        // Shape [2, 1, 3, 1, 2] -> [2, 1, 5, 1, 2]
        let src_shape = [2, 1, 3, 1, 2];
        let dst_shape = [2, 1, 5, 1, 2];
        let src: Vec<f32> = (1..=12).map(|x| x as f32).collect();
        let mut dst = vec![f32::NAN; 20];

        copy_subtensor(&src, &src_shape, &mut dst, &dst_shape);

        // Layer 0 (offset 0..10): first 3 frames (6 values) copied, frames 3..5 remain NaN
        assert_eq!(&dst[0..6], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert!(dst[6].is_nan());
        // Layer 1 (offset 10..20): next 6 values copied
        assert_eq!(&dst[10..16], &[7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
        assert!(dst[16].is_nan());
    }

    #[test]
    fn prepare_text_prompt_normalizes_punctuation_and_eos_frames() {
        let meta = PocketBundleMeta {
            language: "german".to_string(),
            sample_rate: 24000,
            frame_rate: 12.5,
            samples_per_frame: 1920,
            latent_dim: 32,
            conditioning_dim: 1024,
            pad_with_spaces_for_short_inputs: false,
            remove_semicolons: true,
            model_recommended_frames_after_eos: None,
            max_token_per_chunk: 50,
            flow_lm_state_manifest: Vec::new(),
            mimi_state_manifest: Vec::new(),
        };
        let (out, eos) = prepare_text_prompt("hallo; welt", &meta);
        assert_eq!(out, "Hallo, welt.");
        assert_eq!(eos, 3);

        let (de_out, de_eos) = prepare_text_prompt(
            "„Sehr geehrte Damen und Herren“ – das ist ein Beispiel;",
            &meta,
        );
        assert_eq!(
            de_out,
            "Sehr geehrte Damen und Herren, das ist ein Beispiel."
        );
        assert_eq!(de_eos, 1);

        let (colon_out, _) = prepare_text_prompt("Achtung: Es ist 14:30! Weiter…", &meta);
        assert_eq!(colon_out, "Achtung, Es ist vierzehn Uhr dreißig. Weiter...");

        let (de_inflation, _) = prepare_text_prompt(
            "Die Inflationsrate in Deutschland liegt im November 2026 voraussichtlich bei +2,6 %",
            &meta,
        );
        assert_eq!(
            de_inflation,
            "Die Inflationsrate in Deutschland liegt im November zweitausendsechsundzwanzig voraussichtlich bei plus zwei Komma sechs Prozent."
        );

        let (de_salary, _) = prepare_text_prompt(
            "Das durchschnittliche Bruttojahreseinkommen für Vollzeitbeschäftigte in Deutschland lag 2025 bei 64.441 Euro",
            &meta,
        );
        assert_eq!(
            de_salary,
            "Das durchschnittliche Bruttojahreseinkommen für Vollzeitbeschäftigte in Deutschland lag zweitausendfünfundzwanzig bei vierundsechzigtausendvierhunderteinundvierzig Euro."
        );

        let en_meta = PocketBundleMeta {
            language: "english_2026-04".to_string(),
            remove_semicolons: false,
            ..meta
        };
        let (en_out, _) = prepare_text_prompt("Notice: Wait! Really…", &en_meta);
        assert_eq!(en_out, "Notice: Wait! Really...");

        let (en_households, _) =
            prepare_text_prompt("the 2,000 richest American households", &en_meta);
        assert_eq!(
            en_households,
            "The two thousand richest American households."
        );

        let (en_mxn, _) = prepare_text_prompt(
            "The average gross monthly salary in Mexico is approximately MXN 16,500",
            &en_meta,
        );
        assert_eq!(
            en_mxn,
            "The average gross monthly salary in Mexico is approximately sixteen thousand five hundred Mexican pesos."
        );

        let (en_dollar_pre, _) = prepare_text_prompt("That costs $16,500.", &en_meta);
        assert_eq!(
            en_dollar_pre,
            "That costs sixteen thousand five hundred dollars."
        );

        let (en_dollar_post, _) = prepare_text_prompt("That costs 100,000$.", &en_meta);
        assert_eq!(
            en_dollar_post,
            "That costs one hundred thousand dollars."
        );
    }

    #[test]
    fn split_digit_aware_never_breaks_numbers() {
        let sentences = split_digit_aware(
            "Value is 3.14 and 64.441. Next sentence!",
            &['.', '!', '?', '…'],
            &['.'],
        );
        assert_eq!(sentences, vec!["Value is 3.14 and 64.441.", "Next sentence!"]);

        let clauses = split_digit_aware(
            "Between 2,000, 16,500, and 14:30, wait",
            &[',', ';', ':'],
            &[',', ':'],
        );
        assert_eq!(clauses, vec!["Between 2,000,", "16,500,", "and 14:30,", "wait"]);
    }

    #[test]
    fn estimates_safe_minimum_eos_step_by_text_length() {
        assert_eq!(estimate_min_eos_step("Ja.", 12.5, 48), 6);
        let short_min = estimate_min_eos_step("Ich habe es geschafft.", 12.5, 56);
        assert!((8..=12).contains(&short_min), "unexpected short_min={short_min}");
        let long_prompt = "Dies ist ein deutlich längerer deutscher Satz mit vielen Wörtern für den Test.";
        let long_min = estimate_min_eos_step(long_prompt, 12.5, 110);
        assert!(long_min > short_min);
        assert!(long_min <= 55);
    }

    #[test]
    fn pocket_engine_normalizes_german_reference_and_supports_runtime_lexicon() {
        let meta = PocketBundleMeta {
            language: "german".to_string(),
            sample_rate: 24000,
            frame_rate: 12.5,
            samples_per_frame: 1920,
            latent_dim: 32,
            conditioning_dim: 1024,
            pad_with_spaces_for_short_inputs: false,
            remove_semicolons: true,
            model_recommended_frames_after_eos: None,
            max_token_per_chunk: 50,
            flow_lm_state_manifest: Vec::new(),
            mimi_state_manifest: Vec::new(),
        };
        let (out, _) = prepare_text_prompt(
            "Das im Januar 2026 veröffentlichte Kyutai Pocket TTS ist unser neuestes Modell.",
            &meta,
        );
        assert_eq!(
            out,
            "Das im Januar zweitausendsechsundzwanzig veröffentlichte Kjutai Pocket Teh Teh Ess ist unser neuestes Modell."
        );
        assert!(!out.chars().any(|c| c.is_ascii_digit()));

        let env_holder = Arc::new(OrtEnvHolder::new(PathBuf::from("nonexistent.so")));
        let engine = PocketTtsEngine::new(env_holder);
        let added = engine
            .load_lexicon_json(r#"{"de": {"gRPC": "Ge Err Pe Zeh"}}"#)
            .unwrap();
        assert_eq!(added, 1);
        let guard = engine.normalizer.read().unwrap();
        assert_eq!(
            normalize_for_pocket_meta("Test über gRPC", &meta, "deu", &guard),
            "Test über Ge Err Pe Zeh"
        );
    }

    fn build_spanish_like_tokenizer() -> SentencePieceTokenizer {
        fn push_varint(out: &mut Vec<u8>, mut val: u64) {
            loop {
                let mut b = (val & 0x7f) as u8;
                val >>= 7;
                if val != 0 {
                    b |= 0x80;
                }
                out.push(b);
                if val == 0 {
                    break;
                }
            }
        }

        let mut model = Vec::new();
        let mut add_piece = |piece: &str, score: f32, ptype: u32| {
            let mut sub = Vec::new();
            push_varint(&mut sub, (1 << 3) | 2);
            push_varint(&mut sub, piece.len() as u64);
            sub.extend_from_slice(piece.as_bytes());
            push_varint(&mut sub, (2 << 3) | 5);
            sub.extend_from_slice(&score.to_le_bytes());
            push_varint(&mut sub, 3 << 3);
            push_varint(&mut sub, ptype as u64);

            push_varint(&mut model, (1 << 3) | 2);
            push_varint(&mut model, sub.len() as u64);
            model.extend_from_slice(&sub);
        };

        add_piece("<unk>", 0.0, 2);
        add_piece("<s>", 0.0, 3);
        for b in 0u8..=255 {
            add_piece(&format!("<0x{b:02X}>"), 0.0, 6);
        }
        // Mirror spanish/tokenizer.model's exact character inventory:
        // has `á é í ó ú ñ ¿` and `A..J L..W Y`, lacks `Á É Í Ó Ú Ñ ü - '`
        let vocab_chars = ",.0123456789?ABCDEFGHIJLMNOPQRSTUVWYabcdefghijklmnopqrstuvwxyz¿áéíñóú▁";
        for ch in vocab_chars.chars() {
            let mut buf = [0u8; 4];
            add_piece(ch.encode_utf8(&mut buf), -5.0, 1);
        }
        // Add common multi-char Spanish pieces to test realistic chunk counts
        for piece in [
            "▁De", "▁manera", "▁que", "▁al", "▁de", "▁la", "▁un", "▁mi", "▁en", "▁y", "▁a", "▁su",
            "▁capaz", "▁muchos", "▁años", "▁alma", "▁cuerpo", "▁¿", "ación", "idad",
        ] {
            add_piece(piece, -2.5, 1);
        }

        SentencePieceTokenizer::from_bytes(&model).unwrap()
    }

    #[test]
    fn spanish_pocket_pipeline_sanitizes_oov_preserves_tilde_n_and_chunks_safely() {
        let tok = build_spanish_like_tokenizer();
        let es_meta = PocketBundleMeta {
            language: "spanish".to_string(),
            sample_rate: 24000,
            frame_rate: 12.5,
            samples_per_frame: 1920,
            latent_dim: 32,
            conditioning_dim: 1024,
            pad_with_spaces_for_short_inputs: false,
            remove_semicolons: false,
            model_recommended_frames_after_eos: None,
            max_token_per_chunk: 50,
            flow_lm_state_manifest: Vec::new(),
            mimi_state_manifest: Vec::new(),
        };

        // 1. Failing Spanish sentence (both NFC and NFD)
        let nfc = "De manera que, al enterarme de la posibilidad de conseguir un líquido capaz de prolongar muchos años mi existencia, resolví dedicarme en cuerpo y alma a su fabricación.";
        let nfd = "De manera que, al enterarme de la posibilidad de conseguir un li\u{0301}quido capaz de prolongar muchos an\u{0303}os mi existencia, resolvi\u{0301} dedicarme en cuerpo y alma a su fabricacio\u{0301}n.";

        for input in [nfc, nfd] {
            let (raw_prepared, _) = prepare_text_prompt_for_lang(input, &es_meta, "spa");
            let prepared = sanitize_for_pocket_tokenizer(&raw_prepared, &tok);
            assert!(prepared.contains("años"));
            assert!(prepared.contains("líquido"));
            assert!(prepared.contains("resolví"));
            assert!(prepared.contains("fabricación"));

            let chunks = split_pocket_chunks(&prepared, &tok, es_meta.max_token_per_chunk.min(36));
            assert!(
                chunks.len() >= 2,
                "expected multi-chunk clause split under <=36 token cap, got {chunks:?}"
            );
            for chunk in &chunks {
                assert!(
                    tok.encode(chunk).len() <= 36,
                    "raw chunk exceeded 36 tokens: {chunk}"
                );
                let (p, _) = finalize_pocket_chunk_prompt(chunk, &es_meta);
                let final_prompt = sanitize_for_pocket_tokenizer(&p, &tok);
                let ids = tok.encode(&final_prompt);
                assert!(
                    ids.len() <= 37 && ids.len() <= es_meta.max_token_per_chunk,
                    "finalized chunk exceeded limit ({}): {final_prompt}",
                    ids.len()
                );
                // Byte fallback tokens are ids 2..=257
                assert!(
                    ids.iter().all(|&id| id >= 258),
                    "unexpected byte-fallback token in {ids:?} for {final_prompt:?}"
                );
            }
        }

        // 2. OOV uppercase accented letters map to native lowercase (preserving ñ and accents)
        let (p_oov, _) = prepare_text_prompt_for_lang("Ñandú, Último, Éste, ¿Cómo?", &es_meta, "spa");
        let s_oov = sanitize_for_pocket_tokenizer(&p_oov, &tok);
        assert_eq!(s_oov, "ñandú, último, éste, ¿Cómo?");
        assert!(tok.encode(&s_oov).iter().all(|&id| id >= 258));

        // 3. Rare OOV `ü`, `-`, `'` sanitize without byte fallback
        let (p_special, _) = prepare_text_prompt_for_lang(
            "El pingüino hispano-americano d'Orsay.",
            &es_meta,
            "spa",
        );
        let s_special = sanitize_for_pocket_tokenizer(&p_special, &tok);
        assert_eq!(s_special, "El pinguino hispano americano dOrsay.");
        assert!(tok.encode(&s_special).iter().all(|&id| id >= 258));

        // 4. Word-boundary fallback when a long commaless clause exceeds max_tok
        let long_clause = "De manera que al enterarme de la posibilidad de conseguir un liquido capaz de prolongar muchos años mi existencia.";
        let word_chunks = split_pocket_chunks(long_clause, &tok, 24);
        assert!(word_chunks.len() >= 2);
        for c in &word_chunks {
            assert!(
                tok.encode(c).len() <= 24,
                "word-split chunk exceeded 24 tokens: {c}"
            );
        }
    }

    fn build_german_like_tokenizer() -> SentencePieceTokenizer {
        fn push_varint(out: &mut Vec<u8>, mut val: u64) {
            loop {
                let mut b = (val & 0x7f) as u8;
                val >>= 7;
                if val != 0 {
                    b |= 0x80;
                }
                out.push(b);
                if val == 0 {
                    break;
                }
            }
        }

        let mut model = Vec::new();
        let mut add_piece = |piece: &str, score: f32, ptype: u32| {
            let mut sub = Vec::new();
            push_varint(&mut sub, (1 << 3) | 2);
            push_varint(&mut sub, piece.len() as u64);
            sub.extend_from_slice(piece.as_bytes());
            push_varint(&mut sub, (2 << 3) | 5);
            sub.extend_from_slice(&score.to_le_bytes());
            push_varint(&mut sub, 3 << 3);
            push_varint(&mut sub, ptype as u64);

            push_varint(&mut model, (1 << 3) | 2);
            push_varint(&mut model, sub.len() as u64);
            model.extend_from_slice(&sub);
        };

        add_piece("<unk>", 0.0, 2);
        add_piece("<s>", 0.0, 3);
        for b in 0u8..=255 {
            add_piece(&format!("<0x{b:02X}>"), 0.0, 6);
        }
        let vocab_chars = ",.0123456789?ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzÄÖÜäöüß▁";
        for ch in vocab_chars.chars() {
            let mut buf = [0u8; 4];
            add_piece(ch.encode_utf8(&mut buf), -5.0, 1);
        }
        for piece in [
            "▁Insight", "▁eins", "▁Der", "▁Kollaps", "▁des", "▁Lohn", "▁Arbeits", "▁Nexus",
            "▁und", "▁die", "▁Deflation", "▁Historisch", "▁basierte", "▁Ökonomie", "▁auf",
            "▁der", "▁Knappheit", "▁menschlicher", "▁Arbeitszeit",
        ] {
            add_piece(piece, -2.5, 1);
        }

        SentencePieceTokenizer::from_bytes(&model).unwrap()
    }

    #[test]
    fn german_pocket_pipeline_eliminates_homoglyphs_variation_selectors_and_oov_byte_fallback() {
        let tok = build_german_like_tokenizer();
        let de_meta = PocketBundleMeta {
            language: "german".to_string(),
            sample_rate: 24000,
            frame_rate: 12.5,
            samples_per_frame: 1920,
            latent_dim: 32,
            conditioning_dim: 1024,
            pad_with_spaces_for_short_inputs: false,
            remove_semicolons: true,
            model_recommended_frames_after_eos: None,
            max_token_per_chunk: 50,
            flow_lm_state_manifest: Vec::new(),
            mimi_state_manifest: Vec::new(),
        };

        let obfuscated = "Insight 1: Der K\u{03BF}ll\u{0430}\u{0440}\u{0455} des Lohn-\u{0391}rbeit\u{0455}-\u{039D}\u{0435}\u{0445}us und d\u{0456}\u{0435} Deflation \u{0397}ist\u{03BF}risch basierte d\u{0456}\u{0435} Ök\u{043E}n\u{03BF}mie auf d\u{0435}r \u{039A}napph\u{0435}\u{0456}t menschlich\u{0435}r \u{0410}rbeit\u{0455}z\u{0435}\u{0456}t.\u{FE07}";
        let (raw_prepared, _) = prepare_text_prompt_for_lang(obfuscated, &de_meta, "deu");
        let prepared = sanitize_for_pocket_tokenizer(&raw_prepared, &tok);
        assert_eq!(
            prepared,
            "Insight eins, Der Kollaps des Lohn Arbeits Nexus und die Deflation Historisch basierte die Ökonomie auf der Knappheit menschlicher Arbeitszeit."
        );

        let chunks = split_pocket_chunks(&prepared, &tok, de_meta.max_token_per_chunk.min(36));
        assert!(!chunks.is_empty());
        for chunk in &chunks {
            let (p, _) = finalize_pocket_chunk_prompt(chunk, &de_meta);
            let final_prompt = sanitize_for_pocket_tokenizer(&p, &tok);
            let ids = tok.encode(&final_prompt);
            assert!(
                ids.iter().all(|&id| id >= 258),
                "unexpected byte-fallback token in {ids:?} for {final_prompt:?}"
            );
        }

        // OOV loanwords and stray symbols must also never produce byte-fallback tokens
        let (loan_p, _) = prepare_text_prompt_for_lang("Café, façade, São Paulo ★ ™ Ж", &de_meta, "deu");
        let loan_sanitized = sanitize_for_pocket_tokenizer(&loan_p, &tok);
        assert_eq!(loan_sanitized, "Cafe, facade, Sao Paulo.");
        let loan_ids = tok.encode(&loan_sanitized);
        assert!(
            loan_ids.iter().all(|&id| id >= 258),
            "unexpected byte-fallback token in {loan_ids:?} for {loan_sanitized:?}"
        );
    }

    #[test]
    fn chunk_audio_smoother_fades_boundaries_and_computes_pause() {
        let decode_i16 = |bytes: &[u8]| -> Vec<i16> {
            bytes
                .chunks_exact(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]))
                .collect()
        };

        // Chunk 1 of 2: no fade-in, fade-out on actual final 120 samples
        let mut s1 = ChunkAudioSmoother::new(false, true);
        let block = vec![0.5f32; 500];
        let mut pcm1 = s1.push_block(&block);
        pcm1.extend_from_slice(&s1.push_block(&block));
        pcm1.extend_from_slice(&s1.finish());
        let samples1 = decode_i16(&pcm1);
        assert_eq!(samples1.len(), 1000);
        // Start of chunk 1 is untouched
        assert_eq!(samples1[0], 16384);
        // Internal boundary at index 500 is untouched
        assert_eq!(samples1[499], 16384);
        assert_eq!(samples1[500], 16384);
        // End of chunk 1 fades smoothly toward 0
        assert!(samples1[999].abs() < 200);
        assert!(samples1[999] < samples1[990]);

        // Chunk 2 of 2: fade-in on first 120 samples, no fade-out at end
        let mut s2 = ChunkAudioSmoother::new(true, false);
        let mut pcm2 = s2.push_block(&block);
        pcm2.extend_from_slice(&s2.finish());
        let samples2 = decode_i16(&pcm2);
        assert_eq!(samples2.len(), 500);
        assert!(samples2[0].abs() < 200);
        assert!(samples2[0] < samples2[10]);
        assert_eq!(samples2[499], 16384);

        // Inter-chunk pause durations
        assert_eq!(inter_chunk_pause_samples("werden können,", 1.0), 1200); // 50 ms @ 24 kHz
        assert_eq!(inter_chunk_pause_samples("Ende.", 1.0), 2880); // 120 ms @ 24 kHz
        assert_eq!(inter_chunk_pause_samples("Ende.", 2.0), 1440);
        assert_eq!(inter_chunk_pause_samples("mitten im", 1.0), 0);
    }
}
