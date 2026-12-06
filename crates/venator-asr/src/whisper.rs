//! Placeholder for the whisper.cpp backed [`Asr`] implementation.
//!
//! Adding `whisper-rs` (and its `cuda`/`vulkan` features) is a later step that
//! requires cmake, MSVC and the CUDA toolkit on the build machine.

use std::path::{Path, PathBuf};

use venator_core::config::AsrConfig;
use venator_core::error::{Error, Result};
use venator_core::progress::ProgressSink;
use venator_core::traits::Asr;
use venator_core::{Cancel, Transcript};

/// whisper.cpp adapter.
#[derive(Debug, Clone)]
pub struct WhisperAsr {
    model_path: PathBuf,
    threads: u16,
}

impl WhisperAsr {
    /// Create an adapter for a whisper.cpp GGML model file.
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
            threads: 4,
        }
    }

    /// Set the inference thread count (clamped to at least one).
    #[must_use]
    pub fn with_threads(mut self, threads: u16) -> Self {
        self.threads = threads.max(1);
        self
    }

    /// Configured model file.
    #[must_use]
    pub fn model_path(&self) -> &Path {
        &self.model_path
    }

    /// Configured thread count.
    #[must_use]
    pub fn threads(&self) -> u16 {
        self.threads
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
        _config: &AsrConfig,
        _progress: &ProgressSink<'_>,
        cancel: &Cancel,
    ) -> Result<Transcript> {
        cancel.check()?;
        if sample_rate == 0 {
            return Err(Error::asr("sample rate must be greater than zero"));
        }
        if audio.is_empty() {
            return Err(Error::asr("audio buffer is empty"));
        }
        Err(Error::asr(format!(
            "whisper engine not wired yet (model: {}, threads: {})",
            self.model_path.display(),
            self.threads
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use venator_core::progress::noop_progress;

    fn engine() -> WhisperAsr {
        WhisperAsr::new("models/ggml-small.bin")
    }

    #[test]
    fn metadata_is_exposed() {
        let engine = engine().with_threads(0);
        assert_eq!(engine.name(), "whisper-rs");
        assert_eq!(engine.threads(), 1);
        assert_eq!(
            engine.model_path(),
            std::path::Path::new("models/ggml-small.bin")
        );
    }

    #[test]
    fn stub_reports_missing_backend() {
        let audio = vec![0.0_f32; 1_600];
        let err = engine()
            .transcribe(
                &audio,
                16_000,
                &AsrConfig::default(),
                &noop_progress,
                &Cancel::new(),
            )
            .expect_err("stub must fail");
        assert!(err.to_string().contains("not wired yet"));
    }

    #[test]
    fn rejects_empty_audio() {
        let err = engine()
            .transcribe(
                &[],
                16_000,
                &AsrConfig::default(),
                &noop_progress,
                &Cancel::new(),
            )
            .expect_err("must fail");
        assert!(matches!(err, Error::Asr(_)));
    }

    #[test]
    fn honours_cancellation() {
        let cancel = Cancel::new();
        cancel.cancel();
        let err = engine()
            .transcribe(
                &[0.0; 10],
                16_000,
                &AsrConfig::default(),
                &noop_progress,
                &cancel,
            )
            .expect_err("must fail");
        assert!(err.is_cancelled());
    }
}
