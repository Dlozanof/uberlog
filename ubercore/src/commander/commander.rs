use std::{sync::mpsc::{Receiver, Sender}, thread, time::Duration};


/// Commands that can be processed by Commander
pub enum Command {
    // In ms 
    SetTickPeriod(u64),

    /// Stop working
    Die,
}

/// Events emitted by commander
pub enum Event {
    Tick,
}

/// Context holder of the uberc-suite
pub struct Commander {
    /// Commander will emit a `Tick` event on this period
    tick_period: u64,

    /// Commands channel
    cmd_channel: Receiver<Command>,

    /// Event channel
    evt_channel: Sender<Event>,
}

impl Commander {

    fn process_die(&mut self) -> Result<bool, anyhow::Error> {
        Ok(false)
    }
    
    fn process_set_tick_period(&mut self, tick: u64) -> Result<bool, anyhow::Error> {
        self.tick_period = tick;
        Ok(true)
    }

    fn process_cmd(&mut self, cmd: Command) -> Result<bool, anyhow::Error> {
        match cmd {
            Command::Die => self.process_die(),
            Command::SetTickPeriod(tick) => self.process_set_tick_period(tick),
        }
    }

    /// Create an instance and move it to the spawned thread
    pub fn start(rx: Receiver<Command>, tx: Sender<Event>) {

        // Add default values to the Commander
        let mut ctx = Commander {
            tick_period:  100,
            cmd_channel: rx,
            evt_channel: tx,
        };

        // Spawn the thread
        thread::spawn(move || {
            loop {
                // Always send a tick
                let _ = ctx.evt_channel.send(Event::Tick);

                // Wait up to `tick_period`
                if let Ok(val) = ctx.cmd_channel.recv_timeout(Duration::from_millis(ctx.tick_period)) {
                    // Process CMD and get the boolean OK result, so far any failure is catastrophic
                    match ctx.process_cmd(val) {
                        Ok(true) => {}
                        Ok(false) => break,
                        Err(e) => { eprintln!("Failure: {e}"); break; }
                    }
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
