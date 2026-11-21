//! `weforge-benchmark counts`: how many times each measured `gc` command loads
//! the city's config.
//!
//! Each measured command runs once with `GC_LOAD_COUNT=1`, which makes a `gc`
//! built with the carried series write one line to standard error as it
//! exits, `gc: config loads: <n>`. The count is that `<n>`; a command that
//! exited without writing such a line (a `gc` without the switch, or a command
//! that stopped before it could) is `unknown`, never zero. A command that could
//! not be started, or was killed by a signal, stops the run: exit 1.
//!
//! One line on standard output for each count, `<what> <n>`.
//!
//! Exit 0 counted; 1 a command could not run; 2 refused, before any call.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::close::{Env, call, real, say};
use crate::hand::Stop;

/// The switch that makes `gc` report its config loads when it exits.
const SWITCH: &str = "GC_LOAD_COUNT";

/// The prefix of the line `gc` writes to standard error under the switch.
const LINE: &str = "gc: config loads: ";

/// What the command was asked for.
pub struct Args {
    pub city: PathBuf,
    /// The bead `gc bd show` reads.
    pub bead: String,
    /// Count the bd processes each hook's tree starts.
    pub hook: bool,
    /// Count the supervisor's bd children over this many ticks.
    pub ticks: Option<u32>,
}

/// The measured commands, as the name each count is printed under and the
/// arguments after `gc --city <city>`.
fn measured(bead: &str) -> Vec<(&'static str, Vec<String>)> {
    let words = |words: &[&str]| words.iter().map(|word| word.to_string()).collect();
    vec![
        ("bd-show", words(&["bd", "show", bead])),
        ("mail-check", words(&["mail", "check"])),
        ("nudge-drain", words(&["nudge", "drain"])),
        ("events", words(&["events", "--seq"])),
    ]
}

/// The count in a command's standard error: the last load line it wrote.
fn load_count(stderr: &str) -> Option<u64> {
    stderr
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix(LINE))
        .and_then(|n| n.trim().parse().ok())
}

pub fn run(args: Args, env: &Env) -> i32 {
    match count(&args, env) {
        Ok(()) => 0,
        Err(Stop::Refused(message)) => {
            eprintln!("counts: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("counts: {message}");
            1
        }
    }
}

fn count(args: &Args, env: &Env) -> Result<(), Stop> {
    // Every refusal comes before the first call.
    if args.bead.trim().is_empty() {
        return Err(Stop::Refused("the bead is blank".into()));
    }
    if args.hook {
        return Err(Stop::Refused(
            "--hook needs the process ledger and the benchmark's session, which are not built yet"
                .into(),
        ));
    }
    if args.ticks.is_some() {
        return Err(Stop::Refused(
            "--ticks needs the process ledger, which is not built yet".into(),
        ));
    }
    // `gc` runs in the city, so a relative path would be resolved from inside it.
    let city = real(&std::path::absolute(&args.city).unwrap_or_else(|_| args.city.clone()));
    let mut env = env.clone();
    env.insert(SWITCH.into(), "1".into());
    // A command that exits non-zero has still written its line.
    let any_status: Vec<i32> = (1..=255).collect();
    for (what, rest) in measured(&args.bead) {
        let mut argv: Vec<OsString> = vec!["--city".into(), city.as_os_str().to_owned()];
        argv.extend(rest.iter().map(OsString::from));
        let output = call(&env, &city, "gc", &argv, &any_status)?;
        match load_count(&output.stderr) {
            Some(n) => say(&format!("{what} {n}")),
            None => say(&format!("{what} unknown")),
        }
    }
    Ok(())
}
