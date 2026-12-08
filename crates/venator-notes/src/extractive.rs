//! Extractive summarisation.
//!
//! Sentences are scored by term specificity and position, then selected with a
//! maximal-marginal-relevance pass so the summary does not repeat itself. Every
//! output sentence is copied verbatim from the transcript, which makes
//! hallucination structurally impossible.

use std::collections::{HashMap, HashSet};

use crate::chunk::Sentence;
use crate::text;

const MAX_SENTENCES: usize = 5;
const SIMILARITY_PENALTY: f64 = 0.6;

/// Indices of the sentences chosen for the summary, in transcript order.
///
/// Returns an empty vector for an empty transcript or `max == 0`.
#[must_use]
pub fn rank(sentences: &[Sentence], max: usize) -> Vec<usize> {
    if max == 0 || sentences.is_empty() {
        return Vec::new();
    }

    let documents: Vec<Vec<String>> = sentences
        .iter()
        .map(|sentence| text::content_terms(&sentence.text))
        .collect();
    let document_count = sentences.len() as f64;

    let mut frequency: HashMap<&str, usize> = HashMap::new();
    for document in &documents {
        let unique: HashSet<&str> = document.iter().map(String::as_str).collect();
        for term in unique {
            *frequency.entry(term).or_insert(0) += 1;
        }
    }

    let scores: Vec<f64> = documents
        .iter()
        .enumerate()
        .map(|(index, document)| {
            score(index, sentences.len(), document, &frequency, document_count)
        })
        .collect();

    let mut selected: Vec<usize> = Vec::with_capacity(max.min(sentences.len()));
    let mut used = vec![false; sentences.len()];

    while selected.len() < max.min(sentences.len()) {
        let mut best: Option<(usize, f64)> = None;
        for (index, document) in documents.iter().enumerate() {
            if used[index] {
                continue;
            }
            let similarity = selected
                .iter()
                .map(|&chosen| jaccard(document, &documents[chosen]))
                .fold(0.0_f64, f64::max);
            let value = scores[index] - SIMILARITY_PENALTY * similarity;
            if best.is_none_or(|(_, current)| value > current) {
                best = Some((index, value));
            }
        }

        let Some((chosen, _)) = best else {
            break;
        };
        used[chosen] = true;
        selected.push(chosen);
    }

    selected.sort_unstable();
    selected
}

/// Default summary length used by the note builder.
#[must_use]
pub fn default_limit() -> usize {
    MAX_SENTENCES
}

fn score(
    index: usize,
    count: usize,
    document: &[String],
    frequency: &HashMap<&str, usize>,
    document_count: f64,
) -> f64 {
    if document.len() < 3 {
        return 0.0;
    }

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for term in document {
        *counts.entry(term.as_str()).or_insert(0) += 1;
    }

    let mut total = 0.0;
    for (term, occurrences) in &counts {
        let seen_in = frequency.get(term).copied().unwrap_or(1) as f64;
        let idf = (document_count / seen_in).ln() + 1.0;
        total += *occurrences as f64 * idf;
    }
    let mut score = total / (document.len() as f64).sqrt();

    // Openings and closings carry disproportionate signal in meetings.
    if index < 2 {
        score *= 1.25;
    }
    if index + 1 == count {
        score *= 1.1;
    }

    let length = document.len();
    if length > 45 {
        score *= 0.6;
    } else if length < 5 {
        score *= 0.7;
    }

    score
}

fn jaccard(left: &[String], right: &[String]) -> f64 {
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    let left: HashSet<&str> = left.iter().map(String::as_str).collect();
    let right: HashSet<&str> = right.iter().map(String::as_str).collect();
    let intersection = left.intersection(&right).count() as f64;
    let union = left.union(&right).count() as f64;
    if union == 0.0 {
        0.0
    } else {
        intersection / union
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentence(text: &str) -> Sentence {
        Sentence {
            text: text.to_owned(),
            start_ms: 0,
            end_ms: 1_000,
            speaker: None,
        }
    }

    #[test]
    fn empty_input_ranks_nothing() {
        assert!(rank(&[], 3).is_empty());
        assert!(rank(&[sentence("One sentence.")], 0).is_empty());
    }

    #[test]
    fn selects_fewer_sentences_than_requested_when_input_is_short() {
        let items = vec![sentence("We shipped the beta to two partners today.")];
        assert_eq!(rank(&items, 5), vec![0]);
    }

    #[test]
    fn prefers_the_repeated_topic_over_filler() {
        let items = vec![
            sentence("Okay so everybody is here and we can begin."),
            sentence("The hiring plan for the platform team is behind schedule."),
            sentence("Hiring is the main risk for the platform team this quarter."),
            sentence("Anyway that is all from me."),
        ];
        let chosen = rank(&items, 2);
        assert!(chosen.contains(&1), "{chosen:?}");
        assert!(chosen.contains(&2), "{chosen:?}");
        assert!(!chosen.contains(&0), "{chosen:?}");
    }

    #[test]
    fn returned_indices_are_in_transcript_order() {
        let items = vec![
            sentence("Alpha beta gamma delta epsilon."),
            sentence("Unrelated chatter about lunch and traffic."),
            sentence("Alpha beta gamma delta epsilon again."),
        ];
        let chosen = rank(&items, 3);
        let mut sorted = chosen.clone();
        sorted.sort_unstable();
        assert_eq!(chosen, sorted);
    }

    #[test]
    fn near_duplicates_are_not_both_selected() {
        let items = vec![
            sentence("We agreed to move the launch to March because testing slipped."),
            sentence("We agreed to move the launch to March because testing slipped again."),
            sentence("The budget review is scheduled for next Thursday afternoon."),
        ];
        let chosen = rank(&items, 2);
        assert_eq!(chosen.len(), 2);
        assert!(
            !(chosen.contains(&0) && chosen.contains(&1)),
            "duplicates selected: {chosen:?}"
        );
    }
}
