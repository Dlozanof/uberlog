use chrono::{DateTime, Local};
use ratatui::style::Style;
use std::sync::Arc;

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
    pub source_name: Arc<String>,
    /// Raw log line text.
    pub message: String,
    /// Ratatui style applied when rendering this message (e.g. highlight color).
    pub style: Style,
}

impl LogMessage {
    /// Create a new `LogMessage` with the current local time and a default style.
    pub fn new(source_name: &Arc<String>, message: impl Into<String>) -> Self {
        LogMessage {
            timestamp: Local::now(),
            source_name: source_name.clone(),
            message: message.into(),
            style: Style::default(),
        }
    }
}
