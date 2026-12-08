//! Deterministic note construction.
//!
//! Turns a transcript into a [`NotesDoc`] using only statistics over the text:
//! extractive summary, cue-phrase action items and decisions, RAKE keyphrases.
//! No model, no GPU, no network — and every sentence is copied from the input.

use venator_core::{NoteSection, NotesDoc, Transcript};

use crate::action_items::{self, Signal};
use crate::chunk;
use crate::extractive;
use crate::keyphrase::{self, Keyphrase};

const SUMMARY_SENTENCES: usize = 5;
const KEYPHRASE_LIMIT: usize = 8;
const TAG_LIMIT: usize = 5;

/// Everything the pipeline needs from the deterministic engine.
#[derive(Debug, Clone, PartialEq)]
pub struct Notes {
    /// Rendered document, transcript included.
    pub doc: NotesDoc,
    /// Tags derived from the top keyphrases.
    pub tags: Vec<String>,
    /// Action items, also rendered into the document.
    pub action_items: Vec<Signal>,
    /// Decisions, also rendered into the document.
    pub decisions: Vec<Signal>,
    /// Scored keyphrases behind the Topics section and the tags.
    pub keywords: Vec<Keyphrase>,
}

/// Build a note from a transcript without invoking a language model.
#[must_use]
pub fn build(transcript: &Transcript, title: &str) -> Notes {
    let sentences = chunk::sentences(transcript);

    let summary = extractive::rank(&sentences, SUMMARY_SENTENCES)
        .into_iter()
        .filter_map(|index| sentences.get(index))
        .map(|sentence| sentence.text.trim())
        .collect::<Vec<_>>()
        .join(" ");

    let action_items = action_items::action_items(&sentences);
    let decisions = action_items::decisions(&sentences);
    let keywords = keyphrase::extract(&transcript.text(), KEYPHRASE_LIMIT);

    let mut sections = Vec::new();
    if !action_items.is_empty() {
        sections.push(NoteSection {
            heading: "Action items".to_owned(),
            body: render_signals(&action_items),
        });
    }
    if !decisions.is_empty() {
        sections.push(NoteSection {
            heading: "Decisions".to_owned(),
            body: render_signals(&decisions),
        });
    }
    if !keywords.is_empty() {
        sections.push(NoteSection {
            heading: "Topics".to_owned(),
            body: keywords
                .iter()
                .map(|keyword| format!("- {}", keyword.text))
                .collect::<Vec<_>>()
                .join("\n"),
        });
    }

    let tags = keywords
        .iter()
        .take(TAG_LIMIT)
        .map(|keyword| keyword.text.clone())
        .collect::<Vec<_>>();
    let tags = if tags.is_empty() {
        vec!["auto".to_owned()]
    } else {
        tags
    };

    Notes {
        doc: NotesDoc {
            title: title.to_owned(),
            summary,
            sections,
            transcript: Some(transcript.clone()),
        },
        tags,
        action_items,
        decisions,
        keywords,
    }
}

fn render_signals(signals: &[Signal]) -> String {
    signals
        .iter()
        .map(|signal| {
            let mut line = format!("- [{}] ", timestamp(signal.start_ms));
            if let Some(speaker) = signal.speaker.as_deref() {
                line.push_str(speaker);
                line.push_str(": ");
            }
            line.push_str(signal.text.trim());
            if let Some(due) = signal.due_hint.as_deref() {
                line.push_str(" (due ");
                line.push_str(due);
                line.push(')');
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `mm:ss`, or `hh:mm:ss` past the first hour.
#[must_use]
pub fn timestamp(ms: u64) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;
    use venator_core::TranscriptSegment;

    fn meeting() -> Transcript {
        Transcript {
            segments: vec![
                TranscriptSegment {
                    start_ms: 0,
                    end_ms: 8_000,
                    text: "Welcome everyone. We agreed to move the launch to March.".to_owned(),
                    speaker: Some("Chair".to_owned()),
                },
                TranscriptSegment {
                    start_ms: 65_000,
                    end_ms: 72_000,
                    text: "I'll send the updated roadmap to the partners by Friday.".to_owned(),
                    speaker: Some("Alice".to_owned()),
                },
                TranscriptSegment {
                    start_ms: 130_000,
                    end_ms: 140_000,
                    text: "The hiring plan for the platform team is the main risk.".to_owned(),
                    speaker: Some("Bob".to_owned()),
                },
            ],
            language: Some("en".to_owned()),
            duration_ms: 140_000,
        }
    }

    #[test]
    fn builds_action_items_with_speaker_and_timestamp() {
        let notes = build(&meeting(), "Team sync");
        assert_eq!(notes.action_items.len(), 1);
        let item = &notes.action_items[0];
        assert_eq!(item.speaker.as_deref(), Some("Alice"));
        assert_eq!(item.start_ms, 65_000);
        assert_eq!(item.due_hint.as_deref(), Some("by friday"));

        let body = notes
            .doc
            .sections
            .iter()
            .find(|section| section.heading == "Action items")
            .map(|section| section.body.as_str())
            .expect("action items section");
        assert!(body.contains("[01:05] Alice: I'll send"), "{body}");
    }

    #[test]
    fn builds_a_decisions_section() {
        let notes = build(&meeting(), "Team sync");
        let body = notes
            .doc
            .sections
            .iter()
            .find(|section| section.heading == "Decisions")
            .map(|section| section.body.as_str())
            .expect("decisions section");
        assert!(body.contains("We agreed to move the launch"), "{body}");
    }

    #[test]
    fn every_summary_sentence_is_quoted_from_the_transcript() {
        let transcript = meeting();
        let notes = build(&transcript, "Team sync");
        let source = crate::text::normalize(&transcript.text());
        let summary = crate::text::normalize(&notes.doc.summary);

        assert!(!summary.is_empty());
        for sentence in summary.split(". ") {
            let sentence = sentence.trim_end_matches('.');
            assert!(
                source.contains(sentence),
                "summary sentence not found in transcript: {sentence}"
            );
        }
    }

    #[test]
    fn tags_and_topics_come_from_the_same_keywords() {
        let notes = build(&meeting(), "Team sync");
        assert!(!notes.tags.is_empty());
        assert!(notes.tags.iter().any(|tag| tag.contains("hiring plan")));
        assert!(notes
            .doc
            .sections
            .iter()
            .any(|section| section.heading == "Topics"));
    }

    #[test]
    fn empty_transcript_still_yields_a_valid_document() {
        let notes = build(&Transcript::default(), "Empty");
        assert!(notes.doc.summary.is_empty());
        assert!(notes.doc.sections.is_empty());
        assert_eq!(notes.tags, vec!["auto".to_owned()]);
        assert!(notes.action_items.is_empty());
        assert_eq!(notes.doc.transcript, Some(Transcript::default()));
    }

    #[test]
    fn timestamps_switch_to_hours_when_needed() {
        assert_eq!(timestamp(0), "00:00");
        assert_eq!(timestamp(65_000), "01:05");
        assert_eq!(timestamp(3_600_000), "01:00:00");
        assert_eq!(timestamp(3_723_000), "01:02:03");
    }
}
