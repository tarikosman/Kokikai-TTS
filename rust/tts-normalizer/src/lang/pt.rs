use crate::config::YearStyle;
use crate::lang::{
    AbbreviationRule, CardinalContext, CurrencyWords, GrammaticalGender, LanguageNormalizer,
    Meridiem, NumberCase, NumberFormatStyle, UnitWords,
};

pub struct PortugueseNormalizer;

const PT_UNITS: &[UnitWords] = &[
    UnitWords { symbol: "km/h", singular: "quilômetro por hora", plural: "quilômetros por hora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m/s", singular: "metro por segundo", plural: "metros por segundo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mph", singular: "milha por hora", plural: "milhas por hora", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "kWh", singular: "quilowatt-hora", plural: "quilowatts-hora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mAh", singular: "miliampere-hora", plural: "miliamperes-hora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Mbps", singular: "megabits por segundo", plural: "megabits por segundo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Gbps", singular: "gigabits por segundo", plural: "gigabits por segundo", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mm²", singular: "milímetro quadrado", plural: "milímetros quadrados", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm²", singular: "centímetro quadrado", plural: "centímetros quadrados", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km²", singular: "quilômetro quadrado", plural: "quilômetros quadrados", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m²", singular: "metro quadrado", plural: "metros quadrados", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm³", singular: "centímetro cúbico", plural: "centímetros cúbicos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m³", singular: "metro cúbico", plural: "metros cúbicos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "sec", singular: "segundo", plural: "segundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "min", singular: "minuto", plural: "minutos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "GHz", singular: "gigahertz", plural: "gigahertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MHz", singular: "megahertz", plural: "megahertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kHz", singular: "quilohertz", plural: "quilohertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Hz", singular: "hertz", plural: "hertz", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mm", singular: "milímetro", plural: "milímetros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cm", singular: "centímetro", plural: "centímetros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dm", singular: "decímetro", plural: "decímetros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "km", singular: "quilômetro", plural: "quilômetros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mg", singular: "miligrama", plural: "miligramas", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kg", singular: "quilograma", plural: "quilogramas", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ml", singular: "mililitro", plural: "mililitros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "cl", singular: "centilitro", plural: "centilitros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "dl", singular: "decilitro", plural: "decilitros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ns", singular: "nanossegundo", plural: "nanossegundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "µs", singular: "microssegundo", plural: "microssegundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ms", singular: "milissegundo", plural: "milissegundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "KB", singular: "quilobyte", plural: "quilobytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kB", singular: "quilobyte", plural: "quilobytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MB", singular: "megabyte", plural: "megabytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "GB", singular: "gigabyte", plural: "gigabytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "TB", singular: "terabyte", plural: "terabytes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kW", singular: "quilowatt", plural: "quilowatts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "MW", singular: "megawatt", plural: "megawatts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "Wh", singular: "watt-hora", plural: "watts-hora", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mV", singular: "milivolt", plural: "milivolts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "kV", singular: "quilovolt", plural: "quilovolts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "mA", singular: "miliampere", plural: "miliamperes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "ha", singular: "hectare", plural: "hectares", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "m", singular: "metro", plural: "metros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "g", singular: "grama", plural: "gramas", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "t", singular: "tonelada", plural: "toneladas", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "l", singular: "litro", plural: "litros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "L", singular: "litro", plural: "litros", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "s", singular: "segundo", plural: "segundos", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "h", singular: "hora", plural: "horas", gender: GrammaticalGender::Feminine },
    UnitWords { symbol: "W", singular: "watt", plural: "watts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "V", singular: "volt", plural: "volts", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "A", singular: "ampere", plural: "amperes", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "M", singular: "milhão", plural: "milhões", gender: GrammaticalGender::Masculine },
    UnitWords { symbol: "B", singular: "bilhão", plural: "bilhões", gender: GrammaticalGender::Masculine },
];

const PT_ABBRS: &[AbbreviationRule] = &[
    AbbreviationRule { abbr: "p. ex.", expansion: "por exemplo", case_sensitive: false },
    AbbreviationRule { abbr: "p.ex.", expansion: "por exemplo", case_sensitive: false },
    AbbreviationRule { abbr: "etc.", expansion: "etcétera", case_sensitive: false },
    AbbreviationRule { abbr: "aprox.", expansion: "aproximadamente", case_sensitive: false },
    AbbreviationRule { abbr: "Profa.", expansion: "professora", case_sensitive: false },
    AbbreviationRule { abbr: "Prof.", expansion: "professor", case_sensitive: false },
    AbbreviationRule { abbr: "Srta.", expansion: "senhorita", case_sensitive: false },
    AbbreviationRule { abbr: "Sra.", expansion: "senhora", case_sensitive: false },
    AbbreviationRule { abbr: "Sr.", expansion: "senhor", case_sensitive: false },
    AbbreviationRule { abbr: "Dra.", expansion: "doutora", case_sensitive: false },
    AbbreviationRule { abbr: "Dr.", expansion: "doutor", case_sensitive: false },
    AbbreviationRule { abbr: "nº", expansion: "número", case_sensitive: false },
    AbbreviationRule { abbr: "N.º", expansion: "número", case_sensitive: false },
    AbbreviationRule { abbr: "pág.", expansion: "página", case_sensitive: false },
    AbbreviationRule { abbr: "págs.", expansion: "páginas", case_sensitive: false },
    AbbreviationRule { abbr: "tel.", expansion: "telefone", case_sensitive: false },
    AbbreviationRule { abbr: "Tel.", expansion: "telefone", case_sensitive: false },
    AbbreviationRule { abbr: "Av.", expansion: "avenida", case_sensitive: false },
    AbbreviationRule { abbr: "art.", expansion: "artigo", case_sensitive: false },
    AbbreviationRule { abbr: "cap.", expansion: "capítulo", case_sensitive: false },
    AbbreviationRule { abbr: "obs.", expansion: "observação", case_sensitive: false },
];

impl LanguageNormalizer for PortugueseNormalizer {
    fn code(&self) -> &'static str {
        "pt"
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
        "vírgula"
    }

    fn dot_word(&self) -> &'static str {
        "ponto"
    }

    fn at_word(&self) -> &'static str {
        "arroba"
    }

    fn slash_word(&self) -> &'static str {
        "barra"
    }

    fn plus_word(&self) -> &'static str {
        "mais"
    }

    fn minus_word(&self) -> &'static str {
        "menos"
    }

    fn percent_word(&self) -> &'static str {
        "por cento"
    }

    fn permille_word(&self) -> &'static str {
        "por mil"
    }

    fn range_word(&self) -> &'static str {
        "a"
    }

    fn ratio_word(&self) -> &'static str {
        "para"
    }

    fn and_word(&self) -> &'static str {
        "e"
    }

    fn version_word(&self) -> &'static str {
        "versão"
    }

    fn degree_word(&self, plural: bool) -> &'static str {
        if plural {
            "graus"
        } else {
            "grau"
        }
    }

    fn cardinal(&self, n: u64, ctx: CardinalContext) -> String {
        pt_cardinal(n, ctx)
    }

    fn ordinal(&self, n: u64, gender: GrammaticalGender, _case: NumberCase) -> String {
        pt_ordinal(n, gender)
    }

    fn year(&self, y: u64, _style: YearStyle) -> String {
        pt_cardinal(y, CardinalContext::Standalone)
    }

    fn month_name(&self, month: u8) -> Option<&'static str> {
        const MONTHS: &[&str] = &[
            "", "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto",
            "setembro", "outubro", "novembro", "dezembro",
        ];
        MONTHS.get(month as usize).copied().filter(|m| !m.is_empty())
    }

    fn parse_month_name(&self, word: &str) -> Option<u8> {
        match word.to_lowercase().as_str() {
            "janeiro" => Some(1),
            "fevereiro" => Some(2),
            "março" | "marco" => Some(3),
            "abril" => Some(4),
            "maio" => Some(5),
            "junho" => Some(6),
            "julho" => Some(7),
            "agosto" => Some(8),
            "setembro" => Some(9),
            "outubro" => Some(10),
            "novembro" => Some(11),
            "dezembro" => Some(12),
            _ => None,
        }
    }

    fn format_date(&self, day: u8, month: u8, year: u64, _prev_word: &str, style: YearStyle) -> String {
        let day_word = if day == 1 {
            "primeiro".to_string()
        } else {
            pt_cardinal(day as u64, CardinalContext::Standalone)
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
        let h_word = pt_cardinal(hour as u64, CardinalContext::BeforeUnit(GrammaticalGender::Feminine));
        let unit = if hour <= 1 { "hora" } else { "horas" };
        let mut out = if minute == 0 {
            format!("{h_word} {unit}")
        } else {
            format!("{h_word} {unit} e {}", pt_cardinal(minute as u64, CardinalContext::Standalone))
        };
        if let Some(m) = meridiem {
            match m {
                Meridiem::Am => out.push_str(" da manhã"),
                Meridiem::Pm => {
                    if hour < 6 || hour == 12 {
                        out.push_str(" da tarde");
                    } else {
                        out.push_str(" da noite");
                    }
                }
            }
        }
        out
    }

    fn currency(&self, symbol_or_code: &str) -> Option<CurrencyWords> {
        match symbol_or_code {
            "R$" => Some(CurrencyWords {
                singular: "real",
                plural: "reais",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "BRL" => Some(CurrencyWords {
                singular: "real brasileiro",
                plural: "reais brasileiros",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "€" | "EUR" => Some(CurrencyWords {
                singular: "euro",
                plural: "euros",
                sub_singular: Some("cêntimo"),
                sub_plural: Some("cêntimos"),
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
                singular: "dólar americano",
                plural: "dólares americanos",
                sub_singular: Some("centavo"),
                sub_plural: Some("centavos"),
                gender: GrammaticalGender::Masculine,
            }),
            "£" | "GBP" => Some(CurrencyWords {
                singular: "libra esterlina",
                plural: "libras esterlinas",
                sub_singular: Some("penny"),
                sub_plural: Some("pence"),
                gender: GrammaticalGender::Feminine,
            }),
            "CHF" => Some(CurrencyWords {
                singular: "franco suíço",
                plural: "francos suíços",
                sub_singular: Some("cêntimo"),
                sub_plural: Some("cêntimos"),
                gender: GrammaticalGender::Masculine,
            }),
            "¥" => Some(CurrencyWords {
                singular: "iene",
                plural: "ienes",
                sub_singular: None,
                sub_plural: None,
                gender: GrammaticalGender::Masculine,
            }),
            "JPY" => Some(CurrencyWords {
                singular: "iene japonês",
                plural: "ienes japoneses",
                sub_singular: None,
                sub_plural: None,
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
                singular: "dólar canadense",
                plural: "dólares canadenses",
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
        PT_UNITS
    }

    fn format_fraction(&self, num: u64, den: u64) -> Option<String> {
        let n_word = pt_cardinal(num, CardinalContext::BeforeUnit(GrammaticalGender::Masculine));
        let pl = num != 1;
        let den_word = match den {
            2 => if pl { "meios" } else { "meio" },
            3 => if pl { "terços" } else { "terço" },
            4 => if pl { "quartos" } else { "quarto" },
            5 => if pl { "quintos" } else { "quinto" },
            6 => if pl { "sextos" } else { "sexto" },
            8 => if pl { "oitavos" } else { "oitavo" },
            10 => if pl { "décimos" } else { "décimo" },
            12 => "doze avos",
            16 => "dezesseis avos",
            100 => if pl { "centésimos" } else { "centésimo" },
            _ => return None,
        };
        Some(format!("{n_word} {den_word}"))
    }

    fn format_24_7(&self) -> &'static str {
        "vinte e quatro por sete"
    }

    fn is_year_cue_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "em" | "de" | "desde" | "até" | "ano" | "janeiro" | "fevereiro" | "março"
                | "abril" | "maio" | "junho" | "julho" | "agosto" | "setembro" | "outubro"
                | "novembro" | "dezembro"
        )
    }

    fn is_roman_trigger_before(&self, prev_word: &str) -> bool {
        matches!(
            prev_word.to_lowercase().as_str(),
            "capítulo" | "tomo" | "parte" | "seção" | "livro" | "ato" | "cena" | "rei"
                | "rainha" | "papa" | "imperador" | "dom" | "pedro" | "joão" | "paulo"
                | "século" | "guerra" | "fase" | "nível"
        )
    }

    fn is_roman_trigger_after(&self, next_word: &str) -> bool {
        matches!(next_word.to_lowercase().as_str(), "século")
    }

    fn is_countable_unit_after_year(&self, next_word: &str) -> bool {
        matches!(
            next_word.to_lowercase().as_str(),
            "reais" | "euros" | "dólares" | "libras" | "pessoas" | "dias" | "meses" | "anos"
                | "vezes" | "metros" | "quilômetros" | "gramas" | "quilogramas"
        )
    }

    fn abbreviations(&self) -> &'static [AbbreviationRule] {
        PT_ABBRS
    }

    fn spell_letter(&self, ch: char) -> Option<&'static str> {
        match ch.to_ascii_uppercase() {
            'A' => Some("A"),
            'B' => Some("Bê"),
            'C' => Some("Cê"),
            'D' => Some("Dê"),
            'E' => Some("É"),
            'F' => Some("Éfe"),
            'G' => Some("Gê"),
            'H' => Some("Agá"),
            'I' => Some("I"),
            'J' => Some("Jota"),
            'K' => Some("Cá"),
            'L' => Some("Éle"),
            'M' => Some("Ême"),
            'N' => Some("Êne"),
            'O' => Some("Ó"),
            'P' => Some("Pê"),
            'Q' => Some("Quê"),
            'R' => Some("Érre"),
            'S' => Some("Ésse"),
            'T' => Some("Tê"),
            'U' => Some("U"),
            'V' => Some("Vê"),
            'W' => Some("Dáblio"),
            'X' => Some("Xis"),
            'Y' => Some("Ípsilon"),
            'Z' => Some("Zê"),
            _ => None,
        }
    }

    fn is_known_word_not_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "DE" | "DA" | "DO" | "DAS" | "DOS" | "EM" | "NO" | "NA" | "COM" | "POR" | "PARA"
                | "SEM" | "SOBRE" | "UMA" | "UM" | "OS" | "AS" | "QUE" | "COMO" | "MAIS"
                | "SIM" | "OK" | "OLÁ" | "STOP" | "FIM" | "INFO" | "TEST" | "TEXT" | "CODE"
                | "EURO" | "NASA" | "NATO" | "OTAN" | "PIN" | "RAM" | "ROM" | "RADAR"
                | "LASER" | "UNESCO" | "UNICEF" | "PIX" | "US"
        )
    }

    fn is_curated_spell_acronym(&self, token: &str) -> bool {
        matches!(
            token,
            "USB" | "URL" | "USA" | "UE" | "EU" | "UK" | "ONU" | "IA" | "AI" | "IP" | "ID"
                | "OS" | "UI" | "UX" | "FAQ" | "CEO" | "CTO" | "CFO" | "CPF" | "CNPJ" | "RG"
                | "CEP" | "HDMI" | "UTF" | "UUID" | "LED" | "OLED" | "GPS"
        )
    }
}

pub fn pt_cardinal(n: u64, ctx: CardinalContext) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    if n < 1_000_000 {
        return pt_under_million(n, ctx);
    }
    let scales: &[(u64, &str, &str)] = &[
        (1_000_000_000_000_000, "quatrilhão", "quatrilhões"),
        (1_000_000_000_000, "trilhão", "trilhões"),
        (1_000_000_000, "bilhão", "bilhões"),
        (1_000_000, "milhão", "milhões"),
    ];
    let mut rem = n;
    let mut parts: Vec<String> = Vec::new();
    for &(div, sg, pl) in scales {
        let q = rem / div;
        rem %= div;
        if q == 0 {
            continue;
        }
        if q == 1 {
            parts.push(format!("um {sg}"));
        } else {
            parts.push(format!(
                "{} {pl}",
                pt_under_million(q, CardinalContext::BeforeUnit(GrammaticalGender::Masculine))
            ));
        }
    }
    if rem == 0 {
        return parts.join(" ");
    }
    let head = parts.join(" ");
    let tail = pt_under_million(rem, ctx);
    if rem < 100 || rem.is_multiple_of(100) {
        format!("{head} e {tail}")
    } else {
        format!("{head} {tail}")
    }
}

fn pt_under_million(n: u64, ctx: CardinalContext) -> String {
    if n < 1000 {
        return pt_under_thousand(n, ctx);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let th_part = if th == 1 {
        "mil".to_string()
    } else {
        format!(
            "{} mil",
            pt_under_thousand(th, CardinalContext::BeforeUnit(GrammaticalGender::Masculine))
        )
    };
    if rem == 0 {
        th_part
    } else if rem < 100 || rem.is_multiple_of(100) {
        format!("{th_part} e {}", pt_under_thousand(rem, ctx))
    } else {
        format!("{th_part} {}", pt_under_thousand(rem, ctx))
    }
}

fn pt_under_thousand(n: u64, ctx: CardinalContext) -> String {
    const HUNDREDS_M: &[&str] = &[
        "", "cento", "duzentos", "trezentos", "quatrocentos", "quinhentos", "seiscentos",
        "setecentos", "oitocentos", "novecentos",
    ];
    const HUNDREDS_F: &[&str] = &[
        "", "cento", "duzentas", "trezentas", "quatrocentas", "quinhentas", "seiscentas",
        "setecentas", "oitocentas", "novecentas",
    ];
    if n == 100 {
        return "cem".to_string();
    }
    if n < 100 {
        return pt_under_hundred(n, ctx);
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
        format!("{h_word} e {}", pt_under_hundred(rem, ctx))
    }
}

fn pt_under_hundred(n: u64, ctx: CardinalContext) -> String {
    const ONES: &[&str] = &[
        "zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez",
        "onze", "doze", "treze", "catorze", "quinze", "dezesseis", "dezessete", "dezoito",
        "dezenove",
    ];
    const TENS: &[&str] = &[
        "", "", "vinte", "trinta", "quarenta", "cinquenta", "sessenta", "setenta", "oitenta",
        "noventa",
    ];
    if n == 1 {
        return if ctx == CardinalContext::BeforeUnit(GrammaticalGender::Feminine) {
            "uma".to_string()
        } else {
            "um".to_string()
        };
    }
    if n == 2 && ctx == CardinalContext::BeforeUnit(GrammaticalGender::Feminine) {
        return "duas".to_string();
    }
    if n < 20 {
        return ONES[n as usize].to_string();
    }
    let t = (n / 10) as usize;
    let u = n % 10;
    if u == 0 {
        TENS[t].to_string()
    } else {
        format!("{} e {}", TENS[t], pt_under_hundred(u, ctx))
    }
}

fn pt_ordinal(n: u64, gender: GrammaticalGender) -> String {
    let fem = gender == GrammaticalGender::Feminine;
    let end = if fem { 'a' } else { 'o' };
    match n {
        1 => format!("primeir{end}"),
        2 => format!("segund{end}"),
        3 => format!("terceir{end}"),
        4 => format!("quart{end}"),
        5 => format!("quint{end}"),
        6 => format!("sext{end}"),
        7 => format!("sétim{end}"),
        8 => format!("oitav{end}"),
        9 => format!("non{end}"),
        10 => format!("décim{end}"),
        11..=19 => format!("décimo {}", pt_ordinal(n - 10, gender)),
        20 => format!("vigésim{end}"),
        30 => format!("trigésim{end}"),
        40 => format!("quadragésim{end}"),
        50 => format!("quinquagésim{end}"),
        60 => format!("sexagésim{end}"),
        70 => format!("septuagésim{end}"),
        80 => format!("octogésim{end}"),
        90 => format!("nonagésim{end}"),
        100 => format!("centésim{end}"),
        _ if n < 100 => {
            let t = (n / 10) * 10;
            let u = n % 10;
            format!("{} {}", pt_ordinal(t, gender), pt_ordinal(u, gender))
        }
        _ => pt_cardinal(n, CardinalContext::Standalone),
    }
}
