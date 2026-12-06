//! Engine traits.
//!
//! All traits are object-safe so the Tauri layer can hold
//! `Arc<dyn Asr>`/`Arc<dyn Llm>`/... and swap implementations at startup.
//! Adapter crates implement these without adding native dependencies to
//! `venator-core`.

use std::path::Path;

use crate::cancel::Cancel;
use crate::config::{AsrConfig, LlmConfig, VadConfig};
use crate::domain::{
    ExportFormat, MediaInfo, ModelId, ModelState, Note, NoteHit, NoteId, NotesDoc, SpeechSegment,
    Transcript,
};
use crate::error::Result;
use crate::progress::ProgressSink;

/// Speech-to-text engine.
pub trait Asr: Send + Sync {
    /// Stable engine name used in logs and the UI.
    fn name(&self) -> &str;

    /// Transcribe mono `f32` audio at `sample_rate` Hz.
    fn transcribe(
        &self,
        audio: &[f32],
        sample_rate: u32,
        config: &AsrConfig,
        progress: &ProgressSink<'_>,
        cancel: &Cancel,
    ) -> Result<Transcript>;
}

/// Voice-activity detector.
pub trait Vad: Send + Sync {
    /// Return speech regions in milliseconds.
    fn speech_segments(
        &self,
        audio: &[f32],
        sample_rate: u32,
        config: &VadConfig,
        cancel: &Cancel,
    ) -> Result<Vec<SpeechSegment>>;
}

/// Media probe/decoder.
pub trait Media: Send + Sync {
    /// Read container/stream metadata without decoding everything.
    fn probe(&self, source: &Path) -> Result<MediaInfo>;

    /// Decode `source` to mono `f32` at 16 kHz.
    fn audio_16k_mono(
        &self,
        source: &Path,
        progress: &ProgressSink<'_>,
        cancel: &Cancel,
    ) -> Result<Vec<f32>>;
}

/// Text-generation engine.
pub trait Llm: Send + Sync {
    /// Stable engine name used in logs and the UI.
    fn name(&self) -> &str;

    /// Generate a completion, streaming tokens through `on_token`.
    fn complete(
        &self,
        prompt: &str,
        config: &LlmConfig,
        progress: &ProgressSink<'_>,
        cancel: &Cancel,
        on_token: &mut dyn FnMut(&str),
    ) -> Result<String>;
}

/// Note persistence and full-text search.
pub trait Store: Send + Sync {
    /// Insert a new note or update an existing one (when `note.id` is set).
    fn save(&self, note: &Note) -> Result<NoteId>;

    /// Fetch one note by id.
    fn get(&self, id: NoteId) -> Result<Option<Note>>;

    /// Full-text search, best match first.
    fn search(&self, query: &str, limit: u32) -> Result<Vec<NoteHit>>;

    /// Delete a note; returns whether a row was removed.
    fn delete(&self, id: NoteId) -> Result<bool>;
}

/// Owns the lifecycle of local model weights.
pub trait ModelManager: Send + Sync {
    /// Load a model into memory (idempotent when already loaded).
    fn load(&self, id: &ModelId) -> Result<()>;

    /// Release a model's memory.
    fn unload(&self, id: &ModelId) -> Result<()>;

    /// Current lifecycle state of a model.
    fn state(&self, id: &ModelId) -> Result<ModelState>;
}

/// Renders notes to a file format.
pub trait Export: Send + Sync {
    /// Write `doc` to `destination` in `format`.
    fn export(&self, doc: &NotesDoc, format: ExportFormat, destination: &Path) -> Result<()>;
}
