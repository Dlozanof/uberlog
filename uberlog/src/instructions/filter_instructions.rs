use std::{str::FromStr, sync::mpsc::Sender};

use anyhow::anyhow;
use ratatui::style::{Color, Style};
use ubercore::{commander::Command, filtering::{LogFilter, LogFilterType}, instruction_parser::{ParserError, ParserResult}};

/// Add a new highlight filter
///
/// args[0] color
/// args[1] substring
pub(crate) fn add_highlight_filter(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 2 {
        return Err(ParserError::CallbackError(anyhow!("Expected (color) (substring)")));
    }
    // Get the color
    let color = Color::from_str(args[0].as_str());
    if color.is_err() {
        return Err(ParserError::CallbackError(anyhow!("Unable to parse color: {}", args[0].clone())));
    }
    let color = color.unwrap();
    // Create the filter
    let filter = LogFilter {
        kind: LogFilterType::Highlighter,
        substring: String::from(&args[1]),
        style: Style::default().fg(color),
    };
    // Send it to the commander
    cmd_tx
        .send(Command::AddFilter(filter))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}

/// Add a new include filter
///
/// args[0] substring that must be present
pub(crate) fn add_include_filter(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 1 {
        return Err(ParserError::CallbackError(anyhow!("Expected 1 argument (substring)")));
    }
    // Create the filter
    let filter = LogFilter {
        kind: LogFilterType::Inclusion,
        substring: String::from(&args[0]),
        style: Style::default(),
    };
    // Send it to the commander
    cmd_tx
        .send(Command::AddFilter(filter))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}

/// Add a new exclude filter
///
/// args[0] substring that must NOT be present
pub(crate) fn add_exclude_filter(cmd_tx: &Sender<Command>, args: &[String]) -> ParserResult {
    // Bound check
    if args.len() != 1 {
        return Err(ParserError::CallbackError(anyhow!("Expected 1 argument (substring)")));
    }
    // Create the filter
    let filter = LogFilter {
        kind: LogFilterType::Exclusion,
        substring: String::from(&args[0]),
        style: Style::default(),
    };
    // Send it to the commander
    cmd_tx
        .send(Command::AddFilter(filter))
        .map_err(|e| anyhow::anyhow!("send error: {e}"))?;

    Ok(())
}

