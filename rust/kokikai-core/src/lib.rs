pub mod audio;
pub mod catalog;
pub mod custom_mappings;
pub mod downloader;
pub mod engines;
pub mod error;
pub mod multi_voice;
pub mod normalizer;
pub mod number_normalizer;
pub mod phonemizer;
pub mod storage;
pub use tts_normalizer;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::audio::SAMPLE_RATE;
use crate::catalog::{find_voice, EngineKind, ModelPackId, ModelPrecision};
use crate::custom_mappings::{apply_custom_mappings, CustomMapping};
use crate::downloader::{DownloadManager, DownloadProgress};
use crate::engines::{KokoroEngine, OrtEnvHolder, PocketTtsEngine, SynthesisStats};
use crate::error::{Result, TtsError};
use crate::multi_voice::{split_by_triggers, MultiVoiceConfigView, VoiceSegment};
use crate::phonemizer::{EspeakNgPhonemizer, FallbackPhonemizer, Phonemizer};
use crate::storage::{CatalogStatusView, InstalledVoiceInfo, LanguageDataStatus, StorageManager};

/// High-level facade owning storage, download manager, phonemizer, and both inference engines
/// (Kokoro-82M and Kyutai Pocket TTS).
pub struct TtsRuntime {
    storage: StorageManager,
    downloader: DownloadManager,
    kokoro_engine: KokoroEngine,
    pocket_engine: PocketTtsEngine,
    phonemizer: Box<dyn Phonemizer>,
    phonemizer_warning: Option<String>,
    tokio_rt: tokio::runtime::Runtime,
    active_synthesis_cancel: Mutex<Option<Arc<AtomicBool>>>,
    /// Carries the active Multi-Voice speaker across consecutive `synthesize_stream` calls
    /// (e.g. sentence-by-sentence readers where `[` is in sentence 1 and `]` in sentence 2).
    active_multi_voice_state: Mutex<Option<(ModelPackId, String)>>,
}

impl TtsRuntime {
    pub fn init(
        files_dir: impl AsRef<Path>,
        ort_dylib_path: impl AsRef<Path>,
        espeak_lib_path: impl AsRef<Path>,
        espeak_data_dir: impl AsRef<Path>,
    ) -> Result<Self> {
        let data_dir = files_dir.as_ref().join("kokikai");
        let legacy_dir = files_dir.as_ref().join("kokoro");
        if !data_dir.exists() && legacy_dir.exists() {
            if let Err(e) = std::fs::rename(&legacy_dir, &data_dir) {
                log::warn!("Failed to migrate legacy data dir: {e}");
            }
        }
        let storage = StorageManager::open(&data_dir)?;
        let downloader = DownloadManager::new()?;
        let env_holder = Arc::new(OrtEnvHolder::new(ort_dylib_path));
        let kokoro_engine = KokoroEngine::new(env_holder.clone());
        let pocket_engine = PocketTtsEngine::new(env_holder);
        let (phonemizer, phonemizer_warning): (Box<dyn Phonemizer>, Option<String>) =
            match EspeakNgPhonemizer::load(espeak_lib_path.as_ref(), espeak_data_dir.as_ref()) {
                Ok(p) => (Box::new(p), None),
                Err(e) => {
                    let msg = format!("espeak-ng load failed ({e}); using fallback phonemizer");
                    log::error!("{msg}");
                    (Box::new(FallbackPhonemizer), Some(msg))
                }
            };
        let tokio_rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?;

        Ok(Self {
            storage,
            downloader,
            kokoro_engine,
            pocket_engine,
            phonemizer,
            phonemizer_warning,
            tokio_rt,
            active_synthesis_cancel: Mutex::new(None),
            active_multi_voice_state: Mutex::new(None),
        })
    }

    pub fn phonemizer_warning(&self) -> Option<&str> {
        self.phonemizer_warning.as_deref()
    }

    pub fn load_lexicon_json(&self, json: &str) -> Result<usize> {
        self.pocket_engine.load_lexicon_json(json)
    }

    pub fn catalog_status(&self) -> CatalogStatusView {
        self.storage.catalog_status_view()
    }

    pub fn installed_voices(&self) -> Vec<InstalledVoiceInfo> {
        self.storage.installed_voices_info()
    }

    pub fn language_data_status(&self) -> LanguageDataStatus {
        self.storage.language_data_status()
    }

    pub fn is_language_available(&self, lang: &str, country: &str, variant: &str) -> i32 {
        self.storage.is_language_available(lang, country, variant)
    }

    pub fn load_language(&self, lang: &str, country: &str, variant: &str) -> i32 {
        let avail = self.storage.is_language_available(lang, country, variant);
        if avail >= 0 {
            if let Some(voice) = self.storage.resolve_voice_for_request(variant, lang, country) {
                let _ = self.load_voice(voice.id);
            }
        }
        avail
    }

    pub fn load_voice(&self, voice_id: &str) -> Result<()> {
        let spec =
            find_voice(voice_id).ok_or_else(|| TtsError::UnknownVoice(voice_id.to_string()))?;
        match spec.engine {
            EngineKind::Kokoro => {
                self.pocket_engine.unload();
                self.kokoro_engine.load_voice(&self.storage, voice_id)
            }
            EngineKind::PocketTts => {
                self.kokoro_engine.unload();
                self.pocket_engine.load_voice(&self.storage, voice_id)
            }
        }
    }

    pub fn download_voice<F>(
        &self,
        voice_id: &str,
        precision: Option<ModelPrecision>,
        on_progress: F,
    ) -> Result<()>
    where
        F: FnMut(DownloadProgress) + Send,
    {
        self.tokio_rt.block_on(self.downloader.download_voice(
            &self.storage,
            voice_id,
            precision,
            on_progress,
        ))
    }

    pub fn cancel_download(&self, voice_id: &str) {
        self.downloader.cancel_download(voice_id);
    }

    pub fn delete_voice(&self, voice_id: &str) -> Result<bool> {
        self.storage.delete_voice(voice_id)
    }

    pub fn set_default_voice(&self, locale: &str, voice_id: &str) -> Result<bool> {
        self.storage.set_default_voice(locale, voice_id)
    }

    pub fn set_preferred_precision(&self, precision: ModelPrecision) -> Result<()> {
        self.storage.set_preferred_precision(precision)
    }

    pub fn custom_mappings(&self) -> HashMap<String, Vec<CustomMapping>> {
        self.storage.custom_mappings()
    }

    pub fn set_custom_mappings_for_lang(
        &self,
        lang_code: &str,
        mappings: Vec<CustomMapping>,
    ) -> Result<()> {
        self.storage.set_custom_mappings_for_lang(lang_code, mappings)
    }

    pub fn multi_voice_config(&self) -> MultiVoiceConfigView {
        self.storage.multi_voice_config_view()
    }

    pub fn set_multi_voice_enabled(&self, engine: &str, enabled: bool) -> Result<()> {
        if !enabled {
            *self.active_multi_voice_state.lock().unwrap() = None;
        }
        self.storage.set_multi_voice_enabled(engine, enabled)
    }

    pub fn set_multi_voice_sequences_for_voice(
        &self,
        voice_id: &str,
        sequences: Vec<String>,
    ) -> std::result::Result<(), String> {
        self.storage
            .set_multi_voice_sequences_for_voice(voice_id, sequences)
    }

    pub fn clear_orphan_multi_voice_sequences(&self) -> Result<usize> {
        self.storage.clear_orphan_multi_voice_sequences()
    }

    pub fn synthesize_stream<F>(
        &self,
        text: &str,
        voice_id: &str,
        lang: &str,
        country: &str,
        speed: f32,
        mut on_pcm_chunk: F,
    ) -> Result<SynthesisStats>
    where
        F: FnMut(&[u8]) -> bool,
    {
        let spec = self
            .storage
            .resolve_voice_for_request(voice_id, lang, country)
            .ok_or_else(|| TtsError::VoiceNotInstalled(voice_id.to_string()))?;

        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut guard = self.active_synthesis_cancel.lock().unwrap();
            if let Some(prev) = guard.replace(cancel.clone()) {
                prev.store(true, Ordering::Relaxed);
            }
        }

        // 1. Multi-Voice segmentation happens BEFORE custom mappings so custom mappings
        //    never trigger voice switches and trigger sequences remain available for mappings.
        let segments: Vec<VoiceSegment> = if self.storage.is_multi_voice_enabled(spec.engine.as_str()) {
            let triggers = self
                .storage
                .active_multi_voice_triggers_for_pack(spec.model_pack);
            let mut active_opt = {
                let mut mv_guard = self.active_multi_voice_state.lock().unwrap();
                match mv_guard.as_ref() {
                    Some((pack, vid))
                        if *pack == spec.model_pack && self.storage.is_voice_ready(vid) =>
                    {
                        Some(vid.clone())
                    }
                    _ => {
                        *mv_guard = None;
                        None
                    }
                }
            };
            let segs = split_by_triggers(text, spec.id, &triggers, &mut active_opt);
            {
                let mut mv_guard = self.active_multi_voice_state.lock().unwrap();
                *mv_guard = active_opt.map(|vid| (spec.model_pack, vid));
            }
            segs
        } else {
            *self.active_multi_voice_state.lock().unwrap() = None;
            vec![VoiceSegment {
                voice_id: spec.id.to_string(),
                text: text.to_string(),
            }]
        };

        let mappings = self.storage.custom_mappings();

        match spec.engine {
            EngineKind::Kokoro => self.pocket_engine.unload(),
            EngineKind::PocketTts => self.kokoro_engine.unload(),
        }

        let mut combined_ttfa: Option<u64> = None;
        let mut total_inference_ms: u64 = 0;
        let mut total_audio_ms: u64 = 0;
        let mut total_chunks: usize = 0;
        let mut last_voice_id = spec.id.to_string();
        let mut emitted_any_segment = false;

        let res: Result<SynthesisStats> = (|| {
            for seg in segments {
                if cancel.load(Ordering::Relaxed) {
                    return Err(TtsError::SynthesisCancelled);
                }
                let seg_spec = find_voice(&seg.voice_id)
                    .filter(|s| s.model_pack == spec.model_pack && self.storage.is_voice_ready(s.id))
                    .unwrap_or(spec);

                let effective_text = apply_custom_mappings(&seg.text, seg_spec.iso3_lang, &mappings);
                if effective_text.trim().is_empty() {
                    continue;
                }

                // Short natural pause (~80 ms scaled by speed) between voice-switch segments
                if emitted_any_segment {
                    let pause_ms = (80.0 / speed.clamp(0.5, 2.0)).clamp(30.0, 140.0);
                    let pause_samples = ((pause_ms / 1000.0) * SAMPLE_RATE as f32) as usize;
                    if pause_samples > 0 {
                        let silence = vec![0u8; pause_samples * 2];
                        if !on_pcm_chunk(&silence) {
                            return Err(TtsError::SynthesisCancelled);
                        }
                        total_audio_ms += pause_ms as u64;
                    }
                }

                let stats = match seg_spec.engine {
                    EngineKind::Kokoro => self.kokoro_engine.synthesize_streaming(
                        &self.storage,
                        self.phonemizer.as_ref(),
                        &effective_text,
                        seg_spec.id,
                        lang,
                        country,
                        speed,
                        cancel.clone(),
                        &mut on_pcm_chunk,
                    )?,
                    EngineKind::PocketTts => self.pocket_engine.synthesize_streaming(
                        &self.storage,
                        &effective_text,
                        seg_spec.id,
                        lang,
                        country,
                        speed,
                        cancel.clone(),
                        &mut on_pcm_chunk,
                    )?,
                };

                if stats.chunk_count > 0 || stats.audio_duration_ms > 0 {
                    emitted_any_segment = true;
                }
                if combined_ttfa.is_none() && stats.ttfa_ms > 0 {
                    combined_ttfa = Some(stats.ttfa_ms);
                }
                total_inference_ms += stats.total_inference_ms;
                total_audio_ms += stats.audio_duration_ms;
                total_chunks += stats.chunk_count;
                last_voice_id = stats.voice_id;
            }

            let rtf = if total_audio_ms > 0 {
                total_inference_ms as f32 / total_audio_ms as f32
            } else {
                0.0
            };
            Ok(SynthesisStats {
                voice_id: last_voice_id,
                ttfa_ms: combined_ttfa.unwrap_or(0),
                total_inference_ms,
                audio_duration_ms: total_audio_ms,
                rtf,
                chunk_count: total_chunks,
            })
        })();

        *self.active_synthesis_cancel.lock().unwrap() = None;
        res
    }

    pub fn stop_synthesis(&self) {
        if let Some(flag) = self.active_synthesis_cancel.lock().unwrap().as_ref() {
            flag.store(true, Ordering::Relaxed);
        }
        *self.active_multi_voice_state.lock().unwrap() = None;
    }

    pub fn voice_exists(voice_id: &str) -> bool {
        find_voice(voice_id).is_some()
    }
}
