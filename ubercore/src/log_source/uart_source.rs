use std::{sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::Sender}, thread};

use tracing::{debug, error, info};

use crate::{commander::Command, log_source::LogSource};


/// A log source that connects to a serial port and reads data from it 
pub struct UartSource {
    /// Given by the commander
    id: u32,
    /// Serial port name
    port: String,
    /// Baudrate
    baud: u32,
    /// Temporary storage of not fully read lines
    storage: Vec<u8>,
    /// Storage for the name
    name: Arc<String>,
}

impl UartSource {
    /// Create a new UART struct
    pub fn new(name: Arc<String>, port: impl ToString, baud: u32) -> Result<Box<dyn LogSource>, anyhow::Error> {
        Ok(Box::new(UartSource {
            id: 0,
            port: port.to_string(),
            baud,
            storage: Vec::new(),
            name,
        }))
    }

    /// Create a new UART struct from a String spec: `/dev/ttyACM0,115200,8N1`
    ///
    /// Essentially parse the spec and call `new`
    pub fn from(spec: impl ToString) -> Result<Box<dyn LogSource>, anyhow::Error> {
        let spec = spec.to_string();

        let arguments: Vec<&str> = spec
            .split_terminator(',')
            .collect();

        if arguments.len() != 3 {
            return Err(anyhow::anyhow!("Bad spec"));
        }

        let name = Arc::new(String::from(arguments[0]));
        let port = arguments[0];
        let baud_rate: u32 = arguments[1].parse()?;

        info!("Creating UART source: {port} - {baud_rate}");

        UartSource::new(name, port, baud_rate)
    }

}

impl LogSource for UartSource {
    fn get_id(&self) -> u32 {
        self.id
    }

    fn set_id(&mut self, id: u32) {
        self.id = id;
    }

    fn get_name(&self) -> Arc<String> {
        self.name.clone()
    }

    fn start(&self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error> {
        info!("Log source started - {}", self.port.as_str());

        let id = self.id;
        // Try to open the port
        let mut port = serialport::new(&self.port, self.baud)
            .timeout(std::time::Duration::from_secs(1))
            .open()?;

        info!("Connected to {}", &self.port);

        std::thread::spawn(move || {
            while !terminate_signal.load(Ordering::Relaxed) {
                // Read as much data as available
                let mut buf: [u8; 200] = [0; 200];
                let count = match port.read(&mut buf) {
                    Err(e) => {
                        // Timeout is expected since we are polling
                        if e.kind() == std::io::ErrorKind::TimedOut {
                            continue;
                        }

                        // Broken pipe means the cable was disconnected and an infinite loop
                        // happens, manage it
                        if e.kind() == std::io::ErrorKind::BrokenPipe {
                            let _ = cmd_tx.send(Command::SendMessage(format!("Serial port error: {e}")));
                            error!("Serial port error: {e}");
                            break;
                        }

                        // Otherwise report it
                        let _ = cmd_tx.send(Command::SendMessage(format!("Serial port error: {e}")));
                        error!("Serial port error: {e}");

                        continue;
                    }
                    Ok(count) => count,
                };

                // If there is data, clean and send it
                if count > 0 {
                    // Take the part with data
                    let (buf, _) = buf.split_at(count);

                    // Send the message
                    debug!("Sending: <-- {id} - {:?} -->", buf);
                    if let Err(e) = cmd_tx.send(Command::ProcessLogSource(id, buf.to_owned())) {
                        error!("Unable to send data to cmd_tx, killing thread: {e}");
                        break;
                    }
                    debug!("Read {} bytes", count);
                }
                thread::sleep(std::time::Duration::from_millis(10));
            }
            info!("Log source terminated - {}", id);
        });
        Ok(())
    }

    fn append_bytes(&mut self, mut data: Vec<u8>) {
        self.storage.append(&mut data);
    }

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
