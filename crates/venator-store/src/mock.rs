//! In-memory [`Store`] mock for tests and UI previews.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard};

use venator_core::domain::{Note, NoteHit, NoteId};
use venator_core::error::{Error, Result};
use venator_core::traits::Store;

/// Thread-safe in-memory store with case-insensitive substring search.
#[derive(Debug, Default)]
pub struct MockStore {
    next_id: AtomicI64,
    notes: Mutex<HashMap<NoteId, Note>>,
}

impl MockStore {
    /// Create an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of stored notes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.notes.lock().map(|notes| notes.len()).unwrap_or(0)
    }

    /// True when nothing is stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> Result<MutexGuard<'_, HashMap<NoteId, Note>>> {
        self.notes
            .lock()
            .map_err(|_| Error::store("mock store lock poisoned"))
    }
}

impl Store for MockStore {
    fn save(&self, note: &Note) -> Result<NoteId> {
        let mut notes = self.lock()?;
        let id = match note.id {
            Some(id) => {
                if !notes.contains_key(&id) {
                    return Err(Error::store(format!("note {id} does not exist")));
                }
                id
            }
            None => NoteId(self.next_id.fetch_add(1, Ordering::SeqCst) + 1),
        };

        let mut stored = note.clone();
        stored.id = Some(id);
        notes.insert(id, stored);
        Ok(id)
    }

    fn get(&self, id: NoteId) -> Result<Option<Note>> {
        Ok(self.lock()?.get(&id).cloned())
    }

    fn search(&self, query: &str, limit: u32) -> Result<Vec<NoteHit>> {
        let needle = query.trim().to_lowercase();
        let notes = self.lock()?;

        let mut hits: Vec<(i64, NoteHit)> = notes
            .iter()
            .filter(|(_, note)| {
                needle.is_empty()
                    || note.title.to_lowercase().contains(&needle)
                    || note.body.to_lowercase().contains(&needle)
                    || note
                        .tags
                        .iter()
                        .any(|tag| tag.to_lowercase().contains(&needle))
            })
            .map(|(id, note)| {
                (
                    note.updated_at_ms,
                    NoteHit {
                        id: *id,
                        title: note.title.clone(),
                        snippet: note.body.chars().take(160).collect(),
                        score: 0.0,
                    },
                )
            })
            .collect();

        hits.sort_by_key(|left| std::cmp::Reverse(left.0));
        Ok(hits
            .into_iter()
            .take(limit as usize)
            .map(|(_, hit)| hit)
            .collect())
    }

    fn delete(&self, id: NoteId) -> Result<bool> {
        Ok(self.lock()?.remove(&id).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(title: &str, body: &str) -> Note {
        Note::new(title, body)
    }

    #[test]
    fn saves_and_reads_notes() {
        let store = MockStore::new();
        let id = store.save(&note("Alpha", "body")).expect("save");
        assert_eq!(store.len(), 1);
        assert_eq!(store.get(id).expect("get").expect("exists").title, "Alpha");
        assert!(store.get(NoteId(99)).expect("get").is_none());
    }

    #[test]
    fn rejects_updates_to_missing_notes() {
        let store = MockStore::new();
        let mut ghost = note("Ghost", "");
        ghost.id = Some(NoteId(5));
        assert!(store.save(&ghost).is_err());
    }

    #[test]
    fn searches_title_body_and_tags() {
        let store = MockStore::new();
        store.save(&note("Rust notes", "ownership")).expect("save");
        store
            .save(&note("Groceries", "milk").with_tags(["shopping"]))
            .expect("save");

        assert_eq!(store.search("ownership", 10).expect("search").len(), 1);
        assert_eq!(store.search("shopping", 10).expect("search").len(), 1);
        assert_eq!(store.search("", 10).expect("recent").len(), 2);
        assert_eq!(store.search("missing", 10).expect("search").len(), 0);
    }

    #[test]
    fn deletes_notes() {
        let store = MockStore::new();
        let id = store.save(&note("Alpha", "")).expect("save");
        assert!(store.delete(id).expect("delete"));
        assert!(!store.delete(id).expect("delete again"));
        assert!(store.is_empty());
    }
}
