use crate::config::NormalizerConfig;

/// Configuration for splitting normalized text into Pocket-TTS-safe chunks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkConfig {
    /// Target maximum characters for the first chunk (for fast time-to-first-audio).
    pub first_max_chars: usize,
    /// Target maximum characters for subsequent chunks.
    pub max_chars: usize,
    /// Maximum number of sentences packed into a single chunk.
    pub max_sentences: usize,
}

impl From<&NormalizerConfig> for ChunkConfig {
    fn from(cfg: &NormalizerConfig) -> Self {
        Self {
            first_max_chars: cfg.chunk_first_max_chars.max(40),
            max_chars: cfg.chunk_max_chars.max(60),
            max_sentences: cfg.chunk_max_sentences.max(1),
        }
    }
}

/// Splits already-normalized text into natural, Pocket-TTS-friendly chunks (typically 1-2
/// sentences, falling back cleanly to clause boundaries `, ; :` and word boundaries for long sentences).
pub fn chunk_text(normalized: &str, cfg: ChunkConfig) -> Vec<String> {
    let trimmed = normalized.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let sentences = split_sentences(trimmed);
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut current_sentences = 0usize;
    let mut is_first = true;

    for sent in sentences {
        let limit = if is_first {
            cfg.first_max_chars.max(40)
        } else {
            cfg.max_chars.max(60)
        };

        if sent.chars().count() > limit {
            if !current.is_empty() {
                chunks.push(std::mem::take(&mut current));
                current_sentences = 0;
                is_first = false;
            }
            let sub_limit = if is_first {
                cfg.first_max_chars.max(40)
            } else {
                cfg.max_chars.max(60)
            };
            let subs = split_long_sentence(&sent, sub_limit, cfg.max_chars.max(60));
            for sub in subs {
                chunks.push(sub);
                is_first = false;
            }
            continue;
        }

        if current.is_empty() {
            current = sent;
            current_sentences = 1;
        } else {
            let combined_chars = current.chars().count() + 1 + sent.chars().count();
            if !is_first
                && current_sentences < cfg.max_sentences.max(1)
                && combined_chars <= limit
            {
                current.push(' ');
                current.push_str(&sent);
                current_sentences += 1;
            } else {
                chunks.push(std::mem::take(&mut current));
                is_first = false;
                current = sent;
                current_sentences = 1;
            }
        }
    }

    if !current.is_empty() {
        chunks.push(current);
    }

    chunks
}

/// Abbreviation-safe sentence splitter.
/// Handles ellipsis `...`, `…`, decimal/dot numbers (if any remain), and common abbreviations.
pub fn split_sentences(text: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '\n' {
            let trimmed = buf.trim();
            if !trimmed.is_empty() {
                result.push(trimmed.to_string());
            }
            buf.clear();
            i += 1;
            continue;
        }

        buf.push(ch);

        // Consume consecutive dots (`...`) together so ellipsis doesn't split mid-dots.
        if ch == '.' {
            while i + 1 < chars.len() && chars[i + 1] == '.' {
                i += 1;
                buf.push('.');
            }
        }

        let is_term = matches!(ch, '.' | '!' | '?' | '…');
        if is_term {
            let next_is_space_or_end = i + 1 >= chars.len() || chars[i + 1].is_whitespace();
            let prev_is_digit = i > 0 && chars[i - 1].is_ascii_digit();
            let next_is_digit = i + 1 < chars.len() && chars[i + 1].is_ascii_digit();
            let is_abbr_dot = ch == '.' && ends_with_known_abbreviation(&buf);

            if next_is_space_or_end
                && !(ch == '.' && prev_is_digit && next_is_digit)
                && !is_abbr_dot
            {
                let trimmed = buf.trim();
                if !trimmed.is_empty() {
                    result.push(trimmed.to_string());
                }
                buf.clear();
            }
        }

        i += 1;
    }

    let trimmed = buf.trim();
    if !trimmed.is_empty() {
        result.push(trimmed.to_string());
    }
    result
}

fn ends_with_known_abbreviation(buf: &str) -> bool {
    let lower = buf.trim_end().to_ascii_lowercase();
    const ABBRS: &[&str] = &[
        "dr.", "prof.", "nr.", "str.", "ca.", "bzw.", "vgl.", "ggf.", "inkl.", "zzgl.", "mr.",
        "mrs.", "ms.", "st.", "sr.", "jr.", "e.g.", "i.e.", "z.b.", "u.a.", "d.h.", "av.",
        "p.ej.", "m.", "mme.", "mlle.", "dott.", "sig.", "avv.", "ing.", "sr.", "sra.",
    ];
    ABBRS.iter().any(|&a| {
        if let Some(prefix_len) = lower.len().checked_sub(a.len()) {
            lower.ends_with(a)
                && (prefix_len == 0
                    || !lower[..prefix_len]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric()))
        } else {
            false
        }
    })
}

fn split_long_sentence(sentence: &str, first_max_chars: usize, next_max_chars: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut remaining = sentence.trim();
    let mut is_first = true;

    while {
        let limit = if is_first {
            first_max_chars
        } else {
            next_max_chars
        };
        remaining.chars().count() > limit
    } {
        let max_chars = if is_first {
            first_max_chars
        } else {
            next_max_chars
        };
        let min_pos = max_chars / 3;
        let mut split_byte = None;

        // 1. Prefer clause punctuation (comma, semicolon, colon)
        let chars: Vec<char> = remaining.chars().collect();
        for (char_idx, (byte_idx, ch)) in remaining.char_indices().enumerate() {
            if char_idx > max_chars {
                break;
            }
            if char_idx >= min_pos && matches!(ch, ',' | ';' | ':') {
                let prev_digit = char_idx > 0 && chars[char_idx - 1].is_ascii_digit();
                let next_digit =
                    char_idx + 1 < chars.len() && chars[char_idx + 1].is_ascii_digit();
                if matches!(ch, ',' | ':') && prev_digit && next_digit {
                    continue;
                }
                split_byte = Some(byte_idx + ch.len_utf8());
            }
        }

        // 2. Fallback to word boundary
        if split_byte.is_none() {
            for (char_idx, (byte_idx, ch)) in remaining.char_indices().enumerate() {
                if char_idx > max_chars {
                    break;
                }
                if ch.is_whitespace() && char_idx >= min_pos {
                    split_byte = Some(byte_idx);
                }
            }
        }

        // 3. Last-resort character split
        let idx = split_byte.unwrap_or_else(|| {
            remaining
                .char_indices()
                .nth(max_chars)
                .map(|(b, _)| b)
                .unwrap_or(remaining.len())
        });

        let piece = remaining[..idx].trim();
        if !piece.is_empty() {
            out.push(piece.to_string());
            is_first = false;
        }
        remaining = remaining[idx..].trim();
    }

    if !remaining.is_empty() {
        out.push(remaining.to_string());
    }
    out
}
