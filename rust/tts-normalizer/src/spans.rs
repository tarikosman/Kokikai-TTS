use std::sync::LazyLock;

use regex_lite::Regex;

use crate::config::{NormalizerConfig, UrlStrategy};
use crate::lang::{
    digits_to_words, has_left_boundary, has_right_boundary, last_word, CardinalContext,
    GrammaticalGender, LanguageNormalizer, Meridiem,
};
use crate::lexicon::{Lexicon, LexiconEntry};
use crate::numbers::{parse_number_at, verbalize_parsed_number, verbalize_remaining_numbers, ParsedNumber};

/// A pipeline segment: `Raw` text may still be transformed; `Resolved` text is protected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Raw(String),
    Resolved(String),
}

static RE_EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}").expect("valid email regex")
});
static RE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:https?://|www\.)[^\s<>()\[\]"']+"#).expect("valid url regex")
});
static RE_PHONE_INTL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\+\d{1,3}(?:[\s\-\.]|\s*\(\d+\)\s*)\d[\d\s\-\./()]{5,}\d").expect("valid intl phone regex")
});
static RE_PHONE_LOCAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b0\d{2,4}[/-]\d{5,}\b").expect("valid local phone regex")
});
static RE_V_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[vV](\d+(?:\.\d+)+(?:-[A-Za-z0-9.]+)?)").expect("valid v-version regex")
});
static RE_IPV4: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})\b").expect("valid ipv4 regex")
});
static RE_DATE_ISO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{4})-(\d{2})-(\d{2})\b").expect("valid iso date regex")
});
static RE_DATE_DOT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{1,2})\.(\d{1,2})\.(\d{4})\b").expect("valid dot date regex")
});
static RE_DATE_SLASH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{1,2})/(\d{1,2})/(\d{4})\b").expect("valid slash date regex")
});
static RE_BARE_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b\d+(?:\.\d+){2,}\b").expect("valid bare version regex")
});
static RE_TIME_COLON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{1,2}):(\d{2})(?:\s*(a\.?m\.?|p\.?m\.?|AM|PM|Uhr|uhr))?\b")
        .expect("valid time regex")
});
static RE_TIME_FR_H: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{1,2})[hH](\d{2})\b").expect("valid fr h-time regex")
});
static RE_UPPER_ACRONYM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Z]{2,5}").expect("valid acronym regex"));
static RE_EN_DECADE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(1[0-9]{3}|20[0-9]0)s\b").expect("valid decade regex"));

const CURRENCY_KEYS: &[&str] = &[
    "R$", "USD", "EUR", "GBP", "CHF", "MXN", "JPY", "CAD", "AUD", "BRL", "€", "$", "£", "¥",
];

const ISO_CURRENCIES: &[&str] = &["USD", "EUR", "GBP", "CHF", "MXN", "JPY", "CAD", "AUD", "BRL"];

/// Executes Steps 2 through 5 deterministically on `pre_cleaned` text.
pub fn run_pipeline(
    pre_cleaned: &str,
    lang: &dyn LanguageNormalizer,
    config: &NormalizerConfig,
    lexicon: &Lexicon,
) -> String {
    let mut segs = vec![Segment::Raw(pre_cleaned.to_string())];

    // Step 2: Prioritized span rules (most specific -> general).
    segs = apply_raw_regex_pass(segs, &RE_EMAIL, |m, _, _| Some(verbalize_email(m, lang)));
    segs = apply_raw_regex_pass(segs, &RE_URL, |m, _, _| {
        Some(verbalize_url(m, lang, config.url_strategy))
    });
    segs = apply_phone_pass(segs, lang);
    segs = apply_v_version_and_ipv4_pass(segs, lang);
    segs = apply_date_passes(segs, lang, config);
    segs = apply_bare_version_pass(segs, lang);
    segs = apply_time_pass(segs, lang);
    segs = apply_currency_pass(segs, lang);
    segs = apply_percent_fraction_ratio_pass(segs, lang);
    segs = apply_range_pass(segs, lang, config);
    segs = apply_unit_and_magnitude_pass(segs, lang);

    // Step 3: Remaining numbers, ordinals, Roman numerals, standalone years, catch-all digits.
    let mut after_num = Vec::with_capacity(segs.len() * 2);
    for idx in 0..segs.len() {
        let prev_ctx = collect_left_context(&segs, idx);
        let next_ctx = collect_right_context(&segs, idx);
        match &segs[idx] {
            Segment::Resolved(_) => after_num.push(segs[idx].clone()),
            Segment::Raw(text) => {
                after_num.extend(verbalize_remaining_numbers(
                    text,
                    lang,
                    config,
                    &prev_ctx,
                    &next_ctx,
                ));
            }
        }
    }
    segs = after_num;

    // Step 4a: Language-specific abbreviations.
    if config.expand_abbreviations {
        segs = apply_abbreviations_pass(segs, lang);
    }

    // Step 5a: Pronunciation lexicon (on Raw segments, before unknown acronym spelling).
    if config.enable_lexicon {
        let entries = lexicon.sorted_entries_for(lang.code());
        segs = apply_lexicon_pass(segs, &entries);
    }

    // Step 4b: Unknown uppercase acronyms (2..=5 letters).
    if config.spell_unknown_acronyms {
        segs = apply_unknown_acronym_pass(segs, lang);
    }

    // Step 5b: Standalone symbols (`&`, `§`, `=`, `×`, `÷`, `@`, `#`, etc.).
    segs = apply_symbol_pass(segs, lang);

    // Concatenate all segments for Step 6 cleanup.
    let total_len: usize = segs
        .iter()
        .map(|s| match s {
            Segment::Raw(t) | Segment::Resolved(t) => t.len(),
        })
        .sum();
    let mut out = String::with_capacity(total_len);
    for seg in segs {
        match seg {
            Segment::Raw(t) | Segment::Resolved(t) => out.push_str(&t),
        }
    }
    out
}

fn collect_left_context(segs: &[Segment], idx: usize) -> String {
    let mut buf = String::new();
    let start = idx.saturating_sub(2);
    for s in &segs[start..idx] {
        match s {
            Segment::Raw(t) | Segment::Resolved(t) => buf.push_str(t),
        }
    }
    buf
}

fn collect_right_context(segs: &[Segment], idx: usize) -> String {
    let mut buf = String::new();
    let end = (idx + 3).min(segs.len());
    for s in &segs[idx + 1..end] {
        match s {
            Segment::Raw(t) | Segment::Resolved(t) => buf.push_str(t),
        }
    }
    buf
}

fn push_spaced_segment(out: &mut Vec<Segment>, before: &str, spoken: String, after: &str) {
    let mut b = before.to_string();
    if b.chars().next_back().is_some_and(|c| c.is_alphanumeric())
        && spoken.chars().next().is_some_and(|c| c.is_alphanumeric())
    {
        b.push(' ');
    }
    if !b.is_empty() {
        out.push(Segment::Raw(b));
    }
    let mut sp = spoken;
    if after.chars().next().is_some_and(|c| c.is_alphanumeric())
        && sp.chars().next_back().is_some_and(|c| c.is_alphanumeric())
    {
        sp.push(' ');
    }
    out.push(Segment::Resolved(sp));
}

fn apply_raw_regex_pass<F>(segs: Vec<Segment>, re: &Regex, mut handler: F) -> Vec<Segment>
where
    F: FnMut(&str, &str, &str) -> Option<String>,
{
    let mut out = Vec::with_capacity(segs.len());
    for seg in segs {
        let Segment::Raw(text) = seg else {
            out.push(seg);
            continue;
        };
        let mut cursor = 0usize;
        for m in re.find_iter(&text) {
            // Trim trailing sentence punctuation on URLs/etc. if needed inside handler? Handled by regex/handler.
            if m.start() < cursor {
                continue;
            }
            let before = &text[cursor..m.start()];
            let after = &text[m.end()..];
            if let Some(rep) = handler(m.as_str(), before, after) {
                push_spaced_segment(&mut out, before, rep, after);
                cursor = m.end();
            }
        }
        if cursor < text.len() {
            out.push(Segment::Raw(text[cursor..].to_string()));
        }
    }
    out
}

// ============================================================================
// Emails & URLs
// ============================================================================

fn verbalize_email(raw: &str, lang: &dyn LanguageNormalizer) -> String {
    let Some((local, domain)) = raw.split_once('@') else {
        return raw.to_string();
    };
    let local_spoken = verbalize_identifier_parts(local, lang);
    let domain_spoken = verbalize_domain(domain, lang);
    format!("{local_spoken} {} {domain_spoken}", lang.at_word())
}

fn verbalize_url(raw: &str, lang: &dyn LanguageNormalizer, strategy: UrlStrategy) -> String {
    // Strip trailing sentence punctuation accidentally included in URL regex
    let trimmed = raw.trim_end_matches(['.', ',', ';', ':', '!', '?', ')']);
    let trailing = &raw[trimmed.len()..];

    let core = match strategy {
        UrlStrategy::Remove => String::new(),
        UrlStrategy::ReadableShort => {
            let no_scheme = trimmed
                .strip_prefix("https://")
                .or_else(|| trimmed.strip_prefix("http://"))
                .unwrap_or(trimmed);
            let no_www = no_scheme.strip_prefix("www.").unwrap_or(no_scheme);
            let host = no_www.split(['/', '?', '#']).next().unwrap_or(no_www);
            verbalize_domain(host, lang)
        }
        UrlStrategy::VerbalizeFull => {
            let no_scheme = trimmed
                .strip_prefix("https://")
                .or_else(|| trimmed.strip_prefix("http://"))
                .unwrap_or(trimmed);
            let no_www = no_scheme.strip_prefix("www.").unwrap_or(no_scheme);
            let mut parts = Vec::new();
            let clean_path = no_www.split(['?', '#']).next().unwrap_or(no_www);
            let mut segs = clean_path.split('/').filter(|s| !s.is_empty());
            if let Some(host) = segs.next() {
                parts.push(verbalize_domain(host, lang));
            }
            for seg in segs {
                parts.push(lang.slash_word().to_string());
                parts.push(verbalize_identifier_parts(seg, lang));
            }
            parts.join(" ")
        }
    };

    if trailing.is_empty() {
        core
    } else if core.is_empty() {
        trailing.to_string()
    } else {
        format!("{core}{trailing}")
    }
}

fn verbalize_domain(domain: &str, lang: &dyn LanguageNormalizer) -> String {
    let dot = lang.dot_word();
    domain
        .split('.')
        .filter(|p| !p.is_empty())
        .map(|part| verbalize_identifier_parts(part, lang))
        .collect::<Vec<_>>()
        .join(&format!(" {dot} "))
}

fn verbalize_identifier_parts(part: &str, lang: &dyn LanguageNormalizer) -> String {
    let dot = lang.dot_word();
    let subparts: Vec<String> = part
        .split(['.', '_', '-'])
        .filter(|s| !s.is_empty())
        .map(|s| verbalize_alnum_digits(s, lang))
        .collect();
    if part.contains('.') && subparts.len() > 1 {
        subparts.join(&format!(" {dot} "))
    } else {
        subparts.join(" ")
    }
}

fn verbalize_alnum_digits(token: &str, lang: &dyn LanguageNormalizer) -> String {
    let mut out = String::new();
    let chars: Vec<char> = token.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            if out.chars().next_back().is_some_and(|c| c.is_alphabetic()) {
                out.push(' ');
            }
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let slice: String = chars[start..i].iter().collect();
            if slice.len() > 1 && slice.starts_with('0') {
                out.push_str(&digits_to_words(&slice, lang));
            } else if let Ok(v) = slice.parse::<u64>() {
                out.push_str(&lang.cardinal(v, CardinalContext::Standalone));
            } else {
                out.push_str(&digits_to_words(&slice, lang));
            }
            if i < chars.len() && chars[i].is_alphabetic() {
                out.push(' ');
            }
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

// ============================================================================
// Phones
// ============================================================================

fn apply_phone_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    let segs = apply_raw_regex_pass(segs, &RE_PHONE_INTL, |m, before, _| {
        // Ensure `+` is not glued to a preceding alphanumeric
        if before.chars().next_back().is_some_and(|c| c.is_alphanumeric()) {
            return None;
        }
        let digit_count = m.chars().filter(|c| c.is_ascii_digit()).count();
        if digit_count < 7 {
            return None;
        }
        Some(verbalize_phone(m, lang))
    });
    apply_raw_regex_pass(segs, &RE_PHONE_LOCAL, |m, _, _| {
        let digit_count = m.chars().filter(|c| c.is_ascii_digit()).count();
        if digit_count < 7 {
            return None;
        }
        Some(verbalize_phone(m, lang))
    })
}

fn verbalize_phone(raw: &str, lang: &dyn LanguageNormalizer) -> String {
    let mut parts = Vec::new();
    let trimmed = raw.trim();
    if trimmed.starts_with('+') {
        parts.push(lang.plus_word().to_string());
    }
    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            let d = (ch as u8 - b'0') as u64;
            parts.push(lang.cardinal(d, CardinalContext::Standalone));
        }
    }
    parts.join(" ")
}

// ============================================================================
// Versions & IPv4
// ============================================================================

fn apply_v_version_and_ipv4_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    let segs = apply_raw_regex_pass(segs, &RE_IPV4, |m, before, after| {
        if before.ends_with('.') || after.starts_with('.') {
            return None;
        }
        let octets: Vec<&str> = m.split('.').collect();
        if octets.len() != 4 || octets.iter().any(|o| o.parse::<u16>().map(|v| v > 255).unwrap_or(true)) {
            return None;
        }
        let dot = lang.dot_word();
        let spoken: Vec<String> = octets
            .iter()
            .map(|o| verbalize_version_segment(o, lang))
            .collect();
        Some(spoken.join(&format!(" {dot} ")))
    });

    apply_raw_regex_pass(segs, &RE_V_VERSION, |m, _, _| {
        let body = &m[1..]; // strip leading v/V
        let dot = lang.dot_word();
        let mut out_parts = vec![lang.version_word().to_string()];
        let (main_ver, prerelease) = match body.split_once('-') {
            Some((a, b)) => (a, Some(b)),
            None => (body, None),
        };
        let segs_spoken: Vec<String> = main_ver
            .split('.')
            .map(|s| verbalize_version_segment(s, lang))
            .collect();
        out_parts.push(segs_spoken.join(&format!(" {dot} ")));
        if let Some(pre) = prerelease {
            let pre_spoken: Vec<String> = pre
                .split('.')
                .map(|s| verbalize_alnum_digits(s, lang))
                .collect();
            out_parts.push(pre_spoken.join(&format!(" {dot} ")));
        }
        Some(out_parts.join(" "))
    })
}

fn apply_bare_version_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    let thousands_is_dot = lang.number_style().thousands_sep == '.';
    apply_raw_regex_pass(segs, &RE_BARE_VERSION, |m, before, after| {
        if before.ends_with('.') || after.starts_with('.') {
            return None;
        }
        let parts: Vec<&str> = m.split('.').collect();
        if parts.len() < 3 {
            return None;
        }
        // Reject valid `.`-thousands numbers like `1.000.000` in dot-thousands languages.
        if thousands_is_dot && parts[0].len() <= 3 && parts[1..].iter().all(|p| p.len() == 3) {
            return None;
        }
        let dot = lang.dot_word();
        let spoken: Vec<String> = parts
            .iter()
            .map(|p| verbalize_version_segment(p, lang))
            .collect();
        Some(spoken.join(&format!(" {dot} ")))
    })
}

fn verbalize_version_segment(seg: &str, lang: &dyn LanguageNormalizer) -> String {
    if seg.len() > 1 && seg.starts_with('0') {
        digits_to_words(seg, lang)
    } else if let Ok(v) = seg.parse::<u64>() {
        lang.cardinal(v, CardinalContext::Standalone)
    } else {
        digits_to_words(seg, lang)
    }
}

// ============================================================================
// Dates (ISO, Dot, Slash, Spelled Month + Year)
// ============================================================================

fn apply_date_passes(
    segs: Vec<Segment>,
    lang: &dyn LanguageNormalizer,
    config: &NormalizerConfig,
) -> Vec<Segment> {
    // 1. ISO YYYY-MM-DD
    let segs = apply_raw_regex_pass(segs, &RE_DATE_ISO, |m, _, _| {
        let caps = RE_DATE_ISO.captures(m)?;
        let y: u64 = caps.get(1)?.as_str().parse().ok()?;
        let mo: u8 = caps.get(2)?.as_str().parse().ok()?;
        let d: u8 = caps.get(3)?.as_str().parse().ok()?;
        if !(1000..=2999).contains(&y) || !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
            return None;
        }
        Some(lang.format_date(d, mo, y, "", config.year_style))
    });

    // 2. European Dot DD.MM.YYYY
    let mut out = Vec::with_capacity(segs.len());
    for idx in 0..segs.len() {
        let prev_ctx = collect_left_context(&segs, idx);
        let Segment::Raw(text) = &segs[idx] else {
            out.push(segs[idx].clone());
            continue;
        };
        let mut cursor = 0usize;
        for m in RE_DATE_DOT.find_iter(text) {
            if m.start() < cursor {
                continue;
            }
            let before = &text[cursor..m.start()];
            let after = &text[m.end()..];
            if before.ends_with('.') || after.starts_with('.') {
                continue;
            }
            if let Some(caps) = RE_DATE_DOT.captures(m.as_str()) {
                let d: u8 = caps.get(1).and_then(|c| c.as_str().parse().ok()).unwrap_or(0);
                let mo: u8 = caps.get(2).and_then(|c| c.as_str().parse().ok()).unwrap_or(0);
                let y: u64 = caps.get(3).and_then(|c| c.as_str().parse().ok()).unwrap_or(0);
                if (1..=31).contains(&d) && (1..=12).contains(&mo) && (1000..=2999).contains(&y) {
                    let prev_w = if before.trim().is_empty() {
                        last_word(&prev_ctx)
                    } else {
                        last_word(before)
                    };
                    let spoken = lang.format_date(d, mo, y, prev_w, config.year_style);
                    push_spaced_segment(&mut out, before, spoken, after);
                    cursor = m.end();
                }
            }
        }
        if cursor < text.len() {
            out.push(Segment::Raw(text[cursor..].to_string()));
        }
    }

    // 3. Slash Dates DD/MM/YYYY or MM/DD/YYYY
    let mut out2 = Vec::with_capacity(out.len());
    for idx in 0..out.len() {
        let prev_ctx = collect_left_context(&out, idx);
        let Segment::Raw(text) = &out[idx] else {
            out2.push(out[idx].clone());
            continue;
        };
        let mut cursor = 0usize;
        for m in RE_DATE_SLASH.find_iter(text) {
            if m.start() < cursor {
                continue;
            }
            let before = &text[cursor..m.start()];
            let after = &text[m.end()..];
            if let Some(caps) = RE_DATE_SLASH.captures(m.as_str()) {
                let a: u8 = caps.get(1).and_then(|c| c.as_str().parse().ok()).unwrap_or(0);
                let b: u8 = caps.get(2).and_then(|c| c.as_str().parse().ok()).unwrap_or(0);
                let y: u64 = caps.get(3).and_then(|c| c.as_str().parse().ok()).unwrap_or(0);
                if !(1000..=2999).contains(&y) {
                    continue;
                }
                let (d, mo) = if lang.number_style().day_first_slash_dates {
                    if a <= 31 && b <= 12 {
                        (a, b)
                    } else if b <= 31 && a <= 12 {
                        (b, a)
                    } else {
                        continue;
                    }
                } else if a <= 12 && b <= 31 {
                    (b, a)
                } else if b <= 12 && a <= 31 {
                    (a, b)
                } else {
                    continue;
                };
                if d == 0 || mo == 0 {
                    continue;
                }
                let prev_w = if before.trim().is_empty() {
                    last_word(&prev_ctx)
                } else {
                    last_word(before)
                };
                let spoken = lang.format_date(d, mo, y, prev_w, config.year_style);
                push_spaced_segment(&mut out2, before, spoken, after);
                cursor = m.end();
            }
        }
        if cursor < text.len() {
            out2.push(Segment::Raw(text[cursor..].to_string()));
        }
    }

    // 4. Spelled Month + Year (with optional Day before/after):
    // e.g. `Januar 2026`, `15. Januar 2026`, `enero de 2026`, `January 2026`, `January 15, 2026`
    apply_spelled_month_dates(out2, lang, config)
}

fn apply_spelled_month_dates(
    segs: Vec<Segment>,
    lang: &dyn LanguageNormalizer,
    config: &NormalizerConfig,
) -> Vec<Segment> {
    let mut out = Vec::with_capacity(segs.len());
    for idx in 0..segs.len() {
        let prev_ctx = collect_left_context(&segs, idx);
        let Segment::Raw(text) = &segs[idx] else {
            out.push(segs[idx].clone());
            continue;
        };

        let mut cursor = 0usize;
        let mut scan = 0usize;

        while scan < text.len() {
            if !text.is_char_boundary(scan) {
                scan += 1;
                continue;
            }
            // Find next alphabetic word that is a month name in `lang`.
            let ch = match text[scan..].chars().next() {
                Some(c) => c,
                None => break,
            };
            if !ch.is_alphabetic() {
                scan += ch.len_utf8();
                continue;
            }
            let w_start = scan;
            let mut w_end = scan;
            for (off, c) in text[scan..].char_indices() {
                if c.is_alphabetic() {
                    w_end = scan + off + c.len_utf8();
                } else {
                    break;
                }
            }
            let word = &text[w_start..w_end];
            let Some(month) = lang.parse_month_name(word) else {
                scan = w_end;
                continue;
            };

            // Check pattern A: `<day>[.|º|ª|er]? (de )? <Month> ((de )?<Year>)?`
            // Or pattern B: `<Month> <day>(st|nd|rd|th)?, <Year>`
            // Or pattern C: `<Month> (de )?<Year>`
            let after_month = &text[w_end..];
            if let Some((day, year, full_end)) = try_match_en_month_day_year(after_month) {
                let before = &text[cursor..w_start];
                let after = &text[w_end + full_end..];
                let prev_w = if before.trim().is_empty() {
                    last_word(&prev_ctx)
                } else {
                    last_word(before)
                };
                let spoken = lang.format_date(day, month, year, prev_w, config.year_style);
                push_spaced_segment(&mut out, before, spoken, after);
                cursor = w_end + full_end;
                scan = cursor;
                continue;
            }

            if let Some((year, after_year_len)) = try_match_optional_de_year(after_month) {
                // Check if a day precedes `<Month>` inside `&text[cursor..w_start]`.
                let left_region = &text[cursor..w_start];
                if let Some((day, day_start_rel)) = try_extract_preceding_day(left_region, lang.code()) {
                    let abs_start = cursor + day_start_rel;
                    let before = &text[cursor..abs_start];
                    let after = &text[w_end + after_year_len..];
                    let prev_w = if before.trim().is_empty() {
                        last_word(&prev_ctx)
                    } else {
                        last_word(before)
                    };
                    let spoken = lang.format_date(day, month, year, prev_w, config.year_style);
                    push_spaced_segment(&mut out, before, spoken, after);
                    cursor = w_end + after_year_len;
                    scan = cursor;
                    continue;
                }

                // Just `<Month> (de )?<Year>` (e.g. `Januar 2026`, `enero de 2026`)
                let before = &text[cursor..w_start];
                let after = &text[w_end + after_year_len..];
                let spoken = lang.format_month_year(month, year, config.year_style);
                push_spaced_segment(&mut out, before, spoken, after);
                cursor = w_end + after_year_len;
                scan = cursor;
                continue;
            }

            scan = w_end;
        }

        if cursor < text.len() {
            out.push(Segment::Raw(text[cursor..].to_string()));
        }
    }
    out
}

fn try_match_en_month_day_year(after_month: &str) -> Option<(u8, u64, usize)> {
    // Matches ` 15, 2026` or ` 15th, 2026` or ` 15 2026`
    let trimmed_start = after_month.len() - after_month.trim_start_matches(' ').len();
    if trimmed_start == 0 {
        return None;
    }
    let rest = &after_month[trimmed_start..];
    let mut d_end = 0usize;
    for (i, c) in rest.char_indices() {
        if c.is_ascii_digit() {
            d_end = i + 1;
        } else {
            break;
        }
    }
    if d_end == 0 || d_end > 2 {
        return None;
    }
    let day: u8 = rest[..d_end].parse().ok()?;
    if !(1..=31).contains(&day) {
        return None;
    }
    let mut pos = d_end;
    let lower_rest = rest[pos..].to_ascii_lowercase();
    if lower_rest.starts_with("st")
        || lower_rest.starts_with("nd")
        || lower_rest.starts_with("rd")
        || lower_rest.starts_with("th")
    {
        pos += 2;
    }
    if rest[pos..].starts_with(',') {
        pos += 1;
    }
    let after_comma = &rest[pos..];
    let sp = after_comma.len() - after_comma.trim_start_matches(' ').len();
    if sp == 0 {
        return None;
    }
    pos += sp;
    let y_slice = &rest[pos..];
    if y_slice.len() < 4 || !y_slice[..4].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if y_slice.len() > 4 && y_slice.as_bytes()[4].is_ascii_digit() {
        return None;
    }
    let year: u64 = y_slice[..4].parse().ok()?;
    if !(1000..=2999).contains(&year) {
        return None;
    }
    Some((day, year, trimmed_start + pos + 4))
}

fn try_match_optional_de_year(after_month: &str) -> Option<(u64, usize)> {
    let sp1 = after_month.len() - after_month.trim_start_matches(' ').len();
    if sp1 == 0 {
        return None;
    }
    let mut pos = sp1;
    let rest = &after_month[pos..];
    // Optional `de ` (Spanish/Portuguese) or `di ` (Italian)
    let rest_lower = rest.to_ascii_lowercase();
    if rest_lower.starts_with("de ") || rest_lower.starts_with("di ") {
        pos += 3;
        while pos < after_month.len() && after_month.as_bytes()[pos] == b' ' {
            pos += 1;
        }
    }
    let y_slice = &after_month[pos..];
    if y_slice.len() < 4 || !y_slice[..4].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if y_slice.len() > 4 && y_slice.as_bytes()[4].is_ascii_digit() {
        return None;
    }
    // Reject if followed by `-` or `/` or `.digit` (part of ISO date or version)
    if y_slice.len() > 4 && matches!(y_slice.as_bytes()[4], b'-' | b'/') {
        return None;
    }
    let year: u64 = y_slice[..4].parse().ok()?;
    if !(1000..=2999).contains(&year) {
        return None;
    }
    Some((year, pos + 4))
}

fn try_extract_preceding_day(left: &str, lang_code: &str) -> Option<(u8, usize)> {
    let trimmed = left.trim_end_matches(' ');
    if trimmed.len() == left.len() {
        return None;
    }
    // Strip optional `de ` / `of ` before month
    let lower_trimmed = trimmed.to_ascii_lowercase();
    let without_prep = if lower_trimmed.ends_with(" de") || lower_trimmed.ends_with(" of") {
        trimmed[..trimmed.len() - 3].trim_end_matches(' ')
    } else {
        trimmed
    };

    // Strip ordinal suffix on day (`.`, `er`, `re`, `º`, `ª`, `°`, `st`, `nd`, `rd`, `th`)
    let mut day_end = without_prep.len();
    for sfx in [".", "er", "re", "º", "ª", "°", "st", "nd", "rd", "th"] {
        if without_prep.to_ascii_lowercase().ends_with(sfx) {
            day_end = without_prep.len() - sfx.len();
            break;
        }
    }
    // Note: in German `15. Januar 2026`, `.` is required or plain digit; in FR `1er` or `15`.
    let _ = lang_code;
    let digits_part = &without_prep[..day_end];
    let mut day_start = day_end;
    for (idx, ch) in digits_part.char_indices().rev() {
        if ch.is_ascii_digit() {
            day_start = idx;
        } else {
            break;
        }
    }
    if day_start == day_end || (day_end - day_start) > 2 {
        return None;
    }
    if day_start > 0
        && digits_part[..day_start]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | ',' | ':' | '-'))
    {
        return None;
    }
    let day: u8 = digits_part[day_start..day_end].parse().ok()?;
    if !(1..=31).contains(&day) {
        return None;
    }
    Some((day, day_start))
}

// ============================================================================
// Times
// ============================================================================

fn apply_time_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    let segs = apply_raw_regex_pass(segs, &RE_TIME_COLON, |m, before, after| {
        if before.ends_with(':') || after.starts_with(':') || after.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        // Reject explicit ratio context words before `1:10`
        let prev_w = last_word(before).to_ascii_lowercase();
        if matches!(
            prev_w.as_str(),
            "maßstab" | "verhältnis" | "ratio" | "scale" | "proporción" | "rapport" | "rapporto" | "proporção"
        ) {
            return None;
        }

        let caps = RE_TIME_COLON.captures(m)?;
        let h: u8 = caps.get(1)?.as_str().parse().ok()?;
        let min: u8 = caps.get(2)?.as_str().parse().ok()?;
        let sfx = caps.get(3).map(|c| c.as_str()).unwrap_or("");
        let lower_sfx = sfx.to_ascii_lowercase();

        let meridiem = if lower_sfx.starts_with('a') {
            Some(Meridiem::Am)
        } else if lower_sfx.starts_with('p') {
            Some(Meridiem::Pm)
        } else {
            None
        };
        let has_uhr = lower_sfx == "uhr";

        if meridiem.is_some() {
            if !(1..=12).contains(&h) || min > 59 {
                return None;
            }
        } else if h > 23 || min > 59 {
            return None;
        }

        // Reject common aspect ratios like `16:9` (already prevented by `\d{2}`), `16:10`, `21:09`?
        // Wait: `16:10` has `h=16, min=10`. In `16:10`, `min` is 2 digits; `16:9` has 1 digit so regex requires `\d{2}` and won't match `16:9`!
        Some(lang.format_time(h, min, meridiem, has_uhr))
    });

    if lang.code() == "fr" {
        apply_raw_regex_pass(segs, &RE_TIME_FR_H, |m, _, _| {
            let caps = RE_TIME_FR_H.captures(m)?;
            let h: u8 = caps.get(1)?.as_str().parse().ok()?;
            let min: u8 = caps.get(2)?.as_str().parse().ok()?;
            if h > 23 || min > 59 {
                return None;
            }
            Some(lang.format_time(h, min, None, false))
        })
    } else {
        segs
    }
}

// ============================================================================
// Currencies
// ============================================================================

fn apply_currency_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    let style = lang.number_style();
    let mut out = Vec::with_capacity(segs.len());

    for seg in segs {
        let Segment::Raw(text) = seg else {
            out.push(seg);
            continue;
        };
        let chars: Vec<char> = text.chars().collect();
        let byte_offsets: Vec<usize> = text
            .char_indices()
            .map(|(b, _)| b)
            .chain(std::iter::once(text.len()))
            .collect();

        let mut cursor_char = 0usize;
        let mut i = 0usize;

        while i < chars.len() {
            let can_take_sign = i == 0
                || (!chars[i - 1].is_alphanumeric() && !matches!(chars[i - 1], '.' | ','));

            // 1. Prefix currency: `[+-]? (symbol|ISO) <num> (<magnitude>)?`
            if can_take_sign {
                let (sign_opt, cur_start) = if matches!(chars[i], '+' | '-') {
                    (Some(chars[i]), i + 1)
                } else {
                    (None, i)
                };
                let cur_pos = skip_spaces(&chars, cur_start);
                if let Some((cur_key, after_cur)) = match_currency_at(&chars, cur_pos, sign_opt.is_none()) {
                    if let Some(words) = lang.currency(cur_key) {
                        let num_start = skip_spaces(&chars, after_cur);
                        if num_start < chars.len() && chars[num_start].is_ascii_digit() {
                            if let Some((num, after_swiss)) =
                                parse_currency_number(&chars, num_start, style)
                            {
                                let (mag_word, final_end) =
                                    match parse_magnitude_word(&chars, after_swiss, lang.code()) {
                                        Some((w, e)) => (Some(w), e),
                                        None => (None, after_swiss),
                                    };
                                let spoken = verbalize_currency(
                                    sign_opt,
                                    &num,
                                    words,
                                    mag_word.as_deref(),
                                    lang,
                                );
                                let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                                let after = &text[byte_offsets[final_end]..];
                                push_spaced_segment(&mut out, before, spoken, after);
                                cursor_char = final_end;
                                i = final_end;
                                continue;
                            }
                        }
                    }
                }
            }

            // 2. Suffix currency: `[+-]? <num> (<magnitude>)? (symbol|ISO)`
            if can_take_sign && (chars[i].is_ascii_digit() || matches!(chars[i], '+' | '-')) {
                let (sign_opt, num_start) = if matches!(chars[i], '+' | '-') {
                    let mut p = i + 1;
                    while p < chars.len() && chars[p] == ' ' {
                        p += 1;
                    }
                    let tight_or_plus = chars[i] == '+' || p == i + 1;
                    if tight_or_plus && p < chars.len() && chars[p].is_ascii_digit() {
                        (Some(chars[i]), p)
                    } else {
                        i += 1;
                        continue;
                    }
                } else {
                    (None, i)
                };

                if let Some((num, after_swiss)) = parse_currency_number(&chars, num_start, style) {
                    let (mag_word, after_mag) =
                        match parse_magnitude_word(&chars, after_swiss, lang.code()) {
                            Some((w, e)) => (Some(w), e),
                            None => (None, after_swiss),
                        };
                    let after_ws = skip_spaces(&chars, after_mag);
                    if let Some((cur_key, after_cur)) = match_currency_at(&chars, after_ws, true) {
                        if let Some(words) = lang.currency(cur_key) {
                            let spoken = verbalize_currency(
                                sign_opt,
                                &num,
                                words,
                                mag_word.as_deref(),
                                lang,
                            );
                            let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                            let after = &text[byte_offsets[after_cur]..];
                            push_spaced_segment(&mut out, before, spoken, after);
                            cursor_char = after_cur;
                            i = after_cur;
                            continue;
                        }
                    }
                }
            }

            i += 1;
        }

        if cursor_char < chars.len() {
            out.push(Segment::Raw(text[byte_offsets[cursor_char]..].to_string()));
        }
    }
    out
}

fn parse_currency_number(
    chars: &[char],
    start: usize,
    style: crate::lang::NumberFormatStyle,
) -> Option<(ParsedNumber, usize)> {
    let num = parse_number_at(chars, start, style)?;
    let mut end = num.end_idx;
    // Swiss `120.-` or `120.–` or `120.—`
    if num.frac_str.is_none()
        && end + 1 < chars.len()
        && chars[end] == '.'
        && matches!(chars[end + 1], '-' | '\u{2013}' | '\u{2014}')
    {
        end += 2;
    }
    Some((num, end))
}

fn match_currency_at(
    chars: &[char],
    idx: usize,
    require_left_boundary: bool,
) -> Option<(&'static str, usize)> {
    for &key in CURRENCY_KEYS {
        let key_chars: Vec<char> = key.chars().collect();
        if idx + key_chars.len() > chars.len() {
            continue;
        }
        if chars[idx..idx + key_chars.len()] != key_chars[..] {
            continue;
        }
        let is_iso = ISO_CURRENCIES.contains(&key);
        if is_iso {
            if require_left_boundary && idx > 0 && chars[idx - 1].is_alphanumeric() {
                continue;
            }
            let after = idx + key_chars.len();
            if after < chars.len() && chars[after].is_alphanumeric() {
                continue;
            }
        }
        return Some((key, idx + key_chars.len()));
    }
    None
}

fn parse_magnitude_word(chars: &[char], idx: usize, lang_code: &str) -> Option<(String, usize)> {
    let i = skip_spaces(chars, idx);
    if i == idx || i >= chars.len() || !chars[i].is_alphabetic() {
        return None;
    }
    let word_start = i;
    let mut end = i;
    while end < chars.len() && (chars[end].is_alphabetic() || chars[end] == '.') {
        if chars[end] == '.' {
            end += 1;
            break;
        }
        end += 1;
    }
    let raw_word: String = chars[word_start..end].iter().collect();
    let lower = raw_word.to_ascii_lowercase();

    match lang_code {
        "de" => match lower.as_str() {
            "mio." | "mio" => Some(("Millionen".to_string(), end)),
            "mrd." | "mrd" => Some(("Milliarden".to_string(), end)),
            "tausend" | "million" | "millionen" | "milliarde" | "milliarden" | "billion" | "billionen" => {
                let clean_end = if raw_word.ends_with('.') { end - 1 } else { end };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        "en" => match lower.trim_end_matches('.') {
            "thousand" | "million" | "billion" | "trillion" => {
                let clean_end = if raw_word.ends_with('.') { end - 1 } else { end };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        "fr" => match lower.trim_end_matches('.') {
            "mille" | "million" | "millions" | "milliard" | "milliards" | "billion" | "billions" => {
                let clean_end = if raw_word.ends_with('.') { end - 1 } else { end };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        "es" => match lower.trim_end_matches('.') {
            "mil" | "millón" | "millones" | "billón" | "billones" => {
                let clean_end = if raw_word.ends_with('.') { end - 1 } else { end };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        "it" => match lower.trim_end_matches('.') {
            "mila" | "milione" | "milioni" | "miliardo" | "miliardi" | "bilione" | "bilioni" => {
                let clean_end = if raw_word.ends_with('.') { end - 1 } else { end };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        "pt" => match lower.trim_end_matches('.') {
            "mil" | "milhão" | "milhões" | "bilhão" | "bilhões" | "trilhão" | "trilhões" => {
                let clean_end = if raw_word.ends_with('.') { end - 1 } else { end };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        _ => None,
    }
}

fn verbalize_currency(
    sign: Option<char>,
    num: &ParsedNumber,
    words: crate::lang::CurrencyWords,
    magnitude: Option<&str>,
    lang: &dyn LanguageNormalizer,
) -> String {
    let mut parts = Vec::new();
    if let Some(s) = sign {
        parts.push(if s == '+' {
            lang.plus_word().to_string()
        } else {
            lang.minus_word().to_string()
        });
    }

    if let Some(mag) = magnitude {
        let n_word = verbalize_parsed_number(num, lang, CardinalContext::BeforeUnit(words.gender));
        parts.push(n_word);
        parts.push(mag.to_string());
        parts.push(words.plural.to_string());
        return parts.join(" ");
    }

    if let (Some(frac), Some(int_val)) = (&num.frac_str, num.as_u64()) {
        if frac.len() == 2 && !num.is_zero_leading_multi() {
            if let Ok(cents) = frac.parse::<u64>() {
                if let (Some(sub_sg), Some(sub_pl)) = (words.sub_singular, words.sub_plural) {
                    if int_val > 0 {
                        let main_word = lang.cardinal(int_val, CardinalContext::BeforeUnit(words.gender));
                        let main_unit = if int_val == 1 { words.singular } else { words.plural };
                        if cents == 0 {
                            parts.push(format!("{main_word} {main_unit}"));
                            return parts.join(" ");
                        }
                        let cents_word =
                            lang.cardinal(cents, CardinalContext::BeforeUnit(GrammaticalGender::Masculine));
                        let sub_unit = if cents == 1 { sub_sg } else { sub_pl };
                        parts.push(lang.format_currency_with_cents(
                            &main_word,
                            main_unit,
                            &cents_word,
                            sub_unit,
                        ));
                        return parts.join(" ");
                    } else if cents > 0 {
                        let cents_word =
                            lang.cardinal(cents, CardinalContext::BeforeUnit(GrammaticalGender::Masculine));
                        let sub_unit = if cents == 1 { sub_sg } else { sub_pl };
                        parts.push(format!("{cents_word} {sub_unit}"));
                        return parts.join(" ");
                    }
                }
            }
        }
    }

    let ctx = if num.frac_str.is_some() {
        CardinalContext::Standalone
    } else {
        CardinalContext::BeforeUnit(words.gender)
    };
    let n_word = verbalize_parsed_number(num, lang, ctx);
    let unit = if num.is_plural() {
        words.plural
    } else {
        words.singular
    };
    parts.push(n_word);
    parts.push(unit.to_string());
    parts.join(" ")
}

// ============================================================================
// Percentages, Permille, Vulgar/Slash Fractions & Ratios
// ============================================================================

fn apply_percent_fraction_ratio_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    let style = lang.number_style();
    let mut out = Vec::with_capacity(segs.len());

    for seg in segs {
        let Segment::Raw(text) = seg else {
            out.push(seg);
            continue;
        };
        let chars: Vec<char> = text.chars().collect();
        let byte_offsets: Vec<usize> = text
            .char_indices()
            .map(|(b, _)| b)
            .chain(std::iter::once(text.len()))
            .collect();

        let mut cursor_char = 0usize;
        let mut i = 0usize;

        while i < chars.len() {
            // 1. Unicode vulgar fraction (`½`, `2 ½`, `2½`)
            if let Some((num, den)) = vulgar_fraction_value(chars[i]) {
                if let Some(frac_word) = lang.format_fraction(num, den) {
                    let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                    let after = &text[byte_offsets[i + 1]..];
                    push_spaced_segment(&mut out, before, frac_word, after);
                    cursor_char = i + 1;
                    i += 1;
                    continue;
                }
            }

            let can_take_sign = i == 0
                || (!chars[i - 1].is_alphanumeric() && !matches!(chars[i - 1], '.' | ','));

            // 2. Signed or unsigned number followed by `%`, `‰`, vulgar fraction, `/den`, or `:rhs` ratio
            if can_take_sign && (chars[i].is_ascii_digit() || matches!(chars[i], '+' | '-')) {
                let (sign_opt, num_start) = if matches!(chars[i], '+' | '-') {
                    let p = skip_spaces(&chars, i + 1);
                    let tight_or_plus = chars[i] == '+' || p == i + 1;
                    if tight_or_plus && p < chars.len() && chars[p].is_ascii_digit() {
                        (Some(chars[i]), p)
                    } else {
                        i += 1;
                        continue;
                    }
                } else {
                    (None, i)
                };

                if let Some(num) = parse_number_at(&chars, num_start, style) {
                    let after_ws = skip_spaces(&chars, num.end_idx);

                    // 2a. `%` or `‰`
                    if after_ws < chars.len() && matches!(chars[after_ws], '%' | '‰') {
                        let unit = if chars[after_ws] == '%' {
                            lang.percent_word()
                        } else {
                            lang.permille_word()
                        };
                        let mut spoken = String::new();
                        if let Some(s) = sign_opt {
                            spoken.push_str(if s == '+' {
                                lang.plus_word()
                            } else {
                                lang.minus_word()
                            });
                            spoken.push(' ');
                        }
                        spoken.push_str(&verbalize_parsed_number(
                            &num,
                            lang,
                            CardinalContext::BeforeUnit(GrammaticalGender::Neuter),
                        ));
                        spoken.push(' ');
                        spoken.push_str(unit);
                        let end_char = after_ws + 1;
                        let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                        let after = &text[byte_offsets[end_char]..];
                        push_spaced_segment(&mut out, before, spoken, after);
                        cursor_char = end_char;
                        i = end_char;
                        continue;
                    }

                    // 2b. Integer + vulgar fraction (`2 ½` or `2½`)
                    if sign_opt.is_none()
                        && num.frac_str.is_none()
                        && after_ws < chars.len()
                    {
                        if let Some((f_num, f_den)) = vulgar_fraction_value(chars[after_ws]) {
                            if let Some(frac_word) = lang.format_fraction(f_num, f_den) {
                                let int_word =
                                    verbalize_parsed_number(&num, lang, CardinalContext::Standalone);
                                let spoken = format!("{int_word} {} {frac_word}", lang.and_word());
                                let end_char = after_ws + 1;
                                let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                                let after = &text[byte_offsets[end_char]..];
                                push_spaced_segment(&mut out, before, spoken, after);
                                cursor_char = end_char;
                                i = end_char;
                                continue;
                            }
                        }
                    }

                    // 2c. Slash fraction `N/D` or `24/7`
                    if sign_opt.is_none()
                        && num.frac_str.is_none()
                        && num.end_idx < chars.len()
                        && chars[num.end_idx] == '/'
                        && num.end_idx + 1 < chars.len()
                        && chars[num.end_idx + 1].is_ascii_digit()
                    {
                        if let Some(den) = parse_number_at(&chars, num.end_idx + 1, style) {
                            let not_chained = den.end_idx >= chars.len()
                                || !matches!(chars[den.end_idx], '/' | '.' | ',');
                            if not_chained && den.frac_str.is_none() {
                                if let (Some(n_val), Some(d_val)) = (num.as_u64(), den.as_u64()) {
                                    if n_val == 24 && d_val == 7 {
                                        let spoken = lang.format_24_7().to_string();
                                        let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                                        let after = &text[byte_offsets[den.end_idx]..];
                                        push_spaced_segment(&mut out, before, spoken, after);
                                        cursor_char = den.end_idx;
                                        i = den.end_idx;
                                        continue;
                                    }
                                    if matches!(d_val, 2 | 3 | 4 | 5 | 6 | 8 | 10 | 12 | 16 | 100) {
                                        if let Some(spoken) = lang.format_fraction(n_val, d_val) {
                                            let before =
                                                &text[byte_offsets[cursor_char]..byte_offsets[i]];
                                            let after = &text[byte_offsets[den.end_idx]..];
                                            push_spaced_segment(&mut out, before, spoken, after);
                                            cursor_char = den.end_idx;
                                            i = den.end_idx;
                                            continue;
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // 2d. Ratio `A:B` (after Times pass already resolved valid times)
                    if sign_opt.is_none()
                        && num.frac_str.is_none()
                        && num.end_idx < chars.len()
                        && chars[num.end_idx] == ':'
                        && num.end_idx + 1 < chars.len()
                        && chars[num.end_idx + 1].is_ascii_digit()
                    {
                        if let Some(rhs) = parse_number_at(&chars, num.end_idx + 1, style) {
                            let not_chained = rhs.end_idx >= chars.len()
                                || chars[rhs.end_idx] != ':';
                            if not_chained && rhs.frac_str.is_none() {
                                let lhs_w = verbalize_parsed_number(
                                    &num,
                                    lang,
                                    CardinalContext::Standalone,
                                );
                                let rhs_w = verbalize_parsed_number(
                                    &rhs,
                                    lang,
                                    CardinalContext::Standalone,
                                );
                                let spoken = format!("{lhs_w} {} {rhs_w}", lang.ratio_word());
                                let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                                let after = &text[byte_offsets[rhs.end_idx]..];
                                push_spaced_segment(&mut out, before, spoken, after);
                                cursor_char = rhs.end_idx;
                                i = rhs.end_idx;
                                continue;
                            }
                        }
                    }
                }
            }

            i += 1;
        }

        if cursor_char < chars.len() {
            out.push(Segment::Raw(text[byte_offsets[cursor_char]..].to_string()));
        }
    }
    out
}

fn vulgar_fraction_value(ch: char) -> Option<(u64, u64)> {
    match ch {
        '½' => Some((1, 2)),
        '⅓' => Some((1, 3)),
        '⅔' => Some((2, 3)),
        '¼' => Some((1, 4)),
        '¾' => Some((3, 4)),
        '⅕' => Some((1, 5)),
        '⅖' => Some((2, 5)),
        '⅗' => Some((3, 5)),
        '⅘' => Some((4, 5)),
        '⅙' => Some((1, 6)),
        '⅚' => Some((5, 6)),
        '⅛' => Some((1, 8)),
        '⅜' => Some((3, 8)),
        '⅝' => Some((5, 8)),
        '⅞' => Some((7, 8)),
        _ => None,
    }
}

// ============================================================================
// Numeric Ranges (with optional trailing unit or currency)
// ============================================================================

fn apply_range_pass(
    segs: Vec<Segment>,
    lang: &dyn LanguageNormalizer,
    config: &NormalizerConfig,
) -> Vec<Segment> {
    let style = lang.number_style();
    let mut out = Vec::with_capacity(segs.len());

    for seg in segs {
        let Segment::Raw(text) = seg else {
            out.push(seg);
            continue;
        };
        let chars: Vec<char> = text.chars().collect();
        let byte_offsets: Vec<usize> = text
            .char_indices()
            .map(|(b, _)| b)
            .chain(std::iter::once(text.len()))
            .collect();

        let mut cursor_char = 0usize;
        let mut i = 0usize;

        while i < chars.len() {
            let can_take_sign = i == 0
                || (!chars[i - 1].is_alphanumeric() && !matches!(chars[i - 1], '.' | ','));
            let (lhs_sign, lhs_start) = if can_take_sign
                && matches!(chars[i], '+' | '-')
                && i + 1 < chars.len()
                && chars[i + 1].is_ascii_digit()
            {
                (Some(chars[i]), i + 1)
            } else {
                (None, i)
            };

            let prev_is_letter_or_dash = lhs_sign.is_none()
                && i > 0
                && (chars[i - 1].is_alphabetic()
                    || matches!(chars[i - 1], '-' | '\u{2013}' | '\u{2014}'));
            if chars[lhs_start].is_ascii_digit() && !prev_is_letter_or_dash {
                if let Some(lhs) = parse_number_at(&chars, lhs_start, style) {
                    let mut dash_pos = lhs.end_idx;
                    let has_spaces = dash_pos < chars.len() && chars[dash_pos] == ' ';
                    while dash_pos < chars.len() && chars[dash_pos] == ' ' {
                        dash_pos += 1;
                    }
                    if dash_pos < chars.len()
                        && matches!(chars[dash_pos], '\u{2013}' | '\u{2014}' | '-')
                    {
                        let dash_ch = chars[dash_pos];
                        let rhs_sign_pos = skip_spaces(&chars, dash_pos + 1);
                        let allow_dash = dash_ch != '-'
                            || (!has_spaces && rhs_sign_pos == dash_pos + 1)
                            || (has_spaces && rhs_sign_pos > dash_pos + 1);

                        let (rhs_sign, rhs_start) = if allow_dash
                            && (dash_ch != '-' || has_spaces)
                            && rhs_sign_pos < chars.len()
                            && matches!(chars[rhs_sign_pos], '+' | '-')
                            && rhs_sign_pos + 1 < chars.len()
                            && chars[rhs_sign_pos + 1].is_ascii_digit()
                        {
                            (Some(chars[rhs_sign_pos]), rhs_sign_pos + 1)
                        } else {
                            (None, rhs_sign_pos)
                        };

                        if allow_dash && rhs_start < chars.len() && chars[rhs_start].is_ascii_digit()
                        {
                            if let Some(rhs) = parse_number_at(&chars, rhs_start, style) {
                                // Check if both sides look like a year range (`2020–2026`, `1990–1999`)
                                let is_year_range = lhs_sign.is_none()
                                    && rhs_sign.is_none()
                                    && lhs.frac_str.is_none()
                                    && rhs.frac_str.is_none()
                                    && lhs.int_str.len() == 4
                                    && rhs.int_str.len() == 4
                                    && (lhs.end_idx - lhs_start) == 4
                                    && (rhs.end_idx - rhs_start) == 4
                                    && lhs.as_u64().zip(rhs.as_u64()).is_some_and(|(a, b)| {
                                        (1100..=2099).contains(&a)
                                            && (1100..=2099).contains(&b)
                                            && a < b
                                    });

                                let (lhs_spoken, rhs_spoken, final_end, trailing_unit) =
                                    if is_year_range {
                                        let y1 = lhs.as_u64().unwrap_or(0);
                                        let y2 = rhs.as_u64().unwrap_or(0);
                                        (
                                            lang.year(y1, config.year_style),
                                            lang.year(y2, config.year_style),
                                            rhs.end_idx,
                                            None,
                                        )
                                    } else {
                                        // Check optional trailing unit or currency (`10–15 km`, `10–15 €`, `10–15 %`)
                                        let after_rhs = skip_spaces(&chars, rhs.end_idx);
                                        if after_rhs < chars.len() && chars[after_rhs] == '%' {
                                            (
                                                format_signed_parsed(
                                                    lhs_sign,
                                                    &lhs,
                                                    lang,
                                                    CardinalContext::Standalone,
                                                ),
                                                format_signed_parsed(
                                                    rhs_sign,
                                                    &rhs,
                                                    lang,
                                                    CardinalContext::BeforeUnit(
                                                        GrammaticalGender::Neuter,
                                                    ),
                                                ),
                                                after_rhs + 1,
                                                Some(lang.percent_word().to_string()),
                                            )
                                        } else if let Some((cur_key, after_cur)) =
                                            match_currency_at(&chars, after_rhs, true)
                                        {
                                            if let Some(cw) = lang.currency(cur_key) {
                                                (
                                                    format_signed_parsed(
                                                        lhs_sign,
                                                        &lhs,
                                                        lang,
                                                        CardinalContext::Standalone,
                                                    ),
                                                    format_signed_parsed(
                                                        rhs_sign,
                                                        &rhs,
                                                        lang,
                                                        CardinalContext::BeforeUnit(cw.gender),
                                                    ),
                                                    after_cur,
                                                    Some(cw.plural.to_string()),
                                                )
                                            } else {
                                                (
                                                    format_signed_parsed(
                                                        lhs_sign,
                                                        &lhs,
                                                        lang,
                                                        CardinalContext::Standalone,
                                                    ),
                                                    format_signed_parsed(
                                                        rhs_sign,
                                                        &rhs,
                                                        lang,
                                                        CardinalContext::Standalone,
                                                    ),
                                                    rhs.end_idx,
                                                    None,
                                                )
                                            }
                                        } else if let Some((unit_word, unit_end, ctx)) =
                                            match_unit_after_number(&chars, rhs.end_idx, &rhs, lang)
                                        {
                                            (
                                                format_signed_parsed(
                                                    lhs_sign,
                                                    &lhs,
                                                    lang,
                                                    CardinalContext::Standalone,
                                                ),
                                                format_signed_parsed(rhs_sign, &rhs, lang, ctx),
                                                unit_end,
                                                Some(unit_word),
                                            )
                                        } else {
                                            (
                                                format_signed_parsed(
                                                    lhs_sign,
                                                    &lhs,
                                                    lang,
                                                    CardinalContext::Standalone,
                                                ),
                                                format_signed_parsed(
                                                    rhs_sign,
                                                    &rhs,
                                                    lang,
                                                    CardinalContext::Standalone,
                                                ),
                                                rhs.end_idx,
                                                None,
                                            )
                                        }
                                    };

                                let spoken = if let Some(unit) = trailing_unit {
                                    format!(
                                        "{lhs_spoken} {} {rhs_spoken} {unit}",
                                        lang.range_word()
                                    )
                                } else {
                                    format!("{lhs_spoken} {} {rhs_spoken}", lang.range_word())
                                };
                                let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                                let after = &text[byte_offsets[final_end]..];
                                push_spaced_segment(&mut out, before, spoken, after);
                                cursor_char = final_end;
                                i = final_end;
                                continue;
                            }
                        }
                    }
                }
            }
            i += 1;
        }

        if cursor_char < chars.len() {
            out.push(Segment::Raw(text[byte_offsets[cursor_char]..].to_string()));
        }
    }
    out
}

// ============================================================================
// Units, Temperatures, Magnitudes & English Decades
// ============================================================================

fn apply_unit_and_magnitude_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    // Handle English decades (`1980s`, `1990s`, `2020s`) before `s` unit matching.
    let segs = if lang.code() == "en" {
        apply_raw_regex_pass(segs, &RE_EN_DECADE, |m, _, _| {
            let y: u64 = m[..4].parse().ok()?;
            Some(en_decade(y))
        })
    } else {
        segs
    };

    let style = lang.number_style();
    let mut out = Vec::with_capacity(segs.len());

    for seg in segs {
        let Segment::Raw(text) = seg else {
            out.push(seg);
            continue;
        };
        let chars: Vec<char> = text.chars().collect();
        let byte_offsets: Vec<usize> = text
            .char_indices()
            .map(|(b, _)| b)
            .chain(std::iter::once(text.len()))
            .collect();

        let mut cursor_char = 0usize;
        let mut i = 0usize;

        while i < chars.len() {
            let can_take_sign = i == 0
                || (!chars[i - 1].is_alphanumeric() && !matches!(chars[i - 1], '.' | ','));
            if can_take_sign && (chars[i].is_ascii_digit() || matches!(chars[i], '+' | '-')) {
                let (sign_opt, num_start) = if matches!(chars[i], '+' | '-') {
                    let p = skip_spaces(&chars, i + 1);
                    let tight_or_plus = chars[i] == '+' || p == i + 1;
                    if tight_or_plus && p < chars.len() && chars[p].is_ascii_digit() {
                        (Some(chars[i]), p)
                    } else {
                        i += 1;
                        continue;
                    }
                } else {
                    (None, i)
                };

                if let Some(num) = parse_number_at(&chars, num_start, style) {
                    if let Some((unit_word, unit_end, ctx)) =
                        match_unit_after_number(&chars, num.end_idx, &num, lang)
                    {
                        let mut spoken = String::new();
                        if let Some(s) = sign_opt {
                            spoken.push_str(if s == '+' {
                                lang.plus_word()
                            } else {
                                lang.minus_word()
                            });
                            spoken.push(' ');
                        }
                        let num_ctx = if num.frac_str.is_some() {
                            CardinalContext::Standalone
                        } else {
                            ctx
                        };
                        spoken.push_str(&verbalize_parsed_number(&num, lang, num_ctx));
                        spoken.push(' ');
                        spoken.push_str(&unit_word);

                        let before = &text[byte_offsets[cursor_char]..byte_offsets[i]];
                        let after = &text[byte_offsets[unit_end]..];
                        push_spaced_segment(&mut out, before, spoken, after);
                        cursor_char = unit_end;
                        i = unit_end;
                        continue;
                    }
                }
            }
            i += 1;
        }

        if cursor_char < chars.len() {
            out.push(Segment::Raw(text[byte_offsets[cursor_char]..].to_string()));
        }
    }
    out
}

fn en_decade(y: u64) -> String {
    let base = crate::lang::en::en_year(y, crate::config::YearStyle::Natural);
    let mut parts: Vec<&str> = base.split(' ').collect();
    if let Some(last) = parts.pop() {
        let plural = match last {
            "twenty" => "twenties".to_string(),
            "thirty" => "thirties".to_string(),
            "forty" => "forties".to_string(),
            "fifty" => "fifties".to_string(),
            "sixty" => "sixties".to_string(),
            "seventy" => "seventies".to_string(),
            "eighty" => "eighties".to_string(),
            "ninety" => "nineties".to_string(),
            w => format!("{w}s"),
        };
        parts.push(&plural);
        return parts.join(" ");
    }
    base
}

fn match_unit_after_number(
    chars: &[char],
    num_end: usize,
    num: &ParsedNumber,
    lang: &dyn LanguageNormalizer,
) -> Option<(String, usize, CardinalContext)> {
    let after_ws = skip_spaces(chars, num_end);
    if after_ws >= chars.len() {
        return None;
    }

    let plural = num.is_plural();

    // 1. Temperature / Degree (`°C`, `°F`, `°` — note: in Italian, bare `1°` without C/F can be ordinal!)
    if chars[after_ws] == '°' {
        let deg = lang.degree_word(plural);
        if after_ws + 1 < chars.len() && matches!(chars[after_ws + 1], 'C' | 'F') {
            let after_u = after_ws + 2;
            if after_u >= chars.len() || !chars[after_u].is_alphanumeric() {
                let scale = if chars[after_ws + 1] == 'C' {
                    "Celsius"
                } else {
                    "Fahrenheit"
                };
                return Some((
                    format!("{deg} {scale}"),
                    after_u,
                    CardinalContext::BeforeUnit(GrammaticalGender::Neuter),
                ));
            }
        }
        // In Italian, `1°`..`31°` without space before `°` or without C/F is commonly ordinal (`1° piano`, `1° gennaio`).
        if lang.code() == "it" && after_ws == num_end && num.as_u64().is_some_and(|v| (1..=100).contains(&v)) {
            return None;
        }
        if after_ws + 1 >= chars.len() || !chars[after_ws + 1].is_alphanumeric() {
            return Some((
                deg.to_string(),
                after_ws + 1,
                CardinalContext::BeforeUnit(GrammaticalGender::Neuter),
            ));
        }
    }

    // 2. Language unit table (longest symbol match first, case-sensitive to avoid `a`/`in`/`m` collisions).
    let mut best: Option<(usize, &crate::lang::UnitWords)> = None;
    for unit in lang.units() {
        let u_chars: Vec<char> = unit.symbol.chars().collect();
        if after_ws + u_chars.len() > chars.len() {
            continue;
        }
        if chars[after_ws..after_ws + u_chars.len()] != u_chars[..] {
            continue;
        }
        let end = after_ws + u_chars.len();
        // Require right word boundary unless symbol ends with `.` or `²` or `³`.
        if !unit.symbol.ends_with(['.', '²', '³'])
            && end < chars.len()
            && chars[end].is_alphanumeric()
        {
            continue;
        }
        // Special guard for bare `s` / `h` / `m` / `g` / `l` / `t` / `M` / `B` when attached vs spaced:
        // Reject if followed immediately by `/` or `²` or `³` (should match longer unit instead, handled by longest match).
        if best.is_none_or(|(best_len, _)| u_chars.len() > best_len) {
            best = Some((u_chars.len(), unit));
        }
    }

    if let Some((len, u)) = best {
        let word = if plural { u.plural } else { u.singular };
        return Some((
            word.to_string(),
            after_ws + len,
            CardinalContext::BeforeUnit(u.gender),
        ));
    }

    None
}

// ============================================================================
// Step 4a: Abbreviations
// ============================================================================

fn apply_abbreviations_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    let mut rules: Vec<&crate::lang::AbbreviationRule> = lang.abbreviations().iter().collect();
    rules.sort_by_key(|r| std::cmp::Reverse(r.abbr.chars().count()));

    let mut out = Vec::with_capacity(segs.len());
    for seg in segs {
        let Segment::Raw(text) = seg else {
            out.push(seg);
            continue;
        };
        let mut cursor = 0usize;
        let mut i = 0usize;

        while i < text.len() {
            if !text.is_char_boundary(i) {
                i += 1;
                continue;
            }
            if !has_left_boundary(&text, i) {
                let step = text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                i += step;
                continue;
            }

            let mut matched = None;
            for rule in &rules {
                let slice = &text[i..];
                let hit = if rule.case_sensitive {
                    slice.starts_with(rule.abbr)
                } else if rule.abbr.is_ascii() {
                    slice.len() >= rule.abbr.len()
                        && slice.is_char_boundary(rule.abbr.len())
                        && slice[..rule.abbr.len()].eq_ignore_ascii_case(rule.abbr)
                } else {
                    let lower_prefix: String = slice.chars().take(rule.abbr.chars().count()).collect::<String>().to_lowercase();
                    lower_prefix == rule.abbr.to_lowercase()
                };
                if !hit {
                    continue;
                }
                let end = if rule.case_sensitive || rule.abbr.is_ascii() {
                    i + rule.abbr.len()
                } else {
                    slice
                        .char_indices()
                        .nth(rule.abbr.chars().count())
                        .map(|(b, _)| i + b)
                        .unwrap_or(text.len())
                };
                // Right boundary check: if abbr does NOT end with `.`, strict boundary required.
                // If abbr DOES end with `.`, next char cannot be alphanumeric unless preceded by space/punct, wait:
                // e.g. `Dr.Müller` -> allow, `ca.10` -> allow, `etc.pp` -> allow. Just make sure it's not inside `approx.`.
                if !rule.abbr.ends_with('.') && !has_right_boundary(&text, end) {
                    continue;
                }
                matched = Some((end, *rule));
                break;
            }

            if let Some((end, rule)) = matched {
                let before = &text[cursor..i];
                let after = &text[end..];
                let mut exp = rule.expansion.to_string();
                // Preserve sentence-final period for terminal abbreviations like `usw.` / `etc.` at end of sentence/line.
                if rule.abbr.ends_with('.') && is_sentence_ending_abbr(rule.abbr) {
                    let at_end_or_nl = after.trim().is_empty() || after.starts_with('\n');
                    if at_end_or_nl {
                        exp.push('.');
                    }
                }
                push_spaced_segment(&mut out, before, exp, after);
                cursor = end;
                i = end;
            } else {
                let step = text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                i += step;
            }
        }

        if cursor < text.len() {
            out.push(Segment::Raw(text[cursor..].to_string()));
        }
    }
    out
}

fn is_sentence_ending_abbr(abbr: &str) -> bool {
    matches!(
        abbr.to_ascii_lowercase().as_str(),
        "usw." | "etc." | "u.s.w." | "u. a." | "u.a." | "ecc." | "e.t.c."
    )
}

// ============================================================================
// Step 5a: Pronunciation Lexicon
// ============================================================================

fn apply_lexicon_pass(segs: Vec<Segment>, entries: &[(String, LexiconEntry)]) -> Vec<Segment> {
    if entries.is_empty() {
        return segs;
    }
    let mut out = Vec::with_capacity(segs.len());
    for seg in segs {
        let Segment::Raw(text) = seg else {
            out.push(seg);
            continue;
        };
        let mut remaining = text.as_str();
        while !remaining.is_empty() {
            if let Some((start, end, rep)) = Lexicon::find_next_match(remaining, entries) {
                let before = &remaining[..start];
                let after = &remaining[end..];
                push_spaced_segment(&mut out, before, rep, after);
                remaining = after;
            } else {
                out.push(Segment::Raw(remaining.to_string()));
                break;
            }
        }
    }
    out
}

// ============================================================================
// Step 4b: Unknown Uppercase Acronyms
// ============================================================================

fn apply_unknown_acronym_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    apply_raw_regex_pass(segs, &RE_UPPER_ACRONYM, |m, before, after| {
        // Strict Unicode word boundaries (prevent matching inside accented uppercase words like `ÜBER` or `ÉTÉ`).
        if before.chars().next_back().is_some_and(|c| c.is_alphanumeric()) {
            return None;
        }
        if after.chars().next().is_some_and(|c| c.is_alphanumeric()) {
            return None;
        }
        if !should_spell_acronym(m, lang) {
            return None;
        }
        let spelled: Vec<&str> = m.chars().filter_map(|c| lang.spell_letter(c)).collect();
        if spelled.is_empty() {
            None
        } else {
            Some(spelled.join(" "))
        }
    })
}

fn should_spell_acronym(token: &str, lang: &dyn LanguageNormalizer) -> bool {
    if lang.is_known_word_not_acronym(token) {
        return false;
    }
    if matches!(
        token,
        "CPU" | "GPU" | "TPU" | "USB" | "URL" | "USA" | "IBM" | "AMD" | "API" | "CLI" | "SDK"
            | "SLA" | "SSO" | "MFA" | "OTP" | "NFC" | "LTE" | "SIM" | "PIN"
    ) && !lang.is_known_word_not_acronym(token)
    {
        // Note: `SIM` / `PIN` are in `is_known_word_not_acronym` so they are pronounced as words.
        return true;
    }
    if lang.is_curated_spell_acronym(token) {
        return true;
    }
    let is_vowel = |c: char| matches!(c, 'A' | 'E' | 'I' | 'O' | 'U' | 'Y');
    let vowel_count = token.chars().filter(|&c| is_vowel(c)).count();
    if vowel_count == 0 {
        return true;
    }
    // 3+ consecutive consonants
    let mut consec = 0usize;
    for ch in token.chars() {
        if is_vowel(ch) {
            consec = 0;
        } else {
            consec += 1;
            if consec >= 3 {
                return true;
            }
        }
    }
    // Ends with consonant + Q/V/W/X/J (e.g. `BMW`, `SQL`, `GTX`)
    let chars: Vec<char> = token.chars().collect();
    if chars.len() >= 2 {
        let prev = chars[chars.len() - 2];
        let last = chars[chars.len() - 1];
        if !is_vowel(prev) && matches!(last, 'Q' | 'V' | 'W' | 'X' | 'J') {
            return true;
        }
    }
    false
}

// ============================================================================
// Step 5b: Remaining Standalone Symbols
// ============================================================================

fn apply_symbol_pass(segs: Vec<Segment>, lang: &dyn LanguageNormalizer) -> Vec<Segment> {
    let mut out = Vec::with_capacity(segs.len());
    for seg in segs {
        let Segment::Raw(text) = seg else {
            out.push(seg);
            continue;
        };
        let mut buf = String::with_capacity(text.len());
        let chars: Vec<char> = text.chars().collect();
        for (i, &ch) in chars.iter().enumerate() {
            let prev_space = i == 0 || chars[i - 1].is_whitespace();
            let next_space = i + 1 >= chars.len() || chars[i + 1].is_whitespace();
            match ch {
                '&' if prev_space && next_space => buf.push_str(lang.and_word()),
                '&' => {
                    if !buf.ends_with(' ') && !buf.is_empty() {
                        buf.push(' ');
                    }
                    buf.push_str(lang.and_word());
                    if !next_space {
                        buf.push(' ');
                    }
                }
                '@' => {
                    if !buf.ends_with(' ') && !buf.is_empty() {
                        buf.push(' ');
                    }
                    buf.push_str(lang.at_word());
                    if !next_space {
                        buf.push(' ');
                    }
                }
                '§' => {
                    let word = match lang.code() {
                        "de" => "Paragraph",
                        "en" => "section",
                        "fr" => "article",
                        "es" => "artículo",
                        "it" => "articolo",
                        "pt" => "artigo",
                        _ => "section",
                    };
                    if !buf.ends_with(' ') && !buf.is_empty() {
                        buf.push(' ');
                    }
                    buf.push_str(word);
                    if !next_space {
                        buf.push(' ');
                    }
                }
                '=' => {
                    let word = match lang.code() {
                        "de" => "gleich",
                        "en" => "equals",
                        "fr" => "égale",
                        "es" => "igual a",
                        "it" => "uguale a",
                        "pt" => "igual a",
                        _ => "equals",
                    };
                    if !buf.ends_with(' ') && !buf.is_empty() {
                        buf.push(' ');
                    }
                    buf.push_str(word);
                    if !next_space {
                        buf.push(' ');
                    }
                }
                '\u{2212}' => {
                    if !buf.ends_with(' ') && !buf.is_empty() {
                        buf.push(' ');
                    }
                    buf.push_str(lang.minus_word());
                    if !next_space {
                        buf.push(' ');
                    }
                }
                '×' => {
                    let word = match lang.code() {
                        "de" => "mal",
                        "en" => "times",
                        "fr" => "fois",
                        "es" => "por",
                        "it" => "per",
                        "pt" => "vezes",
                        _ => "times",
                    };
                    if !buf.ends_with(' ') && !buf.is_empty() {
                        buf.push(' ');
                    }
                    buf.push_str(word);
                    if !next_space {
                        buf.push(' ');
                    }
                }
                '÷' => {
                    let word = match lang.code() {
                        "de" => "geteilt durch",
                        "en" => "divided by",
                        "fr" => "divisé par",
                        "es" => "dividido entre",
                        "it" => "diviso",
                        "pt" => "dividido por",
                        _ => "divided by",
                    };
                    if !buf.ends_with(' ') && !buf.is_empty() {
                        buf.push(' ');
                    }
                    buf.push_str(word);
                    if !next_space {
                        buf.push(' ');
                    }
                }
                '#' | '|' | '~' | '^' | '\\' | '©' | '®' | '™' => {
                    if !buf.ends_with(' ') && !buf.is_empty() && !next_space {
                        buf.push(' ');
                    }
                }
                '/' => {
                    // Clean remaining standalone `/` between words (e.g. `und/oder` -> `und oder`)
                    if !buf.ends_with(' ') && !buf.is_empty() {
                        buf.push(' ');
                    }
                }
                _ => buf.push(ch),
            }
        }
        out.push(Segment::Raw(buf));
    }
    out
}

fn format_signed_parsed(
    sign: Option<char>,
    num: &ParsedNumber,
    lang: &dyn LanguageNormalizer,
    ctx: CardinalContext,
) -> String {
    let base = verbalize_parsed_number(num, lang, ctx);
    match sign {
        Some('+') => format!("{} {base}", lang.plus_word()),
        Some('-') => format!("{} {base}", lang.minus_word()),
        _ => base,
    }
}

fn skip_spaces(chars: &[char], mut idx: usize) -> usize {
    while idx < chars.len() && chars[idx] == ' ' {
        idx += 1;
    }
    idx
}
