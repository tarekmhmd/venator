//! `rusqlite` implementation of [`Store`].

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension};
use venator_core::domain::{Note, NoteHit, NoteId};
use venator_core::error::{Error, Result};
use venator_core::traits::Store;

use crate::migrations;

/// Thread-safe SQLite-backed note store.
///
/// A single connection is guarded by a mutex; the pipeline writes from one
/// worker thread and the UI reads from another.
pub struct SqliteStore {
    conn: Mutex<Connection>,
}

impl SqliteStore {
    /// Open (or create) a database file and migrate it.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path).map_err(crate::map_sqlite)?;
        Self::from_connection(conn)
    }

    /// Open an ephemeral database, useful for tests and previews.
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().map_err(crate::map_sqlite)?;
        Self::from_connection(conn)
    }

    fn from_connection(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )
        .map_err(crate::map_sqlite)?;
        migrations::run(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| Error::store("database lock poisoned"))
    }

    /// Current schema version stored in the database.
    pub fn schema_version(&self) -> Result<i64> {
        self.lock()?
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(crate::map_sqlite)
    }

    fn recent(&self, limit: u32) -> Result<Vec<NoteHit>> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT id, title, substr(body, 1, 160), 0.0
                 FROM notes
                 ORDER BY updated_at DESC, id DESC
                 LIMIT ?1",
            )
            .map_err(crate::map_sqlite)?;
        let rows = statement
            .query_map(params![i64::from(limit)], |row| {
                Ok(NoteHit {
                    id: NoteId(row.get(0)?),
                    title: row.get(1)?,
                    snippet: row.get(2)?,
                    score: row.get(3)?,
                })
            })
            .map_err(crate::map_sqlite)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite)
    }

    fn full_text(&self, query: &str, limit: u32) -> Result<Vec<NoteHit>> {
        let conn = self.lock()?;
        let mut statement = conn
            .prepare(
                "SELECT n.id, n.title, snippet(notes_fts, 1, '[', ']', '…', 12), bm25(notes_fts)
                 FROM notes_fts
                 JOIN notes n ON n.id = notes_fts.rowid
                 WHERE notes_fts MATCH ?1
                 ORDER BY bm25(notes_fts), n.updated_at DESC
                 LIMIT ?2",
            )
            .map_err(crate::map_sqlite)?;
        let rows = statement
            .query_map(params![query, i64::from(limit)], |row| {
                Ok(NoteHit {
                    id: NoteId(row.get(0)?),
                    title: row.get(1)?,
                    snippet: row.get(2)?,
                    score: row.get(3)?,
                })
            })
            .map_err(crate::map_sqlite)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite)
    }
}

impl Store for SqliteStore {
    fn save(&self, note: &Note) -> Result<NoteId> {
        let conn = self.lock()?;
        let tags = serde_json::to_string(&note.tags)
            .map_err(|error| Error::store(format!("cannot serialise tags: {error}")))?;

        match note.id {
            Some(id) => {
                let changed = conn
                    .execute(
                        "UPDATE notes
                         SET title = ?1, body = ?2, tags = ?3, updated_at = ?4
                         WHERE id = ?5",
                        params![note.title, note.body, tags, note.updated_at_ms, id.0],
                    )
                    .map_err(crate::map_sqlite)?;
                if changed == 0 {
                    return Err(Error::store(format!("note {id} does not exist")));
                }
                Ok(id)
            }
            None => {
                conn.execute(
                    "INSERT INTO notes (title, body, tags, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        note.title,
                        note.body,
                        tags,
                        note.created_at_ms,
                        note.updated_at_ms
                    ],
                )
                .map_err(crate::map_sqlite)?;
                Ok(NoteId(conn.last_insert_rowid()))
            }
        }
    }

    fn get(&self, id: NoteId) -> Result<Option<Note>> {
        let conn = self.lock()?;
        let row = conn
            .query_row(
                "SELECT title, body, tags, created_at, updated_at FROM notes WHERE id = ?1",
                params![id.0],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()
            .map_err(crate::map_sqlite)?;

        match row {
            None => Ok(None),
            Some((title, body, tags_json, created_at_ms, updated_at_ms)) => {
                let tags = serde_json::from_str(&tags_json).map_err(|error| {
                    Error::store(format!("invalid tags for note {id}: {error}"))
                })?;
                Ok(Some(Note {
                    id: Some(id),
                    title,
                    body,
                    tags,
                    created_at_ms,
                    updated_at_ms,
                }))
            }
        }
    }

    fn search(&self, query: &str, limit: u32) -> Result<Vec<NoteHit>> {
        match fts_query(query) {
            Some(matched) => self.full_text(&matched, limit),
            None => self.recent(limit),
        }
    }

    fn delete(&self, id: NoteId) -> Result<bool> {
        let conn = self.lock()?;
        let changed = conn
            .execute("DELETE FROM notes WHERE id = ?1", params![id.0])
            .map_err(crate::map_sqlite)?;
        Ok(changed > 0)
    }
}

/// Turn arbitrary user input into a safe FTS5 query.
///
/// Every term is quoted, so FTS operators (`AND`, `NEAR`, `*`, parentheses,
/// quotes) are treated as literal text instead of syntax.
fn fts_query(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                ' '
            }
        })
        .collect();
    let terms: Vec<&str> = cleaned.split_whitespace().collect();
    if terms.is_empty() {
        return None;
    }
    Some(
        terms
            .iter()
            .map(|term| format!("\"{term}\""))
            .collect::<Vec<_>>()
            .join(" "),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn memory_store() -> SqliteStore {
        SqliteStore::open_in_memory().expect("in-memory database")
    }

    fn note(title: &str, body: &str) -> Note {
        Note::new(title, body)
    }

    fn temp_db_path(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "venator-store-{}-{label}-{nanos}.db",
            std::process::id()
        ))
    }

    fn cleanup(path: &Path) {
        let _ = std::fs::remove_file(path);
        for suffix in ["-wal", "-shm"] {
            let mut sidecar = path.as_os_str().to_owned();
            sidecar.push(suffix);
            let _ = std::fs::remove_file(PathBuf::from(sidecar));
        }
    }

    #[test]
    fn migrates_to_latest_schema() {
        let store = memory_store();
        assert_eq!(store.schema_version().expect("version"), 1);
    }

    #[test]
    fn bundled_sqlite_has_fts5() {
        let store = memory_store();
        assert!(store.search("anything", 10).expect("fts5 query").is_empty());
    }

    #[test]
    fn save_then_get_round_trips() {
        let store = memory_store();
        let saved = note("Standup", "Discussed the scaffold").with_tags(["meeting", "daily"]);
        let id = store.save(&saved).expect("save");

        let loaded = store.get(id).expect("get").expect("note exists");
        assert_eq!(loaded.id, Some(id));
        assert_eq!(loaded.title, "Standup");
        assert_eq!(loaded.body, "Discussed the scaffold");
        assert_eq!(loaded.tags, vec!["meeting".to_owned(), "daily".to_owned()]);
        assert_eq!(loaded.created_at_ms, saved.created_at_ms);
    }

    #[test]
    fn get_unknown_note_is_none() {
        assert!(memory_store().get(NoteId(42)).expect("get").is_none());
    }

    #[test]
    fn update_existing_note() {
        let store = memory_store();
        let id = store.save(&note("Alpha", "first body")).expect("save");
        let mut stored = store.get(id).expect("get").expect("exists");
        stored.body = "second body".to_owned();
        stored.updated_at_ms += 1;
        assert_eq!(store.save(&stored).expect("update"), id);

        let reloaded = store.get(id).expect("get").expect("exists");
        assert_eq!(reloaded.body, "second body");
    }

    #[test]
    fn update_missing_note_is_an_error() {
        let store = memory_store();
        let mut ghost = note("Ghost", "not persisted");
        ghost.id = Some(NoteId(999));
        let err = store.save(&ghost).expect_err("must fail");
        assert!(matches!(err, Error::Store(_)));
    }

    #[test]
    fn search_finds_body_and_tags() {
        let store = memory_store();
        store
            .save(&note("Rust notes", "Ownership and borrow checking"))
            .expect("save");
        store
            .save(&note("Groceries", "Milk, eggs, bread").with_tags(["shopping"]))
            .expect("save");

        let hits = store.search("ownership", 10).expect("search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Rust notes");
        assert!(hits[0].snippet.contains("[Ownership]"));

        let tagged = store.search("shopping", 10).expect("search tags");
        assert_eq!(tagged.len(), 1);
        assert_eq!(tagged[0].title, "Groceries");
    }

    #[test]
    fn search_reflects_updates_and_deletes() {
        let store = memory_store();
        let id = store.save(&note("Alpha", "original text")).expect("save");

        let mut stored = store.get(id).expect("get").expect("exists");
        stored.body = "replacement text".to_owned();
        store.save(&stored).expect("update");

        assert!(store.search("original", 10).expect("old search").is_empty());
        assert_eq!(
            store.search("replacement", 10).expect("new search").len(),
            1
        );

        assert!(store.delete(id).expect("delete"));
        assert!(store
            .search("replacement", 10)
            .expect("after delete")
            .is_empty());
        assert!(!store.delete(id).expect("second delete"));
    }

    #[test]
    fn empty_search_returns_recent_notes() {
        let store = memory_store();
        store.save(&note("First", "one")).expect("save");
        store.save(&note("Second", "two")).expect("save");

        let hits = store.search("   ", 10).expect("recent");
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].title, "Second");
    }

    #[test]
    fn fts_syntax_in_user_input_is_harmless() {
        let store = memory_store();
        store
            .save(&note("Rust", "safe systems programming"))
            .expect("save");
        let hits = store
            .search("rust AND (\"unbalanced", 10)
            .expect("sanitised query");
        assert!(hits.is_empty(), "quoted operators must not match this note");
    }

    #[test]
    fn persists_across_reopen() {
        let path = temp_db_path("reopen");
        let id = {
            let store = SqliteStore::open(&path).expect("open");
            store
                .save(&note("Persisted", "survives reopen"))
                .expect("save")
        };
        {
            let store = SqliteStore::open(&path).expect("reopen");
            assert_eq!(store.schema_version().expect("version"), 1);
            let loaded = store.get(id).expect("get").expect("exists");
            assert_eq!(loaded.title, "Persisted");
            assert_eq!(store.search("survives", 10).expect("search").len(), 1);
        }
        cleanup(&path);
    }
}
