//! Shared test harness: a temporary directory with `bin/` holding links to the
//! test double under the names of the tools it stands in for.
#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use tempfile::TempDir;

pub struct Harness {
    pub root: TempDir,
    pub bin: PathBuf,
    pub log: PathBuf,
}

impl Harness {
    pub fn new() -> Harness {
        let root = tempfile::Builder::new()
            .prefix("weforge-method-")
            .tempdir()
            .expect("temporary directory");
        let bin = root.path().join("bin");
        fs::create_dir(&bin).expect("bin directory");
        let log = root.path().join("calls.jsonl");
        Harness { root, bin, log }
    }

    /// Link the double as `bin/<name>`.
    pub fn link(&self, name: &str) {
        symlink(
            env!("CARGO_BIN_EXE_weforge-test-double"),
            self.bin.join(name),
        )
        .expect("link the test double");
    }

    /// The JSON lines the double has logged, in order.
    pub fn calls(&self) -> Vec<serde_json::Value> {
        match fs::read_to_string(&self.log) {
            Ok(text) => text
                .lines()
                .map(|line| serde_json::from_str(line).expect("a JSON log line"))
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    /// The process environment without the variables a program under test must
    /// not inherit, and with `bin` first on `PATH`.
    pub fn env(&self) -> HashMap<String, String> {
        let mut env: HashMap<String, String> = std::env::vars()
            .filter(|(key, _)| {
                !["GIT_", "WEFORGE_", "BEADS_", "GC_", "STUB_"]
                    .iter()
                    .any(|prefix| key.starts_with(prefix))
            })
            .collect();
        let path = std::env::var("PATH").unwrap_or_default();
        env.insert("PATH".into(), format!("{}:{path}", self.bin.display()));
        env
    }
}
