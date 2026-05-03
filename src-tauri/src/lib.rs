use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqlitePool, Row};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State, Emitter};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::Mutex;

mod sidecar;
use sidecar::{PythonSidecar, SidecarState};

pub struct DbState(pub Arc<Mutex<SqlitePool>>);

// ── Models ────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Library {
    pub id: i64,
    pub name: String,
    pub track_count: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Playlist {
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
    pub tags: Vec<i64>,
    pub waveform_data: Option<String>,
    pub beats_data: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TagDimension {
    pub id: i64,
    pub name: String,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Tag {
    pub id: i64,
    pub dimension_id: i64,
    pub name: String,
    pub color: String,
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
pub struct CreatePlaylist {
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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct YoutubeResult {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub duration_secs: f64,
    pub view_count: i64,
    pub thumbnail_url: String,
    pub url: String,
}

// ── DB Setup ──────────────────────────────────────────────────────────────────

async fn setup_db(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
    )
    .execute(pool)
    .await?;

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
        "CREATE TABLE IF NOT EXISTS playlists (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            name       TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS playlist_tracks (
            playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
            track_id    INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
            position    INTEGER NOT NULL DEFAULT 0,
            added_at    TEXT NOT NULL DEFAULT (datetime('now')),
            PRIMARY KEY (playlist_id, track_id)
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
            favorite       INTEGER NOT NULL DEFAULT 0,
            waveform_data  TEXT,
            beats_data     TEXT,
            added_at       TEXT NOT NULL DEFAULT (datetime('now'))
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS tag_dimensions (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            name       TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS tags (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            dimension_id INTEGER NOT NULL REFERENCES tag_dimensions(id) ON DELETE CASCADE,
            name         TEXT NOT NULL,
            color        TEXT NOT NULL DEFAULT '#1db97a'
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS track_tags (
            track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
            tag_id   INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
            PRIMARY KEY (track_id, tag_id)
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

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AnalysisResult {
    pub bpm: f64,
    pub key_note: String,
    pub camelot: String,
    pub key_confidence: f64,
    pub bpm_confidence: f64,
    pub duration_secs: f64,
    pub beats: Vec<f64>,
    pub waveform: Vec<f64>,
}

// ── Commands ──────────────────────────────────────────────────────────────────

#[tauri::command]
async fn get_setting(state: State<'_, DbState>, key: String) -> Result<Option<String>, String> {
    let pool = state.0.lock().await;
    let row = sqlx::query("SELECT value FROM settings WHERE key = ?")
        .bind(&key)
        .fetch_optional(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(row.map(|r| r.get("value")))
}

#[tauri::command]
async fn set_setting(state: State<'_, DbState>, key: String, value: String) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("INSERT INTO settings (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value")
        .bind(&key)
        .bind(&value)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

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
async fn get_playlists(state: State<'_, DbState>) -> Result<Vec<Playlist>, String> {
    let pool = state.0.lock().await;
    let rows = sqlx::query(
        "SELECT p.id, p.name, COUNT(pt.track_id) as track_count
         FROM playlists p
         LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
         GROUP BY p.id ORDER BY p.created_at",
    )
    .fetch_all(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows.iter().map(|r| Playlist {
        id: r.get("id"),
        name: r.get("name"),
        track_count: r.get("track_count"),
    }).collect())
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
async fn create_playlist(
    state: State<'_, DbState>,
    payload: CreatePlaylist,
) -> Result<Playlist, String> {
    let pool = state.0.lock().await;
    let id = sqlx::query("INSERT INTO playlists (name) VALUES (?)")
        .bind(&payload.name)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?
        .last_insert_rowid();

    Ok(Playlist {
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
async fn rename_playlist(state: State<'_, DbState>, id: i64, name: String) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("UPDATE playlists SET name = ? WHERE id = ?")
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
async fn delete_playlist(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("DELETE FROM playlists WHERE id = ?")
        .bind(id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_tracks_from_library(state: State<'_, DbState>, library_id: i64) -> Result<Vec<Track>, String> {
    let pool = state.0.lock().await;
    let rows = sqlx::query("SELECT * FROM tracks WHERE library_id = ? ORDER BY added_at DESC")
        .bind(library_id)
        .fetch_all(&*pool)
        .await
        .map_err(|e| e.to_string())?;

    let mut tracks = vec![];
    for r in rows {
        let id: i64 = r.get("id");
        let tag_rows = sqlx::query("SELECT tag_id FROM track_tags WHERE track_id = ?")
            .bind(id)
            .fetch_all(&*pool)
            .await
            .map_err(|e| e.to_string())?;
        let tags: Vec<i64> = tag_rows.iter().map(|r| r.get("tag_id")).collect();
        tracks.push(Track {
            id,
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
            beats_data: r.get("beats_data"),
            added_at: r.get("added_at"),
            tags,
        });
    }
    Ok(tracks)
}

#[tauri::command]
async fn get_tracks_from_playlist(
    state: State<'_, DbState>,
    playlist_id: i64,
) -> Result<Vec<Track>, String> {
    let pool = state.0.lock().await;
    let rows = sqlx::query(
        "SELECT t.* FROM tracks t
         INNER JOIN playlist_tracks pt ON pt.track_id = t.id
         WHERE pt.playlist_id = ?
         ORDER BY pt.position ASC",
    )
    .bind(playlist_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut tracks = vec![];
    for r in rows {
        let id: i64 = r.get("id");
        let tag_rows = sqlx::query("SELECT tag_id FROM track_tags WHERE track_id = ?")
            .bind(id)
            .fetch_all(&*pool)
            .await
            .map_err(|e| e.to_string())?;
        let tags: Vec<i64> = tag_rows.iter().map(|r| r.get("tag_id")).collect();
        tracks.push(Track {
            id,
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
            beats_data: r.get("beats_data"),
            added_at: r.get("added_at"),
            tags,
        });
    }
    Ok(tracks)
}

#[tauri::command]
async fn reorder_playlist_tracks(
    state: State<'_, DbState>,
    playlist_id: i64,
    track_ids: Vec<i64>,
) -> Result<(), String> {
    let pool = state.0.lock().await;
    for (pos, track_id) in track_ids.iter().enumerate() {
        sqlx::query("UPDATE playlist_tracks SET position = ? WHERE playlist_id = ? AND track_id = ?")
            .bind(pos as i64)
            .bind(playlist_id)
            .bind(track_id)
            .execute(&*pool)
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn add_track_to_playlist(
    state: State<'_, DbState>,
    playlist_id: i64,
    track_id: i64,
) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query(
        "INSERT OR IGNORE INTO playlist_tracks (playlist_id, track_id, position)
         VALUES (?, ?, (SELECT COALESCE(MAX(position)+1, 0) FROM playlist_tracks WHERE playlist_id = ?))",
    )
    .bind(playlist_id)
    .bind(track_id)
    .bind(playlist_id)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn remove_track_from_playlist(
    state: State<'_, DbState>,
    playlist_id: i64,
    track_id: i64,
) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("DELETE FROM playlist_tracks WHERE playlist_id = ? AND track_id = ?")
        .bind(playlist_id)
        .bind(track_id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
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
async fn add_track_to_library(state: State<'_, DbState>, payload: AddTrack) -> Result<Track, String> {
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
        beats_data: None,
        added_at: "now".to_string(),
        tags: vec![],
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

// Dimensions / tags
#[tauri::command]
async fn get_dimensions(state: State<'_, DbState>) -> Result<Vec<TagDimension>, String> {
    let pool = state.0.lock().await;
    let dims = sqlx::query("SELECT * FROM tag_dimensions ORDER BY created_at")
        .fetch_all(&*pool)
        .await
        .map_err(|e| e.to_string())?;

    let mut result = vec![];
    for d in dims {
        let id: i64 = d.get("id");
        let tags = sqlx::query("SELECT * FROM tags WHERE dimension_id = ? ORDER BY name")
            .bind(id)
            .fetch_all(&*pool)
            .await
            .map_err(|e| e.to_string())?
            .iter()
            .map(|r| Tag {
                id: r.get("id"),
                dimension_id: r.get("dimension_id"),
                name: r.get("name"),
                color: r.get("color"),
            })
            .collect();
        result.push(TagDimension { id, name: d.get("name"), tags });
    }
    Ok(result)
}

#[tauri::command]
async fn create_dimension(state: State<'_, DbState>, name: String) -> Result<TagDimension, String> {
    let pool = state.0.lock().await;
    let id = sqlx::query("INSERT INTO tag_dimensions (name) VALUES (?)")
        .bind(&name)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?
        .last_insert_rowid();
    Ok(TagDimension { id, name, tags: vec![] })
}

#[tauri::command]
async fn delete_dimension(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("DELETE FROM tag_dimensions WHERE id = ?")
        .bind(id).execute(&*pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn create_tag(state: State<'_, DbState>, dimension_id: i64, name: String, color: String) -> Result<Tag, String> {
    let pool = state.0.lock().await;
    let id = sqlx::query("INSERT INTO tags (dimension_id, name, color) VALUES (?, ?, ?)")
        .bind(dimension_id).bind(&name).bind(&color)
        .execute(&*pool).await.map_err(|e| e.to_string())?
        .last_insert_rowid();
    Ok(Tag { id, dimension_id, name, color })
}

#[tauri::command]
async fn delete_tag(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let pool = state.0.lock().await;
    sqlx::query("DELETE FROM tags WHERE id = ?")
        .bind(id).execute(&*pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_track_tags(state: State<'_, DbState>, track_id: i64) -> Result<Vec<i64>, String> {
    let pool = state.0.lock().await;
    let rows = sqlx::query("SELECT tag_id FROM track_tags WHERE track_id = ?")
        .bind(track_id).fetch_all(&*pool).await.map_err(|e| e.to_string())?;
    Ok(rows.iter().map(|r| r.get("tag_id")).collect())
}

#[tauri::command]
async fn toggle_track_tag(state: State<'_, DbState>, track_id: i64, tag_id: i64) -> Result<bool, String> {
    let pool = state.0.lock().await;
    let exists: bool = sqlx::query("SELECT 1 FROM track_tags WHERE track_id = ? AND tag_id = ?")
        .bind(track_id).bind(tag_id).fetch_optional(&*pool).await
        .map_err(|e| e.to_string())?.is_some();
    if exists {
        sqlx::query("DELETE FROM track_tags WHERE track_id = ? AND tag_id = ?")
            .bind(track_id).bind(tag_id).execute(&*pool).await.map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        sqlx::query("INSERT INTO track_tags (track_id, tag_id) VALUES (?, ?)")
            .bind(track_id).bind(tag_id).execute(&*pool).await.map_err(|e| e.to_string())?;
        Ok(true)
    }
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

// ── Analysis commands ─────────────────────────────────────────────────────────
 
#[tauri::command]
async fn analyse_track(
    state: State<'_, DbState>,
    sidecar: State<'_, SidecarState>,
    track_id: i64,
) -> Result<AnalysisResult, String> {
    let file_path = {
        let pool = state.0.lock().await;
        let row = sqlx::query("SELECT file_path FROM tracks WHERE id = ?")
            .bind(track_id)
            .fetch_one(&*pool)
            .await
            .map_err(|e| e.to_string())?;
        row.get::<String, _>("file_path")
    };
 
    let result = {
        let mut sc = sidecar.0.lock().await;
        let sc = sc.as_mut().ok_or("Sidecar not running")?;
        sc.call("analyse", serde_json::json!({ "path": file_path, "waveform_samples": 10000 }))?
    };
 
    let analysis: AnalysisResult =
        serde_json::from_value(result).map_err(|e| e.to_string())?;
 
    {
        let pool = state.0.lock().await;
        let waveform_json = serde_json::to_string(&analysis.waveform).map_err(|e| e.to_string())?;
        let beats_json = serde_json::to_string(&analysis.beats).map_err(|e| e.to_string())?;
        sqlx::query(
            "UPDATE tracks SET bpm = ?, key_note = ?, duration_secs = ?, waveform_data = ?, beats_data = ? WHERE id = ?",
        )
        .bind(analysis.bpm)
        .bind(&analysis.key_note)
        .bind(analysis.duration_secs)
        .bind(&waveform_json)
        .bind(&beats_json)
        .bind(track_id)
        .execute(&*pool)
        .await
        .map_err(|e| e.to_string())?;
    }
 
    Ok(analysis)
}
 
#[tauri::command]
async fn analyse_batch(
    state: State<'_, DbState>,
    sidecar: State<'_, SidecarState>,
    track_ids: Vec<i64>,
) -> Result<Vec<serde_json::Value>, String> {
    let paths: Vec<(i64, String)> = {
        let pool = state.0.lock().await;
        let mut result = vec![];
        for id in &track_ids {
            let row = sqlx::query("SELECT file_path FROM tracks WHERE id = ?")
                .bind(id)
                .fetch_one(&*pool)
                .await
                .map_err(|e| e.to_string())?;
            result.push((*id, row.get::<String, _>("file_path")));
        }
        result
    };
 
    let path_list: Vec<&str> = paths.iter().map(|(_, p)| p.as_str()).collect();
 
    let result = {
        let mut sc = sidecar.0.lock().await;
        let sc = sc.as_mut().ok_or("Sidecar not running")?;
        sc.call("analyse_batch", serde_json::json!({ "paths": path_list, "waveform_samples": 1000 }))?
    };
 
    let results_arr = result["results"]
        .as_array()
        .ok_or("Invalid batch response")?
        .clone();
 
    {
        let pool = state.0.lock().await;
        for (i, item) in results_arr.iter().enumerate() {
            if item["ok"].as_bool().unwrap_or(false) {
                let track_id = paths[i].0;
                let data = &item["data"];
                let waveform_json = serde_json::to_string(&data["waveform"]).unwrap_or_default();
                let beats_json = serde_json::to_string(&data["beats"]).unwrap_or_default();
                let _ = sqlx::query(
                    "UPDATE tracks SET bpm = ?, key_note = ?, duration_secs = ?, waveform_data = ?, beats_data = ? WHERE id = ?",
                )
                .bind(data["bpm"].as_f64())
                .bind(data["key_note"].as_str())
                .bind(data["duration_secs"].as_f64())
                .bind(&waveform_json)
                .bind(&beats_json)
                .bind(track_id)
                .execute(&*pool)
                .await;
            }
        }
    }
 
    Ok(results_arr)
}
 
#[tauri::command]
async fn sidecar_ping(sidecar: State<'_, SidecarState>) -> Result<bool, String> {
    let mut sc = sidecar.0.lock().await;
    let sc = sc.as_mut().ok_or("Sidecar not running")?;
    sc.call("ping", serde_json::json!({}))?;
    Ok(true)
}


// ── Download ─────────────────────────────────────────────────────────────────
#[tauri::command]
async fn search_youtube(
    sidecar: State<'_, SidecarState>,
    query: String,
) -> Result<Vec<YoutubeResult>, String> {
    let result = {
        let mut sc = sidecar.0.lock().await;
        let sc = sc.as_mut().ok_or("Sidecar not running")?;
        sc.call("search", serde_json::json!({ "query": query, "max_results": 10 }))?
    };
    let results: Vec<YoutubeResult> =
        serde_json::from_value(result["results"].clone()).map_err(|e| e.to_string())?;
    Ok(results)
}

#[tauri::command]
async fn download_track_yt(
    app: AppHandle,
    state: State<'_, DbState>,
    sidecar: State<'_, SidecarState>,
    video_id: String,
    library_id: i64,
    output_dir: String,
) -> Result<Track, String> {
    let event_id = video_id.clone();

    let result = {
        let mut sc = sidecar.0.lock().await;
        let sc = sc.as_mut().ok_or("Sidecar not running")?;
        sc.call_streaming(
            "download",
            serde_json::json!({ "video_id": video_id, "output_dir": output_dir }),
            |pct, status| {
                let _ = app.emit(
                    "download-progress",
                    serde_json::json!({
                        "video_id": event_id,
                        "pct": pct,
                        "status": status,
                    }),
                );
            },
        )?
    };

    let file_path: String = result["file_path"].as_str().unwrap_or("").to_string();
    let title:     String = result["title"].as_str().unwrap_or("Unknown").to_string();
    let artist:    String = result["artist"].as_str().unwrap_or("").to_string();
    let duration:  f64    = result["duration_secs"].as_f64().unwrap_or(0.0);

    // Insert into DB
    let pool = state.0.lock().await;
    let id = sqlx::query(
        "INSERT INTO tracks (library_id, title, artist, file_path, duration_secs, favorite)
         VALUES (?, ?, ?, ?, ?, 0)",
    )
    .bind(library_id)
    .bind(&title)
    .bind(&artist)
    .bind(&file_path)
    .bind(duration)
    .execute(&*pool)
    .await
    .map_err(|e| e.to_string())?
    .last_insert_rowid();

    Ok(Track {
        id,
        library_id,
        title,
        artist,
        album: None,
        file_path,
        bpm: None,
        key_note: None,
        duration_secs: Some(duration),
        favorite: false,
        waveform_data: None,
        beats_data: None,
        added_at: "now".to_string(),
        tags: vec![],
    })
}

#[tauri::command]
async fn get_download_dir(app: AppHandle) -> Result<String, String> {
    let dir = app
        .path()
        .audio_dir()
        .or_else(|_| app.path().download_dir())
        .or_else(|_| app.path().home_dir())
        .map_err(|e| e.to_string())?
        .join("Mixolog");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.to_string_lossy().to_string())
}


// ── App entry ─────────────────────────────────────────────────────────────────

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init()) 
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("could not resolve app data dir");
            std::fs::create_dir_all(&app_dir).expect("could not create app data dir");

            let resource_dir = app
                .path()
                .resource_dir()
                .expect("could not resolve resource dir");

            let db_path = app_dir.join("mixolog.db");
            let db_url = format!("sqlite://{}?mode=rwc", db_path.display());

            let app_handle = app.handle().clone();
            tauri::async_runtime::block_on(async move {
                let pool = SqlitePool::connect(&db_url)
                    .await
                    .expect("could not connect to DB");
                setup_db(&pool).await.expect("could not set up DB schema");
                app_handle.manage(DbState(Arc::new(Mutex::new(pool))));
            });

            // Resolve paths. In development: use the venv python, in production: use bundled binary next to the app
            let (python_bin, sidecar_path) = if cfg!(debug_assertions) {
                let project_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .parent()
                    .unwrap()
                    .to_path_buf();
                let python = project_root
                    .join("src-python")
                    .join(".venv")
                    .join(if cfg!(target_os = "windows") { "Scripts/python.exe" } else { "bin/python3" });
                let sidecar = project_root
                    .join("src-python")
                    .join("sidecar.py");
                (python.to_string_lossy().to_string(), sidecar.to_string_lossy().to_string())
            } else {
                let sidecar = resource_dir
                    .join("sidecar")
                    .to_string_lossy()
                    .to_string();
                (sidecar.clone(), sidecar)
            };
            
            let sidecar = match PythonSidecar::spawn(&python_bin, &sidecar_path) {
                Ok(s) => {
                    println!("[sidecar] Python sidecar started");
                    Some(s)
                }
                Err(e) => {
                    eprintln!("[sidecar] Failed to start: {e}");
                    None
                }
            };

            app.manage(SidecarState(Arc::new(Mutex::new(sidecar))));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_setting, set_setting, 
            get_libraries, create_library, rename_library, delete_library,
            get_playlists, create_playlist, rename_playlist, delete_playlist,
            pick_audio_files,
            get_tracks_from_library, get_tracks_from_playlist,
            add_track_to_library, add_track_to_playlist,
            toggle_favorite,
            reorder_playlist_tracks,
            delete_track, remove_track_from_playlist,
            get_dimensions, create_dimension, delete_dimension,
            create_tag, delete_tag,
            get_track_tags, toggle_track_tag,
            get_hot_cues, add_hot_cue, delete_hot_cue,
            analyse_track, analyse_batch, sidecar_ping,
            search_youtube, download_track_yt, get_download_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}