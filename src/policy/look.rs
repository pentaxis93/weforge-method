//! `policy look`: what one named session and its agents ran, against what the
//! policy let them run.
//!
//! The session is found in the resolver's file and only its own record is
//! opened. What it was let through as is read from that file too: the `run`
//! line that started or resumed it, a hand's launch line, or the `applied`
//! line that stood when its conversation began, and for an agent the `agent`
//! line of its call. Where a record or an allowance is missing the look says
//! `unread` and why, and reports no finding in its place.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::capacity::Env;
use crate::capacity::table::{Table, same_model};
use crate::clock::Utc;

use super::records::{self, Join, Record, Turn};
use super::{TIERS, is_hand_template, matches_role, program, record};

/// Every effort either harness takes, lowest first.
const EFFORTS: [&str; 7] = ["none", "minimal", "low", "medium", "high", "xhigh", "max"];

/// How far a harness's start may stand from the line that records it: Gas
/// City starts sessions apart from its tick, so one may still start on the
/// old configuration after a reload's answer, and a harness may stamp its
/// first turn a moment before its `session` line.
const BOOT_GRACE: u64 = 120;

/// Why a turn older than its conversation's first `session` line is not
/// judged: the conversation was taken up again, and no line says what it was
/// let through as before.
const UNRECORDED: &str = "it ran turns before its first session line on record";

/// What a session or an agent may run, and the kind it was let through as.
#[derive(Clone)]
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

fn lines_of<'a>(policy: &'a [Value], door: &'a str) -> impl Iterator<Item = &'a Value> {
    policy.iter().filter(move |line| line["door"] == door)
}

/// The key of the session `name` names: a harness's own key, or an alias, for
/// its newest conversation that no `policy run` started.
fn key_of<'a>(policy: &'a [Value], name: &str) -> Option<&'a str> {
    lines_of(policy, "session")
        .find(|line| line["session"] == name)
        .or_else(|| {
            lines_of(policy, "session")
                .filter(|line| line["alias"] == name && line["run"].is_null())
                .max_by_key(|line| at(line))
        })
        .and_then(|line| text(&line["session"]))
}

/// The first `session` line of a key, which is when its conversation began.
fn first_session_line<'a>(policy: &'a [Value], key: &str) -> Option<(&'a Value, Utc)> {
    lines_of(policy, "session")
        .filter(|line| line["session"] == key)
        .filter_map(|line| Some((line, at(line)?)))
        .min_by_key(|&(_, when)| when)
}

/// The kind, model and effort a `run` line holds.
fn allowed_by(line: &Value) -> Option<Allowed> {
    Some(Allowed {
        kind: text(&line["kind"])?.to_owned(),
        model: text(&line["model"])?.to_owned(),
        effort: text(&line["effort"])?.to_owned(),
    })
}

/// The `policy run` lines that stand for the conversation `key`, oldest
/// first. A line is the session's that it names as `harness_session`, or else
/// the one whose `session` line first carries its id back: a harness started
/// below that one inherits the id and gets nothing by it.
fn runs_of<'a>(policy: &'a [Value], key: &str) -> Vec<&'a Value> {
    let mut runs: Vec<&Value> = lines_of(policy, "run")
        .filter(|run| {
            let Some(id) = text(&run["run"]) else {
                return false;
            };
            if let Some(named) = text(&run["harness_session"]) {
                return named == key;
            }
            lines_of(policy, "session")
                .filter(|line| line["run"] == id)
                .min_by_key(|line| at(line))
                .is_some_and(|line| line["provider"] == run["provider"] && line["session"] == key)
        })
        .collect();
    runs.sort_by_key(|line| at(line));
    runs
}

/// The launcher's lines for a hand: each `run` line marked `hand` whose next
/// `session` line of its alias and provider is this conversation's, oldest
/// first. The launcher writes one before the harness it starts writes that
/// line.
fn launch_lines<'a>(policy: &'a [Value], alias: &str, provider: &str, key: &str) -> Vec<&'a Value> {
    let mut launches: Vec<&Value> = lines_of(policy, "run")
        .filter(|run| run["hand"] == true && run["alias"] == alias && run["provider"] == provider)
        .filter(|run| {
            let Some(written) = at(run) else {
                return false;
            };
            lines_of(policy, "session")
                .filter(|line| {
                    line["alias"] == alias && line["provider"] == provider && line["run"].is_null()
                })
                .filter(|line| at(line).is_some_and(|when| when >= written))
                .min_by_key(|line| at(line))
                .is_some_and(|line| line["session"] == key)
        })
        .collect();
    launches.sort_by_key(|line| at(line));
    launches
}

/// The newest `applied` line at or before `start`.
fn applied_before(policy: &[Value], start: Utc) -> Option<&Value> {
    lines_of(policy, "applied")
        .filter(|line| at(line).is_some_and(|when| when <= start))
        .max_by_key(|line| at(line))
}

/// Whether a session that started at `start` may have started on either of
/// two fragments: between a fragment's writing and its reload's answer, or
/// after one that no reload loaded.
fn loading(policy: &[Value], start: Utc) -> bool {
    let wrote = |line: &Value| line["written"].as_str().and_then(|at| Utc::parse(at).ok());
    let unanswered = lines_of(policy, "applied").any(|line| {
        wrote(line).is_some_and(|written| written <= start)
            && at(line).is_some_and(|answered| start.0 < answered.0.saturating_add(BOOT_GRACE))
    });
    let mut settled: Vec<&Value> = lines_of(policy, "applied")
        .filter(|line| at(line).is_some_and(|when| when <= start))
        .filter(|line| wrote(line).is_some() || line["loaded"] != false)
        .collect();
    settled.sort_by_key(|line| at(line));
    let mut newest = settled.into_iter().rev();
    let Some(last) = newest.next() else {
        return unanswered;
    };
    // So soon after the reload that ended such a window, a harness may still
    // start on what came before.
    let just_loaded = at(last).is_some_and(|loaded| start.0 < loaded.0.saturating_add(BOOT_GRACE));
    unanswered
        || last["loaded"] == false
        || just_loaded
            && newest
                .next()
                .is_some_and(|before| before["loaded"] == false)
}

/// The `applied` line that stood for a conversation that began at `start`.
fn stood(policy: &[Value], start: Utc) -> Result<&Value, &'static str> {
    if loading(policy, start) {
        return Err("it started while a routes fragment was loading");
    }
    applied_before(policy, start).ok_or("it started before the first routes fragment on record")
}

/// What an `applied` line records for `provider` under `key`, `floors` or
/// `launch`.
fn recorded(applied: &Value, key: &str, provider: &str) -> Option<Allowed> {
    let start = applied.get(key)?.get(provider)?;
    Some(Allowed {
        kind: "research".into(),
        model: text(&start["model"])?.to_owned(),
        effort: text(&start["effort"])?.to_owned(),
    })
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

/// One conversation as the resolver's file knows it.
struct Session<'a> {
    key: &'a str,
    alias: &'a str,
    template: &'a str,
    provider: &'a str,
    first: &'a Value,
    start: Utc,
}

impl Session<'_> {
    fn predates(&self, turn: &Turn) -> bool {
        turn.at
            .is_some_and(|at| at.0.saturating_add(BOOT_GRACE) < self.start.0)
    }
}

/// What the policy let the conversation run, before any run that took it up
/// later, each from when it was written: the line of the run that began it, or
/// else of each launch of a hand, or else what the `applied` line that stood
/// gave its agent, else its provider. Never empty.
fn allowed_for(
    table: &Table,
    policy: &[Value],
    runs: &[&Value],
    session: &Session,
) -> Result<Vec<(Option<Utc>, Allowed)>, &'static str> {
    let began = runs.iter().find(|run| run["run"] == session.first["run"]);
    if let Some(allowed) = began.and_then(|run| allowed_by(run)) {
        return Ok(vec![(None, allowed)]);
    }
    let launches: Vec<_> = launch_lines(policy, session.alias, session.provider, session.key)
        .into_iter()
        .filter_map(|line| Some((at(line), allowed_by(line)?)))
        .collect();
    if !launches.is_empty() {
        return Ok(launches);
    }
    if is_hand_template(session.template) {
        return Err("no launch line of this hand is on record");
    }
    let applied = stood(policy, session.start)?;
    let listed = applied["agents"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|agent| agent["agent"] == session.template);
    if let Some(agent) = listed {
        let allowed = Allowed {
            kind: kind_of(table, session.template),
            model: text(&agent["model"]).unwrap_or_default().to_owned(),
            effort: text(&agent["effort"]).unwrap_or_default().to_owned(),
        };
        return Ok(vec![(None, allowed)]);
    }
    // An agent the line does not name started on its provider's launch default.
    recorded(applied, "launch", session.provider)
        .map(|allowed| vec![(None, allowed)])
        .ok_or("the fragment on record gives its provider no model")
}

/// The allowance of `held` in force at `when`, else its first.
fn in_force(held: &[(Option<Utc>, Allowed)], when: Option<Utc>) -> &Allowed {
    let newest = held
        .iter()
        .rev()
        .find(|(from, _)| when.is_none_or(|when| *from <= Some(when)));
    &newest.unwrap_or(&held[0]).1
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

fn effort(turn: &Turn) -> &str {
    turn.effort.as_deref().unwrap_or("unknown")
}

/// What the look has found, one of each line.
#[derive(Default)]
struct Report {
    ran: Vec<String>,
    /// The findings, each with the first record that shows it.
    findings: Vec<(String, String)>,
    notes: Vec<String>,
}

impl Report {
    fn add(into: &mut Vec<String>, line: String) {
        if !into.contains(&line) {
            into.push(line);
        }
    }

    fn finding(&mut self, source: &str, line: String) {
        if !self.findings.iter().any(|(found, _)| *found == line) {
            self.findings.push((line, source.to_owned()));
        }
    }

    fn unread(&mut self, alias: &str, why: &str) {
        Self::add(&mut self.notes, format!("unread: {alias}: {why}"));
    }
}

/// One record being read: the session's own or an agent's.
struct Reading<'a> {
    table: &'a Table,
    alias: &'a str,
    source: String,
}

impl Reading<'_> {
    fn found(&self, report: &mut Report, what: &str, kind: &str, turn: &Turn, model: &str) {
        report.finding(
            &self.source,
            format!(
                "finding: {} {what} let through as {kind} ran {model}@{}",
                self.alias,
                effort(turn)
            ),
        );
    }

    /// The checks that hold whatever the turn was let through as: a second
    /// model, and a faster tier.
    fn extras(&self, report: &mut Report, kind: &str, turn: &Turn) {
        let Some(policy) = &self.table.policy else {
            return;
        };
        if let Some(advisor) = &turn.advisor {
            let limit = TIERS
                .iter()
                .find(|(_, name)| *name == policy.second)
                .map(|(class, _)| *class);
            let allowed = match (limit, self.table.model_named(advisor)) {
                (Some(limit), Some(model)) => model.class <= limit,
                _ => false,
            };
            if !allowed {
                self.found(report, "a second model", kind, turn, advisor);
            }
        }
        if policy.speed == "standard" && turn.speed.as_deref().is_some_and(|s| s != "standard") {
            self.found(report, "a faster tier", kind, turn, &turn.model);
        }
    }

    /// A turn against what it was let through as.
    fn compare(&self, report: &mut Report, allowed: &Allowed, turn: &Turn) {
        self.extras(report, &allowed.kind, turn);
        if above_model(self.table, &turn.model, &allowed.model) {
            self.found(report, "above its model", &allowed.kind, turn, &turn.model);
        }
        if turn
            .effort
            .as_deref()
            .is_some_and(|ran| above_effort(ran, &allowed.effort))
        {
            self.found(report, "above its effort", &allowed.kind, turn, &turn.model);
        }
    }
}

/// The `agent` line that let a call through, as an allowance.
fn admitted(policy: &[Value], parent: &str, join: &Join) -> Option<Allowed> {
    let line = lines_of(policy, "agent").find(|line| {
        line["session"] == parent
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

/// The session's own turns, each against what stood for it then.
fn own_turns(
    table: &Table,
    policy: &[Value],
    session: &Session,
    record: &Record,
    report: &mut Report,
) {
    let runs = runs_of(policy, session.key);
    let base = allowed_for(table, policy, &runs, session);
    // The runs that took the conversation up, each from when it was written,
    // and each launch that no run made, which ends a run's allowance.
    let mut later: Vec<(Utc, Option<Allowed>)> = runs
        .iter()
        .filter_map(|line| Some((at(line)?, Some(allowed_by(line)?))))
        .chain(
            lines_of(policy, "session")
                .filter(|line| line["session"] == session.key && line["run"].is_null())
                .filter_map(|line| Some((at(line)?, None))),
        )
        .collect();
    // At one time the run is the later: its line is written before its harness
    // starts.
    later.sort_by_key(|(when, run)| (*when, run.is_some()));
    let reading = Reading {
        table,
        alias: session.alias,
        source: format!("session {}", session.key),
    };
    for turn in &record.turns {
        Report::add(
            &mut report.ran,
            format!("ran: {}@{}", turn.model, effort(turn)),
        );
        if session.predates(turn) {
            report.unread(session.alias, UNRECORDED);
            continue;
        }
        // A person changed the model: what follows is their choice.
        let switched = turn.at.and_then(|when| {
            lines_of(policy, "switch")
                .filter(|line| line["session"] == session.key)
                .filter(|line| at(line).is_some_and(|switched| switched <= when))
                .max_by_key(|line| at(line))
                .and_then(|line| text(&line["to_model"]))
        });
        if let Some(model) = switched {
            let line = format!("person: {} changed to {model}", session.alias);
            Report::add(&mut report.notes, line);
            continue;
        }
        let resumed = later
            .iter()
            .rev()
            .find(|(written, _)| turn.at.is_none_or(|when| when >= *written))
            .and_then(|(_, run)| run.as_ref());
        let held = || match &base {
            Ok(held) => Ok(in_force(held, turn.at)),
            Err(why) => Err(*why),
        };
        match resumed.map_or_else(held, Ok) {
            Ok(allowed) => reading.compare(report, allowed, turn),
            Err(why) => report.unread(session.alias, why),
        }
    }
}

/// The turns of each agent the session started, against the line that let it
/// through. A workflow's agent is held to the research tier.
fn agent_turns(
    table: &Table,
    policy: &[Value],
    session: &Session,
    record: &Record,
    report: &mut Report,
) {
    let floor = stood(policy, session.start)
        .ok()
        .and_then(|applied| recorded(applied, "floors", session.provider));
    for child in &record.children {
        let line = admitted(policy, &child.parent, &child.join);
        let reading = Reading {
            table,
            alias: session.alias,
            source: format!("agent {} of session {}", child.id, session.key),
        };
        for turn in &child.turns {
            Report::add(
                &mut report.ran,
                format!("ran: {}@{} (agent {})", turn.model, effort(turn), child.id),
            );
            if session.predates(turn) {
                report.unread(session.alias, UNRECORDED);
                continue;
            }
            match (&child.join, &line, &floor) {
                (Join::Workflow, _, Some(floor)) => reading.compare(report, floor, turn),
                (Join::Workflow, _, None) => report.unread(
                    session.alias,
                    "no research tier is on record for its workflow's agents",
                ),
                (_, Some(line), _) => reading.compare(report, line, turn),
                (_, None, _) => {
                    reading.extras(report, "none", turn);
                    reading.found(report, "nothing", "none", turn, &turn.model);
                }
            }
        }
    }
}

fn home_of(env: &Env, key: &str) -> Option<PathBuf> {
    env.get(OsStr::new(key)).map(PathBuf::from)
}

/// The ids of the Codex children the resolver recorded for a thread, from
/// its `ran` lines: one way a child's rollout is found. A child's own `ran`
/// lines name its children, which `records::codex` follows.
fn children_of(policy: &[Value], thread: &str) -> Vec<String> {
    lines_of(policy, "ran")
        .filter(|line| line["provider"] == "codex" && line["session"] == thread)
        .filter_map(|line| text(&line["child"]).map(str::to_owned))
        .collect()
}

/// The harness's record of the session, or why it cannot be read.
fn read_record(env: &Env, policy: &[Value], session: &Session) -> Result<Record, String> {
    let read = match session.provider {
        "claude" => home_of(env, "HOME").map(|home| records::claude(&home, session.key)),
        "codex" => home_of(env, "CODEX_HOME")
            .or_else(|| home_of(env, "HOME").map(|home| home.join(".codex")))
            .map(|home| records::codex(&home, session.key, &|id| children_of(policy, id))),
        other => return Err(format!("{other} keeps no record this reads")),
    };
    match read {
        Some(Ok(Some(record))) => Ok(record),
        Some(Ok(None)) | None => Err(format!(
            "{}'s record of session {} is not found",
            session.provider, session.key
        )),
        Some(Err(error)) => Err(error.to_string()),
    }
}

/// Look at the session `name` names, and report what it and its agents ran
/// and what of that nothing let through.
pub fn run(table: &Table, city: &Path, env: &Env, name: &str) -> Result<String, String> {
    let policy = record::read(&table.dir(city)).map_err(|error| error.to_string())?;
    let Some((key, (first, start))) =
        key_of(&policy, name).and_then(|key| Some((key, first_session_line(&policy, key)?)))
    else {
        return Ok(format!(
            "unread: {name}: no session line of the resolver's file names it\n"
        ));
    };
    let session = Session {
        key,
        alias: text(&first["alias"]).unwrap_or(key),
        template: text(&first["template"]).unwrap_or_default(),
        provider: text(&first["provider"]).unwrap_or_default(),
        first,
        start,
    };
    let mut report = Report::default();
    let read = read_record(env, &policy, &session);
    match &read {
        Ok(record) => {
            own_turns(table, &policy, &session, record, &mut report);
            agent_turns(table, &policy, &session, record, &mut report);
        }
        Err(why) => report.unread(session.alias, why),
    }
    let mut lines = vec![format!(
        "session: {} {} {key}",
        session.alias, session.provider
    )];
    lines.append(&mut report.ran);
    for (finding, source) in &report.findings {
        lines.push(format!("{finding} (read from {source})"));
    }
    lines.append(&mut report.notes);
    if read.is_ok() {
        lines.push(format!("look: {} findings", report.findings.len()));
    }
    Ok(lines.join("\n") + "\n")
}
