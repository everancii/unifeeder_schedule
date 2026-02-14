// Tauri commands for state management

use crate::state::{AppState, MonitorConfig};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Favorite {
    pub id: i64,
    pub vessel_key: String,
    pub vessel_name: String,
    pub added_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub success_count: i64,
    pub duplicate_count: i64,
    pub error_count: i64,
    pub errors: Vec<String>,
}

/// Get the database path for the app
fn get_db_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data dir: {}", e))?;
    
    // Create directory if it doesn't exist
    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data dir: {}", e))?;
    
    Ok(app_data_dir.join("favorites.db"))
}

/// Get a database connection
fn get_db_connection(app: &AppHandle) -> Result<Connection, String> {
    let db_path = get_db_path(app)?;
    Connection::open(&db_path).map_err(|e| format!("Failed to open database: {}", e))
}

/// Initialize the favorites table if it doesn't exist
fn init_favorites_table(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS favorites (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            vessel_key TEXT NOT NULL UNIQUE,
            vessel_name TEXT NOT NULL,
            added_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )
    .map_err(|e| format!("Failed to create favorites table: {}", e))?;
    
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_favorites_vessel_key ON favorites(vessel_key)",
        [],
    )
    .map_err(|e| format!("Failed to create index: {}", e))?;
    
    Ok(())
}

/// Get current configuration
#[tauri::command]
pub async fn get_config(state: State<'_, Arc<AppState>>) -> Result<MonitorConfig, String> {
    Ok(state.get_config().await)
}

/// Add a vessel to favorites using SQLite
#[tauri::command]
pub async fn add_favorite(
    app: AppHandle,
    vessel_key: String,
    vessel_name: String,
) -> Result<(), String> {
    let conn = get_db_connection(&app)?;
    init_favorites_table(&conn)?;
    
    // Check if already exists
    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM favorites WHERE vessel_key = ?1)",
            [&vessel_key],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    
    if exists {
        return Err("Vessel already in favorites".to_string());
    }
    
    // Insert new favorite
    conn.execute(
        "INSERT INTO favorites (vessel_key, vessel_name) VALUES (?1, ?2)",
        [&vessel_key, &vessel_name],
    )
    .map_err(|e| e.to_string())?;
    
    Ok(())
}

/// Remove a vessel from favorites using SQLite
#[tauri::command]
pub async fn remove_favorite(
    app: AppHandle,
    vessel_key: String,
) -> Result<(), String> {
    let conn = get_db_connection(&app)?;
    
    conn.execute("DELETE FROM favorites WHERE vessel_key = ?1", [&vessel_key])
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

/// Get list of favorites from SQLite
#[tauri::command]
pub async fn get_favorites(app: AppHandle) -> Result<Vec<Favorite>, String> {
    let conn = get_db_connection(&app)?;
    init_favorites_table(&conn)?;
    
    let mut stmt = conn
        .prepare("SELECT id, vessel_key, vessel_name, added_at FROM favorites ORDER BY added_at DESC")
        .map_err(|e| e.to_string())?;
    
    let favorites_iter = stmt
        .query_map([], |row| {
            Ok(Favorite {
                id: row.get(0)?,
                vessel_key: row.get(1)?,
                vessel_name: row.get(2)?,
                added_at: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    
    let mut favorites = Vec::new();
    for favorite in favorites_iter {
        favorites.push(favorite.map_err(|e| e.to_string())?);
    }
    
    Ok(favorites)
}

/// Import favorites from a JSON file with streaming
#[tauri::command]
pub async fn import_favorites(
    app: AppHandle,
    file_path: String,
) -> Result<ImportResult, String> {
    use std::fs::File;
    use std::io::BufReader;
    
    // Read and parse JSON file
    let file = File::open(&file_path).map_err(|e| format!("Failed to open file: {}", e))?;
    let reader = BufReader::new(file);
    
    // Parse JSON as array of vessels
    let vessels: Vec<VesselImport> = serde_json::from_reader(reader)
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;
    
    let mut success_count = 0i64;
    let mut duplicate_count = 0i64;
    let mut error_count = 0i64;
    let mut errors = Vec::new();
    
    let conn = get_db_connection(&app)?;
    init_favorites_table(&conn)?;
    
    for vessel in vessels {
        // Validate vessel data
        let vessel_key = vessel.vessel_key.trim().to_string();
        let vessel_name = vessel.vessel_name.trim().to_string();
        
        if vessel_key.is_empty() {
            error_count += 1;
            errors.push(format!("Empty vessel_key for vessel: {}", vessel_name));
            continue;
        }
        
        if vessel_name.is_empty() {
            error_count += 1;
            errors.push(format!("Empty vessel_name for key: {}", vessel_key));
            continue;
        }
        
        // Check for duplicates
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM favorites WHERE vessel_key = ?1)",
                [&vessel_key],
                |row| row.get(0),
            )
            .unwrap_or(false);
        
        if exists {
            duplicate_count += 1;
            continue;
        }
        
        // Insert new favorite
        match conn.execute(
            "INSERT INTO favorites (vessel_key, vessel_name) VALUES (?1, ?2)",
            [&vessel_key, &vessel_name],
        ) {
            Ok(_) => success_count += 1,
            Err(e) => {
                error_count += 1;
                errors.push(format!("Failed to insert {}: {}", vessel_key, e));
            }
        }
    }
    
    Ok(ImportResult {
        success_count,
        duplicate_count,
        error_count,
        errors,
    })
}

#[derive(Debug, Deserialize)]
struct VesselImport {
    vessel_key: String,
    vessel_name: String,
}

/// Set monitoring enabled/disabled
#[tauri::command]
pub async fn set_monitoring_enabled(
    state: State<'_, Arc<AppState>>,
    enabled: bool,
) -> Result<(), String> {
    state.set_enabled(enabled).await;
    Ok(())
}

/// Check if monitoring is enabled
#[tauri::command]
pub async fn is_monitoring_enabled(state: State<'_, Arc<AppState>>) -> Result<bool, String> {
    Ok(state.is_enabled().await)
}

/// Set quiet hours configuration
#[tauri::command]
pub async fn set_quiet_hours(
    state: State<'_, Arc<AppState>>,
    enabled: bool,
    start: String,
    end: String,
) -> Result<(), String> {
    state.set_quiet_hours(enabled, start, end).await;
    Ok(())
}

/// Get quiet hours configuration
#[tauri::command]
pub async fn get_quiet_hours(
    state: State<'_, Arc<AppState>>,
) -> Result<(bool, String, String), String> {
    let config = state.get_config().await;
    Ok((
        config.quiet_hours_enabled,
        config.quiet_hours_start,
        config.quiet_hours_end,
    ))
}

/// Set view mode preference
#[tauri::command]
pub async fn set_view_mode(
    state: State<'_, Arc<AppState>>,
    mode: String,
) -> Result<(), String> {
    // Validate mode is one of the allowed values
    if !["table", "card", "timeline"].contains(&mode.as_str()) {
        return Err("Invalid view mode. Must be 'table', 'card', or 'timeline'".to_string());
    }
    state.set_view_mode(mode).await;
    Ok(())
}

/// Get view mode preference
#[tauri::command]
pub async fn get_view_mode(state: State<'_, Arc<AppState>>) -> Result<String, String> {
    Ok(state.get_view_mode().await)
}

/// Set last updated timestamp (for freshness indicator)
#[tauri::command]
pub async fn set_last_updated(
    state: State<'_, Arc<AppState>>,
    timestamp: String,
) -> Result<(), String> {
    state.set_last_fetch(timestamp).await;
    Ok(())
}

/// Get last updated timestamp
#[tauri::command]
pub async fn get_last_updated(state: State<'_, Arc<AppState>>) -> Result<Option<String>, String> {
    let config = state.get_config().await;
    Ok(config.last_fetch)
}

/// Save current config to persistent store
#[tauri::command]
pub async fn save_config(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let config = state.get_config().await;
    crate::state::save_state(app, &config).await
}
