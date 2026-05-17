use std::{str::FromStr, sync::mpsc::Sender};

use anyhow::anyhow;
use ratatui::style::{Color, Style};
use ubercore::{commander::Command, filtering::{LogFilter, LogFilterType}, instruction_parser::{ParserError, ParserResult}};

/// Add a new highlight filter.
/// Matching lines will be rendered with the specified foreground color.
///
/// # Arguments
/// * `args[0]` - Color name or hex value (e.g. `"red"`, `"#ff0000"`)
/// * `args[1]` - Substring to match
///
/// # Errors
/// Returns [`ParserError::CallbackError`] if the wrong number of arguments
/// is provided, the color string is invalid, or the command channel is closed.
pub(crate) fn add_highlight_filter(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 2 {
        return Err(ParserError::CallbackError(anyhow!("Expected (color) (substring)")));
    }
    // Get the color
    let color = Color::from_str(args[0].as_str())
        .map_err(|e| ParserError::CallbackError(anyhow!("Unable to parse color {}: {e}", args[0])))?;

    // Create the filter
    let filter = LogFilter {
        kind: LogFilterType::Highlighter,
        substring: args[1].to_string(),
        style: Style::default().fg(color),
    };
    // Send it to the commander
    cmd_tx
        .send(Command::AddFilter(filter))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}

/// Add a new include filter.
/// Only lines containing the specified substring will be shown.
///
/// # Arguments
/// * `args[0]` - Substring that must be present in a line for it to be displayed
///
/// # Errors
/// Returns [`ParserError::CallbackError`] if the wrong number of arguments
/// is provided or the command channel is closed.
pub(crate) fn add_include_filter(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 1 {
        return Err(ParserError::CallbackError(anyhow!("Expected 1 argument (substring)")));
    }
    // Create the filter
    let filter = LogFilter {
        kind: LogFilterType::Inclusion,
        substring: args[0].to_string(),
        style: Style::default(),
    };
    // Send it to the commander
    cmd_tx
        .send(Command::AddFilter(filter))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}

/// Add a new exclude filter.
/// Lines containing the specified substring will be hidden from the output.
///
/// # Arguments
/// * `args[0]` - Substring that must NOT be present in a line for it to be displayed
///
/// # Errors
/// Returns [`ParserError::CallbackError`] if the wrong number of arguments
/// is provided or the command channel is closed.
pub(crate) fn add_exclude_filter(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 1 {
        return Err(ParserError::CallbackError(anyhow!("Expected 1 argument (substring)")));
    }
    // Create the filter
    let filter = LogFilter {
        kind: LogFilterType::Exclusion,
        substring: args[0].to_string(),
        style: Style::default(),
    };
    // Send it to the commander
    cmd_tx
        .send(Command::AddFilter(filter))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}

