use std::{path::PathBuf, sync::mpsc::Sender};

use anyhow::anyhow;
use ubercore::{commander::Command, instruction_parser::{InstructionCallback, ParserError, ParserResult}, log_source::file_source::FileSource};

pub(crate) fn get_instructions() -> Vec<(&'static str, InstructionCallback)> {
    vec![
        (":in_file", create_file_source)
    ]
}

/// Create a new file source
///
/// args[0] -> file path
fn create_file_source(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 1 {
        return Err(ParserError::CallbackError(anyhow!("Expected 1 argument (file path)")));
    }

    // Create the source
    let fsource = FileSource::new(PathBuf::from(&args[0]))?;

    // Send it to the commander
    cmd_tx
        .send(Command::RegisterSource(fsource))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}
