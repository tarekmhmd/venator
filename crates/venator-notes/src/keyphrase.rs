//! Keyphrase extraction, RAKE-style, implemented in-crate.
//!
//! Candidate phrases are runs of non-stopwords; each word scores
//! `(degree + frequency) / frequency`, and a phrase scores the sum of its
//! words. No dependency, no model, deterministic output.

use std::collections::HashMap;

use crate::text;

/// A scored keyphrase.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyphrase {
    /// Lower-case phrase, words separated by single spaces.
    pub text: String,
    /// RAKE score; only relative ordering is meaningful.
    pub score: f64,
}

/// Extract up to `limit` keyphrases, best first.
#[must_use]
pub fn extract(text: &str, limit: usize) -> Vec<Keyphrase> {
    if limit == 0 {
        return Vec::new();
    }

    let mut phrases: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    for word in text::words(text) {
        if text::is_stopword(&word) {
            flush(&mut current, &mut phrases);
        } else {
            current.push(word);
        }
    }
    flush(&mut current, &mut phrases);

    if phrases.is_empty() {
        return Vec::new();
    }

    let mut frequency: HashMap<&str, f64> = HashMap::new();
    let mut degree: HashMap<&str, f64> = HashMap::new();
    for phrase in &phrases {
        let neighbours = phrase.len().saturating_sub(1) as f64;
        for word in phrase {
            *frequency.entry(word.as_str()).or_insert(0.0) += 1.0;
            *degree.entry(word.as_str()).or_insert(0.0) += neighbours;
        }
    }

    let mut scored: Vec<Keyphrase> = phrases
        .iter()
        .map(|phrase| {
            let score = phrase
                .iter()
                .map(|word| {
                    let seen = frequency.get(word.as_str()).copied().unwrap_or(0.0);
                    let neighbours = degree.get(word.as_str()).copied().unwrap_or(0.0);
                    if seen > 0.0 {
                        (neighbours + seen) / seen
                    } else {
                        0.0
                    }
                })
                .sum();
            Keyphrase {
                text: phrase.join(" "),
                score,
            }
        })
        .collect();

    scored.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| left.text.cmp(&right.text))
    });
    scored.dedup_by(|left, right| left.text == right.text);
    scored.truncate(limit);
    scored
}

fn flush(current: &mut Vec<String>, phrases: &mut Vec<Vec<String>>) {
    if !current.is_empty() {
        phrases.push(std::mem::take(current));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_multi_word_phrases() {
        let phrases = extract(
            "We reviewed the hiring plan. The hiring plan is the main risk.",
            3,
        );
        assert!(!phrases.is_empty());
        assert_eq!(phrases[0].text, "hiring plan");
    }

    #[test]
    fn stops_at_the_requested_limit() {
        let phrases = extract("alpha beta and gamma delta and epsilon zeta", 2);
        assert_eq!(phrases.len(), 2);
    }

    #[test]
    fn stopwords_only_produces_nothing() {
        assert!(extract("and the of to a in", 5).is_empty());
        assert!(extract("anything", 0).is_empty());
    }

    #[test]
    fn output_is_deterministic_for_equal_scores() {
        let first = extract("alpha beta gamma delta", 4);
        let second = extract("alpha beta gamma delta", 4);
        assert_eq!(first, second);
    }

    #[test]
    fn scores_are_positive() {
        let phrases = extract("platform hiring platform budget", 2);
        assert!(phrases.iter().all(|phrase| phrase.score > 0.0));
    }
}
