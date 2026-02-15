// Database module - SQLite initialization and favorites storage
// Pure Slint version - no Tauri dependencies

use rusqlite::{Connection, Result as SqliteResult};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

/// Favorite vessel entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Favorite {
    pub id: i64,
    pub vessel_key: String,
    pub vessel_name: String,
    pub added_at: String,
}

/// Import result from JSON file
#[derive(Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub success_count: i64,
    pub duplicate_count: i64,
    pub error_count: i64,
    pub errors: Vec<String>,
}

/// Database manager for favorites
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Create a new database connection
    pub fn new() -> SqliteResult<Self> {
        let db_path = get_db_path();

        // Ensure directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }

        let conn = Connection::open(&db_path)?;

        // Initialize schema
        init_schema(&conn)?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Add a vessel to favorites
    pub fn add_favorite(&self, vessel_key: &str, vessel_name: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        conn.execute(
            "INSERT OR IGNORE INTO favorites (vessel_key, vessel_name) VALUES (?1, ?2)",
            [vessel_key, vessel_name],
        )
        .map_err(|e| e.to_string())?;

        Ok(())
    }

    /// Remove a vessel from favorites
    pub fn remove_favorite(&self, vessel_key: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        conn.execute("DELETE FROM favorites WHERE vessel_key = ?1", [vessel_key])
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    /// Get all favorites
    pub fn get_all_favorites(&self) -> Result<Vec<Favorite>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        let mut stmt = conn
            .prepare("SELECT id, vessel_key, vessel_name, added_at FROM favorites ORDER BY added_at DESC")
            .map_err(|e| e.to_string())?;

        let favorites = stmt
            .query_map([], |row| {
                Ok(Favorite {
                    id: row.get(0)?,
                    vessel_key: row.get(1)?,
                    vessel_name: row.get(2)?,
                    added_at: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok())
            .collect();

        Ok(favorites)
    }

    /// Search favorites by name or key
    pub fn search_favorites(&self, query: &str) -> Result<Vec<Favorite>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        let search_pattern = format!("%{}%", query.to_lowercase());

        let mut stmt = conn
            .prepare("SELECT id, vessel_key, vessel_name, added_at FROM favorites WHERE LOWER(vessel_name) LIKE ?1 OR LOWER(vessel_key) LIKE ?1 ORDER BY vessel_name LIMIT 20")
            .map_err(|e| e.to_string())?;

        let favorites = stmt
            .query_map([&search_pattern], |row| {
                Ok(Favorite {
                    id: row.get(0)?,
                    vessel_key: row.get(1)?,
                    vessel_name: row.get(2)?,
                    added_at: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok())
            .collect();

        Ok(favorites)
    }

    /// Import favorites from JSON string
    pub fn import_from_json(&self, json_content: &str) -> ImportResult {
        let mut success_count = 0i64;
        let mut duplicate_count = 0i64;
        let mut error_count = 0i64;
        let mut errors = Vec::new();

        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(e) => {
                return ImportResult {
                    success_count: 0,
                    duplicate_count: 0,
                    error_count: 1,
                    errors: vec![format!("Failed to lock database: {}", e)],
                };
            }
        };

        // Check if it's a single object or array
        let is_single_object = json_content.trim().starts_with('{');

        if is_single_object {
            // Single vessel object
            match serde_json::from_str::<VesselImport>(json_content) {
                Ok(vessel) => match process_vessel_import(&conn, &vessel) {
                    Ok(status) => match status {
                        ImportStatus::Success => success_count = 1,
                        ImportStatus::Duplicate => duplicate_count = 1,
                    },
                    Err(e) => {
                        error_count = 1;
                        errors.push(e);
                    }
                },
                Err(e) => {
                    error_count = 1;
                    errors.push(format!("Failed to parse JSON: {}", e));
                }
            }
        } else {
            // Array of vessels - use streaming deserializer
            let deserializer = serde_json::Deserializer::from_str(json_content);
            let stream = deserializer.into_iter::<VesselImport>();

            for result in stream {
                match result {
                    Ok(vessel) => match process_vessel_import(&conn, &vessel) {
                        Ok(status) => match status {
                            ImportStatus::Success => success_count += 1,
                            ImportStatus::Duplicate => duplicate_count += 1,
                        },
                        Err(e) => {
                            error_count += 1;
                            if errors.len() < 10 {
                                errors.push(e);
                            }
                        }
                    },
                    Err(e) => {
                        error_count += 1;
                        if errors.len() < 10 {
                            errors.push(format!("Parse error: {}", e));
                        }
                    }
                }
            }
        }

        ImportResult {
            success_count,
            duplicate_count,
            error_count,
            errors,
        }
    }
}

/// Get the database file path
fn get_db_path() -> PathBuf {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("unifeeder-schedule");
    std::fs::create_dir_all(&path).ok();
    path.push("favorites.db");
    path
}

/// Initialize database schema
fn init_schema(conn: &Connection) -> SqliteResult<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS favorites (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            vessel_key TEXT NOT NULL UNIQUE,
            vessel_name TEXT NOT NULL,
            added_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_favorites_vessel_key ON favorites(vessel_key)",
        [],
    )?;

    Ok(())
}

enum ImportStatus {
    Success,
    Duplicate,
}

fn process_vessel_import(conn: &Connection, vessel: &VesselImport) -> Result<ImportStatus, String> {
    let vessel_key = vessel.vessel_key.trim().to_string();
    let vessel_name = vessel.vessel_name.trim().to_string();

    if vessel_key.is_empty() {
        return Err(format!("Empty vessel_key for vessel: {}", vessel_name));
    }

    if vessel_name.is_empty() {
        return Err(format!("Empty vessel_name for key: {}", vessel_key));
    }

    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM favorites WHERE vessel_key = ?1)",
            [&vessel_key],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if exists {
        return Ok(ImportStatus::Duplicate);
    }

    conn.execute(
        "INSERT INTO favorites (vessel_key, vessel_name) VALUES (?1, ?2)",
        [&vessel_key, &vessel_name],
    )
    .map_err(|e| format!("Failed to insert {}: {}", vessel_key, e))?;

    Ok(ImportStatus::Success)
}

#[derive(Debug, Deserialize)]
struct VesselImport {
    vessel_key: String,
    vessel_name: String,
}
