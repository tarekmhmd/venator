//! Deterministic ASR mock used by tests and the UI stub.

use venator_core::config::AsrConfig;
use venator_core::error::Result;
use venator_core::progress::{ProgressEvent, ProgressSink, Stage};
use venator_core::traits::Asr;
use venator_core::{Cancel, Transcript, TranscriptSegment};

/// ASR engine that returns a fixed piece of text.
#[derive(Debug, Clone)]
pub struct MockAsr {
    /// Text placed in the single transcript segment.
    pub text: String,
}

impl Default for MockAsr {
    fn default() -> Self {
        Self {
            text: "mock transcript".to_owned(),
        }
    }
}

impl MockAsr {
    /// Create a mock that returns `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

impl Asr for MockAsr {
    fn name(&self) -> &str {
        "mock-asr"
    }

    fn transcribe(
        &self,
        audio: &[f32],
        sample_rate: u32,
        config: &AsrConfig,
        progress: &ProgressSink<'_>,
        cancel: &Cancel,
    ) -> Result<Transcript> {
        cancel.check()?;

        progress(ProgressEvent::Stage { stage: Stage::Asr });

        let duration_ms = if sample_rate == 0 {
            0
        } else {
            (audio.len() as u64 * 1000) / u64::from(sample_rate)
        };
        progress(ProgressEvent::Progress {
            stage: Stage::Asr,
            done: audio.len() as u64,
            total: Some(audio.len() as u64),
        });

        Ok(Transcript {
            segments: vec![TranscriptSegment {
                start_ms: 0,
                end_ms: duration_ms,
                text: self.text.clone(),
                speaker: None,
            }],
            language: config.language.clone(),
            duration_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn returns_one_segment_with_expected_duration() {
        let audio = vec![0.0_f32; 16_000];
        let transcript = MockAsr::new("hello")
            .transcribe(
                &audio,
                16_000,
                &AsrConfig::default(),
                &venator_core::progress::noop_progress,
                &Cancel::new(),
            )
            .expect("transcribe");

        assert_eq!(transcript.duration_ms, 1_000);
        assert_eq!(transcript.segments.len(), 1);
        assert_eq!(transcript.text(), "hello");
        assert_eq!(transcript.segments[0].end_ms, 1_000);
    }

    #[test]
    fn passes_language_hint_through() {
        let config = AsrConfig {
            language: Some("de".to_owned()),
            ..AsrConfig::default()
        };
        let transcript = MockAsr::default()
            .transcribe(
                &[0.0; 8],
                16_000,
                &config,
                &venator_core::progress::noop_progress,
                &Cancel::new(),
            )
            .expect("transcribe");
        assert_eq!(transcript.language.as_deref(), Some("de"));
    }

    #[test]
    fn reports_progress() {
        let events = Mutex::new(Vec::new());
        let sink = |event: ProgressEvent| {
            if let Ok(mut guard) = events.lock() {
                guard.push(event);
            }
        };
        MockAsr::default()
            .transcribe(
                &[0.0; 100],
                16_000,
                &AsrConfig::default(),
                &sink,
                &Cancel::new(),
            )
            .expect("transcribe");
        let guard = events.lock().expect("events lock");
        assert_eq!(guard.len(), 2);
        assert!(matches!(
            guard.first(),
            Some(ProgressEvent::Stage { stage: Stage::Asr })
        ));
    }

    #[test]
    fn honours_cancellation() {
        let cancel = Cancel::new();
        cancel.cancel();
        let err = MockAsr::default()
            .transcribe(
                &[0.0; 10],
                16_000,
                &AsrConfig::default(),
                &venator_core::progress::noop_progress,
                &cancel,
            )
            .expect_err("must fail");
        assert!(err.is_cancelled());
    }
}
