use std::char;

use ratatui::{buffer::Buffer, layout::Rect, text::Line, widgets::Widget};


pub(crate) struct CommandLine {
    /// Currently-being-parsed instruction
    instruction: String,
}

impl CommandLine {
    pub(crate) fn new() -> Self {
        CommandLine {
            instruction: String::new(),
        }
    }

    pub(crate) fn append_char(&mut self, c: char) {
        self.instruction.push(c);
    }

    pub(crate) fn delete_char(&mut self) {
        self.instruction.pop();
    }

    pub(crate) fn take_instruction(&mut self) -> String {
        std::mem::take(&mut self.instruction)
    }
}

impl Widget for &CommandLine {

    fn render(self, area: Rect, buf: &mut Buffer) {
        let command_line = Line::from(self.instruction.as_str());
        command_line.render(area, buf);
    }

}
