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

/// Main entry point for the application
pub fn run() {
    log::info!("Initializing Slint application");
    
    // Build and run the Slint app
    // The UI is defined in app.slint
    // Callbacks are set up in the generated code
    App::new().expect("error while running Slint application");
}
