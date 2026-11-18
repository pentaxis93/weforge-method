//! Name a hand's session and start Remote Control, then become the provider's
//! program. See `weforge_method::launch`.
//!
//! This program has no argument parser: every argument after the program is
//! the program's own, and a parser would take Claude's flags for its own.

use std::collections::HashMap;
use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let env: HashMap<OsString, OsString> = std::env::vars_os().collect();
    let status = weforge_method::launch::run(args, &env);
    ExitCode::from(u8::try_from(status).unwrap_or(1))
}
