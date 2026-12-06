//! Versioned schema migrations driven by SQLite's `user_version` pragma.
//!
//! Append new migrations to [`MIGRATIONS`]; never edit an applied one.

use rusqlite::Connection;
use venator_core::error::{Error, Result};

/// Ordered list of migrations; index + 1 is the resulting schema version.
pub const MIGRATIONS: &[&str] = &[MIGRATION_001];

/// Notes table plus an external-content FTS5 index kept in sync by triggers.
const MIGRATION_001: &str = r#"
CREATE TABLE notes (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    title      TEXT    NOT NULL,
    body       TEXT    NOT NULL,
    tags       TEXT    NOT NULL DEFAULT '[]',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX idx_notes_updated_at ON notes(updated_at DESC);

CREATE VIRTUAL TABLE notes_fts USING fts5(
    title,
    body,
    tags,
    content = 'notes',
    content_rowid = 'id',
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER notes_after_insert AFTER INSERT ON notes BEGIN
    INSERT INTO notes_fts(rowid, title, body, tags)
    VALUES (new.id, new.title, new.body, new.tags);
END;

CREATE TRIGGER notes_after_delete AFTER DELETE ON notes BEGIN
    INSERT INTO notes_fts(notes_fts, rowid, title, body, tags)
    VALUES ('delete', old.id, old.title, old.body, old.tags);
END;

CREATE TRIGGER notes_after_update AFTER UPDATE ON notes BEGIN
    INSERT INTO notes_fts(notes_fts, rowid, title, body, tags)
    VALUES ('delete', old.id, old.title, old.body, old.tags);
    INSERT INTO notes_fts(rowid, title, body, tags)
    VALUES (new.id, new.title, new.body, new.tags);
END;
"#;

/// Apply every migration newer than the database's current `user_version`.
pub fn run(conn: &Connection) -> Result<()> {
    let current: i64 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(crate::map_sqlite)?;
    let supported = MIGRATIONS.len() as i64;

    if current > supported {
        return Err(Error::store(format!(
            "database schema v{current} is newer than supported v{supported}"
        )));
    }

    for (index, migration) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let transaction = conn.unchecked_transaction().map_err(crate::map_sqlite)?;
        transaction
            .execute_batch(migration)
            .map_err(crate::map_sqlite)?;
        transaction
            .pragma_update(None, "user_version", index as i64 + 1)
            .map_err(crate::map_sqlite)?;
        transaction.commit().map_err(crate::map_sqlite)?;
    }

    Ok(())
}
