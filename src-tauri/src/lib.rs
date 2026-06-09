use std::sync::Mutex;
use tauri::Manager;

mod models;
mod db;
mod commands;

pub struct AppState(pub Mutex<rusqlite::Connection>);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()
                .expect("failed to resolve app data dir");
            std::fs::create_dir_all(&data_dir)
                .expect("failed to create app data dir");
            let db_path = data_dir.join("dreamlog.db");
            let conn = rusqlite::Connection::open(&db_path)
                .expect("failed to open database");
            db::init_db(&conn).expect("failed to initialize database");
            app.manage(AppState(Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_entry,
            commands::save_entry_text,
            commands::set_mood_value,
            commands::set_entry_tags,
            commands::search_entries,
            commands::delete_entry,
            commands::get_calendar_data,
            commands::get_mood_dimensions,
            commands::save_mood_dimension,
            commands::delete_mood_dimension,
            commands::reorder_mood_dimensions,
            commands::get_tags,
            commands::save_tag,
            commands::delete_tag,
            commands::get_settings,
            commands::set_setting,
            commands::get_mood_history,
            commands::get_tag_frequencies,
            commands::get_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
