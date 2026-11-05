use ratatui::style::{Color, Modifier};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Widget};
use ratatui::prelude::{Buffer, Rect};
use tracing::info;
use ubercore::log_message::LogMessage;
use chrono::Local;
use ansi_to_tui::IntoText;
use ratatui::style::Styled;

/// Contains all the visible logs.
#[derive(Default)]
pub(crate) struct LogList {
    /// Log messages.
    logs: Vec<LogMessage>,
    /// Number of lines scrolled from the top.
    offset: usize,
    /// Current height, used for page up/down.
    height: usize,
    /// When `true`, the view automatically scrolls down as new logs arrive.
    sticky: bool,
    /// Search related. highlight current found substring
    search_index: Option<usize>,
    /// Show the source id
    show_name: bool,
    /// Show the timestamp
    show_timestamp: bool,
}

impl LogList {
    /// Create a new `LogList` with sticky scrolling enabled.
    pub(crate) fn new() -> Self {
        LogList {
            logs: Vec::new(),
            offset: 0,
            height: 0,
            sticky: true,
            search_index: None,
            show_name: false,
            show_timestamp: false,
        }
    }
    
    /// Clear the logs
    pub(crate) fn clear(&mut self) {
        self.logs.clear();
    }
    
    /// Define whether to show the timestamp
    pub(crate) fn next_timestamp_view(&mut self) {
        match self.show_timestamp {
            true => self.show_timestamp = false,
            false => self.show_timestamp = true,
        }
    }

    /// Define whether to show the log source
    pub(crate) fn next_log_source_view(&mut self) {
        match self.show_name {
            true => self.show_name = false,
            false => self.show_name = true,
        }
    }

    /// Append a new log message, advancing the offset if sticky mode is active.
    pub(crate) fn append(&mut self, log: LogMessage) {
        self.logs.push(log);
        if self.sticky {
            self.offset = self.logs.len().saturating_sub(self.height);
        }
    }

    /// Replace the full log list with a new one.
    pub(crate) fn refresh(&mut self, logs: Vec<LogMessage>) {
        self.logs = logs;
    }

    /// Scroll up by one page.
    pub(crate) fn scroll_page_up(&mut self) {
        self.offset = self.offset.saturating_sub(self.height);
        self.sticky = false;
    }

    /// Scroll down by one page.
    pub(crate) fn scroll_page_down(&mut self) {
        self.offset = (self.offset + self.height)
            .min(self.logs.len().saturating_sub(self.height));
        self.sticky = false;
    }

    /// Scroll up by one line.
    pub(crate) fn scroll_line_up(&mut self) {
        self.offset = self.offset.saturating_sub(1);
        self.sticky = false;
    }

    /// Scroll down by one line.
    pub(crate) fn scroll_line_down(&mut self) {
        self.offset = (self.offset + 1)
            .min(self.logs.len().saturating_sub(self.height));
        self.sticky = false;
    }

    /// Scroll to the bottom and re-enable sticky mode.
    pub(crate) fn scroll_to_bottom(&mut self) {
        self.offset = self.logs.len().saturating_sub(self.height);
        self.sticky = true;
    }

    /// Scroll to the top.
    pub(crate) fn scroll_to_top(&mut self) {
        self.offset = 0;
        self.sticky = false;
    }

    /// Search for the search term
    ///
    /// Search behavior:
    ///   - Highlight next line that matches `term`
    ///   - Starting from the first line in the screen, search for the next one
    ///     - If it is in the window, do nothing
    ///     - If not, jump (change offset) so that it is in the middle of the screen
    pub(crate) fn search_next(&mut self, term: &str) {
        if term.is_empty() {
            return;
        }
        info!("Searching for {term}");

        // Start one past the current match (or current offset) to advance forward
        let start = match self.search_index {
            Some(idx) if idx >= self.offset && idx < self.offset + self.height => idx + 1,
            _ => self.offset,
        };

        // Find the first match from start onward, wrapping around if needed
        self.search_index = self.logs[start..]
            .iter()
            .enumerate()
            .find(|(_, log)| log.message.contains(term))
            .map(|(i, _)| i + start);

        if let Some(search_index) = self.search_index {
            // If found and outside the current window, center it on screen
            if search_index >= self.offset + self.height || search_index < self.offset {
                self.offset = search_index.saturating_sub(self.height / 2);
            }
        }
    }

    pub(crate) fn search_prev(&mut self, term: &str) {
        if term.is_empty() {
            return;
        }
        info!("Searching for {term}");

        // Start one before the current match (or current offset) to go backward
        let start = match self.search_index {
            Some(idx) if idx >= self.offset && idx < self.offset + self.height => idx,
            _ => self.offset,
        };

        // Find the last match before start
        self.search_index = self.logs[..start]
            .iter()
            .enumerate()
            .rfind(|(_, log)| log.message.contains(term))
            .map(|(i, _)| i);

        if let Some(search_index) = self.search_index {
            // If found and outside the current window, center it on screen
            if search_index >= self.offset + self.height || search_index < self.offset {
                self.offset = search_index.saturating_sub(self.height / 2);
            }
        }
    }

}

// Note it is mutable: https://docs.rs/ratatui/latest/ratatui/widgets/index.html#mutable-references-mut-widget
impl Widget for &mut LogList {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // map here nicely handles the case where the log list is empty
        let ts_dif_sec = self.logs.last()
            .map(|m| (Local::now() - m.timestamp).num_seconds())
            .unwrap_or(0);

        // Title of the block
        let log_block_title = Line::from(format!("Logs [seconds since last log received: {}]", ts_dif_sec));

        // Borders
        let log_block = Block::default()
            .title(log_block_title)
            .borders(Borders::ALL);

        // Clamp offset so it never exceeds the number of available logs
        self.height = area.height.saturating_sub(2) as usize;
        self.offset = self.offset.min(self.logs.len().saturating_sub(self.height));

        // Only render visible lines, respecting the scroll offset
        let start = self.offset;
        let end = (self.offset + self.height).min(self.logs.len());
        let lines: Vec<Line> = self.logs[start..end]
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let message_string = {
                    let mut parts: Vec<String> = Vec::new();
                    if self.show_timestamp {
                        parts.push(s.timestamp.format("%H:%M:%S%.f").to_string());
                    }
                    if self.show_name {
                        parts.push(s.source_name.to_string());
                    }
                    parts.push(s.message.to_string());
                    parts.join(" | ")
                };

                // Calculate the correct style to apply
                let log_style = match self.search_index {
                    Some(idx) => match self.offset + i == idx {
                        true => {
                                let mut swapped_style = s.style;
                                let fg = s.style.fg;
                                let bg = s.style.bg;
                                swapped_style.fg = bg.or(Some(Color::Black));
                                swapped_style.bg = fg.or(Some(Color::White));
                                swapped_style
                            }
                        false => s.style
                    },
                    None => {
                        s.style
                    },
                };

                // So far into_text returns OK by implementation
                let mut line = message_string.into_text().unwrap().lines[0].clone();

                // Remove all modifiers so the DIM can be applied, and overwrite colors if highlith
                // filter applies to the line
                for internal_span in &mut line.spans {
                    internal_span.style = internal_span.style.remove_modifier(ratatui::style::Modifier::all());
                    internal_span.style = internal_span.style.patch(log_style);
                }

                line
            })
            .collect();
        let log_content = Paragraph::new(lines)
            .block(log_block);

        // Render
        log_content.render(area, buf);
    }
}
