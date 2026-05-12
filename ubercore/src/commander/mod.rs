use std::{sync::mpsc::{self, Receiver, RecvTimeoutError, Sender}, thread, time::Duration};
use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};

use crate::log_source::LogSource;

/// Commands that can be processed by Commander
pub enum Command {
    /// Stop working
    Die,

    /// Register new source
    RegisterSource(Box<dyn LogSource>),
}

/// Events emitted by commander
pub enum Event {
    /// Terminal tick.
    Tick,
    /// Key press.
    Key(KeyEvent),
    /// Mouse click/scroll.
    Mouse(MouseEvent),
    /// Terminal resize.
    Resize(u16, u16),
}

/// Context holder of the uberc-suite
pub struct Commander {
    /// Tick period
    tick_period: u64,

    /// Command receiver 
    cmd_rx: Receiver<Command>,

    /// Command sender
    ///
    /// Complex / threaded commands will be able to send commands as well
    cmd_tx: Sender<Command>,

    /// Event sender for the UI 
    evt_tx: Sender<Event>,

    /// Array of log sources currently active
    log_sources: Vec<Box<dyn LogSource>>,
}

impl Commander {

    fn process_die(&mut self) -> Result<bool, anyhow::Error> {
        Ok(false)
    }
    
    fn process_cmd(&mut self, cmd: Command) -> Result<bool, anyhow::Error> {
        match cmd {
            Command::Die => self.process_die(),
            Command::RegisterSource(log_source) => todo!(),
        }
    }

    /// Create an instance and move it to the spawned thread
    pub fn start(cmd_rx: Receiver<Command>, cmd_tx: Sender<Command>, evt_tx: Sender<Event>, tick_period: u64) {

        // Add default values to the Commander
        let mut ctx = Commander {
            tick_period,
            cmd_rx,
            cmd_tx,
            evt_tx,
            log_sources: Vec::new(),
        };

        // Spawn the thread
        thread::spawn(move || {
            //TODO: An idea would be that any Error would break the loop, and after the loop set an
            // ARC<bool> to false, used by other threads as well - including ui -.
            loop {
                // Tick
                ctx.evt_tx.send(Event::Tick).expect("Unable to tick");

                // Wait for command for half the period 
                match ctx.cmd_rx.recv_timeout(Duration::from_millis(ctx.tick_period / 2)) {
                    Ok(val) => {
                        // Process CMD and get the boolean OK result, so far any failure is catastrophic
                        match ctx.process_cmd(val) {
                            Ok(true) => {}
                            Ok(false) => break,
                            Err(e) => { eprintln!("Failure: {e}"); break; }
                        }
                    }
                    Err(e) => {
                        match e {
                            RecvTimeoutError::Timeout => (),
                            RecvTimeoutError::Disconnected => {
                                //TODO: Proper error handling
                                eprintln!("Failure: {e}");
                                break;
                            },
                        };
                    },
                };

                // Poll for the other half
                // TODO: Better error handling
                if event::poll(Duration::from_millis(ctx.tick_period/2)).expect("Failure to poll") {
                    match event::read().expect("unable to read event") {
                        CrosstermEvent::Key(e) => ctx.evt_tx.send(Event::Key(e)),
                        CrosstermEvent::Mouse(e) => ctx.evt_tx.send(Event::Mouse(e)),
                        CrosstermEvent::Resize(w, h) => ctx.evt_tx.send(Event::Resize(w, h)),
                        _ => unimplemented!(),
                    }
                    .expect("Failure to send event")
                }
            }
        });


    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn make_commander() -> Commander {
        let (_cmd_tx, cmd_rx) = mpsc::channel::<Command>();
        let (evt_tx, _evt_rx) = mpsc::channel::<Event>();
        Commander {
            tick_period: 100,
            cmd_channel: cmd_rx,
            evt_channel: evt_tx,
        }
    }

    #[test]
    fn process_die_returns_false() {
        let mut ctx = make_commander();
        assert_eq!(ctx.process_die().unwrap(), false);
    }

    #[test]
    fn process_set_tick_period_updates_period() {
        let mut ctx = make_commander();
        assert_eq!(ctx.process_set_tick_period(250).unwrap(), true);
        assert_eq!(ctx.tick_period, 250);
    }

    #[test]
    fn process_cmd_die_returns_false() {
        let mut ctx = make_commander();
        assert_eq!(ctx.process_cmd(Command::Die).unwrap(), false);
    }

    #[test]
    fn process_cmd_set_tick_period_dispatches() {
        let mut ctx = make_commander();
        assert_eq!(ctx.process_cmd(Command::SetTickPeriod(500)).unwrap(), true);
        assert_eq!(ctx.tick_period, 500);
    }
}
