use crate::config::YearStyle;
use crate::lang::{
    AbbreviationRule, CardinalContext, CurrencyWords, GrammaticalGender, LanguageNormalizer,
    Meridiem, NumberCase, NumberFormatStyle, UnitWords,
};

pub struct ItalianNormalizer;

const IT_UNITS: &[UnitWords] = &[
    UnitWords { symbol: "km/h", singular: "chilometro all'ora", plural: "chilometri all'ora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m/s", singular: "metro al secondo", plural: "metri al secondo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mph", singular: "miglio all'ora", plural: "miglia all'ora", gender: GrammaticalGender::Neuter },
    UnitWords { symbol: "kWh", singular: "chilowattora", plural: "chilowattora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mAh", singular: "milliampereora", plural: "milliampereora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Mbps", singular: "megabit al secondo", plural: "megabit al secondo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Gbps", singular: "gigabit al secondo", plural: "gigabit al secondo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mm²", singular: "millimetro quadrato", plural: "millimetri quadrati", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm²", singular: "centimetro quadrato", plural: "centimetri quadrati", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km²", singular: "chilometro quadrato", plural: "chilometri quadrati", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m²", singular: "metro quadrato", plural: "metri quadrati", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm³", singular: "centimetro cubo", plural: "centimetri cubi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m³", singular: "metro cubo", plural: "metri cubi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "sec", singular: "secondo", plural: "secondi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "min", singular: "minuto", plural: "minuti", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "GHz", singular: "gigahertz", plural: "gigahertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MHz", singular: "megahertz", plural: "megahertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kHz", singular: "chilohertz", plural: "chilohertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Hz", singular: "hertz", plural: "hertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mm", singular: "millimetro", plural: "millimetri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm", singular: "centimetro", plural: "centimetri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dm", singular: "decimetro", plural: "decimetri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km", singular: "chilometro", plural: "chilometri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mg", singular: "milligrammo", plural: "milligrammi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kg", singular: "chilogrammo", plural: "chilogrammi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ml", singular: "millilitro", plural: "millilitri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cl", singular: "centilitro", plural: "centilitri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dl", singular: "decilitro", plural: "decilitri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ns", singular: "nanosecondo", plural: "nanosecondi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "µs", singular: "microsecondo", plural: "microsecondi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ms", singular: "millisecondo", plural: "millisecondi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "KB", singular: "kilobyte", plural: "kilobyte", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kB", singular: "kilobyte", plural: "kilobyte", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MB", singular: "megabyte", plural: "megabyte", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "GB", singular: "gigabyte", plural: "gigabyte", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "TB", singular: "terabyte", plural: "terabyte", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kW", singular: "chilowatt", plural: "chilowatt", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MW", singular: "megawatt", plural: "megawatt", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Wh", singular: "wattora", plural: "wattora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mV", singular: "millivolt", plural: "millivolt", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kV", singular: "chilovolt", plural: "chilovolt", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mA", singular: "milliampere", plural: "milliampere", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ha", singular: "ettaro", plural: "ettari", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m", singular: "metro", plural: "metri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "g", singular: "grammo", plural: "grammi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "t", singular: "tonnellata", plural: "tonnellate", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "l", singular: "litro", plural: "litri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "L", singular: "litro", plural: "litri", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "s", singular: "secondo", plural: "secondi", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "h", singular: "ora", plural: "ore", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "W", singular: "watt", plural: "watt", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "V", singular: "volt", plural: "volt", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "A", singular: "ampere", plural: "ampere", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "M", singular: "milione", plural: "milioni", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "B", singular: "miliardo", plural: "miliardi", gender: GrammaticalGender::Masculine },
];

const IT_ABBRS: &[AbbreviationRule] = &[
    AbbreviationRule { abbr: "ad es.", expansion: "ad esempio", case_sensitive: false },
    AbbreviationRule { abbr: "p. es.", expansion: "per esempio", case_sensitive: false },
    AbbreviationRule { abbr: "p.es.", expansion: "per esempio", case_sensitive: false },
    AbbreviationRule { abbr: "ecc.", expansion: "eccetera", case_sensitive: false },
    AbbreviationRule { abbr: "circa", expansion: "circa", case_sensitive: false },
    AbbreviationRule { abbr: "ca.", expansion: "circa", case_sensitive: false },
    AbbreviationRule { abbr: "Dott.", expansion: "dottor", case_sensitive: false },
    AbbreviationRule { abbr: "Dott.ssa", expansion: "dottoressa", case_sensitive: false },
    AbbreviationRule { abbr: "Prof.", expansion: "professor", case_sensitive: false },
    AbbreviationRule { abbr: "Sig.ra", expansion: "signora", case_sensitive: false },
    AbbreviationRule { abbr: "Sig.", expansion: "signor", case_sensitive: false },
    AbbreviationRule { abbr: "Avv.", expansion: "avvocato", case_sensitive: false },
    AbbreviationRule { abbr: "Ing.", expansion: "ingegner", case_sensitive: false },
    AbbreviationRule { abbr: "Arch.", expansion: "architetto", case_sensitive: false },
    AbbreviationRule { abbr: "tel.", expansion: "telefono", case_sensitive: false },
    AbbreviationRule { abbr: "Tel.", expansion: "telefono", case_sensitive: false },
    AbbreviationRule { abbr: "pag.", expansion: "pagina", case_sensitive: false },
    AbbreviationRule { abbr: "pagg.", expansion: "pagine", case_sensitive: false },
    AbbreviationRule { abbr: "cap.", expansion: "capitolo", case_sensitive: false },
    AbbreviationRule { abbr: "art.", expansion: "articolo", case_sensitive: false },
    AbbreviationRule { abbr: "n.", expansion: "numero", case_sensitive: false },
];

impl LanguageNormalizer for ItalianNormalizer {
    fn code(&self) -> &'static str {
        "it"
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
        "virgola"
    }

    fn dot_word(&self) -> &'static str {
        "punto"
    }

    fn at_word(&self) -> &'static str {
        "chiocciola"
    }

    fn slash_word(&self) -> &'static str {
        "barra"
    }

    fn plus_word(&self) -> &'static str {
        "più"
    }

    fn minus_word(&self) -> &'static str {
        "meno"
    }

    fn percent_word(&self) -> &'static str {
        "per cento"
    }

    fn permille_word(&self) -> &'static str {
        "per mille"
    }

    fn range_word(&self) -> &'static str {
        "a"
    }

    fn ratio_word(&self) -> &'static str {
        "a"
    }

    fn and_word(&self) -> &'static str {
        "e"
    }

    fn version_word(&self) -> &'static str {
        "versione"
    }

    fn degree_word(&self, plural: bool) -> &'static str {
        if plural {
            "gradi"
        } else {
            "grado"
        }
    }

    fn cardinal(&self, n: u64, ctx: CardinalContext) -> String {
        it_cardinal(n, ctx)
    }

    fn ordinal(&self, n: u64, gender: GrammaticalGender, _case: NumberCase) -> String {
        it_ordinal(n, gender)
    }

    fn year(&self, y: u64, _style: YearStyle) -> String {
        it_cardinal(y, CardinalContext::Standalone)
    }

    fn month_name(&self, month: u8) -> Option<&'static str> {
        const MONTHS: &[&str] = &[
            "", "gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto",
            "settembre", "ottobre", "novembre", "dicembre",
        ];
        MONTHS.get(month as usize).copied().filter(|m| !m.is_empty())
    }

    fn parse_month_name(&self, word: &str) -> Option<u8> {
        match word.to_lowercase().as_str() {
            "gennaio" => Some(1),
            "febbraio" => Some(2),
            "marzo" => Some(3),
            "aprile" => Some(4),
            "maggio" => Some(5),
            "giugno" => Some(6),
            "luglio" => Some(7),
            "agosto" => Some(8),
            "settembre" => Some(9),
            "ottobre" => Some(10),
            "novembre" => Some(11),
            "dicembre" => Some(12),
            _ => None,
        }
    }

    fn format_date(&self, day: u8, month: u8, year: u64, _prev_word: &str, style: YearStyle) -> String {
        let day_word = if day == 1 {
            "primo".to_string()
        } else {
            it_cardinal(day as u64, CardinalContext::Standalone)
        };
        let m_word = self.month_name(month).unwrap_or("");
        let y_word = self.year(year, style);
        format!("{day_word} {m_word} {y_word}")
    }

    fn format_time(&self, hour: u8, minute: u8, meridiem: Option<Meridiem>, _has_uhr_suffix: bool) -> String {
        let h_word = it_cardinal(hour as u64, CardinalContext::BeforeUnit(GrammaticalGender::Feminine));
        let mut out = if minute == 0 {
            h_word
        } else {
            format!("{h_word} e {}", it_cardinal(minute as u64, CardinalContext::Standalone))
        };
        if let Some(m) = meridiem {
            match m {
                Meridiem::Am => out.push_str(" di mattina"),
                Meridiem::Pm => {
                    if hour < 6 || hour == 12 {
                        out.push_str(" del pomeriggio");
                    } else {
                        out.push_str(" di sera");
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
                plural: "euro",
                sub_singular: Some("centesimo"),
                sub_plural: Some("centesimi"),
                gender: GrammaticalGender::Masculine,
            }),
            "$" => Some(CurrencyWords {
                singular: "dollaro",
                plural: "dollari",
                sub_singular: Some("centesimo"),
                sub_plural: Some("centesimi"),
                gender: GrammaticalGender::Masculine,
            }),
            "USD" => Some(CurrencyWords {
                singular: "dollaro americano",
                plural: "dollari americani",
                sub_singular: Some("centesimo"),
                sub_plural: Some("centesimi"),
                gender: GrammaticalGender::Masculine,
            }),
            "£" => Some(CurrencyWords {
                singular: "sterlina",
                plural: "sterline",
                sub_singular: Some("penny"),
                sub_plural: Some("pence"),
                gender: GrammaticalGender::Feminine,
            }),
            "GBP" => Some(CurrencyWords {
                singular: "sterlina britannica",
                plural: "sterline britanniche",
                sub_singular: Some("penny"),
                sub_plural: Some("pence"),
                gender: GrammaticalGender::Feminine,
            }),
            "CHF" => Some(CurrencyWords {
                singular: "franco svizzero",
                plural: "franchi svizzeri",
                sub_singular: Some("centesimo"),
                sub_plural: Some("centesimi"),
                gender: GrammaticalGender::Masculine,
            }),
            "¥" => Some(CurrencyWords {
                singular: "yen",
                plural: "yen",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Masculine,
            }),
            "JPY" => Some(CurrencyWords {
                singular: "yen giapponese",
                plural: "yen giapponesi",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Masculine,
            }),
            "R$" | "BRL" => Some(CurrencyWords {
                singular: "real brasiliano",
                plural: "real brasiliani",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "MXN" => Some(CurrencyWords {
                singular: "peso messicano",
                plural: "pesos messicani",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "CAD" => Some(CurrencyWords {
                singular: "dollaro canadese",
                plural: "dollari canadesi",
                sub_singular: Some("centesimo"),
                sub_plural: Some("centesimi"),
                gender: GrammaticalGender::Masculine,
            }),
            "AUD" => Some(CurrencyWords {
                singular: "dollaro australiano",
                plural: "dollari australiani",
                sub_singular: Some("centesimo"),
                sub_plural: Some("centesimi"),
                gender: GrammaticalGender::Masculine,
            }),
            _ => None,
        }
    }

    fn units(&self) -> &'static [UnitWords] {
        IT_UNITS
    }

    fn format_fraction(&self, num: u64, den: u64) -> Option<String> {
        let n_word = it_cardinal(num, CardinalContext::BeforeUnit(GrammaticalGender::Masculine));
        let pl = num != 1;
        let den_word = match den {
            2 => if pl { "mezzi" } else { "mezzo" }.to_string(),
            _ => {
                let ord = it_ordinal(den, GrammaticalGender::Masculine);
                if pl {
                    format!("{}i", &ord[..ord.len() - 1])
                } else {
                    ord
                }
            }
        };
        Some(format!("{n_word} {den_word}"))
    }

    fn format_24_7(&self) -> &'static str {
        "ventiquattro ore su ventiquattro, sette giorni su sette"
    }

    fn is_year_cue_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "nel" | "nell" | "dal" | "fino" | "anno" | "gennaio" | "febbraio" | "marzo"
                | "aprile" | "maggio" | "giugno" | "luglio" | "agosto" | "settembre" | "ottobre"
                | "novembre" | "dicembre"
        )
    }

    fn is_roman_trigger_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "capitolo" | "volume" | "parte" | "sezione" | "libro" | "atto" | "scena" | "re"
                | "regina" | "papa" | "imperatore" | "carlo" | "vittorio" | "emanuele"
                | "giovanni" | "paolo" | "benedetto" | "secolo" | "guerra" | "fase" | "livello"
        )
    }

    fn is_roman_trigger_after(&self, next_word: &str) -> bool {
        matches!(next_word.to_lowercase().as_str(), "secolo")
    }

    fn is_countable_unit_after_year(&self, next_word: &str) -> bool {
        matches!(
            next_word.to_lowercase().as_str(),
            "euro" | "dollari" | "sterline" | "franchi" | "persone" | "giorni" | "mesi" | "anni"
                | "volte" | "metri" | "chilometri" | "grammi" | "chilogrammi"
        )
    }

    fn abbreviations(&self) -> &'static [AbbreviationRule] {
        IT_ABBRS
    }

    fn spell_letter(&self, ch: char) -> Option<&'static str> {
        match ch.to_ascii_uppercase() {
            'A' => Some("A"),
            'B' => Some("Bi"),
            'C' => Some("Ci"),
            'D' => Some("Di"),
            'E' => Some("E"),
            'F' => Some("Effe"),
            'G' => Some("Gi"),
            'H' => Some("Acca"),
            'I' => Some("I"),
            'J' => Some("I lunga"),
            'K' => Some("Cappa"),
            'L' => Some("Elle"),
            'M' => Some("Emme"),
            'N' => Some("Enne"),
            'O' => Some("O"),
            'P' => Some("Pi"),
            'Q' => Some("Cu"),
            'R' => Some("Erre"),
            'S' => Some("Esse"),
            'T' => Some("Ti"),
            'U' => Some("U"),
            'V' => Some("Vu"),
            'W' => Some("Doppia vu"),
            'X' => Some("Ics"),
            'Y' => Some("Ipsilon"),
            'Z' => Some("Zeta"),
            _ => None,
        }
    }

    fn is_known_word_not_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "DI" | "DA" | "IN" | "CON" | "SU" | "PER" | "TRA" | "FRA" | "IL" | "LO" | "LA"
                | "GLI" | "LE" | "UN" | "UNA" | "UNO" | "CHE" | "NON" | "MA" | "SI" | "NO"
                | "OK" | "CIAO" | "STOP" | "FINE" | "INFO" | "TEST" | "TEXT" | "CODE" | "EURO"
                | "NASA" | "NATO" | "SIM" | "PIN" | "RAM" | "ROM" | "RADAR" | "LASER"
                | "UNESCO" | "UNICEF" | "FIAT" | "US"
        )
    }

    fn is_curated_spell_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "USB" | "URL" | "USA" | "UE" | "EU" | "UK" | "ONU" | "IA" | "AI" | "IP" | "ID"
                | "OS" | "UI" | "UX" | "FAQ" | "CEO" | "CTO" | "CFO" | "IVA" | "CAP" | "IBAN"
                | "HDMI" | "UTF" | "UUID" | "LED" | "OLED" | "GPS" | "RAI"
        )
    }
}

pub fn it_cardinal(n: u64, ctx: CardinalContext) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    if n < 1_000_000 {
        return it_under_million(n, ctx);
    }
    let scales: &[(u64, &str, &str)] = &[
        (1_000_000_000_000_000, "biliardo", "biliardi"),
        (1_000_000_000_000, "bilione", "bilioni"),
        (1_000_000_000, "miliardo", "miliardi"),
        (1_000_000, "milione", "milioni"),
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
                it_under_million(q, CardinalContext::BeforeUnit(GrammaticalGender::Masculine))
            ));
        }
    }
    if rem > 0 {
        parts.push(it_under_million(rem, ctx));
    }
    parts.join(" ")
}

fn it_under_million(n: u64, ctx: CardinalContext) -> String {
    if n < 1000 {
        return it_under_thousand(n, ctx);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let prefix = if th == 1 {
        "mille".to_string()
    } else {
        format!(
            "{}mila",
            it_under_thousand(th, CardinalContext::Standalone)
        )
    };
    if rem == 0 {
        prefix
    } else {
        format!("{prefix}{}", it_under_thousand(rem, ctx))
    }
}

fn it_under_thousand(n: u64, ctx: CardinalContext) -> String {
    if n < 100 {
        return it_under_hundred(n, ctx);
    }
    let h = n / 100;
    let rem = n % 100;
    let prefix = if h == 1 {
        "cento".to_string()
    } else {
        format!("{}cento", it_under_hundred(h, CardinalContext::Standalone))
    };
    if rem == 0 {
        return prefix;
    }
    let tail = it_under_hundred(rem, ctx);
    // Italian elision of `cento` before `otto` / `ottanta` (`centottanta`, `duecentotto`)
    if rem == 8 || (80..=89).contains(&rem) {
        format!("{}{tail}", &prefix[..prefix.len() - 1])
    } else {
        format!("{prefix}{tail}")
    }
}

fn it_under_hundred(n: u64, ctx: CardinalContext) -> String {
    const ONES: &[&str] = &[
        "zero", "uno", "due", "tre", "quattro", "cinque", "sei", "sette", "otto", "nove",
        "dieci", "undici", "dodici", "tredici", "quattordici", "quindici", "sedici",
        "diciassette", "diciotto", "diciannove",
    ];
    const TENS: &[&str] = &[
        "", "", "venti", "trenta", "quaranta", "cinquanta", "sessanta", "settanta", "ottanta",
        "novanta",
    ];
    if n == 1 {
        return match ctx {
            CardinalContext::Standalone => "uno".to_string(),
            CardinalContext::BeforeUnit(GrammaticalGender::Feminine) => "una".to_string(),
            CardinalContext::BeforeUnit(_) => "un".to_string(),
        };
    }
    if n < 20 {
        return ONES[n as usize].to_string();
    }
    let t = (n / 10) as usize;
    let u = n % 10;
    let ten_base = TENS[t];
    match u {
        0 => ten_base.to_string(),
        1 | 8 => {
            let elided = &ten_base[..ten_base.len() - 1];
            let unit = if u == 1 {
                match ctx {
                    CardinalContext::BeforeUnit(GrammaticalGender::Feminine) => "una",
                    _ => "uno",
                }
            } else {
                "otto"
            };
            format!("{elided}{unit}")
        }
        3 => format!("{ten_base}tré"),
        _ => format!("{ten_base}{}", ONES[u as usize]),
    }
}

fn it_ordinal(n: u64, gender: GrammaticalGender) -> String {
    let fem = gender == GrammaticalGender::Feminine;
    let end = if fem { 'a' } else { 'o' };
    match n {
        1 => format!("prim{end}"),
        2 => format!("second{end}"),
        3 => format!("terz{end}"),
        4 => format!("quart{end}"),
        5 => format!("quint{end}"),
        6 => format!("sest{end}"),
        7 => format!("settim{end}"),
        8 => format!("ottav{end}"),
        9 => format!("non{end}"),
        10 => format!("decim{end}"),
        _ => {
            let base = it_cardinal(n, CardinalContext::Standalone);
            if base.ends_with("tré") {
                let prefix = base.trim_end_matches("tré");
                return format!("{prefix}treesim{end}");
            }
            if let Some(last) = base.chars().last() {
                if matches!(last, 'o' | 'a' | 'e' | 'i') {
                    let prefix = &base[..base.len() - last.len_utf8()];
                    return format!("{prefix}esim{end}");
                }
            }
            format!("{base}esim{end}")
        }
    }
}
