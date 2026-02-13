// Scraping module - Web scraping logic and data models
// Contains data structures for vessel schedules from Unifeeder API

use serde::{Deserialize, Serialize};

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
