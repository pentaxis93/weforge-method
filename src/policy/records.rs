//! What the harnesses recorded of what ran: Claude Code's session files and
//! Codex's rollouts, read into one shape for the audit.
//!
//! A record is found by the session's key alone, so no other session of the
//! machine is opened. Codex's agents are found by the ids the resolver's
//! `ran` lines recorded for each thread read and by the ids that thread's own
//! rollout names as the agents it started, so that an agent an agent started
//! is found through the agent that started it; a rollout is opened only where
//! its name ends in the key or in one of those ids.
//!
//! A Codex agent's rollout begins with a copy of the history of the thread
//! that started it: that thread's metadata and its turns, under its own turn
//! ids. Those turns ran on the thread that started the agent, so a turn whose
//! id that thread's rollout holds is never read as the agent's.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::clock::Utc;

/// One turn of a session or of an agent it started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub at: Option<Utc>,
    pub model: String,
    pub effort: Option<String>,
    /// A second model that ran beside it: Claude Code's advisor.
    pub advisor: Option<String>,
    /// The speed or service tier the harness recorded, where it recorded one.
    pub speed: Option<String>,
}

/// How an agent's record joins the line that let it through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Join {
    /// Claude: the `toolUseId` of the call that started it.
    Call(String),
    /// Codex: the `task_name` of the call, from the child's `agent_path`.
    Task(String),
    /// A workflow's agent, which no call names.
    Workflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Child {
    /// The agent's own id: what its file or its rollout is named by.
    pub id: String,
    pub join: Join,
    /// The session or thread that started the agent, whose `agent` line let
    /// it through: the session's key for Claude's agents, and for Codex the
    /// thread that named the agent, which an agent's own child names it.
    pub parent: String,
    pub turns: Vec<Turn>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Record {
    /// When the session's own record begins: the first time its file holds,
    /// which is when its conversation started, however often it was resumed.
    pub started: Option<Utc>,
    pub turns: Vec<Turn>,
    pub children: Vec<Child>,
}

/// The first time a record's lines hold, else its first turn's.
fn first_time(lines: &[Value], turns: &[Turn]) -> Option<Utc> {
    lines
        .iter()
        .find_map(|line| time(&line["timestamp"]))
        .or_else(|| turns.iter().find_map(|turn| turn.at))
}

fn lines(path: &Path) -> io::Result<Vec<Value>> {
    let reader = BufReader::new(fs::File::open(path)?);
    let mut found = Vec::new();
    for line in reader.lines() {
        if let Ok(value) = serde_json::from_str::<Value>(&line?) {
            found.push(value);
        }
    }
    Ok(found)
}

/// The paths in a directory, in name order. A directory that does not exist
/// holds nothing; one that exists and cannot be listed is an error, so a
/// record read through it is never taken for a complete one.
fn listing(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.sort();
    Ok(paths)
}

fn text(value: &Value) -> Option<String> {
    value.as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}

fn time(value: &Value) -> Option<Utc> {
    Utc::parse(value.as_str()?).ok()
}

/// A key is a file's name, never a path.
fn plain(key: &str) -> bool {
    !key.is_empty() && !key.contains(['/', '\\']) && key != "." && key != ".."
}

fn claude_turns(path: &Path) -> io::Result<Vec<Turn>> {
    Ok(claude_turns_of(&lines(path)?))
}

fn claude_turns_of(lines: &[Value]) -> Vec<Turn> {
    lines
        .iter()
        .filter(|line| line["type"] == "assistant")
        .filter_map(|line| {
            Some(Turn {
                at: time(&line["timestamp"]),
                model: text(&line["message"]["model"])?,
                effort: text(&line["effort"]).or_else(|| text(&line["perTurnEffort"])),
                advisor: text(&line["advisorModel"]),
                speed: text(&line["message"]["usage"]["speed"]),
            })
        })
        .collect()
}

/// Claude Code's record of the session `key` under `home`'s
/// `.claude/projects/`: its file, its subagents' and its workflows' agents.
/// None where no project holds the file.
pub fn claude(home: &Path, key: &str) -> io::Result<Option<Record>> {
    if !plain(key) {
        return Ok(None);
    }
    for directory in listing(&home.join(".claude/projects"))? {
        let file = directory.join(format!("{key}.jsonl"));
        if !file.is_file() {
            continue;
        }
        let own = lines(&file)?;
        let turns = claude_turns_of(&own);
        let mut record = Record {
            started: first_time(&own, &turns),
            turns,
            children: Vec::new(),
        };
        let subagents = directory.join(key).join("subagents");
        for agent in agent_files(&subagents)? {
            let meta = agent.with_extension("meta.json");
            let call = fs::read_to_string(&meta)
                .ok()
                .and_then(|body| serde_json::from_str::<Value>(&body).ok())
                .and_then(|meta| text(&meta["toolUseId"]));
            record.children.push(Child {
                id: agent_id(&agent),
                join: Join::Call(call.unwrap_or_default()),
                parent: key.to_owned(),
                turns: claude_turns(&agent)?,
            });
        }
        for run in listing(&subagents.join("workflows"))? {
            for agent in agent_files(&run)? {
                record.children.push(Child {
                    id: agent_id(&agent),
                    join: Join::Workflow,
                    parent: key.to_owned(),
                    turns: claude_turns(&agent)?,
                });
            }
        }
        return Ok(Some(record));
    }
    Ok(None)
}

/// The id in the name of an `agent-<id>.jsonl` file.
fn agent_id(path: &Path) -> String {
    path.file_stem()
        .and_then(OsStr::to_str)
        .and_then(|name| name.strip_prefix("agent-"))
        .unwrap_or_default()
        .to_owned()
}

/// The `agent-*.jsonl` files of a directory, in name order.
fn agent_files(directory: &Path) -> io::Result<Vec<PathBuf>> {
    Ok(listing(directory)?
        .into_iter()
        .filter(|path| {
            path.extension() == Some(OsStr::new("jsonl"))
                && path
                    .file_name()
                    .and_then(OsStr::to_str)
                    .is_some_and(|name| name.starts_with("agent-"))
        })
        .collect())
}

/// The threads a Codex rollout itself records as agents it started: each
/// `SubAgentActivity` item of an `item_completed` event names the thread of
/// the agent in `agent_thread_id`.
fn spawned(lines: &[Value]) -> Vec<String> {
    lines
        .iter()
        .filter(|line| line["type"] == "event_msg" && line["payload"]["type"] == "item_completed")
        .map(|line| &line["payload"]["item"])
        .filter(|item| item["type"] == "SubAgentActivity")
        .filter_map(|item| text(&item["agent_thread_id"]))
        .collect()
}

/// The ids of every turn a rollout's lines hold, its own and those it copied.
fn turn_ids(lines: &[Value]) -> HashSet<String> {
    lines
        .iter()
        .filter_map(|line| text(&line["payload"]["turn_id"]))
        .collect()
}

/// The turns of a rollout, leaving out those whose id is in `copied`: the
/// turns of the thread that started it, which its rollout begins by copying.
/// A turn whose context names no id is read as the rollout's own.
fn codex_turns_of(lines: &[Value], copied: &HashSet<String>) -> Vec<Turn> {
    let mut tier = None;
    let mut turns = Vec::new();
    for line in lines {
        match line["type"].as_str() {
            Some("thread_settings_applied") => {
                if let Some(applied) = text(&line["payload"]["service_tier"]) {
                    tier = Some(applied);
                }
            }
            Some("turn_context") => {
                if text(&line["payload"]["turn_id"]).is_some_and(|id| copied.contains(&id)) {
                    continue;
                }
                if let Some(model) = text(&line["payload"]["model"]) {
                    turns.push(Turn {
                        at: time(&line["timestamp"]),
                        model,
                        effort: text(&line["payload"]["effort"]),
                        advisor: None,
                        speed: tier.clone(),
                    });
                }
            }
            _ => (),
        }
    }
    turns
}

fn rollouts(directory: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for path in listing(directory)? {
        if path.is_dir() {
            rollouts(&path, found)?;
        } else if path
            .file_name()
            .and_then(OsStr::to_str)
            .is_some_and(|name| name.starts_with("rollout-") && name.ends_with(".jsonl"))
        {
            found.push(path);
        }
    }
    Ok(())
}

/// Codex's record of the thread `key` under `codex_home`'s `sessions/`: the
/// rollout whose name ends in the key, and the rollouts of every agent below
/// it. A thread's agents are the ids `ran` gives for it (the ids the resolver
/// recorded for the thread) and those its own rollout names, whose
/// `session_meta` must name that thread as their parent; each agent's own
/// agents are found the same way, so a grandchild is read through its parent
/// and joined to the line its parent's session let it through by. No other
/// rollout is opened, and a thread is read once. None where no rollout is the
/// thread's.
pub fn codex(
    codex_home: &Path,
    key: &str,
    ran: &dyn Fn(&str) -> Vec<String>,
) -> io::Result<Option<Record>> {
    if !plain(key) {
        return Ok(None);
    }
    let mut all = Vec::new();
    rollouts(&codex_home.join("sessions"), &mut all)?;
    all.sort();
    let named = |id: &str| {
        let suffix = format!("-{id}.jsonl");
        all.iter()
            .find(|path| {
                path.file_name()
                    .and_then(OsStr::to_str)
                    .is_some_and(|name| name.ends_with(&suffix))
            })
            .cloned()
    };
    let Some(own) = named(key) else {
        return Ok(None);
    };
    let own_lines = lines(&own)?;
    let turns = codex_turns_of(&own_lines, &HashSet::new());
    let mut record = Record {
        started: first_time(&own_lines, &turns),
        turns,
        children: Vec::new(),
    };
    // The turns each thread read holds, by its id, so that an agent's copy of
    // the history of the thread that started it is left out of the agent's.
    let mut held: HashMap<String, HashSet<String>> =
        HashMap::from([(key.to_owned(), turn_ids(&own_lines))]);
    // Threads to read, each with the thread that named it, in the order
    // they were named; and the threads already named.
    let mut queue: VecDeque<(String, String)> = VecDeque::new();
    let mut seen: Vec<String> = vec![key.to_owned()];
    let mut name_children = |parent: &str, own_lines: &[Value], queue: &mut VecDeque<_>| {
        for id in ran(parent).into_iter().chain(spawned(own_lines)) {
            if plain(&id) && !seen.contains(&id) {
                seen.push(id.clone());
                queue.push_back((id, parent.to_owned()));
            }
        }
    };
    name_children(key, &own_lines, &mut queue);
    while let Some((id, parent)) = queue.pop_front() {
        // An agent the resolver or its parent's rollout names must be read:
        // one whose rollout is absent, or whose first line does not show it
        // the parent's, leaves the whole record incomplete, never silently
        // out.
        let Some(path) = named(&id) else {
            return Err(incomplete(&id, "its rollout is absent"));
        };
        let first = first_line(&path)?;
        let Some(first) = first.filter(|line| line["type"] == "session_meta") else {
            return Err(incomplete(&id, "its rollout has no session metadata"));
        };
        let meta = &first["payload"];
        if meta["parent_thread_id"] != parent.as_str() {
            return Err(incomplete(
                &id,
                "its rollout does not name the thread that started it as its parent",
            ));
        }
        let join = text(&meta["agent_path"])
            .and_then(|agent| agent.rsplit('/').next().map(str::to_owned))
            .unwrap_or_default();
        let child_lines = lines(&path)?;
        let copied = held.get(&parent).cloned().unwrap_or_default();
        record.children.push(Child {
            id: id.clone(),
            join: Join::Task(join),
            parent: parent.clone(),
            turns: codex_turns_of(&child_lines, &copied),
        });
        held.insert(id.clone(), turn_ids(&child_lines));
        name_children(&id, &child_lines, &mut queue);
    }
    Ok(Some(record))
}

fn incomplete(child: &str, why: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("codex agent {child} cannot be read: {why}"),
    )
}

fn first_line(path: &Path) -> io::Result<Option<Value>> {
    let mut reader = BufReader::new(fs::File::open(path)?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    Ok(serde_json::from_str(&line).ok())
}
