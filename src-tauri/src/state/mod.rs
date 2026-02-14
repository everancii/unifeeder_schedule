// State module - Application state management

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tauri::AppHandle;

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

/// Load state from store (takes owned AppHandle)
pub async fn load_state(app: AppHandle) -> Result<MonitorConfig, String> {
    use tauri_plugin_store::StoreExt;
    
    let store = app.store("state.json").map_err(|e| e.to_string())?;
    
    if let Some(config) = store.get("monitor_config") {
        if let Ok(config) = serde_json::from_value::<MonitorConfig>(config.clone()) {
            return Ok(config);
        }
    }
    
    Ok(MonitorConfig::default())
}

/// Save state to store (takes owned AppHandle)
pub async fn save_state(app: AppHandle, config: &MonitorConfig) -> Result<(), String> {
    use tauri_plugin_store::StoreExt;
    
    let store = app.store("state.json").map_err(|e| e.to_string())?;
    store.set("monitor_config", serde_json::json!(config));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}
