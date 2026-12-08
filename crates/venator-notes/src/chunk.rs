//! Sentence splitting and budget-bounded chunking.
//!
//! Timestamps are carried through from [`venator_core::TranscriptSegment`] so
//! every extracted sentence can be traced back to a playable position.

use venator_core::{Transcript, TranscriptSegment};

/// One sentence of the transcript with the timing of the segment it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sentence {
    /// Sentence text, trimmed.
    pub text: String,
    /// Approximate start, interpolated inside the source segment.
    pub start_ms: u64,
    /// Approximate end, interpolated inside the source segment.
    pub end_ms: u64,
    /// Speaker label when the ASR/diarizer provided one.
    pub speaker: Option<String>,
}

/// A contiguous run of sentences that fits a character budget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    /// Indices into the sentence slice, in order.
    pub sentences: Vec<usize>,
    /// Start of the first sentence in the chunk.
    pub start_ms: u64,
    /// End of the last sentence in the chunk.
    pub end_ms: u64,
}

/// Split every transcript segment into sentences.
#[must_use]
pub fn sentences(transcript: &Transcript) -> Vec<Sentence> {
    let mut out = Vec::new();
    for segment in &transcript.segments {
        out.extend(segment_sentences(segment));
    }
    out
}

/// Split a transcript into chunks of at most `max_chars` characters.
///
/// A single sentence longer than the budget is kept whole, because cutting it
/// would break the timestamp mapping. `overlap` repeats that many trailing
/// sentences at the start of the next chunk for map-reduce context.
#[must_use]
pub fn chunks(sentences: &[Sentence], max_chars: usize, overlap: usize) -> Vec<Chunk> {
    if sentences.is_empty() {
        return Vec::new();
    }

    let budget = max_chars.max(1);
    let mut out = Vec::new();
    let mut start = 0usize;

    while start < sentences.len() {
        let mut end = start;
        let mut size = 0usize;
        while end < sentences.len() {
            let addition = sentences[end].text.len();
            if end > start && size + addition > budget {
                break;
            }
            size += addition;
            end += 1;
        }

        let slice = &sentences[start..end];
        out.push(Chunk {
            sentences: (start..end).collect(),
            start_ms: slice.first().map_or(0, |sentence| sentence.start_ms),
            end_ms: slice.last().map_or(0, |sentence| sentence.end_ms),
        });

        if end >= sentences.len() {
            break;
        }
        let advance = end.saturating_sub(overlap);
        start = if advance <= start { end } else { advance };
    }

    out
}

fn segment_sentences(segment: &TranscriptSegment) -> Vec<Sentence> {
    let text = segment.text.trim();
    if text.is_empty() {
        return Vec::new();
    }

    let pieces = split_sentences(text);
    if pieces.is_empty() {
        return Vec::new();
    }

    let total: usize = pieces.iter().map(|piece| piece.len()).sum();
    let span = segment.end_ms.saturating_sub(segment.start_ms);
    let speaker = segment
        .speaker
        .clone()
        .filter(|label| !label.trim().is_empty());

    let mut out = Vec::with_capacity(pieces.len());
    let mut consumed = 0usize;
    for piece in pieces {
        let start_offset = interpolate(span, consumed, total);
        consumed += piece.len();
        let end_offset = interpolate(span, consumed, total).max(start_offset);
        out.push(Sentence {
            text: piece.trim().to_owned(),
            start_ms: segment.start_ms.saturating_add(start_offset),
            end_ms: segment.start_ms.saturating_add(end_offset),
            speaker: speaker.clone(),
        });
    }
    out
}

fn interpolate(span: u64, consumed: usize, total: usize) -> u64 {
    if total == 0 {
        return 0;
    }
    let consumed = u64::try_from(consumed).unwrap_or(u64::MAX);
    let total = u64::try_from(total).unwrap_or(1);
    span.saturating_mul(consumed) / total
}

/// Split prose on sentence terminators, keeping the terminator.
#[must_use]
pub fn split_sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut iter = text.char_indices().peekable();

    while let Some((index, ch)) = iter.next() {
        if !is_terminator(ch) {
            continue;
        }

        let mut end = index + ch.len_utf8();
        while let Some(&(next_index, next_ch)) = iter.peek() {
            if is_terminator(next_ch) || is_closing(next_ch) {
                end = next_index + next_ch.len_utf8();
                iter.next();
            } else {
                break;
            }
        }

        let followed_by_space = iter
            .peek()
            .is_none_or(|(_, next_ch)| next_ch.is_whitespace());
        if !followed_by_space || is_abbreviation(&text[start..index]) {
            continue;
        }

        let piece = text[start..end].trim();
        if !piece.is_empty() {
            out.push(piece);
        }
        start = end;
    }

    let tail = text[start..].trim();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

fn is_terminator(ch: char) -> bool {
    matches!(ch, '.' | '!' | '?' | '\u{2026}' | '。' | '！' | '？')
}

fn is_closing(ch: char) -> bool {
    matches!(
        ch,
        '"' | '\'' | '\u{201d}' | '\u{2019}' | ')' | ']' | '\u{300d}' | '\u{300f}'
    )
}

/// Guessing abbreviations is better than splitting "Dr. Chen" into two
/// sentences; the cost of a wrong guess is one merged sentence, not lost text.
fn is_abbreviation(prefix: &str) -> bool {
    let last = prefix.split_whitespace().next_back().unwrap_or("");
    if last.chars().count() == 1 && last.chars().next().is_some_and(char::is_uppercase) {
        return true;
    }
    let cleaned: String = last
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    matches!(
        cleaned.as_str(),
        "mr" | "mrs"
            | "ms"
            | "dr"
            | "prof"
            | "sr"
            | "jr"
            | "vs"
            | "etc"
            | "eg"
            | "ie"
            | "approx"
            | "st"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentence(text: &str, start_ms: u64) -> Sentence {
        Sentence {
            text: text.to_owned(),
            start_ms,
            end_ms: start_ms + 1_000,
            speaker: None,
        }
    }

    fn segment(text: &str, start_ms: u64, end_ms: u64) -> TranscriptSegment {
        TranscriptSegment {
            start_ms,
            end_ms,
            text: text.to_owned(),
            speaker: None,
        }
    }

    #[test]
    fn empty_transcript_produces_no_sentences() {
        assert!(sentences(&Transcript::default()).is_empty());
    }

    #[test]
    fn splits_on_terminators_and_keeps_them() {
        assert_eq!(
            split_sentences("We shipped it. Did we? Yes!"),
            vec!["We shipped it.", "Did we?", "Yes!"]
        );
    }

    #[test]
    fn does_not_split_abbreviations_or_initials() {
        assert_eq!(
            split_sentences("Dr. Chen met J. Smith at 3.5 pm. It went well."),
            vec!["Dr. Chen met J. Smith at 3.5 pm.", "It went well."]
        );
    }

    #[test]
    fn absorbs_trailing_quotes_into_the_sentence() {
        assert_eq!(
            split_sentences("\"Ship it.\" Then we rest."),
            vec!["\"Ship it.\"", "Then we rest."]
        );
    }

    #[test]
    fn timestamps_are_interpolated_inside_a_segment() {
        let transcript = Transcript {
            segments: vec![segment("First part. Second part.", 10_000, 20_000)],
            language: None,
            duration_ms: 20_000,
        };
        let split = sentences(&transcript);
        assert_eq!(split.len(), 2);
        // "First part." is 11 of the 23 bytes in the segment, so the second
        // sentence starts proportionally later than the segment midpoint.
        let boundary = 10_000 + 10_000 * 11 / 23;
        assert_eq!(split[0].start_ms, 10_000);
        assert_eq!(split[0].end_ms, boundary);
        assert_eq!(split[1].start_ms, boundary);
        assert_eq!(split[1].end_ms, 20_000);
    }

    #[test]
    fn speaker_is_carried_to_every_sentence() {
        let transcript = Transcript {
            segments: vec![TranscriptSegment {
                speaker: Some("Alice".to_owned()),
                ..segment("One. Two.", 0, 2_000)
            }],
            language: None,
            duration_ms: 2_000,
        };
        let split = sentences(&transcript);
        assert!(split
            .iter()
            .all(|item| item.speaker.as_deref() == Some("Alice")));
    }

    #[test]
    fn chunks_respect_the_budget() {
        let items = vec![
            sentence("aaaaaaaaaa", 0),
            sentence("bbbbbbbbbb", 1_000),
            sentence("cccccccccc", 2_000),
            sentence("dddddddddd", 3_000),
        ];
        let split = chunks(&items, 30, 0);
        assert_eq!(split.len(), 2);
        assert_eq!(split[0].sentences, vec![0, 1, 2]);
        assert_eq!(split[1].sentences, vec![3]);
    }

    #[test]
    fn chunks_overlap_when_asked() {
        let items = vec![
            sentence("aaaaaaaaaa", 0),
            sentence("bbbbbbbbbb", 1_000),
            sentence("cccccccccc", 2_000),
            sentence("dddddddddd", 3_000),
        ];
        let split = chunks(&items, 30, 1);
        assert_eq!(split[0].sentences, vec![0, 1, 2]);
        assert_eq!(split[1].sentences, vec![2, 3]);
    }

    #[test]
    fn oversized_sentence_is_kept_whole() {
        let items = vec![sentence(&"x".repeat(100), 0), sentence("short", 1_000)];
        let split = chunks(&items, 10, 0);
        assert_eq!(split[0].sentences, vec![0]);
        assert_eq!(split[1].sentences, vec![1]);
    }
}
