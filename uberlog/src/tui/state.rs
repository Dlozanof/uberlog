use ubercore::commander::{Command, Event};
use std::sync::mpsc::{Receiver, RecvError, Sender};
use crate::tui::widgets::{command_line::CommandLine, log_list::LogList, top_bar_filter::TopBarFilter};

/// The active view being rendered in the TUI.
pub enum TuiView {
    /// Main log viewer.
    Main,
    /// Filter list view.
    Filters,
}

/// Input mode type
pub(crate) enum InputModeKind {
    /// Normal mode, not processing strings
    Normal,
    /// Inputting an instruction
    Instruction,
    /// Inputting some search string
    Search,
}

/// Application state shared between the event loop and the UI renderer.
pub struct State {
    /// Currently active view.
    pub view: TuiView,
    /// Receiver for events from the commander.
    pub event_receiver: Receiver<Event>,
    /// Sender of commands to the commander.
    pub command_sender: Sender<Command>,
    /// Whether the application is running. Set to `false` to exit the event loop.
    pub running: bool,
    /// TopBar filter widget.
    pub topbar_filter: TopBarFilter,
    /// Log message list widget.
    pub logs: LogList,
    /// Command line input widget.
    pub command_line: CommandLine,
    /// Whether the user is currently typing an instruction.
    pub input_mode: InputModeKind,
    /// Search term
    pub search_term: String,
}

impl State {
    /// Create a new `State` with the given event receiver and command sender.
    pub fn new(event_receiver: Receiver<Event>, command_sender: Sender<Command>) -> Self {
        State {
            view: TuiView::Main,
            event_receiver,
            command_sender,
            topbar_filter: TopBarFilter::new(),
            running: true,
            logs: LogList::new(),
            command_line: CommandLine::new(),
            input_mode: InputModeKind::Normal,
            search_term: String::new(),
        }
    }

    /// Block until the next [`Event`] is received from the commander.
    pub fn next(&mut self) -> Result<Event, RecvError> {
        self.event_receiver.recv()
    }
}
