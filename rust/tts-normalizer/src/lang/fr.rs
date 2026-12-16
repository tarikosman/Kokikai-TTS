use crate::config::YearStyle;
use crate::lang::{
    AbbreviationRule, CardinalContext, CurrencyWords, GrammaticalGender, LanguageNormalizer,
    Meridiem, NumberCase, NumberFormatStyle, UnitWords,
};

pub struct FrenchNormalizer;

const FR_UNITS: &[UnitWords] = &[
    UnitWords { symbol: "km/h", singular: "kilomètre par heure", plural: "kilomètres par heure", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m/s", singular: "mètre par seconde", plural: "mètres par seconde", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mph", singular: "mile par heure", plural: "miles par heure", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kWh", singular: "kilowattheure", plural: "kilowattheures", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mAh", singular: "milliampère-heure", plural: "milliampères-heures", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Mbps", singular: "mégabits par seconde", plural: "mégabits par seconde", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Gbps", singular: "gigabits par seconde", plural: "gigabits par seconde", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mm²", singular: "millimètre carré", plural: "millimètres carrés", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm²", singular: "centimètre carré", plural: "centimètres carrés", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km²", singular: "kilomètre carré", plural: "kilomètres carrés", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m²", singular: "mètre carré", plural: "mètres carrés", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm³", singular: "centimètre cube", plural: "centimètres cubes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m³", singular: "mètre cube", plural: "mètres cubes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "sec", singular: "seconde", plural: "secondes", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "min", singular: "minute", plural: "minutes", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "GHz", singular: "gigahertz", plural: "gigahertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MHz", singular: "mégahertz", plural: "mégahertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kHz", singular: "kilohertz", plural: "kilohertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Hz", singular: "hertz", plural: "hertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mm", singular: "millimètre", plural: "millimètres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm", singular: "centimètre", plural: "centimètres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dm", singular: "décimètre", plural: "décimètres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km", singular: "kilomètre", plural: "kilomètres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mg", singular: "milligramme", plural: "milligrammes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kg", singular: "kilogramme", plural: "kilogrammes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ml", singular: "millilitre", plural: "millilitres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cl", singular: "centilitre", plural: "centilitres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dl", singular: "décilitre", plural: "décilitres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ns", singular: "nanoseconde", plural: "nanosecondes", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "µs", singular: "microseconde", plural: "microsecondes", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "ms", singular: "milliseconde", plural: "millisecondes", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "Ko", singular: "kilooctet", plural: "kilooctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Mo", singular: "mégaoctet", plural: "mégaoctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Go", singular: "gigaoctet", plural: "gigaoctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "To", singular: "téraoctet", plural: "téraoctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "KB", singular: "kilooctet", plural: "kilooctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kB", singular: "kilooctet", plural: "kilooctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MB", singular: "mégaoctet", plural: "mégaoctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "GB", singular: "gigaoctet", plural: "gigaoctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "TB", singular: "téraoctet", plural: "téraoctets", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kW", singular: "kilowatt", plural: "kilowatts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MW", singular: "mégawatt", plural: "mégawatts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Wh", singular: "wattheure", plural: "wattheures", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mV", singular: "millivolt", plural: "millivolts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kV", singular: "kilovolt", plural: "kilovolts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mA", singular: "milliampère", plural: "milliampères", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ha", singular: "hectare", plural: "hectares", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m", singular: "mètre", plural: "mètres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "g", singular: "gramme", plural: "grammes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "t", singular: "tonne", plural: "tonnes", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "l", singular: "litre", plural: "litres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "L", singular: "litre", plural: "litres", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "s", singular: "seconde", plural: "secondes", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "h", singular: "heure", plural: "heures", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "W", singular: "watt", plural: "watts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "V", singular: "volt", plural: "volts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "A", singular: "ampère", plural: "ampères", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "M", singular: "million", plural: "millions", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "B", singular: "milliard", plural: "milliards", gender: GrammaticalGender::Masculine },
];

const FR_ABBRS: &[AbbreviationRule] = &[
    AbbreviationRule { abbr: "c.-à-d.", expansion: "c'est-à-dire", case_sensitive: false },
    AbbreviationRule { abbr: "p. ex.", expansion: "par exemple", case_sensitive: false },
    AbbreviationRule { abbr: "p.ex.", expansion: "par exemple", case_sensitive: false },
    AbbreviationRule { abbr: "etc.", expansion: "et cetera", case_sensitive: false },
    AbbreviationRule { abbr: "env.", expansion: "environ", case_sensitive: false },
    AbbreviationRule { abbr: "Prof.", expansion: "professeur", case_sensitive: false },
    AbbreviationRule { abbr: "Mlle", expansion: "mademoiselle", case_sensitive: false },
    AbbreviationRule { abbr: "Mme", expansion: "madame", case_sensitive: false },
    AbbreviationRule { abbr: "M.", expansion: "monsieur", case_sensitive: true },
    AbbreviationRule { abbr: "Dr.", expansion: "docteur", case_sensitive: false },
    AbbreviationRule { abbr: "tél.", expansion: "téléphone", case_sensitive: false },
    AbbreviationRule { abbr: "Tél.", expansion: "téléphone", case_sensitive: false },
    AbbreviationRule { abbr: "av.", expansion: "avenue", case_sensitive: false },
    AbbreviationRule { abbr: "bd.", expansion: "boulevard", case_sensitive: false },
    AbbreviationRule { abbr: "n°", expansion: "numéro", case_sensitive: false },
    AbbreviationRule { abbr: "N°", expansion: "numéro", case_sensitive: false },
    AbbreviationRule { abbr: "chap.", expansion: "chapitre", case_sensitive: false },
    AbbreviationRule { abbr: "art.", expansion: "article", case_sensitive: false },
    AbbreviationRule { abbr: "cf.", expansion: "confère", case_sensitive: false },
    AbbreviationRule { abbr: "ex.", expansion: "exemple", case_sensitive: false },
];

impl LanguageNormalizer for FrenchNormalizer {
    fn code(&self) -> &'static str {
        "fr"
    }

    fn number_style(&self) -> NumberFormatStyle {
        NumberFormatStyle {
            thousands_sep: '.',
            decimal_sep: ',',
            allow_space_thousands: true,
            day_first_slash_dates: true,
        }
    }

    fn decimal_word(&self) -> &'static str {
        "virgule"
    }

    fn dot_word(&self) -> &'static str {
        "point"
    }

    fn at_word(&self) -> &'static str {
        "arobase"
    }

    fn slash_word(&self) -> &'static str {
        "barre oblique"
    }

    fn plus_word(&self) -> &'static str {
        "plus"
    }

    fn minus_word(&self) -> &'static str {
        "moins"
    }

    fn percent_word(&self) -> &'static str {
        "pour cent"
    }

    fn permille_word(&self) -> &'static str {
        "pour mille"
    }

    fn range_word(&self) -> &'static str {
        "à"
    }

    fn ratio_word(&self) -> &'static str {
        "sur"
    }

    fn and_word(&self) -> &'static str {
        "et"
    }

    fn version_word(&self) -> &'static str {
        "version"
    }

    fn degree_word(&self, plural: bool) -> &'static str {
        if plural {
            "degrés"
        } else {
            "degré"
        }
    }

    fn cardinal(&self, n: u64, ctx: CardinalContext) -> String {
        fr_cardinal(n, ctx, true)
    }

    fn ordinal(&self, n: u64, gender: GrammaticalGender, _case: NumberCase) -> String {
        fr_ordinal(n, gender)
    }

    fn year(&self, y: u64, _style: YearStyle) -> String {
        fr_cardinal(y, CardinalContext::Standalone, true)
    }

    fn month_name(&self, month: u8) -> Option<&'static str> {
        const MONTHS: &[&str] = &[
            "", "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août",
            "septembre", "octobre", "novembre", "décembre",
        ];
        MONTHS.get(month as usize).copied().filter(|m| !m.is_empty())
    }

    fn parse_month_name(&self, word: &str) -> Option<u8> {
        match word.to_lowercase().as_str() {
            "janvier" => Some(1),
            "février" | "fevrier" => Some(2),
            "mars" => Some(3),
            "avril" => Some(4),
            "mai" => Some(5),
            "juin" => Some(6),
            "juillet" => Some(7),
            "août" | "aout" => Some(8),
            "septembre" => Some(9),
            "octobre" => Some(10),
            "novembre" => Some(11),
            "décembre" | "decembre" => Some(12),
            _ => None,
        }
    }

    fn format_date(&self, day: u8, month: u8, year: u64, _prev_word: &str, style: YearStyle) -> String {
        let day_word = if day == 1 {
            "premier".to_string()
        } else {
            fr_cardinal(day as u64, CardinalContext::Standalone, true)
        };
        let m_word = self.month_name(month).unwrap_or("");
        let y_word = self.year(year, style);
        format!("{day_word} {m_word} {y_word}")
    }

    fn format_time(&self, hour: u8, minute: u8, meridiem: Option<Meridiem>, _has_uhr_suffix: bool) -> String {
        let h_word = fr_cardinal(hour as u64, CardinalContext::BeforeUnit(GrammaticalGender::Feminine), true);
        let unit = if hour <= 1 { "heure" } else { "heures" };
        let mut out = if minute == 0 {
            format!("{h_word} {unit}")
        } else {
            format!("{h_word} {unit} {}", fr_cardinal(minute as u64, CardinalContext::Standalone, true))
        };
        if let Some(m) = meridiem {
            match m {
                Meridiem::Am => out.push_str(" du matin"),
                Meridiem::Pm => {
                    if hour < 6 || hour == 12 {
                        out.push_str(" de l'après-midi");
                    } else {
                        out.push_str(" du soir");
                    }
                }
            }
        }
        out
    }

    fn currency(&self, symbol_or_code: &str) -> Option<CurrencyWords> {
        match symbol_or_code {
            "€" | "EUR" => Some(CurrencyWords {
                singular: "euro",
                plural: "euros",
                sub_singular: Some("centime"),
                sub_plural: Some("centimes"),
                gender: GrammaticalGender::Masculine,
            }),
            "$" => Some(CurrencyWords {
                singular: "dollar",
                plural: "dollars",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Masculine,
            }),
            "USD" => Some(CurrencyWords {
                singular: "dollar américain",
                plural: "dollars américains",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Masculine,
            }),
            "£" | "GBP" => Some(CurrencyWords {
                singular: "livre sterling",
                plural: "livres sterling",
                sub_singular: Some("penny"),
                sub_plural: Some("pence"),
                gender: GrammaticalGender::Feminine,
            }),
            "CHF" => Some(CurrencyWords {
                singular: "franc suisse",
                plural: "francs suisses",
                sub_singular: Some("centime"),
                sub_plural: Some("centimes"),
                gender: GrammaticalGender::Masculine,
            }),
            "¥" => Some(CurrencyWords {
                singular: "yen",
                plural: "yens",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Masculine,
            }),
            "JPY" => Some(CurrencyWords {
                singular: "yen japonais",
                plural: "yens japonais",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Masculine,
            }),
            "R$" | "BRL" => Some(CurrencyWords {
                singular: "réal brésilien",
                plural: "réaux brésiliens",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "MXN" => Some(CurrencyWords {
                singular: "peso mexicain",
                plural: "pesos mexicains",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "CAD" => Some(CurrencyWords {
                singular: "dollar canadien",
                plural: "dollars canadiens",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Masculine,
            }),
            "AUD" => Some(CurrencyWords {
                singular: "dollar australien",
                plural: "dollars australiens",
                sub_singular: Some("cent"),
                sub_plural: Some("cents"),
                gender: GrammaticalGender::Masculine,
            }),
            _ => None,
        }
    }

    fn units(&self) -> &'static [UnitWords] {
        FR_UNITS
    }

    fn format_fraction(&self, num: u64, den: u64) -> Option<String> {
        let n_word = fr_cardinal(num, CardinalContext::BeforeUnit(GrammaticalGender::Masculine), true);
        let pl = num != 1;
        let den_word = match den {
            2 => if pl { "demis" } else { "demi" }.to_string(),
            3 => "tiers".to_string(),
            4 => if pl { "quarts" } else { "quart" }.to_string(),
            _ => {
                let ord = fr_ordinal(den, GrammaticalGender::Masculine);
                if pl { format!("{ord}s") } else { ord }
            }
        };
        Some(format!("{n_word} {den_word}"))
    }

    fn format_24_7(&self) -> &'static str {
        "vingt-quatre heures sur vingt-quatre, sept jours sur sept"
    }

    fn is_year_cue_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "en" | "depuis" | "jusqu'en" | "année" | "vers" | "janvier" | "février" | "mars"
                | "avril" | "mai" | "juin" | "juillet" | "août" | "septembre" | "octobre"
                | "novembre" | "décembre"
        )
    }

    fn is_roman_trigger_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "chapitre" | "tome" | "partie" | "section" | "livre" | "acte" | "scène" | "roi"
                | "reine" | "pape" | "empereur" | "louis" | "charles" | "henri" | "françois"
                | "jean" | "paul" | "siècle" | "guerre" | "phase" | "niveau"
        )
    }

    fn is_roman_trigger_after(&self, next_word: &str) -> bool {
        matches!(next_word.to_lowercase().as_str(), "siècle" | "arrondissement")
    }

    fn is_countable_unit_after_year(&self, next_word: &str) -> bool {
        matches!(
            next_word.to_lowercase().as_str(),
            "euros" | "dollars" | "livres" | "francs" | "personnes" | "jours" | "mois" | "ans"
                | "fois" | "mètres" | "kilomètres" | "grammes" | "kilogrammes"
        )
    }

    fn abbreviations(&self) -> &'static [AbbreviationRule] {
        FR_ABBRS
    }

    fn spell_letter(&self, ch: char) -> Option<&'static str> {
        match ch.to_ascii_uppercase() {
            'A' => Some("A"),
            'B' => Some("Bé"),
            'C' => Some("Cé"),
            'D' => Some("Dé"),
            'E' => Some("E"),
            'F' => Some("Effe"),
            'G' => Some("Gé"),
            'H' => Some("Hache"),
            'I' => Some("I"),
            'J' => Some("Ji"),
            'K' => Some("Ka"),
            'L' => Some("Elle"),
            'M' => Some("Emme"),
            'N' => Some("Enne"),
            'O' => Some("O"),
            'P' => Some("Pé"),
            'Q' => Some("Ku"),
            'R' => Some("Erre"),
            'S' => Some("Esse"),
            'T' => Some("Té"),
            'U' => Some("U"),
            'V' => Some("Vé"),
            'W' => Some("Double vé"),
            'X' => Some("Ixe"),
            'Y' => Some("I grec"),
            'Z' => Some("Zède"),
            _ => None,
        }
    }

    fn is_known_word_not_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "DE" | "LA" | "LE" | "LES" | "DU" | "DES" | "ET" | "OU" | "EN" | "AU" | "AUX"
                | "UN" | "UNE" | "POUR" | "PAR" | "SUR" | "DANS" | "AVEC" | "SANS" | "QUI"
                | "QUE" | "OUI" | "NON" | "OK" | "STOP" | "FIN" | "INFO" | "TEST" | "TEXT"
                | "CODE" | "EURO" | "NASA" | "NATO" | "OTAN" | "SIM" | "PIN" | "RAM" | "ROM"
                | "RADAR" | "LASER" | "UNESCO" | "UNICEF" | "SIDA" | "SNCF" | "US"
        )
    }

    fn is_curated_spell_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "USB" | "URL" | "USA" | "UE" | "EU" | "UK" | "ONU" | "IA" | "AI" | "IP" | "ID"
                | "OS" | "UI" | "UX" | "FAQ" | "PDG" | "CEO" | "CTO" | "CFO" | "TGV" | "RER"
                | "TVA" | "RIB" | "IBAN" | "HDMI" | "UTF" | "UUID" | "LED" | "OLED" | "GPS"
        )
    }
}

pub fn fr_cardinal(n: u64, ctx: CardinalContext, is_final: bool) -> String {
    if n == 0 {
        return "zéro".to_string();
    }
    if n < 1_000_000 {
        return fr_under_million(n, ctx, is_final);
    }
    let scales: &[(u64, &str, &str)] = &[
        (1_000_000_000_000_000, "billiard", "billiards"),
        (1_000_000_000_000, "billion", "billions"),
        (1_000_000_000, "milliard", "milliards"),
        (1_000_000, "million", "millions"),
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
            parts.push(format!("un {sg}"));
        } else {
            parts.push(format!(
                "{} {pl}",
                fr_under_million(q, CardinalContext::BeforeUnit(GrammaticalGender::Masculine), true)
            ));
        }
    }
    if rem > 0 {
        parts.push(fr_under_million(rem, ctx, is_final));
    }
    parts.join(" ")
}

fn fr_under_million(n: u64, ctx: CardinalContext, is_final: bool) -> String {
    if n < 1000 {
        return fr_under_thousand(n, ctx, is_final);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let th_part = if th == 1 {
        "mille".to_string()
    } else {
        format!(
            "{} mille",
            fr_under_thousand(th, CardinalContext::BeforeUnit(GrammaticalGender::Masculine), false)
        )
    };
    if rem == 0 {
        th_part
    } else {
        format!("{th_part} {}", fr_under_thousand(rem, ctx, is_final))
    }
}

fn fr_under_thousand(n: u64, ctx: CardinalContext, is_final: bool) -> String {
    if n < 100 {
        return fr_under_hundred(n, ctx, is_final);
    }
    let h = n / 100;
    let rem = n % 100;
    let h_str = if h == 1 {
        "cent".to_string()
    } else if rem == 0 && is_final {
        format!("{} cents", fr_under_hundred(h, CardinalContext::Standalone, false))
    } else {
        format!("{} cent", fr_under_hundred(h, CardinalContext::Standalone, false))
    };
    if rem == 0 {
        h_str
    } else {
        format!("{h_str} {}", fr_under_hundred(rem, ctx, is_final))
    }
}

fn fr_under_hundred(n: u64, ctx: CardinalContext, is_final: bool) -> String {
    const ONES: &[&str] = &[
        "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix",
        "onze", "douze", "treize", "quatorze", "quinze", "seize", "dix-sept", "dix-huit",
        "dix-neuf",
    ];
    const TENS: &[&str] = &[
        "", "dix", "vingt", "trente", "quarante", "cinquante", "soixante", "soixante",
        "quatre-vingt", "quatre-vingt",
    ];
    let one_word = if ctx == CardinalContext::BeforeUnit(GrammaticalGender::Feminine) {
        "une"
    } else {
        "un"
    };
    if n == 1 {
        return one_word.to_string();
    }
    if n < 20 {
        return ONES[n as usize].to_string();
    }
    if n < 70 {
        let t = (n / 10) as usize;
        let u = n % 10;
        return match u {
            0 => TENS[t].to_string(),
            1 => format!("{} et {one_word}", TENS[t]),
            _ => format!("{}-{}", TENS[t], ONES[u as usize]),
        };
    }
    if n < 80 {
        let rem = n - 60;
        return if rem == 11 {
            "soixante et onze".to_string()
        } else {
            format!("soixante-{}", ONES[rem as usize])
        };
    }
    if n == 80 {
        return if is_final {
            "quatre-vingts".to_string()
        } else {
            "quatre-vingt".to_string()
        };
    }
    let rem = n - 80;
    if rem == 1 {
        format!("quatre-vingt-{one_word}")
    } else {
        format!("quatre-vingt-{}", ONES[rem as usize])
    }
}

fn fr_ordinal(n: u64, gender: GrammaticalGender) -> String {
    if n == 1 {
        return if gender == GrammaticalGender::Feminine {
            "première".to_string()
        } else {
            "premier".to_string()
        };
    }
    let base = fr_cardinal(n, CardinalContext::Standalone, true);
    if base.ends_with("cinq") {
        format!("{base}uième")
    } else if base.ends_with("neuf") {
        format!("{}vième", &base[..base.len() - 1])
    } else if base.ends_with(['e', 's']) {
        format!("{}ième", &base[..base.len() - 1])
    } else {
        format!("{base}ième")
    }
}
