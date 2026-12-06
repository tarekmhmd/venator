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
