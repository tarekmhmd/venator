//! Note exporters.
//!
//! Markdown and plain text are dependency-free and implemented here. PDF and
//! DOCX will be added as separate adapters behind the same [`Export`] trait.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use venator_core::domain::{ExportFormat, NotesDoc};
use venator_core::error::{Error, Result};
use venator_core::traits::Export;

/// Minimal Markdown/plain-text exporter.
#[derive(Debug, Clone, Copy, Default)]
pub struct MarkdownExport;

impl Export for MarkdownExport {
    fn export(&self, doc: &NotesDoc, format: ExportFormat, destination: &Path) -> Result<()> {
        let rendered = match format {
            ExportFormat::Markdown => render_markdown(doc),
            ExportFormat::Text => render_text(doc),
            other => {
                return Err(Error::export(format!(
                    "{other} export is not implemented yet"
                )))
            }
        };

        if let Some(parent) = destination.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(destination, rendered)?;
        Ok(())
    }
}

/// Render a notes document as Markdown.
#[must_use]
pub fn render_markdown(doc: &NotesDoc) -> String {
    let mut out = String::new();
    let title = if doc.title.is_empty() {
        "Untitled"
    } else {
        doc.title.as_str()
    };
    out.push_str(&format!("# {title}\n\n"));

    if !doc.summary.is_empty() {
        out.push_str("## Summary\n\n");
        out.push_str(doc.summary.trim());
        out.push_str("\n\n");
    }

    for section in &doc.sections {
        out.push_str(&format!(
            "## {}\n\n{}\n\n",
            section.heading,
            section.body.trim()
        ));
    }

    if let Some(transcript) = &doc.transcript {
        out.push_str("## Transcript\n\n");
        for segment in &transcript.segments {
            let text = segment.text.trim();
            if text.is_empty() {
                continue;
            }
            let stamp = format_timestamp(segment.start_ms);
            match segment.speaker.as_deref().filter(|s| !s.is_empty()) {
                Some(speaker) => {
                    out.push_str(&format!("- [{stamp}] {speaker}: {text}\n"));
                }
                None => {
                    out.push_str(&format!("- [{stamp}] {text}\n"));
                }
            }
        }
    }

    out
}

/// Render a notes document as plain text.
#[must_use]
pub fn render_text(doc: &NotesDoc) -> String {
    let mut out = String::new();
    let title = if doc.title.is_empty() {
        "Untitled"
    } else {
        doc.title.as_str()
    };
    out.push_str(title);
    out.push_str("\n\n");

    if !doc.summary.is_empty() {
        out.push_str("Summary\n\n");
        out.push_str(doc.summary.trim());
        out.push_str("\n\n");
    }

    for section in &doc.sections {
        out.push_str(&format!(
            "{}\n\n{}\n\n",
            section.heading,
            section.body.trim()
        ));
    }

    if let Some(transcript) = &doc.transcript {
        out.push_str("Transcript\n\n");
        for segment in &transcript.segments {
            let text = segment.text.trim();
            if text.is_empty() {
                continue;
            }
            let stamp = format_timestamp(segment.start_ms);
            match segment.speaker.as_deref().filter(|s| !s.is_empty()) {
                Some(speaker) => {
                    out.push_str(&format!("[{stamp}] {speaker}: {text}\n"));
                }
                None => {
                    out.push_str(&format!("[{stamp}] {text}\n"));
                }
            }
        }
    }

    out
}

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

/// Exporter that records calls instead of touching the filesystem.
#[derive(Debug, Default)]
pub struct MockExport {
    calls: Mutex<Vec<(ExportFormat, PathBuf)>>,
}

impl MockExport {
    /// Snapshot of the recorded calls.
    #[must_use]
    pub fn calls(&self) -> Vec<(ExportFormat, PathBuf)> {
        self.calls
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }
}

impl Export for MockExport {
    fn export(&self, _doc: &NotesDoc, format: ExportFormat, destination: &Path) -> Result<()> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push((format, destination.to_path_buf()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    use venator_core::domain::{NoteSection, Transcript, TranscriptSegment};

    fn temp_path(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "venator-media-{}-{label}-{nanos}.out",
            std::process::id()
        ))
    }

    fn sample_doc() -> NotesDoc {
        NotesDoc {
            title: "Team sync".to_owned(),
            summary: "We agreed on the scaffold.".to_owned(),
            sections: vec![NoteSection {
                heading: "Action items".to_owned(),
                body: "Ship the workspace.".to_owned(),
            }],
            transcript: Some(Transcript {
                segments: vec![TranscriptSegment {
                    start_ms: 65_000,
                    end_ms: 70_000,
                    text: "Let's ship it.".to_owned(),
                    speaker: Some("Ana".to_owned()),
                }],
                language: Some("en".to_owned()),
                duration_ms: 70_000,
            }),
        }
    }

    #[test]
    fn markdown_contains_all_sections() {
        let rendered = render_markdown(&sample_doc());
        assert!(rendered.starts_with("# Team sync"));
        assert!(rendered.contains("## Summary"));
        assert!(rendered.contains("## Action items"));
        assert!(rendered.contains("## Transcript"));
        assert!(
            rendered.contains("[01:05] Ana: Let's ship it."),
            "{rendered}"
        );
    }

    #[test]
    fn text_export_has_no_markdown_headers() {
        let rendered = render_text(&sample_doc());
        assert!(!rendered.contains('#'));
        assert!(rendered.contains("Action items"));
    }

    #[test]
    fn writes_markdown_to_disk() {
        let path = temp_path("export");
        MarkdownExport
            .export(&sample_doc(), ExportFormat::Markdown, &path)
            .expect("export");
        let contents = std::fs::read_to_string(&path).expect("read export");
        assert!(contents.contains("# Team sync"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn unsupported_format_is_an_error() {
        let path = temp_path("pdf");
        let err = MarkdownExport
            .export(&sample_doc(), ExportFormat::Pdf, &path)
            .expect_err("pdf is not implemented");
        assert!(matches!(err, Error::Export(_)));
        assert!(!path.exists());
    }

    #[test]
    fn mock_records_calls() {
        let mock = MockExport::default();
        let path = PathBuf::from("notes.md");
        mock.export(&sample_doc(), ExportFormat::Markdown, &path)
            .expect("mock export");
        assert_eq!(mock.calls(), vec![(ExportFormat::Markdown, path)]);
    }
}
