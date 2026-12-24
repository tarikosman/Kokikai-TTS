use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A single user-configured pronunciation replacement rule for a specific language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomMapping {
    pub source: String,
    pub target: String,
    #[serde(default)]
    pub case_sensitive: bool,
}

/// Canonicalizes ISO-639-1, ISO-639-2/3, or BCP-47 language codes to the 2-letter key
/// used to store and look up custom mappings (e.g. `"eng"` / `"en-US"` -> `"en"`).
pub fn normalize_mapping_lang(code: &str) -> String {
    let lower = code.trim().to_ascii_lowercase();
    let primary = lower.split(['-', '_']).next().unwrap_or("");
    match primary {
        "de" | "deu" | "ger" => "de".to_string(),
        "en" | "eng" => "en".to_string(),
        "es" | "spa" => "es".to_string(),
        "fr" | "fra" | "fre" => "fr".to_string(),
        "it" | "ita" => "it".to_string(),
        "pt" | "por" => "pt".to_string(),
        "hi" | "hin" => "hi".to_string(),
        "ja" | "jpn" => "ja".to_string(),
        "zh" | "zho" | "chi" | "cmn" => "zh".to_string(),
        other => other.to_string(),
    }
}

/// Applies language-specific custom mappings to `text` in a single pass (longest match first).
///
/// Word boundaries are enforced **only** on sides where `source` starts or ends with an
/// alphanumeric character, so word mappings like `"Exp"` -> `"Experience"` never corrupt
/// `"Experience"`, while symbol mappings like `"["` -> `"System: "` match everywhere
/// (including directly before letters like `"[Level Up]"`).
///
/// Replacement text (`target`) is inserted verbatim without trimming so trailing spaces
/// like `"System: "` are preserved.
pub fn apply_custom_mappings(
    text: &str,
    lang_code: &str,
    all_mappings: &HashMap<String, Vec<CustomMapping>>,
) -> String {
    if text.is_empty() || all_mappings.is_empty() {
        return text.to_string();
    }
    let key = normalize_mapping_lang(lang_code);
    let Some(entries) = all_mappings.get(&key) else {
        return text.to_string();
    };
    apply_mapping_list(text, entries)
}

/// Applies a slice of `CustomMapping` entries to `text` in a single pass.
pub fn apply_mapping_list(text: &str, entries: &[CustomMapping]) -> String {
    if text.is_empty() || entries.is_empty() {
        return text.to_string();
    }

    let mut prepared: Vec<PreparedMapping<'_>> = entries
        .iter()
        .filter(|e| !e.source.is_empty())
        .map(|e| PreparedMapping {
            source: &e.source,
            target: &e.target,
            case_sensitive: e.case_sensitive,
            char_len: e.source.chars().count(),
            require_left_boundary: e.source.chars().next().is_some_and(|c| c.is_alphanumeric()),
            require_right_boundary: e
                .source
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric()),
            source_lower: if e.case_sensitive {
                Vec::new()
            } else {
                e.source.chars().flat_map(char::to_lowercase).collect()
            },
        })
        .collect();

    if prepared.is_empty() {
        return text.to_string();
    }

    // Longest match first; break ties deterministically with case-sensitive entries first.
    prepared.sort_by(|a, b| {
        b.char_len
            .cmp(&a.char_len)
            .then_with(|| b.case_sensitive.cmp(&a.case_sensitive))
            .then_with(|| a.source.cmp(b.source))
    });

    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;

    while cursor < text.len() {
        let slice = &text[cursor..];
        let mut matched: Option<(usize, &str)> = None;

        for entry in &prepared {
            if entry.require_left_boundary && !has_left_boundary(text, cursor) {
                continue;
            }
            let match_len = if entry.case_sensitive {
                slice
                    .starts_with(entry.source)
                    .then_some(entry.source.len())
            } else {
                match_end_case_insensitive(slice, entry.source, &entry.source_lower)
            };
            let Some(len) = match_len else {
                continue;
            };
            let end = cursor + len;
            if end > text.len() {
                continue;
            }
            if entry.require_right_boundary && !has_right_boundary(text, end) {
                continue;
            }
            matched = Some((len, entry.target));
            break;
        }

        if let Some((len, target)) = matched {
            out.push_str(target);
            cursor += len;
        } else if let Some(ch) = slice.chars().next() {
            out.push(ch);
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }

    out
}

struct PreparedMapping<'a> {
    source: &'a str,
    target: &'a str,
    case_sensitive: bool,
    char_len: usize,
    require_left_boundary: bool,
    require_right_boundary: bool,
    source_lower: Vec<char>,
}

fn has_left_boundary(text: &str, byte_idx: usize) -> bool {
    if byte_idx == 0 {
        return true;
    }
    text[..byte_idx]
        .chars()
        .next_back()
        .is_none_or(|c| !c.is_alphanumeric())
}

fn has_right_boundary(text: &str, byte_idx: usize) -> bool {
    if byte_idx >= text.len() {
        return true;
    }
    text[byte_idx..]
        .chars()
        .next()
        .is_none_or(|c| !c.is_alphanumeric())
}

fn match_end_case_insensitive(slice: &str, source: &str, source_lower: &[char]) -> Option<usize> {
    if source.is_ascii()
        && slice.len() >= source.len()
        && slice.is_char_boundary(source.len())
        && slice[..source.len()].is_ascii()
    {
        if slice[..source.len()].eq_ignore_ascii_case(source) {
            return Some(source.len());
        }
        return None;
    }

    if source_lower.is_empty() {
        return None;
    }

    let mut s_idx = 0usize;
    for (byte_idx, ch) in slice.char_indices() {
        for lc in ch.to_lowercase() {
            if s_idx >= source_lower.len() || lc != source_lower[s_idx] {
                return None;
            }
            s_idx += 1;
        }
        if s_idx == source_lower.len() {
            return Some(byte_idx + ch.len_utf8());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(source: &str, target: &str, case_sensitive: bool) -> CustomMapping {
        CustomMapping {
            source: source.to_string(),
            target: target.to_string(),
            case_sensitive,
        }
    }

    #[test]
    fn normalizes_language_codes() {
        assert_eq!(normalize_mapping_lang("deu"), "de");
        assert_eq!(normalize_mapping_lang("de-DE"), "de");
        assert_eq!(normalize_mapping_lang("eng"), "en");
        assert_eq!(normalize_mapping_lang("en_US"), "en");
        assert_eq!(normalize_mapping_lang("spa"), "es");
        assert_eq!(normalize_mapping_lang("fra"), "fr");
        assert_eq!(normalize_mapping_lang("ita"), "it");
        assert_eq!(normalize_mapping_lang("por"), "pt");
        assert_eq!(normalize_mapping_lang("hin"), "hi");
        assert_eq!(normalize_mapping_lang("jpn"), "ja");
        assert_eq!(normalize_mapping_lang("zho"), "zh");
    }

    #[test]
    fn replaces_litrpg_word_with_boundaries_and_case_insensitivity() {
        let mut all = HashMap::new();
        all.insert("en".to_string(), vec![map("Exp", "Experience", false)]);

        let input = "Gained 50 Exp and 100 exp (EXP)! Experience matters, export doesn't.";
        let out = apply_custom_mappings(input, "eng", &all);
        assert_eq!(
            out,
            "Gained 50 Experience and 100 Experience (Experience)! Experience matters, export doesn't."
        );
    }

    #[test]
    fn replaces_symbols_anywhere_and_preserves_trailing_space() {
        let mut all = HashMap::new();
        all.insert(
            "en".to_string(),
            vec![map("[", "System: ", false), map("]", "", false)],
        );

        assert_eq!(
            apply_custom_mappings("[Level Up!]", "eng", &all),
            "System: Level Up!"
        );
    }

    #[test]
    fn prefers_longest_match_and_is_single_pass() {
        let mut all = HashMap::new();
        all.insert(
            "en".to_string(),
            vec![
                map("[", "System: ", false),
                map("[System]", "Alert:", false),
                map("Exp", "Experience", false),
                map("Experience", "XP points", false),
            ],
        );

        assert_eq!(
            apply_custom_mappings("[System] +50 Exp", "en", &all),
            "Alert: +50 Experience"
        );
    }

    #[test]
    fn respects_case_sensitive_flag_and_language_isolation() {
        let mut all = HashMap::new();
        all.insert("en".to_string(), vec![map("EXP", "Experience", true)]);

        assert_eq!(
            apply_custom_mappings("EXP vs exp", "eng", &all),
            "Experience vs exp"
        );
        assert_eq!(
            apply_custom_mappings("EXP vs exp", "deu", &all),
            "EXP vs exp"
        );
    }

    #[test]
    fn supports_mixed_symbol_word_and_unicode() {
        let mut all = HashMap::new();
        all.insert(
            "de".to_string(),
            vec![map("HP:", "Lebenspunkte: ", false), map("ÄÖÜ", "Umlaute", false)],
        );

        assert_eq!(
            apply_custom_mappings("HP:100 SHP:50 äöü", "deu", &all),
            "Lebenspunkte: 100 SHP:50 Umlaute"
        );
    }
}
