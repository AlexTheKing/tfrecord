use std::{
    io::{Cursor, Read, Write},
    sync::{Arc, RwLock},
};

pub struct InMemoryBuffer {
    buffer: Arc<RwLock<Cursor<Vec<u8>>>>,
}

impl InMemoryBuffer {
    pub fn new(buffer: Arc<RwLock<Cursor<Vec<u8>>>>) -> Self {
        Self { buffer }
    }
}

impl Write for InMemoryBuffer {
    fn write(&mut self, buf: &[u8]) -> Result<usize, std::io::Error> {
        self.buffer.write().unwrap().write(buf)
    }
    fn flush(&mut self) -> Result<(), std::io::Error> {
        self.buffer.write().unwrap().flush()
    }
}

impl Read for InMemoryBuffer {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, std::io::Error> {
        self.buffer.write().unwrap().read(buf)
    }
}
