//! `policy audit`: what ran in the city's sessions against what the policy
//! let through.
//!
//! The sessions are those Gas City lists together with those the resolver
//! wrote a `session` line for, so that a session Gas City no longer lists is
//! still read. Each is held to the policy it started under: the newest
//! `applied` line before its start. A session's start is when its
//! conversation began, as the harness's first `session` line for its key
//! says, else as its record does, and never the `created_at` of Gas City's
//! bead, which a named session keeps across every restart. A session that
//! started before the first `applied` line was never under the policy and is
//! left out, and one that started while a fragment was written and not yet
//! known loaded, from its write to its reload's answer and a harness's boot
//! after, is `unread`. A session that ran in the window and whose start, key or harness
//! record is not found is `unread`, never a finding.
//!
//! What `policy run` let through is joined to what ran by `Runs`, which reads
//! a `run` line as one session's at most.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ORDER_MAIL_SENDER;
use crate::capacity::Env;
use crate::capacity::readings::{append_lines, load_lines, locked, utc};
use crate::capacity::table::{Table, same_model};
use crate::clock::Utc;

use super::fragment::{CODEX_HAND_PROVIDER, HAND_BASE, HAND_PROVIDER};
use super::records::{self, Join, Record, Turn};
use super::{TIERS, hands, is_hand_template, matches_role, program, record};

/// Every effort either harness takes, lowest first.
const EFFORTS: [&str; 7] = ["none", "minimal", "low", "medium", "high", "xhigh", "max"];

/// One finding with the session it was found in, which the line, for a
/// person to read, does not hold: a session's alias can be used again after
/// it closes, and two sessions can run the same thing.
#[derive(Debug, Clone)]
pub struct Entry {
    /// The harness's key of the session.
    pub session: String,
    pub started: Utc,
    /// The finding's line, as it is printed, with what it was read from.
    pub line: String,
    /// The finding without what it was read from, which is what tells it
    /// from another and is recorded once mailed.
    pub finding: String,
}

/// The audit's lines and the count of each kind.
#[derive(Debug, Default)]
pub struct Report {
    pub lines: Vec<String>,
    /// The findings among `lines`, each with its session.
    pub entries: Vec<Entry>,
    pub findings: usize,
    pub persons: usize,
    pub unread: usize,
}

impl Report {
    /// The lines, then the line counting each.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for line in &self.lines {
            text.push_str(line);
            text.push('\n');
        }
        text.push_str(&format!(
            "audit: {} findings, {} person, {} unread\n",
            self.findings, self.persons, self.unread
        ));
        text
    }
}

/// `30s`, `45m`, `2h` or `1d`, in seconds.
pub fn parse_since(text: &str) -> Result<u64, String> {
    let bad = || format!("--since takes a number and s, m, h or d, such as 1d; not {text:?}");
    let unit = text.chars().last().ok_or_else(bad)?;
    let scale = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        'd' => 86_400,
        _ => return Err(bad()),
    };
    let number: u64 = text[..text.len() - 1].parse().map_err(|_| bad())?;
    number.checked_mul(scale).ok_or_else(bad)
}

/// A session of the city and when it started.
struct Session {
    key: String,
    /// Gas City's id for the session, which the launcher's `run` line holds
    /// as its `session`; none where only the resolver's file knows it.
    id: Option<String>,
    alias: String,
    template: String,
    /// The harness the session ran: the provider its `session` line names.
    provider: String,
    /// When its conversation began, by its first `session` line; none where
    /// it has none, and its record is to say.
    start: Option<Utc>,
    /// The last time anything shows it running: Gas City's `created_at` and
    /// `last_active`, its start, and the resolver's lines of its key.
    last: Option<Utc>,
}

/// A session Gas City lists with no key, which the audit cannot read, and the
/// last time the listing shows it running.
struct Keyless {
    alias: String,
    provider: String,
    created: Option<Utc>,
    last: Option<Utc>,
}

/// What a session or an agent may run, and the kind it was let through as.
struct Allowed {
    kind: String,
    model: String,
    effort: String,
}

fn text(value: &Value) -> Option<&str> {
    value.as_str().filter(|s| !s.is_empty())
}

fn at(line: &Value) -> Option<Utc> {
    Utc::parse(line.get("at")?.as_str()?).ok()
}

/// The time a listing's field holds; Gas City writes its zero time where it
/// has none.
fn listed_time(value: &Value) -> Option<Utc> {
    text(value)
        .and_then(|at| Utc::parse(at).ok())
        .filter(|at| at.0 > 0)
}

/// The later of two times either may lack.
fn later(one: Option<Utc>, other: Option<Utc>) -> Option<Utc> {
    one.max(other)
}

/// The first `session` line of a key: its conversation's start, the provider
/// its harness gave and the times of the lines of its key.
fn first_session_line<'a>(policy: &'a [Value], key: &str) -> Option<(&'a Value, Utc)> {
    policy
        .iter()
        .filter(|line| line["door"] == "session" && line["session"] == key)
        .filter_map(|line| Some((line, at(line)?)))
        .min_by_key(|&(_, when)| when)
}

/// The newest line of the resolver's file that names the key.
fn last_line_of(policy: &[Value], key: &str) -> Option<Utc> {
    policy
        .iter()
        .filter(|line| line["session"] == key)
        .filter_map(at)
        .max()
}

/// The sessions Gas City lists, then those only the resolver's file knows,
/// and the rows Gas City lists with no key.
fn sessions(
    city: &Path,
    env: &Env,
    policy: &[Value],
) -> Result<(Vec<Session>, Vec<Keyless>), String> {
    let listing = program::gc(city, env, &["session", "list", "--json", "--state", "all"])?;
    let listing: Value = serde_json::from_str(&listing.stdout)
        .map_err(|error| format!("gc's session listing is not JSON: {error}"))?;
    let mut found: Vec<Session> = Vec::new();
    let mut keyless: Vec<Keyless> = Vec::new();
    for row in listing["sessions"].as_array().into_iter().flatten() {
        let listed = later(
            listed_time(&row["created_at"]),
            listed_time(&row["last_active"]),
        );
        // Gas City lists the hand provider's name. Audit reads its harness.
        let provider = match text(&row["provider"]).unwrap_or_default() {
            HAND_PROVIDER => HAND_BASE,
            CODEX_HAND_PROVIDER => "codex",
            provider => provider,
        };
        let Some(key) = text(&row["session_key"]) else {
            keyless.push(Keyless {
                alias: text(&row["agent_name"])
                    .or_else(|| text(&row["id"]))
                    .unwrap_or("a session with no key")
                    .to_owned(),
                provider: provider.to_owned(),
                created: listed_time(&row["created_at"]),
                last: listed,
            });
            continue;
        };
        let first = first_session_line(policy, key);
        found.push(Session {
            key: key.to_owned(),
            id: text(&row["id"]).map(str::to_owned),
            alias: text(&row["agent_name"])
                .or_else(|| text(&row["id"]))
                .unwrap_or(key)
                .to_owned(),
            template: text(&row["template"]).unwrap_or_default().to_owned(),
            provider: first
                .and_then(|(line, _)| text(&line["provider"]))
                .unwrap_or(provider)
                .to_owned(),
            start: first.map(|(_, when)| when),
            last: later(listed, last_line_of(policy, key)),
        });
    }
    for line in policy.iter().filter(|line| line["door"] == "session") {
        let Some(key) = text(&line["session"]) else {
            continue;
        };
        if found.iter().any(|session| session.key == key) {
            continue;
        }
        let Some((first, start)) = first_session_line(policy, key) else {
            continue;
        };
        found.push(Session {
            key: key.to_owned(),
            id: None,
            alias: text(&first["alias"]).unwrap_or(key).to_owned(),
            template: text(&first["template"]).unwrap_or_default().to_owned(),
            provider: text(&first["provider"]).unwrap_or_default().to_owned(),
            start: Some(start),
            last: last_line_of(policy, key),
        });
    }
    Ok((found, keyless))
}

/// Whether the session a keyless row stands for is accounted for: the one
/// the newest `session` line of its alias and provider names, written since
/// Gas City made the row, which is the row's present conversation. A row
/// whose conversation left no line is taken for its last that did. A session
/// is accounted for where the audit read it or reported it with work in the
/// window, or left it out as older than the policy.
fn read_by_line(policy: &[Value], row: &Keyless, accounted: &HashSet<String>) -> bool {
    policy
        .iter()
        .filter(|line| {
            line["door"] == "session"
                && line["alias"] == row.alias.as_str()
                && line["provider"] == row.provider.as_str()
        })
        .filter_map(|line| Some((at(line)?, text(&line["session"])?)))
        .filter(|(when, _)| row.created.is_none_or(|created| *when >= created))
        .max_by_key(|(when, _)| *when)
        .is_some_and(|(_, key)| accounted.contains(key))
}

/// How long after a reload's answer a session's `session` line may still
/// come from a start the controller made on the configuration before it: the
/// harness writes the line once it is running, and Gas City starts sessions
/// apart from its tick, a start taking up to half a minute in the scratch
/// city's readings. It is also the longest a harness's boot is read as taking
/// after a `run` line with no id (`starts_it`).
const BOOT_GRACE: u64 = 120;

/// Whether `start` falls in an `applied` line's window, when a session may
/// have started on the fragment before it or on the one it holds: from the
/// time the fragment was written, which `gc session new` reads at once, to
/// the reload's answer, by which the controller has loaded it, and
/// `BOOT_GRACE` more; or, where no reload was answered, as `windows` says.
fn loading(policy: &[Value], start: Utc) -> bool {
    windows(policy)
        .iter()
        .any(|&(written, end)| written <= start && end.is_none_or(|end| start < end))
}

/// Each `applied` line's window, as `loading` reads it: from its `written`
/// to its end, none where it is open. A window no reload loaded ends at the
/// next line in the file's order that wrote a fragment, or else at the next
/// a reload loaded, with the same grace. A line with no `written`, whose
/// fragment's text did not change, opens none.
fn windows(policy: &[Value]) -> Vec<(Utc, Option<Utc>)> {
    let lines: Vec<&Value> = policy
        .iter()
        .filter(|line| line["door"] == "applied")
        .collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let written = Utc::parse(line["written"].as_str()?).ok()?;
            let end = if line["loaded"].as_bool() != Some(false) {
                at(line).map(|answered| Utc(answered.0.saturating_add(BOOT_GRACE)))
            } else {
                lines[index + 1..].iter().find_map(|next| {
                    match next["written"]
                        .as_str()
                        .and_then(|text| Utc::parse(text).ok())
                    {
                        Some(written) => Some(written),
                        None if next["loaded"].as_bool() != Some(false) => {
                            at(next).map(|answered| Utc(answered.0.saturating_add(BOOT_GRACE)))
                        }
                        None => None,
                    }
                })
            };
            Some((written, end))
        })
        .collect()
}

/// The last time a record shows anything running, its agents' turns included.
fn last_turn(record: &Record) -> Option<Utc> {
    record
        .turns
        .iter()
        .chain(record.children.iter().flat_map(|child| &child.turns))
        .filter_map(|turn| turn.at)
        .max()
}

/// What an `applied` line says a session was let through as.
enum Standing {
    /// The line does not say what the session was let through as.
    Unknown,
    Allowed(Allowed),
}

/// The kind of work an agent's role is listed under, where the table lists it.
fn kind_of(table: &Table, template: &str) -> String {
    let name = program::rig_removed(template);
    table
        .kinds
        .iter()
        .find(|(_, entry)| entry.roles.iter().any(|role| matches_role(role, name)))
        .map_or("research", |(kind, _)| kind.as_str())
        .to_owned()
}

fn above_model(table: &Table, ran: &str, allowed: &str) -> bool {
    if same_model(ran, allowed) {
        return false;
    }
    match (table.model_named(ran), table.model_named(allowed)) {
        (Some(ran), Some(allowed)) => ran.class > allowed.class,
        _ => true,
    }
}

fn above_effort(ran: &str, allowed: &str) -> bool {
    let position = |effort: &str| EFFORTS.iter().position(|&known| known == effort);
    match (position(ran), position(allowed)) {
        (Some(ran), Some(allowed)) => ran > allowed,
        _ => ran != allowed,
    }
}

/// The session whose `session` line a hand's `run` line leads to: the first of
/// the same alias and provider at or after it. The launcher writes its line
/// before the harness it starts writes that harness's `session` line. A
/// conversation a `policy run` began is that run's and never the launcher's.
fn owner<'a>(policy: &'a [Value], began: &HashSet<&str>, run: &Value) -> Option<&'a str> {
    let when = at(run)?;
    policy
        .iter()
        .filter(|line| {
            line["door"] == "session"
                && line["alias"] == run["alias"]
                && line["provider"] == run["provider"]
        })
        .filter_map(|line| Some((at(line).filter(|&at| at >= when)?, text(&line["session"])?)))
        .filter(|&(_, key)| !began.contains(key))
        .min_by_key(|&(at, _)| at)
        .map(|(_, key)| key)
}

/// Whether a `run` line with no id can be what began the conversation whose
/// first `session` line, written at `began`, is `line`. Such a line says only
/// who ran it, where and when, so it is read as beginning a conversation new
/// within a harness's boot of it, by the same caller on the same provider.
fn starts_it(run: &Value, written: Utc, line: &Value, began: Utc) -> bool {
    run["alias"] == line["alias"]
        && run["provider"] == line["provider"]
        && written <= began
        && began.0 - written.0 <= BOOT_GRACE
        && (run["work_dir"].is_null()
            || run["work_dir"] == line["work_dir"]
            // Codex's `-C` starts the conversation in another directory than
            // the run's, so there a caller with a name is taken at its name.
            || (run["provider"] == "codex" && !run["alias"].is_null()))
}

/// Which sessions the `run` lines of the log stand for.
///
/// `policy run` gives its line an id. Where the line names the harness's
/// session (`harness_session`, Claude's), the line is that session's; else it
/// is the session whose `session` line first carries the id back. A harness
/// started below that one inherits the id and, where that one wrote its line,
/// is not first, so it gets nothing by it.
///
/// A line with no id is the launcher's for a hand, marked `hand` and read by
/// `owner`, or was written before `policy run` gave ids. One of the latter is
/// read as beginning at most one conversation (`starts_it`), and a
/// conversation as begun by at most one line: the newest before it, one in
/// its own directory first. A line that began none lets no session run
/// anything.
#[derive(Default)]
struct Runs<'a> {
    /// The lines with an id, by the session each stands for, oldest first.
    named: HashMap<&'a str, Vec<&'a Value>>,
    /// The sessions whose conversation one of those lines began.
    began: HashSet<&'a str>,
    /// For each older `policy run` line, by its place in the log, the session
    /// it is read as beginning.
    older: HashMap<usize, &'a str>,
}

impl<'a> Runs<'a> {
    fn new(policy: &'a [Value]) -> Self {
        // Each conversation's first `session` line, and the first that
        // carries each run's id.
        let mut firsts: HashMap<&'a str, (Utc, &'a Value)> = HashMap::new();
        let mut reports: HashMap<&'a str, (Utc, &'a Value)> = HashMap::new();
        for line in policy.iter().filter(|line| line["door"] == "session") {
            let (Some(when), Some(key)) = (at(line), text(&line["session"])) else {
                continue;
            };
            let first = firsts.entry(key).or_insert((when, line));
            if when < first.0 {
                *first = (when, line);
            }
            if let Some(id) = text(&line["run"]) {
                let report = reports.entry(id).or_insert((when, line));
                if when < report.0 {
                    *report = (when, line);
                }
            }
        }

        let mut runs = Self::default();
        let mut older: Vec<(usize, Utc, &'a Value)> = Vec::new();
        for (index, run) in policy.iter().enumerate() {
            if run["door"] != "run" {
                continue;
            }
            let Some(written) = at(run) else {
                continue;
            };
            let Some(id) = text(&run["run"]) else {
                if run["hand"] != true {
                    older.push((index, written, run));
                }
                continue;
            };
            let key = text(&run["harness_session"]).or_else(|| {
                reports
                    .get(id)
                    .filter(|(_, line)| line["provider"] == run["provider"])
                    .and_then(|&(_, line)| text(&line["session"]))
            });
            let Some(key) = key else {
                continue;
            };
            runs.named.entry(key).or_default().push(run);
            if firsts.get(key).is_some_and(|(_, line)| line["run"] == id) {
                runs.began.insert(key);
            }
        }
        for lines in runs.named.values_mut() {
            lines.sort_by_key(|line| at(line));
        }

        let mut begun: Vec<(Utc, &'a str, &'a Value)> = firsts
            .into_iter()
            .filter(|(_, (_, line))| line["run"].is_null())
            .map(|(key, (when, line))| (when, key, line))
            .collect();
        begun.sort_by_key(|&(when, key, _)| (when, key));
        for (when, key, line) in begun {
            let nearest = older
                .iter()
                .filter(|(index, written, run)| {
                    !runs.older.contains_key(index) && starts_it(run, *written, line, when)
                })
                .max_by_key(|(_, written, run)| (run["work_dir"] == line["work_dir"], *written));
            if let Some(&(index, ..)) = nearest {
                runs.older.insert(index, key);
            }
        }
        runs
    }

    /// The session a `run` line with no id is read as: a hand's, the
    /// launcher's own, or an older `policy run`'s.
    fn reader(&self, policy: &'a [Value], index: usize, line: &Value) -> Option<&'a str> {
        if line["hand"] == true {
            owner(policy, &self.began, line)
        } else {
            self.older.get(&index).copied()
        }
    }

    /// What the run that began the conversation let it run, where one did.
    fn began_as(&self, key: &str) -> Option<Allowed> {
        if !self.began.contains(key) {
            return None;
        }
        allowed_by(self.named.get(key)?.first()?)
    }
}

/// The kind, model and effort a `run` line holds.
fn allowed_by(line: &Value) -> Option<Allowed> {
    Some(Allowed {
        kind: text(&line["kind"])?.to_owned(),
        model: text(&line["model"])?.to_owned(),
        effort: text(&line["effort"])?.to_owned(),
    })
}

/// What the launcher let a session start as, by the `run` lines with no id:
/// the launcher's for a hand, and older ones of `policy run`. The line holds
/// the kind, model and effort resolved, a move the Mayor made included, so
/// that nothing is stepped on a ladder afterwards and a kind no role lists is
/// as plain as any. A line with an id is read by `Runs` alone.
///
/// A hand Gas City lists is found by Gas City's id for it in the line, the
/// launcher's newest first, since the launcher runs after Gas City lists the
/// session. A second harness a hand started carries that id too: its line is
/// not the hand's where it is read as beginning another session, or where it
/// has no mark of the launcher's and was written after the hand's conversation
/// began. Any session is found by the lines read as its own (`Runs::reader`).
fn launched_as<'a>(
    policy: &'a [Value],
    runs: &Runs<'a>,
    session: &Session,
    hand: bool,
) -> Option<Allowed> {
    let lines = || {
        policy.iter().enumerate().filter(|(_, line)| {
            line["door"] == "run"
                && line["run"].is_null()
                && line["provider"] == session.provider.as_str()
        })
    };
    let rank = |line: &Value| (hand && line["hand"] == true, at(line));
    let before_it = |line: &Value| {
        session
            .start
            .is_none_or(|start| at(line).is_none_or(|when| when <= start))
    };
    let by_id = session.id.as_deref().filter(|_| hand).and_then(|id| {
        lines()
            .filter(|(_, line)| line["session"] == id)
            .filter(|&(index, line)| {
                runs.reader(policy, index, line)
                    .is_none_or(|key| key == session.key)
            })
            .map(|(_, line)| line)
            .filter(|line| line["hand"] == true || before_it(line))
            .max_by_key(|line| rank(line))
    });
    let line = by_id.or_else(|| {
        lines()
            .filter(|&(index, line)| runs.reader(policy, index, line) == Some(session.key.as_str()))
            .map(|(_, line)| line)
            .filter(|line| line["hand"] != true || line["alias"] == session.alias.as_str())
            .max_by_key(|line| rank(line))
    })?;
    allowed_by(line)
}

/// The one model and effort the agents of `applied` that `listed` accepts held
/// on `provider`: none where there is none, or where they disagree.
fn unanimous(
    applied: &Value,
    provider: &str,
    listed: impl Fn(&str) -> bool,
) -> Option<(String, String)> {
    let mut held: Vec<(String, String)> = Vec::new();
    for agent in applied["agents"].as_array().into_iter().flatten() {
        let (Some(name), Some(model), Some(effort)) = (
            text(&agent["agent"]),
            text(&agent["model"]),
            text(&agent["effort"]),
        ) else {
            continue;
        };
        let pair = (model.to_owned(), effort.to_owned());
        if listed(name) && agent["provider"] == provider && !held.contains(&pair) {
            held.push(pair);
        }
    }
    let [pair] = held.as_slice() else {
        return None;
    };
    Some(pair.clone())
}

/// What an agent nothing lists could run when `applied` stood: the model and
/// effort the line gave the agents of the research kind on the provider. The
/// line holds no other record of the research tier, and today's table may
/// have raised or lowered it since, so a line with no such agent, or whose
/// such agents disagree, is none and the audit says it could not read.
fn research_at(table: &Table, applied: &Value, provider: &str) -> Option<Allowed> {
    // A line that records the floors is read for them alone: a provider it
    // gives none has none, and its agents' routes are launch routes.
    if applied.get("floors").is_some() {
        return recorded(applied, "floors", provider);
    }
    let (model, effort) = unanimous(applied, provider, |name| kind_of(table, name) == "research")?;
    Some(Allowed {
        kind: "research".into(),
        model,
        effort,
    })
}

/// What the line records for `provider` under `key`, `floors` or `launch`,
/// as research's allowance. A line written before it held them has none.
fn recorded(applied: &Value, key: &str, provider: &str) -> Option<Allowed> {
    let start = applied.get(key)?.get(provider)?;
    Some(Allowed {
        kind: "research".into(),
        model: text(&start["model"])?.to_owned(),
        effort: text(&start["effort"])?.to_owned(),
    })
}

/// What a hand started under, where no `run` line says: the model and effort
/// the newest `applied` line before its start wrote for the agents of its recorded kind on its
/// provider. The hand's record names no model or effort, and the current
/// table may have changed since, so a kind none of the line's agents holds,
/// or that they disagree on, is `None`. So is a hand the Mayor moved: the
/// class its move reached is a step on a ladder that neither record keeps,
/// and today's ladder may not be the one the hand started on.
fn hand_allowed(
    table: &Table,
    applied: &Value,
    session: &Session,
    entry: &hands::Entry,
) -> Option<Allowed> {
    if entry.moved.is_some() {
        return None;
    }
    let (model, effort) = unanimous(applied, &session.provider, |name| {
        table.kinds.get(&entry.kind).is_some_and(|kind| {
            kind.roles
                .iter()
                .any(|role| matches_role(role, program::rig_removed(name)))
        })
    })?;
    Some(Allowed {
        kind: entry.kind.clone(),
        model,
        effort,
    })
}

/// The newest `applied` line at or before `start`: what stood for a session
/// that started then. None where no line stood, and the session was never
/// under the policy.
fn applied_before(policy: &[Value], start: Utc) -> Option<&Value> {
    policy
        .iter()
        .filter(|line| line["door"] == "applied")
        .filter_map(|line| at(line).map(|when| (when, line)))
        .filter(|(when, _)| *when <= start)
        .max_by_key(|(when, _)| *when)
        .map(|(_, line)| line)
}

/// Whether a session last seen at `last` ran in the window and under the
/// policy: at or after the cutoff, and after the first `applied` line.
fn ran_under_policy(policy: &[Value], last: Option<Utc>, cutoff: Utc) -> bool {
    last.is_some_and(|last| {
        last >= cutoff
            && (applied_before(policy, last).is_some()
                || windows(policy).iter().any(|window| window.0 <= last))
    })
}

/// What `applied` let the session run: what the launcher let it start as,
/// else a hand's kind as the line held it, else its agent's entry in the line,
/// else its provider's launch default, or the research tier, as the line held
/// it.
fn allowed_for<'a>(
    table: &Table,
    city: &Path,
    policy: &'a [Value],
    runs: &Runs<'a>,
    applied: &Value,
    session: &Session,
) -> Result<Standing, String> {
    let hand = is_hand_template(&session.template);
    if let Some(allowed) = launched_as(policy, runs, session, hand) {
        return Ok(Standing::Allowed(allowed));
    }
    if hand
        && let Some(entry) = hands::get(&table.dir(city), &session.alias)?
        && entry
            .session
            .as_deref()
            .is_none_or(|id| session.id.as_deref() == Some(id))
    {
        return Ok(match hand_allowed(table, applied, session, &entry) {
            Some(allowed) => Standing::Allowed(allowed),
            None => Standing::Unknown,
        });
    }
    let listed = applied["agents"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|agent| agent["agent"] == session.template.as_str());
    if let Some(agent) = listed {
        return Ok(Standing::Allowed(Allowed {
            kind: kind_of(table, &session.template),
            model: text(&agent["model"]).unwrap_or_default().to_owned(),
            effort: text(&agent["effort"]).unwrap_or_default().to_owned(),
        }));
    }
    // An agent the line does not name started on its provider's launch
    // default, where the line records one, else on the research tier.
    let started = if applied.get("launch").is_some() {
        recorded(applied, "launch", &session.provider)
    } else {
        research_at(table, applied, &session.provider)
    };
    Ok(match started {
        Some(allowed) => Standing::Allowed(allowed),
        None => Standing::Unknown,
    })
}

fn finding(alias: &str, what: &str, kind: &str, turn: &Turn, model: &str) -> String {
    format!(
        "finding: {alias} {what} let through as {kind} ran {model}@{}",
        turn.effort.as_deref().unwrap_or("unknown")
    )
}

/// The checks that hold for every turn of every agent, whatever it was let
/// through as: a second model, and a faster tier.
fn extras(table: &Table, alias: &str, kind: &str, turn: &Turn, out: &mut Vec<String>) {
    let Some(policy) = &table.policy else {
        return;
    };
    if let Some(advisor) = &turn.advisor {
        let limit = TIERS
            .iter()
            .find(|(_, name)| *name == policy.second)
            .map(|(class, _)| *class);
        let allowed = match (limit, table.model_named(advisor)) {
            (Some(limit), Some(model)) => model.class <= limit,
            _ => false,
        };
        if !allowed {
            out.push(finding(alias, "a second model", kind, turn, advisor));
        }
    }
    if policy.speed == "standard" && turn.speed.as_deref().is_some_and(|s| s != "standard") {
        out.push(finding(alias, "a faster tier", kind, turn, &turn.model));
    }
}

/// A turn against what its agent was let through as.
fn compare(table: &Table, alias: &str, allowed: &Allowed, turn: &Turn, out: &mut Vec<String>) {
    extras(table, alias, &allowed.kind, turn, out);
    if above_model(table, &turn.model, &allowed.model) {
        out.push(finding(
            alias,
            "above its model",
            &allowed.kind,
            turn,
            &turn.model,
        ));
    }
    if turn
        .effort
        .as_deref()
        .is_some_and(|effort| above_effort(effort, &allowed.effort))
    {
        out.push(finding(
            alias,
            "above its effort",
            &allowed.kind,
            turn,
            &turn.model,
        ));
    }
}

/// The `agent` line that let a call through, as an allowance.
fn admitted(policy: &[Value], parent: &str, join: &Join) -> Option<Allowed> {
    let line = policy.iter().find(|line| {
        line["door"] == "agent"
            && line["session"] == parent
            && match join {
                Join::Call(id) => !id.is_empty() && line["call"] == id.as_str(),
                Join::Task(name) => !name.is_empty() && line["task_name"] == name.as_str(),
                Join::Workflow => false,
            }
    })?;
    Some(Allowed {
        kind: text(&line["kind"]).unwrap_or("research").to_owned(),
        model: text(&line["model"]).unwrap_or_default().to_owned(),
        effort: text(&line["effort"]).unwrap_or_default().to_owned(),
    })
}

/// What every session of one audit is read against.
struct Context<'a> {
    table: &'a Table,
    policy: &'a [Value],
    runs: &'a Runs<'a>,
    cutoff: Utc,
}

/// Audit one session's record, appending its lines to the report. `floor` is
/// the research tier its workflow agents are held to, as `applied` held it.
fn audit_session(
    context: &Context,
    session: &Session,
    start: Utc,
    allowed: &Allowed,
    floor: Option<&Allowed>,
    record: &Record,
    report: &mut Report,
) -> Result<(), String> {
    let Context {
        table,
        policy,
        runs,
        cutoff,
    } = *context;
    let alias = session.alias.as_str();
    // The runs that took this conversation up, each from when it was written,
    // and, with none, each `session` line with no run's id: a launch that no
    // run made, which ends a run's allowance from then on.
    let mut later: Vec<(Utc, Option<Allowed>)> = runs
        .named
        .get(session.key.as_str())
        .into_iter()
        .flatten()
        .filter_map(|line| Some((at(line)?, Some(allowed_by(line)?))))
        .collect();
    later.extend(
        policy
            .iter()
            .filter(|line| {
                line["door"] == "session"
                    && line["session"] == session.key.as_str()
                    && line["run"].is_null()
            })
            .filter_map(|line| Some((at(line)?, None))),
    );
    // At one time the run is the later: its line is written before its harness
    // starts.
    later.sort_by_key(|(when, run)| (*when, run.is_some()));
    let mut out: Vec<String> = Vec::new();
    // What each line of `out` was read from, line for line.
    let mut from: Vec<String> = Vec::new();
    let mut switches: Vec<(Utc, String)> = policy
        .iter()
        .filter(|line| line["door"] == "switch" && line["session"] == session.key.as_str())
        .filter_map(|line| Some((at(line)?, text(&line["to_model"])?.to_owned())))
        .collect();
    switches.sort();
    let mut previous: Option<&str> = None;
    let mut changed_to: Option<&str> = None;
    let mut person = false;
    let mut under: Option<usize> = None;
    for turn in &record.turns {
        let run = later
            .iter()
            .rposition(|(written, _)| turn.at.is_none_or(|when| when >= *written))
            .filter(|&index| later[index].1.is_some());
        if under != run {
            // Another harness took the conversation up, on its own model:
            // that is no change inside the session.
            under = run;
            (previous, changed_to) = (None, None);
        }
        let allowed = run
            .and_then(|index| later[index].1.as_ref())
            .unwrap_or(allowed);
        let ran = previous.replace(&turn.model);
        if turn.at.is_some_and(|when| when < cutoff) {
            continue;
        }
        if let Some(when) = turn.at
            && let Some((_, model)) = switches
                .iter()
                .rev()
                .find(|(switched, _)| *switched <= when)
        {
            if !person {
                person = true;
                report.persons += 1;
                out.push(format!("person: {alias} changed to {model}"));
            }
            continue;
        }
        let still_changed = changed_to.is_some_and(|to| same_model(to, &turn.model));
        if ran.is_some_and(|ran| !same_model(ran, &turn.model)) && !still_changed {
            extras(table, alias, &allowed.kind, turn, &mut out);
            out.push(finding(
                alias,
                "a change inside the session",
                &allowed.kind,
                turn,
                &turn.model,
            ));
            changed_to = Some(&turn.model);
        } else if still_changed {
            extras(table, alias, &allowed.kind, turn, &mut out);
        } else {
            compare(table, alias, allowed, turn, &mut out);
        }
    }
    from.resize(out.len(), format!("session {}", session.key));
    let mut unread = false;
    for child in &record.children {
        let admitted = match &child.join {
            Join::Workflow => None,
            join => admitted(policy, &child.parent, join),
        };
        for turn in child
            .turns
            .iter()
            .filter(|turn| turn.at.is_none_or(|when| when >= cutoff))
        {
            match (&child.join, &admitted) {
                (Join::Workflow, _) => match floor {
                    Some(floor) => compare(table, alias, floor, turn, &mut out),
                    None => unread = true,
                },
                (_, Some(line)) => compare(table, alias, line, turn, &mut out),
                (_, None) => {
                    extras(table, alias, "none", turn, &mut out);
                    out.push(finding(alias, "nothing", "none", turn, &turn.model));
                }
            }
        }
        from.resize(
            out.len(),
            format!("agent {} of session {}", child.id, session.key),
        );
    }
    if unread {
        report.unread += 1;
        report.lines.push(format!("unread: {alias}"));
    }
    // One of each line, with everything it was read from.
    let mut said: Vec<(String, Vec<String>)> = Vec::new();
    for (line, source) in out.into_iter().zip(from) {
        match said.iter_mut().find(|(known, _)| *known == line) {
            Some((_, sources)) if !sources.contains(&source) => sources.push(source),
            Some(_) => (),
            None => said.push((line, vec![source])),
        }
    }
    for (line, sources) in said {
        if !line.starts_with(FINDING) {
            report.lines.push(line);
            continue;
        }
        let more = match sources.len() - 1 {
            0 => String::new(),
            others => format!(" and {others} more"),
        };
        let named = format!("{line} (read from {}{more})", sources[0]);
        report.findings += 1;
        report.entries.push(Entry {
            session: session.key.clone(),
            started: start,
            line: named.clone(),
            finding: line,
        });
        report.lines.push(named);
    }
    Ok(())
}

fn home_of(env: &Env, key: &str) -> Option<PathBuf> {
    env.get(OsStr::new(key)).map(PathBuf::from)
}

/// The ids of the Codex children the resolver recorded for a thread, from
/// its `ran` lines: one way a child's rollout is found. A child's own `ran`
/// lines name its children, which `records::codex` follows.
fn children_of(policy: &[Value], thread: &str) -> Vec<String> {
    policy
        .iter()
        .filter(|line| {
            line["door"] == "ran" && line["provider"] == "codex" && line["session"] == thread
        })
        .filter_map(|line| text(&line["child"]).map(str::to_owned))
        .collect()
}

/// The harness's record of a session, or none where it is not found or
/// cannot be read.
fn read_record(env: &Env, policy: &[Value], session: &Session) -> Option<Record> {
    match session.provider.as_str() {
        "claude" => records::claude(&home_of(env, "HOME")?, &session.key),
        "codex" => {
            let home = home_of(env, "CODEX_HOME")
                .or_else(|| home_of(env, "HOME").map(|home| home.join(".codex")))?;
            records::codex(&home, &session.key, &|thread| children_of(policy, thread))
        }
        _ => return None,
    }
    .ok()
    .flatten()
}

/// Audit the city's sessions over the last `since` seconds.
pub fn run(table: &Table, city: &Path, env: &Env, since: u64) -> Result<Report, String> {
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let cutoff = Utc(now.0.saturating_sub(since));
    let policy = record::read(&table.dir(city)).map_err(|error| error.to_string())?;
    let mut report = Report::default();
    let runs = Runs::new(&policy);
    let context = Context {
        table,
        policy: &policy,
        runs: &runs,
        cutoff,
    };
    let (sessions, keyless) = sessions(city, env, &policy)?;
    // The sessions this audit has accounted for with work in the window:
    // read, reported unread, or left out as older than the policy. A row
    // Gas City lists with no key is accounted for by its session.
    let mut accounted: HashSet<String> = HashSet::new();
    let unread = |report: &mut Report, accounted: &mut HashSet<String>, session: &Session| {
        report.unread += 1;
        report.lines.push(format!("unread: {}", session.alias));
        accounted.insert(session.key.clone());
    };
    for session in sessions {
        // A session its `session` line dates before the policy is never read.
        if session.start.is_some_and(|start| {
            applied_before(&policy, start).is_none() && !loading(&policy, start)
        }) {
            accounted.insert(session.key.clone());
            continue;
        }
        let record = read_record(env, &policy, &session);
        let Some(start) = session
            .start
            .or_else(|| record.as_ref().and_then(|record| record.started))
        else {
            // Neither the harness's line nor its record says when the
            // conversation began, so what stood for it is not known.
            if ran_under_policy(&policy, session.last, cutoff) {
                unread(&mut report, &mut accounted, &session);
            }
            continue;
        };
        let ran = later(
            later(session.last, Some(start)),
            record.as_ref().and_then(last_turn),
        )
        .is_some_and(|last| last >= cutoff);
        // A session that started while a fragment was written and not yet
        // known to be loaded may have started on either policy.
        if loading(&policy, start) {
            if ran {
                unread(&mut report, &mut accounted, &session);
            }
            continue;
        }
        let Some(applied) = applied_before(&policy, start) else {
            accounted.insert(session.key.clone());
            continue;
        };
        // A conversation a `policy run` began was let through by its line.
        let standing = match runs.began_as(&session.key) {
            Some(allowed) => Standing::Allowed(allowed),
            None => allowed_for(table, city, &policy, &runs, applied, &session)?,
        };
        let allowed = match standing {
            Standing::Unknown => {
                if ran {
                    unread(&mut report, &mut accounted, &session);
                }
                continue;
            }
            Standing::Allowed(allowed) => allowed,
        };
        match record {
            Some(record) => {
                if ran {
                    accounted.insert(session.key.clone());
                }
                let floor = research_at(table, applied, &session.provider);
                audit_session(
                    &context,
                    &session,
                    start,
                    &allowed,
                    floor.as_ref(),
                    &record,
                    &mut report,
                )?
            }
            None if ran => unread(&mut report, &mut accounted, &session),
            None => (),
        }
    }
    // A row Gas City lists with no key cannot be read by it, and stands for
    // the session its newest `session` line names.
    for row in keyless {
        if ran_under_policy(&policy, row.last, cutoff) && !read_by_line(&policy, &row, &accounted) {
            report.unread += 1;
            report.lines.push(format!("unread: {}", row.alias));
        }
    }
    Ok(report)
}

/// What the audit mailed, one line for each finding, in `audit-mailed.jsonl`
/// beside the file of moves. A finding is the session it was found in, what
/// was found and what ran, which is its line, without what it was read from,
/// with the session's key. A record of an earlier audit holds the line alone.
#[derive(Debug, Serialize, Deserialize)]
struct Mailed {
    #[serde(with = "utc")]
    at: Utc,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    session: Option<String>,
    finding: String,
}

const FINDING: &str = "finding: ";

/// Whether `records` hold `entry` as mailed. A record with the session's key
/// is the entry's alone. A record of the line alone, written before the
/// session's key was kept, cannot say which session it was for, and an alias
/// is used again: it stands for the sessions that had started when it was
/// mailed, and for no later one.
fn mailed_before(records: &[Mailed], entry: &Entry) -> bool {
    records
        .iter()
        .filter(|record| record.finding == entry.finding)
        .any(|record| match &record.session {
            Some(session) => *session == entry.session,
            None => entry.started <= record.at,
        })
}

/// Mail the Mayor once for each finding of `report` not recorded as mailed,
/// and record it as mailed after the mail is sent. A person's change and an
/// unread session are not findings and are not mailed. The first mail that
/// fails stops the run with its error; what was sent before it stays
/// recorded, and what was not sent is sent by the next run. Returns how many
/// were sent.
pub fn mail(
    table: &Table,
    city: &Path,
    env: &Env,
    report: &Report,
    now: Utc,
) -> Result<usize, String> {
    if report.entries.is_empty() {
        return Ok(0);
    }
    locked(&table.dir(city), "audit-mailed.jsonl", |path| {
        let mut mailed: Vec<Mailed> = load_lines::<Mailed>(path)?;
        let mut sent = 0;
        for entry in &report.entries {
            if mailed_before(&mailed, entry) {
                continue;
            }
            if let Err(error) = send(city, env, entry) {
                return Ok(Err(error));
            }
            let record = Mailed {
                at: now,
                session: Some(entry.session.clone()),
                finding: entry.finding.clone(),
            };
            append_lines(path, std::slice::from_ref(&record))?;
            mailed.push(record);
            sent += 1;
        }
        Ok(Ok(sent))
    })
    .map_err(|error| error.to_string())?
}

/// Mail the Mayor one finding. The dedup key is the session's key with the
/// finding, so that a run that stops between the send and the record does not
/// send it twice, and another session of the same alias is not taken for it.
fn send(city: &Path, env: &Env, entry: &Entry) -> Result<(), String> {
    let line = entry.line.as_str();
    let alias = line
        .strip_prefix(FINDING)
        .and_then(|rest| rest.split(' ').next())
        .unwrap_or("a session");
    let subject = format!("policy audit: {alias} ran what nothing let through");
    let body = format!(
        "{line}\n\nThe policy audit found work that ran above what its kind let through, \
         or with nothing that let it through. A finding that keeps coming back is a seam \
         in the pack or a reason to change the table."
    );
    let dedup = format!("weforge.policy-audit:{}:{}", entry.session, entry.finding);
    program::gc(
        city,
        env,
        &[
            "mail",
            "send",
            "mayor",
            "--notify",
            "--from",
            ORDER_MAIL_SENDER,
            "--dedup",
            &dedup,
            "-s",
            &subject,
            "-m",
            &body,
        ],
    )
    .map(|_| ())
    .map_err(|error| format!("mailing the Mayor of {alias}: gc mail send: {error}"))
}
