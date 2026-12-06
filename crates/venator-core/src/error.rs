//! The single error type shared by every crate in the workspace.
//!
//! Adapters convert their native failures into these variants so the Tauri
//! layer never has to understand engine-specific error types.

use thiserror::Error;

/// Top-level error for Project Venator.
#[derive(Debug, Error)]
pub enum Error {
    /// Audio/video probing or decoding failed.
    #[error("media error: {0}")]
    Media(String),

    /// Speech recognition failed.
    #[error("ASR error: {0}")]
    Asr(String),

    /// Language-model inference failed.
    #[error("LLM error: {0}")]
    Llm(String),

    /// Persistence failed.
    #[error("store error: {0}")]
    Store(String),

    /// Model manifest, checksum or lifecycle failed.
    #[error("model error: {0}")]
    Model(String),

    /// Rendering or writing an export failed.
    #[error("export error: {0}")]
    Export(String),

    /// The caller asked the job to stop.
    #[error("operation cancelled")]
    Cancelled,

    /// Filesystem or other I/O failure.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

impl Error {
    /// Build a [`Error::Media`] from anything printable.
    pub fn media(message: impl Into<String>) -> Self {
        Self::Media(message.into())
    }

    /// Build a [`Error::Asr`] from anything printable.
    pub fn asr(message: impl Into<String>) -> Self {
        Self::Asr(message.into())
    }

    /// Build a [`Error::Llm`] from anything printable.
    pub fn llm(message: impl Into<String>) -> Self {
        Self::Llm(message.into())
    }

    /// Build a [`Error::Store`] from anything printable.
    pub fn store(message: impl Into<String>) -> Self {
        Self::Store(message.into())
    }

    /// Build a [`Error::Model`] from anything printable.
    pub fn model(message: impl Into<String>) -> Self {
        Self::Model(message.into())
    }

    /// Build a [`Error::Export`] from anything printable.
    pub fn export(message: impl Into<String>) -> Self {
        Self::Export(message.into())
    }

    /// True when the error only means the job was cancelled.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled)
    }
}

/// Convenience alias used throughout the workspace.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_is_recognised() {
        assert!(Error::Cancelled.is_cancelled());
        assert!(!Error::media("boom").is_cancelled());
    }

    #[test]
    fn domain_errors_keep_their_message() {
        assert_eq!(Error::asr("bad audio").to_string(), "ASR error: bad audio");
        assert_eq!(
            Error::model("bad manifest").to_string(),
            "model error: bad manifest"
        );
    }

    #[test]
    fn io_errors_convert() {
        let io = std::io::Error::new(std::io::ErrorKind::NotFound, "missing");
        let err: Error = io.into();
        assert!(matches!(err, Error::Io(_)));
    }
}
