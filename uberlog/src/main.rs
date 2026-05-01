mod arguments;

use std::time::Duration;
use clap::Parser;

use ubercore::commander::{Commander, Command, Event};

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
    Commander::start(cmd_rx, evt_tx);

    // Process the given arguments
    for arg in args.files_in {
        println!("Received: {}", arg.to_string_lossy());
    }

    // https://www.youtube.com/watch?v=25DC6v8oPxo
    cmd_tx.send(Command::Die);

    Ok(())
}
