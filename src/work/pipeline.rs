//! Pipeline facts read from the city's and rigs' planning stores.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::charge::is_hand_alias;
use crate::process;
use crate::process::Env;

/// Read each planning scope once, retaining the scopes that answered.
///
/// Where the city's files name its rigs ([`crate::rigs::listing`]), each scope
/// is read by `bd` itself in the scope's own directory, without free text:
/// `gc bd` checks every cached pack checkout before it runs `bd`, which on a
/// loaded machine was most of a minute across the city's scopes, and the
/// card reads no description or note. Otherwise `gc` is asked, as it always
/// was.
pub fn read(city: &Path, env: &Env) -> (Stores, Vec<String>) {
    let mut stores = Stores {
        city: vec![],
        rigs: vec![],
    };
    let mut unreadable = Vec::new();
    if let Some(known) = crate::rigs::listing(city) {
        read_direct(&known, env, &mut stores, &mut unreadable);
        return (stores, unreadable);
    }
    let json = |args: &[&str]| -> Option<Value> {
        serde_json::from_str(&gc(city, env, args).ok()?.stdout).ok()
    };
    match json(&["bd", "list", "--all", "--json", "-n", "0"]).and_then(listing) {
        Some(rows) => stores.city = rows,
        None => unreadable.push("the city".into()),
    }
    let Some(rigs) = json(&["rig", "list", "--json"])
        .and_then(|value| value.get("rigs").and_then(Value::as_array).cloned())
    else {
        unreadable.push("rigs".into());
        return (stores, unreadable);
    };
    let mut seen = HashSet::new();
    for rig in rigs {
        if rig["hq"].as_bool() == Some(true) {
            continue;
        }
        let Some(name) = text(&rig, "name") else {
            if !unreadable.iter().any(|s| s == "rigs") {
                unreadable.push("rigs".into());
            }
            continue;
        };
        if !seen.insert(name.to_owned()) {
            continue;
        }
        match json(&["bd", "--rig", name, "list", "--all", "--json", "-n", "0"]).and_then(listing) {
            Some(rows) => stores.rigs.push((name.to_owned(), rows)),
            None => unreadable.push(name.to_owned()),
        }
    }
    (stores, unreadable)
}

/// Ask `gc` about the city.
pub(super) fn gc(
    city: &Path,
    env: &Env,
    args: &[&str],
) -> Result<process::Output, process::CommandError> {
    let mut full = vec![OsString::from("--city"), city.as_os_str().to_owned()];
    full.extend(args.iter().map(OsString::from));
    process::run_bounded(
        "gc".as_ref(),
        &full,
        city,
        env,
        &[],
        None,
        Duration::from_secs(20),
    )
}

/// Each scope of the rigs `known`, read by `bd` in its own directory.
fn read_direct(known: &Value, env: &Env, stores: &mut Stores, unreadable: &mut Vec<String>) {
    let mut seen = HashSet::new();
    for rig in known["rigs"].as_array().into_iter().flatten() {
        let hq = rig["hq"].as_bool() == Some(true);
        let name = text(rig, "name");
        if !hq && name.is_none_or(|name| !seen.insert(name.to_owned())) {
            if name.is_none() && !unreadable.iter().any(|s| s == "rigs") {
                unreadable.push("rigs".into());
            }
            continue;
        }
        let label = if hq { "the city" } else { name.unwrap_or("") };
        let rows = text(rig, "path")
            .and_then(|path| bd_list_all(Path::new(path), env))
            .and_then(listing);
        match (rows, hq) {
            (Some(rows), true) => stores.city = rows,
            (Some(rows), false) => stores.rigs.push((label.to_owned(), rows)),
            (None, _) => unreadable.push(label.to_owned()),
        }
    }
}

/// Every bead of the scope at `root`, closed ones included.
fn bd_list_all(root: &Path, env: &Env) -> Option<Value> {
    crate::rigs::bd_json(
        root,
        env,
        &["list", "--all", "--brief", "--json", "-n", "0"],
        Duration::from_secs(20),
    )
    .ok()
}

fn listing(value: Value) -> Option<Vec<Value>> {
    match value {
        Value::Array(rows) if rows.iter().all(Value::is_object) => Some(rows),
        _ => None,
    }
}

/// A live workflow root with a convoy is a build occupying its rig.
pub(crate) fn build_workflow(bead: &Value) -> bool {
    let metadata = &bead["metadata"];
    bead["status"] != "closed"
        && metadata["gc.kind"] == "workflow"
        && text(metadata, "gc.input_convoy_id").is_some()
}

pub struct Stores {
    pub city: Vec<Value>,
    pub rigs: Vec<(String, Vec<Value>)>,
}

impl Stores {
    /// Each bead with its rig's name, none for the city's.
    pub fn rows(&self) -> impl Iterator<Item = (Option<&str>, &Value)> {
        let rigs = self.rigs.iter();
        let rigs = rigs.flat_map(|(rig, beads)| beads.iter().map(|bead| (Some(&**rig), bead)));
        self.city.iter().map(|bead| (None, bead)).chain(rigs)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Briefed,
    Brainstorm,
    Queued,
    Plan,
    Build,
}

impl Stage {
    /// The stage name printed by the capacity card and strategy position.
    pub fn name(self) -> &'static str {
        match self {
            Self::Briefed => "briefed",
            Self::Brainstorm => "brainstorm",
            Self::Queued => "queued",
            Self::Plan => "plan",
            Self::Build => "build",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reason {
    Parked,
    Idle,
}

pub struct Line {
    pub slug: String,
    pub priority: u64,
    pub stage: Stage,
    pub note: Option<&'static str>,
    pub parts: (usize, usize),
    pub tasks: Option<(usize, usize)>,
    pub reason: Option<Reason>,
}

#[derive(Default)]
pub struct Running {
    pub builds: usize,
    pub rigs: Vec<String>,
    pub hands: usize,
    pub brainstorms: usize,
}

pub struct Pipeline {
    pub lines: Vec<Line>,
    pub queues: (usize, usize),
    pub running: Running,
    pub unreadable: Vec<String>,
    /// The slugs a blocked step or task is parked under, whatever the line's
    /// stage; the card shows a park only for a line in build.
    pub parked: HashSet<String>,
}

/// Derive card facts without reading stores or deciding what should run.
pub fn pipeline(
    stores: &Stores,
    resolve: &dyn Fn(&Value) -> Result<Option<String>, String>,
) -> Pipeline {
    let scopes: Vec<_> = std::iter::once(Scope::new("the city", &stores.city, true))
        .chain(
            stores
                .rigs
                .iter()
                .map(|(name, rows)| Scope::new(name, rows, false)),
        )
        .collect();
    let mut running = HashSet::new();
    let mut parked = HashSet::new();
    let mut active = HashSet::new();
    let mut rigs = BTreeSet::new();
    let mut unreadable = BTreeSet::new();
    let mut hands = HashSet::new();
    let mut brainstorms = 0;
    for scope in &scopes {
        for bead in scope.rows {
            if has_label(bead, "phase:brainstorm") && bead["status"] == "in_progress" {
                brainstorms += 1;
            }
            // Every hand at work, whatever its charge, counted once by the
            // alias its bead is assigned to; a brainstorm's hand is counted
            // under brainstorms instead.
            if matches!(
                text(bead, "status"),
                Some("open" | "in_progress" | "blocked")
            ) && !has_label(bead, "phase:brainstorm")
                && let Some(hand) = text(bead, "assignee").filter(|alias| is_hand_alias(alias))
            {
                hands.insert(hand);
            }
            let metadata = &bead["metadata"];
            let build = !scope.city && build_workflow(bead);
            let step = bead["status"] == "blocked" && text(metadata, "gc.root_bead_id").is_some();
            // A running root occupies its rig even when its change is unreadable.
            if build {
                rigs.insert(scope.name.to_owned());
            }
            if build || step {
                match resolve(bead) {
                    Ok(Some(slug)) => {
                        if build {
                            running.insert(slug.clone());
                        }
                        if step {
                            parked.insert(slug);
                        }
                    }
                    Ok(None) => {}
                    Err(_) => {
                        unreadable.insert(format!(
                            "{}: a build's feature could not be read",
                            scope.name
                        ));
                        continue;
                    }
                }
            }
            if bead["status"] == "in_progress" {
                active.extend(labels(bead).map(str::to_owned));
            }
            if bead["status"] == "blocked" {
                parked.extend(labels(bead).map(str::to_owned));
            }
        }
    }
    let city = &scopes[0];
    let mut lines = Vec::new();
    for epic in city.rows {
        let Some(slug) = city.line_slug(epic) else {
            continue;
        };
        // A line with every phase closed holds no stage: its epic is open
        // only for its follow-up checks, which are the Mayor's.
        let Some((stage, note)) = stage(city.children(epic)) else {
            continue;
        };
        let parts: Vec<_> = scopes
            .iter()
            .flat_map(|scope| {
                scope
                    .parts
                    .iter()
                    .filter(move |part| {
                        if scope.city {
                            parent(part) == text(epic, "id")
                        } else {
                            has_label(part, slug)
                        }
                    })
                    .map(move |part| (*part, scope.children(part)))
            })
            .collect();
        let part_counts = (
            parts
                .iter()
                .filter(|(p, _)| p["status"] == "closed")
                .count(),
            parts.len(),
        );
        let tasks: Vec<_> = parts
            .iter()
            .filter(|(part, tasks)| {
                parts.len() == 1
                    || (part["status"] == "open"
                        && tasks.iter().any(|task| task["status"] != "open"))
            })
            .flat_map(|(_, tasks)| tasks.iter().copied())
            .collect();
        let task_counts = if parts.len() == 1 || !tasks.is_empty() {
            Some(counts(&tasks))
        } else {
            None
        };
        let reason = if stage == Stage::Build {
            if parked.contains(slug) {
                Some(Reason::Parked)
            } else if !active.contains(slug) && !running.contains(slug) {
                Some(Reason::Idle)
            } else {
                None
            }
        } else {
            None
        };
        lines.push((
            Line {
                slug: slug.to_owned(),
                priority: epic["priority"].as_u64().unwrap(),
                stage,
                note,
                parts: part_counts,
                tasks: task_counts,
                reason,
            },
            text(epic, "created_at").unwrap_or(""),
        ));
    }
    lines.sort_by(|(a, at), (b, bt)| {
        (a.stage, a.priority, at, &a.slug).cmp(&(b.stage, b.priority, bt, &b.slug))
    });
    let lines: Vec<_> = lines.into_iter().map(|(line, _)| line).collect();
    let queues = (
        lines.iter().filter(|l| l.stage == Stage::Briefed).count(),
        lines.iter().filter(|l| l.stage == Stage::Queued).count(),
    );
    Pipeline {
        lines,
        queues,
        running: Running {
            builds: rigs.len(),
            rigs: rigs.into_iter().collect(),
            hands: hands.len(),
            brainstorms,
        },
        unreadable: unreadable.into_iter().collect(),
        parked,
    }
}

/// Relationships stay within one store, indexed once for progress and what is running.
struct Scope<'a> {
    name: &'a str,
    city: bool,
    rows: &'a [Value],
    children: HashMap<&'a str, Vec<&'a Value>>,
    parts: Vec<&'a Value>,
}

impl<'a> Scope<'a> {
    fn new(name: &'a str, rows: &'a [Value], city: bool) -> Self {
        let mut children: HashMap<&str, Vec<&Value>> = HashMap::new();
        for row in rows {
            if let Some(parent) = parent(row) {
                children.entry(parent).or_default().push(row);
            }
        }
        let mut scope = Self {
            name,
            city,
            rows,
            children,
            parts: vec![],
        };
        if city {
            let roots: HashSet<_> = rows
                .iter()
                .filter(|row| scope.line_slug(row).is_some())
                .filter_map(|row| text(row, "id"))
                .collect();
            scope.parts = rows
                .iter()
                .filter(|row| {
                    parent(row).is_some_and(|id| roots.contains(id))
                        && !labels(row).any(|label| label.starts_with("phase:"))
                        && (member(row) || !scope.children(row).is_empty())
                })
                .collect();
        } else {
            scope.parts = rows
                .iter()
                .filter(|row| {
                    row["issue_type"] == "epic"
                        && member(row)
                        && labels(row).any(|label| !label.contains(':'))
                })
                .collect();
        }
        scope
    }

    fn children(&self, bead: &Value) -> &[&'a Value] {
        text(bead, "id")
            .and_then(|id| self.children.get(id))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    fn line_slug(&self, epic: &'a Value) -> Option<&'a str> {
        if epic["issue_type"] != "epic"
            || !matches!(
                text(epic, "status"),
                Some("open" | "in_progress" | "blocked")
            )
            || epic["priority"].as_u64().unwrap_or(4) >= 4
        {
            return None;
        }
        change_epic_slug(epic, self.rows)
    }
}

fn counts(beads: &[&Value]) -> (usize, usize) {
    (
        beads.iter().filter(|b| b["status"] == "closed").count(),
        beads.len(),
    )
}

pub(crate) fn labels(bead: &Value) -> impl Iterator<Item = &str> {
    bead["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// A city's change epic, independently of its status or priority. Parts have
/// a parent; arcs have no phase child. Both are excluded from this identity.
pub fn change_epic_slug<'a>(bead: &'a Value, rows: &[Value]) -> Option<&'a str> {
    if bead["issue_type"] != "epic" || parent(bead).is_some() {
        return None;
    }
    let id = text(bead, "id")?;
    if !rows.iter().any(|child| {
        parent(child) == Some(id) && labels(child).any(|label| label.starts_with("phase:"))
    }) {
        return None;
    }
    change_slug(bead)
}

/// The one label with no colon, which names a change.
pub(crate) fn change_slug(bead: &Value) -> Option<&str> {
    let mut slugs = labels(bead).filter(|label| !label.contains(':'));
    slugs.next().filter(|_| slugs.next().is_none())
}

pub(super) fn has_label(bead: &Value, label: &str) -> bool {
    labels(bead).any(|l| l == label)
}

pub(super) fn member(bead: &Value) -> bool {
    labels(bead).any(|label| label.starts_with("member:"))
}

pub(crate) fn parent(bead: &Value) -> Option<&str> {
    text(bead, "parent").or_else(|| edges(bead, "parent-child").next())
}

/// The beads at the other end of a listed bead's dependencies of one kind.
pub(crate) fn edges<'a>(bead: &'a Value, kind: &'static str) -> impl Iterator<Item = &'a str> {
    let edges = bead["dependencies"].as_array().into_iter().flatten();
    edges
        .filter(move |edge| {
            edge["type"] == kind
                && (edge.get("issue_id").is_none() || edge["issue_id"] == bead["id"])
        })
        .filter_map(|edge| text(edge, "depends_on_id"))
}

pub(crate) fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

fn stage(phases: &[&Value]) -> Option<(Stage, Option<&'static str>)> {
    for (label, active) in [
        ("phase:brainstorm", Stage::Brainstorm),
        ("phase:plan", Stage::Plan),
        ("phase:build", Stage::Build),
    ] {
        if let Some(phase) = phases
            .iter()
            .find(|p| has_label(p, label) && p["status"] != "closed")
        {
            return Some(if phase["status"] == "open" {
                match active {
                    Stage::Brainstorm => (Stage::Briefed, None),
                    Stage::Plan => (Stage::Queued, Some("waits for its plan")),
                    _ => (Stage::Queued, Some("planned, waits to build")),
                }
            } else {
                (active, None)
            });
        }
    }
    None
}
