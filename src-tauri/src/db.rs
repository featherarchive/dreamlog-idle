use rusqlite::{params, Connection, Result};
use crate::models::*;

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch("
        PRAGMA journal_mode=WAL;
        PRAGMA foreign_keys=ON;

        CREATE TABLE IF NOT EXISTS entries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL UNIQUE,
            dream_text TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS mood_dimensions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            emoji TEXT NOT NULL DEFAULT '😊',
            color TEXT NOT NULL DEFAULT '#7c3aed',
            min_label TEXT NOT NULL DEFAULT 'Low',
            max_label TEXT NOT NULL DEFAULT 'High',
            order_index INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS mood_values (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
            dimension_id INTEGER NOT NULL REFERENCES mood_dimensions(id) ON DELETE CASCADE,
            value REAL NOT NULL,
            UNIQUE(entry_id, dimension_id)
        );

        CREATE TABLE IF NOT EXISTS tags (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            color TEXT NOT NULL DEFAULT '#6366f1'
        );

        CREATE TABLE IF NOT EXISTS entry_tags (
            entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
            tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
            PRIMARY KEY (entry_id, tag_id)
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
    ")?;

    let dim_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM mood_dimensions", [], |r| r.get(0),
    )?;

    if dim_count == 0 {
        let defaults = [
            ("Mood", "😊", "#7c3aed", "Terrible", "Amazing"),
            ("Energy", "⚡", "#f59e0b", "Exhausted", "Energized"),
            ("Anxiety", "😰", "#ef4444", "Calm", "Anxious"),
            ("Sleep Quality", "🌙", "#3b82f6", "Poor", "Excellent"),
            ("Clarity", "💎", "#10b981", "Foggy", "Crystal Clear"),
        ];
        for (i, (name, emoji, color, min_label, max_label)) in defaults.iter().enumerate() {
            conn.execute(
                "INSERT INTO mood_dimensions (name, emoji, color, min_label, max_label, order_index)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![name, emoji, color, min_label, max_label, i as i64],
            )?;
        }
    }

    let setting_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM settings", [], |r| r.get(0),
    )?;

    if setting_count == 0 {
        let defaults = [
            ("theme", "dark"),
            ("accent", "#7c3aed"),
            ("font", "system"),
            ("radius", "12"),
            ("density", "comfortable"),
        ];
        for (key, value) in &defaults {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)",
                params![key, value],
            )?;
        }
    }

    Ok(())
}

pub fn get_or_create_entry(conn: &Connection, date: &str) -> Result<i64> {
    match conn.query_row(
        "SELECT id FROM entries WHERE date = ?1", params![date], |r| r.get(0),
    ) {
        Ok(id) => Ok(id),
        Err(_) => {
            conn.execute("INSERT INTO entries (date) VALUES (?1)", params![date])?;
            Ok(conn.last_insert_rowid())
        }
    }
}

pub fn get_mood_values_for_entry(conn: &Connection, entry_id: i64) -> Result<Vec<MoodValue>> {
    let mut stmt = conn.prepare(
        "SELECT dimension_id, value FROM mood_values WHERE entry_id = ?1"
    )?;
    stmt.query_map(params![entry_id], |r| {
        Ok(MoodValue { dimension_id: r.get(0)?, value: r.get(1)? })
    }).and_then(|rows| rows.collect())
}

pub fn get_tags_for_entry(conn: &Connection, entry_id: i64) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color FROM tags t
         JOIN entry_tags et ON et.tag_id = t.id
         WHERE et.entry_id = ?1 ORDER BY t.name"
    )?;
    stmt.query_map(params![entry_id], |r| {
        Ok(Tag { id: r.get(0)?, name: r.get(1)?, color: r.get(2)? })
    }).and_then(|rows| rows.collect())
}

pub fn build_entry_full(conn: &Connection, id: i64, date: String, dream_text: String,
                        notes: String, created_at: String, updated_at: String) -> Result<EntryFull> {
    let mood_values = get_mood_values_for_entry(conn, id)?;
    let tags = get_tags_for_entry(conn, id)?;
    Ok(EntryFull { id, date, dream_text, notes, created_at, updated_at, mood_values, tags })
}
