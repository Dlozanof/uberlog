use std::{collections::HashMap, sync::mpsc::Sender};
use crate::commander::Command;

#[derive(Debug, thiserror::Error)]
pub enum ParserError {
    #[error("Unable to parse the received command string")]
    StringParsingError,
    #[error("Unable to parse the given alias: {0}")]
    AliasParsingError(String),
    #[error("Instruction already registered: {0}!")]
    InstructionRegistered(String),
    #[error("Instruction does not exist: {0}")] 
    InstructionDoesNotExist(String),
    #[error(transparent)]
    CallbackError(#[from] anyhow::Error),
}

pub type ParserResult = Result<(), ParserError>;
pub type InstructionCallback = fn(&Sender<Command>, &[String]) -> ParserResult;
pub type Aliases = HashMap<String, String>;


/// Parses and dispatches text instructions to registered callbacks.
///
/// Instructions are shell-like strings split by [`shlex`]. The first token is
/// the instruction name; remaining tokens are passed as arguments to the
/// registered callback. Aliases can expand a short token into a longer
/// instruction prefix before dispatch.
pub(crate) struct InstructionParser {
    instructions: HashMap<String, InstructionCallback>,
    aliases: Aliases,
}

impl InstructionParser {

    /// Create a new `InstructionParser` with the given alias map.
    ///
    /// Each alias entry maps a short token to a full instruction string that
    /// will be expanded before dispatch.
    pub(crate) fn new(aliases: Aliases) -> Self {
        InstructionParser {
            instructions: HashMap::new(),
            aliases
        }
    }

    /// Register an instruction and its callback.
    ///
    /// # Errors
    /// Returns [`ParserError::InstructionRegistered`] if an instruction with
    /// the same name has already been registered.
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

    /// Parse and execute an instruction string.
    ///
    /// The string is split with [`shlex`], aliases are expanded, and the
    /// matching callback is invoked with the remaining tokens as arguments.
    ///
    /// # Errors
    /// Returns [`ParserError::StringParsingError`] if the string cannot be
    /// shell-split, [`ParserError::InstructionDoesNotExist`] if no matching
    /// instruction is registered, or any error returned by the callback.
    pub(crate) fn execute(&self, cmd_tx: &Sender<Command>, raw_string: impl AsRef<str>) -> ParserResult {
        // Extract the &str
        let raw_string = raw_string.as_ref();
        // Create chunks
        let chunks = shlex::split(raw_string).ok_or(ParserError::StringParsingError)?;
        let parsed_instruction = self.apply_aliases(chunks)?;
        // If the instruction exists, execute it
        match self.instructions.get(&parsed_instruction[0]) {
            Some(instruction) => instruction(cmd_tx, &parsed_instruction[1..]),
            None => Err(ParserError::InstructionDoesNotExist(parsed_instruction[0].clone())),
        }
    }

    /// Expand the first token of `chunks` if it matches a known alias.
    fn apply_aliases(&self, mut chunks: Vec<String>) -> Result<Vec<String>, ParserError> {
        // Extract the key
        let key = &chunks[0];
        // Check if it exists in the aliases map, if so expand the alias into `chunks`
        if let Some(alias_str) = self.aliases.get(key) {
            let alias_chunks = shlex::split(alias_str)
                .ok_or_else(|| ParserError::AliasParsingError(alias_str.into()))?;
            // Replace the first element with the aliased values and return
            chunks.splice(0..1, alias_chunks);
        }

        Ok(chunks)
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn noop_callback(_tx: &Sender<Command>, _args: &[String]) -> ParserResult {
        Ok(())
    }

    fn error_callback(_tx: &Sender<Command>, _args: &[String]) -> ParserResult {
        Err(ParserError::CallbackError(anyhow::anyhow!("callback error")))
    }

    fn make_parser() -> InstructionParser {
        InstructionParser::new(HashMap::new())
    }

    // register_instruction

    #[test]
    fn register_instruction_succeeds() {
        let mut parser = make_parser();
        assert!(parser.register_instruction("foo", noop_callback).is_ok());
    }

    #[test]
    fn register_instruction_duplicate_returns_error() {
        let mut parser = make_parser();
        parser.register_instruction("foo", noop_callback).unwrap();
        let result = parser.register_instruction("foo", noop_callback);
        assert!(matches!(result, Err(ParserError::InstructionRegistered(cmd)) if cmd == "foo"));
    }

    // execute

    #[test]
    fn execute_calls_registered_instruction() {
        let mut parser = make_parser();
        parser.register_instruction("foo", noop_callback).unwrap();
        let (tx, _rx) = mpsc::channel();
        assert!(parser.execute(&tx, "foo").is_ok());
    }

    #[test]
    fn execute_passes_args_to_callback() {
        fn capture_callback(_tx: &Sender<Command>, args: &[String]) -> ParserResult {
            assert_eq!(args, &["bar", "baz"]);
            Ok(())
        }
        let mut parser = make_parser();
        parser.register_instruction("foo", capture_callback).unwrap();
        let (tx, _rx) = mpsc::channel();
        assert!(parser.execute(&tx, "foo bar baz").is_ok());
    }

    #[test]
    fn execute_unknown_instruction_returns_error() {
        let parser = make_parser();
        let (tx, _rx) = mpsc::channel();
        let result = parser.execute(&tx, "unknown");
        assert!(matches!(result, Err(ParserError::InstructionDoesNotExist(cmd)) if cmd == "unknown"));
    }

    #[test]
    fn execute_propagates_callback_error() {
        let mut parser = make_parser();
        parser.register_instruction("fail", error_callback).unwrap();
        let (tx, _rx) = mpsc::channel();
        assert!(matches!(parser.execute(&tx, "fail"), Err(ParserError::CallbackError(_))));
    }

    #[test]
    fn execute_with_invalid_quoting_returns_parse_error() {
        let parser = make_parser();
        let (tx, _rx) = mpsc::channel();
        // Unterminated quote causes shlex::split to return None
        let result = parser.execute(&tx, "foo \"unterminated");
        assert!(matches!(result, Err(ParserError::StringParsingError)));
    }

    // apply_aliases (tested via execute)

    #[test]
    fn execute_expands_alias() {
        let mut aliases = HashMap::new();
        aliases.insert("f".to_string(), "foo".to_string());
        let mut parser = InstructionParser::new(aliases);
        parser.register_instruction("foo", noop_callback).unwrap();
        let (tx, _rx) = mpsc::channel();
        assert!(parser.execute(&tx, "f").is_ok());
    }

    #[test]
    fn execute_expands_alias_with_args() {
        fn capture_callback(_tx: &Sender<Command>, args: &[String]) -> ParserResult {
            assert_eq!(args, &["extra", "user_arg"]);
            Ok(())
        }
        let mut aliases = HashMap::new();
        aliases.insert("f".to_string(), "foo extra".to_string());
        let mut parser = InstructionParser::new(aliases);
        parser.register_instruction("foo", capture_callback).unwrap();
        let (tx, _rx) = mpsc::channel();
        assert!(parser.execute(&tx, "f user_arg").is_ok());
    }

    #[test]
    fn execute_invalid_alias_returns_error() {
        let mut aliases = HashMap::new();
        aliases.insert("f".to_string(), "\"bad alias".to_string());
        let parser = InstructionParser::new(aliases);
        let (tx, _rx) = mpsc::channel();
        let result = parser.execute(&tx, "f");
        assert!(matches!(result, Err(ParserError::AliasParsingError(_))));
    }
}
