//! `policy audit`: what ran in the city's sessions against what the policy
//! let through.
//!
//! The sessions are those Gas City lists together with those the resolver
//! wrote a `session` line for, so that a session Gas City no longer lists is
//! still read. Each is held to the policy it started under: the newest
//! `applied` line before its start. A session that started before the first
//! `applied` line was never under the policy and is left out. A session no
//! harness record is found for is `unread`, never a finding.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ORDER_MAIL_SENDER;
use crate::capacity::Env;
use crate::capacity::readings::{append_lines, load_lines, locked, utc};
use crate::capacity::table::Table;
use crate::clock::Utc;

use super::records::{self, Join, Record, Turn};
use super::{TIERS, hands, matches_role, program, record};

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
    /// The finding's line, as it is printed.
    pub line: String,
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
    provider: String,
    start: Utc,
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

/// The sessions Gas City lists, then those only the resolver's file knows.
fn sessions(city: &Path, env: &Env, policy: &[Value]) -> Result<Vec<Session>, String> {
    let listing = program::gc(city, env, &["session", "list", "--json", "--state", "all"])?;
    let listing: Value = serde_json::from_str(&listing.stdout)
        .map_err(|error| format!("gc's session listing is not JSON: {error}"))?;
    let mut found: Vec<Session> = Vec::new();
    for row in listing["sessions"].as_array().into_iter().flatten() {
        let (Some(key), Some(start)) = (
            text(&row["session_key"]),
            text(&row["created_at"]).and_then(|at| Utc::parse(at).ok()),
        ) else {
            continue;
        };
        found.push(Session {
            key: key.to_owned(),
            id: text(&row["id"]).map(str::to_owned),
            alias: text(&row["agent_name"])
                .or_else(|| text(&row["id"]))
                .unwrap_or(key)
                .to_owned(),
            template: text(&row["template"]).unwrap_or_default().to_owned(),
            provider: text(&row["provider"]).unwrap_or_default().to_owned(),
            start,
        });
    }
    for line in policy.iter().filter(|line| line["door"] == "session") {
        let (Some(key), Some(start)) = (text(&line["session"]), at(line)) else {
            continue;
        };
        if found.iter().any(|session| session.key == key) {
            continue;
        }
        found.push(Session {
            key: key.to_owned(),
            id: None,
            alias: text(&line["alias"]).unwrap_or(key).to_owned(),
            template: text(&line["template"]).unwrap_or_default().to_owned(),
            provider: text(&line["provider"]).unwrap_or_default().to_owned(),
            start,
        });
    }
    Ok(found)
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
    match (table.model(ran), table.model(allowed)) {
        (Some(ran), Some(allowed)) => ran.class > allowed.class,
        _ => ran != allowed,
    }
}

fn above_effort(ran: &str, allowed: &str) -> bool {
    let position = |effort: &str| EFFORTS.iter().position(|&known| known == effort);
    match (position(ran), position(allowed)) {
        (Some(ran), Some(allowed)) => ran > allowed,
        _ => ran != allowed,
    }
}

/// The session whose `session` line a `run` line leads to: the first of the
/// same alias and provider at or after it. The launcher writes its `run` line
/// before the harness it starts writes that harness's `session` line, so a
/// second harness's `run` line is the one that harness began under, though it
/// carries the alias, template and Gas City id of the session that started it.
fn owner<'a>(policy: &'a [Value], run: &Value) -> Option<&'a str> {
    let when = at(run)?;
    policy
        .iter()
        .filter(|line| {
            line["door"] == "session"
                && line["alias"] == run["alias"]
                && line["provider"] == run["provider"]
        })
        .filter_map(|line| Some((at(line).filter(|&at| at >= when)?, text(&line["session"])?)))
        .min_by_key(|&(at, _)| at)
        .map(|(_, key)| key)
}

/// What the launcher let a session start as: the `run` line it wrote for it.
/// The line holds the kind, model and effort the launcher resolved, a move
/// the Mayor made included, so that nothing is stepped on a ladder afterwards
/// and a kind no role lists is as plain as any. It is the allowance of a hand
/// and of a second harness a session started, which `policy run` starts with
/// the kind it was given.
///
/// A line belongs to the session whose `session` line follows it (`owner`),
/// where there is one. A hand Gas City lists is found by Gas City's id for it
/// in the line, the newest of its own, since the launcher runs after Gas City
/// lists the session; any session is found by its alias on its provider, the
/// newest line it owns. A line a later harness owns is not the starting
/// session's, though it carries that session's id, and a session the launcher
/// did not start has no line.
fn launched_as(policy: &[Value], session: &Session, hand: bool) -> Option<Allowed> {
    let runs = || {
        policy
            .iter()
            .filter(|line| line["door"] == "run" && line["provider"] == session.provider.as_str())
    };
    let by_id = session.id.as_deref().filter(|_| hand).and_then(|id| {
        runs()
            .filter(|line| line["session"] == id)
            .filter(|line| owner(policy, line).is_none_or(|key| key == session.key))
            .max_by_key(|line| at(line))
    });
    let line = by_id.or_else(|| {
        runs()
            .filter(|line| line["alias"] == session.alias.as_str())
            .filter(|line| owner(policy, line) == Some(session.key.as_str()))
            .max_by_key(|line| at(line))
    })?;
    Some(Allowed {
        kind: text(&line["kind"])?.to_owned(),
        model: text(&line["model"])?.to_owned(),
        effort: text(&line["effort"])?.to_owned(),
    })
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
    let (model, effort) = unanimous(applied, provider, |name| kind_of(table, name) == "research")?;
    Some(Allowed {
        kind: "research".into(),
        model,
        effort,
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

/// The newest `applied` line before the session's start: what stood for it.
/// None where no line stood, and the session was never under the policy.
fn applied_before<'a>(policy: &'a [Value], session: &Session) -> Option<&'a Value> {
    policy
        .iter()
        .filter(|line| line["door"] == "applied")
        .filter_map(|line| at(line).map(|when| (when, line)))
        .filter(|(when, _)| *when <= session.start)
        .max_by_key(|(when, _)| *when)
        .map(|(_, line)| line)
}

/// What `applied` let the session run: what the launcher let it start as,
/// else a hand's kind as the line held it, else its agent's entry in the line,
/// else the research tier as the line held it.
fn allowed_for(
    table: &Table,
    city: &Path,
    policy: &[Value],
    applied: &Value,
    session: &Session,
) -> Result<Standing, String> {
    let name = program::rig_removed(&session.template);
    let hand = matches_role("hand", name);
    if let Some(allowed) = launched_as(policy, session, hand) {
        return Ok(Standing::Allowed(allowed));
    }
    if hand && let Some(entry) = hands::get(&table.dir(city), &session.alias)? {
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
    Ok(match research_at(table, applied, &session.provider) {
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
        let allowed = match (limit, table.model(advisor)) {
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
    cutoff: Utc,
}

/// Audit one session's record, appending its lines to the report. `floor` is
/// the research tier its workflow agents are held to, as `applied` held it.
fn audit_session(
    context: &Context,
    session: &Session,
    allowed: &Allowed,
    floor: Option<&Allowed>,
    record: &Record,
    report: &mut Report,
) -> Result<(), String> {
    let Context {
        table,
        policy,
        cutoff,
    } = *context;
    let alias = session.alias.as_str();
    let mut out: Vec<String> = Vec::new();
    let mut switches: Vec<(Utc, String)> = policy
        .iter()
        .filter(|line| line["door"] == "switch" && line["session"] == session.key.as_str())
        .filter_map(|line| Some((at(line)?, text(&line["to_model"])?.to_owned())))
        .collect();
    switches.sort();
    let mut previous: Option<&str> = None;
    let mut changed_to: Option<&str> = None;
    let mut person = false;
    for turn in &record.turns {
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
        if ran.is_some_and(|ran| ran != turn.model) && changed_to != Some(turn.model.as_str()) {
            extras(table, alias, &allowed.kind, turn, &mut out);
            out.push(finding(
                alias,
                "a change inside the session",
                &allowed.kind,
                turn,
                &turn.model,
            ));
            changed_to = Some(&turn.model);
        } else if changed_to == Some(turn.model.as_str()) {
            extras(table, alias, &allowed.kind, turn, &mut out);
        } else {
            compare(table, alias, allowed, turn, &mut out);
        }
    }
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
    }
    if unread {
        report.unread += 1;
        report.lines.push(format!("unread: {alias}"));
    }
    let mut seen = HashSet::new();
    for line in out {
        if seen.insert(line.clone()) {
            if line.starts_with(FINDING) {
                report.findings += 1;
                report.entries.push(Entry {
                    session: session.key.clone(),
                    started: session.start,
                    line: line.clone(),
                });
            }
            report.lines.push(line);
        }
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
    let context = Context {
        table,
        policy: &policy,
        cutoff,
    };
    for session in sessions(city, env, &policy)? {
        let Some(applied) = applied_before(&policy, &session) else {
            continue;
        };
        let allowed = match allowed_for(table, city, &policy, applied, &session)? {
            Standing::Unknown => {
                if session.start >= cutoff {
                    report.unread += 1;
                    report.lines.push(format!("unread: {}", session.alias));
                }
                continue;
            }
            Standing::Allowed(allowed) => allowed,
        };
        match read_record(env, &policy, &session) {
            Some(record) => {
                let floor = research_at(table, applied, &session.provider);
                audit_session(
                    &context,
                    &session,
                    &allowed,
                    floor.as_ref(),
                    &record,
                    &mut report,
                )?
            }
            None if session.start >= cutoff => {
                report.unread += 1;
                report.lines.push(format!("unread: {}", session.alias));
            }
            None => (),
        }
    }
    Ok(report)
}

/// What the audit mailed, one line for each finding, in `audit-mailed.jsonl`
/// beside the file of moves. A finding is the session it was found in, what
/// was found and what ran, which is its line with the session's key. A record
/// of an earlier audit holds the line alone.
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
        .filter(|record| record.finding == entry.line)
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
                finding: entry.line.clone(),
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
/// line, so that a run that stops between the send and the record does not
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
    let dedup = format!("weforge.policy-audit:{}:{line}", entry.session);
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
