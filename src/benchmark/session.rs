//! `weforge-benchmark session`: the benchmark's session, the identity a reading
//! runs its hook pair under, so that it never runs under a real session's.
//!
//! The session is one bead in the city's store, made once, of type `session`
//! and labelled `gc:session`, in a state of its own, `benchmark-fixture`, which
//! Gas City's reconciler does not know. The reconciler skips a bead whose
//! unknown state it has already seen and escalated, and writes nothing to it, so
//! the bead is set so: `unknown_state_value` is that state, and
//! `unknown_state_first_seen` and `unknown_state_escalated_at` are both the
//! creation time (it writes nothing only when all three are present). The bead
//! has no `template`, so no agent starts from it, and its alias, `benchmark`,
//! must match no agent or named session the city configures: `session create`
//! reads that from `gc config show`, the configuration with the packs' and the
//! rigs' agents merged in, and refuses before it makes the bead. That identity
//! rests on the reconciler skipping a state it does not know, so a Gas City bump
//! repeats the scratch proof beside the counts (`docs/delivery.md`).
//!
//! `session create --city <dir>` makes the bead and keeps its ID in
//! `<pack state>/benchmark/session`; with the file present it makes nothing, and
//! checks that the bead is still there (a gone bead is refused, never remade).
//! `session env --city <dir>` prints the variables a hook pair runs under, one
//! `NAME=value` a line: `GC_SESSION_ID`, `GC_ALIAS` and `GC_SESSION_NAME`.
//!
//! Exit 0 done; 1 a command could not run; 2 refused, and nothing is made.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::clock::Utc;
use crate::close::{Env, call, call_json, real, say};
use crate::hand::Stop;
use crate::state;

/// The session's alias and name.
pub const ALIAS: &str = "benchmark";

/// The state the bead is made in: one Gas City's reconciler does not know.
pub const STATE: &str = "benchmark-fixture";

/// What the command was asked for.
pub enum Action {
    Create,
    Env,
}

pub struct Args {
    pub city: PathBuf,
    pub action: Action,
}

pub fn run(args: Args, env: &Env) -> i32 {
    let result = match args.action {
        Action::Create => create(&args.city, env),
        Action::Env => print_env(&args.city),
    };
    match result {
        Ok(()) => 0,
        Err(Stop::Refused(message)) => {
            eprintln!("session: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("session: {message}");
            1
        }
    }
}

/// `gc` runs in the city, so a relative path would be resolved from inside it.
fn city_of(city: &Path) -> PathBuf {
    real(&std::path::absolute(city).unwrap_or_else(|_| city.to_path_buf()))
}

/// The file that keeps the bead's ID.
fn kept(city: &Path) -> PathBuf {
    state::city_dir(city).join("benchmark").join("session")
}

/// The bead's ID as the file keeps it, if the file is there.
fn kept_id(city: &Path) -> Result<Option<String>, Stop> {
    match fs::read_to_string(kept(city)) {
        Ok(text) => Ok(Some(text.trim().to_string()).filter(|id| !id.is_empty())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Stop::Failed(format!("{}: {error}", kept(city).display()))),
    }
}

/// Whether the city's resolved configuration names an agent, or a named
/// session, called `benchmark`. The city's `city.toml` alone does not say: a
/// city takes its agents from the packs and rigs it imports, so the answer is
/// `gc config show`'s, which prints the configuration after those are merged.
/// A named session's name is its `name`, or its `template` when it has none.
fn names_the_alias(city: &Path, env: &Env) -> Result<bool, Stop> {
    let argv: Vec<OsString> = ["--city"]
        .iter()
        .map(OsString::from)
        .chain([city.as_os_str().to_owned()])
        .chain(["config", "show"].iter().map(OsString::from))
        .collect();
    let output = call(env, city, "gc", &argv, &[])?;
    let config: toml::Table = output.stdout.parse().map_err(|error| {
        Stop::Failed(format!(
            "`gc config show` did not print a configuration to read: {error}"
        ))
    })?;
    let named = |table: &str, keys: &[&str]| {
        config
            .get(table)
            .and_then(toml::Value::as_array)
            .is_some_and(|list| {
                list.iter().any(|entry| {
                    keys.iter()
                        .find_map(|key| entry.get(*key).and_then(toml::Value::as_str))
                        == Some(ALIAS)
                })
            })
    };
    Ok(named("agent", &["name"]) || named("named_session", &["name", "template"]))
}

fn create(city: &Path, env: &Env) -> Result<(), Stop> {
    let city = city_of(city);
    // The alias refusal comes before any bead is made.
    if names_the_alias(&city, env)? {
        return Err(Stop::Refused(format!(
            "the city's configuration names an agent or a named session `{ALIAS}`, which the benchmark's session would answer for"
        )));
    }
    if kept_id(&city)?.is_some() {
        // Made already: nothing is made again; the bead must still be there.
        let id = check(&city, env)?;
        say(&format!("session {id}"));
        return Ok(());
    }
    let now = Utc::now(env)
        .map_err(|error| Stop::Failed(error.to_string()))?
        .to_string();
    let metadata = json!({
        "alias": ALIAS,
        "session_name": ALIAS,
        "state": STATE,
        "unknown_state_value": STATE,
        "unknown_state_first_seen": now,
        "unknown_state_escalated_at": now,
    });
    let argv: Vec<OsString> = [
        "create",
        "--json",
        "-t",
        "session",
        "--labels",
        "gc:session",
        "--priority",
        "1",
        "--title",
        "the benchmark's session",
        "--metadata",
        &metadata.to_string(),
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let created = call_json(&super::in_store(env, &city), &city, "bd", &argv)?;
    let id = bead_of(&created)
        .and_then(|bead| bead.get("id")?.as_str())
        .filter(|id| !id.is_empty())
        .ok_or_else(|| Stop::Failed("bd create answered with no bead ID".into()))?
        .to_string();
    let file = kept(&city);
    let write = || -> std::io::Result<()> {
        fs::create_dir_all(file.parent().expect("a file in a directory"))?;
        fs::write(&file, format!("{id}\n"))
    };
    write().map_err(|error| {
        Stop::Failed(format!(
            "the session bead was made but its ID could not be kept in {}: {error}",
            file.display()
        ))
    })?;
    say(&format!("session {id}"));
    Ok(())
}

/// The bead of a `bd ... --json` answer, which is the bead or a list of one.
fn bead_of(answer: &Value) -> Option<&Value> {
    match answer {
        Value::Array(list) => list.first(),
        other => Some(other),
    }
}

/// Before a reading runs: the session is the city's, the bead is open and in
/// its own state still. Returns the bead's ID; refuses otherwise.
pub fn check(city: &Path, env: &Env) -> Result<String, Stop> {
    let city = city_of(city);
    let id = kept_id(&city)?.ok_or_else(|| {
        Stop::Refused(format!(
            "the benchmark's session is not made in this city: run `session create --city {}`",
            city.display()
        ))
    })?;
    let argv: Vec<OsString> = ["show", &id, "--json"].iter().map(OsString::from).collect();
    let output = call(&super::in_store(env, &city), &city, "bd", &argv, &[])?;
    let shown: Value = serde_json::from_str(&output.stdout)
        .map_err(|error| Stop::Failed(format!("bd show: {error}")))?;
    let bead = bead_of(&shown).ok_or_else(|| gone(&id, "bd show answered with no bead"))?;
    let status = bead.get("status").and_then(Value::as_str).unwrap_or("");
    if status != "open" {
        return Err(gone(&id, &format!("it is {status}")));
    }
    let state = bead
        .get("metadata")
        .and_then(|metadata| metadata.get("state"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if state != STATE {
        return Err(gone(&id, &format!("its state is `{state}`, not `{STATE}`")));
    }
    Ok(id)
}

/// The refusal for a bead that is not the benchmark's session any more.
fn gone(id: &str, why: &str) -> Stop {
    Stop::Refused(format!(
        "the benchmark's session bead {id} cannot be used: {why}; it is not made again here"
    ))
}

/// The variables a hook pair runs under, for `id`'s session.
pub fn variables(id: &str) -> [(&'static str, String); 3] {
    [
        ("GC_SESSION_ID", id.to_string()),
        ("GC_ALIAS", ALIAS.to_string()),
        ("GC_SESSION_NAME", ALIAS.to_string()),
    ]
}

fn print_env(city: &Path) -> Result<(), Stop> {
    let city = city_of(city);
    let id = kept_id(&city)?.ok_or_else(|| {
        Stop::Refused(format!(
            "the benchmark's session is not made in this city: run `session create --city {}`",
            city.display()
        ))
    })?;
    for (name, value) in variables(&id) {
        say(&format!("{name}={value}"));
    }
    Ok(())
}
