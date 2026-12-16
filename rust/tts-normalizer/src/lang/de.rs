use crate::config::YearStyle;
use crate::lang::{
    AbbreviationRule, CardinalContext, CurrencyWords, GrammaticalGender, LanguageNormalizer,
    Meridiem, NumberCase, NumberFormatStyle, UnitWords,
};

pub struct GermanNormalizer;

const DE_UNITS: &[UnitWords] = &[
    UnitWords { symbol: "km/h", singular: "Kilometer pro Stunde", plural: "Kilometer pro Stunde", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m/s", singular: "Meter pro Sekunde", plural: "Meter pro Sekunde", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mph", singular: "Meile pro Stunde", plural: "Meilen pro Stunde", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "kWh", singular: "Kilowattstunde", plural: "Kilowattstunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "mAh", singular: "Milliamperestunde", plural: "Milliamperestunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "Mbps", singular: "Megabit pro Sekunde", plural: "Megabit pro Sekunde", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "Gbps", singular: "Gigabit pro Sekunde", plural: "Gigabit pro Sekunde", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mm²", singular: "Quadratmillimeter", plural: "Quadratmillimeter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm²", singular: "Quadratzentimeter", plural: "Quadratzentimeter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km²", singular: "Quadratkilometer", plural: "Quadratkilometer", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m²", singular: "Quadratmeter", plural: "Quadratmeter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm³", singular: "Kubikzentimeter", plural: "Kubikzentimeter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m³", singular: "Kubikmeter", plural: "Kubikmeter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Mio.", singular: "Million", plural: "Millionen", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "Mio", singular: "Million", plural: "Millionen", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "Mrd.", singular: "Milliarde", plural: "Milliarden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "Mrd", singular: "Milliarde", plural: "Milliarden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "Sek.", singular: "Sekunde", plural: "Sekunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "Min.", singular: "Minute", plural: "Minuten", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "Std.", singular: "Stunde", plural: "Stunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "sec", singular: "Sekunde", plural: "Sekunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "min", singular: "Minute", plural: "Minuten", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "GHz", singular: "Gigahertz", plural: "Gigahertz", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "MHz", singular: "Megahertz", plural: "Megahertz", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kHz", singular: "Kilohertz", plural: "Kilohertz", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "Hz", singular: "Hertz", plural: "Hertz", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mm", singular: "Millimeter", plural: "Millimeter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm", singular: "Zentimeter", plural: "Zentimeter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dm", singular: "Dezimeter", plural: "Dezimeter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km", singular: "Kilometer", plural: "Kilometer", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mg", singular: "Milligramm", plural: "Milligramm", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kg", singular: "Kilogramm", plural: "Kilogramm", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "ml", singular: "Milliliter", plural: "Milliliter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cl", singular: "Zentiliter", plural: "Zentiliter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dl", singular: "Deziliter", plural: "Deziliter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ns", singular: "Nanosekunde", plural: "Nanosekunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "µs", singular: "Mikrosekunde", plural: "Mikrosekunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "ms", singular: "Millisekunde", plural: "Millisekunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "KB", singular: "Kilobyte", plural: "Kilobyte", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kB", singular: "Kilobyte", plural: "Kilobyte", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "MB", singular: "Megabyte", plural: "Megabyte", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "GB", singular: "Gigabyte", plural: "Gigabyte", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "TB", singular: "Terabyte", plural: "Terabyte", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kW", singular: "Kilowatt", plural: "Kilowatt", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "MW", singular: "Megawatt", plural: "Megawatt", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "Wh", singular: "Wattstunde", plural: "Wattstunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "mV", singular: "Millivolt", plural: "Millivolt", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kV", singular: "Kilovolt", plural: "Kilovolt", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "mA", singular: "Milliampere", plural: "Milliampere", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "ha", singular: "Hektar", plural: "Hektar", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m", singular: "Meter", plural: "Meter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "g", singular: "Gramm", plural: "Gramm", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "t", singular: "Tonne", plural: "Tonnen", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "l", singular: "Liter", plural: "Liter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "L", singular: "Liter", plural: "Liter", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "s", singular: "Sekunde", plural: "Sekunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "h", singular: "Stunde", plural: "Stunden", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "W", singular: "Watt", plural: "Watt", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "V", singular: "Volt", plural: "Volt", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "A", singular: "Ampere", plural: "Ampere", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "M", singular: "Million", plural: "Millionen", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "B", singular: "Milliarde", plural: "Milliarden", gender: GrammaticalGender::Feminine },
];

const DE_ABBRS: &[AbbreviationRule] = &[
    AbbreviationRule { abbr: "i. d. R.", expansion: "in der Regel", case_sensitive: false },
    AbbreviationRule { abbr: "i.d.R.", expansion: "in der Regel", case_sensitive: false },
    AbbreviationRule { abbr: "z. B.", expansion: "zum Beispiel", case_sensitive: false },
    AbbreviationRule { abbr: "z.B.", expansion: "zum Beispiel", case_sensitive: false },
    AbbreviationRule { abbr: "u. a.", expansion: "unter anderem", case_sensitive: false },
    AbbreviationRule { abbr: "u.a.", expansion: "unter anderem", case_sensitive: false },
    AbbreviationRule { abbr: "d. h.", expansion: "das heißt", case_sensitive: false },
    AbbreviationRule { abbr: "d.h.", expansion: "das heißt", case_sensitive: false },
    AbbreviationRule { abbr: "o. g.", expansion: "oben genannt", case_sensitive: false },
    AbbreviationRule { abbr: "s. o.", expansion: "siehe oben", case_sensitive: false },
    AbbreviationRule { abbr: "s. u.", expansion: "siehe unten", case_sensitive: false },
    AbbreviationRule { abbr: "bzw.", expansion: "beziehungsweise", case_sensitive: false },
    AbbreviationRule { abbr: "usw.", expansion: "und so weiter", case_sensitive: false },
    AbbreviationRule { abbr: "etc.", expansion: "et cetera", case_sensitive: false },
    AbbreviationRule { abbr: "inkl.", expansion: "inklusive", case_sensitive: false },
    AbbreviationRule { abbr: "zzgl.", expansion: "zuzüglich", case_sensitive: false },
    AbbreviationRule { abbr: "exkl.", expansion: "exklusive", case_sensitive: false },
    AbbreviationRule { abbr: "bspw.", expansion: "beispielsweise", case_sensitive: false },
    AbbreviationRule { abbr: "insb.", expansion: "insbesondere", case_sensitive: false },
    AbbreviationRule { abbr: "evtl.", expansion: "eventuell", case_sensitive: false },
    AbbreviationRule { abbr: "Prof.", expansion: "Professor", case_sensitive: false },
    AbbreviationRule { abbr: "Mio.", expansion: "Millionen", case_sensitive: false },
    AbbreviationRule { abbr: "Mrd.", expansion: "Milliarden", case_sensitive: false },
    AbbreviationRule { abbr: "Std.", expansion: "Stunden", case_sensitive: false },
    AbbreviationRule { abbr: "Min.", expansion: "Minuten", case_sensitive: false },
    AbbreviationRule { abbr: "Sek.", expansion: "Sekunden", case_sensitive: false },
    AbbreviationRule { abbr: "Str.", expansion: "Straße", case_sensitive: false },
    AbbreviationRule { abbr: "vgl.", expansion: "vergleiche", case_sensitive: false },
    AbbreviationRule { abbr: "ggf.", expansion: "gegebenenfalls", case_sensitive: false },
    AbbreviationRule { abbr: "Abs.", expansion: "Absatz", case_sensitive: false },
    AbbreviationRule { abbr: "Abb.", expansion: "Abbildung", case_sensitive: false },
    AbbreviationRule { abbr: "Tel.", expansion: "Telefon", case_sensitive: false },
    AbbreviationRule { abbr: "ca.", expansion: "circa", case_sensitive: false },
    AbbreviationRule { abbr: "Dr.", expansion: "Doktor", case_sensitive: false },
    AbbreviationRule { abbr: "Nr.", expansion: "Nummer", case_sensitive: false },
    AbbreviationRule { abbr: "GmbH", expansion: "Ge Emm Be Ha", case_sensitive: true },
];

impl LanguageNormalizer for GermanNormalizer {
    fn code(&self) -> &'static str {
        "de"
    }

    fn number_style(&self) -> NumberFormatStyle {
        NumberFormatStyle {
            thousands_sep: '.',
            decimal_sep: ',',
            allow_space_thousands: false,
            day_first_slash_dates: true,
        }
    }

    fn decimal_word(&self) -> &'static str {
        "Komma"
    }

    fn dot_word(&self) -> &'static str {
        "Punkt"
    }

    fn at_word(&self) -> &'static str {
        "at"
    }

    fn slash_word(&self) -> &'static str {
        "Schrägstrich"
    }

    fn plus_word(&self) -> &'static str {
        "plus"
    }

    fn minus_word(&self) -> &'static str {
        "minus"
    }

    fn percent_word(&self) -> &'static str {
        "Prozent"
    }

    fn permille_word(&self) -> &'static str {
        "Promille"
    }

    fn range_word(&self) -> &'static str {
        "bis"
    }

    fn ratio_word(&self) -> &'static str {
        "zu"
    }

    fn and_word(&self) -> &'static str {
        "und"
    }

    fn version_word(&self) -> &'static str {
        "Version"
    }

    fn degree_word(&self, _plural: bool) -> &'static str {
        "Grad"
    }

    fn cardinal(&self, n: u64, ctx: CardinalContext) -> String {
        de_cardinal(n, ctx)
    }

    fn ordinal(&self, n: u64, _gender: GrammaticalGender, case: NumberCase) -> String {
        de_ordinal(n, case)
    }

    fn year(&self, y: u64, style: YearStyle) -> String {
        if style == YearStyle::Natural && (1100..=1999).contains(&y) {
            let h = y / 100;
            let rem = y % 100;
            let prefix = de_under_hundred(h, CardinalContext::BeforeUnit(GrammaticalGender::Masculine));
            if rem == 0 {
                return format!("{prefix}hundert");
            }
            return format!("{prefix}hundert{}", de_under_hundred(rem, CardinalContext::Standalone));
        }
        de_cardinal(y, CardinalContext::Standalone)
    }

    fn month_name(&self, month: u8) -> Option<&'static str> {
        const MONTHS: &[&str] = &[
            "", "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August",
            "September", "Oktober", "November", "Dezember",
        ];
        MONTHS.get(month as usize).copied().filter(|m| !m.is_empty())
    }

    fn parse_month_name(&self, word: &str) -> Option<u8> {
        match word.to_lowercase().as_str() {
            "januar" | "jänner" => Some(1),
            "februar" => Some(2),
            "märz" => Some(3),
            "april" => Some(4),
            "mai" => Some(5),
            "juni" => Some(6),
            "juli" => Some(7),
            "august" => Some(8),
            "september" => Some(9),
            "oktober" => Some(10),
            "november" => Some(11),
            "dezember" => Some(12),
            _ => None,
        }
    }

    fn format_date(&self, day: u8, month: u8, year: u64, prev_word: &str, style: YearStyle) -> String {
        let dative = self.is_dative_preposition(prev_word);
        let stem = de_ordinal_stem(day as u64);
        let day_word = if dative {
            format!("{stem}en")
        } else {
            format!("{stem}er")
        };
        let m_word = self.month_name(month).unwrap_or("");
        let y_word = self.year(year, style);
        format!("{day_word} {m_word} {y_word}")
    }

    fn format_time(&self, hour: u8, minute: u8, meridiem: Option<Meridiem>, _has_uhr_suffix: bool) -> String {
        let h24 = match meridiem {
            Some(Meridiem::Pm) if hour < 12 => hour + 12,
            Some(Meridiem::Am) if hour == 12 => 0,
            _ => hour,
        };
        let h_word = de_cardinal(h24 as u64, CardinalContext::BeforeUnit(GrammaticalGender::Masculine));
        if minute == 0 {
            format!("{h_word} Uhr")
        } else {
            format!("{h_word} Uhr {}", de_cardinal(minute as u64, CardinalContext::Standalone))
        }
    }

    fn currency(&self, symbol_or_code: &str) -> Option<CurrencyWords> {
        match symbol_or_code {
            "€" | "EUR" => Some(CurrencyWords {
                singular: "Euro",
                plural: "Euro",
                sub_singular: Some("Cent"),
                sub_plural: Some("Cent"),
                gender: GrammaticalGender::Masculine,
            }),
            "$" => Some(CurrencyWords {
                singular: "Dollar",
                plural: "Dollar",
                sub_singular: Some("Cent"),
                sub_plural: Some("Cent"),
                gender: GrammaticalGender::Masculine,
            }),
            "USD" => Some(CurrencyWords {
                singular: "US-Dollar",
                plural: "US-Dollar",
                sub_singular: Some("Cent"),
                sub_plural: Some("Cent"),
                gender: GrammaticalGender::Masculine,
            }),
            "£" => Some(CurrencyWords {
                singular: "Pfund",
                plural: "Pfund",
                sub_singular: Some("Penny"),
                sub_plural: Some("Pence"),
                gender: GrammaticalGender::Neuter,
            }),
            "GBP" => Some(CurrencyWords {
                singular: "britisches Pfund",
                plural: "britische Pfund",
                sub_singular: Some("Penny"),
                sub_plural: Some("Pence"),
                gender: GrammaticalGender::Neuter,
            }),
            "CHF" => Some(CurrencyWords {
                singular: "Schweizer Franken",
                plural: "Schweizer Franken",
                sub_singular: Some("Rappen"),
                sub_plural: Some("Rappen"),
                gender: GrammaticalGender::Masculine,
            }),
            "¥" | "JPY" => Some(CurrencyWords {
                singular: "Yen",
                plural: "Yen",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Masculine,
            }),
            "R$" | "BRL" => Some(CurrencyWords {
                singular: "brasilianischer Real",
                plural: "brasilianische Reais",
                sub_singular: Some("Centavo"),
                sub_plural: Some("Centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "MXN" => Some(CurrencyWords {
                singular: "mexikanischer Peso",
                plural: "mexikanische Pesos",
                sub_singular: Some("Centavo"),
                sub_plural: Some("Centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "CAD" => Some(CurrencyWords {
                singular: "kanadischer Dollar",
                plural: "kanadische Dollar",
                sub_singular: Some("Cent"),
                sub_plural: Some("Cent"),
                gender: GrammaticalGender::Masculine,
            }),
            "AUD" => Some(CurrencyWords {
                singular: "australischer Dollar",
                plural: "australische Dollar",
                sub_singular: Some("Cent"),
                sub_plural: Some("Cent"),
                gender: GrammaticalGender::Masculine,
            }),
            _ => None,
        }
    }

    fn units(&self) -> &'static [UnitWords] {
        DE_UNITS
    }

    fn format_fraction(&self, num: u64, den: u64) -> Option<String> {
        let den_word = match den {
            2 => return Some(if num == 1 { "ein halb".to_string() } else { format!("{} Halbe", de_cardinal(num, CardinalContext::Standalone)) }),
            3 => "Drittel",
            4 => "Viertel",
            5 => "Fünftel",
            6 => "Sechstel",
            8 => "Achtel",
            10 => "Zehntel",
            12 => "Zwölftel",
            16 => "Sechzehntel",
            100 => "Hundertstel",
            _ => return None,
        };
        let n_word = de_cardinal(num, CardinalContext::BeforeUnit(GrammaticalGender::Neuter));
        Some(format!("{n_word} {den_word}"))
    }

    fn format_24_7(&self) -> &'static str {
        "vierundzwanzig sieben"
    }

    fn is_dative_preposition(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "am" | "im" | "zum" | "vom" | "beim" | "seit" | "ab" | "bis" | "dem" | "den"
        )
    }

    fn is_year_cue_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "jahr" | "jahre" | "im" | "seit" | "ab" | "bis" | "von" | "vor" | "um" | "lag" | "war"
                | "wurde" | "anno" | "januar" | "februar" | "märz" | "april" | "mai" | "juni"
                | "juli" | "august" | "september" | "oktober" | "november" | "dezember"
        )
    }

    fn is_roman_trigger_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "kapitel" | "band" | "teil" | "abschnitt" | "buch" | "akt" | "szene" | "könig"
                | "kaiser" | "papst" | "zar" | "fürst" | "heinrich" | "karl" | "friedrich"
                | "ludwig" | "wilhelm" | "johannes" | "benedikt" | "paul" | "weltkrieg"
                | "stufe" | "klasse" | "quartal"
        )
    }

    fn is_roman_trigger_after(&self, next_word: &str) -> bool {
        matches!(
            next_word.to_lowercase().as_str(),
            "jahrhundert" | "weltkrieg"
        )
    }

    fn is_sentence_starter(&self, next_word: &str) -> bool {
        matches!(
            next_word.to_lowercase().as_str(),
            "der" | "die" | "das" | "ein" | "eine" | "ich" | "du" | "er" | "sie" | "es"
                | "wir" | "ihr" | "dann" | "danach" | "aber" | "und" | "oder" | "doch" | "nun"
                | "jetzt" | "hier" | "heute" | "morgen" | "gestern" | "wenn" | "weil" | "obwohl"
                | "später" | "schließlich"
        )
    }

    fn is_countable_unit_after_year(&self, next_word: &str) -> bool {
        matches!(
            next_word.to_lowercase().as_str(),
            "euro" | "dollar" | "pfund" | "franken" | "prozent" | "grad" | "meter" | "kilometer"
                | "kilogramm" | "gramm" | "liter" | "personen" | "menschen" | "leute" | "stücke"
                | "stück" | "mal" | "punkte" | "tage" | "wochen" | "monate" | "jahre"
        )
    }

    fn abbreviations(&self) -> &'static [AbbreviationRule] {
        DE_ABBRS
    }

    fn spell_letter(&self, ch: char) -> Option<&'static str> {
        match ch.to_ascii_uppercase() {
            'A' => Some("A"),
            'B' => Some("Be"),
            'C' => Some("Zeh"),
            'D' => Some("De"),
            'E' => Some("E"),
            'F' => Some("Eff"),
            'G' => Some("Ge"),
            'H' => Some("Ha"),
            'I' => Some("I"),
            'J' => Some("Jott"),
            'K' => Some("Ka"),
            'L' => Some("Ell"),
            'M' => Some("Emm"),
            'N' => Some("Enn"),
            'O' => Some("O"),
            'P' => Some("Pe"),
            'Q' => Some("Kuh"),
            'R' => Some("Err"),
            'S' => Some("Ess"),
            'T' => Some("Te"),
            'U' => Some("U"),
            'V' => Some("Fau"),
            'W' => Some("Weh"),
            'X' => Some("Iks"),
            'Y' => Some("Üpsilon"),
            'Z' => Some("Zett"),
            _ => None,
        }
    }

    fn is_known_word_not_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "DER" | "DIE" | "DAS" | "UND" | "ODER" | "MIT" | "VON" | "ZUR" | "ZUM" | "IM"
                | "AM" | "IN" | "AN" | "AUF" | "AUS" | "BEI" | "FÜR" | "NACH" | "SEIT" | "VOR"
                | "ICH" | "DU" | "ER" | "SIE" | "ES" | "WIR" | "IHR" | "MAN" | "JA" | "NEIN"
                | "OK" | "STOP" | "HALLO" | "HILFE" | "ACHTUNG" | "HINWEIS" | "INFO" | "TEST"
                | "TEXT" | "CODE" | "EURO" | "NASA" | "NATO" | "SIM" | "PIN" | "TAN" | "RAM"
                | "ROM" | "DAX" | "GEMA" | "LASER" | "RADAR" | "AIDS" | "SARS" | "MERS"
                | "UNESCO" | "UNICEF" | "DIN" | "ISO" | "BUND" | "LAND" | "STADT" | "TAG"
                | "UHR" | "TOP" | "PRO" | "CONTRA" | "US" | "THE" | "AND"
        )
    }

    fn is_curated_spell_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "USB" | "URL" | "USA" | "EU" | "UK" | "UN" | "AI" | "KI" | "IP" | "ID" | "OS"
                | "UI" | "UX" | "FAQ" | "CEO" | "CTO" | "CFO" | "CIA" | "FBI" | "NSA" | "ESA"
                | "EZB" | "ARD" | "ZDF" | "ICE" | "ADAC" | "TÜV" | "HDMI" | "UTF" | "UUID"
                | "BGB" | "STGB" | "GG" | "AGB" | "DSGVO" | "OLED" | "LED" | "WLAN"
        )
    }
}

pub fn de_cardinal(n: u64, ctx: CardinalContext) -> String {
    if n == 0 {
        return "null".to_string();
    }
    if n < 1_000_000 {
        return de_under_million(n, ctx);
    }

    let scales: &[(u64, &str, &str)] = &[
        (1_000_000_000_000_000, "Billiarde", "Billiarden"),
        (1_000_000_000_000, "Billion", "Billionen"),
        (1_000_000_000, "Milliarde", "Milliarden"),
        (1_000_000, "Million", "Millionen"),
    ];
    let mut rem = n;
    let mut parts = Vec::new();
    for &(div, sg, pl) in scales {
        let q = rem / div;
        rem %= div;
        if q == 0 {
            continue;
        }
        if q == 1 {
            parts.push(format!("eine {sg}"));
        } else {
            parts.push(format!(
                "{} {pl}",
                de_under_million(q, CardinalContext::BeforeUnit(GrammaticalGender::Feminine))
            ));
        }
    }
    if rem > 0 {
        parts.push(de_under_million(rem, ctx));
    }
    parts.join(" ")
}

fn de_under_million(n: u64, ctx: CardinalContext) -> String {
    if n < 1000 {
        return de_under_thousand(n, ctx);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let prefix = if th == 1 {
        "ein".to_string()
    } else {
        de_under_thousand(th, CardinalContext::BeforeUnit(GrammaticalGender::Masculine))
    };
    if rem == 0 {
        format!("{prefix}tausend")
    } else {
        format!("{prefix}tausend{}", de_under_thousand(rem, ctx))
    }
}

fn de_under_thousand(n: u64, ctx: CardinalContext) -> String {
    if n < 100 {
        return de_under_hundred(n, ctx);
    }
    let h = n / 100;
    let rem = n % 100;
    let prefix = if h == 1 {
        "ein".to_string()
    } else {
        de_under_hundred(h, CardinalContext::BeforeUnit(GrammaticalGender::Masculine))
    };
    if rem == 0 {
        format!("{prefix}hundert")
    } else {
        format!("{prefix}hundert{}", de_under_hundred(rem, ctx))
    }
}

fn de_under_hundred(n: u64, ctx: CardinalContext) -> String {
    const ONES: &[&str] = &[
        "null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun",
        "zehn", "elf", "zwölf", "dreizehn", "vierzehn", "fünfzehn", "sechzehn", "siebzehn",
        "achtzehn", "neunzehn",
    ];
    const TENS: &[&str] = &[
        "", "", "zwanzig", "dreißig", "vierzig", "fünfzig", "sechzig", "siebzig", "achtzig",
        "neunzig",
    ];
    if n == 1 {
        return match ctx {
            CardinalContext::Standalone => "eins".to_string(),
            CardinalContext::BeforeUnit(GrammaticalGender::Feminine) => "eine".to_string(),
            CardinalContext::BeforeUnit(_) => "ein".to_string(),
        };
    }
    if n < 20 {
        return ONES[n as usize].to_string();
    }
    let t = (n / 10) as usize;
    let u = n % 10;
    if u == 0 {
        TENS[t].to_string()
    } else if u == 1 {
        format!("einund{}", TENS[t])
    } else {
        format!("{}und{}", ONES[u as usize], TENS[t])
    }
}

fn de_ordinal(n: u64, case: NumberCase) -> String {
    let stem = de_ordinal_stem(n);
    match case {
        NumberCase::Nominative => format!("{stem}e"),
        NumberCase::Dative => format!("{stem}en"),
    }
}

fn de_ordinal_stem(n: u64) -> String {
    if n == 0 {
        return "nullt".to_string();
    }
    if n < 100 {
        return match n {
            1 => "erst".to_string(),
            2 => "zweit".to_string(),
            3 => "dritt".to_string(),
            4 => "viert".to_string(),
            5 => "fünft".to_string(),
            6 => "sechst".to_string(),
            7 => "siebt".to_string(),
            8 => "acht".to_string(),
            9 => "neunt".to_string(),
            10..=19 => format!("{}t", de_under_hundred(n, CardinalContext::Standalone)),
            _ => format!("{}st", de_under_hundred(n, CardinalContext::Standalone)),
        };
    }
    if n < 1000 {
        let h = n / 100;
        let rem = n % 100;
        let prefix = if h == 1 {
            "einhundert".to_string()
        } else {
            format!("{}hundert", de_under_hundred(h, CardinalContext::BeforeUnit(GrammaticalGender::Masculine)))
        };
        return if rem == 0 {
            format!("{prefix}st")
        } else {
            format!("{prefix}{}", de_ordinal_stem(rem))
        };
    }
    format!("{}st", de_cardinal(n, CardinalContext::Standalone))
}
