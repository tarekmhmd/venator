//! Configuration objects passed to engine traits.
//!
//! They are plain serde types so the UI can eventually persist them as JSON.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Sample rate every ASR/VAD engine receives from the media layer.
pub const TARGET_SAMPLE_RATE: u32 = 16_000;

/// Speech-recognition settings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AsrConfig {
    /// Optional override for the manifest-resolved model file.
    #[serde(default)]
    pub model_path: Option<PathBuf>,
    /// BCP-47-ish language hint, or `None` for auto-detect.
    #[serde(default)]
    pub language: Option<String>,
    /// Translate to English instead of transcribing verbatim.
    #[serde(default)]
    pub translate: bool,
    /// Inference threads; engines clamp this to their own limits.
    #[serde(default)]
    pub threads: Option<u16>,
}

/// Voice-activity-detection settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VadConfig {
    /// Normalised RMS threshold above which a frame counts as speech.
    pub threshold: f32,
    /// Drop speech runs shorter than this.
    pub min_speech_ms: u64,
    /// Merge speech runs separated by less than this.
    pub min_silence_ms: u64,
}

impl Default for VadConfig {
    fn default() -> Self {
        Self {
            threshold: 0.01,
            min_speech_ms: 100,
            min_silence_ms: 300,
        }
    }
}

/// Language-model settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlmConfig {
    /// Optional override for the manifest-resolved model file.
    #[serde(default)]
    pub model_path: Option<PathBuf>,
    /// When false (the default) the deterministic note engine runs and no
    /// model is loaded.
    #[serde(default)]
    pub enabled: bool,
    pub max_tokens: u32,
    pub temperature: f32,
    pub context_tokens: u32,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            model_path: None,
            enabled: false,
            max_tokens: 1024,
            temperature: 0.2,
            context_tokens: 4096,
        }
    }
}

/// Media probing/decoding settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaConfig {
    /// Path to the bundled `ffmpeg` sidecar, if already known.
    #[serde(default)]
    pub ffmpeg_path: Option<PathBuf>,
    /// Output sample rate for ASR; mono is always forced.
    pub target_sample_rate: u32,
}

impl Default for MediaConfig {
    fn default() -> Self {
        Self {
            ffmpeg_path: None,
            target_sample_rate: TARGET_SAMPLE_RATE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_stable() {
        let asr = AsrConfig::default();
        assert!(asr.language.is_none());
        assert!(!asr.translate);
        assert_eq!(VadConfig::default().threshold, 0.01);
        assert_eq!(VadConfig::default().min_silence_ms, 300);
        assert_eq!(LlmConfig::default().max_tokens, 1024);
        assert!(!LlmConfig::default().enabled);
        assert_eq!(
            MediaConfig::default().target_sample_rate,
            TARGET_SAMPLE_RATE
        );
    }

    #[test]
    fn configs_round_trip_through_json() {
        let config = AsrConfig {
            language: Some("en".to_owned()),
            threads: Some(4),
            ..AsrConfig::default()
        };
        let json = serde_json::to_string(&config).expect("serialise config");
        let parsed: AsrConfig = serde_json::from_str(&json).expect("parse config");
        assert_eq!(parsed, config);
    }
}
