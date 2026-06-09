use std::{any, path::PathBuf, sync::{Arc, mpsc::Sender}};

use anyhow::anyhow;
use ubercore::{commander::Command, instruction_parser::{ParserError, ParserResult}, log_source::{file_source::FileSource, uart_source::UartSource}};

/// Create a new file source.
/// The specified file will be tailed and its lines fed into the log pipeline.
/// The file must exist at the time this instruction is called.
///
/// # Arguments
/// * `args[0]` - Path to the input file to tail
///
/// # Errors
/// Returns [`ParserError::CallbackError`] if the wrong number of arguments
/// is provided, the file does not exist, the source cannot be created,
/// or the command channel is closed.
pub(crate) fn create_file_source(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 1 {
        return Err(ParserError::CallbackError(anyhow!("Expected 1 argument (file path)")));
    }
    // Create the source
    let name = Arc::from(format!("{}", &args[0]));
    let fsource = FileSource::new(name, PathBuf::from(&args[0]))
        .map_err(|e| ParserError::CallbackError(anyhow!("Failed to create source for '{}': {e}", args[0])))?;
    // Send it to the commander
    cmd_tx
        .send(Command::RegisterSource(fsource))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}

pub(crate) fn create_uart_source(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 3 {
        return Err(ParserError::CallbackError(anyhow!("Expected 3 arguments: port baudrate settings")));
    }
    // Create the source
    let source = UartSource::from(format!("{},{},{}", &args[0], &args[1], &args[2]))
        .map_err(|e| ParserError::CallbackError(anyhow!("Failed to create source for {}: {}", &args[0], e)))?;
    // Send it to the commander
    cmd_tx
        .send(Command::RegisterSource(source))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}
