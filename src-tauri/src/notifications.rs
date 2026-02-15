// Notifications module - Platform-native notifications
// Pure Slint version - no Tauri dependencies

use serde::{Deserialize, Serialize};

/// Notification status for UI display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationStatus {
    pub permission: String,
    pub can_send: bool,
}

/// Platform notification manager
pub struct NotificationManager {
    // Platform-specific handle would go here
    // For now, we'll use a simple approach
}

impl NotificationManager {
    pub fn new() -> Self {
        Self {}
    }

    /// Check if notifications are available
    pub fn get_status(&self) -> NotificationStatus {
        // On desktop platforms, we can always try to send notifications
        // Permission is handled at OS level
        NotificationStatus {
            permission: "available".to_string(),
            can_send: true,
        }
    }

    /// Send a notification (Windows implementation)
    #[cfg(target_os = "windows")]
    pub fn send(&self, title: &str, body: &str) -> Result<(), String> {
        use winrt_notification::{Sound, Toast};

        Toast::new(Toast::POWERSHELL_APP_ID)
            .title(title)
            .text1(body)
            .sound(Some(Sound::Default))
            .show()
            .map_err(|e| format!("Failed to show notification: {}", e))
    }

    /// Send a notification (Linux implementation)
    #[cfg(target_os = "linux")]
    pub fn send(&self, title: &str, body: &str) -> Result<(), String> {
        use notify_rust::Notification;

        Notification::new()
            .summary(title)
            .body(body)
            .show()
            .map_err(|e| format!("Failed to show notification: {}", e))
    }

    /// Send a notification (fallback for unsupported platforms)
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    pub fn send(&self, title: &str, body: &str) -> Result<(), String> {
        log::info!("Notification: {} - {}", title, body);
        Ok(())
    }

    /// Send a schedule change notification
    pub fn send_schedule_notification(
        &self,
        vessel_name: &str,
        change_type: &str,
    ) -> Result<(), String> {
        let title = "Schedule Update";
        let body = format!("{}: {}", vessel_name, change_type);
        self.send(title, &body)
    }
}
