// Scheduler module - Background monitoring scheduler

use tokio::time::{interval, Duration};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri::Manager;

/// Monitoring status
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum MonitorStatus {
    Stopped,
    Active,
    Paused,
    Error,
}

impl Default for MonitorStatus {
    fn default() -> Self {
        MonitorStatus::Stopped
    }
}

/// Schedule change types
#[derive(Debug, Clone, Serialize)]
pub enum ScheduleChange {
    NewVessel(String),
    ModifiedSchedule(String),
    CancelledVessel(String),
}

/// Previous schedule state for change detection
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScheduleSnapshot {
    pub vessels: Vec<String>,
    pub last_update: String,
}

/// Shared monitoring state
pub struct MonitorState {
    pub status: Mutex<MonitorStatus>,
    pub is_running: AtomicBool,
    pub previous_snapshot: Mutex<Option<ScheduleSnapshot>>,
}

impl MonitorState {
    pub fn new() -> Self {
        Self {
            status: Mutex::new(MonitorStatus::Stopped),
            is_running: AtomicBool::new(false),
            previous_snapshot: Mutex::new(None),
        }
    }
    
    pub async fn start(&self) -> bool {
        self.is_running.store(true, Ordering::SeqCst);
        *self.status.lock().await = MonitorStatus::Active;
        true
    }
    
    pub async fn pause(&self) {
        self.is_running.store(false, Ordering::SeqCst);
        *self.status.lock().await = MonitorStatus::Paused;
    }
    
    pub async fn stop(&self) {
        self.is_running.store(false, Ordering::SeqCst);
        *self.status.lock().await = MonitorStatus::Stopped;
    }
    
    pub async fn get_status(&self) -> MonitorStatus {
        self.status.lock().await.clone()
    }
    
    /// Detect changes between current and previous schedule
    pub async fn detect_changes(&self, current_vessels: Vec<String>) -> Vec<ScheduleChange> {
        let mut changes = Vec::new();
        let mut previous = self.previous_snapshot.lock().await;
        
        match previous.as_ref() {
            Some(prev) => {
                let prev_set: std::collections::HashSet<_> = prev.vessels.iter().cloned().collect();
                let current_set: std::collections::HashSet<_> = current_vessels.iter().cloned().collect();
                
                // Find new vessels
                for vessel in &current_vessels {
                    if !prev_set.contains(vessel) {
                        changes.push(ScheduleChange::NewVessel(vessel.clone()));
                    }
                }
                
                // Find cancelled vessels
                for vessel in &prev.vessels {
                    if !current_set.contains(vessel) {
                        changes.push(ScheduleChange::CancelledVessel(vessel.clone()));
                    }
                }
                
                // If vessel count changed but we can't detect specifics, mark as modified
                if prev.vessels.len() != current_vessels.len() && changes.is_empty() {
                    log::info!("Schedule modified: {} vessels -> {} vessels", 
                        prev.vessels.len(), current_vessels.len());
                }
            }
            None => {
                // First run - no changes to detect
                log::info!("Initial schedule snapshot created with {} vessels", current_vessels.len());
            }
        }
        
        // Update previous snapshot
        *previous = Some(ScheduleSnapshot {
            vessels: current_vessels,
            last_update: chrono_lite_now(),
        });
        
        changes
    }
}

/// Get current timestamp in ISO format (lightweight, no chrono dependency)
fn chrono_lite_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    // Simple ISO-like format
    let hours = (secs / 3600) % 24;
    let mins = (secs / 60) % 60;
    let s = secs % 60;
    format!("{:02}:{:02}:{:02}", hours, mins, s)
}

/// Check if current time is within quiet hours
pub fn is_quiet_hours(enabled: bool, start: &str, end: &str) -> bool {
    if !enabled {
        return false;
    }
    
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let current_secs = now.as_secs();
    
    // Parse times (format: "HH:MM")
    let parse_time = |t: &str| -> u64 {
        let parts: Vec<&str> = t.split(':').collect();
        if parts.len() == 2 {
            let hours: u64 = parts[0].parse().unwrap_or(0);
            let mins: u64 = parts[1].parse().unwrap_or(0);
            hours * 3600 + mins * 60
        } else {
            0
        }
    };
    
    let start_secs = parse_time(start);
    let end_secs = parse_time(end);
    
    // Handle overnight quiet hours (e.g., 22:00 to 08:00)
    if start_secs <= end_secs {
        // Normal case: quiet hours within same day
        current_secs >= start_secs && current_secs < end_secs
    } else {
        // Overnight: quiet hours span midnight
        current_secs >= start_secs || current_secs < end_secs
    }
}

/// Background scheduler for periodic vessel fetching
pub struct Scheduler {
    state: Arc<MonitorState>,
    interval_secs: u64,
    app_handle: Option<AppHandle>,
}

impl Scheduler {
    pub fn new(state: Arc<MonitorState>, interval_secs: u64) -> Self {
        Self { state, interval_secs, app_handle: None }
    }

    pub fn with_app_handle(state: Arc<MonitorState>, interval_secs: u64, app_handle: AppHandle) -> Self {
        Self { state, interval_secs, app_handle: Some(app_handle) }
    }
    
    pub async fn run(&self) {
        let mut ticker = interval(Duration::from_secs(self.interval_secs));
        
        loop {
            ticker.tick().await;
            
            if !self.state.is_running.load(Ordering::SeqCst) {
                continue;
            }
            
            log::info!("Running scheduled vessel fetch...");
            
            // Fetch vessel data
            match fetch_vessels().await {
                Ok(vessels) => {
                    let vessel_keys: Vec<String> = vessels.iter().map(|v| v.key.clone()).collect();
                    log::info!("Fetched {} vessels", vessel_keys.len());
                    
                    // Detect changes
                    let changes = self.state.detect_changes(vessel_keys.clone()).await;
                    
                    if !changes.is_empty() {
                        log::info!("Detected {} schedule changes", changes.len());
                        
                        // Check quiet hours before sending notification
                        let quiet_hours_config = get_quiet_hours_config(&self.app_handle).await;
                        
                        if !is_quiet_hours(quiet_hours_config.enabled, &quiet_hours_config.start, &quiet_hours_config.end) {
                            // Send notification
                            let title = format!("Schedule Update: {} changes", changes.len());
                            let body = format_changes_message(&changes);
                            
                            if let Some(ref app) = self.app_handle {
                                let _ = send_notification_internal(app, &title, &body).await;
                            }
                        } else {
                            log::info!("Skipping notification - quiet hours active");
                        }
                    }
                }
                Err(e) => {
                    log::error!("Failed to fetch vessels: {}", e);
                }
            }
        }
    }
}

/// Vessel struct for parsing API response
#[derive(Debug, Clone, serde::Deserialize)]
struct VesselInfo {
    key: String,
    name: String,
}

/// Fetch vessels from Unifeeder API
async fn fetch_vessels() -> Result<Vec<VesselInfo>, String> {
    use crate::scraper::{UnifeederClient, parse_vessel_data, Vessel};
    
    let client = UnifeederClient::new();
    
    client.establish_session()
        .await
        .map_err(|e| format!("Session failed: {}", e))?;
    
    let raw_data = client.get_vessels()
        .await
        .map_err(|e| format!("Get vessels failed: {}", e))?;
    
    let vessels: Vec<Vessel> = parse_vessel_data(&raw_data)
        .map_err(|e| format!("Parse failed: {}", e))?;
    
    Ok(vessels.into_iter().map(|v| VesselInfo { key: v.key, name: v.name }).collect())
}

/// Quiet hours config from app state
struct QuietHoursConfig {
    enabled: bool,
    start: String,
    end: String,
}

async fn get_quiet_hours_config(app_handle: &Option<AppHandle>) -> QuietHoursConfig {
    if let Some(ref app) = app_handle {
        if let Some(state) = app.try_state::<tauri::State<'_, std::sync::Arc<crate::state::AppState>>>() {
            let config = state.config.lock().await;
            return QuietHoursConfig {
                enabled: config.quiet_hours_enabled,
                start: config.quiet_hours_start.clone(),
                end: config.quiet_hours_end.clone(),
            };
        }
    }
    QuietHoursConfig {
        enabled: false,
        start: "22:00".to_string(),
        end: "08:00".to_string(),
    }
}

/// Send notification via Tauri
async fn send_notification_internal(app: &AppHandle, title: &str, body: &str) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| format!("Notification failed: {}", e))
}

/// Format changes into notification message
fn format_changes_message(changes: &[ScheduleChange]) -> String {
    let mut parts = Vec::new();
    for change in changes.iter().take(5) {
        let msg = match change {
            ScheduleChange::NewVessel(name) => format!("+ {}", name),
            ScheduleChange::ModifiedSchedule(name) => format!("~ {}", name),
            ScheduleChange::CancelledVessel(name) => format!("- {}", name),
        };
        parts.push(msg);
    }
    if changes.len() > 5 {
        parts.push(format!("... and {} more", changes.len() - 5));
    }
    parts.join(", ")
}
