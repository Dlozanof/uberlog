use ubercore::commander::Event;
use std::sync::mpsc::{Receiver, RecvError};
use crate::tui::{Tui, widgets::log_list::LogList};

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

}

impl State {
    pub fn new(event_receiver: Receiver<Event>) -> Self {

        let mut l = LogList::new();
        l.append(String::from("Test log"));

        State {
            view: TuiView::Main,
            event_receiver,
            running: true,
            logs: l,
        }
    }

    pub fn next(&mut self) -> Result<Event, RecvError> {
        self.event_receiver.recv()
    }
}
