//! Pipeline facts read from the city's and rigs' planning stores.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::Env;
use crate::charge::is_hand_alias;
use crate::process;
use crate::wait::Record;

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
        let mut full = vec![OsString::from("--city"), city.as_os_str().to_owned()];
        full.extend(args.iter().map(OsString::from));
        let output = process::run_bounded(
            "gc".as_ref(),
            &full,
            city,
            env,
            &[],
            None,
            Duration::from_secs(20),
        )
        .ok()?;
        serde_json::from_str(&output.stdout).ok()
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

pub struct Stores {
    pub city: Vec<Value>,
    pub rigs: Vec<(String, Vec<Value>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Briefed,
    Brainstorm,
    Queued,
    Plan,
    Build,
    Merge,
    Deploy,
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
            Self::Merge => "merge",
            Self::Deploy => "deploy",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reason {
    Parked,
    Held(String),
    Idle,
}

/// Whose decision a capacity hold is. A hold's reason opens with it, as
/// `mayor:` or `operator:`; the Mayor lifts its own, and a hold of the
/// operator's stays until the operator lifts it through the liaison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Mayor,
    Operator,
}

impl Owner {
    /// The owner a hold's reason opens with, and the reason after it. A reason
    /// that opens with no owner is its whole text and no owner.
    pub fn of(reason: &str) -> (Option<Owner>, &str) {
        for (name, owner) in [("mayor:", Owner::Mayor), ("operator:", Owner::Operator)] {
            if let Some(head) = reason.get(..name.len())
                && head.eq_ignore_ascii_case(name)
            {
                return (Some(owner), reason[name.len()..].trim_start());
            }
        }
        (None, reason)
    }
}

pub struct Line {
    pub slug: String,
    pub priority: u64,
    pub stage: Stage,
    pub note: Option<&'static str>,
    pub parts: (usize, usize),
    pub tasks: Option<(usize, usize)>,
    pub deploy: Option<(usize, usize)>,
    pub reason: Option<Reason>,
    pub wait: Option<Wait>,
}

/// The proposal's wait, with stable note codes shared by the card's views.
pub struct Wait {
    pub what: String,
    pub since: Option<String>,
    pub declined: bool,
    pub notes: Vec<&'static str>,
}

impl Wait {
    fn read(bead: &Value, what: String, part: bool) -> Option<Self> {
        let record = Record::read(bead);
        record.proposal.as_ref()?;
        let reported: HashSet<_> = record
            .reported
            .iter()
            .filter_map(|entry| entry.split_once('@').map(|(case, _)| case))
            .collect();
        let mut notes = Vec::new();
        if part && record.merged.is_some() {
            notes.push("merged-unsettled");
        }
        if reported.contains("merged") {
            notes.push("merged");
        }
        if reported.contains("unreadable") || reported.contains("cannot-merge") {
            notes.push("unwatchable");
        }
        if reported.contains("owner-unnamed") || reported.contains("owner-is-factory") {
            notes.push("word-unread");
        }
        if record.unanswered.is_some() {
            notes.push("unanswered");
        }
        Some(Self {
            what,
            since: record.since,
            declined: record.declined.is_some(),
            notes,
        })
    }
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
    /// stage; the card shows a park only for a line in build or deploy.
    pub parked: HashSet<String>,
}

/// The repositories whose accepted fix batch is ready work, in order.
///
/// A batch is the findings of one `fixes:<repo>` label, in the city's scope or
/// a rig's. The label alone names a backlog, not work to start: the Mayor
/// accepts a batch for a hand by setting `weforge.stage` to `accepted` on its
/// findings. The batch is ready while one such finding is open and none of
/// them is assigned or in progress, since the room is used once a hand takes
/// one. The card does not print it; the wake's `room` reads it.
pub fn fix_batches_ready(stores: &Stores) -> Vec<String> {
    // Each repository, with whether any accepted finding of it is taken.
    let mut batches: BTreeMap<&str, bool> = BTreeMap::new();
    let scopes = std::iter::once(&stores.city).chain(stores.rigs.iter().map(|(_, rows)| rows));
    for finding in scopes.flatten() {
        if finding["status"] == "closed"
            || text(&finding["metadata"], "weforge.stage") != Some("accepted")
        {
            continue;
        }
        let taken = finding["status"] == "in_progress" || text(finding, "assignee").is_some();
        for repo in labels(finding).filter_map(|label| label.strip_prefix("fixes:")) {
            *batches.entry(repo).or_default() |= taken;
        }
    }
    batches
        .into_iter()
        .filter(|(repo, taken)| !repo.is_empty() && !taken)
        .map(|(repo, _)| repo.to_owned())
        .collect()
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
    let mut hands = Vec::new();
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
                && Record::read(bead).proposal.is_none()
            {
                hands.push((hand, bead, scope));
            }
            let metadata = &bead["metadata"];
            let build = !scope.city
                && bead["status"] != "closed"
                && metadata["gc.kind"] == "workflow"
                && text(metadata, "gc.input_convoy_id").is_some();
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
                            "{}: a build's change could not be read",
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
    let mut merging = HashSet::new();
    for epic in city.rows {
        let Some(slug) = city.line_slug(epic) else {
            continue;
        };
        // A line with every phase closed holds no stage: its epic is open
        // only for its follow-up checks, which are the Mayor's.
        let Some((mut stage, mut note, phase)) = stage(city.children(epic)) else {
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
                    .map(move |part| (scope, *part, scope.children(part)))
            })
            .collect();
        let mut waits = Vec::new();
        if let Some(wait) = Wait::read(phase, "plan".into(), false) {
            waits.push((wait, true));
        }
        for (_, part, tasks) in &parts {
            let Some(repository) = labels(part).find_map(|label| label.strip_prefix("member:"))
            else {
                continue;
            };
            if let Some(wait) = Wait::read(part, format!("part {repository}"), true) {
                let ready = wait.declined || tasks.iter().all(|task| task["status"] == "closed");
                waits.push((wait, ready));
            }
        }
        if !running.contains(slug) && waits.iter().any(|(_, ready)| *ready) {
            stage = Stage::Merge;
            note = None;
        } else if !waits.is_empty() {
            stage = Stage::Build;
            note = None;
        }
        if stage == Stage::Merge {
            // Use the same relationships as the line's progress. City parts
            // need no slug label, and bead ids belong to their own store.
            for bead in std::iter::once(epic).chain(city.children(epic).iter().copied()) {
                if let Some(id) = text(bead, "id") {
                    merging.insert((city.name, id));
                }
            }
            for (scope, part, tasks) in &parts {
                for bead in std::iter::once(*part).chain(tasks.iter().copied()) {
                    if let Some(id) = text(bead, "id") {
                        merging.insert((scope.name, id));
                    }
                }
            }
        }
        let wait = combine_waits(waits, stage);
        let part_counts = (
            parts
                .iter()
                .filter(|(_, p, _)| p["status"] == "closed")
                .count(),
            parts.len(),
        );
        let tasks: Vec<_> = parts
            .iter()
            .filter(|(_, part, tasks)| {
                parts.len() == 1
                    || (part["status"] == "open"
                        && tasks.iter().any(|task| task["status"] != "open"))
            })
            .flat_map(|(_, _, tasks)| tasks.iter().copied())
            .collect();
        let task_counts = if parts.len() == 1 || !tasks.is_empty() {
            Some(counts(&tasks))
        } else {
            None
        };
        let deploy: Vec<_> = scopes
            .iter()
            .flat_map(|scope| scope.rows.iter())
            .filter(|b| has_label(b, slug) && has_label(b, "deploy"))
            .collect();
        let reason = if matches!(stage, Stage::Build | Stage::Deploy) {
            if parked.contains(slug) {
                Some(Reason::Parked)
            } else if let Some(reason) = text(&epic["metadata"], "weforge.capacity.hold") {
                Some(Reason::Held(reason.to_owned()))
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
                deploy: if stage == Stage::Deploy {
                    Some(counts(&deploy))
                } else {
                    None
                },
                reason,
                wait,
            },
            text(epic, "created_at").unwrap_or(""),
        ));
    }
    lines.sort_by(|(a, at), (b, bt)| {
        (a.stage, a.priority, at, &a.slug).cmp(&(b.stage, b.priority, bt, &b.slug))
    });
    let lines: Vec<_> = lines.into_iter().map(|(line, _)| line).collect();
    let hands: HashSet<_> = hands
        .into_iter()
        .filter(|(_, bead, scope)| {
            !text(bead, "id").is_some_and(|id| merging.contains(&(scope.name, id)))
        })
        .map(|(hand, _, _)| hand)
        .collect();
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

/// A line can wait on several parts. Keep every repository and note, and
/// show when the oldest of those waits began, independently of store order.
fn combine_waits(waits: Vec<(Wait, bool)>, stage: Stage) -> Option<Wait> {
    if waits.is_empty() {
        return None;
    }
    let what: BTreeSet<_> = waits.iter().map(|(wait, _)| wait.what.as_str()).collect();
    let since = waits
        .iter()
        .filter_map(|(wait, _)| wait.since.as_ref())
        .min_by_key(|at| crate::clock::Utc::parse(at).ok())
        .cloned();
    let mut notes = Vec::new();
    if stage == Stage::Build
        && waits
            .iter()
            .any(|(wait, _)| !wait.notes.contains(&"merged-unsettled"))
    {
        notes.push("part-waits");
    }
    for code in [
        "merged-unsettled",
        "merged",
        "unwatchable",
        "word-unread",
        "unanswered",
    ] {
        if waits.iter().any(|(wait, _)| wait.notes.contains(&code)) {
            notes.push(code);
        }
    }
    Some(Wait {
        what: what.into_iter().collect::<Vec<_>>().join(", "),
        since,
        declined: waits.iter().any(|(wait, _)| wait.declined),
        notes,
    })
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

fn labels(bead: &Value) -> impl Iterator<Item = &str> {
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

fn change_slug(bead: &Value) -> Option<&str> {
    let mut slugs = labels(bead).filter(|label| !label.contains(':'));
    let slug = slugs.next()?;
    if slugs.next().is_none() {
        Some(slug)
    } else {
        None
    }
}

fn has_label(bead: &Value, label: &str) -> bool {
    labels(bead).any(|l| l == label)
}

fn member(bead: &Value) -> bool {
    labels(bead).any(|label| label.starts_with("member:"))
}

fn parent(bead: &Value) -> Option<&str> {
    text(bead, "parent").or_else(|| {
        bead["dependencies"].as_array()?.iter().find_map(|dep| {
            if dep["type"] == "parent-child"
                && (dep.get("issue_id").is_none() || dep["issue_id"] == bead["id"])
            {
                text(dep, "depends_on_id")
            } else {
                None
            }
        })
    })
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

fn stage<'a>(phases: &[&'a Value]) -> Option<(Stage, Option<&'static str>, &'a Value)> {
    for (label, active) in [
        ("phase:brainstorm", Stage::Brainstorm),
        ("phase:plan", Stage::Plan),
        ("phase:build", Stage::Build),
        ("phase:deploy", Stage::Deploy),
    ] {
        if let Some(phase) = phases
            .iter()
            .find(|p| has_label(p, label) && p["status"] != "closed")
        {
            let (stage, note) = if phase["status"] == "open" {
                match active {
                    Stage::Brainstorm => (Stage::Briefed, None),
                    Stage::Plan => (Stage::Queued, Some("waits for its plan")),
                    Stage::Build => (Stage::Queued, Some("planned, waits to build")),
                    _ => (Stage::Deploy, Some("waits")),
                }
            } else {
                (active, None)
            };
            return Some((stage, note, phase));
        }
    }
    None
}
