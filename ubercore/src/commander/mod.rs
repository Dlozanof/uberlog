use std::{fmt::Display, io::Bytes, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, RecvTimeoutError, Sender}}, thread, time::Duration};
use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};
use tracing::{info, span::Id};

use crate::log_source::{self, LogSource};

/// Commands that can be processed by Commander
pub enum Command {
    /// Stop working
    Die,

    /// Register new source
    RegisterSource(Box<dyn LogSource>),

    /// Show a message in the UI
    SendMessage(String),

    /// Append bytes to a log source (id, bytes) and process again
    ProcessLogSource(u32, Vec<u8>),
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Command::Die => write!(f, "Die"),
            Command::RegisterSource(_) => write!(f, "RegisterSource"),
            Command::SendMessage(msg) => write!(f, "Send message - {}", msg),
            Command::ProcessLogSource(id, _) => write!(f, "ProcessLogSource for source {id}"),
        }
    }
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

    /// Log source counter, used as ID for newly registered Log Sources
    log_source_counter: u32,

    /// Termination signal for "child" threads
    terminate: Arc<AtomicBool>,
}

impl Commander {

    /// Stop further execution 
    fn process_die(&mut self) -> Result<bool, anyhow::Error> {
        Ok(false)
    }
    
    /// Register a new source
    fn process_register_source(&mut self, mut source: Box<dyn LogSource>) -> Result<bool, anyhow::Error> {
        // Set the ID
        source.set_id(self.log_source_counter);
        self.log_source_counter += 1;

        // Initialize it
        source.start(self.terminate.clone(), self.cmd_tx.clone())?;
        self.log_sources.push(source);

        Ok(true)
    }

    fn process_send_msg(&self, msg: String) -> Result<bool, anyhow::Error> {
        info!(msg);
        Ok(true)
    }

    fn process_append_bytes(&self, id: u32, bytes: Vec<u8>) -> Result<bool, anyhow::Error> {
        info!("Processing bytes for source {id}: {:?}", bytes);
        Ok(true)
    }
    
    
    fn process_cmd(&mut self, cmd: Command) -> Result<bool, anyhow::Error> {
        match cmd {
            Command::Die => self.process_die(),
            Command::RegisterSource(log_source) => self.process_register_source(log_source),
            Command::SendMessage(msg) => self.process_send_msg(msg),
            Command::ProcessLogSource(id, bytes) => self.process_append_bytes(id, bytes),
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
            log_source_counter: 0,
            terminate: Arc::new(AtomicBool::new(false)),
        };

        // Spawn the thread
        thread::spawn(move || {
            loop {
                // Tick
                ctx.evt_tx.send(Event::Tick).expect("Unable to tick");

                // Wait for command for half the period 
                match ctx.cmd_rx.recv_timeout(Duration::from_millis(ctx.tick_period / 2)) {
                    Ok(val) => {
                        // Process CMD and get the boolean OK result, so far any failure is catastrophic
                        tracing::info!("Received command {}", val);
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

            // Let the other threads finish as well
            info!("Terminating the main loop");
            ctx.terminate.store(true, Ordering::Relaxed);
        });


    }
}
