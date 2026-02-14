// Database module - SQLite initialization and migrations

use tauri_plugin_sql::{Migration, MigrationKind};

/// Database migrations for the application
pub fn get_migrations() -> Vec<Migration> {
    vec![Migration {
        version: 1,
        description: "create_favorites_table",
        sql: r#"
                CREATE TABLE IF NOT EXISTS favorites (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    vessel_key TEXT NOT NULL UNIQUE,
                    vessel_name TEXT NOT NULL,
                    added_at TEXT NOT NULL DEFAULT (datetime('now'))
                );
                CREATE INDEX IF NOT EXISTS idx_favorites_vessel_key ON favorites(vessel_key);
            "#,
        kind: MigrationKind::Up,
    }]
}
