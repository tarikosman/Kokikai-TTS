use crate::normalizer::ChunkBoundary;

/// Shared native output sample rate across Kokikai TTS engines (24 kHz mono).
pub const SAMPLE_RATE: u32 = 24_000;

/// 10 ms RMS window = 240 samples at 24 kHz.
const SILENCE_WINDOW: usize = 240;
/// RMS threshold below which a 10 ms window is treated as edge silence (kept low to preserve soft consonants).
const SILENCE_RMS_THRESHOLD: f32 = 0.006;
/// Preserve a 15 ms natural fade margin when trimming edge silence.
const EDGE_MARGIN_SAMPLES: usize = 360;
/// 8 ms crossfade overlap at chunk seams to prevent clicks/pops.
const CROSSFADE_SAMPLES: usize = 192;
/// 5 ms smooth edge fade-in/out (120 samples at 24 kHz).
const EDGE_FADE_SAMPLES: usize = 120;

/// Stateful gapless stitcher that trims artificial leading/trailing silence between synthesized chunks,
/// inserts context-aware natural inter-chunk pauses, applies an 8 ms crossfade seam,
/// and converts `f32` audio into `i16` little-endian PCM bytes.
pub struct GaplessStitcher {
    prev_tail: Vec<f32>,
    pending_pause_samples: usize,
    has_emitted_audio: bool,
}

impl Default for GaplessStitcher {
    fn default() -> Self {
        Self::new()
    }
}

impl GaplessStitcher {
    pub fn new() -> Self {
        Self {
            prev_tail: Vec::new(),
            pending_pause_samples: 0,
            has_emitted_audio: false,
        }
    }

    /// Process one synthesized chunk and return ready-to-stream PCM16-LE bytes.
    pub fn push_chunk(
        &mut self,
        raw_samples: &[f32],
        boundary: ChunkBoundary,
        speed: f32,
    ) -> Vec<u8> {
        let trimmed_slice = trim_edge_silence(raw_samples);
        if trimmed_slice.is_empty() {
            return Vec::new();
        }
        let mut trimmed_owned = trimmed_slice.to_vec();
        apply_edge_fade(&mut trimmed_owned);
        let trimmed = trimmed_owned.as_slice();

        let mut out_f32: Vec<f32> = Vec::with_capacity(
            self.prev_tail.len() + self.pending_pause_samples + trimmed.len(),
        );

        if !self.has_emitted_audio {
            self.has_emitted_audio = true;
            if trimmed.len() > CROSSFADE_SAMPLES {
                let split = trimmed.len() - CROSSFADE_SAMPLES;
                out_f32.extend_from_slice(&trimmed[..split]);
                self.prev_tail.clear();
                self.prev_tail.extend_from_slice(&trimmed[split..]);
            } else {
                out_f32.extend_from_slice(trimmed);
            }
        } else if self.pending_pause_samples > 0 {
            // Emit previous tail, insert natural inter-chunk pause, then emit current chunk.
            out_f32.extend_from_slice(&self.prev_tail);
            self.prev_tail.clear();
            out_f32.resize(out_f32.len() + self.pending_pause_samples, 0.0);

            if trimmed.len() > CROSSFADE_SAMPLES {
                let split = trimmed.len() - CROSSFADE_SAMPLES;
                out_f32.extend_from_slice(&trimmed[..split]);
                self.prev_tail.extend_from_slice(&trimmed[split..]);
            } else {
                out_f32.extend_from_slice(trimmed);
            }
        } else {
            // Zero-pause seam (HardSplit): crossfade prev_tail with start of current chunk.
            let xfade = self.prev_tail.len().min(trimmed.len()).min(CROSSFADE_SAMPLES);
            for i in 0..xfade {
                let alpha = (i + 1) as f32 / (xfade + 1) as f32;
                let mixed = self.prev_tail[i] * (1.0 - alpha) + trimmed[i] * alpha;
                out_f32.push(mixed);
            }
            if self.prev_tail.len() > xfade {
                out_f32.extend_from_slice(&self.prev_tail[xfade..]);
            }
            self.prev_tail.clear();

            let rest = &trimmed[xfade..];
            if rest.len() > CROSSFADE_SAMPLES {
                let split = rest.len() - CROSSFADE_SAMPLES;
                out_f32.extend_from_slice(&rest[..split]);
                self.prev_tail.extend_from_slice(&rest[split..]);
            } else {
                out_f32.extend_from_slice(rest);
            }
        }

        // Schedule pause after this chunk for the *next* chunk (scaled inversely with speed).
        let speed_clamped = speed.clamp(0.5, 2.0);
        let base_pause_ms = match boundary {
            ChunkBoundary::HardSplit => 0.0,
            ChunkBoundary::ClauseBreak => 50.0,
            ChunkBoundary::SentenceEnd => 135.0,
        };
        let pause_ms = base_pause_ms / speed_clamped;
        self.pending_pause_samples = ((pause_ms / 1000.0) * SAMPLE_RATE as f32) as usize;

        f32_to_pcm16_le(&out_f32)
    }

    /// Flush any held crossfade tail samples at the end of the utterance.
    pub fn finish(&mut self) -> Vec<u8> {
        if self.prev_tail.is_empty() {
            return Vec::new();
        }
        let bytes = f32_to_pcm16_le(&self.prev_tail);
        self.prev_tail.clear();
        bytes
    }
}

/// Trim leading and trailing low-RMS silence while preserving a tiny natural margin.
pub fn trim_edge_silence(samples: &[f32]) -> &[f32] {
    if samples.len() <= SILENCE_WINDOW * 2 {
        return samples;
    }

    let mut start_idx = 0usize;
    let mut pos = 0usize;
    while pos + SILENCE_WINDOW <= samples.len() {
        if rms(&samples[pos..pos + SILENCE_WINDOW]) >= SILENCE_RMS_THRESHOLD {
            start_idx = pos.saturating_sub(EDGE_MARGIN_SAMPLES);
            break;
        }
        pos += SILENCE_WINDOW;
        if pos + SILENCE_WINDOW > samples.len() {
            // Entire chunk is silence; return a small slice so timing remains sensible.
            return &[];
        }
    }

    let mut end_idx = samples.len();
    let mut rpos = samples.len();
    while rpos >= start_idx + SILENCE_WINDOW {
        let win_start = rpos - SILENCE_WINDOW;
        if rms(&samples[win_start..rpos]) >= SILENCE_RMS_THRESHOLD {
            end_idx = (rpos + EDGE_MARGIN_SAMPLES).min(samples.len());
            break;
        }
        rpos -= SILENCE_WINDOW;
    }

    if end_idx <= start_idx {
        &[]
    } else {
        &samples[start_idx..end_idx]
    }
}

fn apply_edge_fade(samples: &mut [f32]) {
    let fade = EDGE_FADE_SAMPLES.min(samples.len() / 2);
    if fade == 0 {
        return;
    }
    let len = samples.len();
    for i in 0..fade {
        let gain = (i + 1) as f32 / (fade + 1) as f32;
        samples[i] *= gain;
        samples[len - 1 - i] *= gain;
    }
}

fn rms(slice: &[f32]) -> f32 {
    if slice.is_empty() {
        return 0.0;
    }
    let sum_sq: f32 = slice.iter().map(|&x| x * x).sum();
    (sum_sq / slice.len() as f32).sqrt()
}

/// Convert `f32` audio in `[-1.0, 1.0]` to signed 16-bit little-endian PCM bytes.
pub fn f32_to_pcm16_le(samples: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(samples.len() * 2);
    for &s in samples {
        let clamped = if s.is_finite() {
            s.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let q = (clamped * 32767.0).round() as i16;
        bytes.extend_from_slice(&q.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_trimmer_strips_leading_and_trailing_silence() {
        let mut buf = vec![0.0f32; 4800]; // 200 ms leading silence
        buf.extend(std::iter::repeat_n(0.25f32, 2400)); // 100 ms speech
        buf.extend(std::iter::repeat_n(0.0f32, 4800)); // 200 ms trailing silence
        let trimmed = trim_edge_silence(&buf);
        assert!(trimmed.len() < buf.len());
        assert!(trimmed.len() >= 2400);
        assert!(trimmed.len() <= 2400 + EDGE_MARGIN_SAMPLES * 2 + SILENCE_WINDOW * 2);
    }

    #[test]
    fn gapless_stitcher_handles_hard_split_without_pause_and_flushes_tail() {
        let mut stitcher = GaplessStitcher::new();
        let chunk1 = vec![0.3f32; 2400];
        let chunk2 = vec![0.4f32; 2400];

        let pcm1 = stitcher.push_chunk(&chunk1, ChunkBoundary::HardSplit, 1.0);
        let pcm2 = stitcher.push_chunk(&chunk2, ChunkBoundary::SentenceEnd, 1.0);
        let tail = stitcher.finish();

        let total_samples = (pcm1.len() + pcm2.len() + tail.len()) / 2;
        // Total samples should equal chunk1 + chunk2 minus crossfade overlap (no extra silence)
        assert_eq!(total_samples, 2400 + 2400 - CROSSFADE_SAMPLES);
    }

    #[test]
    fn pcm16_clamps_out_of_range_and_non_finite_values() {
        let pcm = f32_to_pcm16_le(&[-2.5, 0.0, 2.5, f32::NAN]);
        assert_eq!(pcm.len(), 8);
        assert_eq!(i16::from_le_bytes([pcm[0], pcm[1]]), -32767);
        assert_eq!(i16::from_le_bytes([pcm[2], pcm[3]]), 0);
        assert_eq!(i16::from_le_bytes([pcm[4], pcm[5]]), 32767);
        assert_eq!(i16::from_le_bytes([pcm[6], pcm[7]]), 0);
    }
}
