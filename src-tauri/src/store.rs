//! Local clip history, kept in SQLite.
//!
//! The store lives in Rust (not the UI) so capture keeps working while every
//! window is hidden. It is shared between the clipboard watcher thread and UI
//! commands, so the connection sits behind a `Mutex`.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::clip::Clip;

/// Schema upgrades, applied in order. SQLite's built-in `user_version` records
/// how many have already run. Never edit an entry that has shipped — append a
/// new one instead.
const MIGRATIONS: &[&str] = &["
    CREATE TABLE clips (
        id          INTEGER PRIMARY KEY,
        text        TEXT    NOT NULL,
        source_app  TEXT,
        created_at  INTEGER NOT NULL
    );
    CREATE INDEX clips_created_at ON clips (created_at DESC);
"];

pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        // WAL lets the UI read history while the watcher is writing.
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        Self::init(conn)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> rusqlite::Result<Self> {
        migrate(&mut conn)?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    fn conn(&self) -> MutexGuard<'_, Connection> {
        // A poisoned lock only means another thread panicked mid-query;
        // SQLite itself is still consistent, so keep going.
        self.conn.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn insert(&self, text: &str, source_app: Option<&str>, created_at: i64) -> rusqlite::Result<Clip> {
        let conn = self.conn();
        conn.execute(
            "INSERT INTO clips (text, source_app, created_at) VALUES (?1, ?2, ?3)",
            params![text, source_app, created_at],
        )?;
        Ok(Clip {
            id: conn.last_insert_rowid(),
            text: text.to_owned(),
            source_app: source_app.map(str::to_owned),
            created_at,
        })
    }

    /// Newest first.
    pub fn recent(&self, limit: u32) -> rusqlite::Result<Vec<Clip>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, text, source_app, created_at FROM clips
             ORDER BY created_at DESC, id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit], row_to_clip)?;
        rows.collect()
    }

    pub fn get(&self, id: i64) -> rusqlite::Result<Option<Clip>> {
        self.conn()
            .query_row(
                "SELECT id, text, source_app, created_at FROM clips WHERE id = ?1",
                [id],
                row_to_clip,
            )
            .optional()
    }

    /// Text of the most recently saved clip, used to skip repeat copies.
    pub fn latest_text(&self) -> rusqlite::Result<Option<String>> {
        self.conn()
            .query_row(
                "SELECT text FROM clips ORDER BY created_at DESC, id DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()
    }
}

fn row_to_clip(row: &Row) -> rusqlite::Result<Clip> {
    Ok(Clip {
        id: row.get(0)?,
        text: row.get(1)?,
        source_app: row.get(2)?,
        created_at: row.get(3)?,
    })
}

fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let applied: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(applied as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_idempotent() {
        let store = Store::open_in_memory().unwrap();
        let mut conn = store.conn();
        migrate(&mut conn).unwrap(); // second run must be a no-op
        let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
        assert_eq!(version, MIGRATIONS.len() as i64);
    }

    #[test]
    fn recent_returns_newest_first() {
        let store = Store::open_in_memory().unwrap();
        store.insert("first", None, 1_000).unwrap();
        store.insert("second", Some("Safari"), 2_000).unwrap();

        let texts: Vec<_> = store.recent(10).unwrap().into_iter().map(|c| c.text).collect();
        assert_eq!(texts, ["second", "first"]);
        assert_eq!(store.latest_text().unwrap().as_deref(), Some("second"));
    }

    #[test]
    fn get_round_trips_and_misses_cleanly() {
        let store = Store::open_in_memory().unwrap();
        let saved = store.insert("hello", Some("Notes"), 5).unwrap();
        assert_eq!(store.get(saved.id).unwrap(), Some(saved));
        assert_eq!(store.get(9_999).unwrap(), None);
    }
}
