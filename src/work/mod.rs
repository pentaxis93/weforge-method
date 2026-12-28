//! The work of the city from its stores: what can start, the stages and what
//! runs, as the Mayor reads them.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::process::{self, Env};
use crate::workflow::{self, StoreRead};
use pipeline::{Pipeline, Reason, Running, Stage, Stores};
use queue::Queue;

pub mod pipeline;
pub mod queue;

const STAGES: [Stage; 5] = [
    Stage::Briefed,
    Stage::Brainstorm,
    Stage::Queued,
    Stage::Plan,
    Stage::Build,
];

/// Read every scope once and place each open feature in its stage.
pub fn read(city: &Path, env: &Env) -> (Stores, Pipeline) {
    let (stores, unreadable) = pipeline::read(city, env);
    let reader = Store {
        city,
        env,
        stores: &stores,
    };
    let rigs = scope_map(&stores);
    let mut pipeline = pipeline::pipeline(&stores, &|bead| {
        let root = workflow::build_root(&reader, bead, &rigs)?;
        workflow::slug(&reader, &root, &rigs)
    });
    pipeline.unreadable.extend(unreadable);
    pipeline.unreadable.sort();
    pipeline.unreadable.dedup();
    (stores, pipeline)
}

/// The stages as JSON, each with its lines.
pub fn pipeline_json(pipeline: &Pipeline) -> Value {
    let stages: Vec<_> = STAGES
        .iter()
        .map(|stage| {
            let name = stage.name();
            let lines: Vec<_> = pipeline
                .lines
                .iter()
                .filter(|line| line.stage == *stage)
                .map(|line| {
                    let reason = line
                        .reason
                        .as_ref()
                        .map(|r| json!({"kind": reason(r), "text": null}));
                    json!({
                        "slug": line.slug,
                        "priority": line.priority,
                        "note": line.note,
                        "parts": counts(line.parts),
                        "tasks": line.tasks.map(counts),
                        "reason": reason
                    })
                })
                .collect();
            json!({"stage": name, "lines": lines})
        })
        .collect();
    json!(stages)
}

/// What runs as JSON.
pub fn running_json(running: &Running) -> Value {
    json!({
        "builds": running.builds,
        "rigs": running.rigs,
        "hands": running.hands,
        "brainstorms": running.brainstorms
    })
}

fn counts((closed, total): (usize, usize)) -> Value {
    json!({"closed":closed,"total":total})
}

/// A reason's kind.
fn reason(reason: &Reason) -> &str {
    match reason {
        Reason::Parked => "parked",
        Reason::Idle => "idle",
    }
}

fn bar((closed, total): (usize, usize)) -> String {
    let cells = total.min(10);
    let filled = if total > 10 {
        (closed as f64 * 10.0 / total as f64).round() as usize
    } else {
        closed
    };
    "▮".repeat(filled.min(cells)) + &"▯".repeat(cells.saturating_sub(filled))
}

fn progress(line: &pipeline::Line) -> String {
    let mut result = Vec::new();
    if let Some(note) = line.note {
        result.push(note.to_owned());
    }
    let selected = match line.stage {
        Stage::Build if line.parts.1 == 1 => line.tasks.map(|count| (count, "tasks")),
        Stage::Build => Some((line.parts, "parts")),
        _ => None,
    };
    if let Some((count, unit)) = selected {
        result.push(format!("{}  {} of {} {unit}", bar(count), count.0, count.1));
        if line.stage == Stage::Build
            && line.parts.1 != 1
            && let Some(tasks) = line.tasks
        {
            result.push(format!("{} of {} tasks", tasks.0, tasks.1));
        }
    }
    if let Some(why) = &line.reason {
        result.push(reason(why).to_owned());
    }
    result.join(" · ")
}

/// The queue, at the head of the page below the accounts: the pieces that can start, the first of
/// them first, then each open feature that nobody works on and what it waits
/// for. The page is read on the host, so it names each bead.
pub fn queue_text(queue: &Queue) -> String {
    let mut out = String::new();
    let mut line = |head: &str, first: bool, text: String| {
        out.push_str(&format!("{:<10}{text}\n", if first { head } else { "" }));
    };
    if queue.pieces.is_empty() {
        line("Next", true, "nothing can start".into());
    }
    for (at, piece) in queue.pieces.iter().enumerate() {
        let (feature, rig) = (
            piece.feature.unwrap_or("-"),
            piece.rig.unwrap_or("the city"),
        );
        let text = format!("{feature}  {rig}  {}  {}", piece.bead, piece.title);
        line("Next", at == 0, text);
    }
    for (at, idle) in queue.idle.iter().enumerate() {
        let mut why = Vec::new();
        if !idle.waits.is_empty() {
            let waits: Vec<_> = idle.waits.iter().map(String::as_str).collect();
            why.push(format!("waits for {}", waits.join(", ")));
        }
        if !idle.unordered.is_empty() {
            why.push(format!("order not recorded: {}", idle.unordered.join(", ")));
        }
        if why.is_empty() {
            why.push("waits for nothing, and nobody has it".into());
        }
        line(
            "Idle",
            at == 0,
            format!("{}  {}", idle.feature, why.join(" · ")),
        );
    }
    out
}

/// The queues and every stage, as text.
pub fn stages_text(pipeline: &Pipeline) -> String {
    let mut out = format!(
        "Queues    for you: {} briefed · for the city: {} queued\nPipeline\n",
        pipeline.queues.0, pipeline.queues.1
    );
    let slug_width = pipeline
        .lines
        .iter()
        .map(|line| line.slug.chars().count())
        .max()
        .unwrap_or(0);
    for stage in STAGES {
        let name = stage.name();
        let lines: Vec<_> = pipeline
            .lines
            .iter()
            .filter(|line| line.stage == stage)
            .collect();
        if lines.is_empty() {
            out.push_str(&format!("  {name:<10}  0\n"));
        }
        for (index, line) in lines.iter().enumerate() {
            if index == 0 {
                out.push_str(&format!("  {name:<10}  {:<2} ", lines.len()));
            } else {
                out.push_str("                 ");
            }
            out.push_str(&line.slug);
            let extra = progress(line);
            if !extra.is_empty() {
                out.push_str(&" ".repeat(slug_width.saturating_sub(line.slug.chars().count()) + 2));
                out.push_str(&extra);
            }
            out.push('\n');
        }
    }
    out
}

/// What runs, as text.
pub fn running_text(running: &Running) -> String {
    // The builds running and their rigs, with no count to hold them against:
    // the machine's line beneath them is what the Mayor judges the host by.
    let mut builds = format!("builds {}", running.builds);
    if !running.rigs.is_empty() {
        builds.push_str(&format!(": {}", running.rigs.join(", ")));
    }
    format!(
        "Running   {builds} · hands {} · brainstorms {}\n",
        running.hands, running.brainstorms
    )
}

/// A line for each scope or input that could not be read.
pub fn unreadable_text(pipeline: &Pipeline) -> String {
    pipeline
        .unreadable
        .iter()
        .map(|scope| format!("unreadable: {scope}\n"))
        .collect()
}

/// All scopes are already listed. An absent ancestor makes the line unreadable;
/// it cannot justify a second, potentially inconsistent scope listing.
struct Store<'a> {
    city: &'a Path,
    env: &'a Env,
    stores: &'a Stores,
}

impl StoreRead for Store<'_> {
    fn json(&self, args: &[&str]) -> Result<Value, String> {
        // The city's synthetic name is used only by the shared resolver's
        // prefix map: the resolver reaches the city with no --rig selector.
        if let Some(answer) =
            crate::rigs::bd_direct(self.city, self.env, args, Duration::from_secs(20))
        {
            return answer.map_err(|_| "cannot read workflow relationship".to_owned());
        }
        let mut full = vec![OsString::from("--city"), self.city.as_os_str().to_owned()];
        full.extend(args.iter().map(OsString::from));
        let output = process::run_bounded(
            "gc".as_ref(),
            &full,
            self.city,
            self.env,
            &[],
            None,
            Duration::from_secs(20),
        )
        .map_err(|_| "cannot read workflow relationship".to_owned())?;
        serde_json::from_str(&output.stdout).map_err(|_| "invalid workflow relationship".to_owned())
    }

    fn show(&self, id: &str, _rigs: &Value) -> Result<Value, String> {
        let mut matches = self
            .stores
            .city
            .iter()
            .chain(self.stores.rigs.iter().flat_map(|(_, rows)| rows))
            .filter(|row| row["id"].as_str() == Some(id));
        let row = matches
            .next()
            .ok_or("workflow ancestor missing from scope listings")?;
        if matches.next().is_some() {
            return Err("workflow ancestor is ambiguous".into());
        }
        Ok(row.clone())
    }
}

fn scope_map(stores: &Stores) -> Value {
    let mut rigs = Vec::new();
    for (name, rows) in std::iter::once(("@city", &stores.city))
        .chain(stores.rigs.iter().map(|(name, rows)| (name.as_str(), rows)))
    {
        let prefixes: BTreeSet<_> = rows
            .iter()
            .filter_map(|row| {
                row["id"]
                    .as_str()?
                    .split_once('-')
                    .map(|(prefix, _)| prefix)
            })
            .collect();
        for prefix in prefixes {
            rigs.push(json!({"name":name,"prefix":prefix,"hq":name=="@city"}));
        }
    }
    json!({"rigs":rigs})
}
