use std::{path::PathBuf, sync::mpsc::Sender};

use anyhow::anyhow;
use ubercore::{commander::Command, instruction_parser::{ParserError, ParserResult}, log_sink::file_sink::FileSink};

/// Create a new file sink.
/// Matching log lines will be written to the specified file.
/// The file is created (or truncated if it already exists) when the sink starts.
///
/// # Arguments
/// * `args[0]` - Path to the output file
///
/// # Errors
/// Returns [`ParserError::CallbackError`] if the wrong number of arguments
/// is provided, the sink cannot be created, or the command channel is closed.
pub(crate) fn create_file_sink(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 1 {
        return Err(ParserError::CallbackError(anyhow!("Expected 1 argument (file path)")));
    }
    // Create the sink
    let fsource = FileSink::new(PathBuf::from(&args[0]))
        .map_err(|e| ParserError::CallbackError(anyhow!("Failed to create file sink: {e}")))?;
    // Send it to the commander
    cmd_tx
        .send(Command::RegisterSink(fsource))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}
