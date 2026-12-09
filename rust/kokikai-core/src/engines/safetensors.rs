use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::error::{Result, TtsError};

#[derive(Debug, Clone, Deserialize)]
struct SafeTensorMeta {
    dtype: String,
    shape: Vec<usize>,
    data_offsets: [usize; 2],
}

/// Pure-Rust `.safetensors` reader supporting F32 and I64 tensors.
pub struct SafeTensorsFile {
    data: Vec<u8>,
    data_start: usize,
    tensors: HashMap<String, SafeTensorMeta>,
}

impl SafeTensorsFile {
    pub fn from_file(path: &Path) -> Result<Self> {
        let bytes = fs::read(path)?;
        Self::from_bytes(bytes, &path.display().to_string())
    }

    pub fn from_bytes(bytes: Vec<u8>, label: &str) -> Result<Self> {
        if bytes.len() < 8 {
            return Err(TtsError::InvalidVoiceFile {
                path: label.to_string(),
                reason: "safetensors file smaller than 8 bytes".to_string(),
            });
        }

        let header_len = u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]) as usize;

        let data_start = 8usize.saturating_add(header_len);
        if data_start > bytes.len() {
            return Err(TtsError::InvalidVoiceFile {
                path: label.to_string(),
                reason: "safetensors header exceeds file size".to_string(),
            });
        }

        let header_json: serde_json::Value = serde_json::from_slice(&bytes[8..data_start])
            .map_err(|e| TtsError::InvalidVoiceFile {
                path: label.to_string(),
                reason: format!("invalid safetensors JSON header: {e}"),
            })?;

        let obj = header_json.as_object().ok_or_else(|| TtsError::InvalidVoiceFile {
            path: label.to_string(),
            reason: "safetensors header is not a JSON object".to_string(),
        })?;

        let mut tensors = HashMap::with_capacity(obj.len());
        for (name, val) in obj {
            if name == "__metadata__" {
                continue;
            }
            let meta: SafeTensorMeta =
                serde_json::from_value(val.clone()).map_err(|e| TtsError::InvalidVoiceFile {
                    path: label.to_string(),
                    reason: format!("invalid tensor metadata for '{name}': {e}"),
                })?;
            let [start, end] = meta.data_offsets;
            if start > end || data_start + end > bytes.len() {
                return Err(TtsError::InvalidVoiceFile {
                    path: label.to_string(),
                    reason: format!("out-of-bounds offsets for tensor '{name}'"),
                });
            }
            tensors.insert(name.clone(), meta);
        }

        Ok(Self {
            data: bytes,
            data_start,
            tensors,
        })
    }

    pub fn get_f32(&self, name: &str) -> Option<(Vec<usize>, Vec<f32>)> {
        let meta = self.tensors.get(name)?;
        if meta.dtype != "F32" {
            return None;
        }
        let slice = &self.data[self.data_start + meta.data_offsets[0]..self.data_start + meta.data_offsets[1]];
        let mut out = Vec::with_capacity(slice.len() / 4);
        for chunk in slice.chunks_exact(4) {
            out.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        Some((meta.shape.clone(), out))
    }

    pub fn get_i64(&self, name: &str) -> Option<(Vec<usize>, Vec<i64>)> {
        let meta = self.tensors.get(name)?;
        if meta.dtype != "I64" {
            return None;
        }
        let slice = &self.data[self.data_start + meta.data_offsets[0]..self.data_start + meta.data_offsets[1]];
        let mut out = Vec::with_capacity(slice.len() / 8);
        for chunk in slice.chunks_exact(8) {
            out.push(i64::from_le_bytes([
                chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7],
            ]));
        }
        Some((meta.shape.clone(), out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_safetensors_f32_and_i64_tensors() {
        let header = r#"{"a":{"dtype":"F32","shape":[1,2],"data_offsets":[0,8]},"b":{"dtype":"I64","shape":[1],"data_offsets":[8,16]}}"#;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&(header.len() as u64).to_le_bytes());
        bytes.extend_from_slice(header.as_bytes());
        bytes.extend_from_slice(&1.5f32.to_le_bytes());
        bytes.extend_from_slice(&(-2.25f32).to_le_bytes());
        bytes.extend_from_slice(&42i64.to_le_bytes());

        let sf = SafeTensorsFile::from_bytes(bytes, "mem.safetensors").unwrap();
        let (shape_a, data_a) = sf.get_f32("a").unwrap();
        assert_eq!(shape_a, vec![1, 2]);
        assert_eq!(data_a, vec![1.5, -2.25]);

        let (shape_b, data_b) = sf.get_i64("b").unwrap();
        assert_eq!(shape_b, vec![1]);
        assert_eq!(data_b, vec![42]);
    }
}
