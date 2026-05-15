mod arguments;
mod tui;

use std::io;
use std::path::PathBuf;
use clap::Parser;

use ratatui::style::Style;
use ubercore::commander::{Command, Commander};
use ubercore::filtering::LogFilter;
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

    // Startup the commander
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, evt_rx) = std::sync::mpsc::channel();
    Commander::start(cmd_rx, cmd_tx.clone(), evt_tx, 100);

    let _ = cmd_tx.send(Command::AddFilter(LogFilter {
        style: Style::new().red().on_blue(),
        kind: ubercore::filtering::LogFilterType::Highlighter,
        msg: String::from("Copy"),
    }));

    // Process the given arguments
    for arg in args.files_in {
        tracing::info!("Registering source - {}", arg.to_string_lossy());
        let file_source = FileSource::new(arg).expect("oh boy");
        let _ = cmd_tx.send(Command::RegisterSource(file_source));
    }

    // Prepare the state
    let state = State::new(evt_rx);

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
