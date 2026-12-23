use std::collections::HashMap;
use std::fmt;

use serde::Deserialize;

use crate::lang::{has_left_boundary, has_right_boundary};

/// Errors produced when loading custom pronunciation lexicons from JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexiconError {
    pub message: String,
}

impl fmt::Display for LexiconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "lexicon error: {}", self.message)
    }
}

impl std::error::Error for LexiconError {}

/// Pronunciation override entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexiconEntry {
    pub replacement: String,
    pub case_sensitive: bool,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum JsonEntryValue {
    Simple(String),
    Detailed {
        replacement: String,
        #[serde(default)]
        case_sensitive: Option<bool>,
    },
}

/// Multilingual + global pronunciation lexicon.
///
/// Built-in defaults handle frequent brands, technical acronyms, and Anglicisms across all 6
/// languages. Custom entries can be added at runtime from a Rust `HashMap` or JSON string
/// (e.g., from an Android asset file).
#[derive(Debug, Clone)]
pub struct Lexicon {
    global: HashMap<String, LexiconEntry>,
    per_lang: HashMap<String, HashMap<String, LexiconEntry>>,
}

impl Default for Lexicon {
    fn default() -> Self {
        Self::with_builtins()
    }
}

impl Lexicon {
    /// Creates an empty lexicon without built-in entries.
    pub fn empty() -> Self {
        Self {
            global: HashMap::new(),
            per_lang: HashMap::new(),
        }
    }

    /// Creates a lexicon pre-populated with curated global and per-language entries.
    pub fn with_builtins() -> Self {
        let mut lex = Self::empty();
        lex.populate_builtins();
        lex
    }

    /// Inserts or overrides a global entry (applies to all languages unless overridden per language).
    pub fn insert_global(&mut self, term: impl Into<String>, replacement: impl Into<String>, case_sensitive: bool) {
        let key = term.into();
        if key.is_empty() {
            return;
        }
        self.global.insert(
            key,
            LexiconEntry {
                replacement: replacement.into(),
                case_sensitive,
            },
        );
    }

    /// Inserts or overrides a language-specific entry (e.g. `"de"`, `"en"`, `"es"`, `"fr"`, `"it"`, `"pt"`).
    pub fn insert_for_lang(
        &mut self,
        lang_code: &str,
        term: impl Into<String>,
        replacement: impl Into<String>,
        case_sensitive: bool,
    ) {
        let key = term.into();
        if key.is_empty() {
            return;
        }
        let code = lang_code.trim().to_ascii_lowercase();
        self.per_lang.entry(code).or_default().insert(
            key,
            LexiconEntry {
                replacement: replacement.into(),
                case_sensitive,
            },
        );
    }

    /// Bulk-loads entries from a Rust map for a single language (or `"global"`).
    pub fn extend_from_map(&mut self, lang_code: &str, entries: HashMap<String, String>) {
        let code = lang_code.trim().to_ascii_lowercase();
        for (term, replacement) in entries {
            let cs = should_default_case_sensitive(&term);
            if code == "global" || code.is_empty() {
                self.insert_global(term, replacement, cs);
            } else {
                self.insert_for_lang(&code, term, replacement, cs);
            }
        }
    }

    /// Loads entries from a structured JSON object:
    /// ```json
    /// {
    ///   "global": { "Kyutai": "Kjutai" },
    ///   "de": { "TTS": "Teh Teh Ess", "WLAN": { "replacement": "Weh Lahn", "case_sensitive": true } }
    /// }
    /// ```
    pub fn load_from_json(&mut self, json: &str) -> Result<usize, LexiconError> {
        let parsed: HashMap<String, HashMap<String, JsonEntryValue>> =
            serde_json::from_str(json).map_err(|e| LexiconError {
                message: e.to_string(),
            })?;

        let mut count = 0usize;
        for (scope, map) in parsed {
            let scope_lower = scope.trim().to_ascii_lowercase();
            for (term, val) in map {
                if term.is_empty() {
                    continue;
                }
                let (replacement, cs) = match val {
                    JsonEntryValue::Simple(r) => {
                        let cs = should_default_case_sensitive(&term);
                        (r, cs)
                    }
                    JsonEntryValue::Detailed {
                        replacement,
                        case_sensitive,
                    } => {
                        let cs = case_sensitive.unwrap_or_else(|| should_default_case_sensitive(&term));
                        (replacement, cs)
                    }
                };
                if scope_lower == "global" {
                    self.insert_global(term, replacement, cs);
                } else {
                    self.insert_for_lang(&scope_lower, term, replacement, cs);
                }
                count += 1;
            }
        }
        Ok(count)
    }

    /// Loads a flat `{ "term": "replacement" }` JSON object for a specific language code.
    pub fn load_language_from_json(&mut self, lang_code: &str, json: &str) -> Result<usize, LexiconError> {
        let parsed: HashMap<String, JsonEntryValue> =
            serde_json::from_str(json).map_err(|e| LexiconError {
                message: e.to_string(),
            })?;
        let mut count = 0usize;
        for (term, val) in parsed {
            if term.is_empty() {
                continue;
            }
            let (replacement, cs) = match val {
                JsonEntryValue::Simple(r) => {
                    let cs = should_default_case_sensitive(&term);
                    (r, cs)
                }
                JsonEntryValue::Detailed {
                    replacement,
                    case_sensitive,
                } => {
                    let cs = case_sensitive.unwrap_or_else(|| should_default_case_sensitive(&term));
                    (replacement, cs)
                }
            };
            self.insert_for_lang(lang_code, term, replacement, cs);
            count += 1;
        }
        Ok(count)
    }

    /// Returns `true` if `term` exists as an exact key in the global or language-specific lexicon.
    pub fn contains_term(&self, lang_code: &str, term: &str) -> bool {
        let code = lang_code.trim().to_ascii_lowercase();
        self.global.contains_key(term)
            || self
                .per_lang
                .get(&code)
                .is_some_and(|map| map.contains_key(term))
    }

    /// Returns merged `(term, entry)` pairs sorted longest-first for `lang_code`.
    pub fn sorted_entries_for(&self, lang_code: &str) -> Vec<(String, LexiconEntry)> {
        let code = lang_code.trim().to_ascii_lowercase();
        let mut merged: HashMap<String, LexiconEntry> = self.global.clone();
        if let Some(lang_map) = self.per_lang.get(&code) {
            for (k, v) in lang_map {
                merged.insert(k.clone(), v.clone());
            }
        }
        let mut list: Vec<(String, LexiconEntry)> = merged.into_iter().collect();
        list.sort_by(|a, b| b.0.chars().count().cmp(&a.0.chars().count()).then_with(|| a.0.cmp(&b.0)));
        list
    }

    /// Finds the earliest word-bounded lexicon match in `text` for any sorted entry,
    /// returning `(byte_start, byte_end, replacement)`.
    pub fn find_next_match(text: &str, sorted_entries: &[(String, LexiconEntry)]) -> Option<(usize, usize, String)> {
        if text.is_empty() || sorted_entries.is_empty() {
            return None;
        }

        let mut best: Option<(usize, usize, String)> = None;

        for (term, entry) in sorted_entries {
            let mut search_from = 0usize;
            while search_from < text.len() {
                let found_start = if entry.case_sensitive {
                    text[search_from..].find(term.as_str()).map(|off| search_from + off)
                } else {
                    find_case_insensitive_ascii_or_unicode(&text[search_from..], term)
                        .map(|off| search_from + off)
                };

                let Some(start) = found_start else {
                    break;
                };

                let end = if entry.case_sensitive {
                    start + term.len()
                } else {
                    // For ASCII terms, byte length matches; for general UTF-8, compute exact end byte.
                    match_end_case_insensitive(&text[start..], term)
                        .map(|len| start + len)
                        .unwrap_or(start + term.len())
                };

                if end <= text.len() && has_left_boundary(text, start) && has_right_boundary(text, end) {
                    let replace_len = end - start;
                    let is_better = match &best {
                        None => true,
                        Some((b_start, b_end, _)) => {
                            start < *b_start || (start == *b_start && replace_len > (*b_end - *b_start))
                        }
                    };
                    if is_better {
                        best = Some((start, end, entry.replacement.clone()));
                    }
                    break;
                }

                // Advance past the current character safely.
                let next_step = text[start..]
                    .chars()
                    .next()
                    .map(|c| c.len_utf8())
                    .unwrap_or(1);
                search_from = start + next_step;
            }
        }

        best
    }

    fn populate_builtins(&mut self) {
        // Global brand names (case-insensitive)
        self.insert_global("Kyutai", "Kjutai", false);
        self.insert_global("Kokikai", "Kokikai", false);

        // --- German (de) ---
        self.insert_for_lang("de", "Pocket TTS", "Pocket Teh Teh Ess", false);
        self.insert_for_lang("de", "Kyutai", "Kjutai", false);
        self.insert_for_lang("de", "TTS", "Teh Teh Ess", true);
        self.insert_for_lang("de", "Wi-Fi", "Waifai", false);
        self.insert_for_lang("de", "WiFi", "Waifai", false);
        self.insert_for_lang("de", "WLAN", "Weh Lahn", true);
        self.insert_for_lang("de", "API", "A Pe I", true);
        self.insert_for_lang("de", "APIs", "A Pe Is", true);
        self.insert_for_lang("de", "JSON", "Dscheison", true);
        self.insert_for_lang("de", "ONNX", "Onniks", true);
        self.insert_for_lang("de", "iOS", "Ai Oh Ess", true);
        self.insert_for_lang("de", "macOS", "Mäk Oh Ess", true);
        self.insert_for_lang("de", "ChatGPT", "Tschät Ge Pe Te", false);
        self.insert_for_lang("de", "GitHub", "Githab", false);
        self.insert_for_lang("de", "Bluetooth", "Blututh", false);
        self.insert_for_lang("de", "E-Mail", "I-Meil", false);
        self.insert_for_lang("de", "Email", "I-Meil", false);
        self.insert_for_lang("de", "OpenAI", "Oupen Eh Ai", false);

        // --- English (en) ---
        self.insert_for_lang("en", "Pocket TTS", "Pocket T T S", false);
        self.insert_for_lang("en", "Kyutai", "Kyutai", false);
        self.insert_for_lang("en", "TTS", "T T S", true);
        self.insert_for_lang("en", "API", "A P I", true);
        self.insert_for_lang("en", "APIs", "A P Is", true);
        self.insert_for_lang("en", "JSON", "Jayson", true);
        self.insert_for_lang("en", "ONNX", "Onnix", true);
        self.insert_for_lang("en", "Wi-Fi", "Wi-Fi", false);
        self.insert_for_lang("en", "WiFi", "Wi-Fi", false);
        self.insert_for_lang("en", "iOS", "I O S", true);
        self.insert_for_lang("en", "macOS", "Mac O S", true);
        self.insert_for_lang("en", "ChatGPT", "Chat G P T", false);
        self.insert_for_lang("en", "GitHub", "GitHub", false);

        // --- Spanish (es) ---
        self.insert_for_lang("es", "Pocket TTS", "Pocket Te Te Ese", false);
        self.insert_for_lang("es", "Kyutai", "Kiutai", false);
        self.insert_for_lang("es", "TTS", "Te Te Ese", true);
        self.insert_for_lang("es", "API", "A Pe I", true);
        self.insert_for_lang("es", "JSON", "Yeison", true);
        self.insert_for_lang("es", "ONNX", "Oniks", true);
        self.insert_for_lang("es", "Wi-Fi", "Guai Fai", false);
        self.insert_for_lang("es", "WiFi", "Guai Fai", false);
        self.insert_for_lang("es", "iOS", "I O Ese", true);
        self.insert_for_lang("es", "ChatGPT", "Chat Ge Pe Te", false);

        // --- French (fr) ---
        self.insert_for_lang("fr", "Pocket TTS", "Pocket Té Té Esse", false);
        self.insert_for_lang("fr", "Kyutai", "Kioutaï", false);
        self.insert_for_lang("fr", "TTS", "Té Té Esse", true);
        self.insert_for_lang("fr", "API", "A Pé I", true);
        self.insert_for_lang("fr", "JSON", "Jason", true);
        self.insert_for_lang("fr", "ONNX", "Oniks", true);
        self.insert_for_lang("fr", "Wi-Fi", "Wi-Fi", false);
        self.insert_for_lang("fr", "WiFi", "Wi-Fi", false);
        self.insert_for_lang("fr", "iOS", "I O Esse", true);
        self.insert_for_lang("fr", "ChatGPT", "Chat Gé Pé Té", false);

        // --- Italian (it) ---
        self.insert_for_lang("it", "Pocket TTS", "Pocket Ti Ti Esse", false);
        self.insert_for_lang("it", "Kyutai", "Kiutai", false);
        self.insert_for_lang("it", "TTS", "Ti Ti Esse", true);
        self.insert_for_lang("it", "API", "A Pi I", true);
        self.insert_for_lang("it", "JSON", "Geison", true);
        self.insert_for_lang("it", "ONNX", "Onniks", true);
        self.insert_for_lang("it", "Wi-Fi", "Uai Fai", false);
        self.insert_for_lang("it", "WiFi", "Uai Fai", false);
        self.insert_for_lang("it", "iOS", "Ai O Esse", true);
        self.insert_for_lang("it", "ChatGPT", "Chat Gi Pi Ti", false);

        // --- Portuguese (pt) ---
        self.insert_for_lang("pt", "Pocket TTS", "Pocket Tê Tê Esse", false);
        self.insert_for_lang("pt", "Kyutai", "Kiutai", false);
        self.insert_for_lang("pt", "TTS", "Tê Tê Esse", true);
        self.insert_for_lang("pt", "API", "A Pê I", true);
        self.insert_for_lang("pt", "JSON", "Jeison", true);
        self.insert_for_lang("pt", "ONNX", "Ôniks", true);
        self.insert_for_lang("pt", "Wi-Fi", "Uai Fai", false);
        self.insert_for_lang("pt", "WiFi", "Uai Fai", false);
        self.insert_for_lang("pt", "iOS", "I O Esse", true);
        self.insert_for_lang("pt", "ChatGPT", "Chat Gê Pê Tê", false);
    }
}

fn should_default_case_sensitive(term: &str) -> bool {
    let chars: Vec<char> = term.chars().collect();
    if chars.len() <= 5 && chars.iter().all(|c| !c.is_lowercase()) {
        return true;
    }
    // Mixed camelCase like `iOS`, `macOS`
    chars.iter().any(|c| c.is_lowercase()) && chars.iter().any(|c| c.is_uppercase()) && !term.chars().next().is_some_and(|c| c.is_uppercase())
}

fn find_case_insensitive_ascii_or_unicode(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_ascii() && haystack.is_ascii() {
        let h = haystack.as_bytes();
        let n = needle.as_bytes();
        if n.len() > h.len() {
            return None;
        }
        return h.windows(n.len()).position(|w| w.eq_ignore_ascii_case(n));
    }
    let needle_lower: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if needle_lower.is_empty() {
        return None;
    }
    for (byte_idx, _) in haystack.char_indices() {
        if match_end_case_insensitive_chars(&haystack[byte_idx..], &needle_lower).is_some() {
            return Some(byte_idx);
        }
    }
    None
}

fn match_end_case_insensitive(slice: &str, needle: &str) -> Option<usize> {
    if needle.is_ascii() && slice.len() >= needle.len() && slice.is_char_boundary(needle.len()) {
        let prefix = &slice[..needle.len()];
        if prefix.is_ascii() && prefix.eq_ignore_ascii_case(needle) {
            return Some(needle.len());
        }
    }
    let needle_lower: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    match_end_case_insensitive_chars(slice, &needle_lower)
}

fn match_end_case_insensitive_chars(slice: &str, needle_lower: &[char]) -> Option<usize> {
    let mut n_idx = 0usize;
    for (byte_idx, ch) in slice.char_indices() {
        for lc in ch.to_lowercase() {
            if n_idx >= needle_lower.len() || lc != needle_lower[n_idx] {
                return None;
            }
            n_idx += 1;
        }
        if n_idx == needle_lower.len() {
            return Some(byte_idx + ch.len_utf8());
        }
    }
    None
}
