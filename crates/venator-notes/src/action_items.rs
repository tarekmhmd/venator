//! Cue-phrase detection for action items and decisions.
//!
//! This is intentionally conservative: it copies a sentence that contains an
//! obligation or agreement cue and attaches the speaker and timestamp. It never
//! rewrites, so it cannot invent an owner or a deadline.

use std::collections::HashSet;

use crate::chunk::Sentence;
use crate::text;

/// A decision or action item lifted from one transcript sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal {
    /// Sentence text, verbatim from the transcript.
    pub text: String,
    /// Speaker label when the transcript has one.
    pub speaker: Option<String>,
    /// Start of the source sentence, for a clickable timestamp.
    pub start_ms: u64,
    /// Deadline phrase found in the sentence ("by friday", "next week", ...).
    pub due_hint: Option<String>,
}

const ACTION_CUES: &[&str] = &[
    "i'll",
    "i will",
    "i'm going to",
    "i am going to",
    "we'll",
    "we will",
    "we're going to",
    "we are going to",
    "we should",
    "we need to",
    "we have to",
    "we must",
    "you should",
    "you need to",
    "you'll",
    "can you",
    "could you",
    "would you",
    "please",
    "let's",
    "let us",
    "need to",
    "have to",
    "action item",
    "action items",
    "to-do",
    "todo",
    "next step",
    "follow up",
    "follow-up",
    "assigned to",
    "take care of",
];

const DECISION_CUES: &[&str] = &[
    "we agreed",
    "we've agreed",
    "agreed to",
    "agreed on",
    "we decided",
    "decision is",
    "the decision",
    "we'll go with",
    "we will go with",
    "let's go with",
    "let us go with",
    "going with",
    "we settled on",
    "final answer",
    "consensus",
    "approved",
    "signed off",
    "sign off",
];

/// Deadlines, longest and most specific first.
const DUE_CUES: &[&str] = &[
    "by end of day",
    "by end of week",
    "by end of month",
    "by tomorrow",
    "by today",
    "before tomorrow",
    "by monday",
    "by tuesday",
    "by wednesday",
    "by thursday",
    "by friday",
    "by saturday",
    "by sunday",
    "before monday",
    "before tuesday",
    "before wednesday",
    "before thursday",
    "before friday",
    "next week",
    "next month",
    "tomorrow",
    "today",
    "asap",
    "eod",
];

/// Sentences containing an obligation or assignment cue.
#[must_use]
pub fn action_items(sentences: &[Sentence]) -> Vec<Signal> {
    scan(sentences, ACTION_CUES, true)
}

/// Sentences containing an agreement or decision cue.
#[must_use]
pub fn decisions(sentences: &[Sentence]) -> Vec<Signal> {
    scan(sentences, DECISION_CUES, false)
}

fn scan(sentences: &[Sentence], cues: &[&str], with_due: bool) -> Vec<Signal> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();

    for sentence in sentences {
        let normalized = text::normalize(&sentence.text);
        if normalized.split_whitespace().count() < 3 {
            continue;
        }
        if !cues.iter().any(|cue| contains_phrase(&normalized, cue)) {
            continue;
        }
        let key = normalized.trim_end_matches(['.', ' ', '!', '?']).to_owned();
        if !seen.insert(key) {
            continue;
        }
        out.push(Signal {
            text: sentence.text.trim().to_owned(),
            speaker: sentence.speaker.clone(),
            start_ms: sentence.start_ms,
            due_hint: if with_due {
                due_hint(&normalized)
            } else {
                None
            },
        });
    }

    out
}

fn due_hint(normalized: &str) -> Option<String> {
    DUE_CUES
        .iter()
        .find(|cue| contains_phrase(normalized, cue))
        .map(|cue| (*cue).to_owned())
}

/// Whether `needle` occurs in `haystack` on word boundaries.
fn contains_phrase(haystack: &str, needle: &str) -> bool {
    let mut offset = 0usize;
    while let Some(found) = haystack[offset..].find(needle) {
        let start = offset + found;
        let end = start + needle.len();
        let before_ok = haystack[..start]
            .chars()
            .next_back()
            .is_none_or(|ch| !ch.is_alphanumeric());
        let after_ok = haystack[end..]
            .chars()
            .next()
            .is_none_or(|ch| !ch.is_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        offset = end;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentence(text: &str, start_ms: u64, speaker: Option<&str>) -> Sentence {
        Sentence {
            text: text.to_owned(),
            start_ms,
            end_ms: start_ms + 1_000,
            speaker: speaker.map(str::to_owned),
        }
    }

    #[test]
    fn finds_assignments_with_speaker_and_timestamp() {
        let items = vec![
            sentence("Welcome everyone to the weekly sync.", 0, Some("Chair")),
            sentence("I'll send the deck to the partners.", 65_000, Some("Alice")),
        ];
        let found = action_items(&items);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].speaker.as_deref(), Some("Alice"));
        assert_eq!(found[0].start_ms, 65_000);
        assert_eq!(found[0].text, "I'll send the deck to the partners.");
    }

    #[test]
    fn recognises_requests_and_polite_instructions() {
        let items = vec![
            sentence("Can you review the budget before Friday?", 1_000, None),
            sentence("Please share the notes with the team.", 2_000, None),
        ];
        assert_eq!(action_items(&items).len(), 2);
    }

    #[test]
    fn extracts_a_deadline_hint() {
        let items = vec![sentence(
            "We need to finalise the contract by end of week.",
            3_000,
            None,
        )];
        let found = action_items(&items);
        assert_eq!(found[0].due_hint.as_deref(), Some("by end of week"));
    }

    #[test]
    fn does_not_treat_plain_statements_as_actions() {
        let items = vec![
            sentence("The office is closed on Monday.", 0, None),
            sentence("Revenue grew by twelve percent last quarter.", 1_000, None),
        ];
        assert!(action_items(&items).is_empty());
    }

    #[test]
    fn duplicates_are_reported_once() {
        let items = vec![
            sentence("I'll update the roadmap.", 0, Some("Bob")),
            sentence("I'll update the roadmap.", 5_000, Some("Bob")),
        ];
        assert_eq!(action_items(&items).len(), 1);
    }

    #[test]
    fn decisions_are_separate_from_actions() {
        let items = vec![
            sentence("We agreed to move the launch to March.", 0, None),
            sentence("I'll tell the customer tomorrow.", 1_000, None),
        ];
        let found = decisions(&items);
        assert_eq!(found.len(), 1);
        assert!(found[0].text.contains("We agreed"));
        assert_eq!(found[0].due_hint, None);
    }

    #[test]
    fn cue_matching_respects_word_boundaries() {
        assert!(contains_phrase("we should ship it", "we should"));
        assert!(!contains_phrase("we shouldn't ship it", "we should"));
        assert!(contains_phrase("i'll go", "i'll"));
    }
}
