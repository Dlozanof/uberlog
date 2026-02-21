use std::{io::Write, sync::mpsc::SendError};

use thiserror::Error;
use tracing::error;

use crate::log_source::{FileSource, LogSource, LogSourceTrait, StdinSource};

pub use super::Commander;
use super::UiCommand;

#[derive(Error, Debug)]
pub enum CommanderFileError {
    #[error(transparent)]
    SendUiCommandError(#[from] SendError<UiCommand>),
    #[error("Program is already streaming data")]
    AlreadyStreaming,
    #[error("Program is already _not_ streaming data")]
    AlreadNotyStreaming,
    #[error(transparent)]
    FileIoError(#[from] std::io::Error),
}



impl Commander {

    /// Stream stdin
    pub(crate) fn cmd_stream_stdin(&mut self) -> Result<(), CommanderFileError> {
        // Get new source ID
        let id = self.get_new_source_id();

        // Create and connect it
        let mut new_source = StdinSource::new(id, self.command_tx.clone());
        new_source.connect();

        // Store it
        self.log_sources.push(LogSource::StdinSource(new_source));

        // Let UI know of the change
        let id_string = self.log_sources.last().unwrap().id_string();
        self.command_response_tx.send(UiCommand::AddNewSource(id, id_string))?;
        self.command_response_tx.send(UiCommand::SetConnectionSource(id, true))?;

        Ok(())
    }

    /// Stream file
    pub(crate) fn cmd_stream_file(&mut self, path: String) -> Result<(), CommanderFileError> {
        // Get new source ID
        let id = self.get_new_source_id();

        // Create and connect it
        let mut new_source = FileSource::new(id, path.clone(), self.command_tx.clone());
        new_source.connect();

        // Store it
        self.log_sources.push(LogSource::FileSource(new_source));

        // Let UI know of the change
        let id_string = self.log_sources.last().unwrap().id_string();
        self.command_response_tx.send(UiCommand::AddNewSource(id, id_string))?;
        self.command_response_tx.send(UiCommand::SetConnectionSource(id, true))?;

        Ok(())
    }

    /// Configure output log streaming
    ///
    /// Receive a status update and a path where to stream
    pub(crate) fn cmd_log_stream(&mut self, streaming: bool, path: String) -> Result<(), CommanderFileError> {
        if streaming {
            // Make sure we were not streaming already
            if self.stream_logs {
                return Err(CommanderFileError::AlreadyStreaming);
            }

            // Otherwise open file
            let mut p = std::fs::File::create(&path)?;
            for log in &self.log_messages {
                p.write_all(log.message.as_bytes())?;
            }
            self.stream_logs_file_handle = Some(p);
            self.stream_logs = true;
            self.command_response_tx.send(UiCommand::TextMessage {
                message: format!("Saved/streaming data into <{}>", path),
            })?;

        } else {
            // Make sure we were not -not- streaming already
            if !self.stream_logs {
                return Err(CommanderFileError::AlreadNotyStreaming);
            }

            // Otherwise close file
            self.stream_logs_file_handle = None;
            self.stream_logs = false;

            self.command_response_tx.send(UiCommand::TextMessage {
                message: "Streaming stopped".to_string(),
            })?;
        }

        Ok(())
    }
}
