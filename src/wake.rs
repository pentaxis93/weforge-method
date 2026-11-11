//! loop-in-city: tell the Mayor when work stops, keeping a cursor per order.
//!
//! An order's first run starts at the event head. Later runs hold its state
//! lock while reading events and mailing, and save only through the last
//! successfully handled event. The dedup key survives a crash between a send and a save.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::process;

type Env = HashMap<OsString, OsString>;

// Leave time for saving and exiting before the order's two-minute timeout.
const BUDGET: Duration = Duration::from_secs(100);
const CALL_BOUND: Duration = Duration::from_secs(20);
const LOCK_WAIT: Duration = Duration::from_secs(30);

/// Which order is running.
pub enum Command {
    Closed,
    Crashed,
    Sweep,
}

/// The requested wake and the city it belongs to.
pub struct Args {
    pub command: Command,
    pub city: Option<PathBuf>,
}

enum Fault {
    Refused(String),
    Failed(String),
}

impl From<String> for Fault {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}

#[derive(Default, Deserialize, Serialize)]
struct State {
    last_seq: Option<u64>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    last_mail: HashMap<String, String>,
}

struct Wake<'a> {
    city: &'a Path,
    env: &'a Env,
    deadline: Instant,
}

impl Wake<'_> {
    fn closed(&self, state: &mut State) -> Result<(), String> {
        let Some(after) = state.last_seq else {
            let head = self.gc(&["events", "--seq"])?;
            let seq = head
                .trim()
                .parse::<u64>()
                .map_err(|_| "events --seq did not return a sequence number")?;
            state.last_seq = Some(seq);
            println!("seeded: bead.closed at {seq}");
            return Ok(());
        };
        let events = self.gc(&[
            "events",
            "--watch",
            "--type",
            "bead.closed",
            "--after",
            &after.to_string(),
            "--timeout",
            "5s",
        ])?;
        let mut rigs = None;
        let mut incident = false;
        for line in events.lines().filter(|line| !line.trim().is_empty()) {
            let event: Value =
                serde_json::from_str(line).map_err(|_| "bead.closed event is not JSON")?;
            let seq = event["seq"]
                .as_u64()
                .ok_or("bead.closed event has no sequence number")?;
            if Some(seq) <= state.last_seq {
                continue;
            }
            let payload = event
                .get("payload")
                .ok_or("bead.closed event has no payload")?;
            let bead = payload.get("bead").unwrap_or(payload);
            let metadata = &bead["metadata"];
            let merged = metadata["gc.outcome"] == "pass"
                && metadata["gc.kind"] == "workflow"
                && [
                    "gc.root_bead_id",
                    "gc.drain_control_id",
                    "weforge.publish.caller_root",
                ]
                .iter()
                .all(|key| metadata.get(key).is_none());
            let failed = metadata["gc.outcome"] == "fail"
                && metadata.get("gc.attempt").is_none()
                && (metadata["gc.kind"] == "workflow" || metadata.get("gc.root_bead_id").is_some());
            if merged || failed {
                let listing = match &rigs {
                    Some(listing) => listing,
                    None => rigs.insert(self.json(&["rig", "list", "--json"])?),
                };
                self.closed_incident(bead, seq, merged, listing, state)?;
                incident = true;
            }
            state.last_seq = Some(seq);
        }
        if !incident {
            println!("quiet: nothing stopped");
        }
        Ok(())
    }

    fn json(&self, args: &[&str]) -> Result<Value, String> {
        serde_json::from_str(&self.gc(args)?).map_err(|_| "gc did not return JSON".into())
    }

    fn show(&self, id: &str, rigs: &Value) -> Result<Value, String> {
        let (rig, _) = rig_of(id, rigs)?;
        let value = self.json(&["bd", "--rig", rig, "show", id, "--json"])?;
        let value = match value {
            Value::Array(mut beads) if beads.len() == 1 => beads.remove(0),
            value @ Value::Object(_) => value,
            _ => return Err("gc bd show did not return one bead".into()),
        };
        if value["id"].as_str() != Some(id) {
            return Err("gc bd show returned a different bead".into());
        }
        Ok(value)
    }

    /// Follow item and publish roots to the build without exposing IDs in mail.
    fn build_root(&self, bead: &Value, rigs: &Value) -> Result<Value, String> {
        let mut id = text(&bead["metadata"], "gc.root_bead_id")
            .or_else(|| text(bead, "id"))
            .ok_or("failed bead has no root or ID")?
            .to_owned();
        let mut seen = HashSet::new();
        loop {
            if !seen.insert(id.clone()) {
                return Err("build ancestry contains a cycle".into());
            }
            let root = self.show(&id, rigs)?;
            let metadata = &root["metadata"];
            if let Some(drain) = text(metadata, "gc.drain_control_id") {
                if !seen.insert(drain.to_owned()) {
                    return Err("build ancestry contains a cycle".into());
                }
                let control = self.show(drain, rigs)?;
                id = text(&control["metadata"], "gc.root_bead_id")
                    .ok_or("drain control has no build root")?
                    .to_owned();
            } else if let Some(caller) = text(metadata, "weforge.publish.caller_root") {
                id = caller.to_owned();
            } else {
                return Ok(root);
            }
        }
    }

    fn slug(&self, root: &Value, rigs: &Value) -> Result<Option<String>, String> {
        if let Some(slug) = text(&root["metadata"], "weforge.publish.slug") {
            return Ok(Some(slug.to_owned()));
        }
        let Some(convoy) = text(&root["metadata"], "gc.input_convoy_id") else {
            return Ok(None);
        };
        let (rig, _) = rig_of(convoy, rigs)?;
        let members = self.json(&[
            "bd", "--rig", rig, "dep", "list", convoy, "--type", "tracks", "--json",
        ])?;
        let members = members
            .as_array()
            .ok_or("gc bd dep list did not return a list")?;
        let Some(first) = members.first() else {
            return Ok(None);
        };
        let task = self.show(text(first, "id").ok_or("convoy member has no ID")?, rigs)?;
        let labels = task["labels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|label| !label.is_empty() && !label.starts_with("member:"))
            .collect::<Vec<_>>();
        Ok(match labels[..] {
            [slug] => Some(slug.to_owned()),
            _ => None,
        })
    }

    fn closed_incident(
        &self,
        bead: &Value,
        seq: u64,
        merged: bool,
        rigs: &Value,
        state: &mut State,
    ) -> Result<(), String> {
        let root = if merged {
            bead.clone()
        } else {
            self.build_root(bead, rigs)?
        };
        let id = text(&root, "id").ok_or("build root has no ID")?;
        let (store_rig, rig) = rig_of(id, rigs)?;
        if !merged && let Some(last) = state.last_mail.get(id) {
            let inbox = self.json(&["mail", "inbox", "mayor", "--json"])?;
            let messages = &inbox["messages"];
            if !messages.is_array() && !messages.is_null() {
                return Err("gc mail inbox did not return messages".into());
            }
            if inbox.get("messages").is_none() {
                return Err("gc mail inbox did not return messages".into());
            }
            if messages
                .as_array()
                .into_iter()
                .flatten()
                .any(|message| text(message, "id") == Some(last.as_str()))
            {
                println!("folded: build-failed {rig}");
                return Ok(());
            }
        }
        let case = if merged { "merged" } else { "failed" };
        let slug = self.slug(&root, rigs)?;
        let subject = format!(
            "{}: a build {case} in {rig}",
            slug.as_deref().unwrap_or("wake")
        );
        let mut body = format!(
            "A build {case} in {rig}.\nRead gc --city {} bd --rig {store_rig} list",
            self.city.display()
        );
        if let Some(slug) = slug {
            body.push_str(&format!(" --label {slug}"));
        }
        body.push('.');
        let incident = format!("{id}:{case}:{seq}");
        let digest = self.call("sha256sum", &[], Some(incident.as_bytes()))?;
        let digest = digest.split_whitespace().next().unwrap_or("");
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("sha256sum did not return a SHA-256 digest".into());
        }
        let dedup = format!("weforge.wake.closed.{}", &digest[..12]);
        let sent = self.json(&[
            "mail",
            "send",
            "mayor",
            "--notify",
            "--from",
            "weforge-wake",
            "--dedup",
            &dedup,
            "-s",
            &subject,
            "-m",
            &body,
            "--json",
        ])?;
        let message = text(&sent, "id").ok_or("gc mail send returned no message ID")?;
        state.last_mail.insert(id.to_owned(), message.to_owned());
        println!("mailed: build-{case} {rig}");
        Ok(())
    }

    /// Run a child within both its own bound and the remaining order budget.
    fn call(
        &self,
        program: &str,
        args: &[OsString],
        input: Option<&[u8]>,
    ) -> Result<String, String> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the wake's time ran out".into());
        }
        process::run_bounded(
            OsStr::new(program),
            args,
            self.city,
            self.env,
            &[],
            input,
            CALL_BOUND.min(left),
        )
        .map(|output| output.stdout)
        .map_err(|error| error.to_string())
    }

    fn gc(&self, args: &[&str]) -> Result<String, String> {
        let mut full = vec!["--city".into(), self.city.as_os_str().to_owned()];
        full.extend(args.iter().map(OsString::from));
        self.call("gc", &full, None)
    }

    fn crashed(&self, state: &mut State) -> Result<(), String> {
        let Some(after) = state.last_seq else {
            let head = self.gc(&["events", "--seq"])?;
            let seq = head
                .trim()
                .parse::<u64>()
                .map_err(|_| "events --seq did not return a sequence number")?;
            state.last_seq = Some(seq);
            println!("seeded: session.crashed at {seq}");
            return Ok(());
        };
        let events = self.gc(&[
            "events",
            "--watch",
            "--type",
            "session.crashed",
            "--after",
            &after.to_string(),
            "--timeout",
            "5s",
        ])?;
        let mut mailed = false;
        for line in events.lines().filter(|line| !line.trim().is_empty()) {
            let event: Value =
                serde_json::from_str(line).map_err(|_| "session.crashed event is not JSON")?;
            let seq = event["seq"]
                .as_u64()
                .ok_or("session.crashed event has no sequence number")?;
            if Some(seq) <= state.last_seq {
                continue;
            }
            let name = field(&event, "subject")?;
            let payload = event
                .get("payload")
                .ok_or("session.crashed event has no payload")?;
            let payload = payload.get("bead").unwrap_or(payload);
            let session = field(payload, "session_id")?;
            let template = field(payload, "template")?;
            let rig = template
                .split_once('/')
                .map(|(rig, _)| rig)
                .unwrap_or("the city");
            // Input on stdin keeps the session ID out of every command's arguments.
            let incident = format!("{session}:{seq}");
            let digest = self.call("sha256sum", &[], Some(incident.as_bytes()))?;
            let digest = digest.split_whitespace().next().unwrap_or("");
            if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err("sha256sum did not return a SHA-256 digest".into());
            }
            let dedup = format!("weforge.wake.crashed.{}", &digest[..12]);
            let subject = format!("wake: a session crashed in {rig}");
            let body = format!(
                "{name} crashed.\nRead gc --city {} session list; Gas City restarts a pool's worker and returns its claim.",
                self.city.display()
            );
            self.gc(&[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "weforge-wake",
                "--dedup",
                &dedup,
                "-s",
                &subject,
                "-m",
                &body,
            ])?;
            state.last_seq = Some(seq);
            mailed = true;
            println!("mailed: session-crashed {rig}");
        }
        if !mailed {
            println!("quiet: nothing stopped");
        }
        Ok(())
    }
}

fn text<'a>(value: &'a Value, name: &str) -> Option<&'a str> {
    value
        .get(name)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}

/// Return the store's name for commands and its readable name for mail.
fn rig_of<'a>(id: &str, listing: &'a Value) -> Result<(&'a str, &'a str), String> {
    let prefix = id.split('-').next().unwrap_or(id);
    let rigs = listing["rigs"]
        .as_array()
        .ok_or("gc rig list did not return rigs")?;
    let matches = rigs
        .iter()
        .filter(|rig| rig["prefix"].as_str() == Some(prefix))
        .collect::<Vec<_>>();
    let [rig] = matches[..] else {
        return Err("build prefix does not identify one rig".into());
    };
    let name = text(rig, "name").ok_or("rig has no name")?;
    Ok((
        name,
        if rig["hq"].as_bool() == Some(true) {
            "the city"
        } else {
            name
        },
    ))
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a str, String> {
    value
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("session.crashed event has no {name}"))
}

/// Run a wake: 0 handled or busy, 1 operational failure, 2 invalid arguments.
pub fn run(args: Args, env: &Env) -> i32 {
    match wake(args, env) {
        Ok(()) => 0,
        Err(Fault::Refused(message)) => {
            eprintln!("wake: {message}");
            2
        }
        Err(Fault::Failed(message)) => {
            eprintln!("wake: {message}");
            1
        }
    }
}

fn wake(args: Args, env: &Env) -> Result<(), Fault> {
    let deadline = Instant::now() + BUDGET;
    let city = args
        .city
        .filter(|path| !path.as_os_str().is_empty())
        .or_else(|| {
            env.get(OsStr::new("GC_CITY"))
                .filter(|city| !city.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| Fault::Refused("set GC_CITY or pass --city".into()))?;
    // The same path is passed to gc after changing into the city directory.
    let city =
        std::path::absolute(city).map_err(|error| format!("cannot resolve city path: {error}"))?;
    let dir = env
        .get(OsStr::new("GC_PACK_STATE_DIR"))
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| Fault::Refused("set GC_PACK_STATE_DIR".into()))?;
    let file = match args.command {
        Command::Crashed => "wake-crashed.json",
        Command::Closed => "wake-closed.json",
        Command::Sweep => return Err(Fault::Refused("not yet".into())),
    };
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let path = dir.join(file);
    let Some(_lock) = lock(&dir.join(format!("{file}.lock")))? else {
        println!("busy: another wake holds the state lock");
        return Ok(());
    };
    // The lock remains alive until after the rename, including on a send failure.
    let mut state = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<State>(&bytes).ok())
        .unwrap_or_default();
    let wake = Wake {
        city: &city,
        env,
        deadline,
    };
    let result = match args.command {
        Command::Closed => wake.closed(&mut state),
        Command::Crashed => wake.crashed(&mut state),
        Command::Sweep => unreachable!(),
    };
    if state.last_seq.is_some() {
        let staged = dir.join(format!("{file}.tmp"));
        let save = fs::write(
            &staged,
            serde_json::to_vec(&state).expect("state serializes"),
        )
        .and_then(|()| fs::rename(&staged, &path));
        if let Err(error) = save {
            if let Err(message) = &result {
                eprintln!("wake: {message}");
            }
            return Err(Fault::Failed(format!("cannot save wake state: {error}")));
        }
    }
    result.map_err(Fault::Failed)
}

/// Keep the returned descriptor open for the entire read/mail/write operation.
fn lock(path: &Path) -> Result<Option<File>, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|error| error.to_string())?;
    let deadline = Instant::now() + LOCK_WAIT;
    loop {
        // SAFETY: file owns a live descriptor; flock only changes its lock.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(Some(file));
        }
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::WouldBlock
            && error.kind() != std::io::ErrorKind::Interrupted
        {
            return Err(error.to_string());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(50).min(left));
    }
}
