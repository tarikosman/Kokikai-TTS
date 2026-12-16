use crate::config::NormalizerConfig;
use crate::lang::{digits_to_words, first_word, has_left_boundary, has_right_boundary, last_word, CardinalContext, GrammaticalGender, LanguageNormalizer, NumberCase, NumberFormatStyle};
use crate::spans::Segment;

/// Result of parsing a localized numeric literal at a char offset.
#[derive(Debug, Clone)]
pub struct ParsedNumber {
    pub int_str: String,
    pub frac_str: Option<String>,
    pub end_idx: usize,
}

impl ParsedNumber {
    pub fn is_zero_leading_multi(&self) -> bool {
        self.int_str.len() > 1 && self.int_str.starts_with('0')
    }

    pub fn as_u64(&self) -> Option<u64> {
        if self.int_str.len() > 15 {
            return None;
        }
        self.int_str.parse::<u64>().ok()
    }

    pub fn is_one(&self) -> bool {
        self.frac_str.is_none() && self.as_u64() == Some(1)
    }

    pub fn is_plural(&self) -> bool {
        !self.is_one()
    }
}

/// Strictly parses a localized number starting at `chars[start]` (which must be an ASCII digit).
/// Rejects malformed groupings such as dates (`15.01.2026`), IPs (`192.168.0.1`), or versions (`2.0.1`).
pub fn parse_number_at(chars: &[char], start: usize, style: NumberFormatStyle) -> Option<ParsedNumber> {
    if start >= chars.len() || !chars[start].is_ascii_digit() {
        return None;
    }

    let mut idx = start;
    let mut digits_only = String::new();
    while idx < chars.len() && chars[idx].is_ascii_digit() {
        digits_only.push(chars[idx]);
        idx += 1;
    }

    let thousands_sep = style.thousands_sep;
    let decimal_sep = style.decimal_sep;

    // 1. Swiss apostrophe thousands (`1'234` or `1'234.56` or `1'234,56`)
    if idx < chars.len() && chars[idx] == '\'' {
        if let Some(parsed) = try_parse_grouped(chars, start, &['\''], &[decimal_sep, '.']) {
            return Some(parsed);
        }
    }

    // 2. Space thousands grouping (French: `64 441` or `1 000,50`)
    if style.allow_space_thousands && idx < chars.len() && chars[idx] == ' ' {
        if let Some(parsed) = try_parse_grouped(chars, start, &[' '], &[decimal_sep]) {
            return Some(parsed);
        }
    }

    // 3. Locale thousands separator (`.` for DE/ES/IT/PT/FR, `,` for EN)
    if idx < chars.len() && chars[idx] == thousands_sep {
        if let Some(parsed) = try_parse_grouped(chars, start, &[thousands_sep], &[decimal_sep]) {
            return Some(parsed);
        }
    }

    // 4. Locale decimal separator (`2,6`, `16.50`, `2,000`)
    if idx < chars.len() && chars[idx] == decimal_sep {
        let mut frac = String::new();
        let mut f_idx = idx + 1;
        while f_idx < chars.len() && chars[f_idx].is_ascii_digit() {
            frac.push(chars[f_idx]);
            f_idx += 1;
        }
        if !frac.is_empty()
            && !(f_idx + 1 < chars.len()
                && matches!(chars[f_idx], '.' | ',')
                && chars[f_idx + 1].is_ascii_digit())
        {
            return Some(ParsedNumber {
                int_str: digits_only,
                frac_str: Some(frac),
                end_idx: f_idx,
            });
        }
    }

    // 5. Fallback for foreign single-dot decimal in comma-decimal languages (e.g., `3.14` or `€19.99` in DE).
    // Requires fractional length != 3 so `64.441` is handled as thousands in step 3, not as decimal here.
    if decimal_sep == ',' && idx < chars.len() && chars[idx] == '.' {
        let mut frac = String::new();
        let mut f_idx = idx + 1;
        while f_idx < chars.len() && chars[f_idx].is_ascii_digit() {
            frac.push(chars[f_idx]);
            f_idx += 1;
        }
        if !frac.is_empty()
            && frac.len() != 3
            && !(f_idx + 1 < chars.len()
                && matches!(chars[f_idx], '.' | ',')
                && chars[f_idx + 1].is_ascii_digit())
        {
            return Some(ParsedNumber {
                int_str: digits_only,
                frac_str: Some(frac),
                end_idx: f_idx,
            });
        }
    }

    // 6. Plain integer
    Some(ParsedNumber {
        int_str: digits_only,
        frac_str: None,
        end_idx: idx,
    })
}

fn try_parse_grouped(
    chars: &[char],
    start: usize,
    group_seps: &[char],
    decimal_seps: &[char],
) -> Option<ParsedNumber> {
    let mut idx = start;
    let mut first_group = String::new();
    while idx < chars.len() && chars[idx].is_ascii_digit() {
        first_group.push(chars[idx]);
        idx += 1;
    }
    if first_group.is_empty() || first_group.len() > 3 {
        return None;
    }
    if idx >= chars.len() || !group_seps.contains(&chars[idx]) {
        return None;
    }
    let chosen_sep = chars[idx];
    let mut int_str = first_group;
    let mut group_count = 0usize;

    while idx + 1 < chars.len() && chars[idx] == chosen_sep && chars[idx + 1].is_ascii_digit() {
        let mut j = idx + 1;
        let mut grp = String::new();
        while j < chars.len() && chars[j].is_ascii_digit() {
            grp.push(chars[j]);
            j += 1;
        }
        if grp.len() != 3 {
            return None;
        }
        int_str.push_str(&grp);
        group_count += 1;
        idx = j;
    }

    if group_count == 0 {
        return None;
    }

    if idx + 1 < chars.len()
        && matches!(chars[idx], '.' | ',')
        && !decimal_seps.contains(&chars[idx])
        && chars[idx + 1].is_ascii_digit()
    {
        return None;
    }

    let mut frac_str = None;
    if idx < chars.len() && decimal_seps.contains(&chars[idx]) {
        let mut f_idx = idx + 1;
        let mut frac = String::new();
        while f_idx < chars.len() && chars[f_idx].is_ascii_digit() {
            frac.push(chars[f_idx]);
            f_idx += 1;
        }
        if !frac.is_empty() {
            if f_idx + 1 < chars.len()
                && matches!(chars[f_idx], '.' | ',')
                && chars[f_idx + 1].is_ascii_digit()
            {
                return None;
            }
            frac_str = Some(frac);
            idx = f_idx;
        }
    }

    Some(ParsedNumber {
        int_str,
        frac_str,
        end_idx: idx,
    })
}

/// Verbalizes a `ParsedNumber` in the given language and context.
pub fn verbalize_parsed_number(
    num: &ParsedNumber,
    lang: &dyn LanguageNormalizer,
    ctx: CardinalContext,
) -> String {
    let int_spoken = if num.is_zero_leading_multi() {
        digits_to_words(&num.int_str, lang)
    } else if let Some(val) = num.as_u64() {
        let int_ctx = if num.frac_str.is_some() {
            CardinalContext::Standalone
        } else {
            ctx
        };
        lang.cardinal(val, int_ctx)
    } else {
        digits_to_words(&num.int_str, lang)
    };

    if let Some(frac) = &num.frac_str {
        let frac_spoken = digits_to_words(frac, lang);
        format!("{int_spoken} {} {frac_spoken}", lang.decimal_word())
    } else {
        int_spoken
    }
}

/// Strictly parses a canonical Roman numeral in `1..=3999`.
pub fn parse_roman_numeral(token: &str) -> Option<u64> {
    if token.is_empty() || !token.bytes().all(|b| matches!(b, b'I' | b'V' | b'X' | b'L' | b'C' | b'D' | b'M')) {
        return None;
    }
    let val_of = |b: u8| -> u64 {
        match b {
            b'I' => 1,
            b'V' => 5,
            b'X' => 10,
            b'L' => 50,
            b'C' => 100,
            b'D' => 500,
            b'M' => 1000,
            _ => 0,
        }
    };
    let bytes = token.as_bytes();
    let mut total = 0u64;
    let mut i = 0;
    while i < bytes.len() {
        let v1 = val_of(bytes[i]);
        if i + 1 < bytes.len() {
            let v2 = val_of(bytes[i + 1]);
            if v1 < v2 {
                total += v2 - v1;
                i += 2;
                continue;
            }
        }
        total += v1;
        i += 1;
    }
    if !(1..=3999).contains(&total) {
        return None;
    }
    // Canonical round-trip check rejects invalid sequences like `IIV` or `XXXX`.
    if to_canonical_roman(total) == token {
        Some(total)
    } else {
        None
    }
}

fn to_canonical_roman(mut n: u64) -> String {
    const TABLE: &[(u64, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for &(val, sym) in TABLE {
        while n >= val {
            out.push_str(sym);
            n -= val;
        }
    }
    out
}

/// Step 3: Verbalizes all remaining numbers, ordinals, context-gated Roman numerals,
/// standalone years, and digit-containing alphanumeric codes in a `Raw` text slice.
pub fn verbalize_remaining_numbers(
    raw: &str,
    lang: &dyn LanguageNormalizer,
    config: &NormalizerConfig,
    prev_context: &str,
    next_context: &str,
) -> Vec<Segment> {
    if raw.is_empty() {
        return Vec::new();
    }

    // First handle context-gated Roman numerals on Raw text if any uppercase Roman chars exist.
    let after_roman = verbalize_context_roman_numerals(raw, lang, prev_context, next_context);

    let mut out = Vec::new();
    for seg in after_roman {
        match seg {
            Segment::Resolved(_) => out.push(seg),
            Segment::Raw(text) => {
                out.extend(verbalize_digits_in_raw(&text, lang, config, prev_context, next_context));
            }
        }
    }
    out
}

fn verbalize_context_roman_numerals(
    raw: &str,
    lang: &dyn LanguageNormalizer,
    prev_context: &str,
    next_context: &str,
) -> Vec<Segment> {
    if !raw.bytes().any(|b| matches!(b, b'I' | b'V' | b'X' | b'L' | b'C' | b'D' | b'M')) {
        return vec![Segment::Raw(raw.to_string())];
    }

    let mut out = Vec::new();
    let mut cursor = 0usize;
    let bytes = raw.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if !raw.is_char_boundary(i) {
            i += 1;
            continue;
        }
        if !matches!(bytes[i], b'I' | b'V' | b'X' | b'L' | b'C' | b'D' | b'M') {
            i += 1;
            continue;
        }
        if !has_left_boundary(raw, i) {
            i += 1;
            continue;
        }
        let mut end = i;
        while end < bytes.len() && matches!(bytes[end], b'I' | b'V' | b'X' | b'L' | b'C' | b'D' | b'M') {
            end += 1;
        }
        if !has_right_boundary(raw, end) {
            i = end;
            continue;
        }
        let token = &raw[i..end];
        let Some(val) = parse_roman_numeral(token) else {
            i = end;
            continue;
        };

        // Determine immediate word before and after
        let left_slice = if i > 0 { &raw[..i] } else { prev_context };
        let prev_w = if raw[..i].trim().is_empty() {
            last_word(prev_context)
        } else {
            last_word(left_slice)
        };

        let mut span_end = end;
        let has_dot = raw[end..].starts_with('.');
        let after_dot = if has_dot { &raw[end + 1..] } else { &raw[end..] };
        let next_w = if after_dot.trim().is_empty() {
            first_word(next_context)
        } else {
            first_word(after_dot)
        };

        // Strict gating: never trigger on English pronoun `I` or random words without explicit context!
        let trigger_before = lang.is_roman_trigger_before(prev_w);
        let trigger_after = lang.is_roman_trigger_after(next_w);

        if !(trigger_before || (trigger_after && val <= 30)) {
            i = end;
            continue;
        }

        // Handle Roman range `I.–XXI. Jahrhundert`
        if has_dot
            && raw[end + 1..].starts_with('\u{2013}')
        {
            // Range after `–`
            let rest = &raw[end + 1 + '\u{2013}'.len_utf8()..];
            if let Some((rhs_val, rhs_len, rhs_dot)) = parse_roman_prefix(rest) {
                let after_rhs = if rhs_dot { &rest[rhs_len + 1..] } else { &rest[rhs_len..] };
                let after_rhs_w = first_word(after_rhs);
                if lang.is_roman_trigger_after(after_rhs_w) {
                    let case = if lang.is_dative_preposition(prev_w) {
                        NumberCase::Dative
                    } else {
                        NumberCase::Nominative
                    };
                    let l_ord = lang.ordinal(val, GrammaticalGender::Neuter, case);
                    let r_ord = lang.ordinal(rhs_val, GrammaticalGender::Neuter, case);
                    let spoken = format!("{l_ord} {} {r_ord}", lang.range_word());
                    if i > cursor {
                        out.push(Segment::Raw(raw[cursor..i].to_string()));
                    }
                    out.push(Segment::Resolved(spoken));
                    span_end = end + 1 + '\u{2013}'.len_utf8() + rhs_len + usize::from(rhs_dot);
                    cursor = span_end;
                    i = span_end;
                    continue;
                }
            }
        }

        // Choose ordinal vs cardinal depending on dot or trigger (never swallow a sentence-final `.` after `Kapitel IV.`)
        let ordinal_by_context = is_ordinal_roman_context(prev_w, next_w, lang);
        let ordinal_by_dot = has_dot
            && !is_cardinal_roman_noun(prev_w)
            && !after_dot.trim().is_empty()
            && !lang.is_sentence_starter(next_w);

        let spoken = if ordinal_by_context || ordinal_by_dot {
            span_end = end + usize::from(has_dot);
            let case = if lang.is_dative_preposition(prev_w) {
                NumberCase::Dative
            } else {
                NumberCase::Nominative
            };
            lang.ordinal(val, GrammaticalGender::Masculine, case)
        } else {
            lang.cardinal(val, CardinalContext::Standalone)
        };

        if i > cursor {
            out.push(Segment::Raw(raw[cursor..i].to_string()));
        }
        out.push(Segment::Resolved(spoken));
        cursor = span_end;
        i = span_end;
    }

    if cursor < raw.len() {
        out.push(Segment::Raw(raw[cursor..].to_string()));
    }
    out
}

fn parse_roman_prefix(s: &str) -> Option<(u64, usize, bool)> {
    let mut end = 0usize;
    for (idx, ch) in s.char_indices() {
        if matches!(ch, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M') {
            end = idx + ch.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    let has_dot = s[end..].starts_with('.');
    let after = if has_dot { &s[end + 1..] } else { &s[end..] };
    if after.chars().next().is_some_and(|c| c.is_alphanumeric()) {
        return None;
    }
    let val = parse_roman_numeral(&s[..end])?;
    Some((val, end, has_dot))
}

fn is_ordinal_roman_context(prev_w: &str, next_w: &str, lang: &dyn LanguageNormalizer) -> bool {
    let pl = prev_w.to_ascii_lowercase();
    let nl = next_w.to_ascii_lowercase();
    if lang.is_roman_trigger_after(next_w) {
        return true;
    }
    matches!(
        pl.as_str(),
        "könig"
            | "kaiser"
            | "papst"
            | "zar"
            | "fürst"
            | "heinrich"
            | "karl"
            | "friedrich"
            | "ludwig"
            | "wilhelm"
            | "johannes"
            | "benedikt"
            | "weltkrieg"
            | "king"
            | "queen"
            | "pope"
            | "henry"
            | "charles"
            | "louis"
            | "george"
            | "elizabeth"
            | "century"
            | "rey"
            | "reina"
            | "papa"
            | "carlos"
            | "felipe"
            | "siglo"
            | "roi"
            | "reine"
            | "pape"
            | "siècle"
            | "re"
            | "secolo"
            | "rei"
            | "rainha"
            | "século"
    ) || matches!(
        nl.as_str(),
        "jahrhundert" | "century" | "siglo" | "siècle" | "secolo" | "século" | "weltkrieg"
    )
}

fn is_cardinal_roman_noun(prev_w: &str) -> bool {
    matches!(
        prev_w.to_lowercase().as_str(),
        "kapitel" | "band" | "teil" | "abschnitt" | "buch" | "akt" | "szene" | "stufe"
            | "klasse" | "quartal" | "chapter" | "part" | "volume" | "section" | "book"
            | "act" | "scene" | "tier" | "level" | "phase" | "stage" | "quarter"
            | "capítulo" | "tomo" | "parte" | "sección" | "libro" | "acto" | "escena"
            | "chapitre" | "tome" | "livre" | "acte" | "scène" | "capitolo" | "sezione"
            | "atto" | "scena" | "seção" | "livro" | "ato" | "cena"
    )
}

fn verbalize_digits_in_raw(
    raw: &str,
    lang: &dyn LanguageNormalizer,
    config: &NormalizerConfig,
    prev_context: &str,
    next_context: &str,
) -> Vec<Segment> {
    if !raw.chars().any(|c| c.is_ascii_digit()) {
        return vec![Segment::Raw(raw.to_string())];
    }

    let chars: Vec<char> = raw.chars().collect();
    let style = lang.number_style();
    let mut segments: Vec<Segment> = Vec::new();
    let mut raw_buf = String::new();
    let mut i = 0usize;

    let flush_raw = |buf: &mut String, segs: &mut Vec<Segment>| {
        if !buf.is_empty() {
            segs.push(Segment::Raw(std::mem::take(buf)));
        }
    };

    let push_resolved = |raw_buf: &mut String, segs: &mut Vec<Segment>, spoken: String, next_char: Option<char>| {
        let prev_alnum = raw_buf
            .chars()
            .next_back()
            .map(|c| c.is_alphanumeric())
            .unwrap_or(false);
        if prev_alnum && spoken.chars().next().is_some_and(|c| c.is_alphanumeric()) {
            raw_buf.push(' ');
        }
        flush_raw(raw_buf, segs);
        let mut s = spoken;
        if next_char.is_some_and(|c| c.is_alphanumeric())
            && s.chars().next_back().is_some_and(|c| c.is_alphanumeric())
        {
            s.push(' ');
        }
        segs.push(Segment::Resolved(s));
    };

    while i < chars.len() {
        // Optional leading `+` / `-` sign when not attached to an alphanumeric, `.`, or `,`.
        let can_take_sign = i == 0
            || (!chars[i - 1].is_alphanumeric() && !matches!(chars[i - 1], '.' | ','));

        if can_take_sign && matches!(chars[i], '+' | '-') {
            let mut after_sign = i + 1;
            while after_sign < chars.len() && chars[after_sign] == ' ' {
                after_sign += 1;
            }
            let tight_or_plus = chars[i] == '+' || after_sign == i + 1;
            if tight_or_plus && after_sign < chars.len() && chars[after_sign].is_ascii_digit() {
                if let Some(num) = parse_number_at(&chars, after_sign, style) {
                    let sign_word = if chars[i] == '+' {
                        lang.plus_word()
                    } else {
                        lang.minus_word()
                    };
                    let spoken = format!(
                        "{sign_word} {}",
                        verbalize_parsed_number(&num, lang, CardinalContext::Standalone)
                    );
                    let next_ch = chars.get(num.end_idx).copied();
                    push_resolved(&mut raw_buf, &mut segments, spoken, next_ch);
                    i = num.end_idx;
                    continue;
                }
            }
        }

        if chars[i].is_ascii_digit() {
            // Check alphanumeric attachment BEFORE digit (e.g. `MP3`, `A4`, `H2O`, `B12`).
            let attached_left = i > 0 && chars[i - 1].is_alphabetic();

            if let Some(num) = parse_number_at(&chars, i, style) {
                let next_ch = chars.get(num.end_idx).copied();
                let attached_right = next_ch.is_some_and(|c| c.is_alphabetic());

                // 1. Check language-specific ordinals (`1.`, `1st`, `1.º`, `1er`, `1°`, etc.)
                if !attached_left {
                    let left_str = if raw_buf.trim().is_empty() {
                        prev_context
                    } else {
                        raw_buf.as_str()
                    };
                    let prev_w = last_word(left_str);
                    let right_slice: String = chars[num.end_idx..].iter().collect();
                    let right_str = if right_slice.trim().is_empty() {
                        next_context
                    } else {
                        right_slice.as_str()
                    };

                    if let Some((ord_spoken, ord_end)) =
                        try_parse_ordinal(&chars, i, &num, lang, prev_w, right_str)
                    {
                        let after_ord = chars.get(ord_end).copied();
                        push_resolved(&mut raw_buf, &mut segments, ord_spoken, after_ord);
                        i = ord_end;
                        continue;
                    }
                }

                // 2. Check standalone 4-digit year (`1100..=2099`) when unseparated & unattached
                if !attached_left
                    && !attached_right
                    && num.frac_str.is_none()
                    && !num.is_zero_leading_multi()
                    && num.int_str.len() == 4
                    && (num.end_idx - i) == 4
                {
                    if let Some(year_val) = num.as_u64() {
                        if (1100..=2099).contains(&year_val) {
                            let left_str = if raw_buf.trim().is_empty() {
                                prev_context
                            } else {
                                raw_buf.as_str()
                            };
                            let prev_w = last_word(left_str);
                            let right_slice: String = chars[num.end_idx..].iter().collect();
                            let next_w = if right_slice.trim().is_empty() {
                                first_word(next_context)
                            } else {
                                first_word(&right_slice)
                            };

                            let is_year = (lang.is_year_cue_before(prev_w)
                                || (1900..=2099).contains(&year_val))
                                && !lang.is_countable_unit_after_year(next_w);
                            if is_year {
                                let spoken = lang.year(year_val, config.year_style);
                                push_resolved(&mut raw_buf, &mut segments, spoken, next_ch);
                                i = num.end_idx;
                                continue;
                            }
                        }
                    }
                }

                // 3. Regular cardinal / decimal number
                let spoken = verbalize_parsed_number(&num, lang, CardinalContext::Standalone);
                push_resolved(&mut raw_buf, &mut segments, spoken, next_ch);
                i = num.end_idx;
                continue;
            }
        }

        raw_buf.push(chars[i]);
        i += 1;
    }

    flush_raw(&mut raw_buf, &mut segments);
    segments
}

fn try_parse_ordinal(
    chars: &[char],
    start: usize,
    num: &ParsedNumber,
    lang: &dyn LanguageNormalizer,
    prev_w: &str,
    right_str: &str,
) -> Option<(String, usize)> {
    if num.frac_str.is_some() || num.is_zero_leading_multi() {
        return None;
    }
    let val = num.as_u64()?;
    let idx = num.end_idx;
    if idx >= chars.len() {
        return None;
    }

    match lang.code() {
        "de" => {
            // German ordinal: `1.`, `2.`, `21.` only when NOT a sentence period.
            if chars[idx] != '.' || val == 0 || val > 999 || (idx - start) > 3 {
                return None;
            }
            // Must be followed by horizontal space + alphabetic word (never EOF/newline/closing punct).
            if idx + 1 >= chars.len() || chars[idx + 1] != ' ' {
                return None;
            }
            let after_space: String = chars[idx + 2..].iter().collect();
            let next_w = first_word(&after_space);
            if next_w.is_empty() {
                return None;
            }

            let pl = prev_w.to_ascii_lowercase();
            let has_cue_before = matches!(
                pl.as_str(),
                "am" | "im"
                    | "zum"
                    | "vom"
                    | "beim"
                    | "seit"
                    | "ab"
                    | "bis"
                    | "dem"
                    | "den"
                    | "des"
                    | "der"
                    | "die"
                    | "das"
                    | "ein"
                    | "eine"
                    | "einem"
                    | "einen"
                    | "einer"
                    | "eines"
                    | "als"
                    | "für"
                    | "über"
                    | "unter"
                    | "auf"
                    | "in"
                    | "an"
                    | "mit"
                    | "nach"
                    | "vor"
            );

            // Also allow clause-initial small ordinals like `1. Platz`, `2. Bundesliga` if next word is not a sentence starter.
            let clause_initial = prev_w.is_empty() && val <= 99 && !lang.is_sentence_starter(next_w);

            if !has_cue_before && !clause_initial {
                return None;
            }

            // If preceded by a verb/cardinal context like "hat 5. Dann ging er", reject!
            if !has_cue_before && lang.is_sentence_starter(next_w) {
                return None;
            }

            let case = if lang.is_dative_preposition(prev_w) {
                NumberCase::Dative
            } else {
                NumberCase::Nominative
            };
            Some((lang.ordinal(val, GrammaticalGender::Masculine, case), idx + 1))
        }
        "en" => {
            if idx + 2 > chars.len() {
                return None;
            }
            let sfx: String = chars[idx..idx + 2].iter().collect();
            let lower = sfx.to_ascii_lowercase();
            if !matches!(lower.as_str(), "st" | "nd" | "rd" | "th") {
                return None;
            }
            if idx + 2 < chars.len() && chars[idx + 2].is_alphanumeric() {
                return None;
            }
            let last2 = val % 100;
            let last1 = val % 10;
            let valid = match lower.as_str() {
                "st" => last2 != 11 && last1 == 1,
                "nd" => last2 != 12 && last1 == 2,
                "rd" => last2 != 13 && last1 == 3,
                "th" => (11..=13).contains(&last2) || !matches!(last1, 1..=3),
                _ => false,
            };
            if !valid {
                return None;
            }
            Some((
                lang.ordinal(val, GrammaticalGender::Neuter, NumberCase::Nominative),
                idx + 2,
            ))
        }
        "es" | "pt" => {
            // `1.º`, `1.ª`, `1º`, `1ª`, `1.er`
            let mut cur = idx;
            let mut has_dot = false;
            if chars[cur] == '.' && cur + 1 < chars.len() {
                has_dot = true;
                cur += 1;
            }
            if cur >= chars.len() {
                return None;
            }
            if chars[cur] == 'º' || chars[cur] == '°' {
                if cur + 1 < chars.len() && chars[cur + 1].is_alphabetic() {
                    return None;
                }
                return Some((
                    lang.ordinal(val, GrammaticalGender::Masculine, NumberCase::Nominative),
                    cur + 1,
                ));
            }
            if chars[cur] == 'ª' {
                if cur + 1 < chars.len() && chars[cur + 1].is_alphabetic() {
                    return None;
                }
                return Some((
                    lang.ordinal(val, GrammaticalGender::Feminine, NumberCase::Nominative),
                    cur + 1,
                ));
            }
            if lang.code() == "es"
                && has_dot
                && cur + 1 < chars.len()
                && chars[cur].eq_ignore_ascii_case(&'e')
                && chars[cur + 1].eq_ignore_ascii_case(&'r')
                && (cur + 2 >= chars.len() || !chars[cur + 2].is_alphanumeric())
            {
                return Some((
                    lang.ordinal(val, GrammaticalGender::Masculine, NumberCase::Nominative),
                    cur + 2,
                ));
            }
            let _ = right_str;
            None
        }
        "fr" => {
            // `1er`, `1re`, `1ère`, `2e`, `2ème`, `2eme`
            let rest: String = chars[idx..].iter().take(4).collect();
            let lower = rest.to_ascii_lowercase();
            let suffix_len = if lower.starts_with("ème") || lower.starts_with("ère") || lower.starts_with("eme") {
                Some(3)
            } else if lower.starts_with("er") || lower.starts_with("re") {
                Some(2)
            } else if lower.starts_with('e') {
                Some(1)
            } else {
                None
            }?;
            let end = idx + suffix_len;
            if end < chars.len() && chars[end].is_alphanumeric() {
                return None;
            }
            let gender = if lower.starts_with("re") || lower.starts_with("ère") {
                GrammaticalGender::Feminine
            } else {
                GrammaticalGender::Masculine
            };
            Some((lang.ordinal(val, gender, NumberCase::Nominative), end))
        }
        "it" => {
            // `1º`, `1ª`, or `1°` when NOT temperature and in ordinal range/context
            if chars[idx] == 'º' {
                return Some((
                    lang.ordinal(val, GrammaticalGender::Masculine, NumberCase::Nominative),
                    idx + 1,
                ));
            }
            if chars[idx] == 'ª' {
                return Some((
                    lang.ordinal(val, GrammaticalGender::Feminine, NumberCase::Nominative),
                    idx + 1,
                ));
            }
            if chars[idx] == '°' && val > 0 && val <= 100 {
                let after = chars.get(idx + 1).copied();
                if !matches!(after, Some('C' | 'F')) {
                    let pl = prev_w.to_ascii_lowercase();
                    let next_w = first_word(right_str);
                    if matches!(
                        pl.as_str(),
                        "il" | "la" | "lo" | "al" | "dal" | "nel" | "sul" | "del" | "un" | "una"
                    ) || !next_w.is_empty()
                    {
                        return Some((
                            lang.ordinal(val, GrammaticalGender::Masculine, NumberCase::Nominative),
                            idx + 1,
                        ));
                    }
                }
            }
            None
        }
        _ => None,
    }
}
