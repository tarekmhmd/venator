//! Versioned schema migrations driven by SQLite's `user_version` pragma.
//!
//! Append new migrations to [`MIGRATIONS`]; never edit an applied one.

use rusqlite::Connection;
use venator_core::error::{Error, Result};

/// Ordered list of migrations; index + 1 is the resulting schema version.
pub const MIGRATIONS: &[&str] = &[
    MIGRATION_001,
    MIGRATION_002,
    MIGRATION_003,
    MIGRATION_004,
    MIGRATION_005,
    MIGRATION_006,
];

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

/// Courses and lessons for the learning-platform model.
const MIGRATION_002: &str = r#"
CREATE TABLE courses (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    title       TEXT    NOT NULL,
    description TEXT    NOT NULL DEFAULT '',
    tags        TEXT    NOT NULL DEFAULT '[]',
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

CREATE TABLE lessons (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    course_id    INTEGER NULL REFERENCES courses(id) ON DELETE SET NULL,
    title        TEXT    NOT NULL,
    source_kind  TEXT    NOT NULL,
    source_uri   TEXT    NOT NULL,
    source_title TEXT    NULL,
    status       TEXT    NOT NULL DEFAULT 'pending',
    note_id      INTEGER NULL REFERENCES notes(id) ON DELETE SET NULL,
    error        TEXT    NULL,
    progress_pct INTEGER NOT NULL DEFAULT 0,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL
);

CREATE INDEX idx_lessons_course_id ON lessons(course_id);
CREATE INDEX idx_lessons_updated_at ON lessons(updated_at DESC);
"#;

/// Conversations and messages (persistent chat).
const MIGRATION_003: &str = r#"
CREATE TABLE conversations (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    title       TEXT    NOT NULL,
    kind        TEXT    NOT NULL DEFAULT 'general', -- general | course
    course_id   INTEGER NULL REFERENCES courses(id) ON DELETE SET NULL,
    pinned      INTEGER NOT NULL DEFAULT 0,
    archived    INTEGER NOT NULL DEFAULT 0,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
CREATE INDEX idx_conversations_updated_at ON conversations(updated_at DESC);

CREATE TABLE messages (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    role            TEXT    NOT NULL, -- user | assistant | system
    content         TEXT    NOT NULL,
    provenance      TEXT    NOT NULL DEFAULT 'user_provided',
    created_at      INTEGER NOT NULL
);
CREATE INDEX idx_messages_conversation_id ON messages(conversation_id, id ASC);
"#;

/// Generated lesson artifacts (source-preserving / AI enrichment), versioned.
const MIGRATION_004: &str = r#"
CREATE TABLE lesson_artifacts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    lesson_id       INTEGER NOT NULL REFERENCES lessons(id) ON DELETE CASCADE,
    kind            TEXT    NOT NULL, -- lesson_markdown | ai_enrichment
    provenance      TEXT    NOT NULL, -- source_derived | ai_generated
    version         INTEGER NOT NULL DEFAULT 1,
    content         TEXT    NOT NULL,
    model_name      TEXT    NULL,
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL
);
CREATE INDEX idx_lesson_artifacts_lesson_kind ON lesson_artifacts(lesson_id, kind, version DESC);
"#;

/// Study tools: flashcards, quiz questions, bookmarks, progress.
const MIGRATION_005: &str = r#"
CREATE TABLE study_items (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    lesson_id   INTEGER NULL REFERENCES lessons(id) ON DELETE CASCADE,
    course_id   INTEGER NULL REFERENCES courses(id) ON DELETE CASCADE,
    kind        TEXT    NOT NULL, -- flashcard | quiz | bookmark | note
    front       TEXT    NOT NULL DEFAULT '',
    back        TEXT    NOT NULL DEFAULT '',
    options     TEXT    NOT NULL DEFAULT '[]',
    answer      TEXT    NOT NULL DEFAULT '',
    provenance  TEXT    NOT NULL DEFAULT 'source_derived',
    status      TEXT    NOT NULL DEFAULT 'active', -- active | done | archived
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
CREATE INDEX idx_study_items_lesson ON study_items(lesson_id, kind);
CREATE TABLE lesson_progress (
    lesson_id   INTEGER PRIMARY KEY REFERENCES lessons(id) ON DELETE CASCADE,
    completed   INTEGER NOT NULL DEFAULT 0,
    last_score  INTEGER NULL,
    notes       TEXT    NOT NULL DEFAULT '',
    updated_at  INTEGER NOT NULL
);
"#;

/// Course -> Sections -> Lessons -> Topics hierarchy.
const MIGRATION_006: &str = r#"
CREATE TABLE sections (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    course_id   INTEGER NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    title       TEXT    NOT NULL,
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
CREATE INDEX idx_sections_course ON sections(course_id, position, id);
CREATE TABLE topics (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    lesson_id   INTEGER NOT NULL REFERENCES lessons(id) ON DELETE CASCADE,
    title       TEXT    NOT NULL,
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
CREATE INDEX idx_topics_lesson ON topics(lesson_id, position, id);
ALTER TABLE lessons ADD COLUMN section_id INTEGER NULL REFERENCES sections(id) ON DELETE SET NULL;
ALTER TABLE lessons ADD COLUMN position INTEGER NOT NULL DEFAULT 0;
"#;
