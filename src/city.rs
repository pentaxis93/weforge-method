//! A program's reach into its city: gc and bd calls within one deadline, and
//! the reads of the stores and sessions that more than one program makes.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::capacity::pipeline::Stores;
pub(crate) use crate::capacity::pipeline::text;
use crate::clock::Utc;
use crate::process;
use crate::workflow::{StoreRead, bd, rig_of};

type Env = HashMap<OsString, OsString>;

pub(crate) const CALL_BOUND: Duration = Duration::from_secs(30);

/// The city `given` names, or else `GC_CITY`, as an absolute path; none where
/// neither names one. The same path is passed to gc after changing into it.
pub(crate) fn named(given: Option<PathBuf>, env: &Env) -> Option<PathBuf> {
    given
        .filter(|city| !city.as_os_str().is_empty())
        .or_else(|| env.get(OsStr::new("GC_CITY")).map(PathBuf::from))
        .filter(|city| !city.as_os_str().is_empty())
        .and_then(|city| std::path::absolute(city).ok())
}

#[derive(Clone, Copy)]
pub(crate) struct City<'a> {
    pub(crate) city: &'a Path,
    pub(crate) env: &'a Env,
    pub(crate) deadline: Instant,
}

/// The open, in-progress and blocked beads of every scope, and apart from them
/// the deferred ones and those the store keeps as wisps, which count only as
/// work held and as blockers.
pub(crate) struct Beads {
    pub(crate) all: Vec<Value>,
    pub(crate) stores: Stores,
    /// Each scope's deferred beads, by its rig's name, none for the city's.
    pub(crate) deferred: Vec<(Option<String>, Vec<Value>)>,
    pub(crate) wisps: Vec<Value>,
}

impl Beads {
    /// Every scope's beads that are not closed, deferred ones among them.
    pub(crate) fn rows(&self) -> impl Iterator<Item = (Option<&str>, &Value)> {
        let deferred = self.deferred.iter();
        let deferred =
            deferred.flat_map(|(rig, beads)| beads.iter().map(|bead| (rig.as_deref(), bead)));
        self.stores.rows().chain(deferred)
    }
}

impl City<'_> {
    pub(crate) fn now(&self) -> Result<Utc, String> {
        Utc::now(self.env).map_err(|_| "cannot read the current UTC time".into())
    }

    pub(crate) fn rigs(&self) -> Result<Value, String> {
        let rigs = crate::rigs::listing_or(self.city, || self.json(&["rig", "list", "--json"]))?;
        match rigs["rigs"].is_array() {
            true => Ok(rigs),
            false => Err("gc rig list did not return rigs".into()),
        }
    }

    /// The sessions, read from the city's store: `gc` asks the supervisor where
    /// the controller does not answer, whose rows have no `closed` and whose
    /// word that a list is partial it drops.
    pub(crate) fn sessions(&self) -> Result<Vec<Value>, String> {
        let mut env = self.env.clone();
        env.insert("GC_NO_API".into(), "1".into());
        let local = City { env: &env, ..*self };
        local.json(&["session", "list", "--json"])?["sessions"]
            .as_array()
            .cloned()
            .ok_or_else(|| "gc session list did not return sessions".into())
    }

    pub(crate) fn list(&self, args: &[&str], what: &str) -> Result<Vec<Value>, String> {
        match self.json(args)? {
            Value::Array(rows) => Ok(rows),
            _ => Err(format!("gc bd list did not return {what}")),
        }
    }

    /// The open mail beads, of every recipient or of those `filter` names.
    pub(crate) fn messages(&self, filter: &[&str]) -> Result<Vec<Value>, String> {
        let mut args = vec![
            "bd", "list", "--json", "-n", "0", "--type", "message", "--status", "open",
        ];
        args.extend(filter);
        self.list(&args, "mail beads")
    }

    /// The records of the city's open sessions, as the store lists their beads.
    pub(crate) fn session_records(&self) -> Result<Vec<Value>, String> {
        self.list(
            &[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--type",
                "session",
                "--status",
                "open",
            ],
            "session records",
        )
    }

    /// The open records of the sessions that failed to start.
    pub(crate) fn episodes(&self) -> Result<Vec<Value>, String> {
        self.list(
            &[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--type",
                "startup-health-episode",
                "--status",
                "open",
            ],
            "start-failure records",
        )
    }

    pub(crate) fn open_beads(&self, rigs: &Value) -> Result<Beads, String> {
        let mut beads = Beads {
            all: Vec::new(),
            stores: Stores {
                city: vec![],
                rigs: vec![],
            },
            deferred: Vec::new(),
            wisps: Vec::new(),
        };
        for name in scopes(rigs)? {
            let mut args = bd(name);
            args.extend([
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--exclude-type",
                "session,message",
                "--status",
                "open,in_progress,blocked,deferred",
            ]);
            let (held, rows): (Vec<_>, Vec<_>) = self
                .list(&args, "beads")?
                .into_iter()
                .partition(|bead| bead["ephemeral"] == true || bead["no_history"] == true);
            beads
                .wisps
                .extend(held.into_iter().filter(|bead| bead["status"] != "deferred"));
            let (deferred, rows): (Vec<_>, Vec<_>) = rows
                .into_iter()
                .partition(|bead| bead["status"] == "deferred");
            beads.deferred.push((name.map(str::to_owned), deferred));
            beads.all.extend(rows.iter().cloned());
            match name {
                Some(name) => beads.stores.rigs.push((name.to_owned(), rows)),
                None => beads.stores.city = rows,
            }
        }
        Ok(beads)
    }

    /// Run a child within both its own bound and the time the run has left.
    pub(crate) fn call(
        &self,
        program: &str,
        args: &[OsString],
        input: Option<&[u8]>,
        bound: Duration,
    ) -> Result<String, String> {
        Ok(self.output(program, args, input, &[], bound)?.stdout)
    }

    /// [`Self::call`], with the child's status and both its streams, where an
    /// exit with a status among `allowed` is no failure.
    pub(crate) fn output(
        &self,
        program: &str,
        args: &[OsString],
        input: Option<&[u8]>,
        allowed: &[i32],
        bound: Duration,
    ) -> Result<process::Output, String> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the run's time ran out".into());
        }
        process::run_bounded(
            OsStr::new(program),
            args,
            self.city,
            self.env,
            allowed,
            input,
            bound.min(left),
        )
        .map_err(|error| {
            // A reason is one line: gc's error, and not the warnings before it.
            match (program == "gc" && error.status > 0)
                .then(|| gc_line(&error.output))
                .flatten()
            {
                Some(line) => format!("gc exited {}: {line}", error.status),
                None => error.to_string(),
            }
        })
    }

    pub(crate) fn gc(&self, args: &[&str]) -> Result<String, String> {
        self.gc_within(args, CALL_BOUND)
    }

    pub(crate) fn gc_within(&self, args: &[&str], bound: Duration) -> Result<String, String> {
        let mut full = vec!["--city".into(), self.city.as_os_str().to_owned()];
        full.extend(args.iter().map(OsString::from));
        self.call("gc", &full, None, bound)
    }
}

impl StoreRead for City<'_> {
    fn json(&self, args: &[&str]) -> Result<Value, String> {
        // A store read goes to `bd` itself where the city's files name the
        // store; the rest, and any store they do not name, go through gc.
        let left = self.deadline.saturating_duration_since(Instant::now());
        if let Some(answer) =
            crate::rigs::bd_direct(self.city, self.env, args, CALL_BOUND.min(left))
        {
            return answer;
        }
        serde_json::from_str(&self.gc(args)?).map_err(|_| "gc did not return JSON".into())
    }

    fn show(&self, id: &str, rigs: &Value) -> Result<Value, String> {
        let mut args = bd(rig_of(id, rigs)?.0);
        args.extend(["show", id, "--json"]);
        let value = match self.json(&args)? {
            Value::Array(mut beads) if beads.len() == 1 => beads.remove(0),
            value @ Value::Object(_) => value,
            _ => return Err("gc bd show did not return one bead".into()),
        };
        if value["id"].as_str() != Some(id) {
            return Err("gc bd show returned a different bead".into());
        }
        Ok(value)
    }
}

/// Each store's rig, none for the city's: the city's is read once, for the hq
/// row of the rig list names that same store.
pub(crate) fn scopes(rigs: &Value) -> Result<Vec<Option<&str>>, String> {
    let listing = rigs["rigs"]
        .as_array()
        .ok_or("gc rig list did not return rigs")?;
    let named = listing.iter().filter(|rig| rig["hq"] != true);
    let named = named.map(|rig| text(rig, "name").map(Some).ok_or("rig has no name".into()));
    std::iter::once(Ok(None)).chain(named).collect()
}

/// gc's own last line in `text`: gc writes its warnings before its error.
pub(crate) fn gc_line(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .rfind(|line| line.starts_with("gc ") || line.starts_with("gc:"))
}
