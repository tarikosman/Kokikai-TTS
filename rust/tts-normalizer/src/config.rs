use serde::{Deserialize, Serialize};

/// How URLs are handled during text normalization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UrlStrategy {
    /// Strips scheme/www and reads the host clearly (e.g. `example.com/path` -> `example dot com`).
    #[default]
    ReadableShort,
    /// Verbalizes host and path segments including slashes.
    VerbalizeFull,
    /// Removes URLs completely from spoken output.
    Remove,
}

/// How emojis and pictographs are handled during text normalization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmojiStrategy {
    /// Removes emojis, variation selectors, and keycap sequences cleanly.
    #[default]
    Remove,
}

/// How 4-digit year numbers are verbalized.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YearStyle {
    /// Natural year reading per language (e.g. DE `1995` -> `neunzehnhundertfünfundneunzig`,
    /// `2026` -> `zweitausendsechsundzwanzig`; EN `1995` -> `nineteen ninety-five`, `2026` -> `twenty twenty-six`).
    #[default]
    Natural,
    /// Full cardinal reading (`2026` -> `two thousand twenty-six` / `zweitausendsechsundzwanzig`).
    FullCardinal,
}

/// Configuration for the TTS text normalizer and sentence chunker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizerConfig {
    pub enable_lexicon: bool,
    pub expand_abbreviations: bool,
    pub spell_unknown_acronyms: bool,
    pub url_strategy: UrlStrategy,
    pub emoji_strategy: EmojiStrategy,
    pub year_style: YearStyle,
    /// Target maximum character length for the first chunk (for low TTFA on Android).
    pub chunk_first_max_chars: usize,
    /// Target maximum character length for subsequent chunks.
    pub chunk_max_chars: usize,
    /// Maximum sentences grouped into one chunk (typically 1-2 for Pocket TTS).
    pub chunk_max_sentences: usize,
}

impl Default for NormalizerConfig {
    fn default() -> Self {
        Self {
            enable_lexicon: true,
            expand_abbreviations: true,
            spell_unknown_acronyms: true,
            url_strategy: UrlStrategy::ReadableShort,
            emoji_strategy: EmojiStrategy::Remove,
            year_style: YearStyle::Natural,
            chunk_first_max_chars: 140,
            chunk_max_chars: 220,
            chunk_max_sentences: 2,
        }
    }
}
