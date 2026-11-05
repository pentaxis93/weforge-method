//! Move open repository parts between Beads stores using bd 1.3.2.
//!
//! Test hook: `MOVE_PARTS_STOP_AFTER_CREATES=N` exits 1 immediately after the
//! Nth actual destination create. Existing copies do not count; no originals
//! have been closed yet. Unset the variable and rerun to finish the migration.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::process;

/// Anything that stops a move with the message `move-parts: <error>` and status 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveError(pub String);

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MoveError {}

/// One Beads store, reached through `bd` with that store's `BEADS_DIR` only.
pub struct Store {
    pub path: PathBuf,
    env: HashMap<OsString, OsString>,
}

impl Store {
    pub fn new(path: &Path) -> Result<Store, MoveError> {
        let resolved = fs::canonicalize(path)
            .ok()
            .filter(|resolved| resolved.is_dir())
            .ok_or_else(|| {
                MoveError(format!(
                    "Beads directory does not exist: {}",
                    path.display()
                ))
            })?;
        let mut env: HashMap<OsString, OsString> = std::env::vars_os().collect();
        for key in [
            "BEADS_DIR",
            "BEADS_DOLT_SERVER_MODE",
            "BEADS_DOLT_SERVER_PORT",
        ] {
            env.remove(OsStr::new(key));
        }
        env.insert("BEADS_DIR".into(), resolved.clone().into_os_string());
        Ok(Store {
            path: resolved,
            env,
        })
    }

    /// Run `bd <args> --json` in the store's parent, whatever its status.
    fn output(&self, args: &[&str]) -> Result<process::Output, MoveError> {
        let mut full: Vec<OsString> = args.iter().map(OsString::from).collect();
        full.push("--json".into());
        let cwd = self.path.parent().unwrap_or(Path::new("."));
        // Every nonzero status is reported with bd's own message by `json`.
        let allowed: Vec<i32> = (1..=255).collect();
        process::run(OsStr::new("bd"), &full, cwd, &self.env, &allowed)
            .map_err(|error| MoveError(error.output))
    }

    /// The JSON `bd <args>` printed, `None` when it printed nothing; a failed
    /// bd is an error carrying its own message.
    fn json(&self, args: &[&str], output: process::Output) -> Result<Option<Value>, MoveError> {
        if output.status != 0 {
            return Err(MoveError(format!(
                "{}: bd {}: {}",
                self.path.display(),
                args.iter().take(2).copied().collect::<Vec<_>>().join(" "),
                detail(&output)
            )));
        }
        if output.stdout.trim().is_empty() {
            return Ok(None);
        }
        serde_json::from_str(&output.stdout)
            .map(Some)
            .map_err(|error| MoveError(error.to_string()))
    }

    /// Run `bd <args> --json` in the store's parent; `None` when it prints nothing.
    pub fn bd(&self, args: &[&str]) -> Result<Option<Value>, MoveError> {
        let output = self.output(args)?;
        self.json(args, output)
    }

    /// Every bead of the store, listed read-only where the store allows it.
    pub fn all(&self) -> Result<Vec<Value>, MoveError> {
        // No default row limit or hidden bead classes: incoming edges matter too.
        let list = [
            "list",
            "--all",
            "--limit",
            "0",
            "--include-infra",
            "--include-ephemeral",
            "--include-gates",
            "--include-templates",
        ];
        // Read-only, so that a dry run writes nothing. A proxied store refuses
        // that by design and is listed without it; any other failure stops here.
        let readonly = [&list[..], &["--readonly"]].concat();
        let output = self.output(&readonly)?;
        let rows = if refuses_readonly(&output) {
            self.bd(&list)?
        } else {
            self.json(&readonly, output)?
        };
        match rows {
            Some(Value::Array(rows)) => Ok(rows),
            _ => Ok(vec![]),
        }
    }
}

/// The `code` in bd's refusal of `--readonly` on a proxied store.
const PROXIED_READONLY_REFUSED: &str = "proxy.readonly.unsupported";

/// What bd said on failing: its stderr, else its stdout.
fn detail(output: &process::Output) -> &str {
    if output.stderr.trim().is_empty() {
        output.stdout.trim()
    } else {
        output.stderr.trim()
    }
}

/// Whether bd failed because the store is proxied and refuses `--readonly`. bd
/// says so as a JSON object with a `code`; its words are not matched.
fn refuses_readonly(output: &process::Output) -> bool {
    output.status != 0
        && serde_json::from_str::<Value>(detail(output)).is_ok_and(|said| {
            said.get("code").and_then(Value::as_str) == Some(PROXIED_READONLY_REFUSED)
        })
}

type Edge = (String, String, String);

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or("")
}

fn parent(row: &Value) -> Option<&str> {
    row.get("parent")
        .and_then(Value::as_str)
        .filter(|parent| !parent.is_empty())
}

fn labels(row: &Value) -> Vec<&str> {
    row.get("labels")
        .and_then(Value::as_array)
        .map(|labels| labels.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

fn id(row: &Value) -> Result<&str, MoveError> {
    row.get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| MoveError("bead without an id".into()))
}

/// bd list's dependencies are raw directed records, unlike bd show's.
fn edges(rows: &[Value]) -> BTreeSet<Edge> {
    rows.iter()
        .filter_map(|row| row.get("dependencies").and_then(Value::as_array))
        .flatten()
        .map(|edge| {
            (
                text(edge, "issue_id").to_string(),
                text(edge, "depends_on_id").to_string(),
                text(edge, "type").to_string(),
            )
        })
        .collect()
}

/// The destination bead each original was copied to; `Err` on an ambiguous marker.
fn copies_for(
    originals: &BTreeSet<String>,
    destination: &[Value],
) -> Result<HashMap<String, String>, String> {
    let mut copies = HashMap::new();
    for original in originals {
        let marker = format!("migrated-from: {original}");
        let matches: Vec<&Value> = destination
            .iter()
            .filter(|row| text(row, "description").lines().any(|line| line == marker))
            .collect();
        if matches.len() > 1 {
            return Err(format!("Multiple destination beads hold {marker}"));
        }
        if let Some(found) = matches.first() {
            copies.insert(original.clone(), text(found, "id").to_string());
        }
    }
    Ok(copies)
}

fn string_of(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

/// Move the member's open parts, with their open tasks, from `source` to
/// `target`. Returns the exit status: 0 done, 2 refused.
pub fn move_parts(
    source: &Store,
    target: &Store,
    member: &str,
    dry_run: bool,
    stop_after: usize,
) -> Result<i32, MoveError> {
    if source.path == target.path {
        println!("Refusing move: source and destination are the same store");
        return Ok(2);
    }
    let rows = source.all()?;
    let originals: HashMap<&str, &Value> = rows
        .iter()
        .map(|row| id(row).map(|id| (id, row)))
        .collect::<Result<_, _>>()?;
    let label = format!("member:{member}");
    let mut member_parts: Vec<&Value> = rows
        .iter()
        .filter(|row| text(row, "issue_type") == "epic" && labels(row).contains(&label.as_str()))
        .collect();
    member_parts.sort_by_key(|row| text(row, "id"));
    let parts: Vec<&Value> = member_parts
        .iter()
        .copied()
        .filter(|row| matches!(text(row, "status"), "open" | "in_progress"))
        .collect();
    let mut ordered: Vec<&Value> = Vec::new();
    for part in &parts {
        ordered.push(part);
        let mut tasks: Vec<&Value> = rows
            .iter()
            .filter(|row| parent(row) == Some(text(part, "id")) && text(row, "status") != "closed")
            .collect();
        tasks.sort_by_key(|row| text(row, "id"));
        ordered.extend(tasks);
    }
    let moving: BTreeSet<String> = ordered.iter().map(|row| text(row, "id").into()).collect();
    let part_ids: BTreeSet<String> = parts.iter().map(|row| text(row, "id").into()).collect();
    let mut annotations: BTreeMap<&str, BTreeSet<String>> = moving
        .iter()
        .map(|bead| (bead.as_str(), BTreeSet::new()))
        .collect();
    let mut internal: BTreeSet<Edge> = BTreeSet::new();
    let mut refused: Vec<&Edge> = Vec::new();

    // Classify both directions before any write, across every selected part.
    let all_edges = edges(&rows);
    for edge in &all_edges {
        let (dependent, dependency, kind) = edge;
        let dependent_in = moving.contains(dependent);
        let dependency_in = moving.contains(dependency);
        if !dependent_in && !dependency_in {
            continue;
        }
        let original_parent = |bead: &str| originals.get(bead).and_then(|row| parent(row));
        if dependent_in && dependency_in {
            // Task parents are installed by create --parent. Keep other internal edges.
            if !(kind == "parent-child" && original_parent(dependent) == Some(dependency)) {
                internal.insert(edge.clone());
            }
            continue;
        }
        let (inside, outside) = if dependent_in {
            (dependent, dependency)
        } else {
            (dependency, dependent)
        };
        if kind == "parent-child"
            && part_ids.contains(dependent)
            && original_parent(dependent) == Some(dependency)
        {
            continue;
        }
        if originals
            .get(outside.as_str())
            .is_some_and(|row| text(row, "status") == "closed")
        {
            continue;
        }
        if kind == "blocks" {
            refused.push(edge);
        } else if let Some(notes) = annotations.get_mut(inside.as_str()) {
            notes.insert(format!("{kind}: {outside}"));
        }
    }
    if !refused.is_empty() {
        for (dependent, dependency, kind) in refused {
            println!("Refusing edge: {dependent} --{kind}--> {dependency}");
        }
        return Ok(2);
    }

    let recovering: Vec<&Value> = member_parts
        .iter()
        .copied()
        .filter(|row| {
            text(row, "status") == "closed"
                && text(row, "close_reason").starts_with("migrated-to: ")
                && parent(row).is_some()
        })
        .collect();
    if ordered.is_empty() && recovering.is_empty() {
        println!("Nothing to move.");
        return Ok(0);
    }
    let destination = target.all()?;
    let mut wanted = moving.clone();
    wanted.extend(recovering.iter().map(|row| text(row, "id").to_string()));
    let mut copies = match copies_for(&wanted, &destination) {
        Ok(copies) => copies,
        Err(error) => {
            println!("Refusing move: {error}");
            return Ok(2);
        }
    };
    // A crash may have closed a part just before appending its epic's note.
    let completed: Vec<&Value> = recovering
        .iter()
        .copied()
        .filter(|row| {
            copies
                .get(text(row, "id"))
                .is_some_and(|copy| text(row, "close_reason") == format!("migrated-to: {copy}"))
        })
        .collect();
    if dry_run {
        for row in &ordered {
            println!("Would move {}: {}", text(row, "id"), text(row, "title"));
        }
        for part in &completed {
            println!("Would check epic note for {}", text(part, "id"));
        }
        if ordered.is_empty() && completed.is_empty() {
            println!("Nothing to move.");
        }
        return Ok(0);
    }

    let mut creates = 0;
    for row in &ordered {
        let old = text(row, "id");
        if copies.contains_key(old) {
            continue;
        }
        let mut lines = vec![format!("migrated-from: {old}")];
        lines.extend(annotations[old].iter().cloned());
        let mut description = text(row, "description").to_string();
        if !description.is_empty() {
            description.push('\n');
        }
        description.push_str(&lines.join("\n"));
        let priority = string_of(row.get("priority"));
        let joined = labels(row).join(",");
        let external_ref = text(row, "external_ref");
        let copied_parent =
            if part_ids.contains(old) {
                None
            } else {
                let parent_id = parent(row).unwrap_or("");
                Some(copies.get(parent_id).cloned().ok_or_else(|| {
                    MoveError(format!("{old}: no copy of its parent {parent_id}"))
                })?)
            };
        let mut args = vec![
            "create",
            "--title",
            text(row, "title"),
            "--type",
            text(row, "issue_type"),
            "--description",
            &description,
            "--priority",
            &priority,
            "--status",
            "open",
            "--assignee",
            "",
            "--no-inherit-labels",
        ];
        if !joined.is_empty() {
            args.extend(["--labels", &joined]);
        }
        if !external_ref.is_empty() {
            args.extend(["--external-ref", external_ref]);
        }
        if let Some(copied_parent) = &copied_parent {
            args.extend(["--parent", copied_parent]);
        }
        let created = target
            .bd(&args)?
            .ok_or_else(|| MoveError("bd create printed nothing".into()))?;
        copies.insert(old.to_string(), text(&created, "id").to_string());
        creates += 1;
        if creates == stop_after {
            return Err(MoveError(format!(
                "Test hook: stopped after {creates} creates"
            )));
        }
    }

    let mut existing_edges = edges(&destination);
    for (dependent, dependency, kind) in &internal {
        let edge = (
            copies[dependent].clone(),
            copies[dependency].clone(),
            kind.clone(),
        );
        if !existing_edges.contains(&edge) {
            target.bd(&["dep", "add", &edge.0, &edge.1, "--type", kind])?;
            existing_edges.insert(edge);
        }
    }

    // All copies and edges exist. Force permits internal blockers (including a
    // part blocking its task) while retaining the required tasks-first order.
    let tasks_then_parts = ordered
        .iter()
        .filter(|row| !part_ids.contains(text(row, "id")))
        .chain(parts.iter());
    for row in tasks_then_parts {
        let old = text(row, "id");
        source.bd(&[
            "close",
            old,
            "--force",
            "--reason",
            &format!("migrated-to: {}", copies[old]),
        ])?;
        println!("{old} -> {}", copies[old]);
    }
    let mut notes: HashMap<String, String> = HashMap::new();
    for part in parts.iter().chain(completed.iter()) {
        let Some(epic_id) = parent(part) else {
            continue;
        };
        let epic = originals
            .get(epic_id)
            .ok_or_else(|| MoveError(format!("{epic_id}: epic not found")))?;
        let note = format!(
            "{member}: part moved to the rig's scope as {}",
            copies[text(part, "id")]
        );
        let current = notes
            .entry(epic_id.to_string())
            .or_insert_with(|| text(epic, "notes").to_string());
        if !current.lines().any(|line| line == note) {
            source.bd(&["update", epic_id, "--append-notes", &note])?;
            current.push('\n');
            current.push_str(&note);
        }
    }
    if ordered.is_empty() && completed.is_empty() {
        println!("Nothing to move.");
    }
    Ok(0)
}
