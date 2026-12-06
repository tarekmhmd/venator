//! SQLite persistence with FTS5 full-text search.
//!
//! `rusqlite` is built with the `bundled` feature, so SQLite (including FTS5)
//! is compiled from source and no system library is required.

#![forbid(unsafe_code)]

mod migrations;
mod mock;
mod sqlite;

pub use migrations::MIGRATIONS;
pub use mock::MockStore;
pub use sqlite::SqliteStore;

/// Convert a native SQLite failure into the workspace error type.
pub(crate) fn map_sqlite(error: rusqlite::Error) -> venator_core::Error {
    venator_core::Error::store(error.to_string())
}
