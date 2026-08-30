use std::collections::HashMap;
use std::io;

use crate::storage::Storage;

pub struct Database {
    storage: Storage,
    index: HashMap<String, String>,
}

impl Database {
    pub fn open(path: &str) -> io::Result<Self> {
        let mut storage = Storage::open(path)?;

        let contents = storage.read_all()?;

        let mut index = HashMap::new();

        for line in contents.lines() {
            let parts: Vec<&str> = line.split('=').collect();

            if parts.len() == 2 {
                let key = parts[0];
                let value = parts[1];

                index.insert(key.to_string(), value.to_string());
            }
        }

        Ok(Self { storage, index })
    }

    pub fn put(&mut self, key: &str, value: &str) -> io::Result<()> {
        let data = format!("{}={}\n", key, value);

        self.storage.write(&data)?;

        self.index.insert(key.to_string(), value.to_string());

        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.index.get(key).cloned()
    }
}
