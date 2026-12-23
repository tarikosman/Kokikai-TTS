use std::sync::Arc;
use std::time::Instant;

use tts_normalizer::{
    chunk_text, ChunkConfig, EmojiStrategy, Language, LanguageNormalizer, Normalizer,
    NormalizerConfig, UrlStrategy, YearStyle,
};

fn assert_zero_digits(input: &str, output: &str, lang: Language) {
    assert!(
        !output.chars().any(|c| c.is_ascii_digit()),
        "ASCII digit leaked for {lang:?}\n  input:  {input}\n  output: {output}"
    );
}

#[test]
fn german_reference_sentence_exact() {
    let norm = Normalizer::default();
    let input = "Das im Januar 2026 veröffentlichte Kyutai Pocket TTS ist unser neuestes Modell.";
    let out = norm.normalize(input, Language::De);
    assert_zero_digits(input, &out, Language::De);
    assert!(
        out.contains("Januar zweitausendsechsundzwanzig"),
        "unexpected year/month normalization: {out}"
    );
    assert!(out.contains("Kjutai"), "missing Kyutai lexicon: {out}");
    assert!(
        out.contains("Pocket Teh Teh Ess"),
        "missing Pocket TTS lexicon: {out}"
    );
    assert!(!out.contains("2026"), "raw year remained: {out}");
    assert!(!out.contains("TTS"), "raw TTS remained: {out}");
    assert_eq!(
        out,
        "Das im Januar zweitausendsechsundzwanzig veröffentlichte Kjutai Pocket Teh Teh Ess ist unser neuestes Modell."
    );
}

#[test]
fn real_world_sentences_all_six_languages_and_zero_digit_invariant() {
    let norm = Normalizer::default();

    let de_sentences = [
        "Das im Januar 2026 veröffentlichte Kyutai Pocket TTS ist unser neuestes Modell.",
        "z. B. ca. 19,99 € am 03.05.2026 um 14:30 Uhr.",
        "Die Temperatur fällt nachts auf -5 °C und steigt tagsüber auf 12,5 °C.",
        "Das Update v2.0.1 behebt Fehler bei IP 192.168.0.1 über WLAN und USB.",
        "Zwischen 2020–2026 stieg der Umsatz um 25 % auf 1,5 Mio. €.",
        "Dr. Weber wohnt in der Hauptstr. bzw. Nr. 42, Tel. +49 170 123456.",
        "Der Akku hat 5000 mAh, lädt mit 45 W und das Display misst 16:9.",
        "Die Datei ist 2,5 GB groß und wird als PDF oder JSON über die API geladen.",
        "In Kapitel IV des Buches wird das I.–XXI. Jahrhundert beschrieben.",
        "Der Zug fährt 10–15 km mit 120 km/h über eine Fläche von 250 m².",
        "Die Miete beträgt CHF 120.- pro Monat, inkl. 3/4 der Nebenkosten.",
        "Prof. Klein sagte: „Wir testen iOS und macOS“ – usw.",
        "Der Anteil liegt bei 3,5 % bzw. 5 ‰, i. d. R. unter 1.000,50 €.",
        "Das Zimmer hat 2 ½ Liter Wasser, 500 g Mehl und 250 ml Milch.",
        "Weitere Infos unter https://example.com/docs oder info@example.de.",
    ];

    let en_sentences = [
        "Kyutai Pocket TTS was released in January 2026 with a new API.",
        "The price is $19.99 or £50, and taxes are 8.5%.",
        "On 01/15/2026 at 2:30 PM, the temperature reached -5 °C.",
        "Install version v2.0.1 from https://example.com or email support@example.com.",
        "Our server 192.168.0.1 handles 1,000.50 GB of JSON data over Wi-Fi.",
        "Between 1995 and 2026, revenue grew 25% to 100 USD per user.",
        "Call +1-800-555-0199 e.g. for Dr. Smith, Mr. Jones, or Prof. Lee.",
        "The screen has a 16:9 ratio and weighs 250 g with a 4000 mAh battery.",
        "In Chapter IX, King Henry VIII ruled in the 16th century.",
        "I think I am ready for 1st, 2nd, 3rd, and 21st place!",
        "The car travels 10–15 miles at 65 mph with 1/2 tank remaining.",
        "Back in the 1990s, CPU and SQL queries ran 24/7 on small RAM.",
        "We need 2 ½ cups of water, 500 ml of milk, and 10 kWh of energy.",
        "The budget is $2.5 million, i.e. approx. €19.99 per unit, etc.",
        "Storage grew from 512 MB to 2 TB with speeds up to 1 Gbps.",
    ];

    let es_sentences = [
        "Kyutai Pocket TTS se lanzó en enero de 2026 con una nueva API.",
        "El precio es de 19,99 € o 100 USD, p. ej. con un 21 % de IVA.",
        "El 15/01/2026 a las 14:30 la temperatura bajó a -5 °C.",
        "La versión v2.0.1 usa la dirección 192.168.0.1 y archivos PDF o JSON.",
        "Entre 2020–2026 recorrimos 10–15 km a 120 km/h en coche.",
        "El Sr. García y la Dra. López viven en el 1.º piso, n.º 8.",
        "Llama al +34 600 123456 o escribe a hola@ejemplo.es.",
        "La pantalla 16:9 consume 65 W y tiene batería de 5000 mAh.",
        "En el capítulo IV del siglo XXI se estudia a Carlos V.",
        "Necesitamos 1/2 litro de agua, 250 g de harina y 3/4 de taza.",
        "El archivo pesa 1.000,50 MB y se descarga a 500 Mbps por USB.",
        "El terreno mide 250 m² y soporta 2 t de carga máxima.",
        "La tienda abre 24/7 desde las 08:05 hasta las 22:00.",
        "Más detalles en https://ejemplo.es/guia para usuarios de iOS.",
        "La velocidad del procesador CPU alcanzó 3,5 GHz con 16 GB.",
    ];

    let fr_sentences = [
        "Kyutai Pocket TTS est sorti en janvier 2026 avec une nouvelle API.",
        "Le prix est de 19,99 € ou £50 avec une remise de 25 %.",
        "Le 1er janvier 2026 à 14h30, il faisait -5 °C à Paris.",
        "La version v2.0.1 tourne sur 192.168.0.1 et exporte en PDF ou JSON.",
        "Entre 2020–2026, la population a atteint 64 441 habitants.",
        "M. Dupont et Mme Martin habitent au 2e étage, tél. +33 6 12 34 56 78.",
        "Écrivez à contact@exemple.fr ou visitez https://exemple.fr.",
        "Les nombres 71, 80, 81, 91 et 200 sont bien prononcés.",
        "Le trajet de 10–15 km se fait à 110 km/h en 1 h 30 min.",
        "L'écran 16:9 consomme 45 W et la batterie offre 4500 mAh.",
        "Au XXIe siècle, le chapitre IV évoque Louis XIV, p. ex. en France.",
        "Il faut 1/2 litre de lait, 500 g de sucre et 1.000,50 m² de terrain.",
        "Le disque dur de 2 To transfère 500 Mo par USB ou Wi-Fi.",
        "Les modèles 1re et 21e consomment 3,5 kWh par jour, etc.",
        "La fréquence est de 2,4 GHz avec un débit de 1 Gbps.",
    ];

    let it_sentences = [
        "Kyutai Pocket TTS è uscito a gennaio 2026 con una nuova API.",
        "Le api producono miele mentre la nostra API elabora file JSON e PDF.",
        "Il prezzo è di 19,99 € oppure 100 USD con il 22 % di sconto.",
        "Il 15/01/2026 alle 14:30 la temperatura era di -5 °C.",
        "La versione v2.0.1 gira su 192.168.0.1 tramite USB e Wi-Fi.",
        "Tra il 2020–2026 abbiamo percorso 10–15 km a 130 km/h.",
        "Il Dott. Rossi e la Sig.ra Bianchi abitano al 1° piano, pag. 21.",
        "Chiama il +39 340 1234567 o scrivi a info@esempio.it.",
        "Numeri come 21, 23, 28, 180 e 1.000,50 suonano naturali.",
        "Nel capitolo IV del secolo XX si parla di Papa Giovanni Paolo II.",
        "Lo schermo 16:9 consuma 50 W con una batteria da 5000 mAh.",
        "Servono 1/2 litro di acqua, 3/4 di farina e 250 g di burro.",
        "Il disco ha 4 TB di spazio e legge 250 MB al secondo.",
        "La stanza misura 35 m² e l'edificio pesa circa 12 t.",
        "Maggiori informazioni su https://esempio.it per utenti iOS.",
    ];

    let pt_sentences = [
        "Kyutai Pocket TTS foi lançado em janeiro de 2026 com uma nova API.",
        "O salário é de R$ 1.250,50 ou 19,99 € com 15 % de desconto.",
        "Em 15/01/2026 às 14:30, a temperatura caiu para -5 °C.",
        "A versão v2.0.1 usa o IP 192.168.0.1 e gera arquivos PDF e JSON.",
        "Entre 2020–2026, viajamos 10–15 km a 100 km/h pela rodovia.",
        "O Dr. Silva e a Sra. Costa moram no 1º andar, pág. 100.",
        "Ligue para +55 11 987654321 ou escreva para contato@exemplo.com.br.",
        "Os números 100, 101, 2.005 e 64.441 ficam bem claros.",
        "No capítulo IV do século XXI, Dom Pedro II é citado, p. ex. aqui.",
        "A tela 16:9 consome 60 W e a bateria tem 5000 mAh.",
        "Precisamos de 1/2 litro de água, 250 g de açúcar e 3/4 de xícara.",
        "O arquivo tem 1.000,50 MB e baixa a 500 Mbps via USB.",
        "A casa mede 180 m² com energia de 250 kWh por mês.",
        "Acesse https://exemplo.com.br para baixar a atualização de iOS.",
        "A CPU opera em 3,8 GHz com 32 GB de memória, etc.",
    ];

    let suites: &[(Language, &[&str])] = &[
        (Language::De, &de_sentences),
        (Language::En, &en_sentences),
        (Language::Es, &es_sentences),
        (Language::Fr, &fr_sentences),
        (Language::It, &it_sentences),
        (Language::Pt, &pt_sentences),
    ];

    for &(lang, list) in suites {
        assert!(list.len() >= 15, "need >= 15 sentences for {lang:?}");
        for &sent in list {
            let out = norm.normalize(sent, lang);
            assert!(!out.is_empty(), "empty output for {sent}");
            assert_zero_digits(sent, &out, lang);
        }
    }
}

#[test]
fn edge_case_nested_german_sentence_and_collisions() {
    let norm = Normalizer::default();

    let nested = "z. B. ca. 19,99 € am 03.05.2026 um 14:30 Uhr";
    let out = norm.normalize(nested, Language::De);
    assert_zero_digits(nested, &out, Language::De);
    assert!(out.contains("zum Beispiel"), "missing z. B.: {out}");
    assert!(out.contains("circa"), "missing ca.: {out}");
    assert!(
        out.contains("neunzehn Euro und neunundneunzig Cent"),
        "missing currency: {out}"
    );
    assert!(
        out.contains("dritten Mai zweitausendsechsundzwanzig"),
        "missing dative date: {out}"
    );
    assert!(out.contains("vierzehn Uhr dreißig"), "missing time: {out}");
    assert!(
        !out.contains("vierzehn Uhr dreißig Uhr"),
        "duplicated Uhr: {out}"
    );

    // Date vs Version vs Thousands
    assert_eq!(
        norm.normalize("15.01.2026", Language::De),
        "fünfzehnter Januar zweitausendsechsundzwanzig"
    );
    assert_eq!(
        norm.normalize("2026-01-15", Language::De),
        "fünfzehnter Januar zweitausendsechsundzwanzig"
    );
    assert_eq!(
        norm.normalize("01/15/2026", Language::En),
        "January fifteenth, twenty twenty-six".replace('-', " ")
    );
    assert_eq!(
        norm.normalize("v2.0.1", Language::De),
        "Version zwei Punkt null Punkt eins"
    );
    assert_eq!(
        norm.normalize("1.000.000", Language::De),
        "eine Million"
    );
    assert_eq!(
        norm.normalize("1.000,50", Language::De),
        "eintausend Komma fünf null"
    );
    assert_eq!(
        norm.normalize("1,000.50", Language::En),
        "one thousand point five zero"
    );
    assert_eq!(
        norm.normalize("1 000,50", Language::Fr),
        "mille virgule cinq zéro"
    );
}

#[test]
fn german_sentence_final_numbers_do_not_trigger_ordinals() {
    let norm = Normalizer::default();

    let s1 = norm.normalize("Das war 2026.", Language::De);
    assert_eq!(s1, "Das war zweitausendsechsundzwanzig.");

    let s2 = norm.normalize("Er hat 5. Dann ging er.", Language::De);
    assert_eq!(s2, "Er hat fünf. Dann ging er.");

    let s3 = norm.normalize("Wir feiern am 1. Mai.", Language::De);
    assert_eq!(s3, "Wir feiern am ersten Mai.");

    let s4 = norm.normalize("Der 2. Platz geht an ihn.", Language::De);
    assert_eq!(s4, "Der zweite Platz geht an ihn.");
}

#[test]
fn currencies_temperatures_fractions_and_ratios() {
    let norm = Normalizer::default();

    assert_eq!(
        norm.normalize("-5 °C", Language::De),
        "minus fünf Grad Celsius"
    );
    assert_eq!(
        norm.normalize("-40 °F", Language::En),
        "minus forty degrees Fahrenheit"
    );
    assert_eq!(
        norm.normalize("CHF 120.-", Language::De),
        "einhundertzwanzig Schweizer Franken"
    );
    assert_eq!(
        norm.normalize("€19.99", Language::De),
        "neunzehn Euro und neunundneunzig Cent"
    );
    assert_eq!(
        norm.normalize("$19.99", Language::En),
        "nineteen dollars and ninety nine cents"
    );
    assert_eq!(
        norm.normalize("£50", Language::En),
        "fifty pounds"
    );
    assert_eq!(
        norm.normalize("1,01 €", Language::De),
        "ein Euro und ein Cent"
    );
    assert_eq!(norm.normalize("1/2", Language::De), "ein halb");
    assert_eq!(norm.normalize("3/4", Language::En), "three quarters");
    assert_eq!(norm.normalize("16:9", Language::De), "sechzehn zu neun");
    assert_eq!(norm.normalize("2:30 PM", Language::En), "two thirty P M");
}

#[test]
fn roman_numerals_never_corrupt_english_pronoun_i() {
    let norm = Normalizer::default();

    assert_eq!(
        norm.normalize("I think I am ready.", Language::En),
        "I think I am ready."
    );
    assert_eq!(
        norm.normalize("In Chapter IX, King Henry VIII spoke.", Language::En),
        "In Chapter nine, King Henry eighth spoke."
    );
    assert_eq!(
        norm.normalize("Im XXI. Jahrhundert steht Kapitel IV.", Language::De),
        "Im einundzwanzigsten Jahrhundert steht Kapitel vier."
    );
}

#[test]
fn acronyms_and_case_sensitivity() {
    let norm = Normalizer::default();

    assert_eq!(
        norm.normalize("PDF und USB und CPU und SQL", Language::De),
        "Pe De Eff und U Ess Be und Zeh Pe U und Ess Kuh Ell"
    );
    assert_eq!(
        norm.normalize("PDF and USB", Language::En),
        "P D F and U S B"
    );
    // Common uppercase words and NASA must NOT be spelled letter-by-letter
    // (full ALL-CAPS heading lines are lowercased for natural TTS prosody)
    assert_eq!(
        norm.normalize("HALLO NASA STOP", Language::De),
        "hallo nasa stop"
    );
    // Italian lowercase "api" (bees) must NOT become "A Pi I"
    let it_bees = norm.normalize("Le api volano vicino alla API.", Language::It);
    assert!(it_bees.contains("Le api volano"), "corrupted lowercase api: {it_bees}");
    assert!(it_bees.contains("A Pi I"), "missing uppercase API: {it_bees}");
}

#[test]
fn url_strategies_and_year_styles() {
    let mut cfg = NormalizerConfig {
        url_strategy: UrlStrategy::VerbalizeFull,
        year_style: YearStyle::FullCardinal,
        ..Default::default()
    };
    let norm_full = Normalizer::new(cfg.clone());
    let out = norm_full.normalize("See https://example.com/v2 in 1995.", Language::En);
    assert_zero_digits("See https://example.com/v2 in 1995.", &out, Language::En);
    assert!(out.contains("example dot com slash v two"), "full url mismatch: {out}");
    assert!(
        out.contains("one thousand nine hundred ninety five"),
        "full cardinal year mismatch: {out}"
    );

    cfg.url_strategy = UrlStrategy::Remove;
    let norm_rm = Normalizer::new(cfg);
    let rm_out = norm_rm.normalize("Visit https://example.com/path today.", Language::En);
    assert_eq!(rm_out, "Visit today.");
}

#[test]
fn runtime_json_lexicon_and_custom_language_extensibility() {
    let mut norm = Normalizer::default();
    let json = r#"{
        "global": { "OpenClaw": "Open Klo" },
        "de": { "Kokikai": "Koki-kai", "gRPC": "Ge Err Pe Zeh" }
    }"#;
    let loaded = norm.load_lexicon_json(json).expect("valid json lexicon");
    assert_eq!(loaded, 3);

    let out = norm.normalize("OpenClaw nutzt Kokikai über gRPC.", Language::De);
    assert_eq!(out, "Open Klo nutzt Koki-kai über Ge Err Pe Zeh.");

    // Custom LanguageNormalizer extensibility
    struct DutchStub;
    impl LanguageNormalizer for DutchStub {
        fn code(&self) -> &'static str { "nl" }
        fn number_style(&self) -> tts_normalizer::NumberFormatStyle {
            tts_normalizer::NumberFormatStyle {
                thousands_sep: '.',
                decimal_sep: ',',
                allow_space_thousands: false,
                day_first_slash_dates: true,
            }
        }
        fn decimal_word(&self) -> &'static str { "komma" }
        fn dot_word(&self) -> &'static str { "punt" }
        fn at_word(&self) -> &'static str { "apenstaartje" }
        fn slash_word(&self) -> &'static str { "slash" }
        fn plus_word(&self) -> &'static str { "plus" }
        fn minus_word(&self) -> &'static str { "min" }
        fn percent_word(&self) -> &'static str { "procent" }
        fn permille_word(&self) -> &'static str { "promille" }
        fn range_word(&self) -> &'static str { "tot" }
        fn ratio_word(&self) -> &'static str { "op" }
        fn and_word(&self) -> &'static str { "en" }
        fn version_word(&self) -> &'static str { "versie" }
        fn degree_word(&self, _p: bool) -> &'static str { "graden" }
        fn cardinal(&self, n: u64, _c: tts_normalizer::CardinalContext) -> String {
            match n {
                10 => "tien".to_string(),
                _ => "nul".to_string(),
            }
        }
        fn ordinal(&self, _n: u64, _g: tts_normalizer::GrammaticalGender, _c: tts_normalizer::NumberCase) -> String { "eerste".to_string() }
        fn year(&self, y: u64, _s: YearStyle) -> String { y.to_string() }
        fn month_name(&self, _m: u8) -> Option<&'static str> { None }
        fn parse_month_name(&self, _w: &str) -> Option<u8> { None }
        fn format_date(&self, _d: u8, _m: u8, y: u64, _p: &str, _s: YearStyle) -> String { y.to_string() }
        fn format_time(&self, h: u8, m: u8, _mer: Option<tts_normalizer::Meridiem>, _u: bool) -> String { format!("{h} uur {m}") }
        fn currency(&self, _s: &str) -> Option<tts_normalizer::CurrencyWords> { None }
        fn units(&self) -> &'static [tts_normalizer::UnitWords] { &[] }
        fn format_fraction(&self, _n: u64, _d: u64) -> Option<String> { None }
        fn format_24_7(&self) -> &'static str { "vierentwintig zeven" }
        fn is_year_cue_before(&self, _p: &str) -> bool { false }
        fn is_roman_trigger_before(&self, _p: &str) -> bool { false }
        fn is_roman_trigger_after(&self, _n: &str) -> bool { false }
        fn is_countable_unit_after_year(&self, _n: &str) -> bool { false }
        fn abbreviations(&self) -> &'static [tts_normalizer::AbbreviationRule] { &[] }
        fn spell_letter(&self, _c: char) -> Option<&'static str> { None }
        fn is_known_word_not_acronym(&self, _t: &str) -> bool { true }
        fn is_curated_spell_acronym(&self, _t: &str) -> bool { false }
    }

    norm.register_language("nl", Arc::new(DutchStub));
    assert_eq!(norm.normalize_by_code("10%", "nl"), "tien procent");
}

#[test]
fn chunker_splits_cleanly_on_sentences_and_clauses() {
    let norm = Normalizer::default();
    let text = "Dr. Müller kam am 03.05.2026 an. Er brachte 20 € mit! Danach ging er spazieren, weil das Wetter sehr schön war, und genoss die frische Luft am See.";
    let chunks = norm.normalize_and_chunk(text, Language::De);
    assert!(chunks.len() >= 2);
    assert!(chunks.iter().all(|c| !c.chars().any(|ch| ch.is_ascii_digit())));
    // `Dr.` expanded to `Doktor` so no split inside `Dr. Müller`
    assert!(chunks[0].starts_with("Doktor Müller"));

    let manual = chunk_text(
        "Erster kurzer Satz. Zweiter kurzer Satz. Dritter sehr langer Satz, der irgendwann geteilt werden muss, damit das Modell stabil bleibt.",
        ChunkConfig {
            first_max_chars: 60,
            max_chars: 90,
            max_sentences: 2,
        },
    );
    assert!(manual.len() >= 2);
}

#[test]
fn normalization_is_strictly_idempotent_across_all_languages() {
    let norm = Normalizer::default();
    let cases = [
        (Language::De, "z. B. ca. 19,99 € am 03.05.2026 um 14:30 Uhr — Kyutai TTS!"),
        (Language::En, "On 01/15/2026 at 2:30 PM, $19.99 (e.g. 25% off) via API."),
        (Language::Es, "El 15/01/2026 a las 14:30, 19,99 € y +2,6 % en enero de 2026."),
        (Language::Fr, "Le 1er janvier 2026 à 14h30, 64 441 € et 25 % sur 16:9."),
        (Language::It, "Il 15/01/2026 alle 14:30, 19,99 € e -5 °C con API JSON."),
        (Language::Pt, "Em 15/01/2026 às 14:30, R$ 1.250,50 e +2,6 % em janeiro de 2026."),
    ];
    for (lang, text) in cases {
        let once = norm.normalize(text, lang);
        let twice = norm.normalize(&once, lang);
        assert_eq!(once, twice, "not idempotent for {lang:?}: {text}");
    }
}

#[test]
fn safety_panics_never_occur_and_latency_is_fast() {
    let norm = Normalizer::new(NormalizerConfig {
        emoji_strategy: EmojiStrategy::Remove,
        ..Default::default()
    });

    let nasty_inputs = [
        "",
        "   \t\n\r  ",
        "🎉🚀✨🔥💯",
        "1️⃣2️⃣3️⃣#️⃣*️⃣",
        "\u{200B}\u{FEFF}\u{00AD}\u{200D}\x00\x07",
        "1..2..3 ,,, --- +++ ::: /// €€€ $$$ %%%",
        "9999999999999999999999999999999999999999",
        "**__~~`# Bullet\n- Punkt 1\n* Punkt 2`~~__**",
        "https:// http:// www. @@@ a@.b",
        "1234567890-1234567890-1234567890",
    ];

    for lang in Language::all() {
        for &inp in &nasty_inputs {
            let out = norm.normalize(inp, *lang);
            assert_zero_digits(inp, &out, *lang);
        }
    }

    // Long text stress & latency test
    let sample = "Das im Januar 2026 veröffentlichte Kyutai Pocket TTS kostet 19,99 € am 03.05.2026 um 14:30 Uhr. ";
    let long_text = sample.repeat(500);
    let t0 = Instant::now();
    let long_out = norm.normalize(&long_text, Language::De);
    let elapsed = t0.elapsed();
    assert_zero_digits("long_text", &long_out, Language::De);
    assert!(
        elapsed.as_secs_f32() < 2.0,
        "normalization took too long on 50KB text: {elapsed:?}"
    );
}

#[test]
fn handles_all_unicode_hyphen_dash_and_minus_variants() {
    let norm = Normalizer::default();

    let expected = "einen realen Absturz von minus dreiundneunzig Prozent";
    let variants = [
        "einen realen Absturz von -93 %",         // ASCII hyphen-minus U+002D
        "einen realen Absturz von \u{2212}93 %",  // Mathematical minus U+2212
        "einen realen Absturz von \u{2212} 93 %", // Mathematical minus + space
        "einen realen Absturz von \u{2013}93 %",  // En-dash U+2013
        "einen realen Absturz von \u{2014}93 %",  // Em-dash U+2014
        "einen realen Absturz von \u{2010}93 %",  // Unicode hyphen U+2010
        "einen realen Absturz von \u{2011}93 %",  // Non-breaking hyphen U+2011
        "einen realen Absturz von \u{2012}93 %",  // Figure dash U+2012
        "einen realen Absturz von \u{FE63}93 %",  // Small hyphen-minus U+FE63
        "einen realen Absturz von \u{FF0D}93 %",  // Fullwidth hyphen-minus U+FF0D
    ];
    for inp in variants {
        let out = norm.normalize(inp, Language::De);
        assert_eq!(out, expected, "failed for variant: {inp:?}");
        assert_zero_digits(inp, &out, Language::De);
        assert_eq!(norm.normalize(&out, Language::De), out);
    }

    // Negative temperatures, currencies, and parenthesized negatives with Unicode minus/en-dash
    assert_eq!(norm.normalize("−5 °C", Language::De), "minus fünf Grad Celsius");
    assert_eq!(norm.normalize("–5 °C", Language::De), "minus fünf Grad Celsius");
    assert_eq!(
        norm.normalize("−19,99 €", Language::De),
        "minus neunzehn Euro und neunundneunzig Cent"
    );
    assert_eq!(
        norm.normalize("–19,99 €", Language::De),
        "minus neunzehn Euro und neunundneunzig Cent"
    );
    assert_eq!(
        norm.normalize("−$16,500", Language::En),
        "minus sixteen thousand five hundred dollars"
    );
    assert_eq!(norm.normalize("(–5)", Language::De), "(minus fünf)");

    // Non-breaking hyphen in lexicon/compound words
    assert_eq!(
        norm.normalize("Wi\u{2011}Fi und E\u{2011}Mail", Language::De),
        "Waifai und I-Meil"
    );

    // Binary mathematical subtraction
    assert_eq!(
        norm.normalize("10 \u{2212} 5 = 5", Language::De),
        "zehn minus fünf gleich fünf"
    );

    // Signed numeric ranges
    assert_eq!(
        norm.normalize("\u{2212}10\u{2013}\u{2212}5 °C", Language::De),
        "minus zehn bis minus fünf Grad Celsius"
    );
    assert_eq!(
        norm.normalize("-5\u{2013}10 °C", Language::De),
        "minus fünf bis zehn Grad Celsius"
    );

    // Spaced en-dash before number remains a pause comma, NOT a minus sign
    assert_eq!(
        norm.normalize("Ergebnis \u{2013} 93 % stimmten zu.", Language::De),
        "Ergebnis, dreiundneunzig Prozent stimmten zu."
    );
}

#[test]
fn language_independent_cleanup_and_language_dependent_numbers_across_all_languages() {
    let norm = Normalizer::default();

    // Language-independent cleanup (NBSP, narrow NBSP, thin/em spaces, soft hyphen, ZWSP,
    // Unicode hyphen, em-dash, math minus) works identically across all 6 languages,
    // while `21` and `-93 %` are expanded language-dependently.
    let cases = [
        (Language::De, "einundzwanzig", "minus dreiundneunzig Prozent"),
        (Language::En, "twenty one", "minus ninety three percent"),
        (Language::Es, "veintiuno", "menos noventa y tres por ciento"),
        (Language::Fr, "vingt et un", "moins quatre-vingt-treize pour cent"),
        (Language::It, "ventuno", "meno novantatré per cento"),
        (Language::Pt, "vinte e um", "menos noventa e três por cento"),
    ];

    for (lang, exp_21, exp_pct) in cases {
        let raw = "Test\u{00A0}21\u{202F}\u{2014}\u{2009}sub\u{00AD}word\u{200B}\u{2010}x\u{2003}y\u{00A0}\u{2212}93\u{202F}%";
        let out = norm.normalize(raw, lang);
        assert!(
            out.contains(exp_21),
            "expected '{exp_21}' for {lang:?}, got: {out}"
        );
        assert!(
            out.contains(exp_pct),
            "expected '{exp_pct}' for {lang:?}, got: {out}"
        );
        assert!(
            out.contains("subword-x y"),
            "expected unified invisible/space/hyphen cleanup for {lang:?}, got: {out}"
        );
        assert!(!out.contains('\u{00A0}'));
        assert!(!out.contains('\u{202F}'));
        assert!(!out.contains('\u{00AD}'));
        assert!(!out.contains('\u{200B}'));
    }
}

#[test]
fn spanish_failing_sentence_preserves_nfc_diacritics_and_tilde_n() {
    let norm = Normalizer::default();
    let nfc = "De manera que, al enterarme de la posibilidad de conseguir un líquido capaz de prolongar muchos años mi existencia, resolví dedicarme en cuerpo y alma a su fabricación.";
    // NFD decomposed form: i+\u{0301}, n+\u{0303}, i+\u{0301}, o+\u{0301}
    let nfd = "De manera que, al enterarme de la posibilidad de conseguir un li\u{0301}quido capaz de prolongar muchos an\u{0303}os mi existencia, resolvi\u{0301} dedicarme en cuerpo y alma a su fabricacio\u{0301}n.";

    let out_nfc = norm.normalize(nfc, Language::Es);
    let out_nfd = norm.normalize(nfd, Language::Es);

    assert_eq!(out_nfc, nfc);
    assert_eq!(out_nfd, nfc);
    assert!(out_nfd.contains("años"));
    assert!(!out_nfd.contains("anos"));
}

#[test]
fn ai_watermark_homoglyphs_and_variation_selectors_in_german_sentence() {
    let norm = Normalizer::default();
    let obfuscated = "Insight 1: Der K\u{03BF}ll\u{0430}\u{0440}\u{0455} des Lohn-\u{0391}rbeit\u{0455}-\u{039D}\u{0435}\u{0445}us und d\u{0456}\u{0435} Deflation \u{0397}ist\u{03BF}risch basierte d\u{0456}\u{0435} Ök\u{043E}n\u{03BF}mie auf d\u{0435}r \u{039A}napph\u{0435}\u{0456}t menschlich\u{0435}r \u{0410}rbeit\u{0455}z\u{0435}\u{0456}t.\u{FE07}";
    let expected = "Insight eins: Der Kollaps des Lohn-Arbeits-Nexus und die Deflation Historisch basierte die Ökonomie auf der Knappheit menschlicher Arbeitszeit.";

    let out = norm.normalize(obfuscated, Language::De);
    assert_eq!(out, expected);
    assert_zero_digits(obfuscated, &out, Language::De);
    assert!(!out.contains('\u{FE07}'));
    assert!(
        !out.chars().any(|c| ('\u{0370}'..='\u{052F}').contains(&c)),
        "Cyrillic/Greek char leaked: {out}"
    );
    assert_eq!(norm.normalize(&out, Language::De), out);
}

#[test]
fn homoglyphs_math_alphanumerics_ligatures_and_scientific_symbols_no_false_positives() {
    let norm = Normalizer::default();

    // Pure-homoglyph words in Latin context, mixed Greek+Cyrillic, and soft homoglyphs inside Latin words
    assert_eq!(norm.normalize("es ist \u{0455}\u{043E} gut", Language::De), "es ist so gut");
    assert_eq!(norm.normalize("\u{0395}-Mail", Language::De), "I-Meil");
    assert_eq!(norm.normalize("\u{0421}\u{041E}2", Language::De), "CO zwei");
    assert_eq!(norm.normalize("\u{0435}\u{0455}", Language::De), "es");
    assert_eq!(norm.normalize("\u{03B9}\u{0455}", Language::En), "is");
    assert_eq!(
        norm.normalize("\u{03BA}napph\u{0435}\u{0456}t \u{03C1}r\u{03BF}bl\u{0435}m \u{03C5}nd", Language::De),
        "knappheit problem und"
    );

    // Invisible watermark chars inside words (Variation Selectors, ZWSP, Tags)
    assert_eq!(
        norm.normalize("K\u{FE07}\u{03BF}ll\u{200B}\u{0430}\u{0440}\u{0455} Arb\u{E0100}eit Test\u{E0061}wort", Language::De),
        "Kollaps Arbeit Testwort"
    );

    // Invisible Hangul/Braille/Khmer fillers and rare line-break control chars
    assert_eq!(
        norm.normalize(
            "A\u{115F}\u{1160}B\u{17B4}\u{17B5}C\u{2800}D\u{3164}E\u{FFA0}F",
            Language::De
        ),
        "ABCDEF"
    );
    assert_eq!(
        norm.normalize("Zeile1\u{0085}Zeile2\u{000B}Zeile3\u{000C}Zeile4", Language::De),
        "Zeile eins\nZeile zwei\nZeile drei\nZeile vier"
    );

    // Punctuation & dash homoglyphs (Greek question mark, Armenian hyphen/full stop, slashes, quotes, fullwidth)
    assert_eq!(
        norm.normalize(
            "Lohn\u{058A}Ar\u{1806}beit\u{037E} Text\u{2E3A}Ende\u{2024} Test\u{01C3} Wert\u{FE56} 3\u{2044}4",
            Language::De
        ),
        "Lohn-Arbeit; Text, Ende. Test! Wert? drei Viertel"
    );
    assert_eq!(
        norm.normalize(
            "\u{2039}Hallo\u{203A} \u{201F}Welt\u{FF02} It\u{02B9}s ok\u{FF01}",
            Language::En
        ),
        "Hallo Welt It's ok!"
    );
    assert_eq!(
        norm.normalize("Eins\u{0589} zwei\u{FE50} drei\u{FF1F}", Language::De),
        "Eins: zwei, drei?"
    );

    // Mathematical Bold/Italic, Fullwidth alphanumerics, and PDF ligatures
    assert_eq!(
        norm.normalize("\u{1D408}\u{1D427}\u{1D42C}\u{1D422}\u{1D420}\u{1D421}\u{1D42D} \u{1D7CF}: \u{2212}\u{1D7D7}\u{1D7D1} %", Language::De),
        "Insight eins: minus dreiundneunzig Prozent"
    );
    assert_eq!(norm.normalize("ＡＢＣ １２", Language::De), "ABC zwölf");
    assert_eq!(norm.normalize("De\u{FB02}ation", Language::De), "Deflation");
    assert_eq!(norm.normalize("o\u{FB03}cial", Language::En), "official");

    // Zero false positives on genuine Russian, genuine Greek, and scientific/unit symbols
    assert_eq!(norm.normalize("Привет, со мной, как дела", Language::De), "Привет, со мной, как дела");
    assert_eq!(norm.normalize("Καλημέρα κόσμε", Language::De), "Καλημέρα κόσμε");
    assert_eq!(norm.normalize("5 µs", Language::De), "fünf Mikrosekunden");
    assert_eq!(norm.normalize("5 μs", Language::De), "fünf μs");
    assert_eq!(norm.normalize("10 Ω", Language::De), "zehn Ω");
    assert_eq!(norm.normalize("α-Strahlung", Language::De), "α-Strahlung");
    assert_eq!(norm.normalize("Frequenz ν", Language::De), "Frequenz ν");
    assert_eq!(norm.normalize("Dichte ρ", Language::De), "Dichte ρ");
    assert_eq!(norm.normalize("π", Language::De), "π");
}

#[test]
fn all_caps_lines_are_lowercased_after_homoglyph_folding_and_preserve_acronyms() {
    let norm = Normalizer::default();

    // Example 1: ALL-CAPS heading with "JETZT" (must NOT be spelled out as an acronym)
    assert_eq!(
        norm.normalize("PRAXIS-TEIL: WAS KANN EIN MENSCH JETZT TUN?", Language::De),
        "praxis-teil: was kann ein mensch jetzt tun?"
    );

    // Example 2: ALL-CAPS heading heavily obfuscated with Greek and Cyrillic homoglyphs
    assert_eq!(
        norm.normalize("ΕΗRLІCНЕ UΝЅΙСΗΕRНЕІТ UND ОFFΕΝΕ FRAGЕΝ", Language::De),
        "ehrliche unsicherheit und offene fragen"
    );

    // Multiline text: only the ALL-CAPS heading line is lowercased; prose stays untouched
    assert_eq!(
        norm.normalize(
            "PRAXIS-TEIL: WAS KANN EIN MENSCH JETZT TUN?\nHier folgt normaler Text.",
            Language::De
        ),
        "praxis-teil: was kann ein mensch jetzt tun?\nHier folgt normaler Text."
    );

    // Known acronyms inside an ALL-CAPS heading stay uppercase and are expanded/spelled as usual
    let ki_out = norm.normalize("WAS BEDEUTET KI HEUTE?", Language::De);
    assert!(
        ki_out.starts_with("was bedeutet "),
        "expected heading lowercased, got: {ki_out}"
    );
    assert!(
        ki_out.contains("Ka I"),
        "expected KI acronym preserved and spelled, got: {ki_out}"
    );

    // Single-word uppercase tokens and short standalone acronyms stay untouched
    assert_eq!(norm.normalize("ABCDEF", Language::De), "ABCDEF");
    assert_eq!(norm.normalize("PDF", Language::De), "Pe De Eff");

    // Embedded ALL-CAPS sentences in mixed-case lines (shouts, system messages)
    assert_eq!(
        norm.normalize(
            "Das Terminal blinkte. ZUGRIFF VERWEIGERT, BITTE JETZT PASSWORT EINGEBEN!",
            Language::De
        ),
        "Das Terminal blinkte. zugriff verweigert, bitte jetzt passwort eingeben!"
    );
    assert_eq!(
        norm.normalize("Er rief: „LAUFT SOFORT WEG, ES STÜRZT EIN!“", Language::De),
        "Er rief: lauft sofort weg, es stürzt ein!"
    );

    // Abbreviations and short acronym clusters in mixed-case lines stay untouched
    assert_eq!(
        norm.normalize("Er hat einen B. A. Abschluss.", Language::De),
        "Er hat einen B. A. Abschluss."
    );
    let usb_line = norm.normalize("Normaler Satz. WAS IST KI HEUTE?", Language::De);
    assert!(
        usb_line.starts_with("Normaler Satz. was ist ") && usb_line.contains("Ka I"),
        "expected embedded ALL-CAPS sentence lowercased with KI preserved, got: {usb_line}"
    );
}
