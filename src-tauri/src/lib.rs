// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

// Project modules
pub mod commands;
pub mod scheduler;
pub mod scraper;
pub mod state;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(|_app| {
            // CORRECT: Use Tauri's async runtime for async work
            // Do NOT use #[tokio::main] - it conflicts with Tauri's runtime
            tauri::async_runtime::spawn(async {
                // Example: async background task would go here
                // This demonstrates the correct pattern for async operations
                log::info!("Application started successfully");
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::scrape::get_vessels,
            commands::scrape::get_vessel_schedules,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
