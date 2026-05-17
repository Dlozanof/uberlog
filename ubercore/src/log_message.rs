use chrono::{DateTime, Local};
use ratatui::style::Style;
use std::fmt;

/// A single log line received from a [`LogSource`](crate::log_source::LogSource).
///
/// Carries the raw message text alongside metadata used for display. The
/// `style` field is intentionally part of the data model to allow filters
/// to annotate messages with rendering hints before they reach the UI.
#[derive(Debug, Clone)]
pub struct LogMessage {
    /// Wall-clock time at which the message was received.
    pub timestamp: DateTime<Local>,
    /// ID of the source that produced this message.
    pub source_id: u32,
    /// Raw log line text.
    pub message: String,
    /// Ratatui style applied when rendering this message (e.g. highlight color).
    pub style: Style,
}

impl LogMessage {
    /// Create a new `LogMessage` with the current local time and a default style.
    pub fn new(id: u32, message: impl Into<String>) -> Self {
        LogMessage {
            timestamp: Local::now(),
            source_id: id,
            message: message.into(),
            style: Style::default(),
        }
    }
}

impl fmt::Display for LogMessage {
    /// Formats the message as `[<timestamp>] (src:<id>) <message>`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] (src:{}) {}", self.timestamp, self.source_id, self.message)
    }
}
