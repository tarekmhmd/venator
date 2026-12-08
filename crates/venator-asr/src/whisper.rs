//! `whisper-rs` backed [`Asr`] implementation.
//!
//! Runs locally on CPU by default (no CUDA feature enabled). The model path is
//! provided by the caller; the model file itself is not bundled.

use std::path::{Path, PathBuf};

use venator_core::config::AsrConfig;
use venator_core::domain::{Transcript, TranscriptSegment};
use venator_core::error::{Error, Result};
use venator_core::progress::{ProgressEvent, ProgressSink, Stage};
use venator_core::traits::Asr;
use venator_core::Cancel;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

/// Whisper-backed ASR adapter.
#[derive(Debug, Clone)]
pub struct WhisperAsr {
    model_path: PathBuf,
}

impl WhisperAsr {
    /// Create an adapter from a local ggml/gguf whisper model file.
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
        }
    }

    /// Path to the configured model.
    #[must_use]
    pub fn model_path(&self) -> &Path {
        &self.model_path
    }
}

impl Asr for WhisperAsr {
    fn name(&self) -> &str {
        "whisper-rs"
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
        if audio.is_empty() {
            return Err(Error::asr("audio is empty"));
        }
        if sample_rate != 16_000 {
            return Err(Error::asr(format!(
                "whisper expects 16 kHz mono audio, got {sample_rate} Hz"
            )));
        }
        if !self.model_path.exists() {
            return Err(Error::asr(format!(
                "whisper model not found: {}",
                self.model_path.display()
            )));
        }

        progress(ProgressEvent::Stage { stage: Stage::Asr });
        progress(ProgressEvent::Progress {
            stage: Stage::Asr,
            done: 0,
            total: Some(1),
        });

        let ctx =
            WhisperContext::new_with_params(&self.model_path, WhisperContextParameters::default())
                .map_err(|e| Error::asr(format!("failed to load whisper model: {e}")))?;
        let mut state = ctx
            .create_state()
            .map_err(|e| Error::asr(format!("failed to create whisper state: {e}")))?;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        if let Some(lang) = config.language.as_deref() {
            let lang = lang.trim();
            if !lang.is_empty() {
                params.set_language(Some(lang));
            }
        }
        params.set_translate(config.translate);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_no_context(true);
        let threads = std::thread::available_parallelism()
            .map(|n| n.get() as i32)
            .unwrap_or(4);
        params.set_n_threads(threads.max(1));

        state
            .full(params, audio)
            .map_err(|e| Error::asr(format!("whisper transcription failed: {e}")))?;
        cancel.check()?;

        let n = state.full_n_segments();
        let mut segments = Vec::new();
        for i in 0..n {
            let Some(seg) = state.get_segment(i) else {
                continue;
            };
            let text = seg.to_str_lossy().unwrap_or_default().trim().to_owned();
            if text.is_empty() {
                continue;
            }
            let start_ms = (seg.start_timestamp().max(0) as u64) * 10;
            let end_ms = (seg.end_timestamp().max(0) as u64) * 10;
            segments.push(TranscriptSegment {
                start_ms,
                end_ms,
                text,
                speaker: None,
            });
        }

        let duration_ms = segments
            .last()
            .map(|s| s.end_ms)
            .unwrap_or_else(|| ((audio.len() as u64) * 1000) / 16_000);

        progress(ProgressEvent::Progress {
            stage: Stage::Asr,
            done: 1,
            total: Some(1),
        });

        Ok(Transcript {
            segments,
            language: config.language.clone(),
            duration_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use venator_core::progress::noop_progress;

    #[test]
    fn reports_missing_model() {
        let asr = WhisperAsr::new("definitely-missing-model.bin");
        let err = asr
            .transcribe(
                &[0.0; 1600],
                16_000,
                &AsrConfig::default(),
                &noop_progress,
                &Cancel::new(),
            )
            .expect_err("must fail");
        assert!(err.to_string().contains("model not found"));
    }

    #[test]
    fn rejects_wrong_sample_rate() {
        let asr = WhisperAsr::new("model.bin");
        let err = asr
            .transcribe(
                &[0.0; 1600],
                8_000,
                &AsrConfig::default(),
                &noop_progress,
                &Cancel::new(),
            )
            .expect_err("must fail");
        assert!(err.to_string().contains("16 kHz"));
    }
}
