use std::{fs::File, io::{self, BufRead, BufReader}, path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::Sender}, time::Duration};

use tracing::{debug, error, info};

use crate::{commander::Command, log_source::LogSource};

pub struct FileSource {
    /// Given by the commander
    id: u32,
    /// Just metadata for printing in the  UI
    path: PathBuf,
    /// Temporary storage of no fully read lines
    storage: Vec<u8>,
}

impl FileSource {
    pub fn new(path: PathBuf) -> Result<Box<dyn LogSource>, io::ErrorKind> {
        // Early return if the path does not exist
        if !path.exists() {
            return Err(io::ErrorKind::NotFound);
        }

        // Return the pointer to the context
        Ok(Box::new(FileSource {
            id: 0,
            path,
            storage: Vec::new(),
        }))
    }
}

impl LogSource for FileSource {
    fn get_id(&self) -> u32 {
        self.id
    }

    fn set_id(&mut self, id: u32) {
        info!("Setting id to {id} for {}", self.path.to_string_lossy());
        self.id = id;
    }

    fn start(&self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error> {
        info!("Log source started - {}", self.path.to_string_lossy());

        let id = self.id;
        let file = File::open(&self.path)?;

        // The handle is ignored on purpose, thread management is something to improve on low
        // priority, since for now I cannot see much risk/actions to be taken other than the ones
        // already present:
        // - Any potential panic stops the whole application and screams (I'm fine with it)
        // - Issues with cmd_tx will kill the thread and a log message will be available in log file
        std::thread::spawn(move || {
            // Prepare the reader
            let mut buffered_reader = BufReader::new(file);

            // Allocate once and reuse each iteration
            let mut out_bytes = Vec::new();

            while !terminate_signal.load(Ordering::Relaxed) {

                // Reset the vector
                out_bytes.clear();

                // Read from the file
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
                        let _ = cmd_tx.send(Command::SendMessage(format!("File read error: {e}")));
                        error!("File read error <{}>", e);
                        break;
                    }
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            info!("Log source terminated - {}", id);
        });
        Ok(())
    }

    fn append_bytes(&mut self, mut data: Vec<u8>) {
        self.storage.append(&mut data);
    }

    fn take_logs(&mut self) -> Vec<String> {
        let mut log_vec: Vec<String> = Vec::new();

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

#[cfg(test)]
mod tests {
    use super::*;

    fn make_source() -> FileSource {
        FileSource {
            id: 0,
            path: PathBuf::new(),
            storage: Vec::new(),
        }
    }

    #[test]
    fn take_logs_returns_complete_lines() {
        let mut source = make_source();
        source.storage.extend_from_slice(b"hello\nworld\n");

        let logs = source.take_logs();

        assert_eq!(logs, vec!["hello\n", "world\n"]);
    }

    #[test]
    fn take_logs_holds_back_incomplete_line() {
        let mut source = make_source();
        source.storage.extend_from_slice(b"hello\npartial");

        let logs = source.take_logs();

        assert_eq!(logs, vec!["hello\n"]);
        assert_eq!(source.storage, b"partial");
    }

    #[test]
    fn take_logs_empty_storage_returns_empty() {
        let mut source = make_source();

        let logs = source.take_logs();

        assert!(logs.is_empty());
    }

    #[test]
    fn take_logs_only_incomplete_line_returns_empty() {
        let mut source = make_source();
        source.storage.extend_from_slice(b"no newline here");

        let logs = source.take_logs();

        assert!(logs.is_empty());
        assert_eq!(source.storage, b"no newline here");
    }

    #[test]
    fn take_logs_clears_storage_when_all_lines_complete() {
        let mut source = make_source();
        source.storage.extend_from_slice(b"foo\nbar\n");

        source.take_logs();

        assert!(source.storage.is_empty());
    }

    #[test]
    fn take_logs_accumulates_across_calls() {
        let mut source = make_source();
        source.storage.extend_from_slice(b"line one\nline t");

        let first = source.take_logs();
        assert_eq!(first, vec!["line one\n"]);

        source.storage.extend_from_slice(b"wo\n");

        let second = source.take_logs();
        assert_eq!(second, vec!["line two\n"]);
    }
}
