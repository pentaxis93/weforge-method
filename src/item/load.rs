use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Load {
    pub session: String,
    pub began: String,
    pub compactions: u64,
    pub taken: Vec<String>,
}

impl Load {
    pub fn read(root: &Path) -> io::Result<Option<Self>> {
        match fs::read(root.join("load.json")) {
            Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn take(&mut self, id: &str) -> bool {
        if self.taken.iter().any(|taken| taken == id) {
            return false;
        }
        self.taken.push(id.to_owned());
        true
    }

    // The store lock serializes writers. Readers see a complete old or new load.
    pub(super) fn save(&self, root: &Path) -> io::Result<()> {
        let partial = root.join(".load.json.part");
        let bytes = serde_json::to_vec(self)?;
        fs::write(&partial, bytes)?;
        fs::rename(partial, root.join("load.json"))
    }
}
