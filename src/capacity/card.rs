//! Read-only capacity facts and their text and JSON presentations.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::Env;
use super::burn::{self, Row};
use super::harness::{self, Harness};
use super::machine::{self, Machine};
use super::pipeline::{self, Pipeline, Reason, Stage, Stores};
use super::readings::{self, Reading};
use super::routes::{self, State};
use super::table::{Class, Shape, Table};
use crate::clock::Utc;
use crate::process;
use crate::workflow::{self, StoreRead};

const STAGES: [Stage; 7] = [
    Stage::Briefed,
    Stage::Brainstorm,
    Stage::Queued,
    Stage::Plan,
    Stage::Build,
    Stage::Merge,
    Stage::Deploy,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proof {
    Proven,
    Due,
    Unproven,
}

pub struct Route {
    pub group: String,
    pub model: String,
    pub alternate: Option<String>,
    pub proof: Proof,
    pub set_apart: usize,
}

pub struct Card {
    pub at: Utc,
    pub pipeline: Pipeline,
    pub burn: Vec<Row>,
    pub routes: Vec<Route>,
    pub warnings: Vec<String>,
    pub machine: Machine,
}

/// Assemble facts without opening files, accessing stores or changing routes.
#[allow(clippy::too_many_arguments)]
pub fn build(
    table: &Table,
    readings: &[Reading],
    state: &State,
    proofs: &[Value],
    harness: &BTreeMap<String, Harness>,
    pipeline: Pipeline,
    machine: Machine,
    now: Utc,
) -> Card {
    let standing = routes::standing(table, proofs, harness);
    let mut routes = Vec::new();
    let mut warnings = Vec::new();
    // A table of the new shape names kinds, not groups, and has no routes
    // for the card to show.
    if table.providers.len() > 1 && table.shape() == Shape::Groups {
        for (name, group) in &table.groups {
            let id = state.city.get(name).unwrap_or(&group.default);
            let Some(model) = table.model(id) else {
                warnings.push(format!("{name}: current route names an unknown model"));
                continue;
            };
            let alternate = group
                .standing
                .iter()
                .filter_map(|id| table.model(id))
                .find(|other| other.provider != model.provider);
            let mut apart = state
                .roles
                .iter()
                .filter(|(role, selected)| group.roles.contains(role) && *selected != id)
                .count();
            for rig in state.rigs.values() {
                apart += usize::from(rig.groups.get(name).is_some_and(|selected| selected != id));
                apart += rig
                    .roles
                    .iter()
                    .filter(|(role, selected)| group.roles.contains(role) && *selected != id)
                    .count();
            }
            apart += state
                .proofs
                .values()
                .filter(|proof| proof.pairs.get(name).is_some_and(|selected| selected != id))
                .count();
            routes.push(Route {
                group: name.clone(),
                model: match model.class {
                    Class::Lightweight => "lightweight",
                    Class::Middleweight => "middleweight",
                    Class::Heavyweight => "heavyweight",
                    Class::Premium => "premium",
                }
                .to_owned(),
                proof: match alternate
                    .as_ref()
                    .and_then(|other| standing.get(&(name.clone(), other.id.clone())))
                {
                    Some(proof) if proof.due.is_empty() => Proof::Proven,
                    Some(_) => Proof::Due,
                    None => Proof::Unproven,
                },
                alternate: alternate.map(|other| other.name),
                set_apart: apart,
            });
        }
    }
    for (task, proof) in &state.proofs {
        if proofs
            .iter()
            .any(|row| row["id"].as_str() == Some(task) && row["status"] == "closed")
        {
            warnings.push(format!(
                "closed proof entries remain in {} for {}",
                proof.rig,
                proof
                    .pairs
                    .keys()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    Card {
        at: now,
        burn: burn::rows(table, readings, now),
        pipeline,
        routes,
        warnings,
        machine,
    }
}

fn counts((closed, total): (usize, usize)) -> Value {
    json!({"closed":closed,"total":total})
}

fn reason(reason: &Reason) -> (&str, Option<&str>) {
    match reason {
        Reason::Parked => ("parked", None),
        Reason::Held(text) => ("held", Some(text)),
        Reason::Idle => ("idle", None),
    }
}

/// The same facts as text, with optional facts represented by JSON null.
pub fn json(card: &Card) -> Value {
    let pipeline: Vec<_> = STAGES
        .iter()
        .map(|stage| {
            let name = stage.name();
            let lines: Vec<_> = card
                .pipeline
                .lines
                .iter()
                .filter(|line| line.stage == *stage)
                .map(|line| {
                    let reason = line.reason.as_ref().map(|r| {
                        let (kind, text) = reason(r);
                        json!({"kind": kind, "text": text})
                    });
                    json!({
                        "slug": line.slug,
                        "priority": line.priority,
                        "note": line.note,
                        "parts": counts(line.parts),
                        "tasks": line.tasks.map(counts),
                        "deploy": line.deploy.map(counts),
                        "reason": reason,
                        "wait": line.wait.as_ref().map(|wait| json!({
                            "what": wait.what,
                            "since": wait.since,
                            "declined": wait.declined,
                            "notes": wait.notes
                        }))
                    })
                })
                .collect();
            json!({"stage": name, "lines": lines})
        })
        .collect();
    let burn: Vec<_> =
        card.burn
            .iter()
            .map(|row| {
                let state = match row.state {
                    burn::State::Fresh => "fresh",
                    burn::State::Early => "early",
                    burn::State::Old => "old",
                    burn::State::Missing => "missing",
                    burn::State::NoGauge => "no_gauge",
                };
                let failure = row.failure.as_ref().map(
                    |failure| json!({"kind": failure.kind, "since": failure.since.to_string()}),
                );
                json!({
                    "label": row.label,
                    "meter": row.meter,
                    "state": state,
                    "percent": row.percent,
                    "gone": row.gone,
                    "projection": row.projection,
                    "spare": row.spare,
                    "word": row.word,
                    "within": row.within,
                    "use": row.purpose,
                    "resets_at": row.resets_at.map(|at| at.to_string()),
                    "as_of": row.as_of.map(|at| at.to_string()),
                    "failure": failure
                })
            })
            .collect();
    let routes: Vec<_> = card
        .routes
        .iter()
        .map(|route| {
            json!({
                "group": route.group,
                "model": route.model,
                "alternate": route.alternate,
                "proven": route.proof == Proof::Proven,
                "proof": match route.proof {
                    Proof::Proven => "proven",
                    Proof::Due => "smoke test due",
                    Proof::Unproven => "unproven",
                },
                "set_apart": route.set_apart
            })
        })
        .collect();
    let running = &card.pipeline.running;
    let warnings: Vec<_> = card
        .warnings
        .iter()
        .cloned()
        .chain(
            card.pipeline
                .unreadable
                .iter()
                .map(|scope| format!("unreadable: {scope}")),
        )
        .collect();
    json!({
        "at": card.at.to_string(),
        "queues": {"briefed": card.pipeline.queues.0, "queued": card.pipeline.queues.1},
        "pipeline": pipeline,
        "burn": burn,
        "routes": routes,
        "warnings": warnings,
        "running": {
            "builds": running.builds,
            "rigs": running.rigs,
            "hands": running.hands,
            "brainstorms": running.brainstorms
        },
        "machine": {
            "load": card.machine.load,
            "cores": card.machine.cores,
            "memory_available": card.machine.available,
            "memory_total": card.machine.total,
            "nix_build": card.machine.nix_build
        }
    })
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
    if let Some(wait) = &line.wait {
        if line.stage == Stage::Merge {
            let state = if wait.declined {
                "declined".to_owned()
            } else {
                format!(
                    "waits for the operator's merge since {}",
                    wait.since.as_deref().unwrap_or("unknown")
                )
            };
            result.push(format!("{} · {state}", wait.what));
        }
        result.extend(wait.notes.iter().map(|code| {
            match *code {
                "part-waits" => "a proposal waits for the operator's merge",
                "merged-unsettled" => "merged; a round's work is unsettled",
                "merged" => "merged",
                "unwatchable" => "cannot be watched",
                "word-unread" => "the operator's word is not read here",
                "unanswered" => "an answer could not be written",
                _ => code,
            }
            .to_string()
        }));
    }
    let selected = match line.stage {
        Stage::Build if line.parts.1 == 1 => line.tasks.map(|count| (count, "tasks")),
        Stage::Build => Some((line.parts, "parts")),
        Stage::Deploy => line.deploy.map(|count| (count, "tasks")),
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
        let (kind, text) = reason(why);
        result.push(
            text.map(|text| format!("{kind}: {text}"))
                .unwrap_or_else(|| kind.to_owned()),
        );
    }
    result.join(" · ")
}

fn time(at: Utc) -> String {
    let weekday = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(at.0 / 86400 % 7) as usize];
    let iso = at.to_string();
    format!("{weekday} {}Z", &iso[11..16])
}

fn burn_text(row: &Row) -> String {
    let Some(percent) = row.percent else {
        return match row.state {
            burn::State::NoGauge => "no gauge".into(),
            _ => format!(
                "missing: {}",
                row.failure
                    .as_ref()
                    .map(|f| f.kind.as_str())
                    .unwrap_or("never read")
            ),
        };
    };
    let mut result = format!("{percent:>3}%");
    if row.state == burn::State::Old {
        if let Some(at) = row.as_of {
            result.push_str(&format!("  as of {}", time(at)));
        }
    } else {
        if let Some(gone) = row.gone {
            result.push_str(&format!(" / {:>2}%", (gone * 100.0).round() as i64));
        }
        if let Some(projected) = row.projection {
            result.push_str(&format!(" → {projected:>3}%"));
        } else if row.gone.is_some() {
            result.push_str("       ");
        }
        if let Some(spare) = row.spare {
            result.push_str(&format!(" · {spare:>3}"));
        } else if row.gone.is_some() {
            result.push_str("      ");
        }
        if let Some(word) = &row.word {
            result.push_str(&format!("   {word:<7}"));
        } else if row.gone.is_some() {
            result.push_str("          ");
        }
        match row.resets_at {
            Some(at) => result.push_str(&format!("   resets {}", time(at))),
            None => result.push_str("   resets unknown"),
        }
    }
    if let Some(failure) = &row.failure {
        result.push_str(&format!(
            " · {} since {}",
            failure.kind,
            time(failure.since)
        ));
    }
    result
}

/// A meter within another: its share of its own cap, its use and its reset,
/// and nothing that could be read as pace or capacity to spare.
fn within_text(row: &Row) -> String {
    let mut result = match row.percent {
        Some(percent) => format!("{percent}% of its cap"),
        None => "missing".into(),
    };
    if row.state == burn::State::Old
        && let Some(at) = row.as_of
    {
        result.push_str(&format!(" as of {}", time(at)));
    }
    if let Some(purpose) = &row.purpose {
        result.push_str(&format!(" · {purpose} only"));
    }
    if row.state != burn::State::Old {
        match row.resets_at {
            Some(at) => result.push_str(&format!(" · resets {}", time(at))),
            None => result.push_str(" · resets unknown"),
        }
    }
    if let Some(failure) = &row.failure {
        result.push_str(&format!(
            " · {} since {}",
            failure.kind,
            time(failure.since)
        ));
    }
    result
}

fn machine_text(machine: &Machine) -> String {
    let gib = |bytes: u64| format!("{:.1}", bytes as f64 / f64::from(1u32 << 30));
    let load = match (machine.load, machine.cores) {
        (Some(load), Some(1)) => format!("load {load:.1} of 1 core"),
        (Some(load), Some(cores)) => format!("load {load:.1} of {cores} cores"),
        (Some(load), None) => format!("load {load:.1}"),
        (None, _) => "load unknown".into(),
    };
    let memory = match (machine.available, machine.total) {
        (Some(available), Some(total)) => {
            format!("{} of {} GiB available", gib(available), gib(total))
        }
        (Some(available), None) => format!("{} GiB available", gib(available)),
        (None, _) => "memory unknown".into(),
    };
    let nix = match machine.nix_build {
        Some(true) => "a Nix build running",
        Some(false) => "no Nix build",
        None => "Nix unknown",
    };
    format!("{load} · {memory} · {nix}")
}

/// Print the card from Queues down. Heading and Room belong to the Mayor.
pub fn text(card: &Card) -> String {
    let mut out = format!(
        "Queues    for you: {} briefed · for the city: {} queued\nPipeline\n",
        card.pipeline.queues.0, card.pipeline.queues.1
    );
    let slug_width = card
        .pipeline
        .lines
        .iter()
        .map(|line| line.slug.chars().count())
        .max()
        .unwrap_or(0);
    for stage in STAGES {
        let name = stage.name();
        let lines: Vec<_> = card
            .pipeline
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
    out.push_str("Burn      used / window gone → at reset · to spare\n");
    let label_width = card
        .burn
        .iter()
        .filter(|row| row.within.is_none())
        .map(|row| row.label.chars().count())
        .max()
        .unwrap_or(0);
    let mut above = None;
    for row in &card.burn {
        if let Some(within) = &row.within {
            // Under the meter it is part of, `it` is that meter; where that
            // meter has no row, the line names it.
            let whole = if above == Some(within.as_str()) {
                "it".to_owned()
            } else {
                burn::label(within)
            };
            out.push_str(&format!(
                "    of {whole}, {}  {}\n",
                row.label,
                within_text(row)
            ));
            continue;
        }
        above = Some(row.meter.as_str());
        out.push_str(&format!(
            "  {}{}{}\n",
            row.label,
            " ".repeat(label_width - row.label.chars().count() + 2),
            burn_text(row)
        ));
    }
    if !card.routes.is_empty() {
        let routes: Vec<_> = card
            .routes
            .iter()
            .map(|route| {
                let mut text = format!("{}: {}", route.group, route.model);
                if let Some(other) = &route.alternate {
                    text.push_str(&format!(
                        " ({other} {})",
                        match route.proof {
                            Proof::Proven => "proven",
                            Proof::Due => "smoke test due",
                            Proof::Unproven => "unproven",
                        }
                    ));
                }
                if route.set_apart > 0 {
                    text.push_str(&format!(", {} set apart", route.set_apart));
                }
                text
            })
            .collect();
        out.push_str(&format!("Routes    {}\n", routes.join(" · ")));
    }
    for warning in &card.warnings {
        out.push_str(&format!("Routes    warning: {warning}\n"));
    }
    let running = &card.pipeline.running;
    // The builds running and their rigs, with no count to hold them against:
    // the machine's line beneath them is what the Mayor judges the host by.
    let mut builds = format!("builds {}", running.builds);
    if !running.rigs.is_empty() {
        builds.push_str(&format!(": {}", running.rigs.join(", ")));
    }
    out.push_str(&format!(
        "Running   {builds} · hands {} · brainstorms {}\n",
        running.hands, running.brainstorms
    ));
    out.push_str(&format!("Machine   {}\n", machine_text(&card.machine)));
    for scope in &card.pipeline.unreadable {
        out.push_str(&format!("unreadable: {scope}\n"));
    }
    out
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
        // The city is a scope without a --rig selector. The synthetic name is
        // used only by the shared resolver's prefix map, never sent to gc.
        if let Some(answer) =
            crate::rigs::bd_direct(self.city, self.env, args, Duration::from_secs(20))
        {
            return answer.map_err(|_| "cannot read workflow relationship".to_owned());
        }
        let args = if args.starts_with(&["bd", "--rig", "@city"]) {
            std::iter::once("bd")
                .chain(args[3..].iter().copied())
                .collect::<Vec<_>>()
        } else {
            args.to_vec()
        };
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

/// Read all inputs without creating or repairing capacity files.
pub fn run(table: &Table, city: &Path, env: &Env, as_json: bool) -> i32 {
    let now = match Utc::now(env) {
        Ok(now) => now,
        Err(_) => {
            eprintln!("capacity: invalid clock");
            return 2;
        }
    };
    let dir = table.dir(city);
    let mut unreadable = Vec::new();
    let readings = readings::load(&dir).unwrap_or_else(|_| {
        unreadable.push("readings".to_owned());
        Vec::new()
    });
    let state = if table.shape() == Shape::Groups {
        routes::load(&dir).unwrap_or_else(|_| {
            unreadable.push("routes".to_owned());
            State::default()
        })
    } else {
        State::default()
    };
    let (stores, failed) = pipeline::read(city, env);
    unreadable.extend(failed);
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
    let machine = machine::read(&machine::root(env));
    if !machine.complete() {
        unreadable.push("machine".to_owned());
    }
    pipeline.unreadable.extend(unreadable);
    pipeline.unreadable.sort();
    pipeline.unreadable.dedup();
    let (harness, harness_warnings) = if table.providers.len() > 1 && table.shape() == Shape::Groups
    {
        harness::current(table, city, env)
    } else {
        (BTreeMap::new(), Vec::new())
    };
    let mut card = build(
        table,
        &readings,
        &state,
        &stores.city,
        &harness,
        pipeline,
        machine,
        now,
    );
    card.warnings.extend(harness_warnings);
    if as_json {
        println!("{}", json(&card));
    } else {
        print!("{}", text(&card));
    }
    i32::from(!card.pipeline.unreadable.is_empty())
}
