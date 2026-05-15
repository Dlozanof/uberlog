use ratatui::style::{Style, Styled};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Widget};
use ratatui::prelude::{Buffer, Rect};
use ubercore::log_message::LogMessage;
use chrono::Local;

/// Contains all the visible logs
#[derive(Default)]
pub(crate) struct LogList {
    /// Log messages
    logs: Vec<LogMessage>,
    /// Number of lines scrolled up from the top.
    offset: usize,
}

impl LogList {
    pub(crate) fn new() -> Self {
        LogList {
            logs: Vec::new(),
            offset: 0,
        }
    }

    pub(crate) fn append(&mut self, log: LogMessage) {
        self.logs.push(log);
    }

    pub(crate) fn scroll_up(&mut self, amount: usize) {
        self.offset = self.offset.saturating_sub(amount);
    }

    pub(crate) fn scroll_down(&mut self, amount: usize) {
        self.offset += amount;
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
        let h = area.height.saturating_sub(2) as usize;
        self.offset = self.offset.min(self.logs.len().saturating_sub(h));

        // Only render visible lines, respecting the scroll offset
        let start = self.offset;
        let end = (self.offset + h).min(self.logs.len());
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
