//! Shared test harness: a temporary directory with `bin/` holding links to the
//! test double under the names of the tools it stands in for.
#![allow(dead_code)]

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;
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

/// A city of the tests: a temporary git repository with an embedded bd store,
/// made as `tests/move_parts.rs` makes its stores. It needs bd 1.3.2 and Dolt
/// 2.6.2 on `PATH`, so the tests that use it are ignored without them.
pub struct RealCity {
    _tmp: TempDir,
    pub path: PathBuf,
    /// `PATH`, `HOME` (the city) and a `BEADS_ACTOR`; no `BEADS_DIR`, which the
    /// program under test sets itself.
    pub env: HashMap<OsString, OsString>,
}

impl RealCity {
    pub fn new() -> RealCity {
        let tmp = tempfile::Builder::new()
            .prefix("weforge-city-")
            .tempdir()
            .expect("temporary directory");
        let path = tmp.path().canonicalize().expect("canonical city path");
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(&path)
                .status()
                .expect("git");
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q", "."]);
        git(&["config", "beads.role", "maintainer"]);
        let env = HashMap::from([
            (
                OsString::from("PATH"),
                std::env::var_os("PATH").unwrap_or_default(),
            ),
            (OsString::from("HOME"), path.clone().into_os_string()),
            (
                OsString::from("BEADS_ACTOR"),
                OsString::from("channel-test"),
            ),
        ]);
        let city = RealCity {
            _tmp: tmp,
            path,
            env,
        };
        // bd 1.3.2 init prints prose even with --json.
        city.run(
            "channel-test",
            &["init", "--prefix", "wf", "--skip-hooks", "--skip-agents"],
        );
        city
    }

    fn run(&self, actor: &str, args: &[&str]) -> String {
        let output = Command::new("bd")
            .args(args)
            .current_dir(&self.path)
            .env_clear()
            .envs(&self.env)
            .env("BEADS_DIR", self.path.join(".beads"))
            .env("BEADS_ACTOR", actor)
            .output()
            .unwrap_or_else(|error| {
                panic!(
                    "bd {args:?} in {} (exists: {}) with PATH {:?}: {error}",
                    self.path.display(),
                    self.path.exists(),
                    self.env.get(&OsString::from("PATH"))
                )
            });
        assert_eq!(
            output.status.code(),
            Some(0),
            "bd {args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// `bd <args> --json` as `actor`, parsed.
    pub fn bd_as(&self, actor: &str, args: &[&str]) -> Value {
        let mut all = args.to_vec();
        all.push("--json");
        serde_json::from_str(&self.run(actor, &all)).expect("bd JSON")
    }

    /// An epic labelled `slug` at `priority`, returning its ID.
    pub fn epic(&self, slug: &str, priority: u32) -> String {
        let priority = priority.to_string();
        let created = self.bd_as(
            "channel-test",
            &[
                "create",
                "--title",
                &format!("Epic of {slug}"),
                "--type",
                "epic",
                "--labels",
                slug,
                "--priority",
                &priority,
            ],
        );
        created["id"].as_str().expect("an ID").to_string()
    }

    /// A comment on `bead` written as `actor`. The text follows `--`, so that
    /// one that begins with a dash ("-1, because ...") is not read as a flag.
    pub fn comment(&self, bead: &str, actor: &str, text: &str) {
        self.run(actor, &["comment", bead, "--", text]);
    }

    pub fn close(&self, bead: &str, reason: &str) {
        self.bd_as("channel-test", &["close", bead, "--reason", reason]);
    }

    pub fn set_status(&self, bead: &str, status: &str) {
        self.bd_as("channel-test", &["update", bead, "--status", status]);
    }
}
