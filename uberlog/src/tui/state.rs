use ubercore::commander::Event;
use std::sync::mpsc::{Receiver, RecvError};
use crate::tui::widgets::{command_line::CommandLine, log_list::LogList};

pub enum TuiView {
    Main,
}


pub struct State {
    /// Currently active view
    pub view: TuiView,

    /// Receiver for events
    pub event_receiver: Receiver<Event>,

    /// Is the app running
    pub running: bool,

    /// Log message list widget
    pub logs: LogList,

    /// Command line
    pub command_line: CommandLine,

}

impl State {
    pub fn new(event_receiver: Receiver<Event>) -> Self {

        let l = LogList::new();

        State {
            view: TuiView::Main,
            event_receiver,
            running: true,
            logs: l,
            command_line: CommandLine::new(),
        }
    }

    pub fn next(&mut self) -> Result<Event, RecvError> {
        self.event_receiver.recv()
    }
}
