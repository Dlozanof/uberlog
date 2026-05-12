use std::{io, path::{Path, PathBuf}};

use crate::log_source::LogSource;

pub struct FileSource {
    /// Given by the commander
    id: u32,
    path: PathBuf,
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
        }))
    }
}

impl LogSource for FileSource {
    fn get_id(&self) -> u32 {
        todo!()
    }
}
