//! Provider-independent core for Project Venator.
//!
//! This crate owns the vocabulary of the application: domain types, engine
//! traits, cancellation, progress reporting and telemetry. Adapter crates
//! (`venator-media`, `venator-asr`, `venator-llm`, `venator-store`,
//! `venator-models`) implement the traits without leaking native libraries
//! into this crate.

#![forbid(unsafe_code)]

pub mod cancel;
pub mod config;
pub mod domain;
pub mod error;
pub mod progress;
pub mod telemetry;
pub mod traits;

pub use cancel::Cancel;
pub use config::{AsrConfig, LlmConfig, MediaConfig, VadConfig};
pub use domain::{
    unix_millis, ContentOrigin, Conversation, ConversationId, ConversationKind, Course, CourseId,
    ExportFormat, Lesson, LessonId, LessonStatus, MediaInfo, Message, MessageId, MessageRole,
    ModelId, ModelState, Note, NoteHit, NoteId, NoteSection, NotesDoc, Provenance, SourceKind,
    SourceRef, SpeechSegment, Transcript, TranscriptSegment,
};
pub use error::{Error, Result};
pub use progress::{noop_progress, ProgressEvent, ProgressSink, Stage};
pub use traits::{Asr, ChatStore, CourseStore, Export, Llm, Media, ModelManager, Store, Vad};

/// Re-exported so downstream crates log through the same `tracing` version
/// without declaring it themselves.
pub use tracing;
