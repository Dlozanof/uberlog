use std::{collections::HashMap, fmt::Display, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, Sender}}, thread, time::Duration};
use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};
use tracing::{error, info};

use crate::{filtering::{LogFilter, LogFilterType}, log_message::LogMessage, log_source::LogSource};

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

    /// Terminal event (key, mouse, resize, tick) forwarded from the event polling thread
    TerminalEvent(Event),

    /// Add a new filter
    AddFilter(LogFilter),
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Command::Die => write!(f, "Die"),
            Command::RegisterSource(_) => write!(f, "RegisterSource"),
            Command::SendMessage(msg) => write!(f, "Send message - {}", msg),
            Command::ProcessLogSource(id, _) => write!(f, "ProcessLogSource for source {id}"),
            Command::TerminalEvent(_) => write!(f, "TerminalEvent"),
            Command::AddFilter(_) => write!(f, "AddFilter"),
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
    /// New log message
    AppendLog(LogMessage),
}

/// Context holder of the uberc-suite
pub struct Commander {
    /// Command receiver 
    cmd_rx: Receiver<Command>,

    /// Command sender
    ///
    /// Complex / threaded commands will be able to send commands as well
    cmd_tx: Sender<Command>,

    /// Event sender for the UI 
    evt_tx: Sender<Event>,

    /// Array of log sources currently active
    log_sources: HashMap<u32, Box<dyn LogSource>>,

    /// Log source counter, used as ID for newly registered Log Sources
    log_source_counter: u32,

    /// Termination signal for "child" threads
    terminate: Arc<AtomicBool>,

    /// List of log messages
    log_messages: Vec<String>,

    /// List of filters
    filters: Vec<LogFilter>,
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

        // Initialize it
        source.start(self.terminate.clone(), self.cmd_tx.clone())?;
        self.log_sources.insert(self.log_source_counter, source);

        self.log_source_counter += 1;

        Ok(true)
    }

    fn process_send_msg(&self, msg: String) -> Result<bool, anyhow::Error> {
        info!(msg);
        Ok(true)
    }

    fn process_append_bytes(&mut self, id: u32, bytes: Vec<u8>) -> Result<bool, anyhow::Error> {
        info!("Processing bytes for source {id}: {:?}", bytes);

        // Validate the key and get an ergonomic reference
        if !self.log_sources.contains_key(&id) {
            error!("Source with key {id} does not exist!");
            return Ok(true); //TODO: Better error handling
        }
        let source = self.log_sources.get_mut(&id).expect("Impossible");

        // Store the data
        source.append_bytes(bytes);

        // Process it
        for log in source.take_logs() {
            // 1 - _Always_ store it
            self.log_messages.push(log.clone());
            // 2 - Create the message and potentially store it
            let log_msg = LogMessage::new(id, log.clone());
            if let Some(filtered_msg) = self.apply_filters(log_msg) {
                self.evt_tx.send(Event::AppendLog(filtered_msg))?;
            }
        }

        Ok(true)
    }

    fn process_terminal_event(&self, evt: Event) -> Result<bool, anyhow::Error> {
        let _ = self.evt_tx.send(evt);
        Ok(true)
    }
    
    fn process_add_filter(&mut self, f: LogFilter) -> Result<bool, anyhow::Error> {
        self.filters.push(f);
        Ok(true)
    }

    
    fn process_cmd(&mut self, cmd: Command) -> Result<bool, anyhow::Error> {
        match cmd {
            Command::Die => self.process_die(),
            Command::RegisterSource(log_source) => self.process_register_source(log_source),
            Command::SendMessage(msg) => self.process_send_msg(msg),
            Command::ProcessLogSource(id, bytes) => self.process_append_bytes(id, bytes),
            Command::TerminalEvent(evt) => self.process_terminal_event(evt),
            Command::AddFilter(log_filter) => self.process_add_filter(log_filter), 
        }
    }

    /// Create an instance and move it to the spawned thread
    pub fn start(cmd_rx: Receiver<Command>, cmd_tx: Sender<Command>, evt_tx: Sender<Event>, tick_period: u64) {

        // Add default values to the Commander
        let mut ctx = Commander {
            cmd_rx,
            cmd_tx: cmd_tx.clone(),
            evt_tx,
            log_sources: HashMap::new(),
            log_source_counter: 0,
            terminate: Arc::new(AtomicBool::new(false)),
            log_messages: Vec::new(),
            filters: Vec::new(),
        };

        // Spawn the terminal event polling thread — sends events and ticks into the command channel
        let terminate_signal = ctx.terminate.clone();
        let event_cmd_tx = cmd_tx.clone();
        let tick_period_ms = tick_period;
        thread::spawn(move || {
            while !terminate_signal.load(Ordering::Relaxed) {
                if event::poll(Duration::from_millis(tick_period_ms)).expect("Failure to poll") {
                    let cmd = match event::read().expect("unable to read event") {
                        CrosstermEvent::Key(e) => Command::TerminalEvent(Event::Key(e)),
                        CrosstermEvent::Mouse(e) => Command::TerminalEvent(Event::Mouse(e)),
                        CrosstermEvent::Resize(w, h) => Command::TerminalEvent(Event::Resize(w, h)),
                        _ => unimplemented!(),
                    };
                    let _ = event_cmd_tx.send(cmd);
                } else {
                    // poll timed out — emit a tick
                    let _ = event_cmd_tx.send(Command::TerminalEvent(Event::Tick));
                }
            }
        });

        // Spawn the commander thread
        thread::spawn(move || {
            while !ctx.terminate.load(Ordering::Relaxed) {
                match ctx.cmd_rx.recv() {
                    Ok(cmd) => {
                        match cmd {
                            Command::TerminalEvent(_) => (),
                            _ => info!("Received command {}", cmd),
                        };
                        match ctx.process_cmd(cmd) {
                            Ok(true) => {}
                            Ok(false) => break,
                            Err(e) => { eprintln!("Failure: {e}"); break; }
                        }
                    }
                    Err(_) => {
                        // All senders dropped — shut down
                        eprintln!("Command channel disconnected");
                        break;
                    }
                }
            }

            // Signal all child threads to stop
            info!("Terminating the main loop");
            ctx.terminate.store(true, Ordering::Relaxed);
        });
    }

    /// Apply filters to a newly received log message
    ///
    /// If more than one style applies, keep the latest one
    fn apply_filters(&self, mut msg: LogMessage) -> Option<LogMessage> {
        for f in &self.filters {
            match f.kind {
                LogFilterType::Highlighter => {
                    if msg.message.contains(&f.msg) {
                        info!("MARKER: appyling style");
                        msg.style = f.style;
                    }
                }
                LogFilterType::Exclusion => {
                    // Log message contains to-be-excluded substring
                    if msg.message.contains(&f.msg) {
                        return None;
                    }
                },
                LogFilterType::Inclusion => {
                    // Log message not contains to-be-excluded substring
                    if !msg.message.contains(&f.msg) {
                        return None;
                    }
                },
            }
        }
        Some(msg)
    }

}
