use ratatui::{buffer::Buffer, layout::Rect, style::{Style, Styled}, text::Line, widgets::{Block, Borders, Paragraph, Widget}};
use ubercore::filtering::{LogFilter, LogFilterType};



pub(crate) struct TopBarFilter {
    filters: Vec<LogFilter>,
    max_index: usize,
    selected_filter: usize,
}

impl TopBarFilter {
    pub(crate) fn new() -> Self {
        TopBarFilter {
            filters: Vec::new(),
            max_index: 0,
            selected_filter: 0,
        }
    }

    pub(crate) fn down(&mut self) {
        self.selected_filter = self.selected_filter.saturating_add(1).min(self.max_index);
    }

    pub(crate) fn up(&mut self) {
        self.selected_filter = self.selected_filter.saturating_sub(1);
    }

    pub(crate) fn set_filters(&mut self, filters: Vec<LogFilter>) {
        self.max_index = filters.len().saturating_sub(1);
        self.filters = filters;
        self.selected_filter = 0;
    }

    pub(crate) fn get_selected_idx(&self) -> usize {
        self.selected_filter
    }

    pub(crate) fn required_height(&self) -> usize {
        self.max_index + 3
    }
}

impl Widget for &TopBarFilter {
    fn render(self, area: Rect, buf: &mut Buffer) {

        let title = Line::from("Filters");

        let block = Block::default()
            .title(title)
            .borders(Borders::ALL)
            .style(Style::default());

        let lines: Vec<Line> = self.filters
            .iter()
            .enumerate()
            .map(|(i, filter)| {
                let kind_str = match filter.kind {
                    LogFilterType::Exclusion => "Exclusion",
                    LogFilterType::Inclusion => "Inclusion",
                    LogFilterType::Highlighter => "Highlighter",
                };
                
                let style = match self.selected_filter == i {
                    true => filter.style.bold(),
                    false => filter.style,
                };

                Line::from(format!("{} <{}>", kind_str, filter.substring)).set_style(style)
            })
            .collect();

        let content = Paragraph::new(lines)
            .block(block);

        content.render(area, buf);
    }
}
