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

/// Normalizes line endings (`\r\n` / `\r` -> `\n`) and Unicode horizontal spaces to ASCII `' '`.
pub fn normalize_unicode_spaces(input: &str) -> String {
    if !input.contains('\r') && !input.chars().any(is_unicode_horizontal_space) {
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

    // 1. Compose decomposed Latin characters (NFD -> NFC) and normalize line endings / special spaces.
    let composed = compose_latin_nfc(raw);
    let mut s = normalize_unicode_spaces(&composed);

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
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{02BC}' | '\u{2032}' => filtered.push('\''),
            // Strip double quotation marks cleanly.
            '"' | '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{00AB}' | '\u{00BB}' => {}
            // Normalize Unicode hyphen variants directly to ASCII `-`.
            '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{FE63}' | '\u{FF0D}' => filtered.push('-'),
            // Normalize horizontal bar and small em-dash to em-dash.
            '\u{2015}' | '\u{FE58}' => filtered.push('\u{2014}'),
            // Decorative bullet characters (incl. hyphen bullet U+2043) anywhere.
            '\u{2022}' | '\u{2043}' | '\u{25AA}' | '\u{25B8}' | '\u{25CF}' | '\u{25CB}' => {
                filtered.push(' ');
            }
            _ => filtered.push(ch),
        }
    }

    // 4. Strip Markdown syntax (`[text](url)`, headings, bullets, inline wrappers).
    let mut md_cleaned = RE_MD_LINK.replace_all(&filtered, "$1").into_owned();
    md_cleaned = RE_MD_HEADING.replace_all(&md_cleaned, "").into_owned();
    md_cleaned = RE_MD_BULLET.replace_all(&md_cleaned, "").into_owned();
    md_cleaned = md_cleaned
        .replace("**", "")
        .replace("__", "")
        .replace("~~", "")
        .replace('`', "");

    // Strip standalone markdown `*` emphasis while preserving standalone mathematical `3 * 4` if needed.
    md_cleaned = strip_markdown_emphasis_stars(&md_cleaned);

    // 5. Context-sensitive dash handling (`—`, `–`, spaced ` - `).
    normalize_dashes_contextually(&md_cleaned)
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
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
    ) {
        return true;
    }
    if ch.is_control() && ch != '\n' && ch != '\t' {
        return true;
    }
    false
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
            | 0xFE00..=0xFE0F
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
