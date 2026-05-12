pub mod file_source;


pub trait LogSource: Send {
    fn get_id(&self) -> u32;
}
