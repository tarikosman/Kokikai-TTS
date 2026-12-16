pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod it;
pub mod pt;

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::config::YearStyle;

/// Supported built-in Pocket TTS languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    De,
    En,
    Es,
    Fr,
    It,
    Pt,
}

impl Language {
    /// Returns all six built-in Pocket TTS languages.
    pub fn all() -> &'static [Language] {
        &[
            Language::De,
            Language::En,
            Language::Es,
            Language::Fr,
            Language::It,
            Language::Pt,
        ]
    }

    /// Canonical ISO-639-1 code (`de`, `en`, `es`, `fr`, `it`, `pt`).
    pub fn iso639_1(self) -> &'static str {
        match self {
            Self::De => "de",
            Self::En => "en",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::It => "it",
            Self::Pt => "pt",
        }
    }

    /// Parses BCP-47, ISO-639-1, ISO-639-2/3, or English language name hints.
    pub fn from_code(hint: &str) -> Option<Self> {
        let lower = hint.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return None;
        }
        let primary = lower.split(['-', '_']).next().unwrap_or("");
        match primary {
            "de" | "deu" | "ger" | "german" => Some(Self::De),
            "en" | "eng" | "english" => Some(Self::En),
            "es" | "spa" | "spanish" => Some(Self::Es),
            "fr" | "fra" | "fre" | "french" => Some(Self::Fr),
            "it" | "ita" | "italian" => Some(Self::It),
            "pt" | "por" | "portuguese" => Some(Self::Pt),
            _ if lower.starts_with("german") => Some(Self::De),
            _ if lower.starts_with("english") => Some(Self::En),
            _ if lower.starts_with("spanish") => Some(Self::Es),
            _ if lower.starts_with("french") => Some(Self::Fr),
            _ if lower.starts_with("italian") => Some(Self::It),
            _ if lower.starts_with("portuguese") => Some(Self::Pt),
            _ => None,
        }
    }
}

/// Grammatical gender for number/unit agreement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrammaticalGender {
    Masculine,
    Feminine,
    Neuter,
}

/// Grammatical case (used e.g. for German ordinals).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberCase {
    Nominative,
    Dative,
}

/// Context in which a cardinal number is verbalized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardinalContext {
    Standalone,
    BeforeUnit(GrammaticalGender),
}

/// Locale-specific numeric grouping and decimal separator style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberFormatStyle {
    pub thousands_sep: char,
    pub decimal_sep: char,
    pub allow_space_thousands: bool,
    /// `true` for DD/MM/YYYY, `false` for MM/DD/YYYY (US English).
    pub day_first_slash_dates: bool,
}

/// Time meridiem indicator for 12-hour clocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Meridiem {
    Am,
    Pm,
}

/// Currency specification for a given language.
#[derive(Debug, Clone, Copy)]
pub struct CurrencyWords {
    pub singular: &'static str,
    pub plural: &'static str,
    pub sub_singular: Option<&'static str>,
    pub sub_plural: Option<&'static str>,
    pub gender: GrammaticalGender,
}

/// Unit specification with singular/plural spoken forms and grammatical gender.
#[derive(Debug, Clone, Copy)]
pub struct UnitWords {
    pub symbol: &'static str,
    pub singular: &'static str,
    pub plural: &'static str,
    pub gender: GrammaticalGender,
}

/// Language-specific abbreviation expansion rule.
#[derive(Debug, Clone, Copy)]
pub struct AbbreviationRule {
    pub abbr: &'static str,
    pub expansion: &'static str,
    pub case_sensitive: bool,
}

/// Encapsulates all linguistic rules for a target language.
///
/// New languages can be implemented cleanly by implementing this trait and registering
/// the handler via `Normalizer::register_language`.
pub trait LanguageNormalizer: Send + Sync {
    fn code(&self) -> &'static str;
    fn number_style(&self) -> NumberFormatStyle;

    // --- Core glue words ---
    fn decimal_word(&self) -> &'static str;
    fn dot_word(&self) -> &'static str;
    fn at_word(&self) -> &'static str;
    fn slash_word(&self) -> &'static str;
    fn plus_word(&self) -> &'static str;
    fn minus_word(&self) -> &'static str;
    fn percent_word(&self) -> &'static str;
    fn permille_word(&self) -> &'static str;
    fn range_word(&self) -> &'static str;
    fn ratio_word(&self) -> &'static str;
    fn and_word(&self) -> &'static str;
    fn version_word(&self) -> &'static str;
    fn degree_word(&self, plural: bool) -> &'static str;

    // --- Numbers ---
    fn cardinal(&self, n: u64, ctx: CardinalContext) -> String;
    fn ordinal(&self, n: u64, gender: GrammaticalGender, case: NumberCase) -> String;
    fn year(&self, y: u64, style: YearStyle) -> String;

    // --- Dates & Times ---
    fn month_name(&self, month: u8) -> Option<&'static str>;
    fn parse_month_name(&self, word: &str) -> Option<u8>;
    fn format_date(&self, day: u8, month: u8, year: u64, prev_word: &str, style: YearStyle) -> String;
    fn format_month_year(&self, month: u8, year: u64, style: YearStyle) -> String {
        if let Some(m) = self.month_name(month) {
            format!("{m} {}", self.year(year, style))
        } else {
            self.year(year, style)
        }
    }
    fn format_time(&self, hour: u8, minute: u8, meridiem: Option<Meridiem>, has_uhr_suffix: bool) -> String;

    // --- Currencies, Units & Fractions ---
    fn currency(&self, symbol_or_code: &str) -> Option<CurrencyWords>;
    fn format_currency_with_cents(&self, main_word: &str, main_unit: &str, cents_word: &str, sub_unit: &str) -> String {
        format!("{main_word} {main_unit} {} {cents_word} {sub_unit}", self.and_word())
    }
    fn units(&self) -> &'static [UnitWords];
    fn format_fraction(&self, num: u64, den: u64) -> Option<String>;
    fn format_24_7(&self) -> &'static str;

    // --- Context cues ---
    fn is_dative_preposition(&self, prev_word: &str) -> bool {
        let _ = prev_word;
        false
    }
    fn is_year_cue_before(&self, prev_word: &str) -> bool;
    fn is_roman_trigger_before(&self, prev_word: &str) -> bool;
    fn is_roman_trigger_after(&self, next_word: &str) -> bool;
    fn is_sentence_starter(&self, next_word: &str) -> bool {
        let _ = next_word;
        false
    }
    fn is_countable_unit_after_year(&self, next_word: &str) -> bool;

    // --- Abbreviations, Acronyms & Spelling ---
    fn abbreviations(&self) -> &'static [AbbreviationRule];
    fn spell_letter(&self, ch: char) -> Option<&'static str>;
    fn is_known_word_not_acronym(&self, token: &str) -> bool;
    fn is_curated_spell_acronym(&self, token: &str) -> bool;
}

/// Returns the built-in normalizer implementation for a `Language`.
pub fn builtin_language(lang: Language) -> Arc<dyn LanguageNormalizer> {
    match lang {
        Language::De => Arc::new(de::GermanNormalizer),
        Language::En => Arc::new(en::EnglishNormalizer),
        Language::Es => Arc::new(es::SpanishNormalizer),
        Language::Fr => Arc::new(fr::FrenchNormalizer),
        Language::It => Arc::new(it::ItalianNormalizer),
        Language::Pt => Arc::new(pt::PortugueseNormalizer),
    }
}

/// Checks if a byte offset in `s` has a valid Unicode left word boundary.
pub fn has_left_boundary(s: &str, byte_start: usize) -> bool {
    if byte_start == 0 {
        return true;
    }
    s[..byte_start]
        .chars()
        .next_back()
        .map(|c| !c.is_alphanumeric() && c != '_')
        .unwrap_or(true)
}

/// Checks if a byte offset in `s` has a valid Unicode right word boundary.
pub fn has_right_boundary(s: &str, byte_end: usize) -> bool {
    if byte_end >= s.len() {
        return true;
    }
    s[byte_end..]
        .chars()
        .next()
        .map(|c| !c.is_alphanumeric() && c != '_')
        .unwrap_or(true)
}

/// Extracts the last alphabetic word from the end of `s`.
pub fn last_word(s: &str) -> &str {
    s.split(|c: char| !c.is_alphabetic())
        .rfind(|w| !w.is_empty())
        .unwrap_or("")
}

/// Extracts the first alphabetic word from the start of `s`.
pub fn first_word(s: &str) -> &str {
    s.split(|c: char| !c.is_alphabetic())
        .find(|w| !w.is_empty())
        .unwrap_or("")
}

/// Shared helper to verbalize a number digit-by-digit.
pub fn digits_to_words(digits: &str, lang: &dyn LanguageNormalizer) -> String {
    digits
        .chars()
        .filter(|c| c.is_ascii_digit())
        .map(|c| lang.cardinal((c as u8 - b'0') as u64, CardinalContext::Standalone))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Shared Latin spelling map fallback for letters A-Z.
pub fn default_english_letter(ch: char) -> Option<&'static str> {
    match ch.to_ascii_uppercase() {
        'A' => Some("A"),
        'B' => Some("B"),
        'C' => Some("C"),
        'D' => Some("D"),
        'E' => Some("E"),
        'F' => Some("F"),
        'G' => Some("G"),
        'H' => Some("H"),
        'I' => Some("I"),
        'J' => Some("J"),
        'K' => Some("K"),
        'L' => Some("L"),
        'M' => Some("M"),
        'N' => Some("N"),
        'O' => Some("O"),
        'P' => Some("P"),
        'Q' => Some("Q"),
        'R' => Some("R"),
        'S' => Some("S"),
        'T' => Some("T"),
        'U' => Some("U"),
        'V' => Some("V"),
        'W' => Some("W"),
        'X' => Some("X"),
        'Y' => Some("Y"),
        'Z' => Some("Z"),
        _ => None,
    }
}
