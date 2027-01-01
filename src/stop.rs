//! Stop a build whole: close its root, its publish helper and its item
//! workflows, sweep what they leave open, and release the tasks the drain had
//! reserved. gc's forced convoy delete closes a root and every bead with its
//! `gc.root_bead_id`, the drain control among them, and leaves the item
//! workflows open and each convoy member reserved to the closed drain; this
//! command retires when the city's gc carries #7944, whose run cancel walks the
//! item workflows.
//!
//! Item workflows are found both from the drain's manifest and by
//! `gc.drain_control_id`, so items created before the manifest names them are
//! closed too. After validation, a command that fails is printed and what it
//! left is named while the rest goes on. Reservations are released only once
//! the build root, every item workflow and everything under them has ended and
//! every listing succeeded; otherwise no reservation is released, and a later
//! run finishes the work by also sweeping under roots an earlier run closed.
//!
//! Exit 0 done, 1 one or more commands failed after closing what could be
//! closed, 2 usage or refused.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::hand::Stop;
use crate::process;

type Env = HashMap<OsString, OsString>;

const RESERVATION: &str = "gc.exclusive_drain_reservation";
const CLOSED_BY_STOP: &str = "Stopped with its build by weforge-stop";

/// What the command was asked for.
pub struct Args {
    /// The build's root bead.
    pub build_root: String,
    /// The rig whose store holds the build, when it is not the root ID's prefix's.
    pub rig: Option<String>,
    /// The city, when `GC_CITY` does not name it.
    pub city: Option<PathBuf>,
}

/// One row of the drain's manifest.
struct Row {
    member: String,
    /// The row's item workflow; `None` while gc has not created it.
    item_root: Option<String>,
}

/// A city, a rig and the directory gc runs in, for the calls to gc.
struct Gc<'a> {
    city: &'a Path,
    rig: Option<String>,
    here: PathBuf,
    env: &'a Env,
}

/// Run the command; the status is its exit code.
pub fn run(args: Args, env: &Env) -> i32 {
    match stop(&args, env) {
        Ok(false) => 0,
        Ok(true) => 1,
        Err(Stop::Refused(message)) => {
            eprintln!("stop: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("stop: {message}");
            1
        }
    }
}

/// The scope named by `root`'s prefix: its name and its rig selector, absent
/// for the city's own store.
pub fn rig_for_root(listing: &Value, root: &str) -> Result<(String, Option<String>), Stop> {
    let prefix = root.split('-').next().unwrap_or(root);
    let matches: Vec<(&str, bool)> = listing["rigs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|rig| rig["prefix"].as_str() == Some(prefix))
        .filter_map(|rig| Some((rig["name"].as_str()?, rig["hq"].as_bool() == Some(true))))
        .collect();
    match matches[..] {
        [(rig, hq)] => Ok((rig.to_string(), (!hq).then(|| rig.to_string()))),
        [] => Err(Stop::Refused(format!("no rig has the prefix {prefix}"))),
        _ => Err(Stop::Refused(format!(
            "several rigs have the prefix {prefix}: {}; pass --rig",
            matches
                .iter()
                .map(|(name, _)| *name)
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

fn stop(args: &Args, env: &Env) -> Result<bool, Stop> {
    let here = std::env::current_dir().map_err(|error| Stop::Failed(error.to_string()))?;
    let city = find_city(args, env)?;
    let mut gc = Gc {
        city: &city,
        rig: None,
        here,
        env,
    };
    gc.rig = match &args.rig {
        Some(rig) => Some(rig.clone()),
        None => gc.rig_of(&args.build_root)?,
    };
    let root_id = args.build_root.as_str();

    let root = gc.show(root_id)?;
    if meta(&root, "gc.kind") != Some("workflow") {
        return Err(Stop::Refused(format!("{root_id} is not a workflow root")));
    }
    let under_root = gc.list(&format!("gc.root_bead_id={root_id}"))?;
    let drain = under_root
        .iter()
        .find(|bead| meta(bead, "gc.kind") == Some("drain"))
        .ok_or_else(|| Stop::Refused(format!("{root_id} has no drain step under it")))?;
    let drain_id = text(drain, "id").to_string();
    let rows = manifest(drain)?;
    let helper = meta(&root, "weforge.publish.helper_root").map(String::from);

    let mut failed = false;
    let mut fail = |what: &str, error: Stop| {
        eprintln!("stop: {what}: {error}");
        failed = true;
    };

    // Every root that ended (closed by this run or already closed before it),
    // roots whose forced delete failed (left open for retry so the sweep does
    // not close a root bare while its steps remain open), and the beads open
    // under roots this run deleted.
    let mut sweep_roots = Vec::new();
    let mut failed_roots = HashSet::new();
    let mut open_before = HashMap::new();

    match gc.close_root(&root, "build-root", &mut open_before) {
        Ok(_) => sweep_roots.push(root_id.to_string()),
        Err(error) => {
            failed_roots.insert(root_id.to_string());
            fail(&format!("build-root {root_id}"), error);
            say(&format!("left: {root_id} build-root: failed to close"));
        }
    }

    if let Some(helper) = &helper {
        match gc
            .show(helper)
            .and_then(|bead| gc.close_root(&bead, "helper-root", &mut open_before))
        {
            Ok(_) => sweep_roots.push(helper.clone()),
            Err(error) => {
                failed_roots.insert(helper.clone());
                fail(&format!("helper-root {helper}"), error);
                say(&format!("left: {helper} helper-root: failed to close"));
            }
        }
    }

    // Item workflows from the manifest (dependant before blocker), plus any
    // item workflow carrying `gc.drain_control_id=<drain_id>` that the manifest
    // does not name yet. Read after closing the build root so a stopped drain
    // can create no further items.
    let mut manifest_items = Vec::new();
    let mut seen_items = HashSet::new();
    for row in rows.iter().rev() {
        if let Some(item_root) = &row.item_root
            && seen_items.insert(item_root.clone())
        {
            manifest_items.push(item_root.clone());
        }
    }
    let mut extra_items = Vec::new();
    let mut members: Vec<String> = rows.iter().map(|row| row.member.clone()).collect();
    match gc.list(&format!("gc.drain_control_id={drain_id}")) {
        Ok(beads) => {
            for bead in beads {
                if meta(&bead, "gc.kind") != Some("workflow") {
                    continue;
                }
                let id = text(&bead, "id");
                if id.is_empty()
                    || id == root_id
                    || helper.as_deref() == Some(id)
                    || !seen_items.insert(id.to_string())
                {
                    continue;
                }
                if let Some(member) = meta(&bead, "gc.drain_member_id")
                    && !members.iter().any(|existing| existing == member)
                {
                    members.push(member.to_string());
                }
                extra_items.push((id.to_string(), bead));
            }
        }
        Err(error) => {
            fail(&format!("drain {drain_id}"), error);
            say(&format!(
                "left: {drain_id} drain: item workflows could not be listed"
            ));
        }
    }

    for item_root in &manifest_items {
        match gc
            .show(item_root)
            .and_then(|bead| gc.close_root(&bead, "item-root", &mut open_before))
        {
            Ok(_) => sweep_roots.push(item_root.clone()),
            Err(error) => {
                failed_roots.insert(item_root.clone());
                fail(&format!("item-root {item_root}"), error);
                say(&format!("left: {item_root} item-root: failed to close"));
            }
        }
    }
    for (item_root, bead) in extra_items.iter().rev() {
        match gc.close_root(bead, "item-root", &mut open_before) {
            Ok(_) => sweep_roots.push(item_root.clone()),
            Err(error) => {
                failed_roots.insert(item_root.clone());
                fail(&format!("item-root {item_root}"), error);
                say(&format!("left: {item_root} item-root: failed to close"));
            }
        }
    }

    failed |= gc.sweep(&drain_id, &sweep_roots, &failed_roots, &open_before);

    if failed {
        say("left: reservations held: not everything ended");
        return Ok(true);
    }

    Ok(gc.release(&drain_id, &members))
}

/// The city: `--city`, else `GC_CITY`.
fn find_city(args: &Args, env: &Env) -> Result<PathBuf, Stop> {
    args.city
        .clone()
        .or_else(|| {
            env.get(OsStr::new("GC_CITY"))
                .filter(|city| !city.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| Stop::Refused("the city is unknown: set GC_CITY or pass --city".into()))
}

/// The drain's rows, in order. A row whose item workflow gc has not created
/// has no `item_root_id`; a row that is past that step must have one.
fn manifest(drain: &Value) -> Result<Vec<Row>, Stop> {
    let text = meta(drain, "gc.drain_manifest.v1")
        .ok_or_else(|| Stop::Failed("the drain records no gc.drain_manifest.v1".into()))?;
    let manifest: Value = serde_json::from_str(text)
        .map_err(|error| Stop::Failed(format!("gc.drain_manifest.v1: {error}")))?;
    manifest["rows"]
        .as_array()
        .ok_or_else(|| Stop::Failed("gc.drain_manifest.v1 has no rows array".into()))?
        .iter()
        .map(|row| {
            let member = row["member_id"]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(String::from)
                .ok_or_else(|| Stop::Failed("a manifest row has no member_id".into()))?;
            let item_root = match &row["item_root_id"] {
                Value::Null => None,
                Value::String(id) if !id.is_empty() => Some(id.clone()),
                _ => {
                    return Err(Stop::Failed(format!(
                        "the manifest row of {member} has an invalid item_root_id"
                    )));
                }
            };
            // A status that is not one of these may precede the item workflow.
            let created = matches!(
                row["status"].as_str(),
                None | Some("root-created" | "wired" | "succeeded")
            );
            if created && item_root.is_none() {
                return Err(Stop::Failed(format!(
                    "the manifest row of {member} has no item_root_id"
                )));
            }
            Ok(Row { member, item_root })
        })
        .collect()
}

/// A metadata value that is a non-empty string.
fn meta<'a>(bead: &'a Value, key: &str) -> Option<&'a str> {
    bead["metadata"][key]
        .as_str()
        .filter(|value| !value.is_empty())
}

fn text<'a>(bead: &'a Value, key: &str) -> &'a str {
    bead[key].as_str().unwrap_or("")
}

/// The session that held a claim on the bead: its name, else its ID, else its
/// assignee.
fn session(bead: &Value) -> Option<&str> {
    meta(bead, "gc.session_name")
        .or_else(|| meta(bead, "gc.session_id"))
        .or(Some(text(bead, "assignee")).filter(|assignee| !assignee.is_empty()))
}

fn say(line: &str) {
    println!("{line}");
    let _ = std::io::stdout().flush();
}

impl Gc<'_> {
    /// Run gc against the city and return what it wrote.
    fn call(&self, rest: &[&str]) -> Result<String, Stop> {
        let mut args = vec![OsString::from("--city"), self.city.into()];
        args.extend(rest.iter().map(OsString::from));
        let output = process::run(OsStr::new("gc"), &args, &self.here, self.env, &[])?;
        Ok(output.stdout)
    }

    fn json(&self, rest: &[&str]) -> Result<Value, Stop> {
        serde_json::from_str(&self.call(rest)?)
            .map_err(|error| Stop::Failed(format!("gc {}: {error}", rest.join(" "))))
    }

    /// `gc bd` in the build's store.
    fn bd(&self, rest: &[&str]) -> Result<String, Stop> {
        let mut args = crate::workflow::bd(self.rig.as_deref());
        args.extend(rest);
        self.call(&args)
    }

    /// The store whose prefix is the root ID's, from the city's rig list.
    fn rig_of(&self, root: &str) -> Result<Option<String>, Stop> {
        let listing = crate::rigs::listing_or(self.city, || self.json(&["rig", "list", "--json"]))?;
        rig_for_root(&listing, root).map(|(_, store)| store)
    }

    /// `bd show <id> --json`, the bead itself.
    fn show(&self, id: &str) -> Result<Value, Stop> {
        let shown = serde_json::from_str::<Value>(&self.bd(&["show", id, "--json"])?)
            .map_err(|error| Stop::Failed(format!("gc bd show {id}: {error}")))?;
        match shown {
            Value::Array(mut beads) if !beads.is_empty() => Ok(beads.remove(0)),
            bead @ Value::Object(_) => Ok(bead),
            _ => Err(Stop::Refused(format!("no bead {id}"))),
        }
    }

    /// Every bead, closed ones too, whose metadata has `field` (`key=value`).
    fn list(&self, field: &str) -> Result<Vec<Value>, Stop> {
        let listed = serde_json::from_str::<Value>(&self.bd(&[
            "list",
            "--all",
            "--json",
            "-n",
            "0",
            "--metadata-field",
            field,
        ])?)
        .map_err(|error| Stop::Failed(format!("gc bd list {field}: {error}")))?;
        Ok(listed.as_array().cloned().unwrap_or_default())
    }

    /// Delete the root's convoy with `--force`, unless it is closed already.
    /// Returns whether it closed the root. The beads under the root that are
    /// not closed are read first and kept in `open_before`, for the delete
    /// closes them and the sweep then finds them closed.
    fn close_root(
        &self,
        root: &Value,
        kind: &str,
        open_before: &mut HashMap<String, Value>,
    ) -> Result<bool, Stop> {
        let id = text(root, "id");
        if text(root, "status") == "closed" {
            say(&format!("left: {id} {kind} already closed"));
            return Ok(false);
        }
        for bead in self.list(&format!("gc.root_bead_id={id}"))? {
            if text(&bead, "status") != "closed" {
                open_before.insert(text(&bead, "id").to_string(), bead);
            }
        }
        let mut args = vec!["convoy"];
        args.extend(
            self.rig
                .as_deref()
                .into_iter()
                .flat_map(|rig| ["--rig", rig]),
        );
        args.extend(["delete", "--force", id]);
        self.call(&args)?;
        say(&format!("closed: {id} {kind}"));
        held(root);
        Ok(true)
    }

    /// Close each bead that is not closed and belongs to the drain or to any
    /// ended root (closed by this run or already closed before it), with its
    /// outcome skipped. A bead that was open before its root's delete and is
    /// closed now was closed by that delete: it is named for its session, and
    /// not closed again. Goes on past errors and returns whether any failed.
    fn sweep(
        &self,
        drain_id: &str,
        roots: &[String],
        failed_roots: &HashSet<String>,
        open_before: &HashMap<String, Value>,
    ) -> bool {
        let mut failed = false;
        let mut fields = vec![format!("gc.drain_control_id={drain_id}")];
        fields.extend(roots.iter().map(|root| format!("gc.root_bead_id={root}")));
        let mut seen = HashSet::new();
        for field in fields {
            let beads = match self.list(&field) {
                Ok(beads) => beads,
                Err(error) => {
                    eprintln!("stop: sweep {field}: {error}");
                    say(&format!("left: {field} swept: could not be listed"));
                    failed = true;
                    continue;
                }
            };
            for bead in beads {
                let id = text(&bead, "id");
                if !seen.insert(id.to_string()) || failed_roots.contains(id) {
                    continue;
                }
                if text(&bead, "status") == "closed" {
                    if let Some(before) = open_before
                        .get(id)
                        .filter(|_| !roots.iter().any(|root| root == id))
                    {
                        held(before);
                    }
                    continue;
                }
                let ended = self
                    .bd(&["update", id, "--set-metadata", "gc.outcome=skipped"])
                    .and_then(|_| self.bd(&["close", id, "--reason", CLOSED_BY_STOP]));
                match ended {
                    Ok(_) => {
                        say(&format!("closed: {id} swept"));
                        held(&bead);
                    }
                    Err(error) => {
                        eprintln!("stop: swept {id}: {error}");
                        say(&format!("left: {id} swept: failed to close"));
                        failed = true;
                    }
                }
            }
        }
        failed
    }

    /// Unset the reservation of each task that names the drain; one that names
    /// another control, or none, is left.
    fn release(&self, drain_id: &str, members: &[String]) -> bool {
        let mut failed = false;
        for member in members {
            let bead = match self.show(member) {
                Ok(bead) => bead,
                Err(error) => {
                    eprintln!("stop: reservation {member}: {error}");
                    say(&format!("left: {member} reservation: failed to read"));
                    failed = true;
                    continue;
                }
            };
            if meta(&bead, RESERVATION) == Some(drain_id) {
                match self.bd(&["update", member, "--unset-metadata", RESERVATION]) {
                    Ok(_) => say(&format!("released: {member} {drain_id}")),
                    Err(error) => {
                        eprintln!("stop: reservation {member}: {error}");
                        say(&format!("left: {member} reservation: failed to release"));
                        failed = true;
                    }
                }
            }
        }
        failed
    }
}

/// Name the session that held a claim on a bead it closed, so that the Mayor
/// reads it in `gc session list`.
fn held(bead: &Value) {
    if let Some(session) = session(bead) {
        say(&format!("session: {session} held {}", text(bead, "id")));
    }
}
