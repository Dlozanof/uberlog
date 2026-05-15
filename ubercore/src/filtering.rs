use ratatui::style::Style;

#[derive(Clone, PartialEq, Debug)]
pub enum LogFilterType {
    Exclusion,
    Inclusion,
    Highlighter,
}

#[derive(Clone, Debug)]
pub struct LogFilter {
    pub kind: LogFilterType,
    pub msg: String,
    pub style: Style,
}
