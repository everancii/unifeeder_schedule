// State module - Application state management
// Pure Slint version - no Tauri dependencies

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tokio::sync::Mutex;

/// Persisted monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MonitorConfig {
    pub enabled: bool,
    pub interval_minutes: u32,
    pub last_fetch: Option<String>,
    pub favorites: Vec<String>,
    pub quiet_hours_enabled: bool,
    pub quiet_hours_start: String,
    pub quiet_hours_end: String,
    pub view_mode: String, // "table" | "card" | "timeline"
}

/// Application state with persistence
pub struct AppState {
    pub config: Mutex<MonitorConfig>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            config: Mutex::new(MonitorConfig {
                enabled: false,
                interval_minutes: 5,
                last_fetch: None,
                favorites: Vec::new(),
                quiet_hours_enabled: false,
                quiet_hours_start: "22:00".to_string(),
                quiet_hours_end: "08:00".to_string(),
                view_mode: "table".to_string(),
            }),
        }
    }
    
    pub async fn add_favorite(&self, vessel_key: String) {
        let mut config = self.config.lock().await;
        if !config.favorites.contains(&vessel_key) {
            config.favorites.push(vessel_key);
        }
    }
    
    pub async fn remove_favorite(&self, vessel_key: &str) {
        let mut config = self.config.lock().await;
        config.favorites.retain(|k| k != vessel_key);
    }
    
    pub async fn get_favorites(&self) -> Vec<String> {
        let config = self.config.lock().await;
        config.favorites.clone()
    }
    
    pub async fn set_enabled(&self, enabled: bool) {
        let mut config = self.config.lock().await;
        config.enabled = enabled;
    }
    
    pub async fn is_enabled(&self) -> bool {
        let config = self.config.lock().await;
        config.enabled
    }
    
    pub async fn get_config(&self) -> MonitorConfig {
        self.config.lock().await.clone()
    }
    
    pub async fn set_last_fetch(&self, timestamp: String) {
        let mut config = self.config.lock().await;
        config.last_fetch = Some(timestamp);
    }
    
    pub async fn set_quiet_hours(&self, enabled: bool, start: String, end: String) {
        let mut config = self.config.lock().await;
        config.quiet_hours_enabled = enabled;
        config.quiet_hours_start = start;
        config.quiet_hours_end = end;
    }
    
    pub async fn set_view_mode(&self, mode: String) {
        let mut config = self.config.lock().await;
        config.view_mode = mode;
    }
    
    pub async fn get_view_mode(&self) -> String {
        let config = self.config.lock().await;
        config.view_mode.clone()
    }
}

/// Get the state file path
fn get_state_path() -> PathBuf {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("unifeeder-schedule");
    fs::create_dir_all(&path).ok();
    path.push("state.json");
    path
}

/// Load state from file
pub async fn load_state() -> Result<MonitorConfig, String> {
    let path = get_state_path();
    
    if !path.exists() {
        return Ok(MonitorConfig::default());
    }
    
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read state file: {}", e))?;
    
    let config: MonitorConfig = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse state file: {}", e))?;
    
    Ok(config)
}

/// Save state to file
pub async fn save_state(config: &MonitorConfig) -> Result<(), String> {
    let path = get_state_path();
    
    let content = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize state: {}", e))?;
    
    fs::write(&path, content)
        .map_err(|e| format!("Failed to write state file: {}", e))?;
    
    Ok(())
}
