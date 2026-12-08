//! Tokenisation shared by the deterministic note engine.
//!
//! Everything here is deliberately dependency-free: the note engine must build
//! and run with no model, no native library and no network access.

/// Lower-case text, fold typographic apostrophes and collapse whitespace.
#[must_use]
pub fn normalize(text: &str) -> String {
    let lowered = text.to_lowercase();
    let mut out = String::with_capacity(lowered.len());
    let mut last_space = true;
    for ch in lowered.chars() {
        let ch = match ch {
            '\u{2019}' | '\u{2018}' => '\'',
            _ => ch,
        };
        if ch.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(ch);
            last_space = false;
        }
    }
    out.trim_end().to_owned()
}

/// Split text into lower-case words, keeping internal apostrophes.
#[must_use]
pub fn words(text: &str) -> Vec<String> {
    let normalized = normalize(text);
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in normalized.chars() {
        if is_word_char(ch) {
            current.push(ch);
        } else if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out.retain(|word| word.chars().any(char::is_alphanumeric));
    out
}

/// True for characters that belong inside a word.
///
/// Unicode combining marks and script marks (Thai, Indic, Arabic diacritics)
/// are not "alphanumeric", but splitting on them would tear a word apart. The
/// punctuation list is a pragmatic guard for CJK and typographic punctuation.
fn is_word_char(ch: char) -> bool {
    if ch.is_alphanumeric() || ch == '\'' {
        return true;
    }
    if ch.is_ascii() || ch.is_whitespace() {
        return false;
    }
    !matches!(
        ch,
        '。' | '、'
            | '，'
            | '．'
            | '！'
            | '？'
            | '；'
            | '：'
            | '「'
            | '」'
            | '『'
            | '』'
            | '（'
            | '）'
            | '【'
            | '】'
            | '—'
            | '–'
            | '…'
            | '«'
            | '»'
            | '“'
            | '”'
            | '‘'
            | '’'
            | '・'
    )
}

/// Words worth scoring: at least two characters, not a stopword.
#[must_use]
pub fn content_terms(text: &str) -> Vec<String> {
    words(text)
        .into_iter()
        .filter(|word| word.chars().count() >= 2 && !is_stopword(word))
        .collect()
}

/// True for common English function words (and common contractions).
#[must_use]
pub fn is_stopword(word: &str) -> bool {
    STOPWORDS.contains(&word)
}

/// Function words removed before scoring. English-only by design; other
/// languages still get sentence extraction, just weaker keyphrases.
const STOPWORDS: &[&str] = &[
    "a",
    "about",
    "above",
    "after",
    "again",
    "against",
    "all",
    "am",
    "an",
    "and",
    "any",
    "are",
    "aren't",
    "as",
    "at",
    "be",
    "because",
    "been",
    "before",
    "being",
    "below",
    "between",
    "both",
    "but",
    "by",
    "can",
    "can't",
    "cannot",
    "could",
    "couldn't",
    "did",
    "didn't",
    "do",
    "does",
    "doesn't",
    "doing",
    "don't",
    "down",
    "during",
    "each",
    "few",
    "for",
    "from",
    "further",
    "had",
    "hadn't",
    "has",
    "hasn't",
    "have",
    "haven't",
    "having",
    "he",
    "he'd",
    "he'll",
    "he's",
    "her",
    "here",
    "here's",
    "hers",
    "herself",
    "him",
    "himself",
    "his",
    "how",
    "how's",
    "i",
    "i'd",
    "i'll",
    "i'm",
    "i've",
    "if",
    "in",
    "into",
    "is",
    "isn't",
    "it",
    "it's",
    "its",
    "itself",
    "let's",
    "me",
    "more",
    "most",
    "mustn't",
    "my",
    "myself",
    "no",
    "nor",
    "not",
    "of",
    "off",
    "on",
    "once",
    "only",
    "or",
    "other",
    "ought",
    "our",
    "ours",
    "ourselves",
    "out",
    "over",
    "own",
    "same",
    "shan't",
    "she",
    "she'd",
    "she'll",
    "she's",
    "should",
    "shouldn't",
    "so",
    "some",
    "such",
    "than",
    "that",
    "that's",
    "the",
    "their",
    "theirs",
    "them",
    "themselves",
    "then",
    "there",
    "there's",
    "these",
    "they",
    "they'd",
    "they'll",
    "they're",
    "they've",
    "this",
    "those",
    "through",
    "to",
    "too",
    "under",
    "until",
    "up",
    "very",
    "was",
    "wasn't",
    "we",
    "we'd",
    "we'll",
    "we're",
    "we've",
    "were",
    "weren't",
    "what",
    "what's",
    "when",
    "when's",
    "where",
    "where's",
    "which",
    "while",
    "who",
    "who's",
    "whom",
    "why",
    "why's",
    "with",
    "won't",
    "would",
    "wouldn't",
    "you",
    "you'd",
    "you'll",
    "you're",
    "you've",
    "your",
    "yours",
    "yourself",
    "yourselves",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_case_apostrophes_and_spaces() {
        assert_eq!(normalize("  We\u{2019}LL   Ship\tIt  "), "we'll ship it");
    }

    #[test]
    fn keeps_contractions_as_one_word() {
        assert_eq!(
            words("I'll ship it, then we're done."),
            vec![
                "i'll".to_owned(),
                "ship".to_owned(),
                "it".to_owned(),
                "then".to_owned(),
                "we're".to_owned(),
                "done".to_owned(),
            ]
        );
    }

    #[test]
    fn content_terms_drop_stopwords_and_single_characters() {
        let terms = content_terms("We should ship the beta to a partner");
        assert_eq!(
            terms,
            vec!["ship".to_owned(), "beta".to_owned(), "partner".to_owned(),]
        );
    }

    #[test]
    fn handles_non_latin_text_without_panicking() {
        assert_eq!(
            words("เราจะส่ง งานพรุ่งนี้"),
            vec!["เราจะส่ง".to_owned(), "งานพรุ่งนี้".to_owned(),]
        );
    }
}
