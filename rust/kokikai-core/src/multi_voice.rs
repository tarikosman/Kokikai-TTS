use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A single activation trigger that switches synthesis to `voice_id` when `sequence` is encountered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiVoiceTrigger {
    pub voice_id: String,
    pub sequence: String,
}

/// A contiguous slice of input text assigned to a specific `voice_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceSegment {
    pub voice_id: String,
    pub text: String,
}

/// Serializable view of the persisted Multi-Voice configuration for the Kotlin UI.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MultiVoiceConfigView {
    /// Key: engine id (`"pocket_tts"` | `"kokoro"`) -> whether Multi-Voice is enabled.
    pub enabled: HashMap<String, bool>,
    /// Key: `voice_id` -> activation sequences configured for that voice.
    pub sequences: HashMap<String, Vec<String>>,
    /// Voice IDs that still have Multi-Voice sequences stored, even though the voice is not installed.
    pub orphans: Vec<String>,
}

/// Splits `text` into voice-assigned segments based on `triggers`.
///
/// Rules:
/// - Longest trigger sequence wins at any position (deterministic tie-breaking).
/// - Matching happens **before** custom mappings are applied, so custom mappings never trigger
///   voice switches.
/// - Matched trigger sequences remain in the newly activated segment's text so downstream
///   custom mappings (e.g. `"[" -> "System: "`, `"]" -> ""`) still apply cleanly.
/// - `active_voice` carries the active voice across consecutive calls (e.g. sentence-by-sentence
///   playback where `[` appears in sentence 1 and `]` in sentence 2).
pub fn split_by_triggers(
    text: &str,
    default_voice_id: &str,
    triggers: &[MultiVoiceTrigger],
    active_voice: &mut Option<String>,
) -> Vec<VoiceSegment> {
    if text.is_empty() {
        return Vec::new();
    }

    let mut prepared: Vec<&MultiVoiceTrigger> = triggers
        .iter()
        .filter(|t| !t.sequence.is_empty() && !t.voice_id.is_empty())
        .collect();

    let mut current_voice = active_voice
        .as_deref()
        .unwrap_or(default_voice_id)
        .to_string();

    if prepared.is_empty() {
        return vec![VoiceSegment {
            voice_id: current_voice,
            text: text.to_string(),
        }];
    }

    // Longest match first, deterministic tie-break.
    prepared.sort_by(|a, b| {
        b.sequence
            .chars()
            .count()
            .cmp(&a.sequence.chars().count())
            .then_with(|| b.sequence.len().cmp(&a.sequence.len()))
            .then_with(|| a.sequence.cmp(&b.sequence))
            .then_with(|| a.voice_id.cmp(&b.voice_id))
    });

    let mut segments: Vec<VoiceSegment> = Vec::new();
    let mut buf = String::with_capacity(text.len());
    let mut cursor = 0usize;

    while cursor < text.len() {
        let slice = &text[cursor..];
        let matched = prepared
            .iter()
            .copied()
            .find(|t| slice.starts_with(&t.sequence));

        if let Some(trig) = matched {
            if trig.voice_id != current_voice {
                if !buf.is_empty() {
                    segments.push(VoiceSegment {
                        voice_id: current_voice,
                        text: std::mem::take(&mut buf),
                    });
                }
                current_voice = trig.voice_id.clone();
            }
            *active_voice = Some(trig.voice_id.clone());
            buf.push_str(&trig.sequence);
            cursor += trig.sequence.len();
        } else if let Some(ch) = slice.chars().next() {
            buf.push(ch);
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }

    if !buf.is_empty() {
        segments.push(VoiceSegment {
            voice_id: current_voice,
            text: buf,
        });
    }

    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trig(voice_id: &str, sequence: &str) -> MultiVoiceTrigger {
        MultiVoiceTrigger {
            voice_id: voice_id.to_string(),
            sequence: sequence.to_string(),
        }
    }

    #[test]
    fn switches_voice_on_brackets_and_preserves_triggers_for_mappings() {
        let triggers = vec![trig("pk_en_charles", "["), trig("pk_en_anna", "]")];
        let mut active = None;

        let segs = split_by_triggers(
            "Hello [System alert!] Welcome back.",
            "pk_en_anna",
            &triggers,
            &mut active,
        );

        assert_eq!(
            segs,
            vec![
                VoiceSegment {
                    voice_id: "pk_en_anna".to_string(),
                    text: "Hello ".to_string(),
                },
                VoiceSegment {
                    voice_id: "pk_en_charles".to_string(),
                    text: "[System alert!".to_string(),
                },
                VoiceSegment {
                    voice_id: "pk_en_anna".to_string(),
                    text: "] Welcome back.".to_string(),
                },
            ]
        );
        assert_eq!(active.as_deref(), Some("pk_en_anna"));
    }

    #[test]
    fn carries_active_voice_across_multiple_sentences() {
        let triggers = vec![trig("pk_en_charles", "["), trig("pk_en_anna", "]")];
        let mut active = None;

        let segs1 = split_by_triggers("Narration. [First system sentence.", "pk_en_anna", &triggers, &mut active);
        assert_eq!(segs1.len(), 2);
        assert_eq!(segs1[0].voice_id, "pk_en_anna");
        assert_eq!(segs1[1].voice_id, "pk_en_charles");
        assert_eq!(active.as_deref(), Some("pk_en_charles"));

        let segs2 = split_by_triggers("Second system sentence.] Back to normal.", "pk_en_anna", &triggers, &mut active);
        assert_eq!(
            segs2,
            vec![
                VoiceSegment {
                    voice_id: "pk_en_charles".to_string(),
                    text: "Second system sentence.".to_string(),
                },
                VoiceSegment {
                    voice_id: "pk_en_anna".to_string(),
                    text: "] Back to normal.".to_string(),
                },
            ]
        );
        assert_eq!(active.as_deref(), Some("pk_en_anna"));
    }

    #[test]
    fn prefers_longest_trigger_sequence() {
        let triggers = vec![
            trig("pk_en_charles", "["),
            trig("pk_en_marius", "[System]"),
            trig("pk_en_anna", "]"),
        ];
        let mut active = None;

        let segs = split_by_triggers("[System] Warning!", "pk_en_anna", &triggers, &mut active);
        assert_eq!(
            segs,
            vec![VoiceSegment {
                voice_id: "pk_en_marius".to_string(),
                text: "[System] Warning!".to_string(),
            }]
        );
    }

    #[test]
    fn returns_single_segment_when_no_triggers() {
        let mut active = None;
        let segs = split_by_triggers("Just plain text.", "pk_en_anna", &[], &mut active);
        assert_eq!(
            segs,
            vec![VoiceSegment {
                voice_id: "pk_en_anna".to_string(),
                text: "Just plain text.".to_string(),
            }]
        );
        assert_eq!(active, None);
    }
}
