//! First refusal: whether the liaison runs, and the proposal's mail to it.
//!
//! The channel reads whether a liaison runs from Gas City, as the watchdog
//! reads the Mayor's session. A reading that fails is no liaison, and nothing
//! mails a liaison that was not read as running, since a notified mail to a
//! suspended session asks for its start.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::store::CALL_TIMEOUT;
use crate::process::{CommandError, run_bounded};

/// How long the mail may take, as the wake's mail may.
const MAIL_TIMEOUT: Duration = Duration::from_secs(60);

/// The name of the liaison's session, and so its mail address and the author of
/// its comments.
pub(crate) const NAME: &str = "liaison";

/// Whether a liaison runs in the city: `gc --city <city> session list --json`
/// answers a session called `liaison` that is running. A call that fails, is
/// out of time or answers what this cannot read is no liaison.
pub fn running(city: &Path, env: &HashMap<OsString, OsString>, deadline: Option<Instant>) -> bool {
    let mut bound = CALL_TIMEOUT;
    if let Some(deadline) = deadline {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        bound = bound.min(left);
    }
    let args = gc_args(city, &["session", "list", "--json"]);
    let Ok(output) = run_bounded(OsStr::new("gc"), &args, city, env, &[], None, bound) else {
        return false;
    };
    let Ok(listing) = serde_json::from_str::<Value>(&output.stdout) else {
        return false;
    };
    listing
        .get("sessions")
        .and_then(Value::as_array)
        .is_some_and(|rows| crate::standing::running(rows, NAME).is_some())
}

/// Mail the liaison with `--notify`; `dedup` keeps a retry from mailing twice.
/// The error says what went wrong and carries neither the mail's body nor
/// what `gc` printed.
pub fn mail(
    city: &Path,
    env: &HashMap<OsString, OsString>,
    subject: &str,
    body: &str,
    dedup: &str,
) -> Result<(), String> {
    let mut args = gc_args(city, &["mail", "send", NAME, "--notify"]);
    for arg in ["-s", subject, "-m", body, "--dedup", dedup] {
        args.push(arg.into());
    }
    run_bounded(OsStr::new("gc"), &args, city, env, &[], None, MAIL_TIMEOUT)
        .map(|_| ())
        .map_err(|error| failure(&error))
}

fn gc_args(city: &Path, rest: &[&str]) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["--city".into(), city.as_os_str().to_owned()];
    args.extend(rest.iter().map(OsString::from));
    args
}

/// What a failed mail says: the way it failed, never its words.
fn failure(error: &CommandError) -> String {
    match error.status {
        -1 if error.output.starts_with("timed out") => "gc mail send timed out".into(),
        -1 => "gc mail send could not run".into(),
        status => format!("gc mail send exited {status}"),
    }
}
