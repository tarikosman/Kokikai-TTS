use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

use crate::catalog::VoiceFormat;
use crate::error::{Result, TtsError};

/// Maximum inner phoneme tokens allowed per Kokoro-82M forward pass.
/// (Total input_ids length is `<= 512` including leading and trailing `0` pad tokens.)
pub const MAX_INNER_TOKENS: usize = 510;
pub const STYLE_DIM: usize = 256;

/// Map a single Kokoro IPA symbol to its exact Kokoro-82M v1.0 token ID.
pub fn ipa_symbol_to_id(ch: char) -> Option<i64> {
    let id = match ch {
        '$' => 0,
        ';' => 1,
        ':' => 2,
        ',' => 3,
        '.' => 4,
        '!' => 5,
        '?' => 6,
        '—' => 9,
        '…' => 10,
        '"' => 11,
        '(' => 12,
        ')' => 13,
        '“' => 14,
        '”' => 15,
        ' ' => 16,
        '\u{0303}' => 17, // combining tilde
        'ʣ' => 18,
        'ʥ' => 19,
        'ʦ' => 20,
        'ʨ' => 21,
        'ᵝ' => 22,
        'ꭧ' => 23,
        'A' => 24,
        'I' => 25,
        'O' => 31,
        'Q' => 33,
        'S' => 35,
        'T' => 36,
        'W' => 39,
        'Y' => 41,
        'ᵊ' => 42,
        'a' => 43,
        'b' => 44,
        'c' => 45,
        'd' => 46,
        'e' => 47,
        'f' => 48,
        'h' => 50,
        'i' => 51,
        'j' => 52,
        'k' => 53,
        'l' => 54,
        'm' => 55,
        'n' => 56,
        'o' => 57,
        'p' => 58,
        'q' => 59,
        'r' => 60,
        's' => 61,
        't' => 62,
        'u' => 63,
        'v' => 64,
        'w' => 65,
        'x' => 66,
        'y' | 'ʏ' => 67, // map German short ü ('ʏ' from espeak-ng) to 'y'
        'z' => 68,
        'ɑ' => 69,
        'ɐ' => 70,
        'ɒ' => 71,
        'æ' => 72,
        'β' => 75,
        'ɔ' => 76,
        'ɕ' => 77,
        'ç' => 78,
        'ɖ' => 80,
        'ð' => 81,
        'ʤ' => 82,
        'ə' => 83,
        'ɚ' => 85,
        'ɛ' => 86,
        'ɜ' => 87,
        'ɟ' => 90,
        'ɡ' | 'g' => 92, // map ASCII 'g' to IPA 'ɡ' as safeguard
        'ɥ' => 99,
        'ɨ' => 101,
        'ɪ' => 102,
        'ʝ' => 103,
        'ɯ' => 110,
        'ɰ' => 111,
        'ŋ' => 112,
        'ɳ' => 113,
        'ɲ' => 114,
        'ɴ' => 115,
        'ø' => 116,
        'ɸ' => 118,
        'θ' => 119,
        'œ' => 120,
        'ɹ' => 123,
        'ɾ' => 125,
        'ɻ' => 126,
        'ʁ' => 128,
        'ɽ' => 129,
        'ʂ' => 130,
        'ʃ' => 131,
        'ʈ' => 132,
        'ʧ' => 133,
        'ʊ' => 135,
        'ʋ' => 136,
        'ʌ' => 138,
        'ɣ' => 139,
        'ɤ' => 140,
        'χ' => 142,
        'ʎ' => 143,
        'ʒ' => 147,
        'ʔ' => 148,
        'ˈ' => 156,
        'ˌ' => 157,
        'ː' => 158,
        'ʰ' => 162,
        'ʲ' => 164,
        '↓' => 169,
        '→' => 171,
        '↗' => 172,
        '↘' => 173,
        'ᵻ' => 177,
        _ => return None,
    };
    Some(id)
}

/// Tokenize an IPA string into one or more Kokoro input_ids sequences,
/// each wrapped with `[0, ..., 0]` and guaranteed `<= 512` total elements.
pub fn tokenize_ipa_chunked(ipa: &str) -> Vec<Vec<i64>> {
    let mut inner: Vec<i64> = Vec::with_capacity(ipa.chars().count());
    for ch in ipa.chars() {
        // Skip tie bars (U+0361, U+035C) and zero-width chars
        if matches!(ch, '\u{0361}' | '\u{035C}' | '\u{200B}' | '\u{FEFF}') {
            continue;
        }
        if let Some(id) = ipa_symbol_to_id(ch) {
            if id != 0 {
                inner.push(id);
            }
        }
    }

    if inner.is_empty() {
        return Vec::new();
    }

    let mut sequences = Vec::new();
    let mut start = 0;
    while start < inner.len() {
        let remaining = inner.len() - start;
        let take = if remaining <= MAX_INNER_TOKENS {
            remaining
        } else {
            // Try to split on a space token (16) or punctuation near MAX_INNER_TOKENS
            let window = &inner[start..start + MAX_INNER_TOKENS];
            window
                .iter()
                .rposition(|&t| t == 16 || t == 3 || t == 4 || t == 1 || t == 2)
                .filter(|&pos| pos >= MAX_INNER_TOKENS / 3)
                .map(|pos| pos + 1)
                .unwrap_or(MAX_INNER_TOKENS)
        };

        let mut seq = Vec::with_capacity(take + 2);
        seq.push(0);
        seq.extend_from_slice(&inner[start..start + take]);
        seq.push(0);
        sequences.push(seq);
        start += take;
    }

    sequences
}

/// Parsed speaker style embedding table of shape `[num_rows, 256]`.
#[derive(Debug, Clone)]
pub struct VoiceEmbedding {
    vectors: Vec<f32>,
    num_rows: usize,
}

impl VoiceEmbedding {
    pub fn from_file(path: &Path, format: VoiceFormat) -> Result<Self> {
        match format {
            VoiceFormat::RawBinF32 => Self::from_raw_bin(path),
            VoiceFormat::NpzFirstNpy => Self::from_npz_first_npy(path),
            VoiceFormat::SafetensorsVoiceState => Err(TtsError::InvalidVoiceFile {
                path: path.display().to_string(),
                reason: "safetensors voice state is not a Kokoro style embedding".to_string(),
            }),
        }
    }

    pub fn from_raw_bytes(bytes: &[u8], path_label: &str) -> Result<Self> {
        if bytes.is_empty() || bytes.len() % (4 * STYLE_DIM) != 0 {
            return Err(TtsError::InvalidVoiceFile {
                path: path_label.to_string(),
                reason: format!(
                    "byte length {} is not a positive multiple of {}",
                    bytes.len(),
                    4 * STYLE_DIM
                ),
            });
        }
        let mut vectors = Vec::with_capacity(bytes.len() / 4);
        for chunk in bytes.chunks_exact(4) {
            vectors.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        let num_rows = vectors.len() / STYLE_DIM;
        Ok(Self { vectors, num_rows })
    }

    fn from_raw_bin(path: &Path) -> Result<Self> {
        let mut file = File::open(path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Self::from_raw_bytes(&bytes, &path.display().to_string())
    }

    fn from_npz_first_npy(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        let mut archive = ZipArchive::new(file).map_err(|e| TtsError::InvalidVoiceFile {
            path: path.display().to_string(),
            reason: format!("invalid zip/npz archive: {e}"),
        })?;
        if archive.is_empty() {
            return Err(TtsError::InvalidVoiceFile {
                path: path.display().to_string(),
                reason: "empty npz archive".to_string(),
            });
        }
        let mut entry = archive.by_index(0).map_err(|e| TtsError::InvalidVoiceFile {
            path: path.display().to_string(),
            reason: format!("cannot read first npz entry: {e}"),
        })?;
        let mut npy_bytes = Vec::new();
        entry.read_to_end(&mut npy_bytes)?;
        Self::from_npy_bytes(&npy_bytes, &path.display().to_string())
    }

    /// Parse a NumPy `.npy` (v1.0/v2.0/v3.0) `<f4` little-endian array into a `VoiceEmbedding`.
    pub fn from_npy_bytes(bytes: &[u8], path_label: &str) -> Result<Self> {
        if bytes.len() < 12 || &bytes[0..6] != b"\x93NUMPY" {
            return Err(TtsError::InvalidVoiceFile {
                path: path_label.to_string(),
                reason: "missing .npy magic header".to_string(),
            });
        }
        let major = bytes[6];
        let (header_len, data_offset) = match major {
            1 => {
                let len = u16::from_le_bytes([bytes[8], bytes[9]]) as usize;
                (len, 10 + len)
            }
            2 | 3 => {
                let len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
                (len, 12 + len)
            }
            _ => {
                return Err(TtsError::InvalidVoiceFile {
                    path: path_label.to_string(),
                    reason: format!("unsupported .npy version {major}"),
                });
            }
        };

        if data_offset > bytes.len() || 10 + header_len > bytes.len() {
            return Err(TtsError::InvalidVoiceFile {
                path: path_label.to_string(),
                reason: "truncated .npy header".to_string(),
            });
        }

        let header = std::str::from_utf8(&bytes[data_offset - header_len..data_offset]).unwrap_or("");
        if !header.contains("<f4") && !header.contains("float32") {
            return Err(TtsError::InvalidVoiceFile {
                path: path_label.to_string(),
                reason: format!("expected float32 (<f4) dtype in .npy header: {header}"),
            });
        }

        Self::from_raw_bytes(&bytes[data_offset..], path_label)
    }

    pub fn num_rows(&self) -> usize {
        self.num_rows
    }

    /// Select the 256-dim style vector matching `inner_token_count` (clamped to available rows).
    pub fn select_style(&self, inner_token_count: usize) -> [f32; STYLE_DIM] {
        let row = inner_token_count.min(self.num_rows.saturating_sub(1));
        let start = row * STYLE_DIM;
        let mut out = [0.0f32; STYLE_DIM];
        out.copy_from_slice(&self.vectors[start..start + STYLE_DIM]);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    #[test]
    fn tokenize_adds_zero_padding_and_respects_max_length() {
        let ipa = "həˈloʊ ".repeat(120); // > 510 chars
        let chunks = tokenize_ipa_chunked(&ipa);
        assert!(chunks.len() >= 2);
        for seq in &chunks {
            assert_eq!(seq.first(), Some(&0));
            assert_eq!(seq.last(), Some(&0));
            assert!(seq.len() <= MAX_INNER_TOKENS + 2);
        }
        // German short ü ('ʏ') maps to 'y' (67)
        assert_eq!(ipa_symbol_to_id('ʏ'), Some(67));
    }

    #[test]
    fn parses_raw_bin_and_npy_inside_npz() {
        // 2 rows of 256 floats
        let mut raw = Vec::with_capacity(2 * STYLE_DIM * 4);
        for row in 0..2 {
            for col in 0..STYLE_DIM {
                let val = (row * 1000 + col) as f32;
                raw.extend_from_slice(&val.to_le_bytes());
            }
        }
        let emb = VoiceEmbedding::from_raw_bytes(&raw, "test.bin").unwrap();
        assert_eq!(emb.num_rows(), 2);
        assert_eq!(emb.select_style(0)[1], 1.0);
        assert_eq!(emb.select_style(1)[1], 1001.0);
        assert_eq!(emb.select_style(999)[1], 1001.0);

        // Build minimal valid .npy in-memory and wrap in .npz
        let dict = "{'descr': '<f4', 'fortran_order': False, 'shape': (2, 1, 256), }\n";
        let pad_len = (16 - ((10 + dict.len()) % 16)) % 16;
        let header_len = (dict.len() + pad_len) as u16;
        let mut npy = Vec::new();
        npy.extend_from_slice(b"\x93NUMPY\x01\x00");
        npy.extend_from_slice(&header_len.to_le_bytes());
        npy.extend_from_slice(dict.as_bytes());
        npy.extend(std::iter::repeat_n(b' ', pad_len));
        npy.extend_from_slice(&raw);

        let dir = std::env::temp_dir();
        let npz_path = dir.join("kokoro_test_voice.npz");
        {
            let file = File::create(&npz_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            zw.start_file("martin.npy", SimpleFileOptions::default()).unwrap();
            zw.write_all(&npy).unwrap();
            zw.finish().unwrap();
        }
        let npz_emb = VoiceEmbedding::from_file(&npz_path, VoiceFormat::NpzFirstNpy).unwrap();
        assert_eq!(npz_emb.num_rows(), 2);
        assert_eq!(npz_emb.select_style(1)[5], 1005.0);
        let _ = std::fs::remove_file(npz_path);
    }
}
