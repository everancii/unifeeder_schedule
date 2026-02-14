// Tauri commands for state management

use crate::state::{AppState, MonitorConfig};
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

/// Get current configuration
#[tauri::command]
pub async fn get_config(state: State<'_, Arc<AppState>>) -> Result<MonitorConfig, String> {
    Ok(state.get_config().await)
}

/// Add a vessel to favorites
#[tauri::command]
pub async fn add_favorite(
    state: State<'_, Arc<AppState>>,
    vessel_key: String,
) -> Result<(), String> {
    state.add_favorite(vessel_key).await;
    Ok(())
}

/// Remove a vessel from favorites
#[tauri::command]
pub async fn remove_favorite(
    state: State<'_, Arc<AppState>>,
    vessel_key: String,
) -> Result<(), String> {
    state.remove_favorite(&vessel_key).await;
    Ok(())
}

/// Get list of favorites
#[tauri::command]
pub async fn get_favorites(state: State<'_, Arc<AppState>>) -> Result<Vec<String>, String> {
    Ok(state.get_favorites().await)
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
