use std::collections::HashMap;
use rusqlite::params;
use tauri::State;
use chrono::{Local, NaiveDate, Duration};
use crate::db::*;
use crate::models::*;
use crate::AppState;

type Res<T> = Result<T, String>;
fn e<E: std::fmt::Display>(err: E) -> String { err.to_string() }

// ── Entries ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_entry(state: State<AppState>, date: String) -> Res<Option<EntryFull>> {
    let conn = state.0.lock().map_err(e)?;
    let row: rusqlite::Result<(i64, String, String, String, String, String)> = conn.query_row(
        "SELECT id, date, dream_text, notes, created_at, updated_at FROM entries WHERE date = ?1",
        params![date],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
    );
    match row {
        Ok((id, d, dt, notes, ca, ua)) =>
            Ok(Some(build_entry_full(&conn, id, d, dt, notes, ca, ua).map_err(e)?)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(err) => Err(e(err)),
    }
}

#[tauri::command]
pub fn save_entry_text(state: State<AppState>, date: String, dream_text: String, notes: String) -> Res<()> {
    let conn = state.0.lock().map_err(e)?;
    let id = get_or_create_entry(&conn, &date).map_err(e)?;
    conn.execute(
        "UPDATE entries SET dream_text=?1, notes=?2, updated_at=datetime('now') WHERE id=?3",
        params![dream_text, notes, id],
    ).map_err(e)?;
    Ok(())
}

#[tauri::command]
pub fn set_mood_value(state: State<AppState>, date: String, dimension_id: i64, value: f64) -> Res<()> {
    let conn = state.0.lock().map_err(e)?;
    let id = get_or_create_entry(&conn, &date).map_err(e)?;
    conn.execute(
        "INSERT INTO mood_values (entry_id, dimension_id, value) VALUES (?1,?2,?3)
         ON CONFLICT(entry_id, dimension_id) DO UPDATE SET value=excluded.value",
        params![id, dimension_id, value],
    ).map_err(e)?;
    Ok(())
}

#[tauri::command]
pub fn set_entry_tags(state: State<AppState>, date: String, tag_ids: Vec<i64>) -> Res<()> {
    let conn = state.0.lock().map_err(e)?;
    let id = get_or_create_entry(&conn, &date).map_err(e)?;
    conn.execute("DELETE FROM entry_tags WHERE entry_id=?1", params![id]).map_err(e)?;
    for tid in tag_ids {
        conn.execute(
            "INSERT OR IGNORE INTO entry_tags (entry_id, tag_id) VALUES (?1,?2)",
            params![id, tid],
        ).map_err(e)?;
    }
    Ok(())
}

#[tauri::command]
pub fn search_entries(state: State<AppState>, query: String) -> Res<Vec<EntryFull>> {
    let conn = state.0.lock().map_err(e)?;
    let pat = format!("%{}%", query);
    let rows: Vec<(i64, String, String, String, String, String)> = {
        let mut stmt = conn.prepare(
            "SELECT id,date,dream_text,notes,created_at,updated_at FROM entries
             WHERE dream_text LIKE ?1 OR notes LIKE ?1 ORDER BY date DESC LIMIT 50"
        ).map_err(e)?;
        stmt.query_map(params![pat], |r| {
            Ok((r.get::<_,i64>(0)?, r.get::<_,String>(1)?, r.get::<_,String>(2)?,
                r.get::<_,String>(3)?, r.get::<_,String>(4)?, r.get::<_,String>(5)?))
        }).and_then(|rows| rows.collect()).map_err(e)?
    };
    rows.into_iter().map(|(id,d,dt,notes,ca,ua)|
        build_entry_full(&conn, id, d, dt, notes, ca, ua).map_err(e)
    ).collect()
}

#[tauri::command]
pub fn delete_entry(state: State<AppState>, date: String) -> Res<()> {
    let conn = state.0.lock().map_err(e)?;
    conn.execute("DELETE FROM entries WHERE date=?1", params![date]).map_err(e)?;
    Ok(())
}

// ── Calendar ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_calendar_data(state: State<AppState>, year: i32, month: u32) -> Res<Vec<CalendarDay>> {
    let conn = state.0.lock().map_err(e)?;
    let start = format!("{:04}-{:02}-01", year, month);
    let end   = format!("{:04}-{:02}-31", year, month);
    let mut stmt = conn.prepare(
        "SELECT e.date, AVG(mv.value),
                (e.dream_text != '' OR e.notes != '') as has_dream
         FROM entries e
         LEFT JOIN mood_values mv ON mv.entry_id = e.id
         WHERE e.date >= ?1 AND e.date <= ?2
         GROUP BY e.id ORDER BY e.date"
    ).map_err(e)?;
    stmt.query_map(params![start, end], |r| {
        Ok(CalendarDay {
            date: r.get(0)?,
            avg_mood: r.get(1)?,
            has_dream: r.get::<_,i64>(2).unwrap_or(0) == 1,
        })
    }).and_then(|rows| rows.collect()).map_err(e)
}

// ── Mood dimensions ───────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_mood_dimensions(state: State<AppState>) -> Res<Vec<MoodDimension>> {
    let conn = state.0.lock().map_err(e)?;
    let mut stmt = conn.prepare(
        "SELECT id,name,emoji,color,min_label,max_label,order_index
         FROM mood_dimensions ORDER BY order_index"
    ).map_err(e)?;
    stmt.query_map([], |r| Ok(MoodDimension {
        id: r.get(0)?, name: r.get(1)?, emoji: r.get(2)?,
        color: r.get(3)?, min_label: r.get(4)?, max_label: r.get(5)?,
        order_index: r.get(6)?,
    })).and_then(|rows| rows.collect()).map_err(e)
}

#[tauri::command]
pub fn save_mood_dimension(state: State<AppState>, dim: MoodDimensionInput) -> Res<MoodDimension> {
    let conn = state.0.lock().map_err(e)?;
    match dim.id {
        Some(id) => {
            conn.execute(
                "UPDATE mood_dimensions SET name=?1,emoji=?2,color=?3,min_label=?4,max_label=?5,order_index=?6 WHERE id=?7",
                params![dim.name, dim.emoji, dim.color, dim.min_label, dim.max_label, dim.order_index, id],
            ).map_err(e)?;
            Ok(MoodDimension { id, name: dim.name, emoji: dim.emoji, color: dim.color,
                min_label: dim.min_label, max_label: dim.max_label, order_index: dim.order_index })
        }
        None => {
            let order: i64 = conn.query_row(
                "SELECT COALESCE(MAX(order_index),-1)+1 FROM mood_dimensions", [], |r| r.get(0),
            ).map_err(e)?;
            conn.execute(
                "INSERT INTO mood_dimensions (name,emoji,color,min_label,max_label,order_index) VALUES (?1,?2,?3,?4,?5,?6)",
                params![dim.name, dim.emoji, dim.color, dim.min_label, dim.max_label, order],
            ).map_err(e)?;
            let id = conn.last_insert_rowid();
            Ok(MoodDimension { id, name: dim.name, emoji: dim.emoji, color: dim.color,
                min_label: dim.min_label, max_label: dim.max_label, order_index: order })
        }
    }
}

#[tauri::command]
pub fn delete_mood_dimension(state: State<AppState>, id: i64) -> Res<()> {
    let conn = state.0.lock().map_err(e)?;
    conn.execute("DELETE FROM mood_dimensions WHERE id=?1", params![id]).map_err(e)?;
    Ok(())
}

#[tauri::command]
pub fn reorder_mood_dimensions(state: State<AppState>, ids: Vec<i64>) -> Res<()> {
    let conn = state.0.lock().map_err(e)?;
    for (i, id) in ids.iter().enumerate() {
        conn.execute(
            "UPDATE mood_dimensions SET order_index=?1 WHERE id=?2",
            params![i as i64, id],
        ).map_err(e)?;
    }
    Ok(())
}

// ── Tags ──────────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_tags(state: State<AppState>) -> Res<Vec<Tag>> {
    let conn = state.0.lock().map_err(e)?;
    let mut stmt = conn.prepare("SELECT id,name,color FROM tags ORDER BY name").map_err(e)?;
    stmt.query_map([], |r| Ok(Tag { id: r.get(0)?, name: r.get(1)?, color: r.get(2)? }))
        .and_then(|rows| rows.collect()).map_err(e)
}

#[tauri::command]
pub fn save_tag(state: State<AppState>, tag: TagInput) -> Res<Tag> {
    let conn = state.0.lock().map_err(e)?;
    match tag.id {
        Some(id) => {
            conn.execute("UPDATE tags SET name=?1,color=?2 WHERE id=?3",
                params![tag.name, tag.color, id]).map_err(e)?;
            Ok(Tag { id, name: tag.name, color: tag.color })
        }
        None => {
            conn.execute("INSERT INTO tags (name,color) VALUES (?1,?2)",
                params![tag.name, tag.color]).map_err(e)?;
            Ok(Tag { id: conn.last_insert_rowid(), name: tag.name, color: tag.color })
        }
    }
}

#[tauri::command]
pub fn delete_tag(state: State<AppState>, id: i64) -> Res<()> {
    let conn = state.0.lock().map_err(e)?;
    conn.execute("DELETE FROM tags WHERE id=?1", params![id]).map_err(e)?;
    Ok(())
}

// ── Settings ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Res<HashMap<String, String>> {
    let conn = state.0.lock().map_err(e)?;
    let mut stmt = conn.prepare("SELECT key,value FROM settings").map_err(e)?;
    let pairs: Vec<(String,String)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .and_then(|rows| rows.collect()).map_err(e)?;
    Ok(pairs.into_iter().collect())
}

#[tauri::command]
pub fn set_setting(state: State<AppState>, key: String, value: String) -> Res<()> {
    let conn = state.0.lock().map_err(e)?;
    conn.execute(
        "INSERT INTO settings (key,value) VALUES (?1,?2)
         ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![key, value],
    ).map_err(e)?;
    Ok(())
}

// ── Patterns ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_mood_history(state: State<AppState>, days: i64) -> Res<Vec<DimHistory>> {
    let conn = state.0.lock().map_err(e)?;
    let dims: Vec<MoodDimension> = {
        let mut stmt = conn.prepare(
            "SELECT id,name,emoji,color,min_label,max_label,order_index
             FROM mood_dimensions ORDER BY order_index"
        ).map_err(e)?;
        stmt.query_map([], |r| Ok(MoodDimension {
            id: r.get(0)?, name: r.get(1)?, emoji: r.get(2)?,
            color: r.get(3)?, min_label: r.get(4)?, max_label: r.get(5)?,
            order_index: r.get(6)?,
        })).and_then(|rows| rows.collect()).map_err(e)?
    };

    let mut result = Vec::new();
    for dim in dims {
        let days_str = format!("-{} days", days);
        let points: Vec<MoodPoint> = {
            let mut stmt = conn.prepare(
                "SELECT e.date, mv.value FROM mood_values mv
                 JOIN entries e ON e.id = mv.entry_id
                 WHERE mv.dimension_id=?1 AND e.date >= date('now', ?2)
                 ORDER BY e.date"
            ).map_err(e)?;
            stmt.query_map(params![dim.id, days_str], |r| {
                Ok(MoodPoint { date: r.get(0)?, value: r.get(1)? })
            }).and_then(|rows| rows.collect()).map_err(e)?
        };
        result.push(DimHistory { dimension: dim, points });
    }
    Ok(result)
}

#[tauri::command]
pub fn get_tag_frequencies(state: State<AppState>, days: i64) -> Res<Vec<TagFrequency>> {
    let conn = state.0.lock().map_err(e)?;
    let days_str = format!("-{} days", days);
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color, COUNT(et.entry_id) as cnt FROM tags t
         JOIN entry_tags et ON et.tag_id = t.id
         JOIN entries e ON e.id = et.entry_id
         WHERE e.date >= date('now', ?1)
         GROUP BY t.id ORDER BY cnt DESC"
    ).map_err(e)?;
    stmt.query_map(params![days_str], |r| Ok(TagFrequency {
        tag: Tag { id: r.get(0)?, name: r.get(1)?, color: r.get(2)? },
        count: r.get(3)?,
    })).and_then(|rows| rows.collect()).map_err(e)
}

#[tauri::command]
pub fn get_stats(state: State<AppState>) -> Res<Stats> {
    let conn = state.0.lock().map_err(e)?;

    let total_entries: i64 = conn.query_row(
        "SELECT COUNT(*) FROM entries WHERE dream_text != '' OR notes != ''",
        [], |r| r.get(0),
    ).map_err(e)?;

    let total_words: i64 = conn.query_row(
        "SELECT COALESCE(SUM(
            LENGTH(TRIM(dream_text)) -
            LENGTH(REPLACE(TRIM(dream_text),' ','')) +
            CASE WHEN TRIM(dream_text)='' THEN 0 ELSE 1 END
         ), 0) FROM entries",
        [], |r| r.get(0),
    ).map_err(e)?;

    let avg_mood: Option<f64> = conn.query_row(
        "SELECT AVG(value) FROM mood_values", [], |r| r.get(0),
    ).map_err(e)?;

    let today = Local::now().date_naive();
    let mut streak: i64 = 0;
    let mut check: NaiveDate = today;
    loop {
        let date_str = check.format("%Y-%m-%d").to_string();
        let has: i64 = conn.query_row(
            "SELECT COUNT(*) FROM entries WHERE date=?1 AND (dream_text!='' OR notes!='')",
            params![date_str], |r| r.get(0),
        ).unwrap_or(0);
        if has == 0 { break; }
        streak += 1;
        match check.checked_sub_signed(Duration::days(1)) {
            Some(d) => check = d,
            None => break,
        }
    }

    Ok(Stats { total_entries, streak, total_words, avg_mood })
}
