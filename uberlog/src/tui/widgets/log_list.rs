use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{widgets::Widget};
use ratatui::prelude::{Buffer, Rect};



/// Contains all the visible logs
#[derive(Default)]
pub(crate) struct LogList {
    logs_visible: Vec<String>,
}

impl LogList {
    pub(crate) fn new() -> Self {
        LogList {
            logs_visible: Vec::new(),
        }
    }

    pub(crate) fn append(&mut self, log: String) {
        self.logs_visible.push(log);
    }
}

impl Widget for &LogList {
    fn render(self, area: Rect, buf: &mut Buffer) {

        let ts_dif_sec = 3;

        let log_block_title = Line::from(format!("Logs [seconds since last log received: {:4}]", ts_dif_sec));
        let log_block = Block::default()
            .title(log_block_title)
            .borders(Borders::ALL)
            .style(Style::default());

        let lines: Vec<Line> = self.logs_visible.iter()
            .map(|s| Line::from(s.as_str()))
            .collect();
        let log_content = Paragraph::new(lines)
            .block(log_block);

        // Render
        log_content.render(area, buf);
    }
}
