use ratatui::{buffer::Buffer, layout::Rect, style::{Style, Styled}, text::Line, widgets::{Block, Borders, Paragraph, Widget}};
use ubercore::filtering::LogFilter;

/// A top-bar widget that displays the active filter list.
///
/// The user can navigate the list and delete the selected filter.
pub(crate) struct TopBarFilter {
    /// The current list of active filters.
    filters: Vec<LogFilter>,
    /// The maximum valid selection index (i.e. `filters.len() - 1`).
    max_index: usize,
    /// Index of the currently selected filter.
    selected_filter: usize,
}

impl TopBarFilter {
    /// Create a new empty `TopBarFilter`.
    pub(crate) fn new() -> Self {
        TopBarFilter {
            filters: Vec::new(),
            max_index: 0,
            selected_filter: 0,
        }
    }

    /// Move the selection down by one entry.
    pub(crate) fn down(&mut self) {
        self.selected_filter = self.selected_filter.saturating_add(1).min(self.max_index);
    }

    /// Move the selection up by one entry.
    pub(crate) fn up(&mut self) {
        self.selected_filter = self.selected_filter.saturating_sub(1);
    }

    /// Replace the filter list and reset the selection to the first entry.
    pub(crate) fn set_filters(&mut self, filters: Vec<LogFilter>) {
        self.max_index = filters.len().saturating_sub(1);
        self.filters = filters;
        self.selected_filter = 0;
    }

    /// Return the index of the currently selected filter.
    pub(crate) fn get_selected_idx(&self) -> usize {
        self.selected_filter
    }

    /// Return the minimum height (in terminal rows) required to display the widget.
    ///
    /// Uses `max_index` (a cached `filters.len() - 1`) to avoid recomputing the
    /// vector length on every render. When the list is empty the height is 2
    /// (borders only).
    pub(crate) fn required_height(&self) -> usize {
        if self.filters.is_empty() {
            2 // borders only
        } else {
            self.max_index + 3 // max_index = len - 1, +2 for borders = len + 2
        }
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
                let (kind_str, substring, style) = match filter {
                    LogFilter::Exclusion(s) => ("Exclusion", s, Style::default()),
                    LogFilter::Inclusion(s) => ("Inclusion", s, Style::default()),
                    LogFilter::Highlighter(s, style) => ("Highlighter", s, *style),
                };

                let style = if self.selected_filter == i { style.bold() } else { style };

                Line::from(format!("{} <{}>", kind_str, substring)).set_style(style)
            })
            .collect();

        let content = Paragraph::new(lines)
            .block(block);

        content.render(area, buf);
    }
}
