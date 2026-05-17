use ratatui::style::{Style, Styled}; // `Styled` must be in scope for `Line::set_style`
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Widget};
use ratatui::prelude::{Buffer, Rect};
use ubercore::log_message::LogMessage;
use chrono::Local;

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
}

impl LogList {
    /// Create a new `LogList` with sticky scrolling enabled.
    pub(crate) fn new() -> Self {
        LogList {
            logs: Vec::new(),
            offset: 0,
            height: 0,
            sticky: true,
        }
    }

    /// Append a new log message, advancing the offset if sticky mode is active.
    pub(crate) fn append(&mut self, log: LogMessage) {
        self.logs.push(log);
        if self.sticky {
            self.offset += 1;
        }
    }

    /// Replace the full log list with a new one and reset the scroll offset.
    pub(crate) fn refresh(&mut self, logs: Vec<LogMessage>) {
        self.logs = logs;
        self.offset = 0;
        self.sticky = false;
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
}

// Note it is mutable: https://docs.rs/ratatui/latest/ratatui/widgets/index.html#mutable-references-mut-widget
impl Widget for &mut LogList {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // map here nicely handles the case where the log list is empty
        let ts_dif_sec = self.logs.last()
            .map(|m| (Local::now() - m.timestamp).num_seconds())
            .unwrap_or(0);

        // Title of the block
        let log_block_title = Line::from(format!("Logs [seconds since last log received: {:4}]", ts_dif_sec));

        // Borders
        let log_block = Block::default()
            .title(log_block_title)
            .borders(Borders::ALL)
            .style(Style::default());

        // Clamp offset so it never exceeds the number of available logs
        self.height = area.height.saturating_sub(2) as usize;
        self.offset = self.offset.min(self.logs.len().saturating_sub(self.height));

        // Only render visible lines, respecting the scroll offset
        let start = self.offset;
        let end = (self.offset + self.height).min(self.logs.len());
        let lines: Vec<Line> = self.logs[start..end]
            .iter()
            .map(|s| Line::from(s.message.as_str()).set_style(s.style))
            .collect();
        let log_content = Paragraph::new(lines)
            .block(log_block);

        // Render
        log_content.render(area, buf);
    }
}
