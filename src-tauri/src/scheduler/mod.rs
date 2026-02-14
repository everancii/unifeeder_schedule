// Scheduler module - Background monitoring scheduler

use tokio::time::{interval, Duration};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use serde::{Deserialize, Serialize};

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
}

impl Scheduler {
    pub fn new(state: Arc<MonitorState>, interval_secs: u64) -> Self {
        Self { state, interval_secs }
    }
    
    pub async fn run(&self) {
        let mut ticker = interval(Duration::from_secs(self.interval_secs));
        
        loop {
            ticker.tick().await;
            
            if !self.state.is_running.load(Ordering::SeqCst) {
                continue;
            }
            
            // Fetch vessel data here
            // This would call the scraper functions
            log::info!("Running scheduled vessel fetch...");
        }
    }
}
