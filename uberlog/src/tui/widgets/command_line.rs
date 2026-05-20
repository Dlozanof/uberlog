use ratatui::{buffer::Buffer, layout::Rect, text::Line, widgets::Widget};

/// A single-line command input widget.
///
/// Displays the instruction currently being typed by the user.
pub(crate) struct CommandLine {
    /// Currently-being-parsed instruction.
    instruction: String,
}

impl CommandLine {
    /// Create a new empty `CommandLine`.
    pub(crate) fn new() -> Self {
        CommandLine {
            instruction: String::new(),
        }
    }

    /// Append a character to the current instruction.
    pub(crate) fn append_char(&mut self, c: char) {
        self.instruction.push(c);
    }

    /// Remove the last character from the current instruction.
    pub(crate) fn delete_char(&mut self) {
        if self.instruction.len() > 1 {
            self.instruction.pop();
        }
    }

    /// Take the current instruction out, leaving an empty string in its place.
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
