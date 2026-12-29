//! The look: the accounts read at the moment it is asked, the host, and, in a
//! city, its work. It needs no table, and the accounts need no Gas City.

use std::path::Path;

use serde_json::{Value, json};

use super::readings::{self, Reading, Run, Snapshot};
use super::{for_now::Moves, in_force, table::Table};
use crate::clock::Utc;
use crate::harness::{self, Harness, Window};
use crate::machine::{self, Machine};
use crate::process::Env;
use crate::work::{self, pipeline::Pipeline, pipeline::Stores, queue::Rows};

/// Read, record and print. 0 is a full page; 1 one that names what it could not
/// read of the city or could not record; an account not read is on the page.
pub fn run(city: Option<&Path>, env: &Env, as_json: bool) -> i32 {
    let answers = readings::ask(env);
    let now = match Utc::now(env) {
        Ok(now) => now,
        Err(error) => {
            eprintln!("weforge-models: {error}");
            return 2;
        }
    };
    let (snapshot, recorded) = match city {
        Some(city) => readings::record(city, answers, now),
        None => (readings::take(answers, &[], now), Ok(())),
    };
    if let Err(error) = &recorded {
        eprintln!("weforge-models: the reading could not be recorded: {error}");
    }
    let machine = machine::read(&machine::root(env));
    let work = city.map(|city| work::read(city, env));
    let unreadable = work
        .as_ref()
        .is_some_and(|(_, pipeline)| !pipeline.unreadable.is_empty());
    let mut moves = city
        .and_then(|city| Moves::read(in_force::path(city).parent()?).ok())
        .unwrap_or_default();
    moves.expire(now);
    let held = city.map(in_force::held_roles).unwrap_or_default();
    let missing = city
        .and_then(|city| {
            let table = Table::read(&city.join("models.toml")).ok()?;
            in_force::missing_roles(city, env, &table).ok()
        })
        .unwrap_or_default();
    if as_json {
        let mut page = page_json(&snapshot, &machine, work.as_ref());
        if !moves.entries.is_empty() {
            page["for_now"] = json!(moves.entries);
        }
        if !held.is_empty() {
            page["held"] = json!(held);
        }
        if !missing.is_empty() {
            page["missing_roles"] = json!(missing);
        }
        println!("{page}");
    } else {
        print!("{}", accounts_text(&snapshot, &held));
        for entry in &moves.entries {
            println!("for now  {entry}");
        }
        for role in missing {
            println!("no agent for table role {role}");
        }
        println!("machine  {}", machine.text());
        if let Some((stores, pipeline)) = &work {
            print!("{}", work_text(stores, pipeline, now));
        }
    }
    i32::from(unreadable || recorded.is_err())
}

fn page_json(snapshot: &Snapshot, machine: &Machine, work: Option<&(Stores, Pipeline)>) -> Value {
    let mut page = json!(snapshot);
    page["machine"] = json!(machine);
    if let Some((stores, pipeline)) = work {
        page["queue"] = json!(Rows::new(stores.rows(), true, snapshot.at).queue());
        page["queues"] = json!({"briefed": pipeline.queues.0, "queued": pipeline.queues.1});
        page["pipeline"] = work::pipeline_json(pipeline);
        page["running"] = work::running_json(&pipeline.running);
        page["unreadable"] = json!(pipeline.unreadable);
    }
    page
}

/// The page from `Next` down.
fn work_text(stores: &Stores, pipeline: &Pipeline, now: Utc) -> String {
    let rows = Rows::new(stores.rows(), true, now);
    [
        work::queue_text(&rows.queue()),
        work::stages_text(pipeline),
        work::running_text(&pipeline.running),
        work::unreadable_text(pipeline),
    ]
    .concat()
}

fn accounts_text(snapshot: &Snapshot, held: &std::collections::BTreeMap<String, usize>) -> String {
    let now = snapshot.at;
    let mut out = format!(
        "{:<23}left   {:<23}last 3 h   a run there\n",
        now.time_of_day(),
        "until"
    );
    for (harness, reading) in harness::ALL.iter().zip(&snapshot.accounts) {
        out.push_str(&account_text(
            harness,
            reading,
            now,
            held.get(harness.name).copied(),
        ));
    }
    out
}

fn account_text(harness: &Harness, reading: &Reading, now: Utc, held: Option<usize>) -> String {
    let mut out = String::new();
    let mut title = harness.title;
    // The last column is the account's: said once, on its first window.
    let mut aside = match (&reading.failure, reading.run, reading.read_at) {
        (Some(failure), _, read_at) => {
            out.push_str(&format!("{title:<9}NO READING NOW: {failure}\n"));
            title = "";
            read_at.map(|at| format!("read {} ago", age(now.since(at))))
        }
        (None, run, _) => run.map(|run| {
            match run {
                Run::Free => "free",
                Run::Stops => "stops",
                Run::Paid => "WOULD BE PAID",
                Run::Unknown => "used up, credit not known",
            }
            .to_owned()
        }),
    };
    if let Some(count) = held {
        let previous = aside.take().unwrap_or_default();
        aside = Some(format!("{previous}   held: {count} roles"));
    }
    for window in &reading.windows {
        let aside = aside.take().unwrap_or_default();
        let line = format!(
            "{title:<9}{:<14}{}{aside}",
            window.name,
            window_text(window, now)
        );
        out.push_str(line.trim_end());
        out.push('\n');
        title = "";
    }
    if let Some(aside) = aside {
        out.push_str(&format!("{title:<9}{aside}\n"));
    }
    out
}

/// What is left, until when and how it moved, padded to the last column.
fn window_text(window: &Window, now: Utc) -> String {
    let until = window.until.map(|until| {
        let away = until.since(now);
        let day = if away.abs() < 24 * 3600 {
            until.time_of_day()
        } else {
            until.weekday_time()
        };
        (day, away)
    });
    let Some(left) = window.left else {
        let renewed = until.map_or_else(String::new, |(at, _)| format!(" {at}"));
        return format!("{:<40}", format!("renewed{renewed}, not read since"));
    };
    let until = until.map_or_else(String::new, |(at, away)| format!("{at}, in {}", span(away)));
    let change = match window.change {
        Some(change) if change < 0 => format!("−{}", -change),
        Some(change) if change > 0 => format!("+{change}"),
        Some(change) => change.to_string(),
        None => String::new(),
    };
    format!("{left:>3}%   {until:<23}{change:>4}       ")
}

/// A span to come, in its largest whole unit.
fn span(seconds: i64) -> String {
    match seconds {
        86_400.. => format!("{} d", seconds / 86_400),
        3_600.. => format!("{} h", seconds / 3_600),
        _ => format!("{} min", seconds / 60),
    }
}

/// How long ago, in its two largest units.
fn age(seconds: i64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3_600 % 24, seconds / 60 % 60);
    match (days, hours) {
        (0, 0) => format!("{minutes} min"),
        (0, _) => format!("{hours} h {minutes} min"),
        _ => format!("{days} d {hours} h"),
    }
}
