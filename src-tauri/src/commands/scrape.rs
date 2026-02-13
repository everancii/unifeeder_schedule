// Tauri commands for manual scrape trigger
// Exposes scraper functionality to the frontend

use crate::scraper::{UnifeederClient, parse_vessel_data, parse_schedule_data, Vessel, PortCall};

/// Get the list of vessels from Unifeeder
/// Creates client, establishes session, fetches and parses vessels
#[tauri::command]
pub async fn get_vessels() -> Result<Vec<Vessel>, String> {
    log::info!("Executing get_vessels command");
    
    // Create client
    let client = UnifeederClient::new();
    
    // Establish session
    client.establish_session()
        .await
        .map_err(|e| {
            log::error!("Failed to establish session: {}", e);
            format!("Failed to establish session: {}", e)
        })?;
    
    // Get vessels raw data
    let raw_data = client.get_vessels()
        .await
        .map_err(|e| {
            log::error!("Failed to get vessels: {}", e);
            format!("Failed to get vessels: {}", e)
        })?;
    
    // Parse into structured data
    let vessels = parse_vessel_data(&raw_data)
        .map_err(|e| {
            log::error!("Failed to parse vessel data: {}", e);
            format!("Failed to parse vessel data: {}", e)
        })?;
    
    log::info!("Successfully fetched {} vessels", vessels.len());
    Ok(vessels)
}

/// Get schedules for a specific vessel
/// 
/// # Arguments
/// * `vessel_key` - The vessel identifier (e.g., "AKACIA")
/// * `days_from` - Number of days from today to start (can be 0 for today)
/// * `days_to` - Number of days from today to end (e.g., 7 for next week)
#[tauri::command]
pub async fn get_vessel_schedules(
    vessel_key: String, 
    days_from: i32, 
    days_to: i32
) -> Result<Vec<PortCall>, String> {
    log::info!("Executing get_vessel_schedules for vessel: {}", vessel_key);
    
    // Create client
    let client = UnifeederClient::new();
    
    // Establish session
    client.establish_session()
        .await
        .map_err(|e| {
            log::error!("Failed to establish session: {}", e);
            format!("Failed to establish session: {}", e)
        })?;
    
    // Get schedules raw data
    let raw_data = client.get_schedules(&vessel_key, days_from, days_to)
        .await
        .map_err(|e| {
            log::error!("Failed to get schedules for vessel {}: {}", vessel_key, e);
            format!("Failed to get schedules: {}", e)
        })?;
    
    // Parse into structured data
    let port_calls = parse_schedule_data(&raw_data)
        .map_err(|e| {
            log::error!("Failed to parse schedule data: {}", e);
            format!("Failed to parse schedule data: {}", e)
        })?;
    
    log::info!("Successfully fetched {} port calls for vessel {}", port_calls.len(), vessel_key);
    Ok(port_calls)
}
