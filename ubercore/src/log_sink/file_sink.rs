use std::{fs::File, io::{BufWriter, Write}, path::PathBuf, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, Sender}}};

use crate::{commander::Command, log_sink::LogSink};
use anyhow::anyhow;
use tracing::info;


/// A log sink that writes messages to a file.
///
/// Messages are forwarded to a background writer thread via an internal channel.
/// Call [`LogSink::start`] to launch the writer thread before sending messages.
pub struct FileSink {
    path: PathBuf,
    /// Used to send messages to the writer thread
    log_tx: Sender<String>,
    /// Temporary storage until the thread takes ownership
    log_rx: Option<Receiver<String>>,
}

impl FileSink {
    /// Create a new `FileSink` targeting the given path.
    ///
    /// The file is not opened until [`LogSink::start`] is called.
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
    /// Enqueue a message to be written to the file by the writer thread.
    fn write_message(&self, message: &str) -> Result<(), anyhow::Error> {
        self.log_tx.send(String::from(message))?;
        Ok(())
    }

    /// Start the background writer thread.
    /// Creates (or truncates) the target file and begins consuming messages.
    ///
    /// # Errors
    /// Returns an error if the file cannot be created or if `start()` has
    /// already been called on this instance.
    fn start(&mut self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error> {
        info!("Starting sink: {}", self.path.to_string_lossy());

        let file = File::create(&self.path)?;

        let log_rx = self.log_rx.take()
            .ok_or_else(|| anyhow!("start() called more than once on FileSink"))?;

        std::thread::spawn(move || {
            let mut buffered_writer = BufWriter::new(file);

            while !terminate_signal.load(Ordering::Relaxed) {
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
