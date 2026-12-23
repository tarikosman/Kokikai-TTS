use crate::number_normalizer::normalize_currency_and_separators_for_phonemizer;
use serde::{Deserialize, Serialize};

/// Boundary classification used by the gapless audio stitcher to select
/// natural inter-chunk pause durations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChunkBoundary {
    /// Split inside a sentence solely because of token limit; zero pause.
    HardSplit,
    /// Comma, semicolon, colon or conjunction split; brief pause (~45 ms).
    ClauseBreak,
    /// Period, exclamation mark, question mark, newline; sentence pause (~130 ms).
    SentenceEnd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextChunk {
    pub text: String,
    pub boundary: ChunkBoundary,
}

/// Normalize raw TTS input text for clean phonemization in German, English, and other languages.
pub fn normalize_text(raw: &str, iso3_lang: &str) -> String {
    let spaced = tts_normalizer::cleanup::normalize_unicode_spaces(raw);
    let no_invis: String = spaced
        .chars()
        .filter(|&ch| !tts_normalizer::cleanup::is_invisible_or_control(ch))
        .collect();
    let prefer_latin = !matches!(iso3_lang, "hin" | "jpn" | "zho");
    let deconfusable =
        tts_normalizer::cleanup::normalize_unicode_confusables(&no_invis, prefer_latin);
    let cleaned = tts_normalizer::cleanup::compose_latin_nfc(&deconfusable);
    let lang_handler =
        tts_normalizer::Language::from_code(iso3_lang).map(tts_normalizer::builtin_language);
    let cased = tts_normalizer::cleanup::lowercase_all_caps_lines(&cleaned, |tok| {
        matches!(
            tok,
            "USD" | "EUR" | "GBP" | "CHF" | "MXN" | "JPY" | "CAD" | "AUD" | "BRL"
                | "CPU" | "GPU" | "TPU" | "USB" | "URL" | "USA" | "IBM" | "AMD"
                | "API" | "CLI" | "SDK" | "SLA" | "SSO" | "MFA" | "OTP" | "NFC" | "LTE"
        ) || lang_handler
            .as_ref()
            .is_some_and(|h| h.is_curated_spell_acronym(tok))
    });
    let mut s = cased
        .replace(['\u{201E}', '\u{201C}', '\u{201D}', '«', '»'], "\"")
        .replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{2212}', '\u{2010}', '\u{2011}', '\u{2012}', '\u{FE63}', '\u{FF0D}'], "-")
        .replace("...", "…");
    s = normalize_kokoro_dashes(&s);

    s = normalize_currency_and_separators_for_phonemizer(&s, iso3_lang);

    if iso3_lang == "deu" {
        s = expand_german_abbreviations(&s);
        s = s
            .replace('€', " Euro ")
            .replace('%', " Prozent ")
            .replace('&', " und ");
    } else if iso3_lang == "eng" {
        s = expand_english_abbreviations(&s);
        s = s
            .replace('$', " dollars ")
            .replace('€', " euros ")
            .replace('%', " percent ")
            .replace('&', " and ");
    }

    // Collapse multiple spaces while preserving newlines as sentence boundaries.
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    for ch in s.chars() {
        if ch == '\n' || ch == '\r' {
            if !out.ends_with('\n') && !out.is_empty() {
                if out.ends_with(' ') {
                    out.pop();
                }
                out.push('\n');
            }
            prev_space = false;
        } else if ch.is_whitespace() {
            if !prev_space && !out.is_empty() && !out.ends_with('\n') {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out.trim().to_string()
}

fn normalize_kokoro_dashes(input: &str) -> String {
    if !input.contains('\u{2013}')
        && !input.contains('\u{2014}')
        && !input.contains('\u{2015}')
        && !input.contains('\u{FE58}')
    {
        return input.to_string();
    }
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len() + 8);
    for (i, &ch) in chars.iter().enumerate() {
        if matches!(ch, '\u{2013}' | '\u{2014}' | '\u{2015}' | '\u{FE58}') {
            let prev_not_alnum = i == 0 || !chars[i - 1].is_alphanumeric();
            let tight_digit = i + 1 < chars.len() && chars[i + 1].is_ascii_digit();
            if prev_not_alnum && tight_digit {
                out.push('-');
            } else {
                out.push_str(" - ");
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn expand_german_abbreviations(input: &str) -> String {
    let replacements = [
        ("z. B.", "zum Beispiel"),
        ("z.B.", "zum Beispiel"),
        ("u. a.", "unter anderem"),
        ("u.a.", "unter anderem"),
        ("d. h.", "das heißt"),
        ("d.h.", "das heißt"),
        ("usw.", "und so weiter"),
        ("bzw.", "beziehungsweise"),
        ("ca.", "circa"),
        ("Nr.", "Nummer"),
        ("Dr.", "Doktor"),
        ("Prof.", "Professor"),
    ];
    let mut out = input.to_string();
    for (abbr, full) in replacements {
        out = out.replace(abbr, full);
    }
    out
}

fn expand_english_abbreviations(input: &str) -> String {
    let replacements = [
        ("e.g.", "for example"),
        ("i.e.", "that is"),
        ("etc.", "etcetera"),
        ("Mr.", "Mister"),
        ("Mrs.", "Missus"),
        ("Ms.", "Miz"),
        ("Dr.", "Doctor"),
        ("Prof.", "Professor"),
    ];
    let mut out = input.to_string();
    for (abbr, full) in replacements {
        out = out.replace(abbr, full);
    }
    out
}

/// Adaptive chunker:
/// - Keeps the **first chunk** compact (`first_max_chars`, e.g., 110 chars) so TTFA is minimal.
/// - Packs subsequent chunks larger (`next_max_chars`, e.g., 260 chars) for prosody & throughput.
pub fn adaptive_chunk_text(
    normalized: &str,
    first_max_chars: usize,
    next_max_chars: usize,
) -> Vec<TextChunk> {
    if normalized.is_empty() {
        return Vec::new();
    }

    let sentences = split_sentences(normalized);
    let mut chunks = Vec::new();
    let mut is_first = true;

    let mut current = String::new();
    let mut current_boundary = ChunkBoundary::SentenceEnd;

    for (sent_text, sent_boundary) in sentences {
        let limit = if is_first {
            first_max_chars.max(40)
        } else {
            next_max_chars.max(80)
        };

        if sent_text.chars().count() > limit {
            if !current.is_empty() {
                chunks.push(TextChunk {
                    text: std::mem::take(&mut current),
                    boundary: current_boundary,
                });
                is_first = false;
            }
            let sub_limit = if is_first {
                first_max_chars.max(40)
            } else {
                next_max_chars.max(80)
            };
            let sub_chunks = split_long_sentence(
                &sent_text,
                sent_boundary,
                sub_limit,
                next_max_chars.max(80),
            );
            for sub in sub_chunks {
                chunks.push(sub);
                is_first = false;
            }
            continue;
        }

        if current.is_empty() {
            current = sent_text;
            current_boundary = sent_boundary;
        } else {
            let combined_len = current.chars().count() + 1 + sent_text.chars().count();
            if combined_len <= limit && !is_first {
                current.push(' ');
                current.push_str(&sent_text);
                current_boundary = sent_boundary;
            } else {
                chunks.push(TextChunk {
                    text: std::mem::take(&mut current),
                    boundary: current_boundary,
                });
                is_first = false;
                current = sent_text;
                current_boundary = sent_boundary;
            }
        }
    }

    if !current.is_empty() {
        chunks.push(TextChunk {
            text: current,
            boundary: current_boundary,
        });
    }

    chunks
}

fn split_sentences(text: &str) -> Vec<(String, ChunkBoundary)> {
    let mut result = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '\n' {
            let trimmed = buf.trim().to_string();
            if !trimmed.is_empty() {
                result.push((trimmed, ChunkBoundary::SentenceEnd));
            }
            buf.clear();
            i += 1;
            continue;
        }

        buf.push(ch);
        let is_term = matches!(ch, '.' | '!' | '?' | '…' | '。' | '！' | '？' | '।');
        if is_term {
            let next_is_space_or_end = i + 1 >= chars.len() || chars[i + 1].is_whitespace();
            // Avoid splitting decimals like "3.14"
            let prev_is_digit = i > 0 && chars[i - 1].is_ascii_digit();
            let next_is_digit = i + 1 < chars.len() && chars[i + 1].is_ascii_digit();
            if next_is_space_or_end && !(ch == '.' && prev_is_digit && next_is_digit) {
                let trimmed = buf.trim().to_string();
                if !trimmed.is_empty() {
                    result.push((trimmed, ChunkBoundary::SentenceEnd));
                }
                buf.clear();
            }
        }
        i += 1;
    }

    let trimmed = buf.trim().to_string();
    if !trimmed.is_empty() {
        result.push((trimmed, ChunkBoundary::SentenceEnd));
    }
    result
}

fn split_long_sentence(
    sentence: &str,
    final_boundary: ChunkBoundary,
    first_max_chars: usize,
    next_max_chars: usize,
) -> Vec<TextChunk> {
    let mut out = Vec::new();
    let mut remaining = sentence.trim();
    let mut is_first_piece = true;

    while {
        let limit = if is_first_piece {
            first_max_chars
        } else {
            next_max_chars
        };
        remaining.chars().count() > limit
    } {
        let max_chars = if is_first_piece {
            first_max_chars
        } else {
            next_max_chars
        };
        // Prefer clause punctuation (comma, semicolon, colon) within [max_chars/3 .. max_chars]
        let mut split_byte = None;
        let mut boundary = ChunkBoundary::ClauseBreak;
        let min_pos = max_chars / 3;

        let chars: Vec<char> = remaining.chars().collect();
        for (char_idx, (byte_idx, ch)) in remaining.char_indices().enumerate() {
            if char_idx > max_chars {
                break;
            }
            if char_idx >= min_pos && matches!(ch, ',' | ';' | ':' | '、' | '，') {
                let prev_digit = char_idx > 0 && chars[char_idx - 1].is_ascii_digit();
                let next_digit =
                    char_idx + 1 < chars.len() && chars[char_idx + 1].is_ascii_digit();
                if matches!(ch, ',' | ':') && prev_digit && next_digit {
                    continue;
                }
                split_byte = Some(byte_idx + ch.len_utf8());
                boundary = ChunkBoundary::ClauseBreak;
            }
        }

        // Fallback to word boundary
        if split_byte.is_none() {
            for (char_idx, (byte_idx, ch)) in remaining.char_indices().enumerate() {
                if char_idx > max_chars {
                    break;
                }
                if ch.is_whitespace() && char_idx >= min_pos {
                    split_byte = Some(byte_idx);
                    boundary = ChunkBoundary::HardSplit;
                }
            }
        }

        // Last-resort character split
        let idx = split_byte.unwrap_or_else(|| {
            boundary = ChunkBoundary::HardSplit;
            remaining
                .char_indices()
                .nth(max_chars)
                .map(|(b, _)| b)
                .unwrap_or(remaining.len())
        });

        let piece = remaining[..idx].trim();
        if !piece.is_empty() {
            out.push(TextChunk {
                text: piece.to_string(),
                boundary,
            });
            is_first_piece = false;
        }
        remaining = remaining[idx..].trim();
    }

    if !remaining.is_empty() {
        out.push(TextChunk {
            text: remaining.to_string(),
            boundary: final_boundary,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_german_abbreviations_and_symbols() {
        let out = normalize_text("Dr. Müller zahlt z. B. 50€ & 10%.", "deu");
        assert!(out.contains("Doktor Müller"));
        assert!(out.contains("zum Beispiel"));
        assert!(out.contains("Euro"));
        assert!(out.contains("Prozent"));
        assert!(out.contains("und"));
        assert_eq!(
            normalize_text("einen realen Absturz von \u{2212}93 %", "deu"),
            "einen realen Absturz von -93 Prozent"
        );
    }

    #[test]
    fn adaptive_chunker_keeps_first_chunk_compact() {
        let text = "Dies ist ein kurzer erster Satz. Hier folgt ein deutlich längerer zweiter Satz mit vielen Wörtern, der gut in den zweiten Block passt. Und noch ein dritter Satz am Ende!";
        let chunks = adaptive_chunk_text(text, 100, 250);
        assert!(chunks.len() >= 2);
        assert!(chunks[0].text.chars().count() <= 100);
        assert_eq!(chunks[0].boundary, ChunkBoundary::SentenceEnd);
    }

    #[test]
    fn splits_overlong_sentence_on_clause_boundary() {
        let text = "Dies ist ein extrem langer Satz ohne Punkt, der aber mehrere Kommas enthält, damit die Engine trotzdem schnell starten kann, ohne merkliche Pausen zu erzeugen.";
        let chunks = adaptive_chunk_text(text, 70, 120);
        assert!(chunks.len() >= 2);
        assert!(chunks.iter().all(|c| c.text.chars().count() <= 120));
    }

    #[test]
    fn intact_sentence_under_320_chars_is_not_split() {
        let text = "Wenn ein normaler Satz mit einem Komma vorgelesen wird, bleibt er für natürliche Betonung und ohne Pausen mitten im Satz ein einziger Block.";
        let chunks = adaptive_chunk_text(text, 320, 320);
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].text, text);
        assert_eq!(chunks[0].boundary, ChunkBoundary::SentenceEnd);
    }

    #[test]
    fn reorders_prefix_currencies_for_kokoro() {
        assert_eq!(
            normalize_text("The salary is $16,500 or $2.5 million.", "eng"),
            "The salary is 16,500 dollars or 2.5 million dollars."
        );
        assert_eq!(
            normalize_text("Das Gehalt liegt bei €64.441 im Jahr.", "deu"),
            "Das Gehalt liegt bei 64.441 Euro im Jahr."
        );
    }

    #[test]
    fn split_long_sentence_never_splits_numeric_commas() {
        let text = "This very long sentence talks about approximately 16,500 households without any other comma before the number so it must not split inside the number";
        let chunks = adaptive_chunk_text(text, 55, 65);
        assert!(chunks.len() >= 2);
        assert!(
            chunks.iter().any(|c| c.text.contains("16,500")),
            "number 16,500 was split across chunks: {chunks:?}"
        );
    }

    #[test]
    fn kokoro_normalizes_nfd_spanish_and_unicode_spaces_language_independently() {
        let nfd = "muchos\u{202F}an\u{0303}os,\u{2009}li\u{0301}quido\u{00AD}s\u{200B} y fabricacio\u{0301}n";
        let out = normalize_text(nfd, "spa");
        assert_eq!(out, "muchos años, líquidos y fabricación");
        assert!(!out.contains('\u{202F}'));
        assert!(!out.contains('\u{00AD}'));
        assert!(!out.contains('\u{200B}'));
    }

    #[test]
    fn kokoro_folds_homoglyphs_and_variation_selectors_in_german_and_preserves_cjk() {
        let obfuscated = "Insight 1: Der K\u{03BF}ll\u{0430}\u{0440}\u{0455} des Lohn-\u{0391}rbeit\u{0455}-\u{039D}\u{0435}\u{0445}us und d\u{0456}\u{0435} Deflation \u{0397}ist\u{03BF}risch basierte d\u{0456}\u{0435} Ök\u{043E}n\u{03BF}mie auf d\u{0435}r \u{039A}napph\u{0435}\u{0456}t menschlich\u{0435}r \u{0410}rbeit\u{0455}z\u{0435}\u{0456}t.\u{FE07}";
        let out = normalize_text(obfuscated, "deu");
        assert_eq!(
            out,
            "Insight 1: Der Kollaps des Lohn-Arbeits-Nexus und die Deflation Historisch basierte die Ökonomie auf der Knappheit menschlicher Arbeitszeit."
        );
        assert!(!out.contains('\u{FE07}'));

        // Non-Latin Kokoro languages preserve native scripts & CJK punctuation while folding fullwidth ASCII
        let ja = "Ｔｅｓｔ １２！日本語テスト？";
        assert_eq!(normalize_text(ja, "jpn"), "Test 12！日本語テスト？");
        let zh = "ＡＢＣ，你好！";
        assert_eq!(normalize_text(zh, "zho"), "ABC，你好！");
        let hi = "नमस्ते 𝐈𝐧𝐝𝐢𝐚।";
        assert_eq!(normalize_text(hi, "hin"), "नमस्ते India।");
    }

    #[test]
    fn kokoro_lowercases_all_caps_headings_and_preserves_acronyms() {
        assert_eq!(
            normalize_text("PRAXIS-TEIL: WAS KANN EIN MENSCH JETZT TUN?", "deu"),
            "praxis-teil: was kann ein mensch jetzt tun?"
        );
        assert_eq!(
            normalize_text("ΕΗRLІCНЕ UΝЅΙСΗΕRНЕІТ UND ОFFΕΝΕ FRAGЕΝ", "deu"),
            "ehrliche unsicherheit und offene fragen"
        );
        assert_eq!(
            normalize_text("WAS IST KI?\nNormaler Satz.", "deu"),
            "was ist KI?\nNormaler Satz."
        );
        assert_eq!(normalize_text("PDF", "deu"), "PDF");
        assert_eq!(
            normalize_text(
                "Das Terminal blinkte. ZUGRIFF VERWEIGERT, BITTE JETZT EINGEBEN!",
                "deu"
            ),
            "Das Terminal blinkte. zugriff verweigert, bitte jetzt eingeben!"
        );
        assert_eq!(
            normalize_text("Er rief: „LAUFT SOFORT WEG, ES STÜRZT EIN!“", "deu"),
            "Er rief: \"lauft sofort weg, es stürzt ein!\""
        );
        assert_eq!(
            normalize_text("Er hat einen B. A. Abschluss.", "deu"),
            "Er hat einen B. A. Abschluss."
        );
    }
}
