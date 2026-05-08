mod arguments;
mod tui;

use std::io;
use std::time::Duration;
use clap::Parser;

use ubercore::commander::{Commander, Command};
use crate::tui::{State, Tui};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

fn main() {

    // Parse the arguments
    let mut args = crate::arguments::Args::parse();

    // And start execution
    match run(args) {
        Ok(_) => std::process::exit(0),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }



}

pub fn run(mut args: crate::arguments::Args) -> Result<(), anyhow::Error> {

    // Startup the commander
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel();
    let (evt_tx, evt_rx) = std::sync::mpsc::channel();
    Commander::start(cmd_rx, cmd_tx, evt_tx, 100);

    // Process the given arguments
    for arg in args.files_in {
        println!("Received: {}", arg.to_string_lossy());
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


    // https://www.youtube.com/watch?v=25DC6v8oPxo

    Ok(())
}
