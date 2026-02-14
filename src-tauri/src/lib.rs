// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

// Project modules
pub mod commands;
pub mod scheduler;
pub mod scraper;
pub mod state;

use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

// Include Slint generated code
slint::include_modules!();

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let start = MenuItem::with_id(app, "start", "Start Monitoring", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Pause Monitoring", true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", "Stop Monitoring", true, None::<&str>)?;
    let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show, &start, &pause, &stop, &quit])?;

    let _tray = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("Unifeeder Schedule Monitor")
        .on_menu_event(|app, event| {
            match event.id.as_ref() {
                "start" => {
                    log::info!("Tray: Start monitoring");
                }
                "pause" => {
                    log::info!("Tray: Pause monitoring");
                }
                "stop" => {
                    log::info!("Tray: Stop monitoring");
                }
                "show" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize Slint (compile-time check)
    // Note: Full Slint+Tauri integration requires additional setup
    // For now, we verify the Slint code compiles
    
    // Create shared monitor state
    let monitor_state: Arc<scheduler::MonitorState> = Arc::new(scheduler::MonitorState::new());
    let monitor_state_clone = monitor_state.clone();
    
    // Create app state for persistence
    let app_state: Arc<state::AppState> = Arc::new(state::AppState::new());
    let app_state_clone = app_state.clone();
    
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(monitor_state)
        .manage(app_state)
        .setup(move |app| {
            // Setup system tray
            if let Err(e) = setup_tray(app) {
                log::error!("Failed to setup tray: {}", e);
            }
            
            // Register global shortcuts
            let app_handle_shortcut = app.handle().clone();
            
            // Ctrl+Shift+M: Minimize to tray
            let minimize_shortcut: Shortcut = "ctrl+shift+m".parse().unwrap();
            app.global_shortcut().on_shortcut(minimize_shortcut, move |_app, _shortcut, _event| {
                if let Some(window) = app_handle_shortcut.get_webview_window("main") {
                    let _ = window.hide();
                    log::info!("Window minimized to tray via keyboard shortcut");
                }
            }).ok();
            
            // Ctrl+,: Open settings (emit event to frontend)
            let settings_shortcut: Shortcut = "ctrl+,".parse().unwrap();
            let app_handle_settings = app.handle().clone();
            app.global_shortcut().on_shortcut(settings_shortcut, move |_app, _shortcut, _event| {
                if let Some(window) = app_handle_settings.get_webview_window("main") {
                    let _ = window.emit("open-settings", ());
                    log::info!("Settings shortcut triggered");
                }
            }).ok();
            
            log::info!("Global shortcuts registered: Ctrl+Shift+M (minimize), Ctrl+, (settings)");
            
            // Get app handle for async operations
            let app_handle_async = app.handle().clone();
            let app_state_inner = app_state_clone.clone();
            let app_handle_load = app_handle_async.clone();
            tauri::async_runtime::spawn(async move {
                match state::load_state(app_handle_load).await {
                    Ok(config) => {
                        let mut app_state = app_state_inner.config.lock().await;
                        *app_state = config;
                        log::info!("Loaded persisted state");
                    }
                    Err(e) => {
                        log::warn!("Could not load persisted state: {}", e);
                    }
                }
            });
            
            // Start background scheduler with app handle
            let monitor_state_inner = monitor_state_clone.clone();
            let app_handle_scheduler = app_handle_async.clone();
            tauri::async_runtime::spawn(async move {
                let scheduler = scheduler::Scheduler::with_app_handle(monitor_state_inner.clone(), 300, app_handle_scheduler);
                scheduler.run().await;
            });
            
            log::info!("Application started successfully with Slint integration");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::scrape::get_vessels,
            commands::scrape::get_vessel_schedules,
            commands::scheduler::get_monitor_status,
            commands::scheduler::start_monitoring,
            commands::scheduler::pause_monitoring,
            commands::scheduler::stop_monitoring,
            commands::state::get_config,
            commands::state::add_favorite,
            commands::state::remove_favorite,
            commands::state::get_favorites,
            commands::state::import_favorites,
            commands::state::set_monitoring_enabled,
            commands::state::is_monitoring_enabled,
            commands::state::set_quiet_hours,
            commands::state::get_quiet_hours,
            commands::state::set_view_mode,
            commands::state::get_view_mode,
            commands::state::set_last_updated,
            commands::state::get_last_updated,
            commands::state::save_config,
            commands::notifications::request_notification_permission,
            commands::notifications::get_notification_permission,
            commands::notifications::get_notification_status,
            commands::notifications::send_notification,
            commands::notifications::send_schedule_notification,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
