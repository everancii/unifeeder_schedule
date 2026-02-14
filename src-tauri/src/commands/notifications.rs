// Tauri commands for notifications

use tauri_plugin_notification::NotificationExt;

/// Notification status for UI display
#[derive(serde::Serialize)]
pub struct NotificationStatus {
    pub permission: String,
    pub can_send: bool,
}

/// Get current notification permission and capability status
#[tauri::command]
pub async fn get_notification_status(app: tauri::AppHandle) -> Result<NotificationStatus, String> {
    // Check permission state
    let permission = match app.notification().permission_state() {
        Ok(state) => match state {
            tauri_plugin_notification::PermissionState::Granted => "granted",
            tauri_plugin_notification::PermissionState::Denied => "denied",
            tauri_plugin_notification::PermissionState::Prompt => "prompt",
            tauri_plugin_notification::PermissionState::PromptWithRationale => "prompt_rationale",
            _ => "unknown",
        },
        Err(_) => "error",
    };

    let can_send = permission == "granted";

    Ok(NotificationStatus {
        permission: permission.to_string(),
        can_send,
    })
}

/// Request notification permission and return status
#[tauri::command]
pub async fn request_notification_permission(
    app: tauri::AppHandle,
) -> Result<NotificationStatus, String> {
    // Check current permission status
    match app.notification().permission_state() {
        Ok(state) => {
            let _current_permission = match state {
                tauri_plugin_notification::PermissionState::Granted => "granted",
                tauri_plugin_notification::PermissionState::Denied => "denied",
                tauri_plugin_notification::PermissionState::Prompt => "prompt",
                tauri_plugin_notification::PermissionState::PromptWithRationale => "prompt_rationale",
                _ => "unknown",
            };

            // If already granted, return current status
            if state == tauri_plugin_notification::PermissionState::Granted {
                return Ok(NotificationStatus {
                    permission: "granted".to_string(),
                    can_send: true,
                });
            }

            // If denied, don't prompt again (would fail)
            if state == tauri_plugin_notification::PermissionState::Denied {
                return Ok(NotificationStatus {
                    permission: "denied".to_string(),
                    can_send: false,
                });
            }

            // Request permission
            match app.notification().request_permission() {
                Ok(new_state) => {
                    let new_permission = match new_state {
                        tauri_plugin_notification::PermissionState::Granted => "granted",
                        tauri_plugin_notification::PermissionState::Denied => "denied",
                        _ => "prompt",
                    };
                    Ok(NotificationStatus {
                        permission: new_permission.to_string(),
                        can_send: new_permission == "granted",
                    })
                }
                Err(e) => Err(format!("Failed to request permission: {}", e)),
            }
        }
        Err(e) => Err(format!("Failed to check permission: {}", e)),
    }
}

/// Get current notification permission status
#[tauri::command]
pub async fn get_notification_permission(app: tauri::AppHandle) -> Result<String, String> {
    match app.notification().permission_state() {
        Ok(state) => {
            match state {
                tauri_plugin_notification::PermissionState::Granted => {
                    Ok("granted".to_string())
                }
                tauri_plugin_notification::PermissionState::Denied => {
                    Ok("denied".to_string())
                }
                tauri_plugin_notification::PermissionState::Prompt => {
                    Ok("prompt".to_string())
                }
                tauri_plugin_notification::PermissionState::PromptWithRationale => {
                    Ok("prompt_with_rationale".to_string())
                }
                _ => Ok("unknown".to_string()),
            }
        }
        Err(e) => Err(format!("Failed to get permission: {}", e)),
    }
}

/// Send a notification with title and body
/// Returns error if permission not granted (for UI fallback)
#[tauri::command]
pub async fn send_notification(
    app: tauri::AppHandle,
    title: String,
    body: String,
) -> Result<(), String> {
    // Check permission first
    let permission = app.notification().permission_state()
        .map_err(|e| format!("Failed to check permission: {}", e))?;
    
    if permission != tauri_plugin_notification::PermissionState::Granted {
        return Err("Notification permission not granted".to_string());
    }
    
    // Send notification with click action to show window
    app.notification()
        .builder()
        .title(&title)
        .body(&body)
        .show()
        .map_err(|e| format!("Failed to send notification: {}", e))
}

/// Send notification with click action that shows the app
/// This is used for schedule change notifications
#[tauri::command]
pub async fn send_schedule_notification(
    app: tauri::AppHandle,
    title: String,
    body: String,
) -> Result<(), String> {
    // Check permission first
    let permission = app.notification().permission_state()
        .map_err(|e| format!("Failed to check permission: {}", e))?;
    
    if permission != tauri_plugin_notification::PermissionState::Granted {
        // Return error for in-app fallback
        return Err("Notification permission not granted".to_string());
    }
    
    // Send notification - user clicking will show the app via tray setup
    app.notification()
        .builder()
        .title(&title)
        .body(&body)
        .show()
        .map_err(|e| format!("Failed to send notification: {}", e))
    
    // Note: The tray icon click handler already handles showing the window
    // When user clicks notification on most platforms, it will focus the app
}
