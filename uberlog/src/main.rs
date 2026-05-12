mod arguments;
mod tui;

use std::io;
use clap::Parser;

use ubercore::commander::{Command, Commander};
use ubercore::log_source::file_source::FileSource;

use crate::tui::{State, Tui};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

fn main() {

    // Parse the arguments
    let args = crate::arguments::Args::parse();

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

    // Process the given arguments
    for arg in args.files_in {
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
