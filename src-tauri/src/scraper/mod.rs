// Scraping module - Web scraping logic and data models
// Contains data structures for vessel schedules from Unifeeder API

use http::header;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use thiserror::Error;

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
    pub async fn establish_session(&self) -> Result<(), ScraperError> {
        let main_url = format!("{}/Softship.Schedule/default.aspx", self.base_url);
        
        let headers = self.build_headers();
        
        let response = self.client
            .get(&main_url)
            .headers(headers)
            .send()
            .await?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(ScraperError::SessionFailed { 
                status: response.status().as_u16() 
            })
        }
    }

    /// Get list of vessels from Unifeeder API
    /// Returns raw JSON string from the API
    pub async fn get_vessels(&self) -> Result<String, ScraperError> {
        let url = format!(
            "{}/Softship.Schedule/WebServices/GetVoyagesList.asmx/GetVesselsByVesselCompletionList",
            self.base_url
        );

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

        let response = self.client
            .post(&url)
            .headers(headers)
            .json(&payload)
            .send()
            .await?;

        if response.status().is_success() {
            let json: serde_json::Value = response.json().await?;
            // Return the 'd' field which contains the actual data
            Ok(json.get("d").unwrap_or(&json).to_string())
        } else {
            Err(ScraperError::SessionFailed { 
                status: response.status().as_u16() 
            })
        }
    }

    /// Get schedules for a specific vessel
    /// 
    /// # Arguments
    /// * `vessel_key` - The vessel identifier
    /// * `days_from` - Number of days from today to start (can be negative for past)
    /// * `days_to` - Number of days from today to end
    /// 
    /// Returns raw JSON string from the API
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

        let response = self.client
            .post(&url)
            .headers(headers)
            .json(&payload)
            .send()
            .await?;

        if response.status().is_success() {
            let json: serde_json::Value = response.json().await?;
            // Return the 'd' field which contains the actual data
            Ok(json.get("d").unwrap_or(&json).to_string())
        } else {
            Err(ScraperError::SessionFailed { 
                status: response.status().as_u16() 
            })
        }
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
