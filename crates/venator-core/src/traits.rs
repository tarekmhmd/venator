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
    Conversation, ConversationId, Course, CourseId, ExportFormat, Lesson, LessonId, MediaInfo,
    Message, MessageId, ModelId, ModelState, Note, NoteHit, NoteId, NotesDoc, SpeechSegment,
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

/// Persistence for courses and lessons (Phase 2 learning platform).
pub trait CourseStore: Send + Sync {
    fn save_course(&self, course: &Course) -> Result<CourseId>;
    fn get_course(&self, id: CourseId) -> Result<Option<Course>>;
    fn list_courses(&self, limit: u32) -> Result<Vec<Course>>;
    fn save_lesson(&self, lesson: &Lesson) -> Result<LessonId>;
    fn get_lesson(&self, id: LessonId) -> Result<Option<Lesson>>;
    fn list_lessons(&self, course_id: Option<CourseId>, limit: u32) -> Result<Vec<Lesson>>;
    fn save_section(&self, section: &crate::domain::Section) -> Result<i64>;
    fn list_sections(&self, course_id: CourseId) -> Result<Vec<crate::domain::Section>>;
    fn delete_section(&self, id: i64) -> Result<bool>;
    fn save_topic(&self, topic: &crate::domain::Topic) -> Result<i64>;
    fn list_topics(&self, lesson_id: LessonId) -> Result<Vec<crate::domain::Topic>>;
    fn delete_topic(&self, id: i64) -> Result<bool>;
    fn save_lesson_artifact(&self, artifact: &crate::domain::LessonArtifact) -> Result<i64>;
    fn get_latest_lesson_artifact(
        &self,
        lesson_id: LessonId,
        kind: &str,
    ) -> Result<Option<crate::domain::LessonArtifact>>;
    fn save_study_item(&self, item: &crate::domain::StudyItem) -> Result<i64>;
    fn list_study_items(
        &self,
        lesson_id: Option<LessonId>,
        course_id: Option<CourseId>,
        kind: Option<&str>,
        limit: u32,
    ) -> Result<Vec<crate::domain::StudyItem>>;
    fn save_lesson_progress(&self, progress: &crate::domain::LessonProgress) -> Result<()>;
    fn get_lesson_progress(
        &self,
        lesson_id: LessonId,
    ) -> Result<Option<crate::domain::LessonProgress>>;
}

/// Persistence for conversations/messages.
pub trait ChatStore: Send + Sync {
    fn save_conversation(&self, conversation: &Conversation) -> Result<ConversationId>;
    fn get_conversation(&self, id: ConversationId) -> Result<Option<Conversation>>;
    fn list_conversations(
        &self,
        course_id: Option<CourseId>,
        include_archived: bool,
        limit: u32,
    ) -> Result<Vec<Conversation>>;
    fn delete_conversation(&self, id: ConversationId) -> Result<bool>;
    fn save_message(&self, message: &Message) -> Result<MessageId>;
    fn list_messages(&self, conversation_id: ConversationId, limit: u32) -> Result<Vec<Message>>;
}
