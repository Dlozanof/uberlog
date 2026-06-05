mod arguments;
mod tui;
mod instructions;
mod configuration;

use std::collections::HashMap;
use std::io::{self, IsTerminal};
use std::sync::Arc;
use clap::Parser;

use ubercore::commander::{Command, Commander};
use ubercore::log_sink::file_sink::FileSink;
use ubercore::log_source::file_source::FileSource;
use ubercore::log_source::stdin_source::StdinSource;
use ubercore::log_source::uart_source::UartSource;
use ubercore::logging;

use crate::configuration::AppConfiguration;
use crate::tui::{State, Tui};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

fn main() {

    // Parse the arguments
    let args = crate::arguments::Args::parse();

    // Setup logging
    logging::setup_logging(std::env::temp_dir().join("uberlog.log"));
    tracing::info!("Starting uberlog");

    // And start execution
    match run(args) {
        Ok(_) => std::process::exit(0),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}

/// Initialize and run the application.
///
/// Sets up the commander, registers sinks and sources from the parsed
/// arguments, then enters the TUI event loop.
pub fn run(args: crate::arguments::Args) -> Result<(), anyhow::Error> {
    let app_cfg = AppConfiguration::load_config()?;

    // Prepare communication channels
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, evt_rx) = std::sync::mpsc::channel();

    // Setup the commander
    let mut commander = Commander::new(cmd_rx, cmd_tx.clone(), evt_tx, app_cfg.aliases);
    commander.register_instructions(instructions::get_instructions())?;
    
    // And start it
    commander.start();

    // First register the sinks
    for arg in args.out_files {
        tracing::info!("Registering sink - {}", arg.to_string_lossy());
        let file_sink = FileSink::new(arg)
            .map_err(|e| anyhow::anyhow!("Failed to create file sink: {e}"))?;
        cmd_tx.send(Command::RegisterSink(file_sink))
            .map_err(|e| anyhow::anyhow!("Failed to send RegisterSink command: {e}"))?;
    }
    // Then the sources
    for arg in args.in_files {
        // Generate the name
        let name = String::from(arg.to_string_lossy());
        // Register it
        tracing::info!("Registering source - {name}");
        let file_source = FileSource::new(Arc::from(name), arg)
            .map_err(|e| anyhow::anyhow!("Failed to create file source: {e}"))?;
        // Send to commander
        cmd_tx.send(Command::RegisterSource(file_source))
            .map_err(|e| anyhow::anyhow!("Failed to send RegisterSource command: {e}"))?;
    }
    for arg in args.in_uarts {
        tracing::info!("Registering UART source: {arg}");
        let uart_source = UartSource::from(arg)?;
        cmd_tx.send(Command::RegisterSource(uart_source))
            .map_err(|e| anyhow::anyhow!("Failed to send RegisterSource command: {e}"))?;
    }
    // Finally check if STDIN is used
    if !std::io::stdin().is_terminal() {
        let stdin_source = StdinSource::new()
            .map_err(|e| anyhow::anyhow!("Failed to create STDIN source: {e}"))?;
        cmd_tx.send(Command::RegisterSource(stdin_source))
            .map_err(|e| anyhow::anyhow!("Failed to send RegisterSource command: {e}"))?;
    }

    // Prepare the state
    let state = State::new(evt_rx, cmd_tx);

    // Initialize the terminal user interface.
    let backend = CrosstermBackend::new(io::stdout());
    let terminal = Terminal::new(backend)?;
    let mut tui = Tui::new(terminal, state);
    tui.init()?;

    // Process events
    tui.processing_loop()?;

    // After the loop cleanup
    tui.exit()?;

    Ok(())
}
