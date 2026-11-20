//! An order's outcome, as Gas City reads it.
//!
//! gc names a file for each order run in `GC_ORDER_OUTCOME_FILE`. A run that
//! exits 0 may leave one JSON object there, `{"outcome", "reason", "scopes":
//! [{"scope", "reason"}]}`, to say that it skipped or only partly did its work.
//! Upstream rejects a scope with any other field and decodes a malformed file as
//! an unknown outcome (gascity `internal/orders/exec_outcome.go`), and reads the
//! file only from a run that exits 0. This module is the only writer of it.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::PathBuf;

use serde_json::{Value, json};

type Env = HashMap<OsString, OsString>;

const VARIABLE: &str = "GC_ORDER_OUTCOME_FILE";

/// What a run declares: nothing of it was done, or some of it was not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Skipped,
    Partial,
}

impl Outcome {
    fn name(self) -> &'static str {
        match self {
            Outcome::Skipped => "skipped",
            Outcome::Partial => "partial",
        }
    }
}

/// The file gc named for this run, or `None` for a run by hand.
pub fn file(env: &Env) -> Option<PathBuf> {
    env.get(OsStr::new(VARIABLE))
        .filter(|file| !file.is_empty())
        .map(PathBuf::from)
}

/// Declare `outcome` for the run, naming `scopes` as `(scope, reason)` pairs.
/// Where gc named no file this does nothing.
pub fn declare(
    env: &Env,
    outcome: Outcome,
    reason: &str,
    scopes: &[(String, String)],
) -> io::Result<()> {
    let Some(file) = file(env) else {
        return Ok(());
    };
    let scopes: Vec<Value> = scopes
        .iter()
        .map(|(scope, reason)| json!({"scope": scope, "reason": reason}))
        .collect();
    let declaration = json!({"outcome": outcome.name(), "reason": reason, "scopes": scopes});
    fs::write(file, declaration.to_string() + "\n")
}
