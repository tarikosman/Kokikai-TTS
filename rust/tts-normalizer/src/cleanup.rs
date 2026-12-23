use std::sync::LazyLock;

use regex_lite::Regex;

use crate::config::EmojiStrategy;

static RE_KEYCAP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9#*]\u{FE0F}?\u{20E3}").expect("valid keycap regex"));
static RE_MD_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]]+)\]\((?:https?://|mailto:|/)[^)]*\)").expect("valid md link regex"));
static RE_MD_HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[ \t]{0,3}#{1,6}[ \t]+").expect("valid md heading regex"));
static RE_MD_BULLET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[ \t]*(?:[-*+]|\u{2022}|\u{25AA}|\u{25B8})[ \t]+").expect("valid md bullet regex"));
static RE_MULTI_SPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[ \t]{2,}").expect("valid multi space regex"));

/// Returns `true` for Unicode horizontal space characters that should normalize to ASCII `' '`.
pub fn is_unicode_horizontal_space(ch: char) -> bool {
    matches!(
        ch,
        '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
    )
}

/// Normalizes line endings (`\r\n` / `\r` / `\u{2028}` / `\u{2029}` / `\u{0085}` / `\u{000B}` / `\u{000C}` -> `\n`)
/// and Unicode horizontal spaces to ASCII `' '`.
pub fn normalize_unicode_spaces(input: &str) -> String {
    if !input.contains('\r')
        && !input.contains('\u{2028}')
        && !input.contains('\u{2029}')
        && !input.contains('\u{0085}')
        && !input.contains('\u{000B}')
        && !input.contains('\u{000C}')
        && !input.chars().any(is_unicode_horizontal_space)
    {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else if matches!(ch, '\u{2028}' | '\u{2029}' | '\u{0085}' | '\u{000B}' | '\u{000C}') {
            out.push('\n');
        } else if is_unicode_horizontal_space(ch) {
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

/// Composes decomposed Latin base + combining diacritic sequences into canonical NFC codepoints
/// without dropping any uncomposed characters.
pub fn compose_latin_nfc(input: &str) -> String {
    if !input.chars().any(|c| ('\u{0300}'..='\u{036F}').contains(&c)) {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(&comb) = chars.peek() {
            if let Some(composed) = compose_latin_pair(ch, comb) {
                chars.next();
                // Handle rare stacked combining marks if a second mark follows? Single pair suffices for standard Latin NFD,
                // and any remaining marks are preserved untouched on subsequent iterations.
                out.push(composed);
                continue;
            }
        }
        out.push(ch);
    }
    out
}

fn compose_latin_pair(base: char, comb: char) -> Option<char> {
    match comb {
        '\u{0301}' => match base {
            'A' => Some('Á'),
            'E' => Some('É'),
            'I' => Some('Í'),
            'O' => Some('Ó'),
            'U' => Some('Ú'),
            'Y' => Some('Ý'),
            'C' => Some('Ć'),
            'N' => Some('Ń'),
            'S' => Some('Ś'),
            'Z' => Some('Ź'),
            'a' => Some('á'),
            'e' => Some('é'),
            'i' => Some('í'),
            'o' => Some('ó'),
            'u' => Some('ú'),
            'y' => Some('ý'),
            'c' => Some('ć'),
            'n' => Some('ń'),
            's' => Some('ś'),
            'z' => Some('ź'),
            _ => None,
        },
        '\u{0300}' => match base {
            'A' => Some('À'),
            'E' => Some('È'),
            'I' => Some('Ì'),
            'O' => Some('Ò'),
            'U' => Some('Ù'),
            'a' => Some('à'),
            'e' => Some('è'),
            'i' => Some('ì'),
            'o' => Some('ò'),
            'u' => Some('ù'),
            _ => None,
        },
        '\u{0302}' => match base {
            'A' => Some('Â'),
            'E' => Some('Ê'),
            'I' => Some('Î'),
            'O' => Some('Ô'),
            'U' => Some('Û'),
            'a' => Some('â'),
            'e' => Some('ê'),
            'i' => Some('î'),
            'o' => Some('ô'),
            'u' => Some('û'),
            _ => None,
        },
        '\u{0303}' => match base {
            'A' => Some('Ã'),
            'N' => Some('Ñ'),
            'O' => Some('Õ'),
            'a' => Some('ã'),
            'n' => Some('ñ'),
            'o' => Some('õ'),
            _ => None,
        },
        '\u{0308}' => match base {
            'A' => Some('Ä'),
            'E' => Some('Ë'),
            'I' => Some('Ï'),
            'O' => Some('Ö'),
            'U' => Some('Ü'),
            'Y' => Some('Ÿ'),
            'a' => Some('ä'),
            'e' => Some('ë'),
            'i' => Some('ï'),
            'o' => Some('ö'),
            'u' => Some('ü'),
            'y' => Some('ÿ'),
            _ => None,
        },
        '\u{030A}' => match base {
            'A' => Some('Å'),
            'a' => Some('å'),
            _ => None,
        },
        '\u{0327}' => match base {
            'C' => Some('Ç'),
            'c' => Some('ç'),
            _ => None,
        },
        _ => None,
    }
}

/// Step 1: Unicode normalization, markup/emoji stripping, quote & dash cleanup.
pub fn pre_clean(raw: &str, emoji_strategy: EmojiStrategy) -> String {
    if raw.is_empty() {
        return String::new();
    }

    // 1. Normalize line endings / special spaces.
    let mut s = normalize_unicode_spaces(raw);

    // 2. Strip keycap emoji sequences BEFORE stripping FE0F/emojis so `1️⃣` leaves no stray `1`.
    if emoji_strategy == EmojiStrategy::Remove && s.contains('\u{20E3}') {
        s = RE_KEYCAP.replace_all(&s, " ").into_owned();
    }

    // 3. Strip invisible control chars, zero-width chars, and emojis.
    let mut filtered = String::with_capacity(s.len());
    for ch in s.chars() {
        if is_invisible_or_control(ch) {
            continue;
        }
        if emoji_strategy == EmojiStrategy::Remove && is_emoji_char(ch) {
            filtered.push(' ');
            continue;
        }
        match ch {
            // Normalize typographic single quotes/apostrophes to ASCII `'`.
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' | '\u{02B9}' | '\u{02BB}'
            | '\u{02BC}' | '\u{055A}' | '\u{2032}' | '\u{A78C}' | '\u{FF07}' => filtered.push('\''),
            // Strip double and angle quotation marks cleanly.
            '"' | '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' | '\u{00AB}' | '\u{00BB}'
            | '\u{2039}' | '\u{203A}' | '\u{02BA}' | '\u{02EE}' | '\u{FF02}' => {}
            // Normalize Unicode hyphen variants directly to ASCII `-`.
            '\u{058A}' | '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{FE63}' | '\u{FF0D}' => {
                filtered.push('-')
            }
            // Normalize horizontal bar, small/two/three em-dashes to em-dash.
            '\u{2015}' | '\u{2E3A}' | '\u{2E3B}' | '\u{FE58}' => filtered.push('\u{2014}'),
            // Decorative bullet characters (incl. hyphen bullet U+2043) anywhere.
            '\u{2022}' | '\u{2043}' | '\u{25AA}' | '\u{25B8}' | '\u{25CF}' | '\u{25CB}' => {
                filtered.push(' ');
            }
            _ => filtered.push(ch),
        }
    }

    // 4. Fold Unicode confusables/homoglyphs (math alphanumerics, ligatures, Cyrillic/Greek lookalikes).
    let deconfusable = normalize_unicode_confusables(&filtered, true);

    // 5. Compose decomposed Latin characters (NFD -> NFC).
    let nfc = compose_latin_nfc(&deconfusable);

    // 6. Strip Markdown syntax (`[text](url)`, headings, bullets, inline wrappers).
    let mut md_cleaned = RE_MD_LINK.replace_all(&nfc, "$1").into_owned();
    md_cleaned = RE_MD_HEADING.replace_all(&md_cleaned, "").into_owned();
    md_cleaned = RE_MD_BULLET.replace_all(&md_cleaned, "").into_owned();
    md_cleaned = md_cleaned
        .replace("**", "")
        .replace("__", "")
        .replace("~~", "")
        .replace('`', "");

    // Strip standalone markdown `*` emphasis while preserving standalone mathematical `3 * 4` if needed.
    md_cleaned = strip_markdown_emphasis_stars(&md_cleaned);

    // 7. Context-sensitive dash handling (`—`, `–`, spaced ` - `).
    normalize_dashes_contextually(&md_cleaned)
}

/// Converts lines (or embedded sentences inside mixed-case lines) that consist
/// exclusively of uppercase letters (ignoring digits, whitespace, and punctuation)
/// to lowercase so TTS engines pronounce ALL-CAPS headings, shouts, and system
/// messages naturally instead of spelling words out or distorting prosody.
///
/// - Full ALL-CAPS lines require at least 2 cased words and 6 uppercase letters.
/// - Embedded ALL-CAPS sentences in mixed-case lines must end with sentence
///   punctuation (`.`, `!`, `?`, `…`) and contain at least 3 cased words and
///   8 uppercase letters so abbreviations like `"B. A."` stay untouched.
/// - `preserve_token` lets callers keep known uppercase acronyms (e.g. `KI`, `EU`,
///   `TTS`, `API`, `USD`) unchanged.
pub fn lowercase_all_caps_lines<F>(input: &str, mut preserve_token: F) -> String
where
    F: FnMut(&str) -> bool,
{
    if input.is_empty() {
        return String::new();
    }

    let mut out = String::with_capacity(input.len());
    for (idx, line) in input.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }

        let (has_lower, upper_count, word_count) = analyze_caps_segment(line);
        if !has_lower && word_count >= 2 && upper_count >= 6 {
            lowercase_segment_preserving(line, &mut out, &mut preserve_token);
            continue;
        }

        if !has_lower {
            out.push_str(line);
            continue;
        }

        // Mixed-case line: check individual sentence segments (and quote clauses after `:`).
        let mut start = 0usize;
        let bytes = line.as_bytes();
        let mut chars = line.char_indices().peekable();
        while let Some((byte_idx, ch)) = chars.next() {
            let is_term = matches!(ch, '.' | '!' | '?' | '…');
            let is_quote_colon = ch == ':'
                && !(byte_idx > 0
                    && bytes[byte_idx - 1].is_ascii_digit()
                    && chars.peek().is_some_and(|&(_, next)| next.is_ascii_digit()));

            if is_term {
                let mut end = byte_idx + ch.len_utf8();
                // Include trailing closing quotes/brackets with the sentence.
                while let Some(&(next_idx, next_ch)) = chars.peek() {
                    if is_closing_quote_or_paren(next_ch) {
                        end = next_idx + next_ch.len_utf8();
                        chars.next();
                    } else {
                        break;
                    }
                }
                let seg = &line[start..end];
                push_maybe_lowercased_sentence(seg, &mut out, &mut preserve_token);
                start = end;
            } else if is_quote_colon {
                let end = byte_idx + ch.len_utf8();
                out.push_str(&line[start..end]);
                start = end;
            }
        }
        if start < line.len() {
            let seg = &line[start..];
            push_maybe_lowercased_sentence(seg, &mut out, &mut preserve_token);
        }
    }

    out
}

fn analyze_caps_segment(segment: &str) -> (bool, usize, usize) {
    let mut has_lower = false;
    let mut upper_count = 0usize;
    let mut word_count = 0usize;
    let mut cur_word_len = 0usize;
    let mut cur_word_has_upper = false;

    for ch in segment.chars() {
        if ch.is_lowercase() {
            has_lower = true;
            break;
        }
        if ch.is_alphabetic() {
            cur_word_len += 1;
            if ch.is_uppercase() {
                upper_count += 1;
                cur_word_has_upper = true;
            }
        } else if cur_word_len > 0 {
            if cur_word_has_upper {
                word_count += 1;
            }
            cur_word_len = 0;
            cur_word_has_upper = false;
        }
    }
    if !has_lower && cur_word_len > 0 && cur_word_has_upper {
        word_count += 1;
    }

    (has_lower, upper_count, word_count)
}

fn is_closing_quote_or_paren(ch: char) -> bool {
    matches!(
        ch,
        '"' | '\'' | '\u{201C}' | '\u{201D}' | '\u{2018}' | '\u{2019}' | '\u{00BB}' | '\u{203A}'
            | ')' | ']'
    )
}

fn ends_with_sentence_terminator(segment: &str) -> bool {
    let trimmed = segment
        .trim_end_matches(|c: char| c.is_whitespace() || is_closing_quote_or_paren(c));
    trimmed
        .chars()
        .next_back()
        .is_some_and(|c| matches!(c, '.' | '!' | '?' | '…'))
}

fn push_maybe_lowercased_sentence<F>(segment: &str, out: &mut String, preserve_token: &mut F)
where
    F: FnMut(&str) -> bool,
{
    let (has_lower, upper_count, word_count) = analyze_caps_segment(segment);
    if !has_lower && word_count >= 3 && upper_count >= 8 && ends_with_sentence_terminator(segment) {
        lowercase_segment_preserving(segment, out, preserve_token);
    } else {
        out.push_str(segment);
    }
}

fn lowercase_segment_preserving<F>(segment: &str, out: &mut String, preserve_token: &mut F)
where
    F: FnMut(&str) -> bool,
{
    let mut tok = String::new();
    for ch in segment.chars() {
        if ch.is_alphabetic() {
            tok.push(ch);
        } else {
            if !tok.is_empty() {
                if preserve_token(&tok) {
                    out.push_str(&tok);
                } else {
                    for lc in tok.chars().flat_map(|c| c.to_lowercase()) {
                        out.push(lc);
                    }
                }
                tok.clear();
            }
            out.push(ch);
        }
    }
    if !tok.is_empty() {
        if preserve_token(&tok) {
            out.push_str(&tok);
        } else {
            for lc in tok.chars().flat_map(|c| c.to_lowercase()) {
                out.push(lc);
            }
        }
    }
}

fn strip_markdown_emphasis_stars(input: &str) -> String {
    if !input.contains('*') {
        return input.to_string();
    }
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    for (i, &ch) in chars.iter().enumerate() {
        if ch == '*' {
            let prev_digit = i > 0 && chars[i - 1].is_ascii_digit();
            let next_digit = i + 1 < chars.len() && chars[i + 1].is_ascii_digit();
            if prev_digit && next_digit {
                out.push('*');
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn is_currency_prefix_at(chars: &[char], idx: usize) -> bool {
    if idx >= chars.len() {
        return false;
    }
    if matches!(chars[idx], '€' | '$' | '£' | '¥') {
        let mut p = idx + 1;
        while p < chars.len() && chars[p] == ' ' {
            p += 1;
        }
        return p < chars.len() && chars[p].is_ascii_digit();
    }
    if idx + 1 < chars.len() && chars[idx] == 'R' && chars[idx + 1] == '$' {
        let mut p = idx + 2;
        while p < chars.len() && chars[p] == ' ' {
            p += 1;
        }
        return p < chars.len() && chars[p].is_ascii_digit();
    }
    // Check 3-letter uppercase ISO currency code followed by space + digit (`CHF 120`, `USD 100`)
    if idx + 3 < chars.len() {
        let code: String = chars[idx..idx + 3].iter().collect();
        if matches!(
            code.as_str(),
            "USD" | "EUR" | "GBP" | "CHF" | "MXN" | "JPY" | "CAD" | "AUD" | "BRL"
        ) {
            let mut p = idx + 3;
            if p < chars.len() && chars[p] == ' ' {
                while p < chars.len() && chars[p] == ' ' {
                    p += 1;
                }
                return p < chars.len() && chars[p].is_ascii_digit();
            }
        }
    }
    false
}

fn is_roman_char(ch: char) -> bool {
    matches!(ch, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M')
}

fn normalize_dashes_contextually(input: &str) -> String {
    if !input.contains('\u{2013}')
        && !input.contains('\u{2014}')
        && !input.contains('\u{2212}')
        && !input.contains(" - ")
    {
        return input.to_string();
    }

    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len() + 8);
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];

        // Mathematical minus sign `−` (U+2212)
        if ch == '\u{2212}' {
            let prev_non_space = (0..i).rev().find(|&j| chars[j] != ' ');
            let next_non_space = ((i + 1)..chars.len()).find(|&j| chars[j] != ' ');
            let is_binary_subtraction = match (prev_non_space, next_non_space) {
                (Some(p), Some(n)) => chars[p].is_ascii_digit() && chars[n].is_ascii_digit(),
                _ => false,
            };
            if is_binary_subtraction {
                // Keep `−` so Step 5b verbalizes it as `minus` (e.g. `10 − 5` -> `zehn minus fünf`).
                out.push(ch);
                i += 1;
                continue;
            }
            let can_take_unary_sign = i == 0
                || (!chars[i - 1].is_alphanumeric() && !matches!(chars[i - 1], '.' | ','));
            if can_take_unary_sign {
                if let Some(n) = next_non_space {
                    if chars[n].is_ascii_digit() || is_currency_prefix_at(&chars, n) {
                        out.push('-');
                        i = n;
                        continue;
                    }
                }
            }
            out.push(ch);
            i += 1;
            continue;
        }

        if matches!(ch, '\u{2013}' | '\u{2014}') {
            // 1. Swiss currency notation `120.–` or `120.—`
            let prev_is_dot_after_digit =
                i >= 2 && chars[i - 1] == '.' && chars[i - 2].is_ascii_digit();
            if prev_is_dot_after_digit {
                out.push(ch);
                i += 1;
                continue;
            }

            // 2. Numeric range `10–15`, `10 – 15`, or signed range `-10–-5` / `−10–−5`
            let prev_non_space = (0..i).rev().find(|&j| chars[j] != ' ');
            let next_non_space = ((i + 1)..chars.len()).find(|&j| chars[j] != ' ');
            let is_numeric_range = match (prev_non_space, next_non_space) {
                (Some(p), Some(n)) if chars[p].is_ascii_digit() => {
                    chars[n].is_ascii_digit()
                        || (matches!(chars[n], '-' | '\u{2212}')
                            && n + 1 < chars.len()
                            && chars[n + 1].is_ascii_digit())
                }
                _ => false,
            };
            if is_numeric_range {
                out.push(ch);
                i += 1;
                continue;
            }

            // 3. Roman numeral range `I.–XXI.` or `I–V`
            let prev_is_roman = (i >= 2 && chars[i - 1] == '.' && is_roman_char(chars[i - 2]))
                || (i >= 1 && is_roman_char(chars[i - 1]));
            if prev_is_roman && next_non_space.is_some_and(|n| is_roman_char(chars[n])) {
                out.push(ch);
                i += 1;
                continue;
            }

            // 4. Unary negative sign tightly preceding a digit or currency (`–93 %`, `–5 °C`, `–$50`, `(–5)`)
            let can_take_unary_sign = i == 0
                || (!chars[i - 1].is_alphanumeric() && !matches!(chars[i - 1], '.' | ','));
            if can_take_unary_sign
                && i + 1 < chars.len()
                && (chars[i + 1].is_ascii_digit() || is_currency_prefix_at(&chars, i + 1))
            {
                out.push('-');
                i += 1;
                continue;
            }

            // 5. Word-attached en-dash compound (`E–Mail`, `U–Bahn`)
            if ch == '\u{2013}'
                && i > 0
                && chars[i - 1].is_alphabetic()
                && i + 1 < chars.len()
                && chars[i + 1].is_alphabetic()
            {
                out.push('-');
                i += 1;
                continue;
            }

            // 6. Otherwise convert pause dash to `, `
            if !out.ends_with(',') && !out.ends_with(", ") && !out.trim().is_empty() {
                if out.ends_with(' ') {
                    out.pop();
                }
                out.push_str(", ");
            } else if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            while i + 1 < chars.len() && chars[i + 1] == ' ' {
                i += 1;
            }
            i += 1;
            continue;
        }

        // Spaced ASCII hyphen `" - "` between non-digits -> pause comma
        if ch == '-'
            && i > 0
            && chars[i - 1] == ' '
            && i + 1 < chars.len()
            && chars[i + 1] == ' '
        {
            let prev_non_space = (0..i).rev().find(|&j| chars[j] != ' ');
            let next_non_space = ((i + 1)..chars.len()).find(|&j| chars[j] != ' ');
            let is_numeric_range = match (prev_non_space, next_non_space) {
                (Some(p), Some(n)) => chars[p].is_ascii_digit() && chars[n].is_ascii_digit(),
                _ => false,
            };
            if !is_numeric_range {
                if out.ends_with(' ') {
                    out.pop();
                }
                if !out.ends_with(',') && !out.is_empty() {
                    out.push_str(", ");
                } else if !out.is_empty() {
                    out.push(' ');
                }
                i += 2; // skip '-' and following space
                continue;
            }
        }

        out.push(ch);
        i += 1;
    }

    out
}

pub fn is_invisible_or_control(ch: char) -> bool {
    if matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{17B4}'
            | '\u{17B5}'
            | '\u{1806}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFC}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    ) {
        return true;
    }
    if ch.is_control() && ch != '\n' && ch != '\t' {
        return true;
    }
    false
}

/// Folds Unicode confusables and homoglyphs (Mathematical Alphanumerics, Letterlike symbols,
/// Fullwidth ASCII alphanumerics, typographic Latin ligatures, and context-aware
/// Cyrillic/Greek/Armenian Latin lookalikes) into canonical Latin/ASCII characters.
pub fn normalize_unicode_confusables(input: &str, prefer_latin: bool) -> String {
    if input.is_ascii() {
        return input.to_string();
    }

    // Pass 1: Unconditional compatibility folding.
    let mut pass1 = String::with_capacity(input.len());
    let mut has_other_script = false;

    for ch in input.chars() {
        if let Some(folded) = fold_unconditional_confusable(ch) {
            pass1.push_str(folded);
        } else if let Some(punct) = fold_punctuation_confusable(ch, prefer_latin) {
            pass1.push(punct);
        } else if let Some(math_ascii) = fold_math_alphanumeric_or_fullwidth(ch) {
            pass1.push(math_ascii);
        } else {
            if is_cyrillic_letter(ch) || is_greek_letter(ch) || is_armenian_letter(ch) {
                has_other_script = true;
            }
            pass1.push(ch);
        }
    }

    if !has_other_script {
        return pass1;
    }

    // Pass 2: Context-aware Cyrillic/Greek/Armenian homoglyph folding.
    let mut total_latin = 0usize;
    let mut total_non_homoglyph_other = 0usize;
    for ch in pass1.chars() {
        if is_latin_letter(ch) {
            total_latin += 1;
        } else if (is_cyrillic_letter(ch) || is_greek_letter(ch) || is_armenian_letter(ch))
            && strict_latin_homoglyph(ch).is_none()
        {
            total_non_homoglyph_other += 1;
        }
    }

    let allow_pure_homoglyph_words =
        total_latin > total_non_homoglyph_other || (prefer_latin && total_non_homoglyph_other == 0);

    let mut out = String::with_capacity(pass1.len());
    let mut word_buf = String::new();

    for ch in pass1.chars() {
        if is_word_char_for_confusables(ch) {
            word_buf.push(ch);
        } else {
            if !word_buf.is_empty() {
                fold_confusable_word(&word_buf, allow_pure_homoglyph_words, &mut out);
                word_buf.clear();
            }
            out.push(ch);
        }
    }
    if !word_buf.is_empty() {
        fold_confusable_word(&word_buf, allow_pure_homoglyph_words, &mut out);
    }

    out
}

fn is_word_char_for_confusables(ch: char) -> bool {
    ch.is_alphabetic() || ('\u{0300}'..='\u{036F}').contains(&ch)
}

fn fold_confusable_word(word: &str, allow_pure_homoglyph_words: bool, out: &mut String) {
    let mut has_latin = false;
    let mut has_cyrillic = false;
    let mut has_greek = false;
    let mut has_armenian = false;
    let mut has_strict = false;
    let mut all_alpha_strict = true;
    let mut has_alpha = false;

    for ch in word.chars() {
        if is_latin_letter(ch) {
            has_latin = true;
        } else if is_cyrillic_letter(ch) {
            has_cyrillic = true;
        } else if is_greek_letter(ch) {
            has_greek = true;
        } else if is_armenian_letter(ch) {
            has_armenian = true;
        }
        if ch.is_alphabetic() {
            has_alpha = true;
            if strict_latin_homoglyph(ch).is_some() {
                has_strict = true;
            } else {
                all_alpha_strict = false;
            }
        }
    }

    let script_mix = (has_cyrillic as u8 + has_greek as u8 + has_armenian as u8) >= 2;
    let all_strict = has_alpha && has_strict && all_alpha_strict;

    if has_latin || script_mix {
        for ch in word.chars() {
            let mapped = strict_latin_homoglyph(ch)
                .or_else(|| soft_latin_homoglyph(ch))
                .unwrap_or(ch);
            out.push(mapped);
        }
    } else if all_strict && allow_pure_homoglyph_words {
        for ch in word.chars() {
            out.push(strict_latin_homoglyph(ch).unwrap_or(ch));
        }
    } else {
        out.push_str(word);
    }
}

fn fold_unconditional_confusable(ch: char) -> Option<&'static str> {
    match ch {
        '\u{FB00}' => Some("ff"),
        '\u{FB01}' => Some("fi"),
        '\u{FB02}' => Some("fl"),
        '\u{FB03}' => Some("ffi"),
        '\u{FB04}' => Some("ffl"),
        '\u{FB05}' | '\u{FB06}' => Some("st"),
        '\u{0132}' => Some("IJ"),
        '\u{0133}' => Some("ij"),
        '\u{017F}' => Some("s"),
        '\u{0261}' => Some("g"),
        _ => None,
    }
}

fn fold_punctuation_confusable(ch: char, prefer_latin: bool) -> Option<char> {
    let mapped = match ch {
        // Hyphens & dashes
        '\u{058A}' => '-',
        '\u{2E3A}' | '\u{2E3B}' => '\u{2014}',
        // Semicolon, colon, period, comma, exclamation, question
        '\u{037E}' | '\u{FE54}' => ';',
        '\u{0589}' | '\u{2236}' | '\u{A789}' | '\u{FE55}' => ':',
        '\u{2024}' | '\u{FE52}' => '.',
        '\u{FE50}' => ',',
        '\u{01C3}' | '\u{FE57}' => '!',
        '\u{FE56}' => '?',
        // Slashes
        '\u{2044}' | '\u{2215}' | '\u{29F8}' => '/',
        // Apostrophe / single quote variants
        '\u{201B}' | '\u{02B9}' | '\u{02BB}' | '\u{055A}' | '\u{A78C}' | '\u{FF07}' => '\'',
        // Double / angle quote variants (stripped later by pre_clean or Kokoro quote handling)
        '\u{201F}' | '\u{2039}' | '\u{203A}' | '\u{02BA}' | '\u{02EE}' | '\u{FF02}' => '"',
        _ => {
            if prefer_latin {
                return match ch {
                    '\u{FF01}' => Some('!'),
                    '\u{FF0C}' => Some(','),
                    '\u{FF0E}' => Some('.'),
                    '\u{FF1A}' => Some(':'),
                    '\u{FF1B}' => Some(';'),
                    '\u{FF1F}' => Some('?'),
                    '\u{FF08}' => Some('('),
                    '\u{FF09}' => Some(')'),
                    _ => None,
                };
            }
            return None;
        }
    };
    Some(mapped)
}

fn fold_math_alphanumeric_or_fullwidth(ch: char) -> Option<char> {
    let cp = ch as u32;
    if (0x1D400..=0x1D6A3).contains(&cp) && ch.is_alphabetic() {
        let off = (cp - 0x1D400) % 52;
        let asc = if off < 26 {
            b'A' + off as u8
        } else {
            b'a' + (off - 26) as u8
        };
        return Some(asc as char);
    }
    if (0x1D7CE..=0x1D7FF).contains(&cp) {
        let asc = b'0' + ((cp - 0x1D7CE) % 10) as u8;
        return Some(asc as char);
    }
    if (0xFF10..=0xFF19).contains(&cp) {
        return Some((b'0' + (cp - 0xFF10) as u8) as char);
    }
    if (0xFF21..=0xFF3A).contains(&cp) {
        return Some((b'A' + (cp - 0xFF21) as u8) as char);
    }
    if (0xFF41..=0xFF5A).contains(&cp) {
        return Some((b'a' + (cp - 0xFF41) as u8) as char);
    }
    match ch {
        '\u{2102}' | '\u{212D}' => Some('C'),
        '\u{210A}' => Some('g'),
        '\u{210B}' | '\u{210C}' | '\u{210D}' => Some('H'),
        '\u{210E}' => Some('h'),
        '\u{2110}' | '\u{2111}' => Some('I'),
        '\u{2112}' => Some('L'),
        '\u{2113}' => Some('l'),
        '\u{2115}' => Some('N'),
        '\u{2119}' => Some('P'),
        '\u{211A}' => Some('Q'),
        '\u{211B}' | '\u{211C}' | '\u{211D}' => Some('R'),
        '\u{2124}' | '\u{2128}' => Some('Z'),
        '\u{212A}' => Some('K'),
        '\u{212B}' => Some('Å'),
        '\u{212C}' => Some('B'),
        '\u{212F}' | '\u{2147}' => Some('e'),
        '\u{2130}' => Some('E'),
        '\u{2131}' => Some('F'),
        '\u{2133}' => Some('M'),
        '\u{2134}' => Some('o'),
        '\u{2145}' => Some('D'),
        '\u{2146}' => Some('d'),
        '\u{2148}' => Some('i'),
        '\u{2149}' => Some('j'),
        _ => None,
    }
}

fn is_latin_letter(ch: char) -> bool {
    ch.is_ascii_alphabetic()
        || matches!(
            ch,
            '\u{00C0}'..='\u{00D6}'
                | '\u{00D8}'..='\u{00F6}'
                | '\u{00F8}'..='\u{024F}'
                | '\u{1E00}'..='\u{1EFF}'
        )
}

fn is_cyrillic_letter(ch: char) -> bool {
    ch.is_alphabetic() && matches!(ch, '\u{0400}'..='\u{052F}')
}

fn is_greek_letter(ch: char) -> bool {
    ch.is_alphabetic() && matches!(ch, '\u{0370}'..='\u{03FF}' | '\u{1F00}'..='\u{1FFF}')
}

fn is_armenian_letter(ch: char) -> bool {
    ch.is_alphabetic() && matches!(ch, '\u{0530}'..='\u{058F}')
}

fn strict_latin_homoglyph(ch: char) -> Option<char> {
    match ch {
        // Cyrillic uppercase
        '\u{0410}' => Some('A'),
        '\u{0412}' => Some('B'),
        '\u{0421}' => Some('C'),
        '\u{0415}' => Some('E'),
        '\u{0401}' => Some('Ë'),
        '\u{041D}' => Some('H'),
        '\u{0406}' | '\u{04C0}' => Some('I'),
        '\u{0407}' => Some('Ï'),
        '\u{0408}' => Some('J'),
        '\u{041A}' => Some('K'),
        '\u{041C}' => Some('M'),
        '\u{041E}' => Some('O'),
        '\u{0420}' => Some('P'),
        '\u{051A}' => Some('Q'),
        '\u{0405}' => Some('S'),
        '\u{0422}' => Some('T'),
        '\u{051C}' => Some('W'),
        '\u{0425}' => Some('X'),
        '\u{04AE}' => Some('Y'),
        '\u{04D2}' => Some('Ä'),
        '\u{04E6}' => Some('Ö'),
        // Cyrillic lowercase
        '\u{0430}' => Some('a'),
        '\u{0441}' => Some('c'),
        '\u{0501}' => Some('d'),
        '\u{0435}' => Some('e'),
        '\u{0451}' => Some('ë'),
        '\u{04BB}' => Some('h'),
        '\u{0456}' => Some('i'),
        '\u{0457}' => Some('ï'),
        '\u{0458}' => Some('j'),
        '\u{04CF}' => Some('l'),
        '\u{043E}' => Some('o'),
        '\u{0440}' => Some('p'),
        '\u{051B}' => Some('q'),
        '\u{0455}' => Some('s'),
        '\u{0475}' => Some('v'),
        '\u{051D}' => Some('w'),
        '\u{0445}' => Some('x'),
        '\u{0443}' | '\u{04AF}' => Some('y'),
        '\u{04D3}' => Some('ä'),
        '\u{04E7}' => Some('ö'),
        '\u{04D5}' => Some('æ'),
        // Greek uppercase
        '\u{0391}' => Some('A'),
        '\u{0392}' => Some('B'),
        '\u{03F9}' => Some('C'),
        '\u{0395}' => Some('E'),
        '\u{0396}' => Some('Z'),
        '\u{0397}' => Some('H'),
        '\u{0399}' => Some('I'),
        '\u{03AA}' => Some('Ï'),
        '\u{037F}' => Some('J'),
        '\u{039A}' => Some('K'),
        '\u{039C}' => Some('M'),
        '\u{039D}' => Some('N'),
        '\u{039F}' => Some('O'),
        '\u{03A1}' => Some('P'),
        '\u{03A4}' => Some('T'),
        '\u{03A5}' => Some('Y'),
        '\u{03AB}' => Some('Ÿ'),
        '\u{03A7}' => Some('X'),
        // Greek lowercase (strict visual twins only)
        '\u{03BF}' => Some('o'),
        '\u{03F2}' => Some('c'),
        '\u{03F3}' => Some('j'),
        // Armenian strict visual twins
        '\u{0555}' => Some('O'),
        '\u{0585}' => Some('o'),
        '\u{054F}' => Some('S'),
        _ => None,
    }
}

fn soft_latin_homoglyph(ch: char) -> Option<char> {
    match ch {
        '\u{03B9}' => Some('i'), // Greek iota
        '\u{03BA}' => Some('k'), // Greek kappa
        '\u{03BD}' => Some('v'), // Greek nu
        '\u{03C1}' => Some('p'), // Greek rho
        '\u{03C5}' => Some('u'), // Greek upsilon
        '\u{043A}' => Some('k'), // Cyrillic small ka
        _ => None,
    }
}

fn is_emoji_char(ch: char) -> bool {
    let cp = ch as u32;
    // Explicitly preserve mathematical, currency, degree, superscript, fraction, and punctuation symbols.
    if matches!(
        ch,
        '°' | '²' | '³' | '¹' | '€' | '£' | '¥' | '§' | '×' | '÷' | '‰' | '–' | '—' | '…'
            | 'µ' | 'μ' | '½' | '⅓' | '⅔' | '¼' | '¾' | '⅕' | '⅖' | '⅗' | '⅘' | '⅙' | '⅚'
            | '⅛' | '⅜' | '⅝' | '⅞' | '¡' | '¿' | 'º' | 'ª'
    ) {
        return false;
    }
    matches!(
        cp,
        0x1F000..=0x1FAFF
            | 0x2600..=0x27BF
            | 0x2300..=0x23FF
            | 0x2B00..=0x2BFF
            | 0x2934..=0x2935
            | 0x20E3
            | 0x3030
            | 0x303D
            | 0x3297
            | 0x3299
    )
}

/// Step 6: Collapse excessive whitespace, clean spacing before punctuation, and ensure
/// consistent punctuation for natural TTS prosody.
pub fn final_cleanup(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }

    // Collapse horizontal whitespace runs and normalize spaces around newlines.
    let mut s = RE_MULTI_SPACE.replace_all(input, " ").into_owned();

    // Normalize line-by-line so newlines stay intact as clean paragraph breaks.
    let mut lines = Vec::new();
    for line in s.split('\n') {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed);
        }
    }
    s = lines.join("\n");

    // Iteratively clean spacing before punctuation and duplicate punctuation until fixed point.
    loop {
        let next = s
            .replace(" ,", ",")
            .replace(" .", ".")
            .replace(" !", "!")
            .replace(" ?", "?")
            .replace(" ;", ";")
            .replace(" :", ":")
            .replace(", ,", ",")
            .replace(",,", ",")
            .replace(",.", ".")
            .replace(".,", ".")
            .replace("!,", "!")
            .replace("?,", "?")
            .replace(":,", ":")
            .replace(";,", ";")
            .replace("  ", " ");
        let next = collapse_double_periods_preserving_ellipsis(&next);
        if next == s {
            break;
        }
        s = next;
    }

    // Strip stray leading commas produced if a sentence started with a removed token + dash.
    let mut out_lines = Vec::new();
    for line in s.split('\n') {
        let cleaned = line.trim().trim_start_matches([',', ';']).trim();
        if !cleaned.is_empty() {
            out_lines.push(cleaned.to_string());
        }
    }
    out_lines.join("\n")
}

fn collapse_double_periods_preserving_ellipsis(input: &str) -> String {
    if !input.contains("..") {
        return input.to_string();
    }
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '.' {
            let mut count = 0;
            while i + count < chars.len() && chars[i + count] == '.' {
                count += 1;
            }
            if count >= 3 {
                out.push_str("...");
            } else {
                out.push('.');
            }
            i += count;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}
