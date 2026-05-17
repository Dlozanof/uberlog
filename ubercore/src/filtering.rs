use ratatui::style::Style;

/// Represents a filter applied to incoming log lines.
#[derive(Clone, Debug)]
pub enum LogFilter {
    /// Hide lines that contain the given substring.
    Exclusion(String),
    /// Hide lines that do not contain the given substring.
    Inclusion(String),
    /// Render lines containing the given substring with the specified style.
    Highlighter(String, Style),
}
