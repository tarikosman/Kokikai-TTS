use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineKind {
    Kokoro,
    PocketTts,
}

impl EngineKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kokoro => "kokoro",
            Self::PocketTts => "pocket_tts",
        }
    }
}

/// Precision / quantization variant for multilingual Kokoro-82M ONNX models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelPrecision {
    Q8,
    Fp16,
}

impl Default for ModelPrecision {
    fn default() -> Self {
        Self::Q8
    }
}

impl ModelPrecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Q8 => "q8",
            Self::Fp16 => "fp16",
        }
    }

    pub fn from_str_lossy(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "fp16" | "f16" => Self::Fp16,
            _ => Self::Q8,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ModelFileSpec {
    pub filename: &'static str,
    pub url: &'static str,
    pub approx_size_bytes: u64,
}

/// Logical model bundle required to synthesize a voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelPackId {
    KokoroV1Multilingual,
    KokoroDeAnnaQ8,
    KokoroDeVictoriaInt8,
    KokoroDeKerstin,
    KokoroDeMartin,
    PocketEn,
    PocketDe,
    PocketFr,
    PocketEs,
    PocketIt,
    PocketPt,
}

macro_rules! kevin_onnx_url {
    ($hf_dir:literal, $file:literal) => {
        concat!(
            "https://huggingface.co/KevinAHM/pocket-tts-onnx/resolve/58a6d00cf13d239b6748cb0769f35c580a8f606c/onnx/",
            $hf_dir,
            "/",
            $file
        )
    };
}

macro_rules! pocket_bundle_files {
    ($hf_dir:literal) => {
        pocket_bundle_files!($hf_dir, 24_381, 59_837, 16_388_384, 76_341_079)
    };
    ($hf_dir:literal, $bundle_bytes:expr, $tok_bytes:expr, $cond_bytes:expr, $main_bytes:expr) => {
        vec![
            ModelFileSpec {
                filename: "bundle.json",
                url: kevin_onnx_url!($hf_dir, "bundle.json"),
                approx_size_bytes: $bundle_bytes,
            },
            ModelFileSpec {
                filename: "tokenizer.model",
                url: kevin_onnx_url!($hf_dir, "tokenizer.model"),
                approx_size_bytes: $tok_bytes,
            },
            ModelFileSpec {
                filename: "text_conditioner.onnx",
                url: kevin_onnx_url!($hf_dir, "text_conditioner.onnx"),
                approx_size_bytes: $cond_bytes,
            },
            ModelFileSpec {
                filename: "flow_lm_main_int8.onnx",
                url: kevin_onnx_url!($hf_dir, "flow_lm_main_int8.onnx"),
                approx_size_bytes: $main_bytes,
            },
            ModelFileSpec {
                filename: "flow_lm_flow_int8.onnx",
                url: kevin_onnx_url!($hf_dir, "flow_lm_flow_int8.onnx"),
                approx_size_bytes: 9_962_530,
            },
            ModelFileSpec {
                filename: "mimi_decoder_int8.onnx",
                url: kevin_onnx_url!($hf_dir, "mimi_decoder_int8.onnx"),
                approx_size_bytes: 22_684_077,
            },
        ]
    };
}

impl ModelPackId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::KokoroV1Multilingual => "kokoro_v1_multilingual",
            Self::KokoroDeAnnaQ8 => "kokoro_de_anna_q8",
            Self::KokoroDeVictoriaInt8 => "kokoro_de_victoria_int8",
            Self::KokoroDeKerstin => "kokoro_de_kerstin",
            Self::KokoroDeMartin => "kokoro_de_martin",
            Self::PocketEn => "pocket_en",
            Self::PocketDe => "pocket_de",
            Self::PocketFr => "pocket_fr",
            Self::PocketEs => "pocket_es",
            Self::PocketIt => "pocket_it",
            Self::PocketPt => "pocket_pt",
        }
    }

    pub fn engine(self) -> EngineKind {
        match self {
            Self::PocketEn
            | Self::PocketDe
            | Self::PocketFr
            | Self::PocketEs
            | Self::PocketIt
            | Self::PocketPt => EngineKind::PocketTts,
            _ => EngineKind::Kokoro,
        }
    }

    pub fn is_multi_file_bundle(self) -> bool {
        matches!(self.engine(), EngineKind::PocketTts)
    }

    pub fn supports_precision(self) -> bool {
        matches!(self, Self::KokoroV1Multilingual)
    }

    pub fn is_quantized(self, precision: ModelPrecision) -> bool {
        match self {
            Self::KokoroV1Multilingual => matches!(precision, ModelPrecision::Q8),
            Self::KokoroDeAnnaQ8
            | Self::KokoroDeVictoriaInt8
            | Self::PocketEn
            | Self::PocketDe
            | Self::PocketFr
            | Self::PocketEs
            | Self::PocketIt
            | Self::PocketPt => true,
            Self::KokoroDeKerstin | Self::KokoroDeMartin => false,
        }
    }

    pub fn model_filename(self, precision: ModelPrecision) -> &'static str {
        match (self, precision) {
            (Self::KokoroV1Multilingual, ModelPrecision::Q8) => "kokoro_v1_q8.onnx",
            (Self::KokoroV1Multilingual, ModelPrecision::Fp16) => "kokoro_v1_fp16.onnx",
            (Self::KokoroDeAnnaQ8, _) => "kokoro_de_anna_q8.onnx",
            (Self::KokoroDeVictoriaInt8, _) => "kokoro_de_victoria_int8.onnx",
            (Self::KokoroDeKerstin, _) => "kokoro_de_kerstin.onnx",
            (Self::KokoroDeMartin, _) => "kokoro_de_martin.onnx",
            (Self::PocketEn, _) => "pocket_en",
            (Self::PocketDe, _) => "pocket_de",
            (Self::PocketFr, _) => "pocket_fr",
            (Self::PocketEs, _) => "pocket_es",
            (Self::PocketIt, _) => "pocket_it",
            (Self::PocketPt, _) => "pocket_pt",
        }
    }

    pub fn download_url(self, precision: ModelPrecision) -> &'static str {
        match (self, precision) {
            (Self::KokoroV1Multilingual, ModelPrecision::Q8) => {
                "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/onnx/model_quantized.onnx"
            }
            (Self::KokoroV1Multilingual, ModelPrecision::Fp16) => {
                "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/onnx/model_fp16.onnx"
            }
            (Self::KokoroDeAnnaQ8, _) => {
                "https://huggingface.co/ovas10/kokoro-82m-german-onnx/resolve/main/onnx/model_quantized.onnx"
            }
            (Self::KokoroDeVictoriaInt8, _) => {
                "https://huggingface.co/Benjamin-Wegener/kokoro-german-victoria-onnx-int8/resolve/main/model.int8.onnx"
            }
            (Self::KokoroDeKerstin, _) => {
                "https://huggingface.co/crane-local-ai/Kokoro-82M-v1.0-German-ONNX/resolve/main/onnx/model.onnx"
            }
            (Self::KokoroDeMartin, _) => {
                "https://huggingface.co/Godelaune/Kokoro-82M-ONNX-German-Martin/resolve/main/kokoro-martin.onnx"
            }
            (Self::PocketEn, _) => kevin_onnx_url!("english_2026-04", "bundle.json"),
            (Self::PocketDe, _) => kevin_onnx_url!("german", "bundle.json"),
            (Self::PocketFr, _) => kevin_onnx_url!("french_24l", "bundle.json"),
            (Self::PocketEs, _) => kevin_onnx_url!("spanish", "bundle.json"),
            (Self::PocketIt, _) => kevin_onnx_url!("italian", "bundle.json"),
            (Self::PocketPt, _) => kevin_onnx_url!("portuguese", "bundle.json"),
        }
    }

    pub fn bundle_files(self, precision: ModelPrecision) -> Vec<ModelFileSpec> {
        match self {
            Self::PocketEn => pocket_bundle_files!("english_2026-04"),
            Self::PocketDe => pocket_bundle_files!("german"),
            Self::PocketFr => {
                pocket_bundle_files!("french_24l", 42_235, 60_173, 16_388_344, 305_144_125)
            }
            Self::PocketEs => pocket_bundle_files!("spanish"),
            Self::PocketIt => pocket_bundle_files!("italian"),
            Self::PocketPt => pocket_bundle_files!("portuguese"),
            _ => vec![ModelFileSpec {
                filename: self.model_filename(precision),
                url: self.download_url(precision),
                approx_size_bytes: self.approx_size_bytes(precision),
            }],
        }
    }

    pub fn approx_size_bytes(self, precision: ModelPrecision) -> u64 {
        match (self, precision) {
            (Self::KokoroV1Multilingual, ModelPrecision::Q8) => 92_361_116,
            (Self::KokoroV1Multilingual, ModelPrecision::Fp16) => 163_234_740,
            (Self::KokoroDeAnnaQ8, _) => 92_737_288,
            (Self::KokoroDeVictoriaInt8, _) => 114_163_026,
            (Self::KokoroDeKerstin, _) => 336_987_079,
            (Self::KokoroDeMartin, _) => 325_512_630,
            (Self::PocketFr, _) => 354_281_484,
            (Self::PocketEn | Self::PocketDe | Self::PocketEs | Self::PocketIt | Self::PocketPt, _) => {
                125_460_288
            }
        }
    }

    pub fn display_name(self, precision: ModelPrecision) -> &'static str {
        match (self, precision) {
            (Self::KokoroV1Multilingual, ModelPrecision::Q8) => "Kokoro-82M v1.0 Multilingual (Q8)",
            (Self::KokoroV1Multilingual, ModelPrecision::Fp16) => "Kokoro-82M v1.0 Multilingual (FP16)",
            (Self::KokoroDeAnnaQ8, _) => "Kokoro-82M Deutsch (Q8 • Schnell)",
            (Self::KokoroDeVictoriaInt8, _) => "Kokoro-82M Deutsch (INT8 • Schnell)",
            (Self::KokoroDeKerstin, _) => "Kokoro-82M Deutsch (Kerstin • FP32, langsam)",
            (Self::KokoroDeMartin, _) => "Kokoro-82M Deutsch (Martin • FP32, langsam)",
            (Self::PocketEn, _) => "Kyutai Pocket TTS (English INT8 Streaming)",
            (Self::PocketDe, _) => "Kyutai Pocket TTS (Deutsch INT8 Streaming)",
            (Self::PocketFr, _) => "Kyutai Pocket TTS (Français 24L INT8)",
            (Self::PocketEs, _) => "Kyutai Pocket TTS (Español INT8 Streaming)",
            (Self::PocketIt, _) => "Kyutai Pocket TTS (Italiano INT8 Streaming)",
            (Self::PocketPt, _) => "Kyutai Pocket TTS (Português INT8 Streaming)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceFormat {
    RawBinF32,
    NpzFirstNpy,
    SafetensorsVoiceState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Female,
    Male,
}

/// Static specification of a downloadable TTS voice (Kokoro-82M or Kyutai Pocket TTS).
#[derive(Debug, Clone, Serialize)]
pub struct VoiceSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub engine: EngineKind,
    pub language_code: &'static str,
    pub language_label: &'static str,
    pub iso3_lang: &'static str,
    pub iso3_country: &'static str,
    pub gender: Gender,
    pub espeak_voice: &'static str,
    pub model_pack: ModelPackId,
    pub voice_url: &'static str,
    pub voice_filename: &'static str,
    pub voice_format: VoiceFormat,
    pub voice_size_bytes: u64,
}

impl VoiceSpec {
    pub fn android_locale_tag(&self) -> String {
        format!("{}-{}", self.iso3_lang, self.iso3_country)
    }

    /// Strictly ASCII-alphanumeric variant identifier (without `-` or `_`) so Android's
    /// `TtsEngines.parseLocaleString` (`split.length <= 3`) exposes each voice in System TTS Settings.
    pub fn android_variant(&self) -> String {
        let mut out = String::new();
        let skip = match self.engine {
            EngineKind::PocketTts => 2,
            EngineKind::Kokoro => 1,
        };
        for word in self.id.split('_').skip(skip) {
            let mut chars = word.chars();
            if let Some(first) = chars.next() {
                out.push(first.to_ascii_uppercase());
                out.push_str(chars.as_str());
            }
        }
        match self.engine {
            EngineKind::PocketTts => out.push_str("Pocket"),
            EngineKind::Kokoro => out.push_str("Kokoro"),
        }
        out
    }

    pub fn android_voice_locale_tag(&self) -> String {
        format!(
            "{}-{}-{}",
            self.iso3_lang,
            self.iso3_country,
            self.android_variant()
        )
    }
}

/// Android TextToSpeech.LANG_* return codes.
pub const LANG_COUNTRY_VAR_AVAILABLE: i32 = 2;
pub const LANG_COUNTRY_AVAILABLE: i32 = 1;
pub const LANG_AVAILABLE: i32 = 0;
pub const LANG_MISSING_DATA: i32 = -1;
pub const LANG_NOT_SUPPORTED: i32 = -2;

/// Macro for concise, verified Kokoro v1.0 voice definitions.
macro_rules! v1_voice {
    ($id:literal, $name:literal, $bcp47:literal, $label:literal, $iso_l:literal, $iso_c:literal, $gender:ident, $espeak:literal) => {
        VoiceSpec {
            id: $id,
            display_name: $name,
            engine: EngineKind::Kokoro,
            language_code: $bcp47,
            language_label: $label,
            iso3_lang: $iso_l,
            iso3_country: $iso_c,
            gender: Gender::$gender,
            espeak_voice: $espeak,
            model_pack: ModelPackId::KokoroV1Multilingual,
            voice_url: concat!(
                "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/voices/",
                $id,
                ".bin"
            ),
            voice_filename: concat!($id, ".bin"),
            voice_format: VoiceFormat::RawBinF32,
            voice_size_bytes: 522_240,
        }
    };
}

/// Macro for concise, verified Kyutai Pocket TTS voice definitions.
/// Both the HuggingFace voices repo and KevinAHM ONNX repo are pinned to verified matching revisions.
macro_rules! pocket_voice {
    ($id:literal, $name:literal, $bcp47:literal, $label:literal, $iso_l:literal, $iso_c:literal, $gender:ident, $pack:ident, $hf_lang:literal, $emb:literal, $bytes:expr) => {
        VoiceSpec {
            id: $id,
            display_name: $name,
            engine: EngineKind::PocketTts,
            language_code: $bcp47,
            language_label: $label,
            iso3_lang: $iso_l,
            iso3_country: $iso_c,
            gender: Gender::$gender,
            espeak_voice: "",
            model_pack: ModelPackId::$pack,
            voice_url: concat!(
                "https://huggingface.co/kyutai/pocket-tts-without-voice-cloning/resolve/e041936c75475d350b405bc870bcf7c22da4e9e6/languages/",
                $hf_lang,
                "/embeddings/",
                $emb,
                ".safetensors"
            ),
            voice_filename: concat!($id, ".safetensors"),
            voice_format: VoiceFormat::SafetensorsVoiceState,
            voice_size_bytes: $bytes,
        }
    };
}

/// Complete catalog of supported voices across Kyutai Pocket TTS (streaming INT8) and Kokoro-82M.
pub static VOICE_CATALOG: &[VoiceSpec] = &[
    // --- Kyutai Pocket TTS: Deutsch (de-DE) ---
    pocket_voice!("pk_de_juergen", "Jürgen (Pocket DE)", "de-DE", "Deutsch (DE)", "deu", "DEU", Male, PocketDe, "german", "juergen", 6_243_576),
    // --- Kyutai Pocket TTS: English (en-US) — 21 official native English voices ---
    pocket_voice!("pk_en_alba", "Alba (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "alba", 6_194_424),
    pocket_voice!("pk_en_anna", "Anna (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "anna", 7_816_440),
    pocket_voice!("pk_en_cosette", "Cosette (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "cosette", 6_194_424),
    pocket_voice!("pk_en_marius", "Marius (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "marius", 6_194_424),
    pocket_voice!("pk_en_javert", "Javert (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "javert", 6_194_424),
    pocket_voice!("pk_en_jane", "Jane (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "jane", 7_374_072),
    pocket_voice!("pk_en_george", "George (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "george", 6_243_576),
    pocket_voice!("pk_en_fantine", "Fantine (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "fantine", 6_538_488),
    pocket_voice!("pk_en_jean", "Jean (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "jean", 6_194_424),
    pocket_voice!("pk_en_vera", "Vera (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "vera", 6_735_096),
    pocket_voice!("pk_en_charles", "Charles (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "charles", 6_194_424),
    pocket_voice!("pk_en_michael", "Michael (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "michael", 7_275_768),
    pocket_voice!("pk_en_paul", "Paul (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "paul", 6_980_856),
    pocket_voice!("pk_en_mary", "Mary (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "mary", 6_194_424),
    pocket_voice!("pk_en_eve", "Eve (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "eve", 6_538_488),
    pocket_voice!("pk_en_azelma", "Azelma (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "azelma", 7_963_896),
    pocket_voice!("pk_en_eponine", "Eponine (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "eponine", 6_931_704),
    pocket_voice!("pk_en_bill_boerst", "Bill Boerst (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "bill_boerst", 6_735_096),
    pocket_voice!("pk_en_caro_davy", "Caro Davy (Pocket EN)", "en-US", "English (US)", "eng", "USA", Female, PocketEn, "english_2026-04", "caro_davy", 5_260_536),
    pocket_voice!("pk_en_peter_yearsley", "Peter Yearsley (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "peter_yearsley", 3_736_816),
    pocket_voice!("pk_en_stuart_bell", "Stuart Bell (Pocket EN)", "en-US", "English (US)", "eng", "USA", Male, PocketEn, "english_2026-04", "stuart_bell", 5_260_536),
    // --- Kyutai Pocket TTS: Français / Italiano / Español / Português ---
    pocket_voice!("pk_fr_estelle", "Estelle (Pocket FR • 24L)", "fr-FR", "Français", "fra", "FRA", Female, PocketFr, "french_24l", "estelle", 33_035_296),
    pocket_voice!("pk_it_giovanni", "Giovanni (Pocket IT)", "it-IT", "Italiano", "ita", "ITA", Male, PocketIt, "italian", "giovanni", 4_621_552),
    pocket_voice!("pk_es_lola", "Lola (Pocket ES)", "es-ES", "Español", "spa", "ESP", Female, PocketEs, "spanish", "lola", 5_948_664),
    pocket_voice!("pk_pt_rafael", "Rafael (Pocket PT)", "pt-BR", "Português (BR)", "por", "BRA", Male, PocketPt, "portuguese", "rafael", 6_194_424),
    // --- Kokoro-82M: Deutsch (fast quantized INT8/Q8 models first, FP32 fine-tunes below) ---
    VoiceSpec {
        id: "df_anna",
        display_name: "Anna (Deutsch • Schnell Q8)",
        engine: EngineKind::Kokoro,
        language_code: "de-DE",
        language_label: "Deutsch (DE)",
        iso3_lang: "deu",
        iso3_country: "DEU",
        gender: Gender::Female,
        espeak_voice: "de",
        model_pack: ModelPackId::KokoroDeAnnaQ8,
        voice_url: "https://huggingface.co/ovas10/kokoro-82m-german-onnx/resolve/main/voices/df_anna.bin",
        voice_filename: "df_anna.bin",
        voice_format: VoiceFormat::RawBinF32,
        voice_size_bytes: 522_240,
    },
    VoiceSpec {
        id: "df_victoria",
        display_name: "Victoria (Deutsch • Schnell INT8)",
        engine: EngineKind::Kokoro,
        language_code: "de-DE",
        language_label: "Deutsch (DE)",
        iso3_lang: "deu",
        iso3_country: "DEU",
        gender: Gender::Female,
        espeak_voice: "de",
        model_pack: ModelPackId::KokoroDeVictoriaInt8,
        voice_url: "https://huggingface.co/Benjamin-Wegener/kokoro-german-victoria-onnx-int8/resolve/main/voices.bin",
        voice_filename: "df_victoria.bin",
        voice_format: VoiceFormat::RawBinF32,
        voice_size_bytes: 522_240,
    },
    VoiceSpec {
        id: "df_kerstin",
        display_name: "Kerstin (Deutsch • FP32)",
        engine: EngineKind::Kokoro,
        language_code: "de-DE",
        language_label: "Deutsch (DE)",
        iso3_lang: "deu",
        iso3_country: "DEU",
        gender: Gender::Female,
        espeak_voice: "de",
        model_pack: ModelPackId::KokoroDeKerstin,
        voice_url: "https://huggingface.co/crane-local-ai/Kokoro-82M-v1.0-German-ONNX/resolve/main/voices/df_kerstin.bin",
        voice_filename: "df_kerstin.bin",
        voice_format: VoiceFormat::RawBinF32,
        voice_size_bytes: 522_240,
    },
    VoiceSpec {
        id: "dm_martin",
        display_name: "Martin (Deutsch • FP32)",
        engine: EngineKind::Kokoro,
        language_code: "de-DE",
        language_label: "Deutsch (DE)",
        iso3_lang: "deu",
        iso3_country: "DEU",
        gender: Gender::Male,
        espeak_voice: "de",
        model_pack: ModelPackId::KokoroDeMartin,
        voice_url: "https://huggingface.co/Godelaune/Kokoro-82M-ONNX-German-Martin/resolve/main/voices-martin.npz",
        voice_filename: "dm_martin.npz",
        voice_format: VoiceFormat::NpzFirstNpy,
        voice_size_bytes: 522_506,
    },
    // --- English (US) ---
    v1_voice!("af_heart", "Heart (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_bella", "Bella (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_alloy", "Alloy (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_aoede", "Aoede (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_jessica", "Jessica (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_kore", "Kore (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_nicole", "Nicole (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_nova", "Nova (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_river", "River (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_sarah", "Sarah (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("af_sky", "Sky (US)", "en-US", "English (US)", "eng", "USA", Female, "en-us"),
    v1_voice!("am_adam", "Adam (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    v1_voice!("am_echo", "Echo (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    v1_voice!("am_eric", "Eric (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    v1_voice!("am_fenrir", "Fenrir (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    v1_voice!("am_liam", "Liam (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    v1_voice!("am_michael", "Michael (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    v1_voice!("am_onyx", "Onyx (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    v1_voice!("am_puck", "Puck (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    v1_voice!("am_santa", "Santa (US)", "en-US", "English (US)", "eng", "USA", Male, "en-us"),
    // --- English (UK) ---
    v1_voice!("bf_emma", "Emma (UK)", "en-GB", "English (UK)", "eng", "GBR", Female, "en-gb"),
    v1_voice!("bf_alice", "Alice (UK)", "en-GB", "English (UK)", "eng", "GBR", Female, "en-gb"),
    v1_voice!("bf_isabella", "Isabella (UK)", "en-GB", "English (UK)", "eng", "GBR", Female, "en-gb"),
    v1_voice!("bf_lily", "Lily (UK)", "en-GB", "English (UK)", "eng", "GBR", Female, "en-gb"),
    v1_voice!("bm_daniel", "Daniel (UK)", "en-GB", "English (UK)", "eng", "GBR", Male, "en-gb"),
    v1_voice!("bm_fable", "Fable (UK)", "en-GB", "English (UK)", "eng", "GBR", Male, "en-gb"),
    v1_voice!("bm_george", "George (UK)", "en-GB", "English (UK)", "eng", "GBR", Male, "en-gb"),
    v1_voice!("bm_lewis", "Lewis (UK)", "en-GB", "English (UK)", "eng", "GBR", Male, "en-gb"),
    // --- Spanish ---
    v1_voice!("ef_dora", "Dora (ES)", "es-ES", "Español", "spa", "ESP", Female, "es"),
    v1_voice!("em_alex", "Alex (ES)", "es-ES", "Español", "spa", "ESP", Male, "es"),
    v1_voice!("em_santa", "Santa (ES)", "es-ES", "Español", "spa", "ESP", Male, "es"),
    // --- French ---
    v1_voice!("ff_siwis", "Siwis (FR)", "fr-FR", "Français", "fra", "FRA", Female, "fr-fr"),
    // --- Italian ---
    v1_voice!("if_sara", "Sara (IT)", "it-IT", "Italiano", "ita", "ITA", Female, "it"),
    v1_voice!("im_nicola", "Nicola (IT)", "it-IT", "Italiano", "ita", "ITA", Male, "it"),
    // --- Portuguese (Brazil) ---
    v1_voice!("pf_dora", "Dora (PT-BR)", "pt-BR", "Português (BR)", "por", "BRA", Female, "pt-br"),
    v1_voice!("pm_alex", "Alex (PT-BR)", "pt-BR", "Português (BR)", "por", "BRA", Male, "pt-br"),
    v1_voice!("pm_santa", "Santa (PT-BR)", "pt-BR", "Português (BR)", "por", "BRA", Male, "pt-br"),
    // --- Hindi ---
    v1_voice!("hf_alpha", "Alpha (HI)", "hi-IN", "हिन्दी", "hin", "IND", Female, "hi"),
    v1_voice!("hf_beta", "Beta (HI)", "hi-IN", "हिन्दी", "hin", "IND", Female, "hi"),
    v1_voice!("hm_omega", "Omega (HI)", "hi-IN", "हिन्दी", "hin", "IND", Male, "hi"),
    v1_voice!("hm_psi", "Psi (HI)", "hi-IN", "हिन्दी", "hin", "IND", Male, "hi"),
    // --- Japanese ---
    v1_voice!("jf_alpha", "Alpha (JA)", "ja-JP", "日本語", "jpn", "JPN", Female, "ja"),
    v1_voice!("jf_gongitsune", "Gongitsune (JA)", "ja-JP", "日本語", "jpn", "JPN", Female, "ja"),
    v1_voice!("jf_nezumi", "Nezumi (JA)", "ja-JP", "日本語", "jpn", "JPN", Female, "ja"),
    v1_voice!("jf_tebukuro", "Tebukuro (JA)", "ja-JP", "日本語", "jpn", "JPN", Female, "ja"),
    v1_voice!("jm_kumo", "Kumo (JA)", "ja-JP", "日本語", "jpn", "JPN", Male, "ja"),
    // --- Mandarin Chinese ---
    v1_voice!("zf_xiaobei", "Xiaobei (ZH)", "zh-CN", "中文", "zho", "CHN", Female, "cmn"),
    v1_voice!("zf_xiaoni", "Xiaoni (ZH)", "zh-CN", "中文", "zho", "CHN", Female, "cmn"),
    v1_voice!("zf_xiaoxiao", "Xiaoxiao (ZH)", "zh-CN", "中文", "zho", "CHN", Female, "cmn"),
    v1_voice!("zf_xiaoyi", "Xiaoyi (ZH)", "zh-CN", "中文", "zho", "CHN", Female, "cmn"),
    v1_voice!("zm_yunjian", "Yunjian (ZH)", "zh-CN", "中文", "zho", "CHN", Male, "cmn"),
    v1_voice!("zm_yunxi", "Yunxi (ZH)", "zh-CN", "中文", "zho", "CHN", Male, "cmn"),
    v1_voice!("zm_yunxia", "Yunxia (ZH)", "zh-CN", "中文", "zho", "CHN", Male, "cmn"),
    v1_voice!("zm_yunyang", "Yunyang (ZH)", "zh-CN", "中文", "zho", "CHN", Male, "cmn"),
];

pub fn find_voice(voice_id: &str) -> Option<&'static VoiceSpec> {
    VOICE_CATALOG.iter().find(|v| v.id == voice_id)
}

/// Resolve either an internal voice ID (`pk_en_alba`) or an Android locale variant (`AlbaPocket`),
/// prioritizing matches that agree with the requested `lang` and `country`.
pub fn find_voice_by_id_or_variant(
    key: &str,
    lang: &str,
    country: &str,
) -> Option<&'static VoiceSpec> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = find_voice(trimmed) {
        return Some(exact);
    }

    let norm_l = normalize_lang(lang);
    let norm_c = normalize_country(country);

    if !norm_l.is_empty() && !norm_c.is_empty() {
        if let Some(v) = VOICE_CATALOG.iter().find(|v| {
            v.iso3_lang == norm_l
                && v.iso3_country == norm_c
                && v.android_variant().eq_ignore_ascii_case(trimmed)
        }) {
            return Some(v);
        }
    }
    if !norm_l.is_empty() {
        if let Some(v) = VOICE_CATALOG
            .iter()
            .find(|v| v.iso3_lang == norm_l && v.android_variant().eq_ignore_ascii_case(trimmed))
        {
            return Some(v);
        }
    }
    VOICE_CATALOG
        .iter()
        .find(|v| v.android_variant().eq_ignore_ascii_case(trimmed))
}

/// Normalize ISO-639-1 or ISO-639-2/3 language code to our canonical ISO-639-2/3 code.
pub fn normalize_lang(lang: &str) -> &'static str {
    match lang.trim().to_ascii_lowercase().as_str() {
        "de" | "deu" | "ger" => "deu",
        "en" | "eng" => "eng",
        "es" | "spa" => "spa",
        "fr" | "fra" | "fre" => "fra",
        "it" | "ita" => "ita",
        "pt" | "por" => "por",
        "hi" | "hin" => "hin",
        "ja" | "jpn" => "jpn",
        "zh" | "zho" | "chi" | "cmn" => "zho",
        _ => "",
    }
}

/// Normalize ISO-3166-1 alpha-2 or alpha-3 country code to alpha-3.
pub fn normalize_country(country: &str) -> &'static str {
    match country.trim().to_ascii_uppercase().as_str() {
        "DE" | "DEU" | "AT" | "AUT" | "CH" | "CHE" => "DEU",
        "US" | "USA" => "USA",
        "GB" | "GBR" | "UK" => "GBR",
        "ES" | "ESP" => "ESP",
        "FR" | "FRA" => "FRA",
        "IT" | "ITA" => "ITA",
        "BR" | "BRA" => "BRA",
        "IN" | "IND" => "IND",
        "JP" | "JPN" => "JPN",
        "CN" | "CHN" => "CHN",
        _ => "",
    }
}

/// Checks if a language/country pair is supported by the catalog at all, and whether
/// exact country matches exist.
pub fn is_locale_supported(lang: &str, country: &str) -> Option<i32> {
    let norm_l = normalize_lang(lang);
    if norm_l.is_empty() {
        return None;
    }
    let norm_c = normalize_country(country);
    let any_lang = VOICE_CATALOG.iter().any(|v| v.iso3_lang == norm_l);
    if !any_lang {
        return None;
    }
    if !norm_c.is_empty()
        && VOICE_CATALOG
            .iter()
            .any(|v| v.iso3_lang == norm_l && v.iso3_country == norm_c)
    {
        Some(LANG_COUNTRY_AVAILABLE)
    } else {
        Some(LANG_AVAILABLE)
    }
}

/// Distinct supported Android locale tags (`eng-USA`, `deu-DEU`, ...).
pub fn all_android_locales() -> Vec<String> {
    let mut locales = Vec::new();
    for voice in VOICE_CATALOG {
        let tag = voice.android_locale_tag();
        if !locales.contains(&tag) {
            locales.push(tag);
        }
    }
    locales
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_has_unique_ids_and_all_languages() {
        let mut ids = HashSet::new();
        let mut langs = HashSet::new();
        for v in VOICE_CATALOG {
            assert!(ids.insert(v.id), "duplicate voice id {}", v.id);
            langs.insert(v.language_code);
        }
        assert!(VOICE_CATALOG.len() >= 56);
        assert!(langs.contains("de-DE"));
        assert!(langs.contains("en-US"));
        assert!(langs.contains("en-GB"));
        assert!(langs.contains("es-ES"));
        assert!(langs.contains("fr-FR"));
        assert!(langs.contains("it-IT"));
        assert!(langs.contains("pt-BR"));
        assert!(langs.contains("hi-IN"));
        assert!(langs.contains("ja-JP"));
        assert!(langs.contains("zh-CN"));
    }

    #[test]
    fn locale_normalization_handles_iso2_and_iso3() {
        assert_eq!(normalize_lang("de"), "deu");
        assert_eq!(normalize_lang("DEU"), "deu");
        assert_eq!(normalize_lang("en"), "eng");
        assert_eq!(normalize_country("DE"), "DEU");
        assert_eq!(normalize_country("US"), "USA");
        assert_eq!(is_locale_supported("deu", "DEU"), Some(LANG_COUNTRY_AVAILABLE));
        assert_eq!(is_locale_supported("eng", ""), Some(LANG_AVAILABLE));
        assert_eq!(is_locale_supported("xx", "YY"), None);
    }

    #[test]
    fn pocket_voices_match_native_languages_and_pinned_revisions() {
        let pocket: Vec<&VoiceSpec> = VOICE_CATALOG
            .iter()
            .filter(|v| v.engine == EngineKind::PocketTts)
            .collect();
        assert_eq!(pocket.len(), 26);

        assert_eq!(find_voice("pk_en_anna").unwrap().language_code, "en-US");
        assert_eq!(find_voice("pk_de_juergen").unwrap().language_code, "de-DE");
        assert_eq!(find_voice("pk_fr_estelle").unwrap().language_code, "fr-FR");
        assert_eq!(find_voice("pk_it_giovanni").unwrap().language_code, "it-IT");
        assert_eq!(find_voice("pk_es_lola").unwrap().language_code, "es-ES");
        assert_eq!(find_voice("pk_pt_rafael").unwrap().language_code, "pt-BR");

        for v in pocket {
            assert!(
                v.voice_url
                    .contains("e041936c75475d350b405bc870bcf7c22da4e9e6"),
                "unpinned voice url for {}",
                v.id
            );
            let files = v.model_pack.bundle_files(ModelPrecision::Q8);
            let sum: u64 = files.iter().map(|f| f.approx_size_bytes).sum();
            assert_eq!(
                sum,
                v.model_pack.approx_size_bytes(ModelPrecision::Q8),
                "size sum mismatch for {:?}",
                v.model_pack
            );
            for f in files {
                assert!(
                    f.url
                        .contains("58a6d00cf13d239b6748cb0769f35c580a8f606c"),
                    "unpinned bundle url for {} ({})",
                    v.id,
                    f.filename
                );
            }
        }
    }

    #[test]
    fn android_variants_are_alphanumeric_unique_and_resolvable() {
        let mut keys = HashSet::new();
        for v in VOICE_CATALOG {
            let var = v.android_variant();
            assert!(!var.is_empty(), "empty variant for {}", v.id);
            assert!(
                var.chars().all(|c| c.is_ascii_alphanumeric()),
                "non-alphanumeric variant '{}' for {}",
                var,
                v.id
            );
            assert!(
                keys.insert((v.iso3_lang, v.iso3_country, var.clone())),
                "duplicate locale+variant ({}-{}-{}) for {}",
                v.iso3_lang,
                v.iso3_country,
                var,
                v.id
            );
        }

        assert_eq!(
            find_voice_by_id_or_variant("AlbaPocket", "eng", "USA")
                .unwrap()
                .id,
            "pk_en_alba"
        );
        assert_eq!(
            find_voice_by_id_or_variant("JuergenPocket", "deu", "DEU")
                .unwrap()
                .id,
            "pk_de_juergen"
        );
        assert_eq!(
            find_voice_by_id_or_variant("HeartKokoro", "en", "US")
                .unwrap()
                .id,
            "af_heart"
        );
        assert_eq!(
            find_voice("pk_de_juergen").unwrap().android_voice_locale_tag(),
            "deu-DEU-JuergenPocket"
        );
    }
}
