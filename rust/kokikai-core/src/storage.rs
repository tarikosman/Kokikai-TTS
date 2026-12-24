use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use crate::catalog::{
    all_android_locales, find_voice, find_voice_by_id_or_variant, is_locale_supported,
    normalize_country, normalize_lang, ModelPackId, ModelPrecision, VoiceSpec, LANG_AVAILABLE,
    LANG_COUNTRY_AVAILABLE, LANG_COUNTRY_VAR_AVAILABLE, LANG_MISSING_DATA, LANG_NOT_SUPPORTED,
    VOICE_CATALOG,
};
use crate::custom_mappings::{normalize_mapping_lang, CustomMapping};
use crate::error::Result;
use crate::multi_voice::{MultiVoiceConfigView, MultiVoiceTrigger};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledModelRecord {
    pub pack_id: ModelPackId,
    pub precision: ModelPrecision,
    pub filename: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledVoiceRecord {
    pub voice_id: String,
    pub filename: String,
    pub size_bytes: u64,
    pub installed_at_epoch_s: u64,
}

pub const POCKET_VOICE_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersistedState {
    #[serde(default)]
    pub preferred_precision: ModelPrecision,
    #[serde(default)]
    pub pocket_voice_schema: u32,
    #[serde(default)]
    pub installed_models: HashMap<String, InstalledModelRecord>,
    #[serde(default)]
    pub installed_voices: HashMap<String, InstalledVoiceRecord>,
    /// Key: Android locale tag e.g. `"deu-DEU"` or `"eng-USA"` -> `voice_id`.
    #[serde(default)]
    pub default_voices: HashMap<String, String>,
    /// Key: canonical ISO-639-1 language code (e.g. `"en"`, `"de"`) -> user pronunciation mappings.
    #[serde(default)]
    pub custom_mappings: HashMap<String, Vec<CustomMapping>>,
    /// Key: engine id (`"pocket_tts"` | `"kokoro"`) -> whether Multi-Voice switching is enabled.
    #[serde(default)]
    pub multi_voice_enabled: HashMap<String, bool>,
    /// Key: `voice_id` (e.g. `"pk_en_charles"`) -> activation sequences configured for that voice.
    #[serde(default)]
    pub multi_voice_sequences: HashMap<String, Vec<String>>,
}

/// View model serialized to JSON for the Kotlin UI & Android TTS settings.
#[derive(Debug, Clone, Serialize)]
pub struct CatalogStatusView {
    pub preferred_precision: ModelPrecision,
    pub total_disk_bytes: u64,
    pub voices: Vec<VoiceStatusView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VoiceStatusView {
    pub id: String,
    pub display_name: String,
    pub engine: String,
    pub language_code: String,
    pub language_label: String,
    pub android_locale: String,
    pub gender: String,
    pub model_pack: String,
    pub installed: bool,
    pub is_default_for_locale: bool,
    pub model_installed: bool,
    pub voice_size_bytes: u64,
    pub model_size_bytes: u64,
    pub installed_size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstalledVoiceInfo {
    pub id: String,
    pub display_name: String,
    pub engine: String,
    pub language_code: String,
    pub iso3_lang: String,
    pub iso3_country: String,
    pub variant: String,
    pub gender: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LanguageDataStatus {
    pub available_locales: Vec<String>,
    pub unavailable_locales: Vec<String>,
}

pub struct StorageManager {
    base_dir: PathBuf,
    models_dir: PathBuf,
    voices_dir: PathBuf,
    state_path: PathBuf,
    state: Arc<RwLock<PersistedState>>,
}

impl StorageManager {
    pub fn open(base_dir: impl AsRef<Path>) -> Result<Self> {
        let base_dir = base_dir.as_ref().to_path_buf();
        let models_dir = base_dir.join("models");
        let voices_dir = base_dir.join("voices");
        let state_path = base_dir.join("state.json");

        fs::create_dir_all(&models_dir)?;
        fs::create_dir_all(&voices_dir)?;

        let mut state = if state_path.exists() {
            match fs::read_to_string(&state_path) {
                Ok(raw) => serde_json::from_str::<PersistedState>(&raw).unwrap_or_default(),
                Err(_) => PersistedState::default(),
            }
        } else {
            PersistedState::default()
        };

        // Remove installed voices that are no longer in VOICE_CATALOG (e.g., cross-lingual IDs)
        let obsolete_voice_ids: Vec<String> = state
            .installed_voices
            .keys()
            .filter(|vid| find_voice(vid).is_none())
            .cloned()
            .collect();
        for vid in obsolete_voice_ids {
            if let Some(rec) = state.installed_voices.remove(&vid) {
                let path = voices_dir.join(&rec.filename);
                if path.exists() {
                    let _ = fs::remove_file(path);
                }
            }
        }

        // One-time migration for non-English Pocket TTS voice states downloaded before revision pinning
        if state.pocket_voice_schema < POCKET_VOICE_SCHEMA_VERSION {
            let stale_non_english_pocket: Vec<String> = state
                .installed_voices
                .keys()
                .filter(|vid| {
                    find_voice(vid).is_some_and(|spec| {
                        matches!(
                            spec.model_pack,
                            ModelPackId::PocketDe
                                | ModelPackId::PocketFr
                                | ModelPackId::PocketEs
                                | ModelPackId::PocketIt
                                | ModelPackId::PocketPt
                        )
                    })
                })
                .cloned()
                .collect();
            for vid in stale_non_english_pocket {
                if let Some(rec) = state.installed_voices.remove(&vid) {
                    let path = voices_dir.join(&rec.filename);
                    if path.exists() {
                        let _ = fs::remove_file(path);
                    }
                }
            }
            state.pocket_voice_schema = POCKET_VOICE_SCHEMA_VERSION;
        }

        // Reconcile state against actual files / bundle directories on disk
        state
            .installed_models
            .retain(|_, rec| is_model_record_valid(&models_dir, rec));
        state.installed_voices.retain(|_, rec| voices_dir.join(&rec.filename).exists());
        state.default_voices.retain(|_, vid| state.installed_voices.contains_key(vid));

        let mgr = Self {
            base_dir,
            models_dir,
            voices_dir,
            state_path,
            state: Arc::new(RwLock::new(state)),
        };
        mgr.persist()?;
        Ok(mgr)
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }

    pub fn voices_dir(&self) -> &Path {
        &self.voices_dir
    }

    pub fn model_key(pack_id: ModelPackId, precision: ModelPrecision) -> String {
        if pack_id.supports_precision() {
            format!("{}:{}", pack_id.as_str(), precision.as_str())
        } else {
            pack_id.as_str().to_string()
        }
    }

    pub fn preferred_precision(&self) -> ModelPrecision {
        self.state.read().unwrap().preferred_precision
    }

    pub fn set_preferred_precision(&self, precision: ModelPrecision) -> Result<()> {
        {
            let mut guard = self.state.write().unwrap();
            guard.preferred_precision = precision;
        }
        self.persist()
    }

    pub fn custom_mappings(&self) -> HashMap<String, Vec<CustomMapping>> {
        self.state.read().unwrap().custom_mappings.clone()
    }

    pub fn set_custom_mappings_for_lang(
        &self,
        lang_code: &str,
        mappings: Vec<CustomMapping>,
    ) -> Result<()> {
        let key = normalize_mapping_lang(lang_code);
        if key.is_empty() {
            return Ok(());
        }
        let cleaned: Vec<CustomMapping> = mappings
            .into_iter()
            .filter(|m| !m.source.is_empty())
            .collect();
        {
            let mut guard = self.state.write().unwrap();
            if cleaned.is_empty() {
                guard.custom_mappings.remove(&key);
            } else {
                guard.custom_mappings.insert(key, cleaned);
            }
        }
        self.persist()
    }

    pub fn is_multi_voice_enabled(&self, engine: &str) -> bool {
        let key = engine.trim().to_ascii_lowercase();
        self.state
            .read()
            .unwrap()
            .multi_voice_enabled
            .get(&key)
            .copied()
            .unwrap_or(false)
    }

    pub fn set_multi_voice_enabled(&self, engine: &str, enabled: bool) -> Result<()> {
        let key = engine.trim().to_ascii_lowercase();
        if key.is_empty() {
            return Ok(());
        }
        {
            let mut guard = self.state.write().unwrap();
            guard.multi_voice_enabled.insert(key, enabled);
        }
        self.persist()
    }

    pub fn multi_voice_config_view(&self) -> MultiVoiceConfigView {
        let guard = self.state.read().unwrap();
        let mut orphans: Vec<String> = guard
            .multi_voice_sequences
            .iter()
            .filter(|(vid, seqs)| !seqs.is_empty() && !guard.installed_voices.contains_key(*vid))
            .map(|(vid, _)| vid.clone())
            .collect();
        orphans.sort();
        MultiVoiceConfigView {
            enabled: guard.multi_voice_enabled.clone(),
            sequences: guard.multi_voice_sequences.clone(),
            orphans,
        }
    }

    /// Returns all active Multi-Voice triggers for installed voices belonging to `model_pack`.
    /// Triggers belonging to uninstalled/orphan voices or other model packs are ignored.
    pub fn active_multi_voice_triggers_for_pack(
        &self,
        model_pack: ModelPackId,
    ) -> Vec<MultiVoiceTrigger> {
        let guard = self.state.read().unwrap();
        let mut triggers = Vec::new();
        for (voice_id, seqs) in &guard.multi_voice_sequences {
            if !guard.installed_voices.contains_key(voice_id) {
                continue;
            }
            let Some(spec) = find_voice(voice_id) else {
                continue;
            };
            if spec.model_pack != model_pack {
                continue;
            }
            for seq in seqs {
                if !seq.is_empty() {
                    triggers.push(MultiVoiceTrigger {
                        voice_id: voice_id.clone(),
                        sequence: seq.clone(),
                    });
                }
            }
        }
        triggers
    }

    /// Persists activation sequences for `voice_id`.
    /// Rejects duplicate sequences that are already assigned to another voice in the same `ModelPackId`.
    pub fn set_multi_voice_sequences_for_voice(
        &self,
        voice_id: &str,
        sequences: Vec<String>,
    ) -> std::result::Result<(), String> {
        let Some(target_spec) = find_voice(voice_id) else {
            return Err(format!("Unbekannte Stimme: {voice_id}"));
        };

        let mut cleaned: Vec<String> = Vec::new();
        for seq in sequences {
            if seq.is_empty() {
                continue;
            }
            if !cleaned.contains(&seq) {
                cleaned.push(seq);
            }
        }

        {
            let mut guard = self.state.write().unwrap();
            // Conflict check against other installed voices sharing the same model_pack
            for (other_vid, other_seqs) in &guard.multi_voice_sequences {
                if other_vid == voice_id {
                    continue;
                }
                let Some(other_spec) = find_voice(other_vid) else {
                    continue;
                };
                if other_spec.model_pack != target_spec.model_pack {
                    continue;
                }
                if !guard.installed_voices.contains_key(other_vid) {
                    continue;
                }
                for seq in &cleaned {
                    if other_seqs.contains(seq) {
                        return Err(format!(
                            "Sequenz '{}' wird bereits von '{}' verwendet.",
                            seq, other_spec.display_name
                        ));
                    }
                }
            }

            if cleaned.is_empty() {
                guard.multi_voice_sequences.remove(voice_id);
            } else {
                guard
                    .multi_voice_sequences
                    .insert(voice_id.to_string(), cleaned);
                // Automatically enable Multi-Voice for this voice's engine to avoid user errors
                guard
                    .multi_voice_enabled
                    .insert(target_spec.engine.as_str().to_string(), true);
            }
        }

        self.persist().map_err(|e| e.to_string())
    }

    pub fn clear_orphan_multi_voice_sequences(&self) -> Result<usize> {
        let removed_count = {
            let mut guard = self.state.write().unwrap();
            let orphans: Vec<String> = guard
                .multi_voice_sequences
                .keys()
                .filter(|vid| !guard.installed_voices.contains_key(*vid))
                .cloned()
                .collect();
            let count = orphans.len();
            for vid in orphans {
                guard.multi_voice_sequences.remove(&vid);
            }
            count
        };
        if removed_count > 0 {
            self.persist()?;
        }
        Ok(removed_count)
    }

    pub fn effective_precision_for(&self, pack: ModelPackId, requested: Option<ModelPrecision>) -> ModelPrecision {
        if pack.supports_precision() {
            requested.unwrap_or_else(|| self.preferred_precision())
        } else {
            ModelPrecision::Fp16
        }
    }

    pub fn model_file_path(&self, pack: ModelPackId, precision: ModelPrecision) -> Option<PathBuf> {
        let guard = self.state.read().unwrap();
        let key = Self::model_key(pack, precision);
        guard
            .installed_models
            .get(&key)
            .filter(|rec| is_model_record_valid(&self.models_dir, rec))
            .map(|rec| self.models_dir.join(&rec.filename))
    }

    /// Find any installed precision for `pack` (preferring `preferred` if installed).
    pub fn resolve_installed_model(
        &self,
        pack: ModelPackId,
        preferred: ModelPrecision,
    ) -> Option<(ModelPrecision, PathBuf)> {
        let guard = self.state.read().unwrap();
        if pack.supports_precision() {
            let pref_key = Self::model_key(pack, preferred);
            if let Some(rec) = guard.installed_models.get(&pref_key) {
                if is_model_record_valid(&self.models_dir, rec) {
                    return Some((rec.precision, self.models_dir.join(&rec.filename)));
                }
            }
            for prec in [ModelPrecision::Q8, ModelPrecision::Fp16] {
                let key = Self::model_key(pack, prec);
                if let Some(rec) = guard.installed_models.get(&key) {
                    if is_model_record_valid(&self.models_dir, rec) {
                        return Some((rec.precision, self.models_dir.join(&rec.filename)));
                    }
                }
            }
            None
        } else {
            let key = Self::model_key(pack, ModelPrecision::Fp16);
            guard.installed_models.get(&key).and_then(|rec| {
                is_model_record_valid(&self.models_dir, rec)
                    .then(|| (rec.precision, self.models_dir.join(&rec.filename)))
            })
        }
    }

    pub fn voice_file_path(&self, voice_id: &str) -> Option<PathBuf> {
        let guard = self.state.read().unwrap();
        guard
            .installed_voices
            .get(voice_id)
            .map(|rec| self.voices_dir.join(&rec.filename))
            .filter(|p| p.exists())
    }

    pub fn record_model_installed(
        &self,
        pack: ModelPackId,
        precision: ModelPrecision,
        filename: String,
        size_bytes: u64,
    ) -> Result<()> {
        {
            let mut guard = self.state.write().unwrap();
            let key = Self::model_key(pack, precision);
            guard.installed_models.insert(
                key,
                InstalledModelRecord {
                    pack_id: pack,
                    precision,
                    filename,
                    size_bytes,
                },
            );
        }
        self.persist()
    }

    pub fn record_voice_installed(
        &self,
        voice: &VoiceSpec,
        size_bytes: u64,
        epoch_s: u64,
    ) -> Result<()> {
        {
            let mut guard = self.state.write().unwrap();
            guard.installed_voices.insert(
                voice.id.to_string(),
                InstalledVoiceRecord {
                    voice_id: voice.id.to_string(),
                    filename: voice.voice_filename.to_string(),
                    size_bytes,
                    installed_at_epoch_s: epoch_s,
                },
            );
            let locale_tag = voice.android_locale_tag();
            guard
                .default_voices
                .entry(locale_tag)
                .or_insert_with(|| voice.id.to_string());
        }
        self.persist()
    }

    pub fn set_default_voice(&self, locale_or_voice_id: &str, voice_id: &str) -> Result<bool> {
        let Some(spec) = find_voice(voice_id) else {
            return Ok(false);
        };
        let mut updated = false;
        {
            let mut guard = self.state.write().unwrap();
            if guard.installed_voices.contains_key(voice_id) {
                let key = if locale_or_voice_id.is_empty() {
                    spec.android_locale_tag()
                } else {
                    locale_or_voice_id.to_string()
                };
                guard.default_voices.insert(key, voice_id.to_string());
                updated = true;
            }
        }
        if updated {
            self.persist()?;
        }
        Ok(updated)
    }

    pub fn delete_voice(&self, voice_id: &str) -> Result<bool> {
        let mut removed = false;
        {
            let mut guard = self.state.write().unwrap();
            if let Some(rec) = guard.installed_voices.remove(voice_id) {
                let path = self.voices_dir.join(&rec.filename);
                if path.exists() {
                    let _ = fs::remove_file(path);
                }
                removed = true;
            }

            // Always remove Multi-Voice activation sequences when deleting a voice
            if guard.multi_voice_sequences.remove(voice_id).is_some() {
                removed = true;
            }

            // Reassign default voice for any locale that pointed to the deleted voice
            let stale_locales: Vec<String> = guard
                .default_voices
                .iter()
                .filter(|(_, vid)| vid.as_str() == voice_id)
                .map(|(loc, _)| loc.clone())
                .collect();
            for loc in stale_locales {
                guard.default_voices.remove(&loc);
                if let Some(replacement) = VOICE_CATALOG.iter().find(|v| {
                    v.android_locale_tag() == loc && guard.installed_voices.contains_key(v.id)
                }) {
                    guard
                        .default_voices
                        .insert(loc, replacement.id.to_string());
                }
            }

            // Garbage-collect model packs that are no longer referenced by any installed voice
            let referenced_packs: HashSet<ModelPackId> = guard
                .installed_voices
                .keys()
                .filter_map(|vid| find_voice(vid).map(|s| s.model_pack))
                .collect();

            let orphaned_keys: Vec<String> = guard
                .installed_models
                .iter()
                .filter(|(_, m)| !referenced_packs.contains(&m.pack_id))
                .map(|(k, _)| k.clone())
                .collect();

            for key in orphaned_keys {
                if let Some(m) = guard.installed_models.remove(&key) {
                    let path = self.models_dir.join(&m.filename);
                    if path.is_dir() {
                        let _ = fs::remove_dir_all(path);
                    } else if path.exists() {
                        let _ = fs::remove_file(path);
                    }
                }
            }
        }
        if removed {
            self.persist()?;
        }
        Ok(removed)
    }

    pub fn is_voice_ready(&self, voice_id: &str) -> bool {
        let Some(spec) = find_voice(voice_id) else {
            return false;
        };
        let pref = self.preferred_precision();
        self.voice_file_path(voice_id).is_some()
            && self.resolve_installed_model(spec.model_pack, pref).is_some()
    }

    /// Resolve which installed voice should speak a given `(voice_id_or_variant, lang, country)` request.
    pub fn resolve_voice_for_request(
        &self,
        requested_voice: &str,
        lang: &str,
        country: &str,
    ) -> Option<&'static VoiceSpec> {
        if !requested_voice.trim().is_empty() {
            if let Some(spec) = find_voice_by_id_or_variant(requested_voice, lang, country) {
                if self.is_voice_ready(spec.id) {
                    return Some(spec);
                }
            }
        }

        let norm_l = normalize_lang(lang);
        let norm_c = normalize_country(country);
        if norm_l.is_empty() {
            return None;
        }

        let guard = self.state.read().unwrap();
        if !norm_c.is_empty() {
            let locale_tag = format!("{norm_l}-{norm_c}");
            if let Some(default_id) = guard.default_voices.get(&locale_tag) {
                if let Some(spec) = find_voice(default_id) {
                    drop(guard);
                    if self.is_voice_ready(spec.id) {
                        return Some(spec);
                    }
                    return self.find_first_ready_voice(norm_l, norm_c);
                }
            }
        }
        drop(guard);
        self.find_first_ready_voice(norm_l, norm_c)
    }

    fn find_first_ready_voice(&self, norm_l: &str, norm_c: &str) -> Option<&'static VoiceSpec> {
        if !norm_c.is_empty() {
            if let Some(spec) = VOICE_CATALOG
                .iter()
                .find(|v| v.iso3_lang == norm_l && v.iso3_country == norm_c && self.is_voice_ready(v.id))
            {
                return Some(spec);
            }
        }
        VOICE_CATALOG
            .iter()
            .find(|v| v.iso3_lang == norm_l && self.is_voice_ready(v.id))
    }

    /// Compute Android `TextToSpeechService.onIsLanguageAvailable` result.
    pub fn is_language_available(&self, lang: &str, country: &str, variant: &str) -> i32 {
        let Some(support_level) = is_locale_supported(lang, country) else {
            return LANG_NOT_SUPPORTED;
        };
        let norm_l = normalize_lang(lang);
        let norm_c = normalize_country(country);
        let var_trimmed = variant.trim();

        if !var_trimmed.is_empty() {
            if let Some(spec) = find_voice_by_id_or_variant(var_trimmed, lang, country) {
                if spec.iso3_lang == norm_l && (norm_c.is_empty() || spec.iso3_country == norm_c) {
                    return if self.is_voice_ready(spec.id) {
                        LANG_COUNTRY_VAR_AVAILABLE
                    } else {
                        LANG_MISSING_DATA
                    };
                }
            }
        }

        let has_exact_installed = !norm_c.is_empty()
            && VOICE_CATALOG
                .iter()
                .any(|v| v.iso3_lang == norm_l && v.iso3_country == norm_c && self.is_voice_ready(v.id));
        if has_exact_installed {
            return LANG_COUNTRY_AVAILABLE;
        }

        let has_lang_installed = VOICE_CATALOG
            .iter()
            .any(|v| v.iso3_lang == norm_l && self.is_voice_ready(v.id));
        if has_lang_installed {
            let _ = support_level;
            return LANG_AVAILABLE;
        }

        LANG_MISSING_DATA
    }

    pub fn installed_voices_info(&self) -> Vec<InstalledVoiceInfo> {
        let guard = self.state.read().unwrap();
        let mut list = Vec::new();
        for v in VOICE_CATALOG {
            if guard.installed_voices.contains_key(v.id) {
                let locale_tag = v.android_locale_tag();
                let is_default = guard
                    .default_voices
                    .get(&locale_tag)
                    .map(|d| d == v.id)
                    .unwrap_or(false);
                list.push(InstalledVoiceInfo {
                    id: v.id.to_string(),
                    display_name: v.display_name.to_string(),
                    engine: v.engine.as_str().to_string(),
                    language_code: v.language_code.to_string(),
                    iso3_lang: v.iso3_lang.to_string(),
                    iso3_country: v.iso3_country.to_string(),
                    variant: v.android_variant(),
                    gender: match v.gender {
                        crate::catalog::Gender::Female => "female".to_string(),
                        crate::catalog::Gender::Male => "male".to_string(),
                    },
                    is_default,
                });
            }
        }
        list
    }

    pub fn language_data_status(&self) -> LanguageDataStatus {
        let mut available_locales = Vec::new();
        let mut unavailable_locales = Vec::new();
        for tag in all_android_locales() {
            let mut parts = tag.split('-');
            let l = parts.next().unwrap_or("");
            let c = parts.next().unwrap_or("");
            let ready_voices: Vec<&VoiceSpec> = VOICE_CATALOG
                .iter()
                .filter(|v| v.iso3_lang == l && v.iso3_country == c && self.is_voice_ready(v.id))
                .collect();
            if ready_voices.is_empty() {
                unavailable_locales.push(tag);
            } else {
                available_locales.push(tag);
                for v in ready_voices {
                    available_locales.push(v.android_voice_locale_tag());
                }
            }
        }
        LanguageDataStatus {
            available_locales,
            unavailable_locales,
        }
    }

    pub fn catalog_status_view(&self) -> CatalogStatusView {
        let guard = self.state.read().unwrap();
        let pref = guard.preferred_precision;

        let models_bytes: u64 = guard.installed_models.values().map(|m| m.size_bytes).sum();
        let voices_bytes: u64 = guard.installed_voices.values().map(|v| v.size_bytes).sum();

        let voices = VOICE_CATALOG
            .iter()
            .map(|v| {
                let installed_rec = guard.installed_voices.get(v.id);
                let eff_prec = if v.model_pack.supports_precision() {
                    pref
                } else {
                    ModelPrecision::Fp16
                };
                let model_key = Self::model_key(v.model_pack, eff_prec);
                let model_installed = guard.installed_models.contains_key(&model_key)
                    || (v.model_pack.supports_precision()
                        && (guard
                            .installed_models
                            .contains_key(&Self::model_key(v.model_pack, ModelPrecision::Q8))
                            || guard
                                .installed_models
                                .contains_key(&Self::model_key(v.model_pack, ModelPrecision::Fp16))));
                let locale_tag = v.android_locale_tag();
                let is_default = guard
                    .default_voices
                    .get(&locale_tag)
                    .map(|d| d == v.id)
                    .unwrap_or(false);

                VoiceStatusView {
                    id: v.id.to_string(),
                    display_name: v.display_name.to_string(),
                    engine: v.engine.as_str().to_string(),
                    language_code: v.language_code.to_string(),
                    language_label: v.language_label.to_string(),
                    android_locale: locale_tag,
                    gender: match v.gender {
                        crate::catalog::Gender::Female => "female".to_string(),
                        crate::catalog::Gender::Male => "male".to_string(),
                    },
                    model_pack: v.model_pack.display_name(eff_prec).to_string(),
                    installed: installed_rec.is_some() && model_installed,
                    is_default_for_locale: is_default,
                    model_installed,
                    voice_size_bytes: v.voice_size_bytes,
                    model_size_bytes: v.model_pack.approx_size_bytes(eff_prec),
                    installed_size_bytes: installed_rec.map(|r| r.size_bytes).unwrap_or(0),
                }
            })
            .collect();

        CatalogStatusView {
            preferred_precision: pref,
            total_disk_bytes: models_bytes + voices_bytes,
            voices,
        }
    }

    fn persist(&self) -> Result<()> {
        let json = {
            let guard = self.state.read().unwrap();
            serde_json::to_string_pretty(&*guard)?
        };
        let tmp_path = self.base_dir.join("state.json.tmp");
        fs::write(&tmp_path, json)?;
        fs::rename(tmp_path, &self.state_path)?;
        Ok(())
    }
}

fn is_model_record_valid(models_dir: &Path, rec: &InstalledModelRecord) -> bool {
    let base = models_dir.join(&rec.filename);
    if rec.pack_id.is_multi_file_bundle() {
        if !base.is_dir() {
            return false;
        }
        rec.pack_id
            .bundle_files(rec.precision)
            .iter()
            .all(|f| base.join(f.filename).exists())
    } else {
        base.is_file()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_storage_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kokikai_storage_test_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn persists_install_default_and_deletes_orphaned_model() {
        let dir = temp_storage_dir("lifecycle");
        let mgr = StorageManager::open(&dir).unwrap();

        let kerstin = find_voice("df_kerstin").unwrap();
        let model_file = mgr
            .models_dir()
            .join(kerstin.model_pack.model_filename(ModelPrecision::Fp16));
        let voice_file = mgr.voices_dir().join(kerstin.voice_filename);
        fs::write(&model_file, b"onnx_dummy").unwrap();
        fs::write(&voice_file, b"voice_dummy").unwrap();

        mgr.record_model_installed(
            kerstin.model_pack,
            ModelPrecision::Fp16,
            kerstin.model_pack.model_filename(ModelPrecision::Fp16).to_string(),
            10,
        )
        .unwrap();
        mgr.record_voice_installed(kerstin, 11, 1000).unwrap();

        assert_eq!(mgr.is_language_available("deu", "DEU", ""), LANG_COUNTRY_AVAILABLE);
        assert_eq!(mgr.is_language_available("eng", "USA", ""), LANG_MISSING_DATA);
        assert!(mgr.is_voice_ready("df_kerstin"));

        // Reopen from disk to confirm persistence
        let mgr2 = StorageManager::open(&dir).unwrap();
        assert!(mgr2.is_voice_ready("df_kerstin"));
        let installed = mgr2.installed_voices_info();
        assert_eq!(installed.len(), 1);
        assert!(installed[0].is_default);

        // Delete voice and verify orphaned model pack is cleaned up
        assert!(mgr2.delete_voice("df_kerstin").unwrap());
        assert!(!mgr2.is_voice_ready("df_kerstin"));
        assert!(!model_file.exists());
        assert!(!voice_file.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn persists_and_cleans_up_multifile_pocket_bundle() {
        let dir = temp_storage_dir("pocket_bundle");
        let mgr = StorageManager::open(&dir).unwrap();

        let pk = find_voice("pk_de_juergen").unwrap();
        let bundle_dir = mgr.models_dir().join(pk.model_pack.model_filename(ModelPrecision::Q8));
        fs::create_dir_all(&bundle_dir).unwrap();
        let mut model_bytes = 0u64;
        for f in pk.model_pack.bundle_files(ModelPrecision::Q8) {
            fs::write(bundle_dir.join(f.filename), b"dummy").unwrap();
            model_bytes += 5;
        }
        let voice_file = mgr.voices_dir().join(pk.voice_filename);
        fs::write(&voice_file, b"safetensors_dummy").unwrap();

        mgr.record_model_installed(
            pk.model_pack,
            ModelPrecision::Q8,
            pk.model_pack.model_filename(ModelPrecision::Q8).to_string(),
            model_bytes,
        )
        .unwrap();
        mgr.record_voice_installed(pk, 17, 1000).unwrap();

        let mgr2 = StorageManager::open(&dir).unwrap();
        assert!(mgr2.is_voice_ready("pk_de_juergen"));
        assert!(mgr2.delete_voice("pk_de_juergen").unwrap());
        assert!(!bundle_dir.exists());
        assert!(!voice_file.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_stale_non_english_pocket_voices_preserving_models_and_english() {
        let dir = temp_storage_dir("pocket_migration");
        let models_dir = dir.join("models");
        let voices_dir = dir.join("voices");
        fs::create_dir_all(&models_dir).unwrap();
        fs::create_dir_all(&voices_dir).unwrap();

        // Populate pocket_de and pocket_en ONNX bundle dirs
        for pack in [ModelPackId::PocketDe, ModelPackId::PocketEn] {
            let bdir = models_dir.join(pack.model_filename(ModelPrecision::Q8));
            fs::create_dir_all(&bdir).unwrap();
            for f in pack.bundle_files(ModelPrecision::Q8) {
                fs::write(bdir.join(f.filename), b"dummy").unwrap();
            }
        }

        // Create stale German voices (one kept in catalog, one obsolete) + valid English voice
        let juergen_path = voices_dir.join("pk_de_juergen.safetensors");
        let stale_anna_path = voices_dir.join("pk_de_anna.safetensors");
        let alba_path = voices_dir.join("pk_en_alba.safetensors");
        fs::write(&juergen_path, b"oct_2026_stale").unwrap();
        fs::write(&stale_anna_path, b"removed_id_stale").unwrap();
        fs::write(&alba_path, b"valid_english").unwrap();

        // Write v0 state.json (pocket_voice_schema omitted)
        let v0_state = serde_json::json!({
            "preferred_precision": "q8",
            "installed_models": {
                "pocket_de": {
                    "pack_id": "pocket_de",
                    "precision": "q8",
                    "filename": "pocket_de",
                    "size_bytes": 30
                },
                "pocket_en": {
                    "pack_id": "pocket_en",
                    "precision": "q8",
                    "filename": "pocket_en",
                    "size_bytes": 30
                }
            },
            "installed_voices": {
                "pk_de_juergen": {
                    "voice_id": "pk_de_juergen",
                    "filename": "pk_de_juergen.safetensors",
                    "size_bytes": 14,
                    "installed_at_epoch_s": 100
                },
                "pk_de_anna": {
                    "voice_id": "pk_de_anna",
                    "filename": "pk_de_anna.safetensors",
                    "size_bytes": 16,
                    "installed_at_epoch_s": 100
                },
                "pk_en_alba": {
                    "voice_id": "pk_en_alba",
                    "filename": "pk_en_alba.safetensors",
                    "size_bytes": 13,
                    "installed_at_epoch_s": 100
                }
            },
            "default_voices": {
                "deu-DEU": "pk_de_juergen",
                "eng-USA": "pk_en_alba"
            }
        });
        fs::write(dir.join("state.json"), serde_json::to_string_pretty(&v0_state).unwrap()).unwrap();

        // Open StorageManager -> should migrate stale non-English voices while keeping ONNX bundles and English voice
        let mgr = StorageManager::open(&dir).unwrap();
        assert!(!mgr.is_voice_ready("pk_de_juergen"));
        assert!(!juergen_path.exists());
        assert!(!stale_anna_path.exists());
        assert!(mgr.is_voice_ready("pk_en_alba"));
        assert!(alba_path.exists());
        assert!(mgr.resolve_installed_model(ModelPackId::PocketDe, ModelPrecision::Q8).is_some());
        assert!(mgr.resolve_installed_model(ModelPackId::PocketEn, ModelPrecision::Q8).is_some());
        assert!(models_dir.join("pocket_de").is_dir());

        // Verify persisted schema version is now POCKET_VOICE_SCHEMA_VERSION
        let persisted_raw = fs::read_to_string(dir.join("state.json")).unwrap();
        let persisted: PersistedState = serde_json::from_str(&persisted_raw).unwrap();
        assert_eq!(persisted.pocket_voice_schema, POCKET_VOICE_SCHEMA_VERSION);

        // Reinstall pk_de_juergen and confirm reopening keeps it intact
        fs::write(&juergen_path, b"apr_2026_matching").unwrap();
        mgr.record_voice_installed(find_voice("pk_de_juergen").unwrap(), 17, 200).unwrap();
        let mgr2 = StorageManager::open(&dir).unwrap();
        assert!(mgr2.is_voice_ready("pk_de_juergen"));
        assert!(juergen_path.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exposes_individual_voice_variants_in_language_status_and_resolution() {
        let dir = temp_storage_dir("voice_variants");
        let mgr = StorageManager::open(&dir).unwrap();

        let juergen = find_voice("pk_de_juergen").unwrap();
        let bdir = mgr.models_dir().join(juergen.model_pack.model_filename(ModelPrecision::Q8));
        fs::create_dir_all(&bdir).unwrap();
        for f in juergen.model_pack.bundle_files(ModelPrecision::Q8) {
            fs::write(bdir.join(f.filename), b"dummy").unwrap();
        }
        fs::write(mgr.voices_dir().join(juergen.voice_filename), b"dummy").unwrap();
        mgr.record_model_installed(
            juergen.model_pack,
            ModelPrecision::Q8,
            juergen.model_pack.model_filename(ModelPrecision::Q8).to_string(),
            30,
        )
        .unwrap();
        mgr.record_voice_installed(juergen, 5, 100).unwrap();

        let anna = find_voice("df_anna").unwrap();
        fs::write(
            mgr.models_dir().join(anna.model_pack.model_filename(ModelPrecision::Q8)),
            b"dummy",
        )
        .unwrap();
        fs::write(mgr.voices_dir().join(anna.voice_filename), b"dummy").unwrap();
        mgr.record_model_installed(
            anna.model_pack,
            ModelPrecision::Fp16,
            anna.model_pack.model_filename(ModelPrecision::Q8).to_string(),
            5,
        )
        .unwrap();
        mgr.record_voice_installed(anna, 5, 101).unwrap();

        let status = mgr.language_data_status();
        assert!(status.available_locales.contains(&"deu-DEU".to_string()));
        assert!(status.available_locales.contains(&"deu-DEU-JuergenPocket".to_string()));
        assert!(status.available_locales.contains(&"deu-DEU-AnnaKokoro".to_string()));

        assert_eq!(
            mgr.is_language_available("deu", "DEU", "JuergenPocket"),
            LANG_COUNTRY_VAR_AVAILABLE
        );
        assert_eq!(
            mgr.is_language_available("deu", "DEU", "AnnaKokoro"),
            LANG_COUNTRY_VAR_AVAILABLE
        );
        assert_eq!(
            mgr.resolve_voice_for_request("AnnaKokoro", "deu", "DEU").unwrap().id,
            "df_anna"
        );
        assert_eq!(
            mgr.resolve_voice_for_request("JuergenPocket", "deu", "DEU").unwrap().id,
            "pk_de_juergen"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn persists_custom_mappings_per_language() {
        let dir = temp_storage_dir("custom_mappings_persist");
        let mgr = StorageManager::open(&dir).unwrap();
        assert!(mgr.custom_mappings().is_empty());

        mgr.set_custom_mappings_for_lang(
            "eng",
            vec![
                CustomMapping {
                    source: "Exp".to_string(),
                    target: "Experience".to_string(),
                    case_sensitive: false,
                },
                CustomMapping {
                    source: "[".to_string(),
                    target: "System: ".to_string(),
                    case_sensitive: false,
                },
                CustomMapping {
                    source: "".to_string(),
                    target: "ignored".to_string(),
                    case_sensitive: false,
                },
            ],
        )
        .unwrap();

        let reopened = StorageManager::open(&dir).unwrap();
        let loaded = reopened.custom_mappings();
        let en = loaded.get("en").expect("expected 'en' key");
        assert_eq!(en.len(), 2);
        assert_eq!(en[0].source, "Exp");
        assert_eq!(en[0].target, "Experience");
        assert_eq!(en[1].source, "[");
        assert_eq!(en[1].target, "System: ");

        reopened.set_custom_mappings_for_lang("en", vec![]).unwrap();
        let cleared = StorageManager::open(&dir).unwrap().custom_mappings();
        assert!(!cleared.contains_key("en"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn multi_voice_persists_validates_conflicts_cleans_on_delete_and_detects_orphans() {
        let dir = temp_storage_dir("multi_voice_lifecycle");
        let mgr = StorageManager::open(&dir).unwrap();

        let anna = find_voice("pk_en_anna").unwrap();
        let charles = find_voice("pk_en_charles").unwrap();
        let bdir = mgr
            .models_dir()
            .join(anna.model_pack.model_filename(ModelPrecision::Q8));
        fs::create_dir_all(&bdir).unwrap();
        for f in anna.model_pack.bundle_files(ModelPrecision::Q8) {
            fs::write(bdir.join(f.filename), b"dummy").unwrap();
        }
        mgr.record_model_installed(
            anna.model_pack,
            ModelPrecision::Q8,
            anna.model_pack.model_filename(ModelPrecision::Q8).to_string(),
            30,
        )
        .unwrap();

        for v in [anna, charles] {
            fs::write(mgr.voices_dir().join(v.voice_filename), b"dummy").unwrap();
            mgr.record_voice_installed(v, 5, 100).unwrap();
        }

        // Initially disabled; adding a sequence automatically enables Multi-Voice for the engine
        assert!(!mgr.is_multi_voice_enabled("pocket_tts"));
        mgr.set_multi_voice_sequences_for_voice("pk_en_charles", vec!["[".to_string()])
            .unwrap();
        assert!(mgr.is_multi_voice_enabled("pocket_tts"));

        mgr.set_multi_voice_sequences_for_voice("pk_en_anna", vec!["]".to_string()])
            .unwrap();

        // Duplicate sequence within same model pack must be rejected
        let conflict = mgr.set_multi_voice_sequences_for_voice("pk_en_anna", vec!["[".to_string()]);
        assert!(conflict.is_err());

        // Disable keeps sequences intact; modifying a sequence re-enables Multi-Voice
        mgr.set_multi_voice_enabled("pocket_tts", false).unwrap();
        assert!(!mgr.is_multi_voice_enabled("pocket_tts"));
        assert_eq!(
            mgr.multi_voice_config_view().sequences.get("pk_en_charles"),
            Some(&vec!["[".to_string()])
        );
        mgr.set_multi_voice_sequences_for_voice(
            "pk_en_charles",
            vec!["[".to_string(), "{".to_string()],
        )
        .unwrap();
        assert!(mgr.is_multi_voice_enabled("pocket_tts"));
        mgr.set_multi_voice_enabled("pocket_tts", false).unwrap();
        assert!(!mgr.is_multi_voice_enabled("pocket_tts"));
        assert_eq!(
            mgr.multi_voice_config_view().sequences.get("pk_en_charles"),
            Some(&vec!["[".to_string(), "{".to_string()])
        );

        // Active triggers include both installed voices in PocketEn (2 for charles + 1 for anna)
        let triggers = mgr.active_multi_voice_triggers_for_pack(ModelPackId::PocketEn);
        assert_eq!(triggers.len(), 3);

        // Deleting a voice immediately removes its activation sequences
        assert!(mgr.delete_voice("pk_en_charles").unwrap());
        assert!(!mgr
            .multi_voice_config_view()
            .sequences
            .contains_key("pk_en_charles"));

        // Orphan detection: inject a sequence for an uninstalled voice directly in state.json
        let state_path = dir.join("state.json");
        let mut persisted: PersistedState =
            serde_json::from_str(&fs::read_to_string(&state_path).unwrap()).unwrap();
        persisted
            .multi_voice_sequences
            .insert("pk_en_alba".to_string(), vec!["{".to_string()]);
        fs::write(
            &state_path,
            serde_json::to_string_pretty(&persisted).unwrap(),
        )
        .unwrap();

        let reopened = StorageManager::open(&dir).unwrap();
        let cfg = reopened.multi_voice_config_view();
        assert_eq!(cfg.orphans, vec!["pk_en_alba".to_string()]);
        // Orphan trigger must be ignored during active trigger lookup
        let active_after = reopened.active_multi_voice_triggers_for_pack(ModelPackId::PocketEn);
        assert!(active_after.iter().all(|t| t.voice_id != "pk_en_alba"));

        // Explicit orphan cleanup removes them
        assert_eq!(reopened.clear_orphan_multi_voice_sequences().unwrap(), 1);
        assert!(reopened.multi_voice_config_view().orphans.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
