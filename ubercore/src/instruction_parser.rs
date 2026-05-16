use std::{collections::HashMap, sync::mpsc::Sender};
use crate::commander::Command;

#[derive(Debug, thiserror::Error)]
pub enum ParserError {
    #[error("Unable to parse the received command string")]
    StringParsingError,
    #[error("Unable to parse the given alias: {0}")]
    AliasParsingError(String),
    #[error("Instruction already registere: {0}!")]
    InstructionRegistered(String),
    #[error("Instruction does not exist: {0}")] 
    InstructionDoesNotExist(String),
    #[error(transparent)]
    CallbackError(#[from] anyhow::Error),
}

type ParserResult = Result<(), ParserError>;
type InstructionCallback = fn(&Sender<Command>, &[String]) -> ParserResult;


pub(crate) struct InstructionParser {
    instructions: HashMap<String, InstructionCallback>,
    aliases: HashMap<String, String>,
}

impl InstructionParser {

    pub(crate) fn new(aliases: HashMap<String, String>) -> Self {
        InstructionParser {
            instructions: HashMap::new(),
            aliases
        }
    }

    pub(crate) fn register_instruction(&mut self, cmd: impl Into<String>, cb: InstructionCallback) -> ParserResult {
        // Get the String
        let cmd = cmd.into();
        // If it exists, return an error
        if self.instructions.contains_key(&cmd) {
            return Err(ParserError::InstructionRegistered(cmd));
        }
        // Otherwise register it
        self.instructions.insert(cmd, cb);
        Ok(())
    }

    pub(crate) fn execute(&self, cmd_tx: Sender<Command>, raw_string: impl AsRef<str>) -> ParserResult {
        // Extract the &str
        let raw_string = raw_string.as_ref();
        // Create chunks
        let chunks = shlex::split(raw_string);
        if chunks.is_none() {
            return Err(ParserError::StringParsingError);
        }
        let chunks = chunks.unwrap();
        let parsed_instruction = self.apply_aliases(chunks)?;
        // If the instruction exists, execute it
        if let Some(instruction) = self.instructions.get(&parsed_instruction[0]) {
            return instruction(&cmd_tx, &parsed_instruction[1..]);
        } else {
            return Err(ParserError::InstructionDoesNotExist(parsed_instruction[0].clone())); 
        }
    }

    fn apply_aliases(&self, mut chunks: Vec<String>) -> Result<Vec<String>, ParserError> {
        // Extract the key
        let key = &chunks[0];
        // Check if it exists in the aliases map, if so expand the alias into `chunks`
        if let Some(alias_str) = self.aliases.get(key) {
            // Parse the alias
            let alias_chunks = shlex::split(alias_str);
            if alias_chunks.is_none() {
                return Err(ParserError::AliasParsingError(alias_str.into()));
            }
            let alias_chunks = alias_chunks.unwrap();

            // Replace the first element with the aliased values and return
            chunks.splice(0..1, alias_chunks);
            return Ok(chunks)
        }

        // If no match, just return the given String
        Ok(chunks)
    }

}
