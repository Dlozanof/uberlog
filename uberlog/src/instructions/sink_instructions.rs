use std::{path::PathBuf, sync::mpsc::Sender};

use anyhow::anyhow;
use ubercore::{commander::Command, instruction_parser::{ParserError, ParserResult}, log_sink::file_sink::FileSink};

/// Create a new file sink 
///
/// args[0] -> file path
pub(crate) fn create_file_sink(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 1 {
        return Err(ParserError::CallbackError(anyhow!("Expected 1 argument (file path)")));
    }
    // Create the source
    let fsource = FileSink::new(PathBuf::from(&args[0]))?;
    // Send it to the commander
    cmd_tx
        .send(Command::RegisterSink(fsource))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}
