use std::{fs::File, io::{BufWriter, Write}, path::PathBuf, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, Sender}}};

use crate::{commander::Command, log_sink::LogSink};
use anyhow::anyhow;
use tracing::info;


pub struct FileSink {
    path: PathBuf,
    /// Used to send messages to the writer thread
    log_tx: Sender<String>,
    /// Temporary storage until the thread takes ownership
    log_rx: Option<Receiver<String>>,
}

impl FileSink {
    pub fn new(path: PathBuf) -> Result<Box<dyn LogSink>, anyhow::Error> {
        let (log_tx, log_rx) = mpsc::channel();

        // Return the pointer to the context
        Ok(Box::new(FileSink {
            path,
            log_tx,
            log_rx: Some(log_rx),
        }))
    }
}

impl LogSink for FileSink {
    fn write_message(&self, message: &str) -> Result<(), anyhow::Error> {
        self.log_tx.send(String::from(message))?;
        Ok(())
    }


    fn start(&mut self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error> {
        info!("Starting sink: {}", self.path.to_string_lossy());

        let file = File::create(&self.path)?;

        if self.log_rx.is_none() {
            return Err(anyhow!("Bad usage, log_rx in FileSink is empty!"));
        }
        let log_rx = self.log_rx.take().unwrap();

        std::thread::spawn(move || {
            let mut buffered_writer = BufWriter::new(file);

            while !terminate_signal.load(Ordering::Relaxed) {
                info!("Received smth");
                match log_rx.recv() {
                    Ok(msg) => {
                        if let Err(e) = writeln!(buffered_writer, "{msg}") {
                            let _ = cmd_tx.send(Command::SendMessage(format!("Error writing to output file! {e}")));
                            break;
                        }
                        let _ = buffered_writer.flush();
                    },
                    Err(e) => {
                        let _ = cmd_tx.send(Command::SendMessage(format!("Channel error: {}", e)));
                        tracing::error!("Channel error: {e}");
                        break;
                    },
                }
                
            }


        });

        Ok(())
    }
}
