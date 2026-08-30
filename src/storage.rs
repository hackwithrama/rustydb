use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, Write};

pub struct Storage {
    file: File,
}

impl Storage {
    pub fn open(path: &str) -> io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(path)?;

        Ok(Self { file })
    }

    pub fn write(&mut self, data: &str) -> io::Result<()> {
        self.file.write_all(data.as_bytes())?;

        Ok(())
    }

    pub fn read_all(&mut self) -> io::Result<String> {
        self.file.seek(std::io::SeekFrom::Start(0))?;

        let mut contents = String::new();

        self.file.read_to_string(&mut contents)?;

        Ok(contents)
    }
}
