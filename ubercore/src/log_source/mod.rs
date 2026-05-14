use std::sync::{Arc, atomic::AtomicBool, mpsc::Sender};

use crate::commander::Command;

pub mod file_source;


pub trait LogSource: Send {
    fn get_id(&self) -> u32;
    fn set_id(&mut self, id: u32);
    fn start(&self, terminate_signal: Arc<AtomicBool>, cmd_tx: Sender<Command>) -> Result<(), anyhow::Error>;
    fn append_bytes(&mut self, data: &mut Vec<u8>);
    fn take_logs(&mut self) -> Vec<String>;
}
