pub mod chunker;
pub mod cleanup;
pub mod config;
pub mod lang;
pub mod lexicon;
pub mod numbers;
pub mod spans;

use std::collections::HashMap;
use std::sync::Arc;

pub use chunker::{chunk_text, split_sentences, ChunkConfig};
pub use config::{EmojiStrategy, NormalizerConfig, UrlStrategy, YearStyle};
pub use lang::{
    builtin_language, AbbreviationRule, CardinalContext, CurrencyWords, GrammaticalGender,
    Language, LanguageNormalizer, Meridiem, NumberCase, NumberFormatStyle, UnitWords,
};
pub use lexicon::{Lexicon, LexiconEntry, LexiconError};

/// Fast, deterministic, panic-free multilingual text normalizer for Kyutai Pocket TTS.
#[derive(Clone)]
pub struct Normalizer {
    config: NormalizerConfig,
    lexicon: Lexicon,
    custom_languages: HashMap<String, Arc<dyn LanguageNormalizer>>,
}

impl Default for Normalizer {
    fn default() -> Self {
        Self::new(NormalizerConfig::default())
    }
}

impl Normalizer {
    /// Creates a new `Normalizer` with built-in pronunciation lexicons and the given configuration.
    pub fn new(config: NormalizerConfig) -> Self {
        Self {
            config,
            lexicon: Lexicon::with_builtins(),
            custom_languages: HashMap::new(),
        }
    }

    /// Creates a new `Normalizer` using a caller-supplied `Lexicon`.
    pub fn with_lexicon(config: NormalizerConfig, lexicon: Lexicon) -> Self {
        Self {
            config,
            lexicon,
            custom_languages: HashMap::new(),
        }
    }

    /// Returns the active configuration.
    pub fn config(&self) -> &NormalizerConfig {
        &self.config
    }

    /// Returns a mutable reference to the configuration.
    pub fn config_mut(&mut self) -> &mut NormalizerConfig {
        &mut self.config
    }

    /// Returns a reference to the pronunciation lexicon.
    pub fn lexicon(&self) -> &Lexicon {
        &self.lexicon
    }

    /// Returns a mutable reference to the pronunciation lexicon for runtime overrides.
    pub fn lexicon_mut(&mut self) -> &mut Lexicon {
        &mut self.lexicon
    }

    /// Loads custom pronunciation entries from a JSON string (e.g. from an Android asset).
    pub fn load_lexicon_json(&mut self, json: &str) -> Result<usize, LexiconError> {
        self.lexicon.load_from_json(json)
    }

    /// Registers an additional or custom `LanguageNormalizer` handler for a language code.
    pub fn register_language(
        &mut self,
        code: impl Into<String>,
        handler: Arc<dyn LanguageNormalizer>,
    ) {
        let key = code.into().trim().to_ascii_lowercase();
        if !key.is_empty() {
            self.custom_languages.insert(key, handler);
        }
    }

    /// Normalizes arbitrary input text into cleanly pronounceable words for `lang`.
    pub fn normalize(&self, text: &str, lang: Language) -> String {
        let code = lang.iso639_1();
        if let Some(custom) = self.custom_languages.get(code) {
            return self.normalize_with(text, custom.as_ref());
        }
        let handler = builtin_language(lang);
        self.normalize_with(text, handler.as_ref())
    }

    /// Normalizes input text using any `LanguageNormalizer` implementation (including custom languages).
    pub fn normalize_with(&self, text: &str, lang: &dyn LanguageNormalizer) -> String {
        if text.is_empty() {
            return String::new();
        }
        let pre = cleanup::pre_clean(text, self.config.emoji_strategy);
        if pre.trim().is_empty() {
            return String::new();
        }
        let cased = cleanup::lowercase_all_caps_lines(&pre, |tok| {
            lang.is_curated_spell_acronym(tok)
                || self.lexicon.contains_term(lang.code(), tok)
                || matches!(
                    tok,
                    "USD" | "EUR" | "GBP" | "CHF" | "MXN" | "JPY" | "CAD" | "AUD" | "BRL"
                        | "CPU" | "GPU" | "TPU" | "USB" | "URL" | "USA" | "IBM" | "AMD"
                        | "API" | "CLI" | "SDK" | "SLA" | "SSO" | "MFA" | "OTP" | "NFC" | "LTE"
                )
        });
        let processed = spans::run_pipeline(&cased, lang, &self.config, &self.lexicon);
        cleanup::final_cleanup(&processed)
    }

    /// Normalizes input text by ISO-639 / BCP-47 language code (falls back to English if unknown).
    pub fn normalize_by_code(&self, text: &str, lang_code: &str) -> String {
        let lower = lang_code.trim().to_ascii_lowercase();
        let primary = lower.split(['-', '_']).next().unwrap_or("");
        if let Some(custom) = self.custom_languages.get(&lower).or_else(|| self.custom_languages.get(primary)) {
            return self.normalize_with(text, custom.as_ref());
        }
        let lang = Language::from_code(lang_code).unwrap_or(Language::En);
        self.normalize(text, lang)
    }

    /// Normalizes input text and splits it into Pocket-TTS-stable chunks.
    pub fn normalize_and_chunk(&self, text: &str, lang: Language) -> Vec<String> {
        let normalized = self.normalize(text, lang);
        chunk_text(&normalized, ChunkConfig::from(&self.config))
    }
}
