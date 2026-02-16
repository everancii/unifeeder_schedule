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
use tokio::sync::Mutex;
use tokio::task::spawn;
use scraper::{UnifeederClient, parse_vessel_data, parse_schedule_data};
use database::Database;
use scheduler::{Scheduler, MonitorState};

/// Global application state shared with UI
pub struct AppState {
    pub client: UnifeederClient,
    pub database: Database,
    pub monitor_state: Arc<MonitorState>,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        let database = Database::new().map_err(|e| e.to_string())?;
        
        Ok(Self {
            client: UnifeederClient::new(),
            database,
            monitor_state: Arc::new(MonitorState::new()),
        })
    }
}

/// Main entry point for the application
pub fn run() {
    log::info!("Initializing Slint application");
    
    // Initialize application state
    let app_state = match AppState::new() {
        Ok(s) => Arc::new(Mutex::new(s)),
        Err(e) => {
            log::error!("Failed to initialize app state: {}", e);
            eprintln!("Failed to initialize app state: {}", e);
            std::process::exit(1);
        }
    };
    
    // Build the Slint app
    let app = App::new().expect("error while creating Slint application");
    
    // Set up callback: Load Vessels
    let state_for_vessels = app_state.clone();
    app.on_load_vessels(move || {
        let state = state_for_vessels.clone();
        
        let result = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let state = state.lock().await;
                
                // Establish session first
                if let Err(e) = state.client.establish_session().await {
                    log::error!("Session failed: {}", e);
                    return "ERROR:Session failed".to_string();
                }
                
                // Get vessels
                let raw_data = match state.client.get_vessels().await {
                    Ok(data) => data,
                    Err(e) => {
                        log::error!("Failed to get vessels: {}", e);
                        return format!("ERROR:{}", e);
                    }
                };
                
                // Parse vessels - return pipe-delimited format
                match parse_vessel_data(&raw_data) {
                    Ok(vessels) => {
                        log::info!("Loaded {} vessels", vessels.len());
                        // Format: "OK:count"
                        format!("OK:{}", vessels.len())
                    }
                    Err(e) => {
                        log::error!("Failed to parse vessels: {}", e);
                        format!("ERROR:{}", e)
                    }
                }
            })
        }).join().unwrap();
        
        slint::SharedString::from(result)
    });
    
    // Set up callback: Fetch Schedules
    let state_for_schedules = app_state.clone();
    app.on_fetch_schedules(move |vessel_key: slint::SharedString| {
        let state = state_for_schedules.clone();
        let key = vessel_key.to_string();
        
        let result = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let state = state.lock().await;
                
                let raw_data = match state.client.get_schedules(&key, 14, 35).await {
                    Ok(data) => data,
                    Err(e) => {
                        log::error!("Failed to get schedules: {}", e);
                        return "ERROR".to_string();
                    }
                };
                
                match parse_schedule_data(&raw_data) {
                    Ok(schedules) => {
                        log::info!("Loaded {} port calls", schedules.len());
                        format!("OK:{}", schedules.len())
                    }
                    Err(e) => {
                        log::error!("Failed to parse schedules: {}", e);
                        "ERROR".to_string()
                    }
                }
            })
        }).join().unwrap();
        
        slint::SharedString::from(result)
    });
    
    // Set up callback: Add to Favorites
    let state_for_favorites = app_state.clone();
    app.on_add_favorite(move |vessel_key: slint::SharedString, vessel_name: slint::SharedString| {
        let state = state_for_favorites.clone();
        let key = vessel_key.to_string();
        let name = vessel_name.to_string();
        
        let result = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let state = state.lock().await;
                match state.database.add_favorite(&key, &name) {
                    Ok(()) => {
                        log::info!("Added {} to favorites", name);
                        "OK".to_string()
                    }
                    Err(e) => {
                        log::error!("Failed to add favorite: {}", e);
                        "ERROR".to_string()
                    }
                }
            })
        }).join().unwrap();
        
        slint::SharedString::from(result)
    });
    
    // Set up callback: Get Favorites
    let state_for_get_favs = app_state.clone();
    app.on_get_favorites(move || {
        let state = state_for_get_favs.clone();
        
        let result = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let state = state.lock().await;
                match state.database.get_all_favorites() {
                    Ok(favorites) => {
                        log::info!("Retrieved {} favorites", favorites.len());
                        format!("OK:{}", favorites.len())
                    }
                    Err(e) => {
                        log::error!("Failed to get favorites: {}", e);
                        "ERROR".to_string()
                    }
                }
            })
        }).join().unwrap();
        
        slint::SharedString::from(result)
    });
    
    // Set up callback: Remove Favorite
    let state_for_remove_fav = app_state.clone();
    app.on_remove_favorite(move |vessel_key: slint::SharedString| {
        let state = state_for_remove_fav.clone();
        let key = vessel_key.to_string();
        
        let result = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let state = state.lock().await;
                match state.database.remove_favorite(&key) {
                    Ok(()) => {
                        log::info!("Removed {} from favorites", key);
                        "OK".to_string()
                    }
                    Err(e) => {
                        log::error!("Failed to remove favorite: {}", e);
                        "ERROR".to_string()
                    }
                }
            })
        }).join().unwrap();
        
        slint::SharedString::from(result)
    });
    
    // Set up callback: Start Monitoring
    let state_for_start = app_state.clone();
    app.on_start_monitoring(move |vessel_key: slint::SharedString| {
        let state = state_for_start.clone();
        let _key = vessel_key.to_string();
        spawn(async move {
            let state = state.lock().await;
            let scheduler = Scheduler::new(state.monitor_state.clone(), 300);
            scheduler.run().await;
        });
        slint::SharedString::default()
    });
    
    // Set up callback: Stop Monitoring
    let state_for_stop = app_state.clone();
    app.on_stop_monitoring(move || {
        let state = state_for_stop.clone();
        spawn(async move {
            let state = state.lock().await;
            state.monitor_state.set_running(false);
            log::info!("Monitoring stopped via UI");
        });
        slint::SharedString::default()
    });
    
    // Run the app
    let _ = app.run();
}
