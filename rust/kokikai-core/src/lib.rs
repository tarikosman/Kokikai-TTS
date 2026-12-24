pub mod audio;
pub mod catalog;
pub mod custom_mappings;
pub mod downloader;
pub mod engines;
pub mod error;
pub mod normalizer;
pub mod number_normalizer;
pub mod phonemizer;
pub mod storage;
pub use tts_normalizer;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::catalog::{find_voice, EngineKind, ModelPrecision};
use crate::custom_mappings::{apply_custom_mappings, CustomMapping};
use crate::downloader::{DownloadManager, DownloadProgress};
use crate::engines::{KokoroEngine, OrtEnvHolder, PocketTtsEngine, SynthesisStats};
use crate::error::{Result, TtsError};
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

    pub fn synthesize_stream<F>(
        &self,
        text: &str,
        voice_id: &str,
        lang: &str,
        country: &str,
        speed: f32,
        on_pcm_chunk: F,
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

        let mappings = self.storage.custom_mappings();
        let effective_text = apply_custom_mappings(text, spec.iso3_lang, &mappings);

        let res = match spec.engine {
            EngineKind::Kokoro => {
                self.pocket_engine.unload();
                self.kokoro_engine.synthesize_streaming(
                    &self.storage,
                    self.phonemizer.as_ref(),
                    &effective_text,
                    spec.id,
                    lang,
                    country,
                    speed,
                    cancel,
                    on_pcm_chunk,
                )
            }
            EngineKind::PocketTts => {
                self.kokoro_engine.unload();
                self.pocket_engine.synthesize_streaming(
                    &self.storage,
                    &effective_text,
                    spec.id,
                    lang,
                    country,
                    speed,
                    cancel,
                    on_pcm_chunk,
                )
            }
        };

        *self.active_synthesis_cancel.lock().unwrap() = None;
        res
    }

    pub fn stop_synthesis(&self) {
        if let Some(flag) = self.active_synthesis_cancel.lock().unwrap().as_ref() {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn voice_exists(voice_id: &str) -> bool {
        find_voice(voice_id).is_some()
    }
}
