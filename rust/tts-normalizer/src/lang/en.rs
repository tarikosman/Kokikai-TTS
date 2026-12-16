use crate::config::YearStyle;
use crate::lang::{
    default_english_letter, AbbreviationRule, CardinalContext, CurrencyWords, GrammaticalGender,
    LanguageNormalizer, Meridiem, NumberCase, NumberFormatStyle, UnitWords,
};

pub struct EnglishNormalizer;

const EN_UNITS: &[UnitWords] = &[
    UnitWords { symbol: "km/h", singular: "kilometer per hour", plural: "kilometers per hour", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "m/s", singular: "meter per second", plural: "meters per second", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mph", singular: "mile per hour", plural: "miles per hour", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kWh", singular: "kilowatt hour", plural: "kilowatt hours", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mAh", singular: "milliampere hour", plural: "milliampere hours", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "Mbps", singular: "megabits per second", plural: "megabits per second", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "Gbps", singular: "gigabits per second", plural: "gigabits per second", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mm²", singular: "square millimeter", plural: "square millimeters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "cm²", singular: "square centimeter", plural: "square centimeters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "km²", singular: "square kilometer", plural: "square kilometers", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "m²", singular: "square meter", plural: "square meters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "cm³", singular: "cubic centimeter", plural: "cubic centimeters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "m³", singular: "cubic meter", plural: "cubic meters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "sec", singular: "second", plural: "seconds", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "min", singular: "minute", plural: "minutes", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "GHz", singular: "gigahertz", plural: "gigahertz", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "MHz", singular: "megahertz", plural: "megahertz", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kHz", singular: "kilohertz", plural: "kilohertz", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "Hz", singular: "hertz", plural: "hertz", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mm", singular: "millimeter", plural: "millimeters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "cm", singular: "centimeter", plural: "centimeters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "dm", singular: "decimeter", plural: "decimeters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "km", singular: "kilometer", plural: "kilometers", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mg", singular: "milligram", plural: "milligrams", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kg", singular: "kilogram", plural: "kilograms", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "ml", singular: "milliliter", plural: "milliliters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "cl", singular: "centiliter", plural: "centiliters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "dl", singular: "deciliter", plural: "deciliters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "ns", singular: "nanosecond", plural: "nanoseconds", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "µs", singular: "microsecond", plural: "microseconds", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "ms", singular: "millisecond", plural: "milliseconds", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "KB", singular: "kilobyte", plural: "kilobytes", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kB", singular: "kilobyte", plural: "kilobytes", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "MB", singular: "megabyte", plural: "megabytes", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "GB", singular: "gigabyte", plural: "gigabytes", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "TB", singular: "terabyte", plural: "terabytes", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kW", singular: "kilowatt", plural: "kilowatts", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "MW", singular: "megawatt", plural: "megawatts", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "Wh", singular: "watt hour", plural: "watt hours", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mV", singular: "millivolt", plural: "millivolts", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kV", singular: "kilovolt", plural: "kilovolts", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mA", singular: "milliampere", plural: "milliamperes", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "ha", singular: "hectare", plural: "hectares", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "m", singular: "meter", plural: "meters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "g", singular: "gram", plural: "grams", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "t", singular: "metric ton", plural: "metric tons", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "l", singular: "liter", plural: "liters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "L", singular: "liter", plural: "liters", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "s", singular: "second", plural: "seconds", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "h", singular: "hour", plural: "hours", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "W", singular: "watt", plural: "watts", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "V", singular: "volt", plural: "volts", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "A", singular: "ampere", plural: "amperes", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "M", singular: "million", plural: "million", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "B", singular: "billion", plural: "billion", gender: GrammaticalGender::Neuter },
];

const EN_ABBRS: &[AbbreviationRule] = &[
    AbbreviationRule { abbr: "e.g.", expansion: "for example", case_sensitive: false },
    AbbreviationRule { abbr: "i.e.", expansion: "that is", case_sensitive: false },
    AbbreviationRule { abbr: "etc.", expansion: "etcetera", case_sensitive: false },
    AbbreviationRule { abbr: "approx.", expansion: "approximately", case_sensitive: false },
    AbbreviationRule { abbr: "incl.", expansion: "including", case_sensitive: false },
    AbbreviationRule { abbr: "excl.", expansion: "excluding", case_sensitive: false },
    AbbreviationRule { abbr: "Prof.", expansion: "Professor", case_sensitive: false },
    AbbreviationRule { abbr: "Mrs.", expansion: "Missus", case_sensitive: false },
    AbbreviationRule { abbr: "Mr.", expansion: "Mister", case_sensitive: false },
    AbbreviationRule { abbr: "Ms.", expansion: "Miz", case_sensitive: false },
    AbbreviationRule { abbr: "Dr.", expansion: "Doctor", case_sensitive: false },
    AbbreviationRule { abbr: "vs.", expansion: "versus", case_sensitive: false },
    AbbreviationRule { abbr: "No.", expansion: "number", case_sensitive: true },
    AbbreviationRule { abbr: "ca.", expansion: "circa", case_sensitive: false },
    AbbreviationRule { abbr: "Jr.", expansion: "Junior", case_sensitive: false },
    AbbreviationRule { abbr: "Sr.", expansion: "Senior", case_sensitive: false },
    AbbreviationRule { abbr: "Inc.", expansion: "Incorporated", case_sensitive: false },
    AbbreviationRule { abbr: "Ltd.", expansion: "Limited", case_sensitive: false },
    AbbreviationRule { abbr: "Co.", expansion: "Company", case_sensitive: false },
];

impl LanguageNormalizer for EnglishNormalizer {
    fn code(&self) -> &'static str {
        "en"
    }

    fn number_style(&self) -> NumberFormatStyle {
        NumberFormatStyle {
            thousands_sep: ',',
            decimal_sep: '.',
            allow_space_thousands: false,
            day_first_slash_dates: false,
        }
    }

    fn decimal_word(&self) -> &'static str {
        "point"
    }

    fn dot_word(&self) -> &'static str {
        "dot"
    }

    fn at_word(&self) -> &'static str {
        "at"
    }

    fn slash_word(&self) -> &'static str {
        "slash"
    }

    fn plus_word(&self) -> &'static str {
        "plus"
    }

    fn minus_word(&self) -> &'static str {
        "minus"
    }

    fn percent_word(&self) -> &'static str {
        "percent"
    }

    fn permille_word(&self) -> &'static str {
        "per mille"
    }

    fn range_word(&self) -> &'static str {
        "to"
    }

    fn ratio_word(&self) -> &'static str {
        "to"
    }

    fn and_word(&self) -> &'static str {
        "and"
    }

    fn version_word(&self) -> &'static str {
        "version"
    }

    fn degree_word(&self, plural: bool) -> &'static str {
        if plural {
            "degrees"
        } else {
            "degree"
        }
    }

    fn cardinal(&self, n: u64, _ctx: CardinalContext) -> String {
        en_cardinal(n)
    }

    fn ordinal(&self, n: u64, _gender: GrammaticalGender, _case: NumberCase) -> String {
        en_ordinal(n)
    }

    fn year(&self, y: u64, style: YearStyle) -> String {
        en_year(y, style)
    }

    fn month_name(&self, month: u8) -> Option<&'static str> {
        const MONTHS: &[&str] = &[
            "", "January", "February", "March", "April", "May", "June", "July", "August",
            "September", "October", "November", "December",
        ];
        MONTHS.get(month as usize).copied().filter(|m| !m.is_empty())
    }

    fn parse_month_name(&self, word: &str) -> Option<u8> {
        match word.to_ascii_lowercase().as_str() {
            "january" => Some(1),
            "february" => Some(2),
            "march" => Some(3),
            "april" => Some(4),
            "may" => Some(5),
            "june" => Some(6),
            "july" => Some(7),
            "august" => Some(8),
            "september" => Some(9),
            "october" => Some(10),
            "november" => Some(11),
            "december" => Some(12),
            _ => None,
        }
    }

    fn format_date(&self, day: u8, month: u8, year: u64, _prev_word: &str, style: YearStyle) -> String {
        let m_word = self.month_name(month).unwrap_or("");
        let d_word = en_ordinal(day as u64);
        let y_word = en_year(year, style);
        format!("{m_word} {d_word}, {y_word}")
    }

    fn format_time(&self, hour: u8, minute: u8, meridiem: Option<Meridiem>, _has_uhr_suffix: bool) -> String {
        let h_word = en_cardinal(hour as u64);
        let base = if minute == 0 {
            if hour == 0 {
                "zero hundred".to_string()
            } else if hour <= 12 {
                format!("{h_word} o'clock")
            } else {
                format!("{h_word} hundred")
            }
        } else if minute < 10 {
            format!("{h_word} oh {}", en_cardinal(minute as u64))
        } else {
            format!("{h_word} {}", en_cardinal(minute as u64))
        };
        match meridiem {
            Some(Meridiem::Am) => format!("{base} A M"),
            Some(Meridiem::Pm) => format!("{base} P M"),
            None => base,
        }
    }

    fn currency(&self, symbol_or_code: &str) -> Option<CurrencyWords> {
        match symbol_or_code {
            "$" => Some(CurrencyWords {
                singular: "dollar",
                plural: "dollars",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Neuter,
            }),
            "USD" => Some(CurrencyWords {
                singular: "US dollar",
                plural: "US dollars",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Neuter,
            }),
            "€" | "EUR" => Some(CurrencyWords {
                singular: "euro",
                plural: "euros",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Neuter,
            }),
            "£" => Some(CurrencyWords {
                singular: "pound",
                plural: "pounds",
                sub_singular: Some("penny"),
                sub_plural: Some("pence"),
                gender: GrammaticalGender::Neuter,
            }),
            "GBP" => Some(CurrencyWords {
                singular: "British pound",
                plural: "British pounds",
                sub_singular: Some("penny"),
                sub_plural: Some("pence"),
                gender: GrammaticalGender::Neuter,
            }),
            "CHF" => Some(CurrencyWords {
                singular: "Swiss franc",
                plural: "Swiss francs",
                sub_singular: Some("rappen"),
                sub_plural: Some("rappen"),
                gender: GrammaticalGender::Neuter,
            }),
            "¥" => Some(CurrencyWords {
                singular: "yen",
                plural: "yen",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Neuter,
            }),
            "JPY" => Some(CurrencyWords {
                singular: "Japanese yen",
                plural: "Japanese yen",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Neuter,
            }),
            "R$" | "BRL" => Some(CurrencyWords {
                singular: "Brazilian real",
                plural: "Brazilian reais",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Neuter,
            }),
            "MXN" => Some(CurrencyWords {
                singular: "Mexican peso",
                plural: "Mexican pesos",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Neuter,
            }),
            "CAD" => Some(CurrencyWords {
                singular: "Canadian dollar",
                plural: "Canadian dollars",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Neuter,
            }),
            "AUD" => Some(CurrencyWords {
                singular: "Australian dollar",
                plural: "Australian dollars",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Neuter,
            }),
            _ => None,
        }
    }

    fn units(&self) -> &'static [UnitWords] {
        EN_UNITS
    }

    fn format_fraction(&self, num: u64, den: u64) -> Option<String> {
        let n_word = en_cardinal(num);
        let d_word = match den {
            2 => {
                if num == 1 {
                    "half"
                } else {
                    "halves"
                }
                .to_string()
            }
            4 => {
                if num == 1 {
                    "quarter"
                } else {
                    "quarters"
                }
                .to_string()
            }
            _ => {
                let ord = en_ordinal(den);
                if num == 1 {
                    ord
                } else {
                    format!("{ord}s")
                }
            }
        };
        Some(format!("{n_word} {d_word}"))
    }

    fn format_24_7(&self) -> &'static str {
        "twenty four seven"
    }

    fn is_year_cue_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_ascii_lowercase().as_str(),
            "in" | "since" | "from" | "until" | "by" | "year" | "around" | "circa"
                | "january" | "february" | "march" | "april" | "may" | "june" | "july"
                | "august" | "september" | "october" | "november" | "december"
        )
    }

    fn is_roman_trigger_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_ascii_lowercase().as_str(),
            "chapter" | "part" | "volume" | "section" | "book" | "act" | "scene" | "king"
                | "queen" | "pope" | "emperor" | "henry" | "charles" | "louis" | "george"
                | "elizabeth" | "edward" | "richard" | "james" | "john" | "paul" | "war"
                | "tier" | "level" | "phase" | "stage" | "quarter"
        )
    }

    fn is_roman_trigger_after(&self, next_word: &str) -> bool {
        matches!(next_word.to_ascii_lowercase().as_str(), "century")
    }

    fn is_countable_unit_after_year(&self, next_word: &str) -> bool {
        matches!(
            next_word.to_ascii_lowercase().as_str(),
            "dollars" | "euros" | "pounds" | "pesos" | "francs" | "people" | "households"
                | "users" | "items" | "days" | "weeks" | "months" | "years" | "times" | "percent"
                | "meters" | "kilometers" | "miles" | "grams" | "kilograms"
        )
    }

    fn abbreviations(&self) -> &'static [AbbreviationRule] {
        EN_ABBRS
    }

    fn spell_letter(&self, ch: char) -> Option<&'static str> {
        default_english_letter(ch)
    }

    fn is_known_word_not_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "THE" | "AND" | "FOR" | "NOT" | "BUT" | "WITH" | "FROM" | "THIS" | "THAT" | "ARE"
                | "WAS" | "WERE" | "YOU" | "ALL" | "NEW" | "NOW" | "OUT" | "USE" | "YES" | "NO"
                | "OK" | "STOP" | "HELLO" | "HELP" | "INFO" | "TEST" | "TEXT" | "CODE" | "FREE"
                | "OPEN" | "HIGH" | "LOW" | "BIG" | "TOP" | "PRO" | "NASA" | "NATO" | "SIM"
                | "PIN" | "RAM" | "ROM" | "LASER" | "RADAR" | "AIDS" | "SARS" | "UNESCO"
                | "UNICEF" | "ISO" | "US"
        )
    }

    fn is_curated_spell_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "USB" | "URL" | "USA" | "EU" | "UK" | "UN" | "AI" | "IP" | "ID" | "OS" | "UI"
                | "UX" | "FAQ" | "CEO" | "CTO" | "CFO" | "CIA" | "FBI" | "NSA" | "ESA" | "HDMI"
                | "UTF" | "UUID" | "LED" | "OLED" | "DIY" | "ETA" | "FYI" | "ASAP" | "GPS"
        )
    }
}

pub fn en_cardinal(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    let scales: &[(u64, &str)] = &[
        (1_000_000_000_000_000, "quadrillion"),
        (1_000_000_000_000, "trillion"),
        (1_000_000_000, "billion"),
        (1_000_000, "million"),
        (1_000, "thousand"),
    ];
    let mut rem = n;
    let mut parts = Vec::new();
    for &(div, name) in scales {
        let q = rem / div;
        rem %= div;
        if q > 0 {
            parts.push(format!("{} {name}", en_under_thousand(q)));
        }
    }
    if rem > 0 {
        parts.push(en_under_thousand(rem));
    }
    parts.join(" ")
}

fn en_under_thousand(n: u64) -> String {
    const ONES: &[&str] = &[
        "", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen",
        "eighteen", "nineteen",
    ];
    const TENS: &[&str] = &[
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    let mut parts = Vec::new();
    let h = n / 100;
    let rem = n % 100;
    if h > 0 {
        parts.push(format!("{} hundred", ONES[h as usize]));
    }
    if rem > 0 {
        if rem < 20 {
            parts.push(ONES[rem as usize].to_string());
        } else {
            let t = (rem / 10) as usize;
            let u = (rem % 10) as usize;
            if u == 0 {
                parts.push(TENS[t].to_string());
            } else {
                parts.push(format!("{} {}", TENS[t], ONES[u]));
            }
        }
    }
    parts.join(" ")
}

pub fn en_ordinal(n: u64) -> String {
    let base = en_cardinal(n);
    let mut parts: Vec<&str> = base.split(' ').collect();
    if let Some(last) = parts.pop() {
        let ord = match last {
            "zero" => "zeroth".to_string(),
            "one" => "first".to_string(),
            "two" => "second".to_string(),
            "three" => "third".to_string(),
            "five" => "fifth".to_string(),
            "eight" => "eighth".to_string(),
            "nine" => "ninth".to_string(),
            "twelve" => "twelfth".to_string(),
            w if w.ends_with('y') => format!("{}ieth", &w[..w.len() - 1]),
            w => format!("{w}th"),
        };
        parts.push(&ord);
        return parts.join(" ");
    }
    base
}

pub fn en_year(y: u64, style: YearStyle) -> String {
    if style == YearStyle::FullCardinal {
        return en_cardinal(y);
    }
    if y == 2000 {
        return "two thousand".to_string();
    }
    if (2001..=2009).contains(&y) {
        return format!("two thousand {}", en_cardinal(y % 10));
    }
    if (2010..=2099).contains(&y) || (1100..=1999).contains(&y) {
        let hi = y / 100;
        let lo = y % 100;
        let hi_w = en_cardinal(hi);
        return if lo == 0 {
            format!("{hi_w} hundred")
        } else if lo < 10 {
            format!("{hi_w} oh {}", en_cardinal(lo))
        } else {
            format!("{hi_w} {}", en_cardinal(lo))
        };
    }
    en_cardinal(y)
}
