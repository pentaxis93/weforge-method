//! The patrol: read every waiting proposal on its forge and act on what the
//! forge says.
//!
//! An open proposal waits. A merged one is closed with `weforge-close build`
//! where a build made it, and mailed; a declined one is mailed. A proposal the
//! patrol cannot read, an owner who cannot merge and a close that fails at
//! three runs in a row are each mailed once, for as long as the case holds.
//! The mail always goes out before the write that would stop it, so that a run
//! cut short is repeated by the next. Outside the record the patrol keeps only
//! when each wait was last read, which orders the reading, and how many runs
//! in a row a close has failed; a lost file costs the order and delays that
//! mail.
//!
//! Exit 0 done; 1 something failed, after every other wait was read; 2 no city.

use std::collections::{BTreeMap, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::clock::Utc;
use crate::state;
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};
use crate::wait::{self, Record};
use crate::wake::{MAYOR, Wake, lock};
use crate::workflow::{self, StoreRead};

type Env = HashMap<OsString, OsString>;

/// The run's limit, within the order's own: it allows one close.
const BUDGET: Duration = Duration::from_secs(210);
/// What must be left to begin a wait, and to begin a close.
const READ_ROOM: Duration = Duration::from_secs(30);
const CLOSE_ROOM: Duration = Duration::from_secs(150);
/// What a close leaves for the mail that follows it.
const AFTER_CLOSE: Duration = Duration::from_secs(30);
const FORGE_BOUND: Duration = Duration::from_secs(30);
const LOCK_WAIT: Duration = Duration::from_secs(5);
/// A shorter limit than [`BUDGET`], in seconds, for a city that sets one.
const LIMIT: &str = "WEFORGE_WAKE_WAITS_SECONDS";
const STATE: &str = "wake-waits.json";
/// What a mail calls a feature whose slug cannot be read.
const UNNAMED: &str = "an unnamed feature";
/// How many runs in a row a close fails before it is mailed.
const FAILED_RUNS: u32 = 3;

/// What the patrol keeps outside the records, each by the wait's bead.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// When the wait was last read.
    read: BTreeMap<String, String>,
    /// The runs in a row at which its close has failed.
    failed: BTreeMap<String, u32>,
}

/// One wait as the stores list it.
struct Waiting {
    store: Option<String>,
    rig: String,
    id: String,
    bead: Value,
}

/// What became of a wait in this run.
enum Turn {
    Read,
    /// Its close needs more time than the run has left.
    Later,
}

/// Run the patrol; the status is its exit code.
pub fn run(city: Option<PathBuf>, env: &Env) -> i32 {
    let city = city.or_else(|| {
        env.get(OsStr::new("GC_CITY"))
            .filter(|city| !city.is_empty())
            .map(PathBuf::from)
    });
    let Some(Ok(city)) = city.map(std::path::absolute) else {
        eprintln!("waits: set GC_CITY or pass --city");
        return 2;
    };
    if city_ready(&city, env) == Readiness::NotYet {
        return skip_for_start("waits", env);
    }
    let limit = env
        .get(OsStr::new(LIMIT))
        .and_then(|value| value.to_str()?.parse().ok())
        .map_or(BUDGET, |seconds| Duration::from_secs(seconds).min(BUDGET));
    let patrol = Patrol {
        wake: Wake {
            city: &city,
            env,
            deadline: Instant::now() + limit,
        },
        limit,
    };
    match patrol.round() {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(message) => {
            eprintln!("waits: {message}");
            1
        }
    }
}

struct Patrol<'a> {
    wake: Wake<'a>,
    limit: Duration,
}

impl Patrol<'_> {
    fn left(&self) -> Duration {
        self.wake.deadline.saturating_duration_since(Instant::now())
    }

    /// Whether `room`, or half of a limit too short to hold it, is left.
    fn has(&self, room: Duration) -> bool {
        self.left() >= room.min(self.limit / 2)
    }

    /// One run over the waits; `false` where any part of it failed.
    fn round(&self) -> Result<bool, String> {
        let dir = state::city_dir(self.wake.city);
        fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        let Some(_lock) = lock(&dir.join(format!("{STATE}.lock")), LOCK_WAIT)? else {
            println!("busy: another patrol holds the state lock");
            return Ok(true);
        };
        let path = dir.join(STATE);
        let mut kept: Kept = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let rigs = crate::rigs::listing_or(self.wake.city, || {
            self.wake.json(&["rig", "list", "--json"])
        })?;
        let (mut waits, mut whole) = self.list(&rigs)?;
        if whole {
            let listed = |id: &String| waits.iter().any(|wait| &wait.id == id);
            kept.read.retain(|id, _| listed(id));
            kept.failed.retain(|id, _| listed(id));
        }
        waits.sort_by(|a, b| (kept.read.get(&a.id), &a.id).cmp(&(kept.read.get(&b.id), &b.id)));
        let mut owners = HashMap::new();
        for waiting in &waits {
            if !self.has(READ_ROOM) {
                println!("stopped: limit; the waits not reached are read first next run");
                break;
            }
            match self.turn(waiting, &rigs, &mut owners, &mut kept.failed) {
                Ok(Turn::Later) => continue,
                Ok(Turn::Read) => println!("read: {}", waiting.id),
                Err(reason) => {
                    println!("failed: {}: {reason}", waiting.id);
                    whole = false;
                }
            }
            let now = Utc::now(self.wake.env).map_err(|_| "cannot read the current UTC time")?;
            kept.read.insert(waiting.id.clone(), now.to_string());
            let staged = path.with_extension("json.tmp");
            fs::write(
                &staged,
                serde_json::to_vec(&kept).expect("the state serializes"),
            )
            .and_then(|()| fs::rename(&staged, &path))
            .map_err(|error| format!("cannot save the patrol's state: {error}"))?;
        }
        Ok(whole)
    }

    /// The beads that carry a wait's record in every store, and whether every
    /// store answered.
    fn list(&self, rigs: &Value) -> Result<(Vec<Waiting>, bool), String> {
        let mut waits = Vec::new();
        let mut whole = true;
        for rig in rigs["rigs"]
            .as_array()
            .ok_or("gc rig list did not return rigs")?
        {
            let name = rig["name"].as_str().ok_or("rig has no name")?;
            let hq = rig["hq"].as_bool() == Some(true);
            let store = (!hq).then_some(name);
            let mut args = workflow::bd(store);
            args.extend([
                "list",
                "--all",
                "--has-metadata-key",
                wait::PROPOSAL,
                "--json",
                "-n",
                "0",
            ]);
            let rig = if hq { "the city" } else { name };
            match self.wake.json(&args) {
                Ok(Value::Array(beads)) => {
                    waits.extend(beads.into_iter().filter_map(|bead| {
                        Some(Waiting {
                            store: store.map(String::from),
                            rig: rig.to_string(),
                            id: bead["id"].as_str()?.to_string(),
                            bead,
                        })
                    }));
                }
                other => {
                    let reason = other
                        .err()
                        .unwrap_or_else(|| "bd list did not return a list".into());
                    println!("skipped: the waits of {rig}: {reason}");
                    whole = false;
                }
            }
        }
        Ok((waits, whole))
    }

    fn forge(&self, repository: &str, rest: &[&str]) -> Result<Value, String> {
        let mut args: Vec<OsString> = vec!["--repo".into(), repository.into()];
        args.extend(rest.iter().map(OsString::from));
        let output = self.wake.call("weforge-forge", &args, None, FORGE_BOUND)?;
        serde_json::from_str(&output).map_err(|_| "weforge-forge did not return JSON".into())
    }

    /// Read one wait's proposal and act on it.
    fn turn(
        &self,
        waiting: &Waiting,
        rigs: &Value,
        owners: &mut HashMap<String, Option<String>>,
        failed: &mut BTreeMap<String, u32>,
    ) -> Result<Turn, String> {
        let record = Record::read(&waiting.bead);
        let Some(proposal) = record.proposal.clone() else {
            return Ok(Turn::Read);
        };
        // A merge that left the part open has been told; the Mayor settles it.
        if record.merged.is_some() {
            return Ok(Turn::Read);
        }
        let mut at = At {
            patrol: self,
            waiting,
            rigs,
            proposal: &proposal,
            record: &record,
            reported: record.reported.clone(),
            failed,
        };
        let repository = record.repository.as_deref().and_then(|path| path.to_str());
        let state = repository
            .and_then(|repository| self.forge(repository, &["state", &proposal]).ok())
            .filter(|state| {
                matches!(
                    state["status"].as_str(),
                    Some("open" | "merged" | "archived")
                )
            });
        let (Some(repository), Some(state)) = (repository, state) else {
            // A read the run's own end cut short says nothing of the forge.
            if self.left().is_zero() {
                return Ok(Turn::Later);
            }
            at.report(
                "unreadable",
                "Proposal cannot be read",
                "The forge gives no state for it, so it is not being watched. Read why; where the proposal is gone for good, settle it as one declined with nothing said.",
            )?;
            return Ok(Turn::Read);
        };
        at.clear("unreadable")?;
        match state["status"].as_str() {
            Some("open") => {
                if record.declined.is_some() {
                    at.update(&[], &[wait::DECLINED])?;
                }
                let merge = owners
                    .entry(repository.to_string())
                    .or_insert_with(|| {
                        let answer = self
                            .forge(repository, &["default-branch", "--owner"])
                            .ok()?;
                        answer["owner"]["merge"].as_str().map(String::from)
                    })
                    .clone();
                match merge.as_deref() {
                    Some("ok") => at.clear("cannot-merge")?,
                    None | Some("unread") => {}
                    Some(_) => at.report(
                        "cannot-merge",
                        "Its owner cannot merge",
                        "It waits on an owner who cannot merge it. gc doctor names the repository and what it lacks.",
                    )?,
                }
            }
            Some("archived") => {
                at.clear("cannot-merge")?;
                if record.declined.is_none() {
                    at.tell(
                        "declined",
                        "archived",
                        "Proposal declined",
                        "It was closed unmerged, and nothing is removed. Read what its owner wrote there: where that does not say what they want, hold the feature and ask for their word.",
                    )?;
                    let now = self.now()?;
                    at.update(&[(wait::DECLINED, now)], &[])?;
                }
            }
            _ => return at.merged(state["merged_commit"].as_str()),
        }
        Ok(Turn::Read)
    }

    fn now(&self) -> Result<String, String> {
        Utc::now(self.wake.env)
            .map(|now| now.to_string())
            .map_err(|_| "cannot read the current UTC time".into())
    }
}

/// One wait being acted on.
struct At<'a> {
    patrol: &'a Patrol<'a>,
    waiting: &'a Waiting,
    rigs: &'a Value,
    proposal: &'a str,
    record: &'a Record,
    /// The cases reported, as this run has left them.
    reported: Vec<String>,
    failed: &'a mut BTreeMap<String, u32>,
}

impl At<'_> {
    /// The change's slug: the build's where a build made the proposal. A root
    /// that cannot be read costs the mail its name, never the mail.
    fn slug(&self) -> String {
        let wake = &self.patrol.wake;
        let built = match &self.record.build {
            Some(build) => wake
                .show(build, self.rigs)
                .and_then(|root| workflow::slug(wake, &root, self.rigs)),
            None => workflow::slug(wake, &self.waiting.bead, self.rigs),
        };
        if let Ok(Some(slug)) = built {
            return slug;
        }
        let labels: Vec<&str> = self.waiting.bead["labels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|label| !label.contains(':'))
            .collect();
        match labels[..] {
            [label] => label.to_string(),
            _ => UNNAMED.into(),
        }
    }

    /// Mail the Mayor of `case`, keyed by the proposal, the case and `what` it
    /// reports, so that a repeat is one mail while the first is open.
    fn tell(&self, case: &str, what: &str, headline: &str, rest: &str) -> Result<(), String> {
        let wake = &self.patrol.wake;
        let slug = self.slug();
        let rig = &self.waiting.rig;
        let identity = format!("{}\n{case}\n{what}", self.proposal);
        let key = wake.sweep_key(&format!("waits.{case}"), &identity)?;
        let subject = format!("{headline}: {slug} in {rig}");
        let mut list = workflow::bd(self.waiting.store.as_deref()).join(" ");
        list.push_str(" list --all");
        match slug.as_str() {
            UNNAMED => list.push_str(&format!(" --has-metadata-key {}", wait::PROPOSAL)),
            slug => list.push_str(&format!(" --label {slug}")),
        }
        let body = format!(
            "This is the proposal of {slug} in {rig}, {}.\n{rest}\nRead gc --city {} {list}.",
            self.proposal,
            wake.city.display()
        );
        let sent = wake.send(MAYOR, &key, &subject, &body)?;
        let label = format!("waits {case} {slug}");
        wake.follow(&sent, &label)?;
        println!("mailed: {label}");
        Ok(())
    }

    /// Write and remove keys of the wait's bead.
    fn update(&self, set: &[(&str, String)], unset: &[&str]) -> Result<(), String> {
        let args: Vec<String> = wait::update_args(&self.waiting.id, set, unset)
            .into_iter()
            .skip(1)
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let mut full = workflow::bd(self.waiting.store.as_deref());
        full.extend(args.iter().map(String::as_str));
        self.patrol.wake.gc(&full)?;
        let id = &self.waiting.id;
        for (key, _) in set {
            println!("recorded: {id} {key}");
        }
        for key in unset {
            println!("removed: {id} {key}");
        }
        Ok(())
    }

    fn holds(&self, case: &str) -> bool {
        self.reported
            .iter()
            .any(|held| held.split_once('@').map(|(name, _)| name) == Some(case))
    }

    /// Mail a case that stops the watch, once for as long as it holds.
    fn report(&mut self, case: &str, headline: &str, rest: &str) -> Result<(), String> {
        if self.holds(case) {
            return Ok(());
        }
        self.tell(case, "", headline, rest)?;
        self.reported.push(format!("{case}@{}", self.patrol.now()?));
        self.update(&[(wait::REPORTED, self.reported.join(" "))], &[])
    }

    /// Forget a case that no longer holds, so that its return is mailed.
    fn clear(&mut self, case: &str) -> Result<(), String> {
        if !self.holds(case) {
            return Ok(());
        }
        self.reported
            .retain(|held| held.split_once('@').map(|(name, _)| name) != Some(case));
        if self.reported.is_empty() {
            self.update(&[], &[wait::REPORTED])
        } else {
            self.update(&[(wait::REPORTED, self.reported.join(" "))], &[])
        }
    }

    /// Act on a proposal the forge reads merged.
    fn merged(&mut self, commit: Option<&str>) -> Result<Turn, String> {
        let commit = commit
            .filter(|commit| wait::is_commit(commit))
            .ok_or("the forge names no merge commit")?;
        let Some(build) = self.record.build.clone() else {
            // No build made it, so there is nothing to close; the record is
            // the Mayor's to remove.
            self.report(
                "merged",
                "Merged by its owner",
                "Its owner merged it. No build made it, so nothing was closed: close what the merge completes, sling what is next, and remove the wait's record.",
            )?;
            return Ok(Turn::Read);
        };
        let patrol = self.patrol;
        if !patrol.has(CLOSE_ROOM) {
            return Ok(Turn::Later);
        }
        let args: Vec<OsString> = vec![
            "--city".into(),
            patrol.wake.city.into(),
            "build".into(),
            build.into(),
        ];
        let bound = patrol.left().saturating_sub(AFTER_CLOSE);
        let bound = if bound.is_zero() {
            patrol.left()
        } else {
            bound
        };
        let close = patrol.wake.call("weforge-close", &args, None, bound);
        let part = patrol.wake.show(&self.waiting.id, self.rigs)?;
        if part["status"] == "closed" {
            println!("closed: {}", self.waiting.id);
            self.tell(
                "merged",
                commit,
                "Merged by its owner",
                "Its owner merged it, and the part is closed. Close what the merge completes and sling what is next.",
            )?;
            self.remove(&part)?;
            return Ok(Turn::Read);
        }
        match close {
            Ok(lines) => {
                // The close's own words for a part it leaves to a round.
                let marked = format!("part {} weforge.close.merged_commit", self.waiting.id);
                let left_open = lines.lines().any(|line| {
                    ["recorded: ", "gone: "]
                        .iter()
                        .any(|verb| line.strip_prefix(verb) == Some(marked.as_str()))
                });
                self.failed.remove(&self.waiting.id);
                self.clear("close-failed")?;
                if left_open {
                    self.tell(
                        "merged-unsettled",
                        commit,
                        "Merged with work left out",
                        "Its owner merged it, and a round's work is not in the merge, so the part stays open. Settle that work, then remove the wait's record.",
                    )?;
                    self.update(&[(wait::MERGED, commit.to_string())], &[])?;
                }
            }
            Err(reason) => {
                println!("failed: close of {}: {reason}", self.waiting.id);
                let runs = self.failed.entry(self.waiting.id.clone()).or_default();
                *runs = runs.saturating_add(1);
                if *runs >= FAILED_RUNS {
                    self.report(
                        "close-failed",
                        "Close failed at an owner's merge",
                        "Its owner merged it, and gc weforge-method close build has failed at three runs in a row. The patrol runs it again every run; read why on the wake-waits order's output.",
                    )?;
                }
            }
        }
        Ok(Turn::Read)
    }

    /// End the wait: every key of the record that the bead holds.
    fn remove(&self, bead: &Value) -> Result<(), String> {
        let held: Vec<&str> = [
            wait::PROPOSAL,
            wait::REPOSITORY,
            wait::SINCE,
            wait::BUILD,
            wait::HEADS,
            wait::DECLINED,
            wait::READ,
            wait::MERGED,
            wait::REPORTED,
            wait::UNANSWERED,
        ]
        .into_iter()
        .filter(|key| bead["metadata"].get(key).is_some())
        .collect();
        self.update(&[], &held)
    }
}
