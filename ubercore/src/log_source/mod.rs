use std::sync::{Arc, atomic::AtomicBool, mpsc::Sender};

use crate::commander::Command;

pub mod file_source;
pub mod stdin_source;
pub mod uart_source;

/// Trait representing a source of raw log data.
///
/// Implementors read data from an underlying source (e.g. a file) in a
/// background thread and forward raw bytes to the commander via
/// [`Command::ProcessLogSource`]. The commander then calls [`LogSource::append_bytes`]
/// and [`LogSource::take_logs`] to extract complete lines for processing.
pub trait LogSource: Send {
    /// Returns the unique ID assigned to this source by the commander.
    fn get_id(&self) -> u32;

    /// Assigns a unique ID to this source. Called by the commander at registration.
    fn set_id(&mut self, id: u32);

    /// Get the name of the source
    fn get_name(&self) -> Arc<String>;

    /// Start tailing the source in a background thread.
    ///
    /// # Errors
    /// Returns an error if the underlying source cannot be opened.
    fn start(&self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error>;

    /// Append raw bytes from the source into the internal line buffer.
    fn append_bytes(&mut self, data: Vec<u8>);

    /// Drain all complete lines from the internal buffer and return them as strings.
    ///
    /// Incomplete lines are retained until the rest of the line arrives.
    fn take_logs(&mut self) -> Vec<String>;
}
