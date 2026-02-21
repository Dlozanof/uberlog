use std::sync::mpsc::SendError;

use crate::{commander::UiCommand, log_source::{LogSourceError, LogSourceTrait}};

use super::Commander;


use thiserror::Error;

#[derive(Error, Debug)]
pub enum CommanderSourceError {
    #[error("ID {0} not found")]
    NotFound(u32),
    #[error(transparent)]
    SendUiCommandError(#[from] SendError<UiCommand>),
    #[error(transparent)]
    LogSourceError(#[from] LogSourceError),
}


impl Commander {

    /// Get a new log_source ID
    /// 
    /// Pretty basic, just increase internal counter and return the new value, used
    /// to identify a log source.
    pub(crate) fn get_new_source_id(&mut self) -> u32 {
        let ret = self.log_source_id;
        self.log_source_id = self.log_source_id + 1;
        ret
    }

    /// Given an id return the log source
    ///
    /// Find the log source with the given ID
    pub(crate) fn get_source_idx(&self, id: u32) -> Result<usize, CommanderSourceError> {
        for (idx, source) in self.log_sources.iter().enumerate() {
            if source.id_eq(id) {
                return Ok(idx);
            }
        }

        Err(CommanderSourceError::NotFound(id))
    }

    /// Connect a log source
    ///
    /// Identify the internal log source and connect it
    pub(crate) fn connect_log_source(&mut self, id: u32) -> Result<(), CommanderSourceError> {
        let idx = self.get_source_idx(id)?;
        self.log_sources[idx].connect(); // TODO: this must be able to fail I would say

        self.command_response_tx.send(UiCommand::SetConnectionSource(id, true))?;
        
        Ok(())
    }

    /// Disconnect a log source
    ///
    /// Identify the internal log source and disconnect it
    pub(crate) fn disconnect_log_source(&mut self, id: u32) -> Result<(), CommanderSourceError>  {

        let idx = self.get_source_idx(id)?;
        self.log_sources[idx].disconnect(); // TODO: this must be able to fail I would say

        self.command_response_tx.send(UiCommand::SetConnectionSource(id, false))?;
        
        Ok(())
    }

    /// Reset MCU
    pub(crate) fn reset_log_source(&mut self, id: u32) -> Result<(), CommanderSourceError>  {
        let idx = self.get_source_idx(id)?;
        self.log_sources[idx].reset()?;

        Ok(())
    }

    /// Reflash a MCU
    pub(crate) fn reflash_log_source(&mut self, id: u32) -> Result<(), CommanderSourceError>{
        let idx = self.get_source_idx(id)?;
        self.log_sources[idx].reflash()?;

        Ok(())
    }
}
