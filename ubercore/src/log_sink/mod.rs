use std::sync::{Arc, atomic::AtomicBool, mpsc::Sender};

use crate::commander::Command;

pub mod file_sink;

/// Trait representing a destination for processed log messages.
///
/// Implementors typically run a background thread to handle writes
/// asynchronously. Call [`LogSink::start`] once before sending messages.
pub trait LogSink: Send {
    /// Write a single message to the sink.
    ///
    /// May be called before [`LogSink::start`] — messages will be queued
    /// and processed once the worker thread is running.
    fn write_message(&self, message: &str) -> Result<(), anyhow::Error>;
    /// Start the worker thread.
    ///
    /// Sinks will generally want to have a thread running at all times that takes input log
    /// messages and writes them to the sink, to avoid performance issues related to open/closing
    /// files or similar.
    fn start(&mut self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error>;
}
