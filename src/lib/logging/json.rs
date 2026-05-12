use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Serialize, Deserialize, Debug)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: String,
    pub event: String,
    pub data: serde_json::Value,
}

pub fn log_json(event: &str, data: serde_json::Value) {
    let entry = LogEntry {
        timestamp: Utc::now(),
        level: "INFO".to_string(),
        event: event.to_string(),
        data,
    };
    if let Ok(json) = serde_json::to_string(&entry) {
        println!("{}", json);
    }
}
