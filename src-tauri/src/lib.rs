use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqlitePool, Row};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::Mutex;

pub struct DbState(pub Arc<Mutex<SqlitePool>>);

// ── Models ────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Library {
    pub id: i64,
    pub name: String,
    pub track_count: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Track {
    pub id: i64,
    pub library_id: i64,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub file_path: String,
    pub bpm: Option<f64>,
    pub key_note: Option<String>,
    pub duration_secs: Option<f64>,
    pub favorite: bool,
    pub added_at: String,
    pub waveform_data: Option<String>, // JSON array of amplitude values
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HotCue {
    pub id: i64,
    pub track_id: i64,
    pub label: String,
    pub position_secs: f64,
    pub color: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateLibrary {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddTrack {
    pub library_id: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub file_path: String,
    pub bpm: Option<f64>,
    pub key_note: Option<String>,
    pub duration_secs: Option<f64>,
    pub favorite: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateHotCue {
    pub track_id: i64,
    pub label: String,
    pub position_secs: f64,
    pub color: String,
}

// ── DB Setup ──────────────────────────────────────────────────────────────────

async fn setup_db(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS libraries (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            name       TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS tracks (
            id             INTEGER PRIMARY KEY AUTOINCREMENT,
            library_id     INTEGER NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
            title          TEXT NOT NULL,
            artist         TEXT NOT NULL DEFAULT '',
            album          TEXT,
            file_path      TEXT NOT NULL,
            bpm            REAL,
            key_note       TEXT,
            duration_secs  REAL,
            favorite INTEGER NOT NULL DEFAULT 0,
            waveform_data  TEXT,
            added_at       TEXT NOT NULL DEFAULT (datetime('now'))
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS hot_cues (
            id             INTEGER PRIMARY KEY AUTOINCREMENT,
            track_id       INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
            label          TEXT NOT NULL,
            position_secs  REAL NOT NULL,
            color          TEXT NOT NULL DEFAULT '#4A9EFF'
        )",
    )
    .execute(pool)
    .await?;

    Ok(())
}

// ── Commands ──────────────────────────────────────────────────────────────────

#[tauri::command]
async fn get_libraries(state: State<'_, DbState>) -> Result<Vec<Library>, String> {
    let pool = state.0.lock().await;
    let rows = sqlx::query(
        "SELECT l.id, l.name, COUNT(t.id) as track_count
         FROM libraries l
         LEFT JOIN tracks t ON t.library_id = l.id
         GROUP BY l.id ORDER BY l.created_at",
    )
    .fetch_all(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows
        .iter()
        .map(|r| Library {
            id: r.get("id"),
            name: r.get("name"),
            track_count: r.get("track_count"),
        })
        .collect())
}

#[tauri::command]
async fn create_library(
    state: State<'_, DbState>,
    payload: CreateLibrary,
) -> Result<Library, String> {
    let pool = state.0.lock().await;
    let id = sqlx::query("INSERT INTO libraries (name) VALUES (?)")
        .bind(&payload.name)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?
        .last_insert_rowid();

    Ok(Library {
        id,
        name: payload.name,
        track_count: 0,
    })
}

#[tauri::command]
async fn rename_library(state: State<'_, DbState>, id: i64, name: String) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("UPDATE libraries SET name = ? WHERE id = ?")
        .bind(&name)
        .bind(id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_library(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("DELETE FROM libraries WHERE id = ?")
        .bind(id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_tracks(state: State<'_, DbState>, library_id: i64) -> Result<Vec<Track>, String> {
    let pool = state.0.lock().await;
    let rows = sqlx::query("SELECT * FROM tracks WHERE library_id = ? ORDER BY added_at DESC")
        .bind(library_id)
        .fetch_all(&*pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(rows
        .iter()
        .map(|r| Track {
            id: r.get("id"),
            library_id: r.get("library_id"),
            title: r.get("title"),
            artist: r.get("artist"),
            album: r.get("album"),
            file_path: r.get("file_path"),
            bpm: r.get("bpm"),
            key_note: r.get("key_note"),
            duration_secs: r.get("duration_secs"),
            favorite: r.get::<i64, _>("favorite") != 0,
            waveform_data: r.get("waveform_data"),
            added_at: r.get("added_at"),
        })
        .collect())
}

#[tauri::command]
async fn pick_audio_files(app: AppHandle) -> Result<Vec<String>, String> {
    let files = app
        .dialog()
        .file()
        .add_filter("Audio", &["mp3", "wav", "flac", "aiff", "ogg", "m4a"])
        .blocking_pick_files();

    match files {
        Some(paths) => Ok(
            paths
                .iter()
                .filter_map(|p| {
                    p.as_path()
                        .and_then(|path| path.to_str())
                        .map(String::from)
                })
                .collect()
        ),
        None => Ok(vec![]),
    }
}

#[tauri::command]
async fn add_track(state: State<'_, DbState>, payload: AddTrack) -> Result<Track, String> {
    let pool = state.0.lock().await;
    let id = sqlx::query(
        "INSERT INTO tracks (library_id, title, artist, album, file_path, bpm, key_note, duration_secs, favorite)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(payload.library_id)
    .bind(&payload.title)
    .bind(&payload.artist)
    .bind(&payload.album)
    .bind(&payload.file_path)
    .bind(payload.bpm)
    .bind(&payload.key_note)
    .bind(payload.duration_secs)
    .bind(payload.favorite)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?
    .last_insert_rowid();

    Ok(Track {
        id,
        library_id: payload.library_id,
        title: payload.title,
        artist: payload.artist,
        album: Some(payload.album),
        file_path: payload.file_path,
        bpm: payload.bpm,
        key_note: payload.key_note,
        duration_secs: payload.duration_secs,
        favorite: payload.favorite,
        waveform_data: None,
        added_at: "now".to_string(),
    })
}

#[tauri::command]
async fn toggle_favorite(state: State<'_, DbState>, id: i64) -> Result<bool, String> {
    let pool = state.0.lock().await;
    sqlx::query("UPDATE tracks SET favorite = NOT favorite WHERE id = ?")
        .bind(id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    let row = sqlx::query("SELECT favorite FROM tracks WHERE id = ?")
        .bind(id)
        .fetch_one(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(row.get::<i64, _>("favorite") != 0)
}

#[tauri::command]
async fn delete_track(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("DELETE FROM tracks WHERE id = ?")
        .bind(id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_hot_cues(state: State<'_, DbState>, track_id: i64) -> Result<Vec<HotCue>, String> {
    let pool = state.0.lock().await;
    let rows = sqlx::query("SELECT * FROM hot_cues WHERE track_id = ? ORDER BY position_secs")
        .bind(track_id)
        .fetch_all(&*pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(rows
        .iter()
        .map(|r| HotCue {
            id: r.get("id"),
            track_id: r.get("track_id"),
            label: r.get("label"),
            position_secs: r.get("position_secs"),
            color: r.get("color"),
        })
        .collect())
}

#[tauri::command]
async fn add_hot_cue(
    state: State<'_, DbState>,
    payload: CreateHotCue,
) -> Result<HotCue, String> {
    let pool = state.0.lock().await;
    let id = sqlx::query(
        "INSERT INTO hot_cues (track_id, label, position_secs, color) VALUES (?, ?, ?, ?)",
    )
    .bind(payload.track_id)
    .bind(&payload.label)
    .bind(payload.position_secs)
    .bind(&payload.color)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?
    .last_insert_rowid();

    Ok(HotCue {
        id,
        track_id: payload.track_id,
        label: payload.label,
        position_secs: payload.position_secs,
        color: payload.color,
    })
}

#[tauri::command]
async fn delete_hot_cue(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("DELETE FROM hot_cues WHERE id = ?")
        .bind(id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ── App entry ─────────────────────────────────────────────────────────────────

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("could not resolve app data dir");
            std::fs::create_dir_all(&app_dir).expect("could not create app data dir");

            let db_path = app_dir.join("mixolog.db");
            // println!("DB path: {}", db_path.display());
            let db_url = format!("sqlite://{}?mode=rwc", db_path.display());

            tauri::async_runtime::block_on(async move {
                let pool = SqlitePool::connect(&db_url)
                    .await
                    .expect("could not connect to DB");
                setup_db(&pool).await.expect("could not set up DB schema");
                app.manage(DbState(Arc::new(Mutex::new(pool))));
            });

            Ok(())
        })
        .plugin(tauri_plugin_dialog::init()) 
        .invoke_handler(tauri::generate_handler![
            get_libraries,
            create_library,
            rename_library,
            delete_library,
            pick_audio_files,
            get_tracks,
            add_track,
            toggle_favorite,
            delete_track,
            get_hot_cues,
            add_hot_cue,
            delete_hot_cue,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}