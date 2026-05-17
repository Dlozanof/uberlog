mod arguments;
mod tui;
mod instructions;

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use clap::Parser;

use ratatui::style::Style;
use ubercore::commander::{Command, Commander};
use ubercore::filtering::LogFilter;
use ubercore::log_sink::file_sink::FileSink;
use ubercore::log_source::file_source::FileSource;
use ubercore::logging;

use crate::tui::{State, Tui};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

fn main() {

    // Parse the arguments
    let args = crate::arguments::Args::parse();

    // Setup logging
    logging::setup_logging(PathBuf::from("/tmp/uberlog.log"));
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

pub fn run(args: crate::arguments::Args) -> Result<(), anyhow::Error> {
    // Get alias map from the configuration file
    let aliases = HashMap::new();

    // Prepare communication channels
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, evt_rx) = std::sync::mpsc::channel();

    // Setup the commander
    let mut commander = Commander::new(cmd_rx, cmd_tx.clone(), evt_tx, aliases);
    commander.register_instructions(instructions::get_instructions())?;
    
    // And start it
    commander.start();

    // First register the sinks
    for arg in args.out_files {
        tracing::info!("Registering sink - {}", arg.to_string_lossy());
        let file_sink = FileSink::new(arg).expect("oh boy");
        let _ = cmd_tx.send(Command::RegisterSink(file_sink));
    }
    // Then the sources
    for arg in args.in_files {
        tracing::info!("Registering source - {}", arg.to_string_lossy());
        let file_source = FileSource::new(arg).expect("oh boy");
        let _ = cmd_tx.send(Command::RegisterSource(file_source));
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
