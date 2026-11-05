use std::{collections::HashMap, fmt::Display, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{Receiver, SendError, Sender}}, thread, time::Duration};

use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};
use tracing::{debug, error, info};

use crate::{filtering::LogFilter, instruction_parser::{InstructionCallback, InstructionParser, ParserError}, log_message::LogMessage, log_sink::LogSink, log_source::LogSource};


/// Commands that can be processed by Commander
pub enum Command {
    /// Stop working
    Die,

    /// Register new source
    RegisterSource(Box<dyn LogSource>),

    /// Register new sink
    RegisterSink(Box<dyn LogSink>),

    /// Show a message in the UI
    SendMessage(String),

    /// Append bytes to a log source (id, bytes) and process again
    ProcessLogSource(u32, Vec<u8>),

    /// Terminal event (key, mouse, resize, tick) forwarded from the event polling thread
    TerminalEvent(Event),

    /// Add a new filter
    AddFilter(LogFilter),

    /// Remove a filter by index
    RemoveFilter(usize),

    /// Received an instruction
    ProcessInstruction(String),
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Command::Die => write!(f, "Die"),
            Command::RegisterSource(_) => write!(f, "RegisterSource"),
            Command::RegisterSink(_) => write!(f, "RegisterSink"),
            Command::SendMessage(msg) => write!(f, "Send message - {}", msg),
            Command::ProcessLogSource(id, _) => write!(f, "ProcessLogSource for source {id}"),
            Command::TerminalEvent(_) => write!(f, "TerminalEvent"),
            Command::AddFilter(_) => write!(f, "AddFilter"),
            Command::ProcessInstruction(_) => write!(f, "ProcessInstruction"),
            Command::RemoveFilter(_) => write!(f, "RemoveFilter"),
        }
    }
}

/// Events emitted by commander
#[derive(Debug)]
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
    /// Refresh the displayed filter list
    RefreshFilters(Vec<LogFilter>),
    /// Refresh the full displayed log list
    RefreshLogs(Vec<LogMessage>),
    /// Notification the UI should print to the user
    Notification(String),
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
    
    /// Array of log sinks currently active
    log_sinks: Vec<Box<dyn LogSink>>,

    /// Termination signal for "child" threads
    terminate: Arc<AtomicBool>,

    /// List of log messages
    log_messages: Vec<LogMessage>,

    /// List of filters
    filters: Vec<LogFilter>,

    /// Instruction parser
    instruction_parser: InstructionParser,
}

#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    #[error("Channel send error")]
    SendError,
    #[error("Filter out of bounds: {0}")]
    FilterOutOfBounds(usize),
}

impl<T> From<SendError<T>> for ProcessError {
    fn from(_: SendError<T>) -> Self {
        ProcessError::SendError
    }
}

type ProcessResult = Result<(), ProcessError>;


impl Commander {
    /// Create a new `Commander`.
    ///
    /// * `cmd_rx` / `cmd_tx` — the two ends of the command channel. The caller
    ///   should retain a clone of `cmd_tx` to send commands after construction.
    /// * `evt_tx` — channel used to push [`Event`]s to the UI.
    /// * `aliases` — alias map forwarded to the [`InstructionParser`].
    pub fn new(cmd_rx: Receiver<Command>, cmd_tx: Sender<Command>, evt_tx: Sender<Event>, aliases: HashMap<String, String>) -> Self {
        Commander {
            cmd_rx,
            cmd_tx,
            evt_tx,
            log_sources: HashMap::new(),
            log_source_counter: 0,
            log_sinks: Vec::new(),
            terminate: Arc::new(AtomicBool::new(false)),
            log_messages: Vec::new(),
            filters: Vec::new(),
            instruction_parser: InstructionParser::new(aliases),
        }
    }

    /// Register a batch of instructions with the internal [`InstructionParser`].
    ///
    /// # Errors
    /// Returns [`ParserError::InstructionRegistered`] if any instruction name
    /// has already been registered.
    pub fn register_instructions(&mut self, instructions: Vec<(impl Into<String>, InstructionCallback)>) -> Result<(), ParserError> {
        for (opcode, cb) in instructions { 
            self.instruction_parser.register_instruction(opcode, cb)?;
        }
        Ok(())
    }

    /// Consume the instance into the thread 
    pub fn start(mut self) {
        // Spawn the terminal event polling thread — sends events and ticks into the command channel
        let terminate_signal = self.terminate.clone();
        let event_cmd_tx = self.cmd_tx.clone();
        let tick_period_ms = 20;
        thread::spawn(move || {
            while !terminate_signal.load(Ordering::Relaxed) {
                if event::poll(Duration::from_millis(tick_period_ms)).expect("Failure to poll") {
                    let cmd = match event::read().expect("unable to read event") {
                        CrosstermEvent::Key(e) => Command::TerminalEvent(Event::Key(e)),
                        CrosstermEvent::Mouse(e) => Command::TerminalEvent(Event::Mouse(e)),
                        CrosstermEvent::Resize(w, h) => Command::TerminalEvent(Event::Resize(w, h)),
                        _ => continue,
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
            while !self.terminate.load(Ordering::Relaxed) {
                match self.cmd_rx.recv() {
                    Ok(cmd) => {
                        match cmd {
                            Command::TerminalEvent(_) => (),
                            _ => debug!("Received command {}", cmd),
                        };
                        match self.process_cmd(cmd) {
                            Ok(_) => {}
                            Err(e) => {
                                // Best effort attempt to notify the user
                                let _ = self.evt_tx.send(Event::Notification(e.to_string()));
                                error!("Failure: {e}");
                                break;
                            }
                        }
                    }
                    Err(_) => {
                        // All senders dropped — shut down
                        error!("Command channel disconnected");
                        break;
                    }
                }
            }

            // Signal all child threads to stop
            info!("Terminating the main loop");
            self.terminate.store(true, Ordering::Relaxed);
        });
    }

    fn process_cmd(&mut self, cmd: Command) -> ProcessResult {
        match cmd {
            Command::Die => self.process_die(),
            Command::RegisterSource(log_source) => self.process_register_source(log_source),
            Command::RegisterSink(log_sink) => self.process_register_sink(log_sink),
            Command::SendMessage(msg) => self.process_send_msg(msg),
            Command::ProcessLogSource(id, bytes) => self.process_append_bytes(id, bytes),
            Command::TerminalEvent(evt) => self.process_terminal_event(evt),
            Command::AddFilter(log_filter) => self.process_add_filter(log_filter),
            Command::ProcessInstruction(s) => self.process_instruction(s),
            Command::RemoveFilter(idx) => self.process_remove_filter(idx),
        }
    }

    /// Apply filters to a newly received log message
    ///
    /// If more than one style applies, keep the latest one
    fn apply_filters(&self, mut msg: LogMessage) -> Option<LogMessage> {
        for f in &self.filters {
            match f {
                LogFilter::Highlighter(substring, style) => {
                    if msg.message.contains(substring.as_str()) {
                        msg.style = *style;
                    }
                }
                LogFilter::Exclusion(substring) => {
                    // Log message contains to-be-excluded substring
                    if msg.message.contains(substring.as_str()) {
                        return None;
                    }
                },
                LogFilter::Inclusion(substring) => {
                    // Log message does not contain to-be-included substring
                    if !msg.message.contains(substring.as_str()) {
                        return None;
                    }
                },
            }
        }
        Some(msg)
    }

    /// Stop further execution 
    fn process_die(&mut self) -> ProcessResult {
        self.terminate.store(true, Ordering::Relaxed);
        Ok(())
    }
    
    /// Register a new source
    fn process_register_source(&mut self, mut source: Box<dyn LogSource>) -> ProcessResult {
        // Set the ID
        source.set_id(self.log_source_counter);

        // Initialize it
        match source.start(self.terminate.clone(), self.cmd_tx.clone()) {
            Ok(_) => (),
            Err(e) => {
                error!("Failed to start log source {}: {e}", self.log_source_counter);
                // Best effort attempt to notify the user
                let _ = self.evt_tx.send(Event::Notification(format!("Failed to register source: {}",e.to_string())));
                return Ok(());
            }
        }
        self.log_sources.insert(self.log_source_counter, source);

        self.log_source_counter += 1;

        Ok(())
    }

    /// Register a new sink
    fn process_register_sink(&mut self, mut sink: Box<dyn LogSink>) -> ProcessResult {
        info!("Registering sink");
        match sink.start(self.terminate.clone(), self.cmd_tx.clone()) {
            Ok(_) => (),
            Err(e) => {
                error!("Failed to start log sink: {e}");
                // Best effort attempt to notify the user
                let _ = self.evt_tx.send(Event::Notification(format!("Failed to register sink: {}",e.to_string())));
                return Ok(());
            }
        }
        self.log_sinks.push(sink);

        Ok(())
    }

    fn process_send_msg(&self, msg: String) -> ProcessResult {
        info!(msg);
        Ok(())
    }

    fn process_append_bytes(&mut self, id: u32, bytes: Vec<u8>) -> ProcessResult {
        debug!("Processing bytes for source {id}: {:?}", bytes);

        // Validate the key and get an ergonomic reference
        let Some(source) = self.log_sources.get_mut(&id) else {
            error!("Source with key {id} does not exist!");
            // Best effort attempt to notify the user
            let _ = self.evt_tx.send(Event::Notification(format!("Failed to get source with id {id}")));
            return Ok(());
        };

        // Store the data
        source.append_bytes(bytes);

        // Process it
        let name = source.get_name();
        for log in source.take_logs() {
            // Store raw LogMessage
            let log_msg = LogMessage::new(&name, log);
            // Send it to all sinks
            for sink in &self.log_sinks {
                if let Err(e) = sink.write_message(log_msg.message.as_str()) {
                    // TODO: Better error hanlding
                    error!("Error writing to sink: {e}");
                }
            }
            // Apply filters and send to UI
            self.log_messages.push(log_msg.clone());
            if let Some(filtered_msg) = self.apply_filters(log_msg) {
                self.evt_tx.send(Event::AppendLog(filtered_msg))?;
            }
        }

        Ok(())
    }

    fn process_terminal_event(&self, evt: Event) -> ProcessResult {
        self.evt_tx.send(evt)?;
        Ok(())
    }
    
    fn process_add_filter(&mut self, f: LogFilter) -> ProcessResult {
        // Add the filter
        self.filters.push(f);
        // Apply it
        self.refresh_logs()?;
        // Update the list of filters in the UI
        self.evt_tx.send(Event::RefreshFilters(self.filters.clone()))?;
        Ok(())
    }

    fn process_remove_filter(&mut self, idx: usize) -> ProcessResult {
        // Remove the filter
        if idx >= self.filters.len() {
            return Err(ProcessError::FilterOutOfBounds(idx));
        }
        let _ = self.filters.remove(idx);
        // Apply the change
        self.refresh_logs()?;
        // Update the list of filters in the UI
        self.evt_tx.send(Event::RefreshFilters(self.filters.clone()))?;
        Ok(())
    }

    fn process_instruction(&mut self, instruction: String) -> ProcessResult {
        match self.instruction_parser.execute(&self.cmd_tx, instruction) {
            Ok(()) => {}
            Err(e) => error!("Instruction error: {e}"),
        }
        Ok(())
    }

    /// Process everything from the ground up with the new set of filters
    ///
    /// This function will also update the UI
    fn refresh_logs(&self) -> ProcessResult {

        let new_logs = self.log_messages.clone().into_iter()
            .filter_map(|log| {
                self.apply_filters(log)
            })
            .collect();

        self.evt_tx.send(Event::RefreshLogs(new_logs))?;
        Ok(())
    }
}
