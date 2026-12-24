//! What a bead waits for: the keys that say so, and `weforge-wait record`,
//! which writes them. This module names the keys and alone reads and writes
//! them.
//!
//! `weforge.wait.for` says what of other beads a bead waits for beyond its
//! blocking edges, which bd holds within one scope and until a close alone:
//! `none`, or entries `<bead>:merged` and `<bead>:closed`. `--for` and
//! `--for-none` record it ([`Scopes::order`]). Each writer replaces it whole,
//! and a value that does not fit is an error to [`waits_for`], never read as no
//! order.
//!
//! `weforge.wait.on` says that the hand holding a bead waits on its `owner` or
//! on the `liaison`. `--on` writes it, `--off` removes it, and neither touches
//! another key or the bead's status. Their lines: `recorded: weforge.wait.on`,
//! `removed: weforge.wait.on`, and `level: <bead>`.
//!
//! Exit 0 done or level; 1 a command failed; 2 refused, before any write.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::close::{Env, argv, call, find_city, say, text};
use crate::hand::Stop;
use crate::workflow::{self, rig_of};

pub const FOR: &str = "weforge.wait.for";
pub const ON: &str = "weforge.wait.on";

/// The key a close writes on a bead whose work it merged.
pub const MERGED_COMMIT: &str = "weforge.close.merged_commit";

/// Whom the hand that holds a bead waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    Owner,
    Liaison,
}

impl On {
    /// `owner` or `liaison`.
    pub fn parse(text: &str) -> Result<On, String> {
        match text {
            "owner" => Ok(On::Owner),
            "liaison" => Ok(On::Liaison),
            _ => Err(format!("{text:?} is not owner or liaison")),
        }
    }

    fn word(self) -> &'static str {
        match self {
            On::Owner => "owner",
            On::Liaison => "liaison",
        }
    }
}

/// One bead a bead waits for, and whether that bead's merge is enough.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub bead: String,
    pub merged: bool,
}

impl Entry {
    /// `<bead>:merged` or `<bead>:closed`.
    pub fn parse(text: &str) -> Result<Entry, String> {
        match text.rsplit_once(':') {
            Some((bead, until @ ("merged" | "closed")))
                if !bead.is_empty() && !bead.contains([' ', ':']) =>
            {
                Ok(Entry {
                    bead: bead.to_string(),
                    merged: until == "merged",
                })
            }
            _ => Err(format!("{text:?} is not <bead>:merged or <bead>:closed")),
        }
    }
}

/// The entries of `weforge.wait.for`. `None` where the bead has no such key;
/// `Some` of no entries where it says `none`.
pub fn waits_for(bead: &Value) -> Result<Option<Vec<Entry>>, String> {
    match bead["metadata"].get(FOR) {
        None => Ok(None),
        Some(value) => match value.as_str() {
            Some("none") => Ok(Some(Vec::new())),
            Some(value) => value
                .split(' ')
                .map(Entry::parse)
                .collect::<Result<_, _>>()
                .map(Some),
            None => Err("it is not text".into()),
        },
    }
}

/// Whom the hand that holds `bead` waits on: `None` where the key is absent or
/// is neither word.
pub fn waits_on(bead: &Value) -> Option<On> {
    On::parse(bead["metadata"][ON].as_str()?).ok()
}

/// Whether `value` is a full commit: 40 lowercase hexadecimal digits, or 64.
pub fn is_commit(value: &str) -> bool {
    matches!(value.len(), 40 | 64)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// What `--for` and `--for-none` were asked for.
pub struct OrderArgs {
    pub bead: String,
    /// The `--for` values as given; none of them is `--for-none`.
    pub waits: Vec<String>,
    pub city: Option<PathBuf>,
}

/// What `--on` and `--off` were asked for.
pub struct OnArgs {
    pub bead: String,
    /// Whom the hand waits on; `None` is `--off`.
    pub on: Option<On>,
    pub city: Option<PathBuf>,
}

/// Write what a bead waits for; the status is its exit code.
pub fn run_order(args: OrderArgs, env: &Env) -> i32 {
    status(order(&args, env))
}

/// Write or remove whom the hand waits on; the status is its exit code.
pub fn run_on(args: OnArgs, env: &Env) -> i32 {
    status(mark(&args, env))
}

fn status(run: Result<(), Stop>) -> i32 {
    match run {
        Ok(()) => 0,
        Err(Stop::Refused(message)) => {
            eprintln!("wait: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("wait: {message}");
            1
        }
    }
}

/// The bead as `gc bd show` gives it; one the store does not hold is refused.
fn shown_bead(env: &Env, here: &Path, city: Option<&Path>, id: &str) -> Result<Value, Stop> {
    let shown = gc(env, here, city, &argv!["bd", "show", id, "--json"])?;
    match serde_json::from_str::<Value>(&shown) {
        Ok(Value::Array(mut beads)) if !beads.is_empty() => Ok(beads.remove(0)),
        Ok(bead @ Value::Object(_)) => Ok(bead),
        Ok(_) => Err(Stop::Refused(format!("no bead {id}"))),
        Err(error) => Err(Stop::Failed(format!("gc bd show {id}: {error}"))),
    }
}

fn mark(args: &OnArgs, env: &Env) -> Result<(), Stop> {
    if args.bead.trim().is_empty() {
        return Err(Stop::Refused("the bead is blank".into()));
    }
    let here = std::env::current_dir()
        .map_err(|error| Stop::Failed(format!("the working directory: {error}")))?;
    let bead = shown_bead(env, &here, args.city.as_deref(), &args.bead)?;
    let held = waits_on(&bead);
    let key = bead["metadata"].get(ON);
    if key.is_some() && held.is_none() {
        eprintln!("wait: {ON} is read as absent: it is not owner or liaison");
    }
    let update = match args.on {
        Some(on) => (held != Some(on)).then(|| {
            let set = format!("{ON}={}", on.word());
            (
                argv!["bd", "update", &args.bead, "--set-metadata", set],
                "recorded",
            )
        }),
        // A value that reads as absent is still a key to remove.
        None => key.map(|_| {
            (
                argv!["bd", "update", &args.bead, "--unset-metadata", ON],
                "removed",
            )
        }),
    };
    let Some((update, done)) = update else {
        say(&format!("level: {}", args.bead));
        return Ok(());
    };
    gc(env, &here, args.city.as_deref(), &update)?;
    say(&format!("{done}: {ON}"));
    Ok(())
}

fn order(args: &OrderArgs, env: &Env) -> Result<(), Stop> {
    let entries: Vec<Entry> = args
        .waits
        .iter()
        .map(|entry| Entry::parse(entry))
        .collect::<Result<_, _>>()
        .map_err(Stop::Refused)?;
    let here = std::env::current_dir()
        .map_err(|error| Stop::Failed(format!("the working directory: {error}")))?;
    let city = here.join(find_city(args.city.clone(), env)?);
    Scopes::open(env, &here, city)?.order(&args.bead, &entries)
}

/// The city's planning stores, one for each scope, each bead read once.
pub struct Scopes<'a> {
    env: &'a Env,
    here: &'a Path,
    city: PathBuf,
    rigs: Value,
    read: HashMap<String, Value>,
}

impl<'a> Scopes<'a> {
    /// The stores of the rigs that `rigs`, as `gc rig list --json` gives
    /// them, lists.
    pub fn new(env: &'a Env, here: &'a Path, city: PathBuf, rigs: Value) -> Self {
        Scopes {
            env,
            here,
            city,
            rigs,
            read: HashMap::new(),
        }
    }

    pub fn open(env: &'a Env, here: &'a Path, city: PathBuf) -> Result<Self, Stop> {
        let rigs = crate::rigs::listing_or(&city, || {
            let listed = gc(env, here, Some(&city), &argv!["rig", "list", "--json"])?;
            serde_json::from_str(&listed)
                .map_err(|error| Stop::Failed(format!("gc rig list: {error}")))
        })?;
        Ok(Scopes::new(env, here, city, rigs))
    }

    /// The rig whose store holds `bead`, `None` for the city's.
    fn scope(&self, bead: &str) -> Result<Option<String>, Stop> {
        rig_of(bead, &self.rigs)
            .map(|(store, _)| store.map(String::from))
            .map_err(|_| Stop::Refused(format!("no scope has the prefix of {bead}")))
    }

    fn bd(&self, bead: &str, rest: &[&str]) -> Result<String, Stop> {
        let store = self.scope(bead)?;
        let mut args = workflow::bd(store.as_deref());
        args.extend(rest);
        let args: Vec<OsString> = args.into_iter().map(OsString::from).collect();
        gc(self.env, self.here, Some(&self.city), &args)
    }

    /// The bead `id`, as `bd show` gives it.
    fn show(&mut self, id: &str) -> Result<Value, Stop> {
        if let Some(bead) = self.read.get(id) {
            return Ok(bead.clone());
        }
        let shown = self.bd(id, &["show", id, "--json"])?;
        let bead = match serde_json::from_str::<Value>(&shown) {
            Ok(Value::Array(mut beads)) if !beads.is_empty() => beads.remove(0),
            Ok(bead @ Value::Object(_)) => bead,
            Ok(_) => return Err(Stop::Failed(format!("the store returned no bead {id}"))),
            Err(error) => return Err(Stop::Failed(format!("gc bd show {id}: {error}"))),
        };
        // bd also answers for a part of an ID, which no record may hold.
        if text(&bead, "id") != Some(id) {
            return Err(Stop::Failed(format!("the store returned no bead {id}")));
        }
        self.read.insert(id.to_string(), bead.clone());
        Ok(bead)
    }

    /// A bead the caller names: one the store does not return is refused.
    fn named(&mut self, id: &str) -> Result<Value, Stop> {
        self.scope(id)?;
        self.show(id)
            .map_err(|error| Stop::Refused(format!("the store does not return {id}: {error}")))
    }

    /// Record that `bead` waits for `entries`. A wait for a close in the bead's
    /// own scope is bd's blocking edge; every other one is kept in the key,
    /// which is written last and always, so that a bead without it has no order
    /// on record. An edge is never removed, since nothing shows who made it. A
    /// bead that no store returns is refused before any write.
    pub fn order(&mut self, bead: &str, entries: &[Entry]) -> Result<(), Stop> {
        let held = self.named(bead)?;
        let scope = self.scope(bead)?;
        let mut kept = Vec::new();
        let mut linked = Vec::new();
        for entry in entries {
            let on = entry.bead.as_str();
            self.named(on)?;
            if on == bead {
                return Err(Stop::Refused(format!("{bead} cannot wait for itself")));
            }
            if entry.merged {
                kept.push(format!("{on}:merged"));
            } else if self.scope(on)? != scope {
                kept.push(format!("{on}:closed"));
            } else if !held["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|edge| edge["dependency_type"] == "blocks" && edge["id"] == on)
            {
                linked.push(on);
            }
        }
        for on in linked {
            self.bd(bead, &["dep", "add", bead, on])?;
            say(&format!("linked: {on}"));
        }
        let value = if kept.is_empty() {
            "none".to_string()
        } else {
            kept.join(" ")
        };
        self.bd(
            bead,
            &["update", bead, "--set-metadata", &format!("{FOR}={value}")],
        )?;
        say(&format!("recorded: {FOR}"));
        Ok(())
    }
}

/// `gc [--city <city>] <rest...>`, standard output.
fn gc(env: &Env, here: &Path, city: Option<&Path>, rest: &[OsString]) -> Result<String, Stop> {
    let mut args = Vec::new();
    if let Some(city) = city {
        args.extend(argv!["--city", city]);
    }
    args.extend(rest.iter().cloned());
    Ok(call(env, here, "gc", &args, &[])?.stdout)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_hand_s_wait_reads_as_owner_or_liaison() {
        let on = |value: Value| waits_on(&json!({"metadata": {ON: value}}));
        assert_eq!(on(json!("owner")), Some(On::Owner));
        assert_eq!(on(json!("liaison")), Some(On::Liaison));
        assert_eq!(waits_on(&json!({"metadata": {}})), None);
        for value in [
            json!(""),
            json!("Owner"),
            json!("owner liaison"),
            json!("mayor"),
            json!(1),
        ] {
            assert_eq!(on(value.clone()), None, "{value}");
        }
    }

    #[test]
    fn an_order_is_read_from_its_key_and_one_that_does_not_fit_is_an_error() {
        let ordered = |value: Value| waits_for(&json!({"metadata": {FOR: value}}));
        let entry = |bead: &str, merged| Entry {
            bead: bead.into(),
            merged,
        };
        assert_eq!(waits_for(&json!({"metadata": {}})), Ok(None));
        assert_eq!(ordered(json!("none")), Ok(Some(Vec::new())));
        assert_eq!(
            ordered(json!("a-1:merged b-2.3:closed")),
            Ok(Some(vec![entry("a-1", true), entry("b-2.3", false)]))
        );
        for value in ["", "a-1", "a-1:done", ":merged", "a-1:merged  b-2:closed"] {
            assert!(ordered(json!(value)).is_err(), "{value:?}");
        }
        assert!(ordered(json!(3)).is_err());
    }
}
