use libloading::Library;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::path::Path;
use std::sync::Mutex;

use crate::error::{Result, TtsError};

const AUDIO_OUTPUT_SYNCHRONOUS: c_int = 2;
const ESPEAK_INITIALIZE_DONT_EXIT: c_int = 0x8000;
const ESPEAK_CHARS_UTF8: c_int = 1;
const ESPEAK_PHONEMES_IPA: c_int = 0x02;

/// Trait abstracting text-to-IPA phonemization so `kokikai-core` can be tested on the host
/// and swapped cleanly on Android or other platforms.
pub trait Phonemizer: Send + Sync {
    fn text_to_ipa(&self, text: &str, espeak_voice: &str) -> Result<String>;
}

type FnEspeakInitialize = unsafe extern "C" fn(c_int, c_int, *const c_char, c_int) -> c_int;
type FnEspeakSetVoiceByName = unsafe extern "C" fn(*const c_char) -> c_int;
type FnEspeakTextToPhonemes =
    unsafe extern "C" fn(*mut *const c_void, c_int, c_int) -> *const c_char;

struct EspeakApi {
    _lib: Library,
    set_voice_by_name: FnEspeakSetVoiceByName,
    text_to_phonemes: FnEspeakTextToPhonemes,
    current_voice: String,
}

// Safety: `EspeakApi` is only accessed while holding `EspeakNgPhonemizer::lock`.
unsafe impl Send for EspeakApi {}

/// Dynamic FFI wrapper around `libespeak-ng.so`.
pub struct EspeakNgPhonemizer {
    lock: Mutex<EspeakApi>,
}

impl EspeakNgPhonemizer {
    pub fn load(lib_path: &Path, espeak_data_dir: &Path) -> Result<Self> {
        let lib = load_espeak_library(lib_path)?;
        let data_root = normalize_espeak_data_root(espeak_data_dir);
        unsafe {
            let init: FnEspeakInitialize = *lib
                .get::<FnEspeakInitialize>(b"espeak_Initialize\0")
                .map_err(|e| TtsError::Phonemizer(format!("missing espeak_Initialize: {e}")))?;
            let set_voice_by_name: FnEspeakSetVoiceByName = *lib
                .get::<FnEspeakSetVoiceByName>(b"espeak_SetVoiceByName\0")
                .map_err(|e| {
                    TtsError::Phonemizer(format!("missing espeak_SetVoiceByName: {e}"))
                })?;
            let text_to_phonemes: FnEspeakTextToPhonemes = *lib
                .get::<FnEspeakTextToPhonemes>(b"espeak_TextToPhonemes\0")
                .map_err(|e| {
                    TtsError::Phonemizer(format!("missing espeak_TextToPhonemes: {e}"))
                })?;

            let data_c = CString::new(data_root.to_string_lossy().as_bytes())
                .map_err(|e| TtsError::Phonemizer(format!("invalid espeak data path: {e}")))?;

            let sample_rate = init(
                AUDIO_OUTPUT_SYNCHRONOUS,
                0,
                data_c.as_ptr(),
                ESPEAK_INITIALIZE_DONT_EXIT,
            );
            if sample_rate <= 0 {
                return Err(TtsError::Phonemizer(format!(
                    "espeak_Initialize failed with code {sample_rate} (data dir: {})",
                    data_root.display()
                )));
            }

            Ok(Self {
                lock: Mutex::new(EspeakApi {
                    _lib: lib,
                    set_voice_by_name,
                    text_to_phonemes,
                    current_voice: String::new(),
                }),
            })
        }
    }
}

/// On Android with `useLegacyPackaging = false`, `.so` files stay uncompressed inside the APK
/// and are not extracted to `nativeLibraryDir`, so loading by bare SONAME after `System.loadLibrary`
/// is required.
pub fn resolve_soname_or_path(lib_path: &Path, bare_soname: &str) -> std::path::PathBuf {
    if lib_path.exists() {
        lib_path.to_path_buf()
    } else {
        std::path::PathBuf::from(bare_soname)
    }
}

fn load_espeak_library(lib_path: &Path) -> Result<Library> {
    let candidate = resolve_soname_or_path(lib_path, "libespeak-ng.so");
    unsafe {
        Library::new(&candidate).or_else(|first_err| {
            Library::new("libespeak-ng.so").map_err(|second_err| {
                TtsError::Phonemizer(format!(
                    "failed to load {} ({first_err}) and fallback libespeak-ng.so ({second_err})",
                    candidate.display()
                ))
            })
        })
    }
}

/// `espeak_ng_InitializePath` checks `<path>/espeak-ng-data` first, so if the caller passed
/// `.../espeak-ng-data` directly we normalize to its parent directory when present.
fn normalize_espeak_data_root(path: &Path) -> std::path::PathBuf {
    if path.file_name().and_then(|n| n.to_str()) == Some("espeak-ng-data") {
        if let Some(parent) = path.parent() {
            return parent.to_path_buf();
        }
    }
    path.to_path_buf()
}

impl Phonemizer for EspeakNgPhonemizer {
    fn text_to_ipa(&self, text: &str, espeak_voice: &str) -> Result<String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Ok(String::new());
        }

        let mut api = self
            .lock
            .lock()
            .map_err(|_| TtsError::Phonemizer("espeak mutex poisoned".to_string()))?;

        if api.current_voice != espeak_voice {
            let voice_c = CString::new(espeak_voice)
                .map_err(|e| TtsError::Phonemizer(format!("invalid voice name: {e}")))?;
            let rc = unsafe { (api.set_voice_by_name)(voice_c.as_ptr()) };
            if rc != 0 {
                return Err(TtsError::Phonemizer(format!(
                    "espeak_SetVoiceByName('{espeak_voice}') failed with {rc}"
                )));
            }
            api.current_voice = espeak_voice.to_string();
        }

        let text_c = CString::new(trimmed)
            .map_err(|e| TtsError::Phonemizer(format!("interior NUL in text: {e}")))?;

        let mut ptr: *const c_void = text_c.as_ptr() as *const c_void;
        let mut ipa_out = String::with_capacity(trimmed.len() * 2);

        while !ptr.is_null() {
            let first_byte = unsafe { *(ptr as *const u8) };
            if first_byte == 0 {
                break;
            }
            let prev_ptr = ptr;
            let ph_ptr = unsafe {
                (api.text_to_phonemes)(&mut ptr as *mut *const c_void, ESPEAK_CHARS_UTF8, ESPEAK_PHONEMES_IPA)
            };
            if !ph_ptr.is_null() {
                let clause = unsafe { CStr::from_ptr(ph_ptr) }.to_string_lossy();
                if !clause.is_empty() {
                    if !ipa_out.is_empty() && !ipa_out.ends_with(' ') {
                        ipa_out.push(' ');
                    }
                    ipa_out.push_str(clause.trim());
                }
            }
            // Safeguard against non-advancing pointer
            if ptr == prev_ptr {
                break;
            }
        }

        Ok(clean_espeak_ipa(&ipa_out, trimmed))
    }
}

/// Normalize minor IPA formatting quirks from espeak-ng to match Kokoro's training vocab
/// and restore trailing sentence punctuation when espeak strips it.
pub fn clean_espeak_ipa(raw_ipa: &str, original_text: &str) -> String {
    let mut cleaned = String::with_capacity(raw_ipa.len() + 2);
    for ch in raw_ipa.chars() {
        // Strip tie bars, zero-width spaces, and espeak stress/lang markers not in Kokoro vocab
        if matches!(ch, '\u{0361}' | '\u{035C}' | '\u{200B}' | '\u{FEFF}') {
            continue;
        }
        cleaned.push(ch);
    }

    let trimmed_orig = original_text.trim();
    if let Some(last) = trimmed_orig.chars().last() {
        if matches!(last, '.' | '!' | '?' | ',' | ';' | ':' | '…')
            && !cleaned.ends_with(last)
        {
            cleaned.push(last);
        }
    }
    cleaned
}

/// Lightweight fallback phonemizer used on host unit tests when `libespeak-ng.so`
/// is not loaded.
pub struct FallbackPhonemizer;

impl Phonemizer for FallbackPhonemizer {
    fn text_to_ipa(&self, text: &str, _espeak_voice: &str) -> Result<String> {
        let mut out = String::with_capacity(text.len());
        for ch in text.to_lowercase().chars() {
            match ch {
                'ä' => out.push_str("ɛ"),
                'ö' => out.push_str("ø"),
                'ü' => out.push_str("y"),
                'ß' => out.push_str("s"),
                'g' => out.push('ɡ'),
                c => out.push(c),
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_espeak_ipa_strips_tie_bars_and_preserves_punctuation() {
        let out = clean_espeak_ipa("hə\u{0361}loʊ", "Hello?");
        assert_eq!(out, "həloʊ?");
    }

    #[test]
    fn fallback_phonemizer_maps_german_umlauts() {
        let fp = FallbackPhonemizer;
        let ipa = fp.text_to_ipa("Grüße über Öl", "de").unwrap();
        assert!(ipa.contains('y'));
        assert!(ipa.contains('ø'));
        assert!(ipa.contains('s'));
    }

    #[test]
    fn resolve_soname_falls_back_when_path_missing() {
        let missing = Path::new("/nonexistent/native/lib/libespeak-ng.so");
        assert_eq!(
            resolve_soname_or_path(missing, "libespeak-ng.so"),
            Path::new("libespeak-ng.so")
        );
        assert_eq!(
            normalize_espeak_data_root(Path::new("/data/user/0/app/files/espeak-ng-data")),
            Path::new("/data/user/0/app/files")
        );
    }
}
