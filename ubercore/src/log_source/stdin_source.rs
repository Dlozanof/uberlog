use std::{fs::File, io::{BufRead, BufReader}, path::PathBuf, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::Sender}, time::Duration};

use tracing::{debug, error, info};

use crate::{commander::Command, log_source::LogSource};

/// A log source that tails STDIN, feeding new lines into the log pipeline.
pub struct StdinSource {
    /// Given by the commander
    id: u32,
    /// Temporary storage of not fully read lines
    storage: Vec<u8>,
    /// Storage for the name
    name: Arc<String>,
}

impl StdinSource {
    /// Create a new `StdinSource` for the given path.
    pub fn new() -> Result<Box<dyn LogSource>, anyhow::Error> {
        let name = String::from("STDIN");
        // Return the pointer to the context
        Ok(Box::new(StdinSource {
            id: 0,
            storage: Vec::new(),
            name: Arc::from(name),
        }))
    }
}

impl LogSource for StdinSource {
    fn get_id(&self) -> u32 {
        self.id
    }

    fn set_id(&mut self, id: u32) {
        info!("Setting id to {id} for STDIN source");
        self.id = id;
    }

    fn get_name(&self) -> Arc<String> {
        self.name.clone()
    }

    /// Start processing STDIN in a background thread.
    ///
    /// Reads new bytes as they are appended and forwards them to the commander
    /// via [`Command::ProcessLogSource`]. Sleeps briefly when no new data is
    /// available to avoid busy-looping.
    ///
    /// # Errors
    /// Returns an error if the file cannot be opened.
    fn start(&self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error> {
        info!("Log source started - STDIN");

        let id = self.id;

        // The handle is ignored on purpose, thread management is something to improve on low
        // priority, since for now I cannot see much risk/actions to be taken other than the ones
        // already present:
        // - Any potential panic stops the whole application and screams (I'm fine with it)
        // - Issues with cmd_tx will kill the thread and a log message will be available in log file
        std::thread::spawn(move || {
            // Prepare the reader
            let mut buffered_reader = BufReader::new(std::io::stdin());

            // Allocate once and reuse each iteration
            let mut out_bytes = Vec::new();

            while !terminate_signal.load(Ordering::Relaxed) {

                // Reset the vector
                out_bytes.clear();

                // Read from STDIN 
                match buffered_reader.read_until(b'\n', &mut out_bytes) {
                    Ok(nbytes) => {
                        if nbytes > 0 {
                            // Send the message
                            debug!("Sending: <-- {id} - {:?} -->", out_bytes);
                            if let Err(e) = cmd_tx.send(Command::ProcessLogSource(id, out_bytes.clone())) {
                                error!("Unable to send data to cmd_tx, killing thread: {e}");
                                break;
                            }
                            // Start another iteration quickly, no need to sleep
                            continue;
                        }
                    }
                    Err(e) => {
                        // Best effort, no much sense in checking the `send` error as well
                        let _ = cmd_tx.send(Command::SendMessage(format!("STDIN read error: {e}")));
                        error!("STDIN read error <{}>", e);
                        break;
                    }
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            info!("Log source terminated - {}", id);
        });
        Ok(())
    }

    /// Append raw bytes to the internal line buffer.
    fn append_bytes(&mut self, mut data: Vec<u8>) {
        self.storage.append(&mut data);
    }

    /// Drain all complete lines from the internal buffer and return them as strings.
    ///
    /// Incomplete lines (not yet terminated by `\n`) are retained in the buffer
    /// and will be returned in a future call once the rest of the line arrives.
    fn take_logs(&mut self) -> Vec<String> {
        let mut log_vec = Vec::new();

        let mut processed_length = 0;

        for raw_line in self.storage.split_inclusive(|c| *c == b'\n') {
            // If current line does not contain '\n' do not process it (is incomplete)
            if !raw_line.contains(&b'\n') {
                break;
            }
            // Increase counter
            processed_length += raw_line.len();
            // Remove newlines and send it
            let raw_line = raw_line.trim_ascii_end();
            let line = String::from_utf8_lossy(raw_line).to_string();
            log_vec.push(line);
        }
        // Remove processed bytes
        self.storage.drain(0..processed_length);

        log_vec
    }
}
