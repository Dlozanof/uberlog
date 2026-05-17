use chrono::{DateTime, Local};
use ratatui::style::Style;
use std::fmt;

#[derive(Debug, Clone)]
pub struct LogMessage {
    pub timestamp: DateTime<Local>,
    pub source_id: u32,
    pub message: String,
    pub style: Style,
}

impl LogMessage {
    pub fn new(id: u32, message: impl Into<String>) -> Self {
        LogMessage {
            timestamp: Local::now(),
            source_id: id,
            message: message.into(),
            style: Style::default(),
        }
    }

    pub fn second_count(&self) -> u32 {
        self.timestamp.timestamp_subsec_millis() / 1000
    }
}

impl fmt::Display for LogMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] (src:{}) {}", self.timestamp, self.source_id, self.message)
    }
}
