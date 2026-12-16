use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberLang {
    De,
    En,
    Fr,
    Es,
    It,
    Pt,
}

impl NumberLang {
    pub fn from_lang_hint(hint: &str) -> Option<Self> {
        let lower = hint.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return None;
        }
        if matches!(lower.as_str(), "de" | "deu" | "ger") || lower.starts_with("german") {
            Some(Self::De)
        } else if matches!(lower.as_str(), "en" | "eng") || lower.starts_with("english") {
            Some(Self::En)
        } else if matches!(lower.as_str(), "fr" | "fra" | "fre") || lower.starts_with("french") {
            Some(Self::Fr)
        } else if matches!(lower.as_str(), "es" | "spa") || lower.starts_with("spanish") {
            Some(Self::Es)
        } else if matches!(lower.as_str(), "it" | "ita") || lower.starts_with("italian") {
            Some(Self::It)
        } else if matches!(lower.as_str(), "pt" | "por") || lower.starts_with("portuguese") {
            Some(Self::Pt)
        } else {
            None
        }
    }

    fn thousands_sep(self) -> char {
        match self {
            Self::En => ',',
            Self::De | Self::Es | Self::It | Self::Pt | Self::Fr => '.',
        }
    }

    fn decimal_sep(self) -> char {
        match self {
            Self::En => '.',
            Self::De | Self::Fr | Self::Es | Self::It | Self::Pt => ',',
        }
    }

    fn decimal_word(self) -> &'static str {
        match self {
            Self::De => "Komma",
            Self::En => "point",
            Self::Fr => "virgule",
            Self::Es => "coma",
            Self::It => "virgola",
            Self::Pt => "vírgula",
        }
    }

    fn dot_word(self) -> &'static str {
        match self {
            Self::De => "Punkt",
            Self::En => "dot",
            Self::Fr => "point",
            Self::Es | Self::It => "punto",
            Self::Pt => "ponto",
        }
    }

    fn signed_plus_word(self) -> &'static str {
        match self {
            Self::De | Self::En | Self::Fr => "plus",
            Self::Es => "más",
            Self::It => "più",
            Self::Pt => "mais",
        }
    }

    fn minus_word(self) -> &'static str {
        match self {
            Self::De | Self::En => "minus",
            Self::Fr => "moins",
            Self::Es => "menos",
            Self::It => "meno",
            Self::Pt => "menos",
        }
    }

    fn percent_word(self) -> &'static str {
        match self {
            Self::De => "Prozent",
            Self::En => "percent",
            Self::Fr => "pour cent",
            Self::Es => "por ciento",
            Self::It => "per cento",
            Self::Pt => "por cento",
        }
    }

    fn permille_word(self) -> &'static str {
        match self {
            Self::De => "Promille",
            Self::En => "per mille",
            Self::Fr => "pour mille",
            Self::Es => "por mil",
            Self::It => "per mille",
            Self::Pt => "por mil",
        }
    }

    fn degree_word(self, plural: bool) -> &'static str {
        match self {
            Self::De => "Grad",
            Self::En => {
                if plural {
                    "degrees"
                } else {
                    "degree"
                }
            }
            Self::Fr => {
                if plural {
                    "degrés"
                } else {
                    "degré"
                }
            }
            Self::Es => {
                if plural {
                    "grados"
                } else {
                    "grado"
                }
            }
            Self::It => {
                if plural {
                    "gradi"
                } else {
                    "grado"
                }
            }
            Self::Pt => {
                if plural {
                    "graus"
                } else {
                    "grau"
                }
            }
        }
    }

    fn range_word(self) -> &'static str {
        match self {
            Self::De => "bis",
            Self::En => "to",
            Self::Fr => "à",
            Self::Es | Self::It | Self::Pt => "a",
        }
    }

    fn and_word(self) -> &'static str {
        match self {
            Self::De => "und",
            Self::En => "and",
            Self::Fr => "et",
            Self::Es => "y",
            Self::It | Self::Pt => "e",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardinalContext {
    Standalone,
    BeforeMasculineUnit,
    BeforeFeminineUnit,
}

#[derive(Debug, Clone, Copy)]
struct CurrencySpec {
    symbol_or_code: &'static str,
    is_iso_code: bool,
    de_sg: &'static str,
    de_pl: &'static str,
    de_sub_sg: Option<&'static str>,
    de_sub_pl: Option<&'static str>,
    en_sg: &'static str,
    en_pl: &'static str,
    en_sub_sg: Option<&'static str>,
    en_sub_pl: Option<&'static str>,
    fr_sg: &'static str,
    fr_pl: &'static str,
    fr_sub_sg: Option<&'static str>,
    fr_sub_pl: Option<&'static str>,
    es_sg: &'static str,
    es_pl: &'static str,
    es_sub_sg: Option<&'static str>,
    es_sub_pl: Option<&'static str>,
    it_sg: &'static str,
    it_pl: &'static str,
    it_sub_sg: Option<&'static str>,
    it_sub_pl: Option<&'static str>,
    pt_sg: &'static str,
    pt_pl: &'static str,
    pt_sub_sg: Option<&'static str>,
    pt_sub_pl: Option<&'static str>,
    is_feminine_in_romance: bool,
}

impl CurrencySpec {
    fn unit_name(&self, lang: NumberLang, plural: bool) -> &'static str {
        match (lang, plural) {
            (NumberLang::De, false) => self.de_sg,
            (NumberLang::De, true) => self.de_pl,
            (NumberLang::En, false) => self.en_sg,
            (NumberLang::En, true) => self.en_pl,
            (NumberLang::Fr, false) => self.fr_sg,
            (NumberLang::Fr, true) => self.fr_pl,
            (NumberLang::Es, false) => self.es_sg,
            (NumberLang::Es, true) => self.es_pl,
            (NumberLang::It, false) => self.it_sg,
            (NumberLang::It, true) => self.it_pl,
            (NumberLang::Pt, false) => self.pt_sg,
            (NumberLang::Pt, true) => self.pt_pl,
        }
    }

    fn subunit_name(&self, lang: NumberLang, plural: bool) -> Option<&'static str> {
        match (lang, plural) {
            (NumberLang::De, false) => self.de_sub_sg,
            (NumberLang::De, true) => self.de_sub_pl,
            (NumberLang::En, false) => self.en_sub_sg,
            (NumberLang::En, true) => self.en_sub_pl,
            (NumberLang::Fr, false) => self.fr_sub_sg,
            (NumberLang::Fr, true) => self.fr_sub_pl,
            (NumberLang::Es, false) => self.es_sub_sg,
            (NumberLang::Es, true) => self.es_sub_pl,
            (NumberLang::It, false) => self.it_sub_sg,
            (NumberLang::It, true) => self.it_sub_pl,
            (NumberLang::Pt, false) => self.pt_sub_sg,
            (NumberLang::Pt, true) => self.pt_sub_pl,
        }
    }

    fn unit_context(&self, lang: NumberLang) -> CardinalContext {
        if self.is_feminine_in_romance
            && matches!(
                lang,
                NumberLang::Fr | NumberLang::Es | NumberLang::It | NumberLang::Pt
            )
        {
            CardinalContext::BeforeFeminineUnit
        } else {
            CardinalContext::BeforeMasculineUnit
        }
    }
}

const CURRENCIES: &[CurrencySpec] = &[
    CurrencySpec {
        symbol_or_code: "R$",
        is_iso_code: false,
        de_sg: "brasilianischer Real",
        de_pl: "brasilianische Reais",
        de_sub_sg: Some("Centavo"),
        de_sub_pl: Some("Centavos"),
        en_sg: "Brazilian real",
        en_pl: "Brazilian reais",
        en_sub_sg: Some("centavo"),
        en_sub_pl: Some("centavos"),
        fr_sg: "réal brésilien",
        fr_pl: "réaux brésiliens",
        fr_sub_sg: Some("centavo"),
        fr_sub_pl: Some("centavos"),
        es_sg: "real brasileño",
        es_pl: "reales brasileños",
        es_sub_sg: Some("centavo"),
        es_sub_pl: Some("centavos"),
        it_sg: "real brasiliano",
        it_pl: "real brasiliani",
        it_sub_sg: Some("centavo"),
        it_sub_pl: Some("centavos"),
        pt_sg: "real",
        pt_pl: "reais",
        pt_sub_sg: Some("centavo"),
        pt_sub_pl: Some("centavos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "$",
        is_iso_code: false,
        de_sg: "Dollar",
        de_pl: "Dollar",
        de_sub_sg: Some("Cent"),
        de_sub_pl: Some("Cent"),
        en_sg: "dollar",
        en_pl: "dollars",
        en_sub_sg: Some("cent"),
        en_sub_pl: Some("cents"),
        fr_sg: "dollar",
        fr_pl: "dollars",
        fr_sub_sg: Some("cent"),
        fr_sub_pl: Some("cents"),
        es_sg: "dólar",
        es_pl: "dólares",
        es_sub_sg: Some("centavo"),
        es_sub_pl: Some("centavos"),
        it_sg: "dollaro",
        it_pl: "dollari",
        it_sub_sg: Some("centesimo"),
        it_sub_pl: Some("centesimi"),
        pt_sg: "dólar",
        pt_pl: "dólares",
        pt_sub_sg: Some("centavo"),
        pt_sub_pl: Some("centavos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "€",
        is_iso_code: false,
        de_sg: "Euro",
        de_pl: "Euro",
        de_sub_sg: Some("Cent"),
        de_sub_pl: Some("Cent"),
        en_sg: "euro",
        en_pl: "euros",
        en_sub_sg: Some("cent"),
        en_sub_pl: Some("cents"),
        fr_sg: "euro",
        fr_pl: "euros",
        fr_sub_sg: Some("centime"),
        fr_sub_pl: Some("centimes"),
        es_sg: "euro",
        es_pl: "euros",
        es_sub_sg: Some("céntimo"),
        es_sub_pl: Some("céntimos"),
        it_sg: "euro",
        it_pl: "euro",
        it_sub_sg: Some("centesimo"),
        it_sub_pl: Some("centesimi"),
        pt_sg: "euro",
        pt_pl: "euros",
        pt_sub_sg: Some("cêntimo"),
        pt_sub_pl: Some("cêntimos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "£",
        is_iso_code: false,
        de_sg: "Pfund",
        de_pl: "Pfund",
        de_sub_sg: Some("Penny"),
        de_sub_pl: Some("Pence"),
        en_sg: "pound",
        en_pl: "pounds",
        en_sub_sg: Some("penny"),
        en_sub_pl: Some("pence"),
        fr_sg: "livre sterling",
        fr_pl: "livres sterling",
        fr_sub_sg: Some("penny"),
        fr_sub_pl: Some("pence"),
        es_sg: "libra esterlina",
        es_pl: "libras esterlinas",
        es_sub_sg: Some("penique"),
        es_sub_pl: Some("peniques"),
        it_sg: "sterlina",
        it_pl: "sterline",
        it_sub_sg: Some("penny"),
        it_sub_pl: Some("pence"),
        pt_sg: "libra esterlina",
        pt_pl: "libras esterlinas",
        pt_sub_sg: Some("penny"),
        pt_sub_pl: Some("pence"),
        is_feminine_in_romance: true,
    },
    CurrencySpec {
        symbol_or_code: "¥",
        is_iso_code: false,
        de_sg: "Yen",
        de_pl: "Yen",
        de_sub_sg: None,
        de_sub_pl: None,
        en_sg: "yen",
        en_pl: "yen",
        en_sub_sg: None,
        en_sub_pl: None,
        fr_sg: "yen",
        fr_pl: "yens",
        fr_sub_sg: None,
        fr_sub_pl: None,
        es_sg: "yen",
        es_pl: "yenes",
        es_sub_sg: None,
        es_sub_pl: None,
        it_sg: "yen",
        it_pl: "yen",
        it_sub_sg: None,
        it_sub_pl: None,
        pt_sg: "iene",
        pt_pl: "ienes",
        pt_sub_sg: None,
        pt_sub_pl: None,
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "USD",
        is_iso_code: true,
        de_sg: "US-Dollar",
        de_pl: "US-Dollar",
        de_sub_sg: Some("Cent"),
        de_sub_pl: Some("Cent"),
        en_sg: "US dollar",
        en_pl: "US dollars",
        en_sub_sg: Some("cent"),
        en_sub_pl: Some("cents"),
        fr_sg: "dollar américain",
        fr_pl: "dollars américains",
        fr_sub_sg: Some("cent"),
        fr_sub_pl: Some("cents"),
        es_sg: "dólar estadounidense",
        es_pl: "dólares estadounidenses",
        es_sub_sg: Some("centavo"),
        es_sub_pl: Some("centavos"),
        it_sg: "dollaro americano",
        it_pl: "dollari americani",
        it_sub_sg: Some("centesimo"),
        it_sub_pl: Some("centesimi"),
        pt_sg: "dólar americano",
        pt_pl: "dólares americanos",
        pt_sub_sg: Some("centavo"),
        pt_sub_pl: Some("centavos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "EUR",
        is_iso_code: true,
        de_sg: "Euro",
        de_pl: "Euro",
        de_sub_sg: Some("Cent"),
        de_sub_pl: Some("Cent"),
        en_sg: "euro",
        en_pl: "euros",
        en_sub_sg: Some("cent"),
        en_sub_pl: Some("cents"),
        fr_sg: "euro",
        fr_pl: "euros",
        fr_sub_sg: Some("centime"),
        fr_sub_pl: Some("centimes"),
        es_sg: "euro",
        es_pl: "euros",
        es_sub_sg: Some("céntimo"),
        es_sub_pl: Some("céntimos"),
        it_sg: "euro",
        it_pl: "euro",
        it_sub_sg: Some("centesimo"),
        it_sub_pl: Some("centesimi"),
        pt_sg: "euro",
        pt_pl: "euros",
        pt_sub_sg: Some("cêntimo"),
        pt_sub_pl: Some("cêntimos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "GBP",
        is_iso_code: true,
        de_sg: "britisches Pfund",
        de_pl: "britische Pfund",
        de_sub_sg: Some("Penny"),
        de_sub_pl: Some("Pence"),
        en_sg: "British pound",
        en_pl: "British pounds",
        en_sub_sg: Some("penny"),
        en_sub_pl: Some("pence"),
        fr_sg: "livre sterling",
        fr_pl: "livres sterling",
        fr_sub_sg: Some("penny"),
        fr_sub_pl: Some("pence"),
        es_sg: "libra esterlina",
        es_pl: "libras esterlinas",
        es_sub_sg: Some("penique"),
        es_sub_pl: Some("peniques"),
        it_sg: "sterlina britannica",
        it_pl: "sterline britanniche",
        it_sub_sg: Some("penny"),
        it_sub_pl: Some("pence"),
        pt_sg: "libra esterlina",
        pt_pl: "libras esterlinas",
        pt_sub_sg: Some("penny"),
        pt_sub_pl: Some("pence"),
        is_feminine_in_romance: true,
    },
    CurrencySpec {
        symbol_or_code: "CHF",
        is_iso_code: true,
        de_sg: "Schweizer Franken",
        de_pl: "Schweizer Franken",
        de_sub_sg: Some("Rappen"),
        de_sub_pl: Some("Rappen"),
        en_sg: "Swiss franc",
        en_pl: "Swiss francs",
        en_sub_sg: Some("rappen"),
        en_sub_pl: Some("rappen"),
        fr_sg: "franc suisse",
        fr_pl: "francs suisses",
        fr_sub_sg: Some("centime"),
        fr_sub_pl: Some("centimes"),
        es_sg: "franco suizo",
        es_pl: "francos suizos",
        es_sub_sg: Some("céntimo"),
        es_sub_pl: Some("céntimos"),
        it_sg: "franco svizzero",
        it_pl: "franchi svizzeri",
        it_sub_sg: Some("centesimo"),
        it_sub_pl: Some("centesimi"),
        pt_sg: "franco suíço",
        pt_pl: "francos suíços",
        pt_sub_sg: Some("cêntimo"),
        pt_sub_pl: Some("cêntimos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "MXN",
        is_iso_code: true,
        de_sg: "mexikanischer Peso",
        de_pl: "mexikanische Pesos",
        de_sub_sg: Some("Centavo"),
        de_sub_pl: Some("Centavos"),
        en_sg: "Mexican peso",
        en_pl: "Mexican pesos",
        en_sub_sg: Some("centavo"),
        en_sub_pl: Some("centavos"),
        fr_sg: "peso mexicain",
        fr_pl: "pesos mexicains",
        fr_sub_sg: Some("centavo"),
        fr_sub_pl: Some("centavos"),
        es_sg: "peso mexicano",
        es_pl: "pesos mexicanos",
        es_sub_sg: Some("centavo"),
        es_sub_pl: Some("centavos"),
        it_sg: "peso messicano",
        it_pl: "pesos messicani",
        it_sub_sg: Some("centavo"),
        it_sub_pl: Some("centavos"),
        pt_sg: "peso mexicano",
        pt_pl: "pesos mexicanos",
        pt_sub_sg: Some("centavo"),
        pt_sub_pl: Some("centavos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "JPY",
        is_iso_code: true,
        de_sg: "Yen",
        de_pl: "Yen",
        de_sub_sg: None,
        de_sub_pl: None,
        en_sg: "Japanese yen",
        en_pl: "Japanese yen",
        en_sub_sg: None,
        en_sub_pl: None,
        fr_sg: "yen japonais",
        fr_pl: "yens japonais",
        fr_sub_sg: None,
        fr_sub_pl: None,
        es_sg: "yen japonés",
        es_pl: "yenes japoneses",
        es_sub_sg: None,
        es_sub_pl: None,
        it_sg: "yen giapponese",
        it_pl: "yen giapponesi",
        it_sub_sg: None,
        it_sub_pl: None,
        pt_sg: "iene japonês",
        pt_pl: "ienes japoneses",
        pt_sub_sg: None,
        pt_sub_pl: None,
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "CAD",
        is_iso_code: true,
        de_sg: "kanadischer Dollar",
        de_pl: "kanadische Dollar",
        de_sub_sg: Some("Cent"),
        de_sub_pl: Some("Cent"),
        en_sg: "Canadian dollar",
        en_pl: "Canadian dollars",
        en_sub_sg: Some("cent"),
        en_sub_pl: Some("cents"),
        fr_sg: "dollar canadien",
        fr_pl: "dollars canadiens",
        fr_sub_sg: Some("cent"),
        fr_sub_pl: Some("cents"),
        es_sg: "dólar canadiense",
        es_pl: "dólares canadienses",
        es_sub_sg: Some("centavo"),
        es_sub_pl: Some("centavos"),
        it_sg: "dollaro canadese",
        it_pl: "dollari canadesi",
        it_sub_sg: Some("centesimo"),
        it_sub_pl: Some("centesimi"),
        pt_sg: "dólar canadense",
        pt_pl: "dólares canadenses",
        pt_sub_sg: Some("centavo"),
        pt_sub_pl: Some("centavos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "AUD",
        is_iso_code: true,
        de_sg: "australischer Dollar",
        de_pl: "australische Dollar",
        de_sub_sg: Some("Cent"),
        de_sub_pl: Some("Cent"),
        en_sg: "Australian dollar",
        en_pl: "Australian dollars",
        en_sub_sg: Some("cent"),
        en_sub_pl: Some("cents"),
        fr_sg: "dollar australien",
        fr_pl: "dollars australiens",
        fr_sub_sg: Some("cent"),
        fr_sub_pl: Some("cents"),
        es_sg: "dólar australiano",
        es_pl: "dólares australianos",
        es_sub_sg: Some("centavo"),
        es_sub_pl: Some("centavos"),
        it_sg: "dollaro australiano",
        it_pl: "dollari australiani",
        it_sub_sg: Some("centesimo"),
        it_sub_pl: Some("centesimi"),
        pt_sg: "dólar australiano",
        pt_pl: "dólares australianos",
        pt_sub_sg: Some("centavo"),
        pt_sub_pl: Some("centavos"),
        is_feminine_in_romance: false,
    },
    CurrencySpec {
        symbol_or_code: "BRL",
        is_iso_code: true,
        de_sg: "brasilianischer Real",
        de_pl: "brasilianische Reais",
        de_sub_sg: Some("Centavo"),
        de_sub_pl: Some("Centavos"),
        en_sg: "Brazilian real",
        en_pl: "Brazilian reais",
        en_sub_sg: Some("centavo"),
        en_sub_pl: Some("centavos"),
        fr_sg: "réal brésilien",
        fr_pl: "réaux brésiliens",
        fr_sub_sg: Some("centavo"),
        fr_sub_pl: Some("centavos"),
        es_sg: "real brasileño",
        es_pl: "reales brasileños",
        es_sub_sg: Some("centavo"),
        es_sub_pl: Some("centavos"),
        it_sg: "real brasiliano",
        it_pl: "real brasiliani",
        it_sub_sg: Some("centavo"),
        it_sub_pl: Some("centavos"),
        pt_sg: "real brasileiro",
        pt_pl: "reais brasileiros",
        pt_sub_sg: Some("centavo"),
        pt_sub_pl: Some("centavos"),
        is_feminine_in_romance: false,
    },
];

// ============================================================================
// Cardinal number verbalization
// ============================================================================

pub fn cardinal_to_words(n: u64, lang: NumberLang, context: CardinalContext) -> String {
    if n > 999_999_999_999_999 {
        return digits_to_words(&n.to_string(), lang);
    }
    match lang {
        NumberLang::De => de_cardinal(n, context),
        NumberLang::En => en_cardinal(n),
        NumberLang::Fr => fr_cardinal(n, context, true),
        NumberLang::Es => es_cardinal(n, context),
        NumberLang::It => it_cardinal(n, context),
        NumberLang::Pt => pt_cardinal(n, context),
    }
}

fn digits_to_words(digits: &str, lang: NumberLang) -> String {
    digits
        .chars()
        .filter(|c| c.is_ascii_digit())
        .map(|c| {
            let d = (c as u8 - b'0') as u64;
            cardinal_to_words(d, lang, CardinalContext::Standalone)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// --- German ---

fn de_cardinal(n: u64, context: CardinalContext) -> String {
    if n == 0 {
        return "null".to_string();
    }
    if n < 1_000_000 {
        return de_under_million(n, context);
    }

    let scales: &[(u64, &str, &str)] = &[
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
                de_under_million(q, CardinalContext::BeforeFeminineUnit)
            ));
        }
    }
    if rem > 0 {
        parts.push(de_under_million(rem, context));
    }
    parts.join(" ")
}

fn de_under_million(n: u64, context: CardinalContext) -> String {
    if n < 1000 {
        return de_under_thousand(n, context);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let prefix = if th == 1 {
        "ein".to_string()
    } else {
        de_under_thousand(th, CardinalContext::BeforeMasculineUnit)
    };
    if rem == 0 {
        format!("{prefix}tausend")
    } else {
        format!("{prefix}tausend{}", de_under_thousand(rem, context))
    }
}

fn de_under_thousand(n: u64, context: CardinalContext) -> String {
    if n < 100 {
        return de_under_hundred(n, context);
    }
    let h = n / 100;
    let rem = n % 100;
    let prefix = if h == 1 {
        "ein".to_string()
    } else {
        de_under_hundred(h, CardinalContext::BeforeMasculineUnit)
    };
    if rem == 0 {
        format!("{prefix}hundert")
    } else {
        format!("{prefix}hundert{}", de_under_hundred(rem, context))
    }
}

fn de_under_hundred(n: u64, context: CardinalContext) -> String {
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
        return match context {
            CardinalContext::Standalone => "eins".to_string(),
            CardinalContext::BeforeMasculineUnit => "ein".to_string(),
            CardinalContext::BeforeFeminineUnit => "eine".to_string(),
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

// --- English ---

fn en_cardinal(n: u64) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    let scales: &[(u64, &str)] = &[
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

// --- French ---

fn fr_cardinal(n: u64, context: CardinalContext, is_final: bool) -> String {
    if n == 0 {
        return "zéro".to_string();
    }
    if n < 1_000_000 {
        return fr_under_million(n, context, is_final);
    }
    let scales: &[(u64, &str, &str)] = &[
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
                fr_under_million(q, CardinalContext::BeforeMasculineUnit, true)
            ));
        }
    }
    if rem > 0 {
        parts.push(fr_under_million(rem, context, is_final));
    }
    parts.join(" ")
}

fn fr_under_million(n: u64, context: CardinalContext, is_final: bool) -> String {
    if n < 1000 {
        return fr_under_thousand(n, context, is_final);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let th_part = if th == 1 {
        "mille".to_string()
    } else {
        format!(
            "{} mille",
            fr_under_thousand(th, CardinalContext::BeforeMasculineUnit, false)
        )
    };
    if rem == 0 {
        th_part
    } else {
        format!("{th_part} {}", fr_under_thousand(rem, context, is_final))
    }
}

fn fr_under_thousand(n: u64, context: CardinalContext, is_final: bool) -> String {
    if n < 100 {
        return fr_under_hundred(n, context, is_final);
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
        format!("{h_str} {}", fr_under_hundred(rem, context, is_final))
    }
}

fn fr_under_hundred(n: u64, context: CardinalContext, is_final: bool) -> String {
    const ONES: &[&str] = &[
        "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix",
        "onze", "douze", "treize", "quatorze", "quinze", "seize", "dix-sept", "dix-huit",
        "dix-neuf",
    ];
    const TENS: &[&str] = &[
        "", "dix", "vingt", "trente", "quarante", "cinquante", "soixante", "soixante",
        "quatre-vingt", "quatre-vingt",
    ];
    let one_word = if context == CardinalContext::BeforeFeminineUnit {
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

// --- Spanish ---

fn es_cardinal(n: u64, context: CardinalContext) -> String {
    if n == 0 {
        return "cero".to_string();
    }
    if n < 1_000_000 {
        return es_under_million(n, context);
    }
    // Spanish uses long scale: 10^6 millón, 10^9 mil millones, 10^12 billón.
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
                es_under_million(trillions, CardinalContext::BeforeMasculineUnit)
            ));
        }
    }
    if millions > 0 {
        if millions == 1 {
            parts.push("un millón".to_string());
        } else {
            parts.push(format!(
                "{} millones",
                es_under_million(millions, CardinalContext::BeforeMasculineUnit)
            ));
        }
    }
    if rem > 0 {
        parts.push(es_under_million(rem, context));
    }
    parts.join(" ")
}

fn es_under_million(n: u64, context: CardinalContext) -> String {
    if n < 1000 {
        return es_under_thousand(n, context);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let th_part = if th == 1 {
        "mil".to_string()
    } else {
        format!(
            "{} mil",
            es_under_thousand(th, CardinalContext::BeforeMasculineUnit)
        )
    };
    if rem == 0 {
        th_part
    } else {
        format!("{th_part} {}", es_under_thousand(rem, context))
    }
}

fn es_under_thousand(n: u64, context: CardinalContext) -> String {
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
        return es_under_hundred(n, context);
    }
    let h = (n / 100) as usize;
    let rem = n % 100;
    let h_word = if context == CardinalContext::BeforeFeminineUnit {
        HUNDREDS_F[h]
    } else {
        HUNDREDS_M[h]
    };
    if rem == 0 {
        h_word.to_string()
    } else {
        format!("{h_word} {}", es_under_hundred(rem, context))
    }
}

fn es_under_hundred(n: u64, context: CardinalContext) -> String {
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
        return match context {
            CardinalContext::Standalone => "uno".to_string(),
            CardinalContext::BeforeMasculineUnit => "un".to_string(),
            CardinalContext::BeforeFeminineUnit => "una".to_string(),
        };
    }
    if n == 21 {
        return match context {
            CardinalContext::Standalone => "veintiuno".to_string(),
            CardinalContext::BeforeMasculineUnit => "veintiún".to_string(),
            CardinalContext::BeforeFeminineUnit => "veintiuna".to_string(),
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
        let u_word = match context {
            CardinalContext::Standalone => "uno",
            CardinalContext::BeforeMasculineUnit => "un",
            CardinalContext::BeforeFeminineUnit => "una",
        };
        format!("{} y {u_word}", TENS[t])
    } else {
        format!("{} y {}", TENS[t], ONES[u as usize])
    }
}

// --- Italian ---

fn it_cardinal(n: u64, context: CardinalContext) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    if n < 1_000_000 {
        return it_under_million(n, context);
    }
    let scales: &[(u64, &str, &str)] = &[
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
                it_under_million(q, CardinalContext::BeforeMasculineUnit)
            ));
        }
    }
    if rem > 0 {
        parts.push(it_under_million(rem, context));
    }
    parts.join(" ")
}

fn it_under_million(n: u64, context: CardinalContext) -> String {
    if n < 1000 {
        return it_under_thousand(n, context);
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
        format!("{prefix}{}", it_under_thousand(rem, context))
    }
}

fn it_under_thousand(n: u64, context: CardinalContext) -> String {
    if n < 100 {
        return it_under_hundred(n, context);
    }
    let h = n / 100;
    let rem = n % 100;
    let prefix = if h == 1 {
        "cento".to_string()
    } else {
        format!("{}cento", it_under_hundred(h, CardinalContext::Standalone))
    };
    if rem == 0 {
        prefix
    } else {
        format!("{prefix}{}", it_under_hundred(rem, context))
    }
}

fn it_under_hundred(n: u64, context: CardinalContext) -> String {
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
        return match context {
            CardinalContext::Standalone => "uno".to_string(),
            CardinalContext::BeforeMasculineUnit => "un".to_string(),
            CardinalContext::BeforeFeminineUnit => "una".to_string(),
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
                match context {
                    CardinalContext::BeforeFeminineUnit => "una",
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

// --- Portuguese (pt-BR) ---

fn pt_cardinal(n: u64, context: CardinalContext) -> String {
    if n == 0 {
        return "zero".to_string();
    }
    if n < 1_000_000 {
        return pt_under_million(n, context);
    }
    let scales: &[(u64, &str, &str)] = &[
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
                pt_under_million(q, CardinalContext::BeforeMasculineUnit)
            ));
        }
    }
    if rem == 0 {
        return parts.join(" ");
    }
    let head = parts.join(" ");
    let tail = pt_under_million(rem, context);
    if rem < 100 || rem.is_multiple_of(100) {
        format!("{head} e {tail}")
    } else {
        format!("{head} {tail}")
    }
}

fn pt_under_million(n: u64, context: CardinalContext) -> String {
    if n < 1000 {
        return pt_under_thousand(n, context);
    }
    let th = n / 1000;
    let rem = n % 1000;
    let th_part = if th == 1 {
        "mil".to_string()
    } else {
        format!(
            "{} mil",
            pt_under_thousand(th, CardinalContext::BeforeMasculineUnit)
        )
    };
    if rem == 0 {
        th_part
    } else if rem < 100 || rem.is_multiple_of(100) {
        format!("{th_part} e {}", pt_under_thousand(rem, context))
    } else {
        format!("{th_part} {}", pt_under_thousand(rem, context))
    }
}

fn pt_under_thousand(n: u64, context: CardinalContext) -> String {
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
        return pt_under_hundred(n, context);
    }
    let h = (n / 100) as usize;
    let rem = n % 100;
    let h_word = if context == CardinalContext::BeforeFeminineUnit {
        HUNDREDS_F[h]
    } else {
        HUNDREDS_M[h]
    };
    if rem == 0 {
        h_word.to_string()
    } else {
        format!("{h_word} e {}", pt_under_hundred(rem, context))
    }
}

fn pt_under_hundred(n: u64, context: CardinalContext) -> String {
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
        return if context == CardinalContext::BeforeFeminineUnit {
            "uma".to_string()
        } else {
            "um".to_string()
        };
    }
    if n == 2 && context == CardinalContext::BeforeFeminineUnit {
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
        format!("{} e {}", TENS[t], pt_under_hundred(u, context))
    }
}

// ============================================================================
// Parsed numeric literal
// ============================================================================

#[derive(Debug, Clone)]
struct ParsedNumber {
    int_str: String,
    frac_str: Option<String>,
    end_idx: usize,
}

impl ParsedNumber {
    fn is_zero_leading_multi(&self) -> bool {
        self.int_str.len() > 1 && self.int_str.starts_with('0')
    }

    fn as_u64(&self) -> Option<u64> {
        if self.int_str.len() > 15 {
            return None;
        }
        self.int_str.parse::<u64>().ok()
    }

    fn is_one(&self) -> bool {
        self.frac_str.is_none() && self.as_u64() == Some(1)
    }

    fn is_plural(&self) -> bool {
        !self.is_one()
    }
}

/// Strictly parses a localized number starting at `chars[start]` (which must be an ASCII digit).
/// Returns `None` if the number has malformed grouping (e.g. a date like `12.11.2026` or IP `192.168.0.1`
/// or version `1.2.3` will NOT be consumed as a grouped thousands number).
fn parse_number_at(chars: &[char], start: usize, lang: NumberLang) -> Option<ParsedNumber> {
    if start >= chars.len() || !chars[start].is_ascii_digit() {
        return None;
    }

    // Read raw contiguous token of digits and potential numeric separators (`.` `,` `'` NBSP/NNBSP)
    // and optional single space thousands grouping for French.
    let mut idx = start;
    let mut digits_only = String::new();
    while idx < chars.len() && chars[idx].is_ascii_digit() {
        digits_only.push(chars[idx]);
        idx += 1;
    }

    let thousands_sep = lang.thousands_sep();
    let decimal_sep = lang.decimal_sep();

    // 1. Check Swiss apostrophe thousands (`1'234` or `1'234.56` or `1'234,56`)
    if idx < chars.len() && chars[idx] == '\'' {
        if let Some(parsed) = try_parse_grouped(chars, start, &['\''], &[decimal_sep, '.']) {
            return Some(parsed);
        }
    }

    // 2. Check French NBSP / NNBSP / space thousands (`64 441` or `64\u{00A0}441`)
    if lang == NumberLang::Fr
        && idx < chars.len()
        && matches!(chars[idx], '\u{00A0}' | '\u{202F}' | ' ')
    {
        if let Some(parsed) =
            try_parse_grouped(chars, start, &['\u{00A0}', '\u{202F}', ' '], &[','])
        {
            return Some(parsed);
        }
    }

    // 3. Check locale thousands separator (`.` for DE/ES/IT/PT/FR, `,` for EN)
    // Only valid if first group has 1..=3 digits and every subsequent group has exactly 3 digits
    // and is NOT immediately followed by another `.`/`,` digit (which would be a date/version/IP).
    if idx < chars.len() && chars[idx] == thousands_sep {
        if let Some(parsed) = try_parse_grouped(chars, start, &[thousands_sep], &[decimal_sep]) {
            // Make sure we didn't stop right before another separator + digit (e.g. `12.11.2026` wouldn't
            // match 3-digit groups anyway, `1.234.56` wouldn't match because last group is 2 digits).
            return Some(parsed);
        }
    }

    // 4. Check locale decimal separator (`2,6`, `16.50`, `2,000`)
    if idx < chars.len() && chars[idx] == decimal_sep {
        let mut frac = String::new();
        let mut f_idx = idx + 1;
        while f_idx < chars.len() && chars[f_idx].is_ascii_digit() {
            frac.push(chars[f_idx]);
            f_idx += 1;
        }
        if !frac.is_empty() {
            // Reject if immediately followed by `.` or `,` + digit (e.g. version `1,2,3` or `1.2.3`)
            if !(f_idx + 1 < chars.len()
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
    }

    // 5. Fallback for foreign single dot decimal in comma-decimal languages (e.g. `3.14` in German)
    // Only when there is a single `.` and fractional part length != 3 (so `64.441` is handled by step 3, not here,
    // and `12.11.2026` or `1.2.3` has another dot so it's excluded).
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

    // 6. Plain integer (do not consume a trailing `.` or `,`—that's sentence/clause punctuation,
    // and if another `.digit` follows like `1.2.3` we shouldn't consume partial number unless handled by version scanner).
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

    // If immediately followed by another `.`/`,` + digit that is NOT our decimal separator, reject
    // (for example `1.234.56` or `1.234.5678` where group failed).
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

// ============================================================================
// Magnitude words, ordinals, dates, times, versions
// ============================================================================

fn parse_magnitude_word(chars: &[char], idx: usize, lang: NumberLang) -> Option<(String, usize)> {
    let mut i = idx;
    while i < chars.len() && matches!(chars[i], ' ' | '\u{00A0}' | '\u{202F}') {
        i += 1;
    }
    if i == idx || i >= chars.len() || !chars[i].is_alphabetic() {
        return None;
    }
    let word_start = i;
    while i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '.') {
        if chars[i] == '.' {
            i += 1;
            break;
        }
        i += 1;
    }
    let raw_word: String = chars[word_start..i].iter().collect();
    let lower = raw_word.to_ascii_lowercase();

    let normalized = match lang {
        NumberLang::De => match lower.as_str() {
            "tausend" | "mio." | "mio" => {
                if lower.starts_with("mio") {
                    Some(("Millionen".to_string(), i))
                } else {
                    Some((raw_word, i))
                }
            }
            "mrd." | "mrd" => Some(("Milliarden".to_string(), i)),
            "million" | "millionen" | "milliarde" | "milliarden" | "billion" | "billionen" => {
                let end = if lower.ends_with('.') { i - 1 } else { i };
                let clean: String = chars[word_start..end].iter().collect();
                Some((clean, end))
            }
            _ => None,
        },
        NumberLang::En => match lower.trim_end_matches('.') {
            "thousand" | "million" | "billion" | "trillion" => {
                let clean_end = if raw_word.ends_with('.') { i - 1 } else { i };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        NumberLang::Fr => match lower.trim_end_matches('.') {
            "mille" | "million" | "millions" | "milliard" | "milliards" | "billion" | "billions" => {
                let clean_end = if raw_word.ends_with('.') { i - 1 } else { i };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        NumberLang::Es => match lower.trim_end_matches('.') {
            "mil" | "millón" | "millones" | "billón" | "billones" => {
                let clean_end = if raw_word.ends_with('.') { i - 1 } else { i };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        NumberLang::It => match lower.trim_end_matches('.') {
            "mila" | "milione" | "milioni" | "miliardo" | "miliardi" | "bilione" | "bilioni" => {
                let clean_end = if raw_word.ends_with('.') { i - 1 } else { i };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
        NumberLang::Pt => match lower.trim_end_matches('.') {
            "mil" | "milhão" | "milhões" | "bilhão" | "bilhões" | "trilhão" | "trilhões" => {
                let clean_end = if raw_word.ends_with('.') { i - 1 } else { i };
                Some((chars[word_start..clean_end].iter().collect(), clean_end))
            }
            _ => None,
        },
    };
    normalized
}

fn match_currency_at(chars: &[char], idx: usize, require_word_boundary_left: bool) -> Option<(&'static CurrencySpec, usize)> {
    for spec in CURRENCIES {
        let code_chars: Vec<char> = spec.symbol_or_code.chars().collect();
        if idx + code_chars.len() > chars.len() {
            continue;
        }
        if chars[idx..idx + code_chars.len()] != code_chars[..] {
            continue;
        }
        if spec.is_iso_code {
            // Must be uppercase exact match and word-bounded on both sides
            if require_word_boundary_left && idx > 0 && chars[idx - 1].is_alphanumeric() {
                continue;
            }
            let after = idx + code_chars.len();
            if after < chars.len() && chars[after].is_alphanumeric() {
                continue;
            }
        }
        return Some((spec, idx + code_chars.len()));
    }
    None
}

fn verbalize_parsed_number(
    num: &ParsedNumber,
    lang: NumberLang,
    context: CardinalContext,
) -> String {
    let int_spoken = if num.is_zero_leading_multi() {
        digits_to_words(&num.int_str, lang)
    } else if let Some(val) = num.as_u64() {
        let int_ctx = if num.frac_str.is_some() {
            // In "1,5 Euro" / "1,5 Mio", `1` before "Komma" is `eins`/`uno`/`um`, or in DE "eins Komma fünf"?
            // In German "1,5" is "eins Komma fünf"; in English "one point five"; FR "un virgule cinq"; ES "uno coma cinco"; IT "uno virgola cinque"; PT "um vírgula cinco".
            CardinalContext::Standalone
        } else {
            context
        };
        cardinal_to_words(val, lang, int_ctx)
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

fn verbalize_currency_amount(
    sign: Option<char>,
    num: &ParsedNumber,
    spec: &CurrencySpec,
    magnitude: Option<&str>,
    lang: NumberLang,
) -> String {
    let mut parts = Vec::new();
    if let Some(s) = sign {
        parts.push(match s {
            '+' => lang.signed_plus_word().to_string(),
            '-' => lang.minus_word().to_string(),
            _ => String::new(),
        });
    }

    if let Some(mag) = magnitude {
        let num_word = verbalize_parsed_number(num, lang, CardinalContext::BeforeMasculineUnit);
        parts.push(num_word);
        parts.push(mag.to_string());
        parts.push(spec.unit_name(lang, true).to_string());
        return parts.join(" ");
    }

    // Two-decimal currency amount like `$19.99` or `€19,99` with subunit support
    if let (Some(frac), Some(int_val)) = (&num.frac_str, num.as_u64()) {
        if frac.len() == 2 && int_val > 0 && !num.is_zero_leading_multi() {
            if let Ok(cents) = frac.parse::<u64>() {
                if let (Some(sub_sg), Some(sub_pl)) = (
                    spec.subunit_name(lang, false),
                    spec.subunit_name(lang, true),
                ) {
                    let main_word = cardinal_to_words(int_val, lang, spec.unit_context(lang));
                    let main_unit = spec.unit_name(lang, int_val != 1);
                    if cents == 0 {
                        parts.push(format!("{main_word} {main_unit}"));
                        return parts.join(" ");
                    }
                    let cents_word =
                        cardinal_to_words(cents, lang, CardinalContext::BeforeMasculineUnit);
                    let sub_unit = if cents == 1 { sub_sg } else { sub_pl };
                    match lang {
                        NumberLang::De => {
                            // Natural German price: "neunzehn Euro neunundneunzig"
                            parts.push(format!("{main_word} {main_unit} {cents_word}"));
                        }
                        NumberLang::En => {
                            parts.push(format!(
                                "{main_word} {main_unit} and {cents_word} {sub_unit}"
                            ));
                        }
                        NumberLang::Fr => {
                            parts.push(format!("{main_word} {main_unit} {cents_word}"));
                        }
                        NumberLang::Es | NumberLang::It | NumberLang::Pt => {
                            let conj = lang.and_word();
                            parts.push(format!(
                                "{main_word} {main_unit} {conj} {cents_word} {sub_unit}"
                            ));
                        }
                    }
                    return parts.join(" ");
                }
            }
        }
    }

    let unit_ctx = if num.frac_str.is_some() {
        CardinalContext::Standalone
    } else {
        spec.unit_context(lang)
    };
    let num_word = verbalize_parsed_number(num, lang, unit_ctx);
    let plural = num.is_plural();
    parts.push(num_word);
    parts.push(spec.unit_name(lang, plural).to_string());
    parts.join(" ")
}

// ============================================================================
// Dates, Times, Versions/IPs, EN Ordinals
// ============================================================================

fn try_parse_date(chars: &[char], idx: usize, lang: NumberLang, prev_output: &str) -> Option<(String, usize)> {
    if lang == NumberLang::En {
        return None;
    }
    if idx > 0 && (chars[idx - 1].is_ascii_digit() || chars[idx - 1] == '.') {
        return None;
    }
    // Match D.M.YYYY or DD.MM.YYYY
    let (d, next1) = parse_1_or_2_digits(chars, idx)?;
    if next1 >= chars.len() || chars[next1] != '.' {
        return None;
    }
    let (m, next2) = parse_1_or_2_digits(chars, next1 + 1)?;
    if next2 >= chars.len() || chars[next2] != '.' {
        return None;
    }
    if next2 + 4 >= chars.len() {
        return None;
    }
    let y_slice = &chars[next2 + 1..next2 + 5];
    if !y_slice.iter().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let end = next2 + 5;
    if end < chars.len() && (chars[end].is_ascii_digit() || (chars[end] == '.' && end + 1 < chars.len() && chars[end + 1].is_ascii_digit())) {
        return None;
    }
    let year: u64 = y_slice.iter().collect::<String>().parse().ok()?;
    if !(1..=31).contains(&d) || !(1..=12).contains(&m) || !(1000..=2999).contains(&year) {
        return None;
    }

    let spoken = match lang {
        NumberLang::De => {
            let dative = is_german_dative_preposition(prev_output);
            let day_word = de_ordinal(d, dative);
            let month = de_month(m as usize);
            let year_word = de_cardinal(year, CardinalContext::Standalone);
            format!("{day_word} {month} {year_word}")
        }
        NumberLang::Fr => {
            let day_word = if d == 1 {
                "premier".to_string()
            } else {
                fr_cardinal(d, CardinalContext::Standalone, true)
            };
            let month = fr_month(m as usize);
            let year_word = fr_cardinal(year, CardinalContext::Standalone, true);
            format!("{day_word} {month} {year_word}")
        }
        NumberLang::Es => {
            let day_word = es_cardinal(d, CardinalContext::Standalone);
            let month = es_month(m as usize);
            let year_word = es_cardinal(year, CardinalContext::Standalone);
            format!("{day_word} de {month} de {year_word}")
        }
        NumberLang::It => {
            let day_word = if d == 1 {
                "primo".to_string()
            } else {
                it_cardinal(d, CardinalContext::Standalone)
            };
            let month = it_month(m as usize);
            let year_word = it_cardinal(year, CardinalContext::Standalone);
            format!("{day_word} {month} {year_word}")
        }
        NumberLang::Pt => {
            let day_word = if d == 1 {
                "primeiro".to_string()
            } else {
                pt_cardinal(d, CardinalContext::Standalone)
            };
            let month = pt_month(m as usize);
            let year_word = pt_cardinal(year, CardinalContext::Standalone);
            format!("{day_word} de {month} de {year_word}")
        }
        NumberLang::En => unreachable!(),
    };
    Some((spoken, end))
}

fn parse_1_or_2_digits(chars: &[char], start: usize) -> Option<(u64, usize)> {
    let mut idx = start;
    let mut buf = String::new();
    while idx < chars.len() && chars[idx].is_ascii_digit() && buf.len() < 3 {
        buf.push(chars[idx]);
        idx += 1;
    }
    if buf.is_empty() || buf.len() > 2 {
        return None;
    }
    Some((buf.parse().ok()?, idx))
}

fn is_german_dative_preposition(prev_output: &str) -> bool {
    let last_word = prev_output
        .split_whitespace()
        .last()
        .unwrap_or("")
        .trim_matches(|c: char| !c.is_alphabetic())
        .to_ascii_lowercase();
    matches!(
        last_word.as_str(),
        "am" | "zum" | "vom" | "seit" | "ab" | "bis" | "dem" | "den" | "im"
    )
}

fn de_ordinal(day: u64, dative: bool) -> String {
    let stem = match day {
        1 => "erst".to_string(),
        2 => "zweit".to_string(),
        3 => "dritt".to_string(),
        4 => "viert".to_string(),
        5 => "fünft".to_string(),
        6 => "sechst".to_string(),
        7 => "siebt".to_string(),
        8 => "acht".to_string(),
        9 => "neunt".to_string(),
        10..=19 => format!("{}t", de_cardinal(day, CardinalContext::Standalone)),
        20..=31 => format!("{}st", de_cardinal(day, CardinalContext::Standalone)),
        _ => de_cardinal(day, CardinalContext::Standalone),
    };
    if dative {
        format!("{stem}en")
    } else {
        format!("{stem}er")
    }
}

fn de_month(m: usize) -> &'static str {
    const M: &[&str] = &[
        "", "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September",
        "Oktober", "November", "Dezember",
    ];
    M.get(m).copied().unwrap_or("")
}

fn fr_month(m: usize) -> &'static str {
    const M: &[&str] = &[
        "", "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août",
        "septembre", "octobre", "novembre", "décembre",
    ];
    M.get(m).copied().unwrap_or("")
}

fn es_month(m: usize) -> &'static str {
    const M: &[&str] = &[
        "", "enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto",
        "septiembre", "octubre", "noviembre", "diciembre",
    ];
    M.get(m).copied().unwrap_or("")
}

fn it_month(m: usize) -> &'static str {
    const M: &[&str] = &[
        "", "gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto",
        "settembre", "ottobre", "novembre", "dicembre",
    ];
    M.get(m).copied().unwrap_or("")
}

fn pt_month(m: usize) -> &'static str {
    const M: &[&str] = &[
        "", "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto",
        "setembro", "outubro", "novembro", "dezembro",
    ];
    M.get(m).copied().unwrap_or("")
}

fn try_parse_time(chars: &[char], idx: usize, lang: NumberLang) -> Option<(String, usize)> {
    if idx > 0 && (chars[idx - 1].is_ascii_digit() || chars[idx - 1] == ':') {
        return None;
    }
    let (h, colon_idx) = parse_1_or_2_digits(chars, idx)?;
    if colon_idx >= chars.len() || chars[colon_idx] != ':' {
        return None;
    }
    if colon_idx + 2 >= chars.len() {
        return None;
    }
    let m0 = chars[colon_idx + 1];
    let m1 = chars[colon_idx + 2];
    if !m0.is_ascii_digit() || !m1.is_ascii_digit() {
        return None;
    }
    let end = colon_idx + 3;
    if end < chars.len() && (chars[end].is_ascii_digit() || chars[end] == ':') {
        return None;
    }
    let m: u64 = ((m0 as u8 - b'0') * 10 + (m1 as u8 - b'0')) as u64;
    if h > 23 || m > 59 {
        return None;
    }

    let spoken = match lang {
        NumberLang::De => {
            let h_w = de_cardinal(h, CardinalContext::BeforeMasculineUnit);
            if m == 0 {
                format!("{h_w} Uhr")
            } else {
                format!("{h_w} Uhr {}", de_cardinal(m, CardinalContext::Standalone))
            }
        }
        NumberLang::En => {
            let h_w = en_cardinal(h);
            if m == 0 {
                if h == 0 {
                    "zero hundred".to_string()
                } else if h <= 12 {
                    format!("{h_w} o'clock")
                } else {
                    format!("{h_w} hundred")
                }
            } else if m < 10 {
                format!("{h_w} oh {}", en_cardinal(m))
            } else {
                format!("{h_w} {}", en_cardinal(m))
            }
        }
        NumberLang::Fr => {
            let h_w = fr_cardinal(h, CardinalContext::BeforeFeminineUnit, true);
            let unit = if h <= 1 { "heure" } else { "heures" };
            if m == 0 {
                format!("{h_w} {unit}")
            } else {
                format!("{h_w} {unit} {}", fr_cardinal(m, CardinalContext::Standalone, true))
            }
        }
        NumberLang::Es => {
            let h_w = es_cardinal(h, CardinalContext::BeforeFeminineUnit);
            if m == 0 {
                let unit = if h == 1 { "hora" } else { "horas" };
                format!("{h_w} {unit}")
            } else {
                format!("{h_w} y {}", es_cardinal(m, CardinalContext::Standalone))
            }
        }
        NumberLang::It => {
            let h_w = it_cardinal(h, CardinalContext::BeforeFeminineUnit);
            if m == 0 {
                h_w
            } else {
                format!("{h_w} e {}", it_cardinal(m, CardinalContext::Standalone))
            }
        }
        NumberLang::Pt => {
            let h_w = pt_cardinal(h, CardinalContext::BeforeFeminineUnit);
            let unit = if h <= 1 { "hora" } else { "horas" };
            if m == 0 {
                format!("{h_w} {unit}")
            } else {
                format!("{h_w} {unit} e {}", pt_cardinal(m, CardinalContext::Standalone))
            }
        }
    };
    Some((spoken, end))
}

fn try_parse_version_or_ip(chars: &[char], idx: usize, lang: NumberLang) -> Option<(String, usize)> {
    if idx > 0 && chars[idx - 1] == '.' {
        return None;
    }
    let mut segments: Vec<String> = Vec::new();
    let mut i = idx;
    loop {
        let seg_start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        if i == seg_start {
            return None;
        }
        segments.push(chars[seg_start..i].iter().collect());
        if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
            i += 1;
        } else {
            break;
        }
    }
    if segments.len() < 3 {
        return None;
    }
    // In `.`-thousands languages, if all groups after first are strictly 3 digits, it's a large number, not a version/IP!
    if lang.thousands_sep() == '.'
        && segments[0].len() <= 3
        && segments[1..].iter().all(|s| s.len() == 3)
    {
        return None;
    }

    let dot = lang.dot_word();
    let spoken_segs: Vec<String> = segments
        .iter()
        .map(|s| {
            if s.len() > 1 && s.starts_with('0') {
                digits_to_words(s, lang)
            } else if let Ok(v) = s.parse::<u64>() {
                cardinal_to_words(v, lang, CardinalContext::Standalone)
            } else {
                digits_to_words(s, lang)
            }
        })
        .collect();
    Some((spoken_segs.join(&format!(" {dot} ")), i))
}

fn try_en_ordinal(chars: &[char], idx: usize, num: &ParsedNumber) -> Option<(String, usize)> {
    if num.frac_str.is_some() || num.is_zero_leading_multi() || idx + 2 > chars.len() {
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
    let val = num.as_u64()?;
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
    Some((en_ordinal(val), idx + 2))
}

fn en_ordinal(n: u64) -> String {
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

// ============================================================================
// Main Pocket TTS scanner
// ============================================================================

fn is_url_or_email_start(chars: &[char], idx: usize) -> Option<usize> {
    // Only check at token starts (start of string or preceded by whitespace / opening punct)
    if idx > 0
        && !chars[idx - 1].is_whitespace()
        && !matches!(chars[idx - 1], '(' | '[' | '"' | '\'' | '<')
    {
        return None;
    }
    let mut end = idx;
    while end < chars.len() && !chars[end].is_whitespace() {
        end += 1;
    }
    let token: String = chars[idx..end].iter().collect();
    let lower = token.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("www.")
        || (token.contains('@') && token.contains('.'))
    {
        Some(end)
    } else {
        None
    }
}

fn push_spaced(out: &mut String, text: &str, chars: &[char], next_idx: usize) {
    if let Some(last) = out.chars().last() {
        if last.is_alphanumeric() {
            out.push(' ');
        }
    }
    out.push_str(text);
    if next_idx < chars.len() && chars[next_idx].is_alphanumeric() {
        out.push(' ');
    }
}

fn skip_inline_spaces(chars: &[char], mut idx: usize) -> usize {
    while idx < chars.len() && matches!(chars[idx], ' ' | '\u{00A0}' | '\u{202F}') {
        idx += 1;
    }
    idx
}

fn parse_unit_suffix_after_number(
    chars: &[char],
    num_end: usize,
    num: &ParsedNumber,
    lang: NumberLang,
) -> Option<(String, usize, CardinalContext)> {
    let after_ws = skip_inline_spaces(chars, num_end);
    if after_ws >= chars.len() {
        return None;
    }
    // `%` and `‰`
    if chars[after_ws] == '%' {
        return Some((
            lang.percent_word().to_string(),
            after_ws + 1,
            CardinalContext::BeforeMasculineUnit,
        ));
    }
    if chars[after_ws] == '‰' {
        return Some((
            lang.permille_word().to_string(),
            after_ws + 1,
            CardinalContext::BeforeMasculineUnit,
        ));
    }
    // Temperature / degree (`°C`, `°F`, `°`)
    if chars[after_ws] == '°' {
        let plural = num.is_plural();
        let deg = lang.degree_word(plural);
        if after_ws + 1 < chars.len() && matches!(chars[after_ws + 1], 'C' | 'F') {
            let after_unit = after_ws + 2;
            if after_unit >= chars.len() || !chars[after_unit].is_alphanumeric() {
                let scale = if chars[after_ws + 1] == 'C' {
                    "Celsius"
                } else {
                    "Fahrenheit"
                };
                return Some((
                    format!("{deg} {scale}"),
                    after_unit,
                    CardinalContext::BeforeMasculineUnit,
                ));
            }
        }
        return Some((
            deg.to_string(),
            after_ws + 1,
            CardinalContext::BeforeMasculineUnit,
        ));
    }
    None
}

pub fn verbalize_numbers_and_units(input: &str, lang: NumberLang) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len() * 2);
    let mut i = 0;

    while i < chars.len() {
        // 1. Preserve URLs and emails verbatim
        if let Some(url_end) = is_url_or_email_start(&chars, i) {
            for &c in &chars[i..url_end] {
                out.push(c);
            }
            i = url_end;
            continue;
        }

        // 2. Standalone `&` surrounded by whitespace
        if chars[i] == '&'
            && (i == 0 || chars[i - 1].is_whitespace())
            && (i + 1 >= chars.len() || chars[i + 1].is_whitespace())
        {
            out.push_str(lang.and_word());
            i += 1;
            continue;
        }

        // Check if optional sign `+`/`-` can attach here (only when NOT preceded by alphanumeric/dot/comma)
        let can_take_sign = i == 0
            || (!chars[i - 1].is_alphanumeric() && !matches!(chars[i - 1], '.' | ','));

        // 3. Signed/unsigned prefix currency + number (e.g. `-$16,500`, `$16,500`, `MXN 16,500`, `R$ 1.250,50`)
        if can_take_sign {
            let is_minus_char = matches!(
                chars[i],
                '-' | '\u{2212}' | '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{FE63}' | '\u{FF0D}'
            ) || (chars[i] == '\u{2013}'
                && i + 1 < chars.len()
                && !chars[i + 1].is_whitespace());
            let (sign_opt, cur_start) = if chars[i] == '+' {
                (Some('+'), i + 1)
            } else if is_minus_char {
                (Some('-'), i + 1)
            } else {
                (None, i)
            };
            let cur_pos = skip_inline_spaces(&chars, cur_start);
            if let Some((spec, after_cur)) = match_currency_at(&chars, cur_pos, sign_opt.is_none()) {
                let num_start = skip_inline_spaces(&chars, after_cur);
                if num_start < chars.len() && chars[num_start].is_ascii_digit() {
                    if let Some(num) = parse_number_at(&chars, num_start, lang) {
                        let (mag_word, final_end) =
                            match parse_magnitude_word(&chars, num.end_idx, lang) {
                                Some((w, e)) => (Some(w), e),
                                None => (None, num.end_idx),
                            };
                        let spoken = verbalize_currency_amount(
                            sign_opt,
                            &num,
                            spec,
                            mag_word.as_deref(),
                            lang,
                        );
                        push_spaced(&mut out, &spoken, &chars, final_end);
                        i = final_end;
                        continue;
                    }
                }
            }
        }

        // 4. Signed prefix before a digit (`+2,6 %`, `-10 °C`, `−93 %`, `–5`)
        let is_minus_prefix = matches!(
            chars[i],
            '-' | '\u{2212}' | '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{FE63}' | '\u{FF0D}' | '\u{2013}'
        );
        if can_take_sign && (chars[i] == '+' || is_minus_prefix) {
            let after_sign = skip_inline_spaces(&chars, i + 1);
            // Allow `+2,6` / `− 93`, and tight `-2,6` / `–93`
            let tight_or_plus_or_math_minus =
                chars[i] == '+' || chars[i] == '\u{2212}' || after_sign == i + 1;
            if tight_or_plus_or_math_minus
                && after_sign < chars.len()
                && chars[after_sign].is_ascii_digit()
            {
                if let Some(num) = parse_number_at(&chars, after_sign, lang) {
                    let norm_sign = if chars[i] == '+' { '+' } else { '-' };
                    let sign_word = if norm_sign == '+' {
                        lang.signed_plus_word()
                    } else {
                        lang.minus_word()
                    };
                    // Check suffix currency (`+100$`), `%`, `°C`, or plain number
                    let after_ws = skip_inline_spaces(&chars, num.end_idx);
                    if let Some((spec, after_cur)) = match_currency_at(&chars, after_ws, true) {
                        let spoken =
                            verbalize_currency_amount(Some(norm_sign), &num, spec, None, lang);
                        push_spaced(&mut out, &spoken, &chars, after_cur);
                        i = after_cur;
                        continue;
                    }
                    if let Some((unit_word, unit_end, ctx)) =
                        parse_unit_suffix_after_number(&chars, num.end_idx, &num, lang)
                    {
                        let spoken = format!(
                            "{sign_word} {} {unit_word}",
                            verbalize_parsed_number(&num, lang, ctx)
                        );
                        push_spaced(&mut out, &spoken, &chars, unit_end);
                        i = unit_end;
                        continue;
                    }
                    let spoken = format!(
                        "{sign_word} {}",
                        verbalize_parsed_number(&num, lang, CardinalContext::Standalone)
                    );
                    push_spaced(&mut out, &spoken, &chars, num.end_idx);
                    i = num.end_idx;
                    continue;
                }
            }
        }

        // 5. Starts with ASCII digit: Date -> Time -> Version/IP -> Range -> Currency suffix -> Unit suffix -> EN Ordinal -> General number
        if chars[i].is_ascii_digit() {
            if let Some((date_spoken, date_end)) = try_parse_date(&chars, i, lang, &out) {
                push_spaced(&mut out, &date_spoken, &chars, date_end);
                i = date_end;
                continue;
            }
            if let Some((time_spoken, time_end)) = try_parse_time(&chars, i, lang) {
                push_spaced(&mut out, &time_spoken, &chars, time_end);
                i = time_end;
                continue;
            }
            if let Some((ver_spoken, ver_end)) = try_parse_version_or_ip(&chars, i, lang) {
                push_spaced(&mut out, &ver_spoken, &chars, ver_end);
                i = ver_end;
                continue;
            }

            if let Some(num) = parse_number_at(&chars, i, lang) {
                // Check numeric range (`2020–2025`, `10-20`) when not preceded by letter/hyphen
                let prev_is_letter_or_dash =
                    i > 0 && (chars[i - 1].is_alphabetic() || matches!(chars[i - 1], '-' | '–' | '—'));
                if !prev_is_letter_or_dash
                    && num.end_idx < chars.len()
                    && matches!(chars[num.end_idx], '-' | '–' | '—')
                {
                    let rhs_start = num.end_idx + 1;
                    if rhs_start < chars.len() && chars[rhs_start].is_ascii_digit() {
                        if let Some(rhs) = parse_number_at(&chars, rhs_start, lang) {
                            let left_spoken =
                                verbalize_parsed_number(&num, lang, CardinalContext::Standalone);
                            if let Some((unit_word, unit_end, ctx)) =
                                parse_unit_suffix_after_number(&chars, rhs.end_idx, &rhs, lang)
                            {
                                let right_spoken = verbalize_parsed_number(&rhs, lang, ctx);
                                let combined = format!(
                                    "{left_spoken} {} {right_spoken} {unit_word}",
                                    lang.range_word()
                                );
                                push_spaced(&mut out, &combined, &chars, unit_end);
                                i = unit_end;
                                continue;
                            }
                            let right_spoken =
                                verbalize_parsed_number(&rhs, lang, CardinalContext::Standalone);
                            let combined =
                                format!("{left_spoken} {} {right_spoken}", lang.range_word());
                            push_spaced(&mut out, &combined, &chars, rhs.end_idx);
                            i = rhs.end_idx;
                            continue;
                        }
                    }
                }

                // Suffix currency (`100,000$`, `50€`, `16,500 MXN`)
                let after_ws = skip_inline_spaces(&chars, num.end_idx);
                if let Some((spec, after_cur)) = match_currency_at(&chars, after_ws, true) {
                    let spoken = verbalize_currency_amount(None, &num, spec, None, lang);
                    push_spaced(&mut out, &spoken, &chars, after_cur);
                    i = after_cur;
                    continue;
                }

                // Suffix `%`, `‰`, `°C`, `°F`, `°`
                if let Some((unit_word, unit_end, ctx)) =
                    parse_unit_suffix_after_number(&chars, num.end_idx, &num, lang)
                {
                    let spoken = format!(
                        "{} {unit_word}",
                        verbalize_parsed_number(&num, lang, ctx)
                    );
                    push_spaced(&mut out, &spoken, &chars, unit_end);
                    i = unit_end;
                    continue;
                }

                // English ordinals (`1st`, `2nd`, `3rd`, `4th`)
                if lang == NumberLang::En {
                    if let Some((ord_spoken, ord_end)) = try_en_ordinal(&chars, num.end_idx, &num) {
                        push_spaced(&mut out, &ord_spoken, &chars, ord_end);
                        i = ord_end;
                        continue;
                    }
                }

                // Context-aware `1` before Euro/Prozent etc. already handled above; check if followed by
                // common masculine/neuter words or magnitude words (`100 million`, `1 Euro`, `1 Prozent`)
                let ctx = if parse_magnitude_word(&chars, num.end_idx, lang).is_some() {
                    CardinalContext::BeforeMasculineUnit
                } else {
                    CardinalContext::Standalone
                };
                let spoken = verbalize_parsed_number(&num, lang, ctx);
                push_spaced(&mut out, &spoken, &chars, num.end_idx);
                i = num.end_idx;
                continue;
            }
        }

        // Default: copy character verbatim
        out.push(chars[i]);
        i += 1;
    }

    out
}

// ============================================================================
// Lightweight helper for Kokoro + espeak-ng (`normalizer.rs`)
// ============================================================================

/// Reorders prefix currencies (`$16,500` -> `16,500 dollars`, `$2.5 million` -> `2.5 million dollars`,
/// `€64.441` -> `64.441 Euro`) and cleans Swiss/thin-space thousands separators so `espeak-ng`
/// phonemizes them in natural spoken word order without altering other numbers.
pub fn normalize_currency_and_separators_for_phonemizer(input: &str, iso3_lang: &str) -> String {
    let Some(lang) = NumberLang::from_lang_hint(iso3_lang) else {
        return input.to_string();
    };
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len() + 16);
    let mut i = 0;

    while i < chars.len() {
        // Normalize Swiss apostrophe thousands (`64'441`) or narrow NBSP (`64\u{202F}441`) before number
        if let Some((spec, after_cur)) = match_currency_at(&chars, i, true) {
            if !spec.is_iso_code {
                let num_start = skip_inline_spaces(&chars, after_cur);
                if num_start < chars.len() && chars[num_start].is_ascii_digit() {
                    if let Some(num) = parse_number_at(&chars, num_start, lang) {
                        let (mag_word, final_end) =
                            match parse_magnitude_word(&chars, num.end_idx, lang) {
                                Some((w, e)) => (Some(w), e),
                                None => (None, num.end_idx),
                            };
                        let raw_num: String = chars[num_start..num.end_idx]
                            .iter()
                            .copied()
                            .filter(|&c| c != '\'' && c != '\u{202F}')
                            .collect();
                        let plural = mag_word.is_some() || num.is_plural();
                        let unit = spec.unit_name(lang, plural);
                        let mut replacement = raw_num;
                        if let Some(m) = mag_word {
                            let _ = write!(replacement, " {m}");
                        }
                        let _ = write!(replacement, " {unit}");
                        push_spaced(&mut out, &replacement, &chars, final_end);
                        i = final_end;
                        continue;
                    }
                }
            }
        }

        if chars[i].is_ascii_digit() {
            if let Some(num) = parse_number_at(&chars, i, lang) {
                let raw_slice = &chars[i..num.end_idx];
                if raw_slice.contains(&'\'') || raw_slice.contains(&'\u{202F}') {
                    let cleaned: String = raw_slice
                        .iter()
                        .map(|&c| {
                            if c == '\'' || c == '\u{202F}' {
                                lang.thousands_sep()
                            } else {
                                c
                            }
                        })
                        .collect();
                    out.push_str(&cleaned);
                    i = num.end_idx;
                    continue;
                }
            }
        }

        out.push(chars[i]);
        i += 1;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_examples_all_work_accurately() {
        assert_eq!(
            verbalize_numbers_and_units("the 2,000 richest American households", NumberLang::En),
            "the two thousand richest American households"
        );
        assert_eq!(
            verbalize_numbers_and_units(
                "Die Inflationsrate in Deutschland liegt im November 2026 voraussichtlich bei +2,6 %",
                NumberLang::De
            ),
            "Die Inflationsrate in Deutschland liegt im November zweitausendsechsundzwanzig voraussichtlich bei plus zwei Komma sechs Prozent"
        );
        assert_eq!(
            verbalize_numbers_and_units(
                "Das durchschnittliche Bruttojahreseinkommen für Vollzeitbeschäftigte in Deutschland lag 2025 bei 64.441 Euro",
                NumberLang::De
            ),
            "Das durchschnittliche Bruttojahreseinkommen für Vollzeitbeschäftigte in Deutschland lag zweitausendfünfundzwanzig bei vierundsechzigtausendvierhunderteinundvierzig Euro"
        );
        assert_eq!(
            verbalize_numbers_and_units(
                "The average gross monthly salary in Mexico is approximately MXN 16,500 ",
                NumberLang::En
            ),
            "The average gross monthly salary in Mexico is approximately sixteen thousand five hundred Mexican pesos "
        );
        assert_eq!(
            verbalize_numbers_and_units("$16,500", NumberLang::En),
            "sixteen thousand five hundred dollars"
        );
        assert_eq!(
            verbalize_numbers_and_units("100,000$", NumberLang::En),
            "one hundred thousand dollars"
        );
        assert_eq!(
            verbalize_numbers_and_units("$2.5 million", NumberLang::En),
            "two point five million dollars"
        );
        assert_eq!(
            verbalize_numbers_and_units("$19.99", NumberLang::En),
            "nineteen dollars and ninety nine cents"
        );
    }

    #[test]
    fn distinguishes_thousands_and_decimals_per_locale() {
        assert_eq!(
            verbalize_numbers_and_units("64.441", NumberLang::De),
            "vierundsechzigtausendvierhunderteinundvierzig"
        );
        assert_eq!(
            verbalize_numbers_and_units("2,000", NumberLang::De),
            "zwei Komma null null null"
        );
        assert_eq!(
            verbalize_numbers_and_units("2,05", NumberLang::De),
            "zwei Komma null fünf"
        );
        assert_eq!(
            verbalize_numbers_and_units("3.14", NumberLang::De),
            "drei Komma eins vier"
        );
        assert_eq!(
            verbalize_numbers_and_units("1.234,56 €", NumberLang::De),
            "eintausendzweihundertvierunddreißig Euro sechsundfünfzig"
        );
        assert_eq!(
            verbalize_numbers_and_units("16,500.50", NumberLang::En),
            "sixteen thousand five hundred point five zero"
        );
        assert_eq!(
            verbalize_numbers_and_units("64 441", NumberLang::Fr),
            "soixante-quatre mille quatre cent quarante et un"
        );
        assert_eq!(
            verbalize_numbers_and_units("64\u{00A0}441", NumberLang::Fr),
            "soixante-quatre mille quatre cent quarante et un"
        );
    }

    #[test]
    fn covers_tricky_cardinals_in_all_six_languages() {
        // French
        assert_eq!(
            cardinal_to_words(71, NumberLang::Fr, CardinalContext::Standalone),
            "soixante et onze"
        );
        assert_eq!(
            cardinal_to_words(80, NumberLang::Fr, CardinalContext::Standalone),
            "quatre-vingts"
        );
        assert_eq!(
            cardinal_to_words(80_000, NumberLang::Fr, CardinalContext::Standalone),
            "quatre-vingt mille"
        );
        assert_eq!(
            cardinal_to_words(81, NumberLang::Fr, CardinalContext::Standalone),
            "quatre-vingt-un"
        );
        assert_eq!(
            cardinal_to_words(91, NumberLang::Fr, CardinalContext::Standalone),
            "quatre-vingt-onze"
        );
        assert_eq!(
            cardinal_to_words(200, NumberLang::Fr, CardinalContext::Standalone),
            "deux cents"
        );
        assert_eq!(
            cardinal_to_words(201, NumberLang::Fr, CardinalContext::Standalone),
            "deux cent un"
        );
        assert_eq!(
            cardinal_to_words(1_000, NumberLang::Fr, CardinalContext::Standalone),
            "mille"
        );

        // Spanish
        assert_eq!(
            cardinal_to_words(21_000, NumberLang::Es, CardinalContext::Standalone),
            "veintiún mil"
        );
        assert_eq!(
            cardinal_to_words(100, NumberLang::Es, CardinalContext::Standalone),
            "cien"
        );
        assert_eq!(
            cardinal_to_words(101, NumberLang::Es, CardinalContext::Standalone),
            "ciento uno"
        );
        assert_eq!(
            cardinal_to_words(1_000_000_000, NumberLang::Es, CardinalContext::Standalone),
            "mil millones"
        );

        // Italian
        assert_eq!(
            cardinal_to_words(21, NumberLang::It, CardinalContext::Standalone),
            "ventuno"
        );
        assert_eq!(
            cardinal_to_words(23, NumberLang::It, CardinalContext::Standalone),
            "ventitré"
        );
        assert_eq!(
            cardinal_to_words(28, NumberLang::It, CardinalContext::Standalone),
            "ventotto"
        );
        assert_eq!(
            cardinal_to_words(1_000, NumberLang::It, CardinalContext::Standalone),
            "mille"
        );
        assert_eq!(
            cardinal_to_words(64_441, NumberLang::It, CardinalContext::Standalone),
            "sessantaquattromilaquattrocentoquarantuno"
        );

        // Portuguese
        assert_eq!(
            cardinal_to_words(100, NumberLang::Pt, CardinalContext::Standalone),
            "cem"
        );
        assert_eq!(
            cardinal_to_words(101, NumberLang::Pt, CardinalContext::Standalone),
            "cento e um"
        );
        assert_eq!(
            cardinal_to_words(2_005, NumberLang::Pt, CardinalContext::Standalone),
            "dois mil e cinco"
        );
        assert_eq!(
            cardinal_to_words(2_500, NumberLang::Pt, CardinalContext::Standalone),
            "dois mil e quinhentos"
        );
        assert_eq!(
            cardinal_to_words(64_441, NumberLang::Pt, CardinalContext::Standalone),
            "sessenta e quatro mil quatrocentos e quarenta e um"
        );
        assert_eq!(
            verbalize_numbers_and_units("R$ 1.250,50", NumberLang::Pt),
            "mil duzentos e cinquenta reais e cinquenta centavos"
        );
    }

    #[test]
    fn handles_dates_times_ranges_versions_urls_and_edge_cases() {
        assert_eq!(
            verbalize_numbers_and_units("09.12.2026", NumberLang::De),
            "neunter Dezember zweitausendsechsundzwanzig"
        );
        assert_eq!(
            verbalize_numbers_and_units("am 09.12.2026", NumberLang::De),
            "am neunten Dezember zweitausendsechsundzwanzig"
        );
        assert_eq!(
            verbalize_numbers_and_units("14:30", NumberLang::De),
            "vierzehn Uhr dreißig"
        );
        assert_eq!(
            verbalize_numbers_and_units("9:05", NumberLang::En),
            "nine oh five"
        );
        assert_eq!(
            verbalize_numbers_and_units("14:00", NumberLang::Fr),
            "quatorze heures"
        );
        assert_eq!(
            verbalize_numbers_and_units("2020–2025", NumberLang::De),
            "zweitausendzwanzig bis zweitausendfünfundzwanzig"
        );
        assert_eq!(
            verbalize_numbers_and_units("Version 1.2.3 und 192.168.0.1", NumberLang::De),
            "Version eins Punkt zwei Punkt drei und einhundertzweiundneunzig Punkt einhundertachtundsechzig Punkt null Punkt eins"
        );
        assert_eq!(
            verbalize_numbers_and_units("COVID-19", NumberLang::En),
            "COVID-nineteen"
        );
        assert_eq!(
            verbalize_numbers_and_units("https://example.com/v2.0?x=1,200 und user@test.de", NumberLang::De),
            "https://example.com/v2.0?x=1,200 und user@test.de"
        );
        assert_eq!(
            verbalize_numbers_and_units("007", NumberLang::En),
            "zero zero seven"
        );
        assert_eq!(
            verbalize_numbers_and_units("123456789012345678", NumberLang::En),
            "one two three four five six seven eight nine zero one two three four five six seven eight"
        );
        assert_eq!(
            verbalize_numbers_and_units("Das Einkommen lag bei 64.441.", NumberLang::De),
            "Das Einkommen lag bei vierundsechzigtausendvierhunderteinundvierzig."
        );
        assert_eq!(
            verbalize_numbers_and_units("1st, 2nd, 3rd, 4th, 11th, 21st", NumberLang::En),
            "first, second, third, fourth, eleventh, twenty first"
        );
    }

    #[test]
    fn verbalization_is_idempotent() {
        let samples = [
            ("Die Inflationsrate liegt bei +2,6 % am 09.12.2026.", NumberLang::De),
            ("MXN 16,500 and $2.5 million on 1st place.", NumberLang::En),
            ("64 441 € et +2,6 % à 14:30.", NumberLang::Fr),
            ("64.441 € y +2,6 %.", NumberLang::Es),
            ("64.441 € e +2,6 %.", NumberLang::It),
            ("R$ 1.250,50 e +2,6 %.", NumberLang::Pt),
        ];
        for (text, lang) in samples {
            let once = verbalize_numbers_and_units(text, lang);
            let twice = verbalize_numbers_and_units(&once, lang);
            assert_eq!(once, twice, "not idempotent for {text}");
        }
    }

    #[test]
    fn phonemizer_helper_reorders_prefix_currencies() {
        assert_eq!(
            normalize_currency_and_separators_for_phonemizer("Salary is $16,500 per year.", "eng"),
            "Salary is 16,500 dollars per year."
        );
        assert_eq!(
            normalize_currency_and_separators_for_phonemizer("Budget: $2.5 million.", "eng"),
            "Budget: 2.5 million dollars."
        );
        assert_eq!(
            normalize_currency_and_separators_for_phonemizer("Gehalt: €64.441 oder CHF 64'441.", "deu"),
            "Gehalt: 64.441 Euro oder CHF 64.441."
        );
    }
}
