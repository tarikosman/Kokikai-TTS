use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::error::{Result, TtsError};

const PIECE_TYPE_NORMAL: u32 = 1;
const PIECE_TYPE_UNKNOWN: u32 = 2;
const PIECE_TYPE_CONTROL: u32 = 3;
const PIECE_TYPE_USER_DEFINED: u32 = 4;
const PIECE_TYPE_BYTE: u32 = 6;

#[derive(Debug, Clone)]
struct PieceEntry {
    piece: String,
    score: f32,
    piece_type: u32,
}

/// Pure-Rust SentencePiece Unigram tokenizer reading `tokenizer.model` protobuf files.
pub struct SentencePieceTokenizer {
    pieces: Vec<PieceEntry>,
    piece_to_id: HashMap<String, i64>,
    known_chars: HashSet<char>,
    byte_tokens: [Option<i64>; 256],
    unk_id: i64,
    unk_score: f32,
    max_piece_len: usize,
}

impl SentencePieceTokenizer {
    pub fn from_file(path: &Path) -> Result<Self> {
        let bytes = fs::read(path)?;
        Self::from_bytes(&bytes)
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        let mut pieces = Vec::new();
        let mut i = 0;

        while i < data.len() {
            let tag = read_varint(data, &mut i).ok_or_else(|| {
                TtsError::Onnx("truncated protobuf tag in tokenizer.model".to_string())
            })?;
            let field_num = tag >> 3;
            let wire_type = tag & 0x07;

            match wire_type {
                2 => {
                    let len = read_varint(data, &mut i).ok_or_else(|| {
                        TtsError::Onnx("truncated protobuf length in tokenizer.model".to_string())
                    })? as usize;
                    if i + len > data.len() {
                        return Err(TtsError::Onnx(
                            "out-of-bounds protobuf submessage in tokenizer.model".to_string(),
                        ));
                    }
                    let sub = &data[i..i + len];
                    i += len;
                    if field_num == 1 {
                        pieces.push(parse_sentence_piece(sub)?);
                    }
                }
                0 => {
                    let _ = read_varint(data, &mut i).ok_or_else(|| {
                        TtsError::Onnx("truncated protobuf varint in tokenizer.model".to_string())
                    })?;
                }
                1 => {
                    if i + 8 > data.len() {
                        return Err(TtsError::Onnx("truncated protobuf fixed64".to_string()));
                    }
                    i += 8;
                }
                5 => {
                    if i + 4 > data.len() {
                        return Err(TtsError::Onnx("truncated protobuf fixed32".to_string()));
                    }
                    i += 4;
                }
                other => {
                    return Err(TtsError::Onnx(format!(
                        "unsupported protobuf wire type {other} in tokenizer.model"
                    )));
                }
            }
        }

        if pieces.is_empty() {
            return Err(TtsError::Onnx(
                "no pieces found in tokenizer.model".to_string(),
            ));
        }

        let mut piece_to_id = HashMap::with_capacity(pieces.len());
        let mut known_chars = HashSet::new();
        let mut byte_tokens = [None; 256];
        let mut unk_id = 0i64;
        let mut max_piece_len = 1usize;
        let mut min_normal_score = f32::INFINITY;

        for (idx, entry) in pieces.iter().enumerate() {
            let id = idx as i64;
            if entry.piece_type == PIECE_TYPE_UNKNOWN {
                unk_id = id;
            } else if entry.piece_type == PIECE_TYPE_BYTE {
                if let Some(byte_val) = parse_byte_piece_hex(&entry.piece) {
                    byte_tokens[byte_val as usize] = Some(id);
                }
            }
            if matches!(entry.piece_type, PIECE_TYPE_NORMAL | PIECE_TYPE_USER_DEFINED) {
                max_piece_len = max_piece_len.max(entry.piece.len());
                for ch in entry.piece.chars() {
                    known_chars.insert(ch);
                }
                piece_to_id.insert(entry.piece.clone(), id);
                if entry.piece_type == PIECE_TYPE_NORMAL && entry.score.is_finite() {
                    min_normal_score = min_normal_score.min(entry.score);
                }
            }
        }

        let unk_score = if min_normal_score.is_finite() {
            min_normal_score - 10.0
        } else {
            -10.0
        };

        Ok(Self {
            pieces,
            piece_to_id,
            known_chars,
            byte_tokens,
            unk_id,
            unk_score,
            max_piece_len,
        })
    }

    pub fn len(&self) -> usize {
        self.pieces.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    pub fn contains_char(&self, ch: char) -> bool {
        self.known_chars.contains(&ch)
    }

    /// Normalize and encode text using exact SentencePiece Unigram Viterbi DP with byte fallback.
    pub fn encode(&self, text: &str) -> Vec<i64> {
        let normalized = normalize_sentencepiece_text(text);
        if normalized.is_empty() {
            return Vec::new();
        }

        let n = normalized.len();
        let mut best_score = vec![f32::NEG_INFINITY; n + 1];
        let mut best_prev: Vec<(usize, Option<i64>)> = vec![(0, None); n + 1];
        best_score[0] = 0.0;

        for start in 0..n {
            if !normalized.is_char_boundary(start) || !best_score[start].is_finite() {
                continue;
            }

            let max_end = (start + self.max_piece_len).min(n);
            let mut matched_any = false;

            // Enumerate valid UTF-8 endings up to `max_piece_len`.
            for end in (start + 1)..=max_end {
                if !normalized.is_char_boundary(end) {
                    continue;
                }
                let sub = &normalized[start..end];
                if let Some(&id) = self.piece_to_id.get(sub) {
                    let entry = &self.pieces[id as usize];
                    let score = if entry.piece_type == PIECE_TYPE_USER_DEFINED {
                        0.0
                    } else {
                        entry.score
                    };
                    let cand = best_score[start] + score;
                    if cand > best_score[end] {
                        best_score[end] = cand;
                        best_prev[end] = (start, Some(id));
                    }
                    matched_any = true;
                }
            }

            // Single-character UNK / byte-fallback transition if no piece matched starting at `start`
            // or always allow single-char fallback so DP can never get stuck.
            let next_char_end = normalized[start..]
                .chars()
                .next()
                .map(|c| start + c.len_utf8())
                .unwrap_or(start + 1);
            if !matched_any || !best_score[next_char_end].is_finite() {
                let cand = best_score[start] + self.unk_score;
                if cand > best_score[next_char_end] {
                    best_score[next_char_end] = cand;
                    best_prev[next_char_end] = (start, None);
                }
            }
        }

        // Backtrack chosen segments
        let mut spans: Vec<(usize, usize, Option<i64>)> = Vec::new();
        let mut cur = n;
        while cur > 0 {
            let (prev, opt_id) = best_prev[cur];
            spans.push((prev, cur, opt_id));
            cur = prev;
        }
        spans.reverse();

        let mut ids = Vec::with_capacity(spans.len());
        for (start, end, opt_id) in spans {
            if let Some(id) = opt_id {
                ids.push(id);
            } else {
                let slice = &normalized[start..end];
                let mut pushed_byte = false;
                for b in slice.as_bytes() {
                    if let Some(bid) = self.byte_tokens[*b as usize] {
                        ids.push(bid);
                        pushed_byte = true;
                    }
                }
                if !pushed_byte {
                    ids.push(self.unk_id);
                }
            }
        }
        ids
    }

    pub fn decode(&self, ids: &[i64]) -> String {
        let mut out = String::new();
        let mut byte_buf: Vec<u8> = Vec::new();

        for &id in ids {
            if id < 0 || (id as usize) >= self.pieces.len() {
                continue;
            }
            let entry = &self.pieces[id as usize];
            if entry.piece_type == PIECE_TYPE_CONTROL || entry.piece_type == PIECE_TYPE_UNKNOWN {
                continue;
            }
            if entry.piece_type == PIECE_TYPE_BYTE {
                if let Some(b) = parse_byte_piece_hex(&entry.piece) {
                    byte_buf.push(b);
                    continue;
                }
            }
            if !byte_buf.is_empty() {
                out.push_str(&String::from_utf8_lossy(&byte_buf));
                byte_buf.clear();
            }
            out.push_str(&entry.piece);
        }
        if !byte_buf.is_empty() {
            out.push_str(&String::from_utf8_lossy(&byte_buf));
        }
        out.replace('▁', " ").trim_start().to_string()
    }
}

fn normalize_sentencepiece_text(text: &str) -> String {
    let composed = tts_normalizer::cleanup::compose_latin_nfc(text);
    let mut out = String::with_capacity(composed.len() + 4);
    let mut prev_space = true; // Insert leading '▁' on first non-whitespace token
    for ch in composed.trim().chars() {
        if ch.is_whitespace() {
            if !prev_space {
                out.push('▁');
                prev_space = true;
            }
        } else {
            if prev_space && out.is_empty() {
                out.push('▁');
            }
            out.push(ch);
            prev_space = false;
        }
    }
    out
}

fn parse_sentence_piece(sub: &[u8]) -> Result<PieceEntry> {
    let mut piece = String::new();
    let mut score = 0.0f32;
    let mut piece_type = PIECE_TYPE_NORMAL;
    let mut j = 0;

    while j < sub.len() {
        let tag = read_varint(sub, &mut j).ok_or_else(|| {
            TtsError::Onnx("truncated SentencePiece field tag".to_string())
        })?;
        let field_num = tag >> 3;
        let wire_type = tag & 0x07;

        match wire_type {
            2 => {
                let len = read_varint(sub, &mut j).ok_or_else(|| {
                    TtsError::Onnx("truncated SentencePiece string length".to_string())
                })? as usize;
                if j + len > sub.len() {
                    return Err(TtsError::Onnx("truncated SentencePiece string".to_string()));
                }
                if field_num == 1 {
                    piece = String::from_utf8_lossy(&sub[j..j + len]).into_owned();
                }
                j += len;
            }
            5 => {
                if j + 4 > sub.len() {
                    return Err(TtsError::Onnx("truncated SentencePiece float".to_string()));
                }
                if field_num == 2 {
                    score = f32::from_le_bytes([sub[j], sub[j + 1], sub[j + 2], sub[j + 3]]);
                }
                j += 4;
            }
            0 => {
                let val = read_varint(sub, &mut j).ok_or_else(|| {
                    TtsError::Onnx("truncated SentencePiece varint".to_string())
                })?;
                if field_num == 3 {
                    piece_type = val as u32;
                }
            }
            1 => {
                if j + 8 > sub.len() {
                    return Err(TtsError::Onnx("truncated SentencePiece fixed64".to_string()));
                }
                j += 8;
            }
            other => {
                return Err(TtsError::Onnx(format!(
                    "unsupported SentencePiece wire type {other}"
                )));
            }
        }
    }

    Ok(PieceEntry {
        piece,
        score,
        piece_type,
    })
}

fn parse_byte_piece_hex(piece: &str) -> Option<u8> {
    let hex = piece.strip_prefix("<0x")?.strip_suffix('>')?;
    u8::from_str_radix(hex, 16).ok()
}

fn read_varint(buf: &[u8], idx: &mut usize) -> Option<u64> {
    let mut val = 0u64;
    let mut shift = 0u32;
    while *idx < buf.len() {
        let b = buf[*idx];
        *idx += 1;
        val |= ((b & 0x7f) as u64) << shift;
        if b & 0x80 == 0 {
            return Some(val);
        }
        shift += 7;
        if shift >= 64 {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_varint(out: &mut Vec<u8>, mut val: u64) {
        loop {
            let mut b = (val & 0x7f) as u8;
            val >>= 7;
            if val != 0 {
                b |= 0x80;
            }
            out.push(b);
            if val == 0 {
                break;
            }
        }
    }

    fn build_test_model_proto(entries: &[(&str, f32, u32)]) -> Vec<u8> {
        let mut model = Vec::new();
        for &(piece, score, ptype) in entries {
            let mut sub = Vec::new();
            // field 1: piece (bytes)
            push_varint(&mut sub, (1 << 3) | 2);
            push_varint(&mut sub, piece.len() as u64);
            sub.extend_from_slice(piece.as_bytes());
            // field 2: score (fixed32)
            push_varint(&mut sub, (2 << 3) | 5);
            sub.extend_from_slice(&score.to_le_bytes());
            // field 3: type (varint)
            push_varint(&mut sub, 3 << 3);
            push_varint(&mut sub, ptype as u64);

            push_varint(&mut model, (1 << 3) | 2);
            push_varint(&mut model, sub.len() as u64);
            model.extend_from_slice(&sub);
        }
        model
    }

    #[test]
    fn encodes_unigram_viterbi_with_umlauts_and_byte_fallback() {
        let proto = build_test_model_proto(&[
            ("<unk>", 0.0, PIECE_TYPE_UNKNOWN),
            ("<s>", 0.0, PIECE_TYPE_CONTROL),
            ("<0xC3>", 0.0, PIECE_TYPE_BYTE),
            ("<0xBC>", 0.0, PIECE_TYPE_BYTE),
            ("▁Hall", -2.0, PIECE_TYPE_NORMAL),
            ("o", -1.5, PIECE_TYPE_NORMAL),
            ("▁Hallo", -1.0, PIECE_TYPE_NORMAL),
            ("▁gr", -1.2, PIECE_TYPE_NORMAL),
            ("!", -0.5, PIECE_TYPE_NORMAL),
        ]);

        let tok = SentencePieceTokenizer::from_bytes(&proto).unwrap();
        assert_eq!(tok.len(), 9);
        // "Hallo!" prefers the single high-score "▁Hallo" (id 6) + "!" (id 8)
        assert_eq!(tok.encode("Hallo!"), vec![6, 8]);
        // "grü" uses "▁gr" (7) + UTF-8 byte fallback for 'ü' (0xC3=2, 0xBC=3)
        assert_eq!(tok.encode("grü"), vec![7, 2, 3]);
        assert_eq!(tok.decode(&[6, 8]), "Hallo!");
        assert_eq!(tok.decode(&[7, 2, 3]), "grü");
    }

    #[test]
    fn composes_nfd_and_uses_min_score_unk_penalty() {
        let proto = build_test_model_proto(&[
            ("<unk>", 0.0, PIECE_TYPE_UNKNOWN),
            ("<s>", 0.0, PIECE_TYPE_CONTROL),
            ("<0x61>", 0.0, PIECE_TYPE_BYTE),
            ("<0xC3>", 0.0, PIECE_TYPE_BYTE),
            ("<0xB1>", 0.0, PIECE_TYPE_BYTE),
            ("<0xCC>", 0.0, PIECE_TYPE_BYTE),
            ("<0x83>", 0.0, PIECE_TYPE_BYTE),
            ("▁", -1.0, PIECE_TYPE_NORMAL),
            ("a", -2.0, PIECE_TYPE_NORMAL),
            ("ñ", -12.5, PIECE_TYPE_NORMAL),
            ("o", -2.0, PIECE_TYPE_NORMAL),
            ("s", -2.0, PIECE_TYPE_NORMAL),
        ]);

        let tok = SentencePieceTokenizer::from_bytes(&proto).unwrap();
        assert!(tok.contains_char('ñ'));
        assert!(!tok.contains_char('Ñ'));

        // Even though `ñ` has score -12.5 (< -10.0), unk_score is -22.5, so `ñ` (id 9)
        // must be selected rather than byte fallback, and NFD `n\u{0303}` must compose to `ñ`.
        let nfc_ids = tok.encode("años");
        let nfd_ids = tok.encode("an\u{0303}os");
        assert_eq!(nfc_ids, vec![7, 8, 9, 10, 11]);
        assert_eq!(nfd_ids, nfc_ids);
    }
}
