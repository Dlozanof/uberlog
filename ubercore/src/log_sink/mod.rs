use std::sync::{Arc, atomic::AtomicBool, mpsc::Sender};

use crate::commander::Command;



pub mod file_sink;

pub trait LogSink: Send {
    /// Write a single message to the sink
    fn write_message(&self, message: &str) -> Result<(), anyhow::Error>;
    /// Start the worker thread
    ///
    /// Sinks will generally want to have a thread running at all times that takes input log
    /// messages and writes them to the sink, to avoid performance issues related to open/closing
    /// files or similar.
    fn start(&mut self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error>;
}
