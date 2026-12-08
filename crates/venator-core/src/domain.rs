//! Plain data types shared by every adapter.
//!
//! Nothing here knows about SQLite, ffmpeg, whisper.cpp or llama.cpp; adapters
//! translate their native representations into these types at the boundary.

use std::fmt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// Primary key of a stored note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NoteId(pub i64);

impl fmt::Display for NoteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "note-{}", self.0)
    }
}

/// Identifier of a model listed in the local manifest.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ModelId(pub String);

impl ModelId {
    /// Wrap an owned or borrowed identifier.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Borrow the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for ModelId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for ModelId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// One recognised chunk of speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechSegment {
    /// Inclusive start in milliseconds.
    pub start_ms: u64,
    /// Exclusive end in milliseconds.
    pub end_ms: u64,
}

impl SpeechSegment {
    /// Length of the segment in milliseconds.
    #[must_use]
    pub fn duration_ms(&self) -> u64 {
        self.end_ms.saturating_sub(self.start_ms)
    }
}

/// A timestamped piece of transcript text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    #[serde(default)]
    pub speaker: Option<String>,
}

/// Full ASR output.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transcript {
    #[serde(default)]
    pub segments: Vec<TranscriptSegment>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub duration_ms: u64,
}

impl Transcript {
    /// Join all segment text into one whitespace-normalised string.
    #[must_use]
    pub fn text(&self) -> String {
        self.segments
            .iter()
            .map(|segment| segment.text.trim())
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// True when no segment was produced.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Prompt-safe view that keeps timestamps and speaker labels.
    ///
    /// [`Transcript::text`] deliberately drops both; an LLM prompt must not,
    /// or the model cannot attribute decisions or order events.
    #[must_use]
    pub fn prompt_view(&self) -> String {
        self.segments
            .iter()
            .filter(|segment| !segment.text.trim().is_empty())
            .map(|segment| {
                let stamp = format_timestamp(segment.start_ms);
                match segment.speaker.as_deref() {
                    Some(speaker) if !speaker.is_empty() => {
                        format!("[{stamp}] {speaker}: {}", segment.text.trim())
                    }
                    _ => format!("[{stamp}] {}", segment.text.trim()),
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// `mm:ss`, or `hh:mm:ss` past the first hour.
fn format_timestamp(ms: u64) -> String {
    let total_seconds = ms / 1_000;
    let seconds = total_seconds % 60;
    let minutes = (total_seconds / 60) % 60;
    let hours = total_seconds / 3_600;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Descriptor for a decoded media file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaInfo {
    pub path: PathBuf,
    pub duration_ms: u64,
    pub sample_rate: u32,
    pub channels: u16,
    #[serde(default)]
    pub codec: Option<String>,
}

/// A titled section inside a notes document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteSection {
    pub heading: String,
    pub body: String,
}

/// Rendered notes ready for export.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesDoc {
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub sections: Vec<NoteSection>,
    #[serde(default)]
    pub transcript: Option<Transcript>,
}

/// A persisted note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    #[serde(default)]
    pub id: Option<NoteId>,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl Note {
    /// Create a note stamped with the current time.
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        let now = unix_millis();
        Self {
            id: None,
            title: title.into(),
            body: body.into(),
            tags: Vec::new(),
            created_at_ms: now,
            updated_at_ms: now,
        }
    }

    /// Attach tags to the note.
    #[must_use]
    pub fn with_tags<S: Into<String>>(mut self, tags: impl IntoIterator<Item = S>) -> Self {
        self.tags = tags.into_iter().map(Into::into).collect();
        self
    }
}

/// A search result with a highlighted snippet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteHit {
    pub id: NoteId,
    pub title: String,
    pub snippet: String,
    /// Lower is better (SQLite FTS5 `bm25` rank).
    pub score: f64,
}

/// Supported export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Markdown,
    Text,
    Pdf,
    Docx,
}

impl ExportFormat {
    /// Conventional file extension, without the dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Text => "txt",
            Self::Pdf => "pdf",
            Self::Docx => "docx",
        }
    }
}

impl fmt::Display for ExportFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Markdown => "markdown",
            Self::Text => "text",
            Self::Pdf => "pdf",
            Self::Docx => "docx",
        })
    }
}

/// Lifecycle of a model inside a [`crate::traits::ModelManager`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelState {
    /// Not resident in memory.
    #[default]
    Unloaded,
    /// Weights are being mapped/loaded.
    Loading,
    /// Ready for inference.
    Loaded,
    /// Weights are being released.
    Unloading,
    /// The last transition failed; the payload is the error message.
    Failed(String),
}

/// Milliseconds since the Unix epoch, clamped to `i64`.
#[must_use]
pub fn unix_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(text: &str) -> TranscriptSegment {
        TranscriptSegment {
            start_ms: 0,
            end_ms: 1000,
            text: text.to_owned(),
            speaker: None,
        }
    }

    #[test]
    fn transcript_text_skips_blank_segments() {
        let transcript = Transcript {
            segments: vec![segment(" hello "), segment("  "), segment("world")],
            language: Some("en".to_owned()),
            duration_ms: 2000,
        };
        assert_eq!(transcript.text(), "hello world");
        assert!(!transcript.is_empty());
        assert!(Transcript::default().is_empty());
    }

    #[test]
    fn prompt_view_keeps_timestamps_and_speakers() {
        let mut first = segment("hello");
        first.start_ms = 65_000;
        first.speaker = Some("Alice".to_owned());
        let mut second = segment("world");
        second.start_ms = 3_723_000;
        let transcript = Transcript {
            segments: vec![first, second, segment("   ")],
            language: None,
            duration_ms: 3_723_000,
        };
        assert_eq!(
            transcript.prompt_view(),
            "[01:05] Alice: hello\n[01:02:03] world"
        );
    }

    #[test]
    fn speech_segment_duration_saturates() {
        let segment = SpeechSegment {
            start_ms: 500,
            end_ms: 200,
        };
        assert_eq!(segment.duration_ms(), 0);
        let normal = SpeechSegment {
            start_ms: 200,
            end_ms: 500,
        };
        assert_eq!(normal.duration_ms(), 300);
    }

    #[test]
    fn note_constructor_stamps_time_and_tags() {
        let note = Note::new("Standup", "notes").with_tags(["meeting", "daily"]);
        assert!(note.id.is_none());
        assert!(note.created_at_ms > 0);
        assert_eq!(note.updated_at_ms, note.created_at_ms);
        assert_eq!(note.tags, vec!["meeting".to_owned(), "daily".to_owned()]);
    }

    #[test]
    fn export_format_metadata() {
        assert_eq!(ExportFormat::Markdown.extension(), "md");
        assert_eq!(ExportFormat::Pdf.to_string(), "pdf");
    }

    #[test]
    fn model_id_conversions() {
        assert_eq!(
            ModelId::from("whisper-small"),
            ModelId::new("whisper-small")
        );
        assert_eq!(ModelId::new("x").as_str(), "x");
    }
}

/// Where a lesson/note came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    LocalFile,
    Url,
    Playlist,
    PastedText,
    Document,
    Subtitle,
}

/// Reference to an input source with provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRef {
    pub kind: SourceKind,
    /// Local path or original URL/text identifier.
    pub uri: String,
    /// Human label (filename, video title, etc.).
    #[serde(default)]
    pub title: Option<String>,
    /// Whether the source was actually fetched/accessible.
    #[serde(default)]
    pub accessible: bool,
}

/// Distinguishes source-derived content from AI-generated content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentOrigin {
    SourceDerived,
    AiGenerated,
    UserProvided,
}

/// Provenance attached to a piece of content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub origin: ContentOrigin,
    pub source: Option<SourceRef>,
    #[serde(default)]
    pub timestamp_ms: Option<u64>,
    #[serde(default)]
    pub note: Option<String>,
}

impl Provenance {
    #[must_use]
    pub fn source_derived(source: SourceRef, timestamp_ms: Option<u64>) -> Self {
        Self {
            origin: ContentOrigin::SourceDerived,
            source: Some(source),
            timestamp_ms,
            note: None,
        }
    }
    #[must_use]
    pub fn ai_generated(note: impl Into<String>) -> Self {
        Self {
            origin: ContentOrigin::AiGenerated,
            source: None,
            timestamp_ms: None,
            note: Some(note.into()),
        }
    }
}

/// Primary key for a course.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CourseId(pub i64);

/// Primary key for a lesson.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LessonId(pub i64);

/// A course grouping lessons.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Course {
    #[serde(default)]
    pub id: Option<CourseId>,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

/// Import/processing status for a lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LessonStatus {
    #[default]
    Pending,
    Downloading,
    Processing,
    Ready,
    Failed,
}

/// A lesson inside a course (or standalone).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lesson {
    #[serde(default)]
    pub id: Option<LessonId>,
    #[serde(default)]
    pub course_id: Option<CourseId>,
    pub title: String,
    pub source: SourceRef,
    #[serde(default)]
    pub status: LessonStatus,
    /// Linked note produced by the pipeline, if ready.
    #[serde(default)]
    pub note_id: Option<NoteId>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub progress_pct: u8,
    #[serde(default)]
    pub section_id: Option<i64>,
    #[serde(default)]
    pub position: i64,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConversationId(pub i64);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationKind {
    General,
    Course,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversation {
    #[serde(default)]
    pub id: Option<ConversationId>,
    pub title: String,
    pub kind: ConversationKind,
    #[serde(default)]
    pub course_id: Option<CourseId>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub archived: bool,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MessageId(pub i64);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    #[serde(default)]
    pub id: Option<MessageId>,
    pub conversation_id: ConversationId,
    pub role: MessageRole,
    pub content: String,
    #[serde(default = "default_provenance_user")]
    pub provenance: ContentOrigin,
    pub created_at_ms: i64,
}
fn default_provenance_user() -> ContentOrigin {
    ContentOrigin::UserProvided
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub id: Option<i64>,
    pub course_id: CourseId,
    pub title: String,
    pub position: i64,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Topic {
    pub id: Option<i64>,
    pub lesson_id: LessonId,
    pub title: String,
    pub position: i64,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

/// Generated/preserved lesson artifact (versioned).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonArtifact {
    pub id: Option<i64>,
    pub lesson_id: LessonId,
    pub kind: String, // lesson_markdown | ai_enrichment
    pub provenance: ContentOrigin,
    pub version: i64,
    pub content: String,
    pub model_name: Option<String>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudyItem {
    pub id: Option<i64>,
    pub lesson_id: Option<LessonId>,
    pub course_id: Option<CourseId>,
    pub kind: String, // flashcard|quiz|bookmark|note
    pub front: String,
    pub back: String,
    pub options: Vec<String>,
    pub answer: String,
    pub provenance: ContentOrigin,
    pub status: String,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonProgress {
    pub lesson_id: LessonId,
    pub completed: bool,
    pub last_score: Option<i64>,
    pub notes: String,
    pub updated_at_ms: i64,
}
