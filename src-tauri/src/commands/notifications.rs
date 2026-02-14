// Tauri commands for notifications

use tauri_plugin_notification::NotificationExt;

/// Request notification permission and return status
#[tauri::command]
pub async fn request_notification_permission(
    app: tauri::AppHandle,
) -> Result<String, String> {
    // Check current permission status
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
                    // Request permission
                    match app.notification().request_permission() {
                        Ok(new_state) => {
                            match new_state {
                                tauri_plugin_notification::PermissionState::Granted => {
                                    Ok("granted".to_string())
                                }
                                tauri_plugin_notification::PermissionState::Denied => {
                                    Ok("denied".to_string())
                                }
                                _ => Ok("prompt".to_string()),
                            }
                        }
                        Err(e) => Err(format!("Failed to request permission: {}", e)),
                    }
                }
                _ => Ok("unknown".to_string()),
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
                    Ok("prompt_rationale".to_string())
                }
                _ => Ok("unknown".to_string()),
            }
        }
        Err(e) => Err(format!("Failed to get permission: {}", e)),
    }
}

/// Send a notification with title and body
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
    
    // Send notification
    app.notification()
        .builder()
        .title(&title)
        .body(&body)
        .show()
        .map_err(|e| format!("Failed to send notification: {}", e))
}
