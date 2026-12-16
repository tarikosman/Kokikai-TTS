use crate::config::YearStyle;
use crate::lang::{
    AbbreviationRule, CardinalContext, CurrencyWords, GrammaticalGender, LanguageNormalizer,
    Meridiem, NumberCase, NumberFormatStyle, UnitWords,
};

pub struct SpanishNormalizer;

const ES_UNITS: &[UnitWords] = &[
    UnitWords { symbol: "km/h", singular: "kilómetro por hora", plural: "kilómetros por hora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m/s", singular: "metro por segundo", plural: "metros por segundo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mph", singular: "milla por hora", plural: "millas por hora", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "kWh", singular: "kilovatio hora", plural: "kilovatios hora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mAh", singular: "miliamperio hora", plural: "miliamperios hora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Mbps", singular: "megabits por segundo", plural: "megabits por segundo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Gbps", singular: "gigabits por segundo", plural: "gigabits por segundo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mm²", singular: "milímetro cuadrado", plural: "milímetros cuadrados", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm²", singular: "centímetro cuadrado", plural: "centímetros cuadrados", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km²", singular: "kilómetro cuadrado", plural: "kilómetros cuadrados", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m²", singular: "metro cuadrado", plural: "metros cuadrados", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm³", singular: "centímetro cúbico", plural: "centímetros cúbicos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m³", singular: "metro cúbico", plural: "metros cúbicos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "sec", singular: "segundo", plural: "segundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "min", singular: "minuto", plural: "minutos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "GHz", singular: "gigahercio", plural: "gigahercios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MHz", singular: "megahercio", plural: "megahercios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kHz", singular: "kilohercio", plural: "kilohercios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Hz", singular: "hercio", plural: "hercios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mm", singular: "milímetro", plural: "milímetros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm", singular: "centímetro", plural: "centímetros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dm", singular: "decímetro", plural: "decímetros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km", singular: "kilómetro", plural: "kilómetros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mg", singular: "miligramo", plural: "miligramos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kg", singular: "kilogramo", plural: "kilogramos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ml", singular: "mililitro", plural: "mililitros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cl", singular: "centilitro", plural: "centilitros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dl", singular: "decilitro", plural: "decilitros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ns", singular: "nanosegundo", plural: "nanosegundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "µs", singular: "microsegundo", plural: "microsegundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ms", singular: "milisegundo", plural: "milisegundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "KB", singular: "kilobyte", plural: "kilobytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kB", singular: "kilobyte", plural: "kilobytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MB", singular: "megabyte", plural: "megabytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "GB", singular: "gigabyte", plural: "gigabytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "TB", singular: "terabyte", plural: "terabytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kW", singular: "kilovatio", plural: "kilovatios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MW", singular: "megavatio", plural: "megavatios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Wh", singular: "vatio hora", plural: "vatios hora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mV", singular: "milivoltio", plural: "milivoltios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kV", singular: "kilovoltio", plural: "kilovoltios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mA", singular: "miliamperio", plural: "miliamperios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ha", singular: "hectárea", plural: "hectáreas", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "m", singular: "metro", plural: "metros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "g", singular: "gramo", plural: "gramos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "t", singular: "tonelada", plural: "toneladas", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "l", singular: "litro", plural: "litros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "L", singular: "litro", plural: "litros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "s", singular: "segundo", plural: "segundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "h", singular: "hora", plural: "horas", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "W", singular: "vatio", plural: "vatios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "V", singular: "voltio", plural: "voltios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "A", singular: "amperio", plural: "amperios", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "M", singular: "millón", plural: "millones", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "B", singular: "mil millones", plural: "mil millones", gender: GrammaticalGender::Masculine },
];

const ES_ABBRS: &[AbbreviationRule] = &[
    AbbreviationRule { abbr: "p. ej.", expansion: "por ejemplo", case_sensitive: false },
    AbbreviationRule { abbr: "p.ej.", expansion: "por ejemplo", case_sensitive: false },
    AbbreviationRule { abbr: "es decir", expansion: "es decir", case_sensitive: false },
    AbbreviationRule { abbr: "etc.", expansion: "etcétera", case_sensitive: false },
    AbbreviationRule { abbr: "aprox.", expansion: "aproximadamente", case_sensitive: false },
    AbbreviationRule { abbr: "Prof.", expansion: "profesor", case_sensitive: false },
    AbbreviationRule { abbr: "Sra.", expansion: "señora", case_sensitive: false },
    AbbreviationRule { abbr: "Srta.", expansion: "señorita", case_sensitive: false },
    AbbreviationRule { abbr: "Sr.", expansion: "señor", case_sensitive: false },
    AbbreviationRule { abbr: "Dr.", expansion: "doctor", case_sensitive: false },
    AbbreviationRule { abbr: "Dra.", expansion: "doctora", case_sensitive: false },
    AbbreviationRule { abbr: "Núm.", expansion: "número", case_sensitive: false },
    AbbreviationRule { abbr: "núm.", expansion: "número", case_sensitive: false },
    AbbreviationRule { abbr: "pág.", expansion: "página", case_sensitive: false },
    AbbreviationRule { abbr: "págs.", expansion: "páginas", case_sensitive: false },
    AbbreviationRule { abbr: "tel.", expansion: "teléfono", case_sensitive: false },
    AbbreviationRule { abbr: "Av.", expansion: "avenida", case_sensitive: false },
    AbbreviationRule { abbr: "Avda.", expansion: "avenida", case_sensitive: false },
    AbbreviationRule { abbr: "ud.", expansion: "usted", case_sensitive: false },
    AbbreviationRule { abbr: "uds.", expansion: "ustedes", case_sensitive: false },
    AbbreviationRule { abbr: "núms.", expansion: "números", case_sensitive: false },
    AbbreviationRule { abbr: "cap.", expansion: "capítulo", case_sensitive: false },
    AbbreviationRule { abbr: "art.", expansion: "artículo", case_sensitive: false },
];

impl LanguageNormalizer for SpanishNormalizer {
    fn code(&self) -> &'static str {
        "es"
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
        "coma"
    }

    fn dot_word(&self) -> &'static str {
        "punto"
    }

    fn at_word(&self) -> &'static str {
        "arroba"
    }

    fn slash_word(&self) -> &'static str {
        "barra"
    }

    fn plus_word(&self) -> &'static str {
        "más"
    }

    fn minus_word(&self) -> &'static str {
        "menos"
    }

    fn percent_word(&self) -> &'static str {
        "por ciento"
    }

    fn permille_word(&self) -> &'static str {
        "por mil"
    }

    fn range_word(&self) -> &'static str {
        "a"
    }

    fn ratio_word(&self) -> &'static str {
        "a"
    }

    fn and_word(&self) -> &'static str {
        "y"
    }

    fn version_word(&self) -> &'static str {
        "versión"
    }

    fn degree_word(&self, plural: bool) -> &'static str {
        if plural {
            "grados"
        } else {
            "grado"
        }
    }

    fn cardinal(&self, n: u64, ctx: CardinalContext) -> String {
        es_cardinal(n, ctx)
    }

    fn ordinal(&self, n: u64, gender: GrammaticalGender, _case: NumberCase) -> String {
        es_ordinal(n, gender)
    }

    fn year(&self, y: u64, _style: YearStyle) -> String {
        es_cardinal(y, CardinalContext::Standalone)
    }

    fn month_name(&self, month: u8) -> Option<&'static str> {
        const MONTHS: &[&str] = &[
            "", "enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto",
            "septiembre", "octubre", "noviembre", "diciembre",
        ];
        MONTHS.get(month as usize).copied().filter(|m| !m.is_empty())
    }

    fn parse_month_name(&self, word: &str) -> Option<u8> {
        match word.to_lowercase().as_str() {
            "enero" => Some(1),
            "febrero" => Some(2),
            "marzo" => Some(3),
            "abril" => Some(4),
            "mayo" => Some(5),
            "junio" => Some(6),
            "julio" => Some(7),
            "agosto" => Some(8),
            "septiembre" | "setiembre" => Some(9),
            "octubre" => Some(10),
            "noviembre" => Some(11),
            "diciembre" => Some(12),
            _ => None,
        }
    }

    fn format_date(&self, day: u8, month: u8, year: u64, _prev_word: &str, style: YearStyle) -> String {
        let day_word = if day == 1 {
            "primero".to_string()
        } else {
            es_cardinal(day as u64, CardinalContext::Standalone)
        };
        let m_word = self.month_name(month).unwrap_or("");
        let y_word = self.year(year, style);
        format!("{day_word} de {m_word} de {y_word}")
    }

    fn format_month_year(&self, month: u8, year: u64, style: YearStyle) -> String {
        let m_word = self.month_name(month).unwrap_or("");
        let y_word = self.year(year, style);
        format!("{m_word} de {y_word}")
    }

    fn format_time(&self, hour: u8, minute: u8, meridiem: Option<Meridiem>, _has_uhr_suffix: bool) -> String {
        let h_word = es_cardinal(hour as u64, CardinalContext::BeforeUnit(GrammaticalGender::Feminine));
        let mut out = if minute == 0 {
            let unit = if hour == 1 { "hora" } else { "horas" };
            format!("{h_word} {unit}")
        } else {
            format!("{h_word} y {}", es_cardinal(minute as u64, CardinalContext::Standalone))
        };
        if let Some(m) = meridiem {
            match m {
                Meridiem::Am => out.push_str(" de la mañana"),
                Meridiem::Pm => {
                    if hour < 6 || hour == 12 {
                        out.push_str(" de la tarde");
                    } else {
                        out.push_str(" de la noche");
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
                sub_singular: Some("céntimo"),
                sub_plural: Some("céntimos"),
                gender: GrammaticalGender::Masculine,
            }),
            "$" => Some(CurrencyWords {
                singular: "dólar",
                plural: "dólares",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "USD" => Some(CurrencyWords {
                singular: "dólar estadounidense",
                plural: "dólares estadounidenses",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "£" | "GBP" => Some(CurrencyWords {
                singular: "libra esterlina",
                plural: "libras esterlinas",
                sub_singular: Some("penique"),
                sub_plural: Some("peniques"),
                gender: GrammaticalGender::Feminine,
            }),
            "CHF" => Some(CurrencyWords {
                singular: "franco suizo",
                plural: "francos suizos",
                sub_singular: Some("céntimo"),
                sub_plural: Some("céntimos"),
                gender: GrammaticalGender::Masculine,
            }),
            "¥" => Some(CurrencyWords {
                singular: "yen",
                plural: "yenes",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Masculine,
            }),
            "JPY" => Some(CurrencyWords {
                singular: "yen japonés",
                plural: "yenes japoneses",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Masculine,
            }),
            "R$" | "BRL" => Some(CurrencyWords {
                singular: "real brasileño",
                plural: "reales brasileños",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "MXN" => Some(CurrencyWords {
                singular: "peso mexicano",
                plural: "pesos mexicanos",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "CAD" => Some(CurrencyWords {
                singular: "dólar canadiense",
                plural: "dólares canadienses",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "AUD" => Some(CurrencyWords {
                singular: "dólar australiano",
                plural: "dólares australianos",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            _ => None,
        }
    }

    fn units(&self) -> &'static [UnitWords] {
        ES_UNITS
    }

    fn format_fraction(&self, num: u64, den: u64) -> Option<String> {
        let n_word = es_cardinal(num, CardinalContext::BeforeUnit(GrammaticalGender::Masculine));
        let pl = num != 1;
        let den_word = match den {
            2 => if pl { "medios" } else { "medio" },
            3 => if pl { "tercios" } else { "tercio" },
            4 => if pl { "cuartos" } else { "cuarto" },
            5 => if pl { "quintos" } else { "quinto" },
            6 => if pl { "sextos" } else { "sexto" },
            8 => if pl { "octavos" } else { "octavo" },
            10 => if pl { "décimos" } else { "décimo" },
            12 => if pl { "doceavos" } else { "doceavo" },
            16 => if pl { "dieciseisavos" } else { "dieciseisavo" },
            100 => if pl { "centésimos" } else { "centésimo" },
            _ => return None,
        };
        Some(format!("{n_word} {den_word}"))
    }

    fn format_24_7(&self) -> &'static str {
        "veinticuatro siete"
    }

    fn is_year_cue_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "en" | "de" | "desde" | "hasta" | "año" | "enero" | "febrero" | "marzo"
                | "abril" | "mayo" | "junio" | "julio" | "agosto" | "septiembre" | "octubre"
                | "noviembre" | "diciembre"
        )
    }

    fn is_roman_trigger_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "capítulo" | "tomo" | "parte" | "sección" | "libro" | "acto" | "escena" | "rey"
                | "reina" | "papa" | "emperador" | "carlos" | "felipe" | "alfonso" | "juan"
                | "pablo" | "siglo" | "guerra" | "fase" | "nivel"
        )
    }

    fn is_roman_trigger_after(&self, next_word: &str) -> bool {
        matches!(next_word.to_lowercase().as_str(), "siglo")
    }

    fn is_countable_unit_after_year(&self, next_word: &str) -> bool {
        matches!(
            next_word.to_lowercase().as_str(),
            "euros" | "dólares" | "libras" | "pesos" | "personas" | "días" | "meses" | "años"
                | "veces" | "metros" | "kilómetros" | "gramos" | "kilogramos"
        )
    }

    fn abbreviations(&self) -> &'static [AbbreviationRule] {
        ES_ABBRS
    }

    fn spell_letter(&self, ch: char) -> Option<&'static str> {
        match ch.to_ascii_uppercase() {
            'A' => Some("A"),
            'B' => Some("Be"),
            'C' => Some("Ce"),
            'D' => Some("De"),
            'E' => Some("E"),
            'F' => Some("Efe"),
            'G' => Some("Ge"),
            'H' => Some("Hache"),
            'I' => Some("I"),
            'J' => Some("Jota"),
            'K' => Some("Ka"),
            'L' => Some("Ele"),
            'M' => Some("Eme"),
            'N' => Some("Ene"),
            'O' => Some("O"),
            'P' => Some("Pe"),
            'Q' => Some("Cu"),
            'R' => Some("Erre"),
            'S' => Some("Ese"),
            'T' => Some("Te"),
            'U' => Some("U"),
            'V' => Some("Uve"),
            'W' => Some("Uve doble"),
            'X' => Some("Equis"),
            'Y' => Some("I griega"),
            'Z' => Some("Zeta"),
            _ => None,
        }
    }

    fn is_known_word_not_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "DE" | "LA" | "EL" | "EN" | "CON" | "POR" | "PARA" | "SIN" | "SOBRE" | "UNA"
                | "UNO" | "LOS" | "LAS" | "DEL" | "AL" | "QUE" | "COMO" | "MAS" | "SI" | "NO"
                | "OK" | "HOLA" | "STOP" | "FIN" | "INFO" | "TEST" | "TEXT" | "CODE" | "EURO"
                | "NASA" | "NATO" | "OTAN" | "SIM" | "PIN" | "RAM" | "ROM" | "RADAR" | "LASER"
                | "UNESCO" | "UNICEF" | "RAE" | "US"
        )
    }

    fn is_curated_spell_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "USB" | "URL" | "USA" | "UE" | "EU" | "UK" | "ONU" | "IA" | "AI" | "IP" | "ID"
                | "OS" | "UI" | "UX" | "FAQ" | "CEO" | "CTO" | "CFO" | "FBI" | "CIA" | "DNI"
                | "NIF" | "IVA" | "HDMI" | "UTF" | "UUID" | "LED" | "OLED" | "GPS"
        )
    }
}

pub fn es_cardinal(n: u64, ctx: CardinalContext) -> String {
    if n == 0 {
        return "cero".to_string();
    }
    if n < 1_000_000 {
        return es_under_million(n, ctx);
    }
    let trillions = n / 1_000_000_000_000;
    let rem_after_trillions = n % 1_000_000_000_000;
    let millions = rem_after_trillions / 1_000_000;
    let rem = rem_after_trillions % 1_000_000;

    let mut parts = Vec::new();
    if trillions > 0 {
        if trillions == 1 {
            parts.push("un billón".to_string());
        } else {
            parts.push(format!(
                "{} billones",
                es_under_million(trillions, CardinalContext::BeforeUnit(GrammaticalGender::Masculine))
            ));
        }
    }
    if millions > 0 {
        if millions == 1 {
            parts.push("un millón".to_string());
        } else {
            parts.push(format!(
                "{} millones",
                es_under_million(millions, CardinalContext::BeforeUnit(GrammaticalGender::Masculine))
            ));
        }
    }
    if rem > 0 {
        parts.push(es_under_million(rem, ctx));
    }
    parts.join(" ")
}

fn es_under_million(n: u64, ctx: CardinalContext) -> String {
    if n < 1000 {
        return es_under_thousand(n, ctx);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let th_part = if th == 1 {
        "mil".to_string()
    } else {
        format!(
            "{} mil",
            es_under_thousand(th, CardinalContext::BeforeUnit(GrammaticalGender::Masculine))
        )
    };
    if rem == 0 {
        th_part
    } else {
        format!("{th_part} {}", es_under_thousand(rem, ctx))
    }
}

fn es_under_thousand(n: u64, ctx: CardinalContext) -> String {
    const HUNDREDS_M: &[&str] = &[
        "", "ciento", "doscientos", "trescientos", "cuatrocientos", "quinientos",
        "seiscientos", "setecientos", "ochocientos", "novecientos",
    ];
    const HUNDREDS_F: &[&str] = &[
        "", "ciento", "doscientas", "trescientas", "cuatrocientas", "quinientas",
        "seiscientas", "setecientas", "ochocientas", "novecientas",
    ];
    if n == 100 {
        return "cien".to_string();
    }
    if n < 100 {
        return es_under_hundred(n, ctx);
    }
    let h = (n / 100) as usize;
    let rem = n % 100;
    let h_word = if ctx == CardinalContext::BeforeUnit(GrammaticalGender::Feminine) {
        HUNDREDS_F[h]
    } else {
        HUNDREDS_M[h]
    };
    if rem == 0 {
        h_word.to_string()
    } else {
        format!("{h_word} {}", es_under_hundred(rem, ctx))
    }
}

fn es_under_hundred(n: u64, ctx: CardinalContext) -> String {
    const ONES: &[&str] = &[
        "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve",
        "diez", "once", "doce", "trece", "catorce", "quince", "dieciséis", "diecisiete",
        "dieciocho", "diecinueve", "veinte", "veintiuno", "veintidós", "veintitrés",
        "veinticuatro", "veinticinco", "veintiséis", "veintisiete", "veintiocho", "veintinueve",
    ];
    const TENS: &[&str] = &[
        "", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta",
        "noventa",
    ];
    if n == 1 {
        return match ctx {
            CardinalContext::Standalone => "uno".to_string(),
            CardinalContext::BeforeUnit(GrammaticalGender::Feminine) => "una".to_string(),
            CardinalContext::BeforeUnit(_) => "un".to_string(),
        };
    }
    if n == 21 {
        return match ctx {
            CardinalContext::Standalone => "veintiuno".to_string(),
            CardinalContext::BeforeUnit(GrammaticalGender::Feminine) => "veintiuna".to_string(),
            CardinalContext::BeforeUnit(_) => "veintiún".to_string(),
        };
    }
    if n < 30 {
        return ONES[n as usize].to_string();
    }
    let t = (n / 10) as usize;
    let u = n % 10;
    if u == 0 {
        TENS[t].to_string()
    } else if u == 1 {
        let u_word = match ctx {
            CardinalContext::Standalone => "uno",
            CardinalContext::BeforeUnit(GrammaticalGender::Feminine) => "una",
            CardinalContext::BeforeUnit(_) => "un",
        };
        format!("{} y {u_word}", TENS[t])
    } else {
        format!("{} y {}", TENS[t], ONES[u as usize])
    }
}

fn es_ordinal(n: u64, gender: GrammaticalGender) -> String {
    let fem = gender == GrammaticalGender::Feminine;
    let end = if fem { 'a' } else { 'o' };
    match n {
        1 => if fem { "primera" } else { "primero" }.to_string(),
        2 => if fem { "segunda" } else { "segundo" }.to_string(),
        3 => if fem { "tercera" } else { "tercero" }.to_string(),
        4 => if fem { "cuarta" } else { "cuarto" }.to_string(),
        5 => if fem { "quinta" } else { "quinto" }.to_string(),
        6 => if fem { "sexta" } else { "sexto" }.to_string(),
        7 => if fem { "séptima" } else { "séptimo" }.to_string(),
        8 => if fem { "octava" } else { "octavo" }.to_string(),
        9 => if fem { "novena" } else { "noveno" }.to_string(),
        10 => if fem { "décima" } else { "décimo" }.to_string(),
        11 => format!("undécim{end}"),
        12 => format!("duodécim{end}"),
        13..=19 => format!("decimo{}", es_ordinal(n - 10, gender)),
        20 => format!("vigésim{end}"),
        21..=29 => format!("vigésimo {}", es_ordinal(n - 20, gender)),
        30 => format!("trigésim{end}"),
        40 => format!("cuadragésim{end}"),
        50 => format!("quincuagésim{end}"),
        60 => format!("sexagésim{end}"),
        70 => format!("septuagésim{end}"),
        80 => format!("octogésim{end}"),
        90 => format!("nonagésim{end}"),
        100 => format!("centésim{end}"),
        _ if n < 100 => {
            let t = (n / 10) * 10;
            let u = n % 10;
            format!("{} {}", es_ordinal(t, gender), es_ordinal(u, gender))
        }
        _ => es_cardinal(n, CardinalContext::Standalone),
    }
}
