use ubercore::commander::{Command, Event};
use std::sync::mpsc::{Receiver, RecvError, Sender};
use crate::tui::widgets::{command_line::CommandLine, log_list::LogList, top_bar_filter::TopBarFilter};

pub enum TuiView {
    Main,
    Filters,
}


pub struct State {
    /// Currently active view
    pub view: TuiView,

    /// Receiver for events
    pub event_receiver: Receiver<Event>,

    /// Sender of commands
    pub command_sender: Sender<Command>,

    /// Is the app running
    pub running: bool,

    /// TopBar - Filters
    pub topbar_filter: TopBarFilter,

    /// Log message list widget
    pub logs: LogList,

    /// Command line
    pub command_line: CommandLine,

    /// Input mode, determines if user is writing an instruction
    pub input_mode: bool,

}

impl State {
    pub fn new(event_receiver: Receiver<Event>, command_sender: Sender<Command>) -> Self {

        let l = LogList::new();

        State {
            view: TuiView::Main,
            event_receiver,
            command_sender,
            topbar_filter: TopBarFilter::new(),
            running: true,
            logs: l,
            command_line: CommandLine::new(),
            input_mode: false,
        }
    }

    pub fn next(&mut self) -> Result<Event, RecvError> {
        self.event_receiver.recv()
    }
}
