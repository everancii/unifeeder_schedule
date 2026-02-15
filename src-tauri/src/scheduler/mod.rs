// Scheduler module - Background monitoring scheduler
// Pure Slint version - no Tauri dependencies

use tokio::time::{interval, Duration};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use serde::{Deserialize, Serialize};

/// Monitoring status
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Default)]
pub enum MonitorStatus {
    #[default]
    Stopped,
    Active,
    Paused,
    Error,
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
    
    pub async fn get_status(&self) -> MonitorStatus {
        *self.status.lock().await
    }
    
    pub async fn set_status(&self, status: MonitorStatus) {
        *self.status.lock().await = status;
    }
    
    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }
    
    pub fn set_running(&self, running: bool) {
        self.is_running.store(running, Ordering::SeqCst);
    }
    
    /// Update the previous snapshot with current vessel list
    pub async fn update_snapshot(&self, vessels: Vec<String>) {
        let snapshot = ScheduleSnapshot {
            vessels,
            last_update: chrono::Utc::now().to_rfc3339(),
        };
        *self.previous_snapshot.lock().await = Some(snapshot);
    }
    
    /// Get the previous snapshot for comparison
    pub async fn get_snapshot(&self) -> Option<ScheduleSnapshot> {
        self.previous_snapshot.lock().await.clone()
    }
}

/// Scheduler for background monitoring
pub struct Scheduler {
    state: Arc<MonitorState>,
    interval_secs: u64,
}

impl Scheduler {
    pub fn new(state: Arc<MonitorState>, interval_secs: u64) -> Self {
        Self {
            state,
            interval_secs,
        }
    }
    
    /// Start the background monitoring loop
    pub async fn run(&self) {
        log::info!("Starting scheduler with {} second interval", self.interval_secs);
        
        self.state.set_running(true);
        self.state.set_status(MonitorStatus::Active).await;
        
        let mut ticker = interval(Duration::from_secs(self.interval_secs));
        
        loop {
            ticker.tick().await;
            
            if !self.state.is_running() {
                log::info!("Scheduler stopped");
                break;
            }
            
            // Check if paused
            let status = self.state.get_status().await;
            if status == MonitorStatus::Paused {
                continue;
            }
            
            log::info!("Scheduler tick - fetching schedules...");
            
            // TODO: Fetch and compare schedules
            // For now just log that we would fetch
        }
        
        self.state.set_running(false);
        self.state.set_status(MonitorStatus::Stopped).await;
    }
    
    /// Pause monitoring
    pub async fn pause(&self) {
        self.state.set_status(MonitorStatus::Paused).await;
        log::info!("Monitoring paused");
    }
    
    /// Resume monitoring
    pub async fn resume(&self) {
        self.state.set_status(MonitorStatus::Active).await;
        log::info!("Monitoring resumed");
    }
    
    /// Stop monitoring
    pub async fn stop(&self) {
        self.state.set_running(false);
        self.state.set_status(MonitorStatus::Stopped).await;
        log::info!("Monitoring stopped");
    }
}
