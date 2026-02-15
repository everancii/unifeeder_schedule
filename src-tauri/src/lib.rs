// Unifeeder Schedule Monitor - Pure Slint Native Application
// No WebView - native rendering with Slint

// Project modules
pub mod scraper;
pub mod state;
pub mod scheduler;
pub mod database;
pub mod notifications;

// Include Slint generated code
slint::include_modules!();

use std::sync::Arc;

/// Main entry point for the application
pub fn run() {
    log::info!("Initializing Slint application");
    
    // Create shared application state
    let _app_state = Arc::new(state::AppState::new());
    let _monitor_state = Arc::new(scheduler::MonitorState::new());
    
    // Build and run the Slint app
    // Note: In pure Slint, the App is created in the .slint file
    // This will call the App::new() which is defined in the generated code
    App::new().expect("error while running Slint application");
}
