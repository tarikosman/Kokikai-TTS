use ort::environment::Environment;
use ort::session::builder::GraphOptimizationLevel;
use ort::session::Session;
use ort::value::Tensor;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use super::kokoro_tokenizer::{tokenize_ipa_chunked, VoiceEmbedding, STYLE_DIM};
use super::{detect_performance_core_count, OrtEnvHolder, SynthesisStats};
use crate::audio::{GaplessStitcher, SAMPLE_RATE};
use crate::catalog::{find_voice, ModelPackId, ModelPrecision, VoiceSpec};
use crate::error::{Result, TtsError};
use crate::normalizer::{adaptive_chunk_text, normalize_text, ChunkBoundary};
use crate::phonemizer::Phonemizer;
use crate::storage::StorageManager;

const PCM_STREAM_FRAME_BYTES: usize = 4096;

struct LoadedModel {
    pack_id: ModelPackId,
    precision: ModelPrecision,
    path: PathBuf,
    session: Session,
    token_input_name: String,
    style_input_name: String,
    speed_input_name: String,
}

struct LoadedVoice {
    voice_id: String,
    embedding: Arc<VoiceEmbedding>,
}

struct SynthesizedChunk {
    samples: Vec<f32>,
    boundary: ChunkBoundary,
    inference_ms: u64,
}

pub struct KokoroEngine {
    env_holder: Arc<OrtEnvHolder>,
    model_state: Arc<Mutex<Option<LoadedModel>>>,
    voice_cache: Arc<Mutex<Option<LoadedVoice>>>,
    perf_threads: usize,
}

impl KokoroEngine {
    pub fn new(env_holder: Arc<OrtEnvHolder>) -> Self {
        let perf_threads = detect_performance_core_count();
        log::info!(
            "KokoroEngine configured with {} intra-op threads",
            perf_threads
        );
        Self {
            env_holder,
            model_state: Arc::new(Mutex::new(None)),
            voice_cache: Arc::new(Mutex::new(None)),
            perf_threads,
        }
    }

    pub fn unload(&self) {
        *self.model_state.lock().unwrap() = None;
        *self.voice_cache.lock().unwrap() = None;
    }

    fn ensure_ort_env(&self) -> Result<&Environment> {
        self.env_holder.ensure_env()
    }

    /// Preload and warm up the ONNX model & voice embedding for `voice_id`
    /// (called from `TextToSpeechService.onLoadVoice()`).
    pub fn load_voice(&self, storage: &StorageManager, voice_id: &str) -> Result<()> {
        let spec =
            find_voice(voice_id).ok_or_else(|| TtsError::UnknownVoice(voice_id.to_string()))?;
        self.ensure_loaded(storage, spec)?;
        Ok(())
    }

    fn ensure_loaded(
        &self,
        storage: &StorageManager,
        spec: &'static VoiceSpec,
    ) -> Result<Arc<VoiceEmbedding>> {
        let env = self.ensure_ort_env()?;

        let pref = storage.preferred_precision();
        let (precision, model_path) = storage
            .resolve_installed_model(spec.model_pack, pref)
            .ok_or_else(|| TtsError::ModelMissing(spec.id.to_string()))?;

        let voice_path = storage
            .voice_file_path(spec.id)
            .ok_or_else(|| TtsError::VoiceNotInstalled(spec.id.to_string()))?;

        // 1. Load or reuse cached voice embedding
        let embedding = {
            let vguard = self.voice_cache.lock().unwrap();
            vguard
                .as_ref()
                .filter(|c| c.voice_id == spec.id)
                .map(|c| c.embedding.clone())
        };
        let embedding = match embedding {
            Some(emb) => emb,
            None => {
                let emb = Arc::new(VoiceEmbedding::from_file(&voice_path, spec.voice_format)?);
                let mut vguard = self.voice_cache.lock().unwrap();
                *vguard = Some(LoadedVoice {
                    voice_id: spec.id.to_string(),
                    embedding: emb.clone(),
                });
                emb
            }
        };

        // 2. Load or reuse ONNX Session
        {
            let mut mguard = self.model_state.lock().unwrap();
            let already_loaded = mguard
                .as_ref()
                .map(|m| {
                    m.pack_id == spec.model_pack
                        && m.precision == precision
                        && m.path == model_path
                })
                .unwrap_or(false);

            if !already_loaded {
                // Drop previous session first so mobile RAM stays bounded
                *mguard = None;

                let is_quantized = spec.model_pack.is_quantized(precision);
                let mut session =
                    build_mobile_session(env, &model_path, self.perf_threads, is_quantized)?;
                let (token_input_name, style_input_name, speed_input_name) =
                    detect_input_names(&session);

                // Warm up memory arenas & XNNPACK kernels on a minimal dummy sequence
                let dummy_style = embedding.select_style(1);
                if let Err(err) = run_single_inference(
                    &mut session,
                    &token_input_name,
                    &style_input_name,
                    &speed_input_name,
                    &[0, 50, 0],
                    &dummy_style,
                    1.0,
                ) {
                    log::warn!("Model warmup skipped due to error: {err}");
                }

                *mguard = Some(LoadedModel {
                    pack_id: spec.model_pack,
                    precision,
                    path: model_path,
                    session,
                    token_input_name,
                    style_input_name,
                    speed_input_name,
                });
            }
        }

        Ok(embedding)
    }

    /// Synthesize `text` using producer-consumer pipelining and gapless chunk stitching.
    ///
    /// Chunk `N+1` runs ONNX inference concurrently while `on_pcm_chunk` streams chunk `N`'s
    /// PCM16-LE bytes to Android's `SynthesisCallback` or `AudioTrack`.
    #[allow(clippy::too_many_arguments)]
    pub fn synthesize_streaming<F>(
        &self,
        storage: &StorageManager,
        phonemizer: &dyn Phonemizer,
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

        let embedding = self.ensure_loaded(storage, spec)?;
        let normalized = normalize_text(text, spec.iso3_lang);
        if normalized.is_empty() {
            return Ok(SynthesisStats {
                voice_id: spec.id.to_string(),
                ttfa_ms: 0,
                total_inference_ms: 0,
                audio_duration_ms: 0,
                rtf: 0.0,
                chunk_count: 0,
            });
        }

        // Synthesize intact sentences up to 320 chars (~510 IPA tokens) for natural prosody
        // and zero mid-sentence breaks.
        let text_chunks = adaptive_chunk_text(&normalized, 320, 320);
        let mut jobs: Vec<(Vec<i64>, ChunkBoundary)> = Vec::new();
        for chunk in text_chunks {
            if cancel.load(Ordering::Relaxed) {
                return Err(TtsError::SynthesisCancelled);
            }
            let ipa = phonemizer.text_to_ipa(&chunk.text, spec.espeak_voice)?;
            let token_seqs = tokenize_ipa_chunked(&ipa);
            let seq_count = token_seqs.len();
            for (idx, seq) in token_seqs.into_iter().enumerate() {
                let boundary = if idx + 1 < seq_count {
                    ChunkBoundary::HardSplit
                } else {
                    chunk.boundary
                };
                jobs.push((seq, boundary));
            }
        }

        if jobs.is_empty() {
            return Ok(SynthesisStats {
                voice_id: spec.id.to_string(),
                ttfa_ms: 0,
                total_inference_ms: 0,
                audio_duration_ms: 0,
                rtf: 0.0,
                chunk_count: 0,
            });
        }

        let chunk_count = jobs.len();
        let speed_clamped = speed.clamp(0.5, 2.0);

        // Single-chunk fast path: avoid thread-spawn and mpsc channel overhead on short utterances.
        if chunk_count == 1 {
            let (tokens, boundary) = jobs.into_iter().next().unwrap();
            if cancel.load(Ordering::Relaxed) {
                return Err(TtsError::SynthesisCancelled);
            }
            let inner_len = tokens.len().saturating_sub(2);
            let style = embedding.select_style(inner_len);

            let t0 = Instant::now();
            let samples = {
                let mut mguard = self.model_state.lock().unwrap();
                let loaded = mguard
                    .as_mut()
                    .ok_or_else(|| TtsError::ModelMissing("session dropped".into()))?;
                run_single_inference(
                    &mut loaded.session,
                    &loaded.token_input_name,
                    &loaded.style_input_name,
                    &loaded.speed_input_name,
                    &tokens,
                    &style,
                    speed_clamped,
                )?
            };
            let inference_ms = t0.elapsed().as_millis() as u64;

            let mut stitcher = GaplessStitcher::new();
            let mut total_pcm_bytes = 0usize;
            let mut ttfa_ms: Option<u64> = None;

            let pcm = stitcher.push_chunk(&samples, boundary, speed_clamped);
            if !pcm.is_empty() {
                ttfa_ms = Some(start_all.elapsed().as_millis() as u64);
                if !emit_pcm_frames(&pcm, &cancel, &mut on_pcm_chunk) {
                    return Err(TtsError::SynthesisCancelled);
                }
                total_pcm_bytes += pcm.len();
            }

            let tail = stitcher.finish();
            if !tail.is_empty() {
                if ttfa_ms.is_none() {
                    ttfa_ms = Some(start_all.elapsed().as_millis() as u64);
                }
                if !emit_pcm_frames(&tail, &cancel, &mut on_pcm_chunk) {
                    return Err(TtsError::SynthesisCancelled);
                }
                total_pcm_bytes += tail.len();
            }

            let total_samples = total_pcm_bytes / 2;
            let audio_duration_ms = ((total_samples as u64) * 1000) / (SAMPLE_RATE as u64);
            let rtf = if audio_duration_ms > 0 {
                inference_ms as f32 / audio_duration_ms as f32
            } else {
                0.0
            };

            return Ok(SynthesisStats {
                voice_id: spec.id.to_string(),
                ttfa_ms: ttfa_ms.unwrap_or(0),
                total_inference_ms: inference_ms,
                audio_duration_ms,
                rtf,
                chunk_count: 1,
            });
        }

        let (tx, rx) = mpsc::sync_channel::<Result<SynthesizedChunk>>(2);

        let model_state = self.model_state.clone();
        let cancel_prod = cancel.clone();
        let emb_prod = embedding.clone();

        let producer = thread::spawn(move || {
            for (tokens, boundary) in jobs {
                if cancel_prod.load(Ordering::Relaxed) {
                    let _ = tx.send(Err(TtsError::SynthesisCancelled));
                    return;
                }
                let inner_len = tokens.len().saturating_sub(2);
                let style = emb_prod.select_style(inner_len);

                let t0 = Instant::now();
                let chunk_res = {
                    let mut mguard = model_state.lock().unwrap();
                    let Some(loaded) = mguard.as_mut() else {
                        let _ = tx.send(Err(TtsError::ModelMissing("session dropped".into())));
                        return;
                    };
                    run_single_inference(
                        &mut loaded.session,
                        &loaded.token_input_name,
                        &loaded.style_input_name,
                        &loaded.speed_input_name,
                        &tokens,
                        &style,
                        speed_clamped,
                    )
                };
                let inference_ms = t0.elapsed().as_millis() as u64;

                match chunk_res {
                    Ok(samples) => {
                        if tx
                            .send(Ok(SynthesizedChunk {
                                samples,
                                boundary,
                                inference_ms,
                            }))
                            .is_err()
                        {
                            return;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        return;
                    }
                }
            }
        });

        let mut stitcher = GaplessStitcher::new();
        let mut ttfa_ms: Option<u64> = None;
        let mut total_inference_ms: u64 = 0;
        let mut total_pcm_bytes: usize = 0;
        let mut aborted = false;

        for msg in rx {
            if cancel.load(Ordering::Relaxed) {
                aborted = true;
                break;
            }
            let chunk = msg?;
            total_inference_ms += chunk.inference_ms;
            let pcm = stitcher.push_chunk(&chunk.samples, chunk.boundary, speed_clamped);
            if !pcm.is_empty() {
                if ttfa_ms.is_none() {
                    ttfa_ms = Some(start_all.elapsed().as_millis() as u64);
                }
                if !emit_pcm_frames(&pcm, &cancel, &mut on_pcm_chunk) {
                    aborted = true;
                    break;
                }
                total_pcm_bytes += pcm.len();
            }
        }

        if !aborted && !cancel.load(Ordering::Relaxed) {
            let tail = stitcher.finish();
            if !tail.is_empty() {
                if ttfa_ms.is_none() {
                    ttfa_ms = Some(start_all.elapsed().as_millis() as u64);
                }
                if !emit_pcm_frames(&tail, &cancel, &mut on_pcm_chunk) {
                    aborted = true;
                } else {
                    total_pcm_bytes += tail.len();
                }
            }
        }

        let _ = producer.join();

        if aborted || cancel.load(Ordering::Relaxed) {
            return Err(TtsError::SynthesisCancelled);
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
            chunk_count,
        })
    }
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

fn create_base_builder(
    env: &Environment,
    perf_threads: usize,
) -> Result<ort::session::builder::SessionBuilder> {
    Session::builder(env)
        .map_err(|e| TtsError::Onnx(format!("Session::builder failed: {e}")))?
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(|e| TtsError::Onnx(format!("with_optimization_level failed: {e}")))?
        .with_intra_threads(perf_threads)
        .map_err(|e| TtsError::Onnx(format!("with_intra_threads failed: {e}")))?
        .with_inter_threads(1)
        .map_err(|e| TtsError::Onnx(format!("with_inter_threads failed: {e}")))
}

fn build_mobile_session(
    env: &Environment,
    model_path: &Path,
    perf_threads: usize,
    is_quantized: bool,
) -> Result<Session> {
    let mut builder = if is_quantized {
        // Dynamic INT8/Q8 Kokoro graphs run faster on ORT's native ARM64 NEON/KleidiAI CPU EP
        // without XNNPACK graph-partitioning and cross-EP copy overhead.
        create_base_builder(env, perf_threads)?
    } else {
        let threads = NonZeroUsize::new(perf_threads.max(1)).unwrap();
        let xnnpack = ort::ep::XNNPACK::default()
            .with_intra_op_num_threads(threads)
            .build();
        match create_base_builder(env, perf_threads)?.with_execution_providers([xnnpack]) {
            Ok(b) => b,
            Err(e) => {
                log::warn!("XNNPACK EP unavailable, falling back to default CPU EP: {e}");
                create_base_builder(env, perf_threads)?
            }
        }
    };

    builder
        .commit_from_file(model_path)
        .map_err(|e| TtsError::Onnx(format!("failed to load {}: {e}", model_path.display())))
}

fn detect_input_names(session: &Session) -> (String, String, String) {
    let mut token_name = "input_ids".to_string();
    let mut style_name = "style".to_string();
    let mut speed_name = "speed".to_string();

    for input in session.inputs() {
        let n = input.name();
        if n == "tokens" || n == "input_ids" {
            token_name = n.to_string();
        } else if n == "style" || n == "ref_s" {
            style_name = n.to_string();
        } else if n == "speed" {
            speed_name = n.to_string();
        }
    }
    (token_name, style_name, speed_name)
}

fn run_single_inference(
    session: &mut Session,
    token_input_name: &str,
    style_input_name: &str,
    speed_input_name: &str,
    tokens: &[i64],
    style: &[f32; STYLE_DIM],
    speed: f32,
) -> Result<Vec<f32>> {
    let input_ids_val = Tensor::from_array(([1usize, tokens.len()], tokens.to_vec()))
        .map_err(|e| TtsError::Onnx(format!("Tensor::from_array(input_ids): {e}")))?;
    let style_val = Tensor::from_array(([1usize, STYLE_DIM], style.to_vec()))
        .map_err(|e| TtsError::Onnx(format!("Tensor::from_array(style): {e}")))?;
    let speed_val = Tensor::from_array(([1usize], vec![speed]))
        .map_err(|e| TtsError::Onnx(format!("Tensor::from_array(speed): {e}")))?;

    let inputs = ort::inputs![
        token_input_name => input_ids_val,
        style_input_name => style_val,
        speed_input_name => speed_val,
    ];

    let outputs = session
        .run(inputs)
        .map_err(|e| TtsError::Onnx(format!("session.run failed: {e}")))?;

    let (_shape, audio_slice) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| TtsError::Onnx(format!("extract audio tensor failed: {e}")))?;

    Ok(audio_slice.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_pcm_frames_stops_immediately_when_cancelled() {
        let pcm = vec![1u8; PCM_STREAM_FRAME_BYTES * 4];
        let cancel = AtomicBool::new(false);
        let mut emitted_frames = 0usize;

        let ok = emit_pcm_frames(&pcm, &cancel, &mut |_frame| {
            emitted_frames += 1;
            if emitted_frames == 2 {
                cancel.store(true, Ordering::Relaxed);
            }
            true
        });

        assert!(!ok);
        assert_eq!(emitted_frames, 2);
    }

    #[test]
    fn emit_pcm_frames_stops_when_sink_returns_false() {
        let pcm = vec![2u8; PCM_STREAM_FRAME_BYTES * 3];
        let cancel = AtomicBool::new(false);
        let mut emitted = 0usize;

        let ok = emit_pcm_frames(&pcm, &cancel, &mut |_| {
            emitted += 1;
            false
        });

        assert!(!ok);
        assert_eq!(emitted, 1);
    }
}
