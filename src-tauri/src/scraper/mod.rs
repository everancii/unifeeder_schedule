// Scraping module - Web scraping logic and data models
// Contains data structures for vessel schedules from Unifeeder API

use http::header;
use log;
use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Perform an HTTP request with retry logic
/// - Up to 3 attempts
/// - Exponential backoff: 1s, 2s, 4s delays
/// - Returns None on all failures (matching Python behavior)
#[allow(dead_code)]
pub async fn with_retry<F, T, E, Fut>(mut operation: F) -> Option<T>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, E>>,
    E: std::fmt::Debug,
{
    let delays = [1u64, 2, 4]; // seconds
    
    for attempt in 0..3 {
        match operation().await {
            Ok(result) => return Some(result),
            Err(e) => {
                log::warn!("Request attempt {} failed: {:?}", attempt + 1, e);
                if attempt < 2 {
                    tokio::time::sleep(tokio::time::Duration::from_secs(delays[attempt])).await;
                }
            }
        }
    }
    None
}

/// Error type for scraper operations
#[derive(Debug, Error)]
pub enum ScraperError {
    #[error("HTTP request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),
    #[error("Session establishment failed: {status}")]
    SessionFailed { status: u16 },
    #[error("Parse error: {0}")]
    ParseError(String),
}

/// Unifeeder HTTP client with cookie session management
/// Wraps reqwest::Client for connection pooling and cookie persistence
pub struct UnifeederClient {
    client: Client,
    base_url: String,
}

impl UnifeederClient {
    /// Create a new UnifeederClient with default configuration
    pub fn new() -> Self {
        let client = Client::builder()
            .cookie_store(true)  // Enable cookie jar for session management
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: "https://schedule.unifeeder.com".to_string(),
        }
    }

    /// Establish session by visiting the main page to get ASP.NET session cookie
    /// Includes retry logic with exponential backoff
    pub async fn establish_session(&self) -> Result<(), ScraperError> {
        let main_url = format!("{}/Softship.Schedule/default.aspx", self.base_url);
        let delays = [1u64, 2, 4];
        
        for attempt in 0..3 {
            let headers = self.build_headers();
            
            let result = self.client
                .get(&main_url)
                .headers(headers)
                .send()
                .await;

            match result {
                Ok(response) => {
                    if response.status().is_success() {
                        log::info!("Session established successfully");
                        return Ok(());
                    } else {
                        let status = response.status().as_u16();
                        log::warn!("Session attempt {} failed with status {}", attempt + 1, status);
                        if attempt < 2 {
                            tokio::time::sleep(tokio::time::Duration::from_secs(delays[attempt])).await;
                        }
                    }
                }
                Err(e) => {
                    log::warn!("Session attempt {} failed: {:?}", attempt + 1, e);
                    if attempt < 2 {
                        tokio::time::sleep(tokio::time::Duration::from_secs(delays[attempt])).await;
                    }
                }
            }
        }
        
        Err(ScraperError::SessionFailed { status: 0 })
    }

    /// Get list of vessels from Unifeeder API
    /// Returns raw JSON string from the API
    /// Includes retry logic with exponential backoff
    pub async fn get_vessels(&self) -> Result<String, ScraperError> {
        let url = format!(
            "{}/Softship.Schedule/WebServices/GetVoyagesList.asmx/GetVesselsByVesselCompletionList",
            self.base_url
        );

        let delays = [1u64, 2, 4];
        
        for attempt in 0..3 {
            let headers = self.build_headers();

            let payload = serde_json::json!({
                "company": "D2D",
                "currentDate": "2025-02-09T13:23:08.000000",
                "daysFrom": 14,
                "daysTo": 35,
                "prefixText": "*",
                "count": 100,
                "hideCode": true,
                "service": "",
                "cssClass": "ac-tab-T220-C200"
            });

            let result = self.client
                .post(&url)
                .headers(headers)
                .json(&payload)
                .send()
                .await;

            match result {
                Ok(response) => {
                    if response.status().is_success() {
                        let json: serde_json::Value = response.json().await?;
                        // Return the 'd' field which contains the actual data
                        log::info!("Successfully fetched vessels list");
                        return Ok(json.get("d").unwrap_or(&json).to_string());
                    } else {
                        let status = response.status().as_u16();
                        log::warn!("Get vessels attempt {} failed with status {}", attempt + 1, status);
                        if attempt < 2 {
                            tokio::time::sleep(tokio::time::Duration::from_secs(delays[attempt])).await;
                        }
                    }
                }
                Err(e) => {
                    log::warn!("Get vessels attempt {} failed: {:?}", attempt + 1, e);
                    if attempt < 2 {
                        tokio::time::sleep(tokio::time::Duration::from_secs(delays[attempt])).await;
                    }
                }
            }
        }
        
        Err(ScraperError::SessionFailed { status: 0 })
    }

    /// Get schedules for a specific vessel
    /// 
    /// # Arguments
    /// * `vessel_key` - The vessel identifier
    /// * `days_from` - Number of days from today to start (can be negative for past)
    /// * `days_to` - Number of days from today to end
    /// 
    /// Returns raw JSON string from the API
    /// Includes retry logic with exponential backoff
    pub async fn get_schedules(
        &self, 
        vessel_key: &str, 
        days_from: i32, 
        days_to: i32
    ) -> Result<String, ScraperError> {
        let url = format!(
            "{}/Softship.Schedule/WebServices/VoyageInfoService.asmx/GetVoyagesByVesselAndDepartureDateSpan",
            self.base_url
        );

        let delays = [1u64, 2, 4];
        
        for attempt in 0..3 {
            let headers = self.build_headers();

            let payload = serde_json::json!({
                "vesselCode": vessel_key,
                "departureDate": "02/09/2025",
                "daysFrom": days_from.to_string(),
                "daysTo": days_to.to_string(),
                "onlyActiveVoyages": "true",
                "dateFormat": "dd-MMM-yyyy",
                "includeTerminals": "true",
                "useEtBandEtd": "true",
                "service": ""
            });

            let result = self.client
                .post(&url)
                .headers(headers)
                .json(&payload)
                .send()
                .await;

            match result {
                Ok(response) => {
                    if response.status().is_success() {
                        let json: serde_json::Value = response.json().await?;
                        // Return the 'd' field which contains the actual data
                        log::info!("Successfully fetched schedules for vessel {}", vessel_key);
                        return Ok(json.get("d").unwrap_or(&json).to_string());
                    } else {
                        let status = response.status().as_u16();
                        log::warn!("Get schedules attempt {} failed with status {}", attempt + 1, status);
                        if attempt < 2 {
                            tokio::time::sleep(tokio::time::Duration::from_secs(delays[attempt])).await;
                        }
                    }
                }
                Err(e) => {
                    log::warn!("Get schedules attempt {} failed: {:?}", attempt + 1, e);
                    if attempt < 2 {
                        tokio::time::sleep(tokio::time::Duration::from_secs(delays[attempt])).await;
                    }
                }
            }
        }
        
        Err(ScraperError::SessionFailed { status: 0 })
    }

    /// Build default headers matching the Python bot
    fn build_headers(&self) -> header::HeaderMap {
        let mut headers = header::HeaderMap::new();

        // User-Agent matching the Python bot
        headers.insert(
            header::USER_AGENT,
            header::HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        );

        // Accept header
        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json, text/javascript, */*; q=0.01")
        );

        // Content-Type
        headers.insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/json; charset=UTF-8")
        );

        // Origin
        headers.insert(
            header::ORIGIN,
            header::HeaderValue::from_static("https://schedule.unifeeder.com")
        );

        // Referer
        headers.insert(
            header::REFERER,
            header::HeaderValue::from_static("https://schedule.unifeeder.com/Softship.Schedule/default.aspx")
        );

        // X-Requested-With
        headers.insert(
            header::HeaderName::from_static("x-requested-with"),
            header::HeaderValue::from_static("XMLHttpRequest")
        );

        headers
    }
}

/// Vessel information from the API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vessel {
    pub key: String,
    pub name: String,
    pub display_name: String,
}

/// Terminal within a port call
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Terminal {
    pub code: String,
    pub name: String,
    pub arrival: String,
    pub departure: String,
}

/// Port call (arrival/departure at a port)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortCall {
    pub port_code: String,
    pub port_name: String,
    pub port_call_id: String,
    pub arrival: String,
    pub departure: String,
    #[serde(rename = "type")]
    pub call_type: String,
    pub terminals: Vec<Terminal>,
}

/// Complete vessel schedule response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VesselSchedule {
    pub vessel: Vessel,
    pub port_calls: Vec<PortCall>,
}

/// Parse raw vessel data from API response into Vec<Vessel>
/// 
/// Input: raw JSON string from API response (or a JSON value containing the 'd' field)
/// The function extracts vessel entries using regex patterns from the Python bot
pub fn parse_vessel_data(raw_data: &str) -> Result<Vec<Vessel>, ScraperError> {
    // Try to parse as JSON and extract the 'd' field
    let json_str = if let Ok(value) = serde_json::from_str::<serde_json::Value>(raw_data) {
        // If it's a JSON object with 'd' field, extract it
        if let Some(d) = value.get("d") {
            d.to_string()
        } else {
            raw_data.to_string()
        }
    } else {
        raw_data.to_string()
    };
    
    // Clean up the malformed JSON string
    let json_str = json_str
        .replace("\\r\\n", "")
        .replace("\r\n", "");
    
    // Vessel entry pattern from Python bot
    let vessel_pattern = Regex::new(r#"\{\"Key\"\s*:\s*\"([^\"]+)\",\s*\"Value\"\s*:\s*\[(\"[^\"]+\",\s*\"[^\"]+\")\]\}"#)
        .map_err(|e| ScraperError::ParseError(format!("Invalid vessel regex: {}", e)))?;
    
    let mut vessels = Vec::new();
    
    for entry in vessel_pattern.captures_iter(&json_str) {
        let key_match = entry.get(1);
        let values_match = entry.get(2);
        
        if let (Some(key), Some(values)) = (key_match, values_match) {
            let key = key.as_str().to_string();
            
            // Extract values from the array [name, display_name]
            let values_str = values.as_str();
            let value_pattern = Regex::new(r#"\"([^\"]+)\""#)
                .map_err(|e| ScraperError::ParseError(format!("Invalid value regex: {}", e)))?;
            
            let values: Vec<&str> = value_pattern
                .captures_iter(values_str)
                .filter_map(|cap| cap.get(1).map(|m| m.as_str()))
                .collect();
            
            if values.is_empty() {
                log::warn!("Vessel entry missing values: key={}", key);
                continue;
            }
            
            let name = values[0].to_string();
            let display_name = values.get(1).unwrap_or(&values[0]).to_string();
            
            vessels.push(Vessel {
                key,
                name,
                display_name,
            });
        }
    }
    
    if vessels.is_empty() {
        log::warn!("No vessels found in response data");
    }
    
    log::info!("Parsed {} vessels from response", vessels.len());
    Ok(vessels)
}

/// Parse raw schedule data from API response into Vec<PortCall>
/// 
/// Input: raw JSON string from API response
/// Extracts port calls and their terminals using regex patterns from the Python bot
pub fn parse_schedule_data(raw_data: &str) -> Result<Vec<PortCall>, ScraperError> {
    // Try to parse as JSON and extract the 'd' field
    let data_str = if let Ok(value) = serde_json::from_str::<serde_json::Value>(raw_data) {
        if let Some(d) = value.get("d") {
            d.to_string()
        } else {
            raw_data.to_string()
        }
    } else {
        raw_data.to_string()
    };
    
    // Clean up the data first
    let data_str = data_str.replace("\\r\\n", "").replace("\r\n", "");
    
    // Port call pattern from Python bot
    let port_pattern = Regex::new(
        r#"\{\"PortCode\"\s*:\s*\"([^\"]+)\",\s*\"PortName\"\s*:\s*\"([^\"]+)\",\s*\"PortCallId\"\s*:\s*\"?(\d+)\"?,\s*\"ArrivalDate\"\s*:\s*\"([^\"]+)\",\s*\"ArrivalTime\"\s*:\s*\"([^\"]+)\",\s*\"SailingDate\"\s*:\s*\"([^\"]+)\",\s*\"SailingTime\"\s*:\s*\"([^\"]+)\".*?\"TypeDescription\"\s*:\s*\"([^\"]*)\",\s*\"Terminals\"\s*:\s*\[(.*?)\]"#
    ).map_err(|e| ScraperError::ParseError(format!("Invalid port call regex: {}", e)))?;
    
    let terminal_pattern = Regex::new(
        r#"\{\"Code\"\s*:\s*\"([^\"]+)\",\s*\"Name\"\s*:\s*\"([^\"]+)\",\s*\"ArrivalDate\"\s*:\s*\"([^\"]+)\",\s*\"ArrivalTime\"\s*:\s*\"([^\"]+)\",\s*\"DepartureDate\"\s*:\s*\"([^\"]+)\",\s*\"DepartureTime\"\s*:\s*\"([^\"]+)\""#
    ).map_err(|e| ScraperError::ParseError(format!("Invalid terminal regex: {}", e)))?;
    
    let mut port_calls = Vec::new();
    
    for match_result in port_pattern.captures_iter(&data_str) {
        let port_code = match_result.get(1).map(|m| m.as_str()).unwrap_or("");
        let port_name = match_result.get(2).map(|m| m.as_str()).unwrap_or("");
        let port_call_id = match_result.get(3).map(|m| m.as_str()).unwrap_or("");
        let arrival_date = match_result.get(4).map(|m| m.as_str()).unwrap_or("");
        let arrival_time = match_result.get(5).map(|m| m.as_str()).unwrap_or("");
        let sailing_date = match_result.get(6).map(|m| m.as_str()).unwrap_or("");
        let sailing_time = match_result.get(7).map(|m| m.as_str()).unwrap_or("");
        let type_desc = match_result.get(8).map(|m| m.as_str()).unwrap_or("");
        let terminals_str = match_result.get(9).map(|m| m.as_str()).unwrap_or("");
        
        // Skip if any required fields are missing
        if port_code.is_empty() || port_name.is_empty() || arrival_date.is_empty() 
            || arrival_time.is_empty() || sailing_date.is_empty() || sailing_time.is_empty() 
            || arrival_date == "null" || sailing_date == "null" {
            log::warn!(
                "Skipping port call with missing required fields: port_code={}, port_name={}, arrival_date={}, sailing_date={}",
                port_code, port_name, arrival_date, sailing_date
            );
            continue;
        }
        
        // Parse terminals
        let mut terminals = Vec::new();
        
        for terminal_match in terminal_pattern.captures_iter(terminals_str) {
            let code = terminal_match.get(1).map(|m| m.as_str()).unwrap_or("");
            let name = terminal_match.get(2).map(|m| m.as_str()).unwrap_or("");
            let t_arrival_date = terminal_match.get(3).map(|m| m.as_str()).unwrap_or("");
            let t_arrival_time = terminal_match.get(4).map(|m| m.as_str()).unwrap_or("");
            let t_departure_date = terminal_match.get(5).map(|m| m.as_str()).unwrap_or("");
            let t_departure_time = terminal_match.get(6).map(|m| m.as_str()).unwrap_or("");
            
            // Only add terminal if it has required fields
            if !code.is_empty() && !name.is_empty() {
                terminals.push(Terminal {
                    code: code.to_string(),
                    name: name.to_string(),
                    arrival: format!("{} {}", t_arrival_date, t_arrival_time),
                    departure: format!("{} {}", t_departure_date, t_departure_time),
                });
            }
        }
        
        let port_call = PortCall {
            port_code: port_code.to_string(),
            port_name: port_name.to_string(),
            port_call_id: port_call_id.to_string(),
            arrival: format!("{} {}", arrival_date, arrival_time),
            departure: format!("{} {}", sailing_date, sailing_time),
            call_type: type_desc.to_string(),
            terminals,
        };
        
        port_calls.push(port_call);
    }
    
    if port_calls.is_empty() {
        log::warn!("No port calls found in schedule data");
    } else {
        log::info!("Parsed {} port calls from schedule data", port_calls.len());
    }
    
    Ok(port_calls)
}
