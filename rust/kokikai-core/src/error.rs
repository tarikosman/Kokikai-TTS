use thiserror::Error;

/// Errors returned by the Kokikai TTS core runtime.
#[derive(Debug, Error)]
pub enum TtsError {
    #[error("Unknown voice id: {0}")]
    UnknownVoice(String),

    #[error("Voice '{0}' is not installed locally")]
    VoiceNotInstalled(String),

    #[error("Model pack for voice '{0}' is missing")]
    ModelMissing(String),

    #[error("Download cancelled for '{0}'")]
    DownloadCancelled(String),

    #[error("Download failed for {url}: {reason}")]
    DownloadFailed { url: String, reason: String },

    #[error("Invalid voice embedding file '{path}': {reason}")]
    InvalidVoiceFile { path: String, reason: String },

    #[error("Phonemizer error: {0}")]
    Phonemizer(String),

    #[error("ONNX Runtime error: {0}")]
    Onnx(String),

    #[error("Lexicon error: {0}")]
    Lexicon(String),

    #[error("Synthesis cancelled")]
    SynthesisCancelled,

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, TtsError>;
