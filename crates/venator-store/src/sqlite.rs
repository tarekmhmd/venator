//! `rusqlite` implementation of [`Store`].

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension};
use venator_core::domain::{
    Conversation, ConversationId, ConversationKind, Course, CourseId, Lesson, LessonId,
    LessonStatus, Message, MessageId, MessageRole, Note, NoteHit, NoteId, SourceKind, SourceRef,
};
use venator_core::error::{Error, Result};
use venator_core::traits::{ChatStore, CourseStore, Store};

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
                "SELECT n.id, n.title, snippet(notes_fts, 1, '[', ']', 'ÃƒÂ¢Ã¢â€šÂ¬Ã‚Â¦', 12), bm25(notes_fts)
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

impl CourseStore for SqliteStore {
    fn save_course(&self, course: &Course) -> Result<CourseId> {
        let conn = self.lock()?;
        let tags = serde_json::to_string(&course.tags)
            .map_err(|e| Error::store(format!("cannot serialise tags: {e}")))?;
        match course.id {
            Some(id) => {
                let changed = conn.execute(
                    "UPDATE courses SET title=?1, description=?2, tags=?3, updated_at=?4 WHERE id=?5",
                    params![course.title, course.description, tags, course.updated_at_ms, id.0],
                ).map_err(crate::map_sqlite)?;
                if changed == 0 {
                    return Err(Error::store(format!("course {} not found", id.0)));
                }
                Ok(id)
            }
            None => {
                conn.execute(
                    "INSERT INTO courses (title, description, tags, created_at, updated_at) VALUES (?1,?2,?3,?4,?5)",
                    params![course.title, course.description, tags, course.created_at_ms, course.updated_at_ms],
                ).map_err(crate::map_sqlite)?;
                Ok(CourseId(conn.last_insert_rowid()))
            }
        }
    }

    fn get_course(&self, id: CourseId) -> Result<Option<Course>> {
        let conn = self.lock()?;
        let row = conn.query_row(
            "SELECT id, title, description, tags, created_at, updated_at FROM courses WHERE id=?1",
            params![id.0],
            |row| {
                let tags: String = row.get(3)?;
                Ok((CourseId(row.get(0)?), row.get::<_,String>(1)?, row.get::<_,String>(2)?, tags, row.get::<_,i64>(4)?, row.get::<_,i64>(5)?))
            }
        ).optional().map_err(crate::map_sqlite)?;
        row.map(
            |(id, title, description, tags, created_at_ms, updated_at_ms)| {
                let tags = serde_json::from_str(&tags)
                    .map_err(|e| Error::store(format!("cannot decode tags: {e}")))?;
                Ok(Course {
                    id: Some(id),
                    title,
                    description,
                    tags,
                    created_at_ms,
                    updated_at_ms,
                })
            },
        )
        .transpose()
    }

    fn list_courses(&self, limit: u32) -> Result<Vec<Course>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, description, tags, created_at, updated_at FROM courses ORDER BY updated_at DESC LIMIT ?1"
        ).map_err(crate::map_sqlite)?;
        let rows = stmt
            .query_map(params![i64::from(limit)], |row| {
                let tags: String = row.get(3)?;
                Ok((
                    CourseId(row.get(0)?),
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    tags,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            })
            .map_err(crate::map_sqlite)?;
        let mut out = Vec::new();
        for r in rows {
            let (id, title, description, tags, created_at_ms, updated_at_ms) =
                r.map_err(crate::map_sqlite)?;
            let tags = serde_json::from_str(&tags)
                .map_err(|e| Error::store(format!("cannot decode tags: {e}")))?;
            out.push(Course {
                id: Some(id),
                title,
                description,
                tags,
                created_at_ms,
                updated_at_ms,
            });
        }
        Ok(out)
    }

    fn save_lesson(&self, lesson: &Lesson) -> Result<LessonId> {
        let conn = self.lock()?;
        let kind = serde_json::to_string(&lesson.source.kind)
            .map_err(|e| Error::store(format!("kind: {e}")))?;
        let kind = kind.trim_matches('"').to_string();
        let status = serde_json::to_string(&lesson.status)
            .map_err(|e| Error::store(format!("status: {e}")))?;
        let status = status.trim_matches('"').to_string();
        match lesson.id {
            Some(id) => {
                let changed = conn.execute(
                    "UPDATE lessons SET course_id=?1,title=?2,source_kind=?3,source_uri=?4,source_title=?5,status=?6,note_id=?7,error=?8,progress_pct=?9,updated_at=?10,section_id=?11,position=?12 WHERE id=?13",
                    params![lesson.course_id.map(|c| c.0), lesson.title, kind, lesson.source.uri, lesson.source.title, status, lesson.note_id.map(|n| n.0), lesson.error, i64::from(lesson.progress_pct), lesson.updated_at_ms, lesson.section_id, lesson.position, id.0]
                ).map_err(crate::map_sqlite)?;
                if changed == 0 {
                    return Err(Error::store(format!("lesson {} not found", id.0)));
                }
                Ok(id)
            }
            None => {
                conn.execute(
                    "INSERT INTO lessons (course_id,title,source_kind,source_uri,source_title,status,note_id,error,progress_pct,created_at,updated_at,section_id,position) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                    params![lesson.course_id.map(|c| c.0), lesson.title, kind, lesson.source.uri, lesson.source.title, status, lesson.note_id.map(|n| n.0), lesson.error, i64::from(lesson.progress_pct), lesson.created_at_ms, lesson.updated_at_ms, lesson.section_id, lesson.position]
                ).map_err(crate::map_sqlite)?;
                Ok(LessonId(conn.last_insert_rowid()))
            }
        }
    }

    fn get_lesson(&self, id: LessonId) -> Result<Option<Lesson>> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT id,course_id,title,source_kind,source_uri,source_title,status,note_id,error,progress_pct,created_at,updated_at,section_id,position FROM lessons WHERE id=?1",
            params![id.0],
            |row| Ok((
                LessonId(row.get(0)?), row.get::<_,Option<i64>>(1)?, row.get::<_,String>(2)?, row.get::<_,String>(3)?,
                row.get::<_,String>(4)?, row.get::<_,Option<String>>(5)?, row.get::<_,String>(6)?, row.get::<_,Option<i64>>(7)?,
                row.get::<_,Option<String>>(8)?, row.get::<_,i64>(9)?, row.get::<_,i64>(10)?, row.get::<_,i64>(11)?,
                row.get::<_,Option<i64>>(12)?, row.get::<_,i64>(13)?,
            ))
        ).optional().map_err(crate::map_sqlite)?
        .map(|(id,course_id,title,kind,uri,source_title,status,note_id,error,progress_pct,created_at_ms,updated_at_ms,section_id,position)| {
            let kind: SourceKind = serde_json::from_str(&format!("\"{}\"", kind)).map_err(|e| Error::store(format!("bad source kind: {e}")))?;
            let status: LessonStatus = serde_json::from_str(&format!("\"{}\"", status)).map_err(|e| Error::store(format!("bad status: {e}")))?;
            Ok(Lesson { id: Some(id), course_id: course_id.map(CourseId), title, source: SourceRef { kind, uri, title: source_title, accessible: true }, status, note_id: note_id.map(NoteId), error, progress_pct: progress_pct.clamp(0,100) as u8, section_id, position, created_at_ms, updated_at_ms })
        }).transpose()
    }

    fn list_lessons(&self, course_id: Option<CourseId>, limit: u32) -> Result<Vec<Lesson>> {
        let conn = self.lock()?;
        let map_row = |row: &rusqlite::Row<'_>| {
            Ok((
                LessonId(row.get(0)?),
                row.get::<_, Option<i64>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, Option<i64>>(7)?,
                row.get::<_, Option<String>>(8)?,
                row.get::<_, i64>(9)?,
                row.get::<_, i64>(10)?,
                row.get::<_, i64>(11)?,
                row.get::<_, Option<i64>>(12)?,
                row.get::<_, i64>(13)?,
            ))
        };
        let rows: Vec<_> = if let Some(cid) = course_id {
            let mut stmt = conn.prepare("SELECT id,course_id,title,source_kind,source_uri,source_title,status,note_id,error,progress_pct,created_at,updated_at,section_id,position FROM lessons WHERE course_id=?1 ORDER BY position ASC, updated_at DESC LIMIT ?2").map_err(crate::map_sqlite)?;
            let mapped = stmt
                .query_map(params![cid.0, i64::from(limit)], map_row)
                .map_err(crate::map_sqlite)?;
            mapped
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(crate::map_sqlite)?
        } else {
            let mut stmt = conn.prepare("SELECT id,course_id,title,source_kind,source_uri,source_title,status,note_id,error,progress_pct,created_at,updated_at,section_id,position FROM lessons ORDER BY updated_at DESC LIMIT ?1").map_err(crate::map_sqlite)?;
            let mapped = stmt
                .query_map(params![i64::from(limit)], map_row)
                .map_err(crate::map_sqlite)?;
            mapped
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(crate::map_sqlite)?
        };
        let mut out = Vec::new();
        for (
            id,
            course_id,
            title,
            kind,
            uri,
            source_title,
            status,
            note_id,
            error,
            progress_pct,
            created_at_ms,
            updated_at_ms,
            section_id,
            position,
        ) in rows
        {
            let kind: SourceKind = serde_json::from_str(&format!("\"{}\"", kind))
                .map_err(|e| Error::store(format!("bad source kind: {e}")))?;
            let status: LessonStatus = serde_json::from_str(&format!("\"{}\"", status))
                .map_err(|e| Error::store(format!("bad status: {e}")))?;
            out.push(Lesson {
                id: Some(id),
                course_id: course_id.map(CourseId),
                title,
                source: SourceRef {
                    kind,
                    uri,
                    title: source_title,
                    accessible: true,
                },
                status,
                note_id: note_id.map(NoteId),
                error,
                progress_pct: progress_pct.clamp(0, 100) as u8,
                section_id,
                position,
                created_at_ms,
                updated_at_ms,
            });
        }
        Ok(out)
    }

    fn save_lesson_artifact(&self, artifact: &venator_core::domain::LessonArtifact) -> Result<i64> {
        let conn = self.lock()?;
        let provenance = serde_json::to_string(&artifact.provenance)
            .unwrap_or_else(|_| "\"source_derived\"".into())
            .trim_matches('"')
            .to_string();
        // determine next version for (lesson_id, kind)
        let next_version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) + 1 FROM lesson_artifacts WHERE lesson_id=?1 AND kind=?2",
                params![artifact.lesson_id.0, artifact.kind],
                |row| row.get(0),
            )
            .map_err(crate::map_sqlite)?;
        conn.execute(
            "INSERT INTO lesson_artifacts (lesson_id, kind, provenance, version, content, model_name, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                artifact.lesson_id.0,
                artifact.kind,
                provenance,
                next_version,
                artifact.content,
                artifact.model_name,
                artifact.created_at_ms,
                artifact.updated_at_ms,
            ],
        ).map_err(crate::map_sqlite)?;
        Ok(next_version)
    }

    fn get_latest_lesson_artifact(
        &self,
        lesson_id: LessonId,
        kind: &str,
    ) -> Result<Option<venator_core::domain::LessonArtifact>> {
        let conn = self.lock()?;
        let row = conn.query_row(
            "SELECT id, lesson_id, kind, provenance, version, content, model_name, created_at, updated_at
             FROM lesson_artifacts WHERE lesson_id=?1 AND kind=?2 ORDER BY version DESC, id DESC LIMIT 1",
            params![lesson_id.0, kind],
            |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?, row.get::<_, String>(2)?, row.get::<_, String>(3)?, row.get::<_, i64>(4)?, row.get::<_, String>(5)?, row.get::<_, Option<String>>(6)?, row.get::<_, i64>(7)?, row.get::<_, i64>(8)?))
            },
        ).optional().map_err(crate::map_sqlite)?;
        match row {
            None => Ok(None),
            Some((
                id,
                lesson_id,
                kind,
                provenance,
                version,
                content,
                model_name,
                created_at_ms,
                updated_at_ms,
            )) => {
                let provenance = match provenance.as_str() {
                    "ai_generated" => venator_core::ContentOrigin::AiGenerated,
                    "user_provided" => venator_core::ContentOrigin::UserProvided,
                    _ => venator_core::ContentOrigin::SourceDerived,
                };
                Ok(Some(venator_core::domain::LessonArtifact {
                    id: Some(id),
                    lesson_id: LessonId(lesson_id),
                    kind,
                    provenance,
                    version,
                    content,
                    model_name,
                    created_at_ms,
                    updated_at_ms,
                }))
            }
        }
    }

    fn save_study_item(&self, item: &venator_core::domain::StudyItem) -> Result<i64> {
        let conn = self.lock()?;
        let options = serde_json::to_string(&item.options).unwrap_or_else(|_| "[]".into());
        let provenance = serde_json::to_string(&item.provenance)
            .unwrap_or_else(|_| "\"source_derived\"".into())
            .trim_matches('"')
            .to_string();
        match item.id {
            Some(id) => {
                conn.execute("UPDATE study_items SET lesson_id=?1, course_id=?2, kind=?3, front=?4, back=?5, options=?6, answer=?7, provenance=?8, status=?9, updated_at=?10 WHERE id=?11",
                    params![item.lesson_id.map(|i|i.0), item.course_id.map(|i|i.0), item.kind, item.front, item.back, options, item.answer, provenance, item.status, item.updated_at_ms, id]).map_err(crate::map_sqlite)?;
                Ok(id)
            }
            None => {
                conn.execute("INSERT INTO study_items (lesson_id,course_id,kind,front,back,options,answer,provenance,status,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                    params![item.lesson_id.map(|i|i.0), item.course_id.map(|i|i.0), item.kind, item.front, item.back, options, item.answer, provenance, item.status, item.created_at_ms, item.updated_at_ms]).map_err(crate::map_sqlite)?;
                Ok(conn.last_insert_rowid())
            }
        }
    }

    fn list_study_items(
        &self,
        lesson_id: Option<LessonId>,
        course_id: Option<CourseId>,
        kind: Option<&str>,
        limit: u32,
    ) -> Result<Vec<venator_core::domain::StudyItem>> {
        let conn = self.lock()?;
        let mut sql = String::from("SELECT id,lesson_id,course_id,kind,front,back,options,answer,provenance,status,created_at,updated_at FROM study_items WHERE 1=1");
        if lesson_id.is_some() {
            sql.push_str(" AND lesson_id=?1");
        }
        if course_id.is_some() {
            sql.push_str(if lesson_id.is_some() {
                " AND course_id=?2"
            } else {
                " AND course_id=?1"
            });
        }
        if kind.is_some() {
            sql.push_str(" AND kind=?3");
        } // simplified; we'll use explicit query below
          // simple implementation: fetch and filter in memory for small data
        let mut stmt = conn.prepare("SELECT id,lesson_id,course_id,kind,front,back,options,answer,provenance,status,created_at,updated_at FROM study_items ORDER BY id DESC LIMIT ?1").map_err(crate::map_sqlite)?;
        let rows = stmt
            .query_map(params![i64::from(limit)], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, i64>(10)?,
                    row.get::<_, i64>(11)?,
                ))
            })
            .map_err(crate::map_sqlite)?;
        let mut out = Vec::new();
        for r in rows {
            let (
                id,
                lid,
                cid,
                kind_s,
                front,
                back,
                options,
                answer,
                prov,
                status,
                created_at_ms,
                updated_at_ms,
            ) = r.map_err(crate::map_sqlite)?;
            if let Some(l) = lesson_id {
                if lid != Some(l.0) {
                    continue;
                }
            }
            if let Some(c) = course_id {
                if cid != Some(c.0) {
                    continue;
                }
            }
            if let Some(k) = kind {
                if kind_s != k {
                    continue;
                }
            }
            let options: Vec<String> = serde_json::from_str(&options).unwrap_or_default();
            let provenance = match prov.as_str() {
                "ai_generated" => venator_core::ContentOrigin::AiGenerated,
                "user_provided" => venator_core::ContentOrigin::UserProvided,
                _ => venator_core::ContentOrigin::SourceDerived,
            };
            out.push(venator_core::domain::StudyItem {
                id: Some(id),
                lesson_id: lid.map(LessonId),
                course_id: cid.map(CourseId),
                kind: kind_s,
                front,
                back,
                options,
                answer,
                provenance,
                status,
                created_at_ms,
                updated_at_ms,
            });
        }
        Ok(out)
    }

    fn save_lesson_progress(&self, progress: &venator_core::domain::LessonProgress) -> Result<()> {
        let conn = self.lock()?;
        conn.execute("INSERT INTO lesson_progress (lesson_id, completed, last_score, notes, updated_at) VALUES (?1,?2,?3,?4,?5)
            ON CONFLICT(lesson_id) DO UPDATE SET completed=excluded.completed,last_score=excluded.last_score,notes=excluded.notes,updated_at=excluded.updated_at",
            params![progress.lesson_id.0, if progress.completed {1} else {0}, progress.last_score, progress.notes, progress.updated_at_ms]).map_err(crate::map_sqlite)?;
        // Keep the lesson row in sync with the progress record. `progress_pct`
        // is what the UI reads (via list_lessons/get_lesson), so without this
        // the completion state was written but never visible after restart.
        conn.execute(
            "UPDATE lessons SET progress_pct=?1, updated_at=?2 WHERE id=?3",
            params![
                if progress.completed { 100 } else { 0 },
                progress.updated_at_ms,
                progress.lesson_id.0
            ],
        )
        .map_err(crate::map_sqlite)?;
        Ok(())
    }

    fn get_lesson_progress(
        &self,
        lesson_id: LessonId,
    ) -> Result<Option<venator_core::domain::LessonProgress>> {
        let conn = self.lock()?;
        let row = conn.query_row("SELECT lesson_id,completed,last_score,notes,updated_at FROM lesson_progress WHERE lesson_id=?1", params![lesson_id.0],
            |row| Ok((row.get::<_,i64>(0)?, row.get::<_,i64>(1)?, row.get::<_,Option<i64>>(2)?, row.get::<_,String>(3)?, row.get::<_,i64>(4)?))
        ).optional().map_err(crate::map_sqlite)?;
        Ok(
            row.map(|(lesson_id, completed, last_score, notes, updated_at_ms)| {
                venator_core::domain::LessonProgress {
                    lesson_id: LessonId(lesson_id),
                    completed: completed != 0,
                    last_score,
                    notes,
                    updated_at_ms,
                }
            }),
        )
    }

    fn save_section(&self, section: &venator_core::domain::Section) -> Result<i64> {
        let conn = self.lock()?;
        match section.id {
            Some(id) => {
                conn.execute("UPDATE sections SET course_id=?1,title=?2,position=?3,updated_at=?4 WHERE id=?5", params![section.course_id.0, section.title, section.position, section.updated_at_ms, id]).map_err(crate::map_sqlite)?;
                Ok(id)
            }
            None => {
                conn.execute("INSERT INTO sections (course_id,title,position,created_at,updated_at) VALUES (?1,?2,?3,?4,?5)", params![section.course_id.0, section.title, section.position, section.created_at_ms, section.updated_at_ms]).map_err(crate::map_sqlite)?;
                Ok(conn.last_insert_rowid())
            }
        }
    }
    fn list_sections(&self, course_id: CourseId) -> Result<Vec<venator_core::domain::Section>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT id,course_id,title,position,created_at,updated_at FROM sections WHERE course_id=?1 ORDER BY position ASC,id ASC").map_err(crate::map_sqlite)?;
        let rows = stmt
            .query_map(params![course_id.0], |row| {
                Ok(venator_core::domain::Section {
                    id: Some(row.get(0)?),
                    course_id: CourseId(row.get(1)?),
                    title: row.get(2)?,
                    position: row.get(3)?,
                    created_at_ms: row.get(4)?,
                    updated_at_ms: row.get(5)?,
                })
            })
            .map_err(crate::map_sqlite)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite)
    }
    fn delete_section(&self, id: i64) -> Result<bool> {
        let conn = self.lock()?;
        let n = conn
            .execute("DELETE FROM sections WHERE id=?1", params![id])
            .map_err(crate::map_sqlite)?;
        Ok(n > 0)
    }
    fn save_topic(&self, topic: &venator_core::domain::Topic) -> Result<i64> {
        let conn = self.lock()?;
        match topic.id {
            Some(id) => {
                conn.execute(
                    "UPDATE topics SET lesson_id=?1,title=?2,position=?3,updated_at=?4 WHERE id=?5",
                    params![
                        topic.lesson_id.0,
                        topic.title,
                        topic.position,
                        topic.updated_at_ms,
                        id
                    ],
                )
                .map_err(crate::map_sqlite)?;
                Ok(id)
            }
            None => {
                conn.execute("INSERT INTO topics (lesson_id,title,position,created_at,updated_at) VALUES (?1,?2,?3,?4,?5)", params![topic.lesson_id.0, topic.title, topic.position, topic.created_at_ms, topic.updated_at_ms]).map_err(crate::map_sqlite)?;
                Ok(conn.last_insert_rowid())
            }
        }
    }
    fn list_topics(&self, lesson_id: LessonId) -> Result<Vec<venator_core::domain::Topic>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT id,lesson_id,title,position,created_at,updated_at FROM topics WHERE lesson_id=?1 ORDER BY position ASC,id ASC").map_err(crate::map_sqlite)?;
        let rows = stmt
            .query_map(params![lesson_id.0], |row| {
                Ok(venator_core::domain::Topic {
                    id: Some(row.get(0)?),
                    lesson_id: LessonId(row.get(1)?),
                    title: row.get(2)?,
                    position: row.get(3)?,
                    created_at_ms: row.get(4)?,
                    updated_at_ms: row.get(5)?,
                })
            })
            .map_err(crate::map_sqlite)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite)
    }
    fn delete_topic(&self, id: i64) -> Result<bool> {
        let conn = self.lock()?;
        let n = conn
            .execute("DELETE FROM topics WHERE id=?1", params![id])
            .map_err(crate::map_sqlite)?;
        Ok(n > 0)
    }
}

impl ChatStore for SqliteStore {
    fn save_conversation(&self, conversation: &Conversation) -> Result<ConversationId> {
        let conn = self.lock()?;
        let kind = serde_json::to_string(&conversation.kind)
            .map_err(|e| Error::store(format!("kind: {e}")))?;
        let kind = kind.trim_matches('"').to_string();
        match conversation.id {
            Some(id) => {
                let changed = conn.execute(
                    "UPDATE conversations SET title=?1, kind=?2, course_id=?3, pinned=?4, archived=?5, updated_at=?6 WHERE id=?7",
                    params![conversation.title, kind, conversation.course_id.map(|c| c.0), if conversation.pinned {1} else {0}, if conversation.archived {1} else {0}, conversation.updated_at_ms, id.0],
                ).map_err(crate::map_sqlite)?;
                if changed == 0 {
                    return Err(Error::store(format!("conversation {} not found", id.0)));
                }
                Ok(id)
            }
            None => {
                conn.execute(
                    "INSERT INTO conversations (title, kind, course_id, pinned, archived, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                    params![conversation.title, kind, conversation.course_id.map(|c| c.0), if conversation.pinned {1} else {0}, if conversation.archived {1} else {0}, conversation.created_at_ms, conversation.updated_at_ms],
                ).map_err(crate::map_sqlite)?;
                Ok(ConversationId(conn.last_insert_rowid()))
            }
        }
    }

    fn get_conversation(&self, id: ConversationId) -> Result<Option<Conversation>> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT id,title,kind,course_id,pinned,archived,created_at,updated_at FROM conversations WHERE id=?1",
            params![id.0],
            |row| Ok((ConversationId(row.get(0)?), row.get::<_,String>(1)?, row.get::<_,String>(2)?, row.get::<_,Option<i64>>(3)?, row.get::<_,i64>(4)?!=0, row.get::<_,i64>(5)?!=0, row.get::<_,i64>(6)?, row.get::<_,i64>(7)?))
        ).optional().map_err(crate::map_sqlite)?
        .map(|(id,title,kind,course_id,pinned,archived,created_at_ms,updated_at_ms)| {
            let kind: ConversationKind = serde_json::from_str(&format!("\"{}\"", kind)).map_err(|e| Error::store(format!("bad kind: {e}")))?;
            Ok(Conversation { id: Some(id), title, kind, course_id: course_id.map(CourseId), pinned, archived, created_at_ms, updated_at_ms })
        }).transpose()
    }

    fn list_conversations(
        &self,
        course_id: Option<CourseId>,
        include_archived: bool,
        limit: u32,
    ) -> Result<Vec<Conversation>> {
        let conn = self.lock()?;
        let (sql, p1, p2): (String, Option<i64>, i64) = match course_id {
            Some(cid) => (
                if include_archived {
                    "SELECT id,title,kind,course_id,pinned,archived,created_at,updated_at FROM conversations WHERE course_id=?1 ORDER BY pinned DESC, updated_at DESC LIMIT ?2".into()
                } else {
                    "SELECT id,title,kind,course_id,pinned,archived,created_at,updated_at FROM conversations WHERE course_id=?1 AND archived=0 ORDER BY pinned DESC, updated_at DESC LIMIT ?2".into()
                },
                Some(cid.0),
                i64::from(limit),
            ),
            None => (
                if include_archived {
                    "SELECT id,title,kind,course_id,pinned,archived,created_at,updated_at FROM conversations ORDER BY pinned DESC, updated_at DESC LIMIT ?1".into()
                } else {
                    "SELECT id,title,kind,course_id,pinned,archived,created_at,updated_at FROM conversations WHERE archived=0 ORDER BY pinned DESC, updated_at DESC LIMIT ?1".into()
                },
                None,
                i64::from(limit),
            ),
        };
        let map = |row: &rusqlite::Row<'_>| {
            Ok((
                ConversationId(row.get(0)?),
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<i64>>(3)?,
                row.get::<_, i64>(4)? != 0,
                row.get::<_, i64>(5)? != 0,
                row.get::<_, i64>(6)?,
                row.get::<_, i64>(7)?,
            ))
        };
        let rows: Vec<_> = if let Some(cid) = p1 {
            let mut s = conn.prepare(&sql).map_err(crate::map_sqlite)?;
            let r = s
                .query_map(params![cid, p2], map)
                .map_err(crate::map_sqlite)?;
            r.collect::<rusqlite::Result<Vec<_>>>()
                .map_err(crate::map_sqlite)?
        } else {
            let mut s = conn.prepare(&sql).map_err(crate::map_sqlite)?;
            let r = s.query_map(params![p2], map).map_err(crate::map_sqlite)?;
            r.collect::<rusqlite::Result<Vec<_>>>()
                .map_err(crate::map_sqlite)?
        };
        let mut out = Vec::new();
        for (id, title, kind, course_id, pinned, archived, created_at_ms, updated_at_ms) in rows {
            let kind: ConversationKind = serde_json::from_str(&format!("\"{}\"", kind))
                .map_err(|e| Error::store(format!("bad kind: {e}")))?;
            out.push(Conversation {
                id: Some(id),
                title,
                kind,
                course_id: course_id.map(CourseId),
                pinned,
                archived,
                created_at_ms,
                updated_at_ms,
            });
        }
        Ok(out)
    }

    fn delete_conversation(&self, id: ConversationId) -> Result<bool> {
        let conn = self.lock()?;
        let changed = conn
            .execute("DELETE FROM conversations WHERE id=?1", params![id.0])
            .map_err(crate::map_sqlite)?;
        Ok(changed > 0)
    }

    fn save_message(&self, message: &Message) -> Result<MessageId> {
        let conn = self.lock()?;
        let role =
            serde_json::to_string(&message.role).map_err(|e| Error::store(format!("role: {e}")))?;
        let role = role.trim_matches('"').to_string();
        let provenance = serde_json::to_string(&message.provenance)
            .map_err(|e| Error::store(format!("prov: {e}")))?;
        let provenance = provenance.trim_matches('"').to_string();
        conn.execute(
            "INSERT INTO messages (conversation_id, role, content, provenance, created_at) VALUES (?1,?2,?3,?4,?5)",
            params![message.conversation_id.0, role, message.content, provenance, message.created_at_ms],
        ).map_err(crate::map_sqlite)?;
        // bump conversation updated_at
        let _ = conn.execute(
            "UPDATE conversations SET updated_at=?1 WHERE id=?2",
            params![message.created_at_ms, message.conversation_id.0],
        );
        Ok(MessageId(conn.last_insert_rowid()))
    }

    fn list_messages(&self, conversation_id: ConversationId, limit: u32) -> Result<Vec<Message>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT id,conversation_id,role,content,provenance,created_at FROM messages WHERE conversation_id=?1 ORDER BY id ASC LIMIT ?2").map_err(crate::map_sqlite)?;
        let rows = stmt
            .query_map(params![conversation_id.0, i64::from(limit)], |row| {
                Ok((
                    MessageId(row.get(0)?),
                    ConversationId(row.get(1)?),
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            })
            .map_err(crate::map_sqlite)?;
        let mut out = Vec::new();
        for r in rows {
            let (id, conversation_id, role, content, provenance, created_at_ms) =
                r.map_err(crate::map_sqlite)?;
            let role: MessageRole = serde_json::from_str(&format!("\"{}\"", role))
                .map_err(|e| Error::store(format!("bad role: {e}")))?;
            let provenance: venator_core::ContentOrigin =
                serde_json::from_str(&format!("\"{}\"", provenance))
                    .unwrap_or(venator_core::ContentOrigin::UserProvided);
            out.push(Message {
                id: Some(id),
                conversation_id,
                role,
                content,
                provenance,
                created_at_ms,
            });
        }
        Ok(out)
    }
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
        assert_eq!(
            store.schema_version().expect("version"),
            crate::migrations::MIGRATIONS.len() as i64
        );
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
            assert_eq!(
                store.schema_version().expect("version"),
                crate::migrations::MIGRATIONS.len() as i64
            );
            let loaded = store.get(id).expect("get").expect("exists");
            assert_eq!(loaded.title, "Persisted");
            assert_eq!(store.search("survives", 10).expect("search").len(), 1);
        }
        cleanup(&path);
    }
}
