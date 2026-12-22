//! Read-only capacity facts and their text and JSON presentations.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::Env;
use super::burn::{self, Row};
use super::harness::{self, Harness};
use super::machine::{self, Machine};
use super::pipeline::{self, Owner, Pipeline, Reason, Stage, Stores};
use super::queue::{self, Class, Kind, Piece, Queue};
use super::readers;
use super::readings::{self, Reading};
use super::routes::{self, State, Usable};
use super::table::{self, Shape, Table};
use crate::clock::Utc;
use crate::process;
use crate::workflow::{self, StoreRead};

const STAGES: [Stage; 6] = [
    Stage::Briefed,
    Stage::Brainstorm,
    Stage::Queued,
    Stage::Plan,
    Stage::Build,
    Stage::Merge,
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

/// One provider's model at a convoy kind's tier, with its standing.
pub struct KindProvider {
    pub provider: String,
    pub model: String,
    pub effort: Option<String>,
    pub proof: Proof,
}

/// A convoy kind in a table of kinds: its tier and the providers that hold a
/// model at it.
pub struct KindRoute {
    pub kind: String,
    pub tier: String,
    pub providers: Vec<KindProvider>,
}

/// What a rig, or `city`, stands assigned for one convoy kind: the provider
/// and the model it runs there, at the tier the kind's work reaches.
pub struct Assigned {
    pub kind: String,
    pub provider: String,
    pub tier: String,
    pub model: String,
    pub effort: Option<String>,
    /// The one-tier move the assignment made from the kind's own tier.
    pub moved: Option<crate::policy::resolve::Move>,
    /// Whether an open proof gives the assignment, over any ordinary one.
    pub proof: bool,
}

pub struct Card {
    pub at: Utc,
    pub pipeline: Pipeline,
    pub burn: Vec<Row>,
    pub routes: Vec<Route>,
    /// In a table of kinds: each convoy kind with its tier and providers.
    pub kinds: Vec<KindRoute>,
    /// In a table of kinds: what each rig, or `city`, stands assigned, by
    /// kind: an open proof's entries over the ordinary assignment's.
    pub assignments: BTreeMap<String, Vec<Assigned>>,
    pub warnings: Vec<String>,
    pub machine: Machine,
    /// The queue's pieces, changes, and findings.
    pub queue: Queue,
    /// The city the queue's commands name.
    pub city: PathBuf,
}

/// Assemble facts without opening files, accessing stores or changing routes.
#[allow(clippy::too_many_arguments)]
pub fn build(
    table: &Table,
    readings: &[Reading],
    live: &[Reading],
    state: &State,
    proofs: &[Value],
    harness: &BTreeMap<String, Harness>,
    pipeline: Pipeline,
    machine: Machine,
    now: Utc,
) -> Card {
    let standing = routes::standing(table, proofs, harness);
    let mut routes = Vec::new();
    let mut kinds = Vec::new();
    let mut assignments = BTreeMap::new();
    let mut warnings = Vec::new();
    if table.shape() == Shape::Policy {
        for kind in routes::CONVOY_KINDS {
            let Ok((class, _, _)) = crate::policy::resolve::tier_of(table, kind) else {
                continue;
            };
            let providers = table
                .providers
                .keys()
                .filter_map(|provider| {
                    let model = crate::policy::resolve::model_at(table, class, provider)?;
                    Some(KindProvider {
                        provider: provider.clone(),
                        model: model.name.clone(),
                        effort: model.effort.clone(),
                        proof: match routes::usable(table, &standing, kind, &model.id) {
                            Usable::Proven => Proof::Proven,
                            Usable::Due(_) => Proof::Due,
                            Usable::Unproven => Proof::Unproven,
                        },
                    })
                })
                .collect();
            kinds.push(KindRoute {
                kind: kind.to_owned(),
                tier: crate::policy::tier_name(class).to_owned(),
                providers,
            });
        }
        assignments = assigned(table, state);
    }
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
                    table::Class::Lightweight => "lightweight",
                    table::Class::Middleweight => "middleweight",
                    table::Class::Heavyweight => "heavyweight",
                    table::Class::Premium => "premium",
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
        burn: burn::current(table, readings, live, now),
        pipeline,
        routes,
        kinds,
        assignments,
        warnings,
        machine,
        queue: Queue::default(),
        city: PathBuf::new(),
    }
}

/// The assignments each scope stands at, as the fragment writes them: the
/// ordinary assignment of each kind with its move resolved, then each open
/// proof's models over those, in the proof's rig, or `city` for upkeep's.
fn assigned(table: &Table, state: &State) -> BTreeMap<String, Vec<Assigned>> {
    let mut by_scope: BTreeMap<String, BTreeMap<&'static str, Assigned>> = BTreeMap::new();
    for (scope, assignment) in &state.assignments {
        for kind in routes::CONVOY_KINDS {
            let Some(provider) = assignment.provider_of(kind) else {
                continue;
            };
            let Ok((own, _, _)) = crate::policy::resolve::tier_of(table, kind) else {
                continue;
            };
            let moved = assignment.moves.get(kind).copied();
            let tier = match moved {
                Some(direction) => {
                    match crate::policy::resolve::step(table, kind, own, provider, direction) {
                        Ok(tier) => tier,
                        Err(_) => continue,
                    }
                }
                None => own,
            };
            let Some(named) = crate::policy::resolve::model_at(table, tier, provider) else {
                continue;
            };
            by_scope.entry(scope.clone()).or_default().insert(
                kind,
                Assigned {
                    kind: kind.to_owned(),
                    provider: provider.to_owned(),
                    tier: crate::policy::tier_name(tier).to_owned(),
                    model: named.name.clone(),
                    effort: named.effort.clone(),
                    moved,
                    proof: false,
                },
            );
        }
    }
    for proof in state.proofs.values() {
        for (name, id) in &proof.pairs {
            let Some(kind) = routes::kind_of_name(name) else {
                continue;
            };
            let Some(model) = table.model(id) else {
                continue;
            };
            let effort = crate::policy::resolve::model_at(table, model.class, &model.provider)
                .and_then(|named| named.effort.clone());
            by_scope.entry(proof.rig.clone()).or_default().insert(
                kind,
                Assigned {
                    kind: kind.to_owned(),
                    provider: model.provider,
                    tier: crate::policy::tier_name(model.class).to_owned(),
                    model: model.name,
                    effort,
                    moved: None,
                    proof: true,
                },
            );
        }
    }
    by_scope
        .into_iter()
        .map(|(scope, kinds)| {
            let mut kinds: Vec<_> = kinds.into_values().collect();
            kinds.sort_by_key(|assigned| {
                routes::CONVOY_KINDS
                    .iter()
                    .position(|kind| *kind == assigned.kind)
            });
            (scope, kinds)
        })
        .collect()
}

fn move_word(direction: crate::policy::resolve::Move) -> &'static str {
    match direction {
        crate::policy::resolve::Move::Up => "up",
        crate::policy::resolve::Move::Down => "down",
    }
}

fn proof_word(proof: Proof) -> &'static str {
    match proof {
        Proof::Proven => "proven",
        Proof::Due => "smoke test due",
        Proof::Unproven => "unproven",
    }
}

/// `implement on codex (Terra, heavyweight, high, moved up)`: the provider, then
/// the model, the tier it runs at, its effort, and how the assignment got there.
fn assigned_text(assigned: &Assigned) -> String {
    let mut details = vec![assigned.model.clone(), assigned.tier.clone()];
    details.extend(assigned.effort.clone());
    if let Some(direction) = assigned.moved {
        details.push(format!("moved {}", move_word(direction)));
    }
    if assigned.proof {
        details.push("proof".to_owned());
    }
    format!(
        "{} on {} ({})",
        assigned.kind,
        assigned.provider,
        details.join(", ")
    )
}

fn counts((closed, total): (usize, usize)) -> Value {
    json!({"closed":closed,"total":total})
}

/// A reason's kind, its text and, for a hold, its owner and whether the reason
/// states it. A reason that opens with no owner is read as the Mayor's, and not
/// stated, so that the card marks it for the Mayor to put right.
fn reason(reason: &Reason) -> (&str, Option<&str>, Option<(Owner, bool)>) {
    match reason {
        Reason::Parked => ("parked", None, None),
        Reason::Held(text) => {
            let (owner, why) = Owner::of(text);
            let owner = owner.map_or((Owner::Mayor, false), |owner| (owner, true));
            ("held", Some(why), Some(owner))
        }
        Reason::Idle => ("idle", None, None),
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
                        let (kind, text, owner) = reason(r);
                        match owner {
                            Some((owner, stated)) => json!({
                                "kind": kind,
                                "text": text,
                                "owner": match owner {
                                    Owner::Mayor => "mayor",
                                    Owner::Operator => "operator",
                                },
                                "owner_stated": stated,
                            }),
                            None => json!({"kind": kind, "text": text}),
                        }
                    });
                    json!({
                        "slug": line.slug,
                        "priority": line.priority,
                        "note": line.note,
                        "parts": counts(line.parts),
                        "tasks": line.tasks.map(counts),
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
                    burn::State::Unconfigured => "unconfigured",
                };
                let failure = row.failure.as_ref().map(
                    |failure| json!({"kind": failure.kind, "since": failure.since.to_string()}),
                );
                let has_own_allowance = row.within.is_none();
                let mut burn = json!({
                    "label": row.label,
                    "kind": if row.is_credit { "credit" } else { "window" },
                    "meter": row.meter,
                    "state": state,
                    "percent": row.percent,
                    "gone": row.gone,
                    "projection": row.projection.filter(|_| has_own_allowance),
                    "spare": row.spare.filter(|_| has_own_allowance),
                    "word": row.word.as_deref().filter(|word| has_own_allowance || *word == "over"),
                    "within": row.within,
                    "use": row.purpose,
                    "resets_at": row.resets_at.map(|at| at.to_string()),
                    "as_of": row.as_of.map(|at| at.to_string()),
                    "failure": failure
                });
                if let Some(credit) = &row.credit {
                    burn["credit"] = credit_json(credit);
                }
                burn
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
    let kinds: Vec<_> = card
        .kinds
        .iter()
        .map(|kind| {
            json!({
                "kind": kind.kind,
                "tier": kind.tier,
                "providers": kind.providers.iter().map(|provider| json!({
                    "provider": provider.provider,
                    "model": provider.model,
                    "effort": provider.effort,
                    "proof": proof_word(provider.proof)
                })).collect::<Vec<_>>()
            })
        })
        .collect();
    let assignments: serde_json::Map<String, Value> = card
        .assignments
        .iter()
        .map(|(scope, given)| {
            let kinds: serde_json::Map<String, Value> = given
                .iter()
                .map(|assigned| {
                    (
                        assigned.kind.clone(),
                        json!({
                            "provider": assigned.provider,
                            "tier": assigned.tier,
                            "model": assigned.model,
                            "effort": assigned.effort,
                            "move": assigned.moved.map(move_word),
                            "proof": assigned.proof
                        }),
                    )
                })
                .collect();
            (scope.clone(), Value::Object(kinds))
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
        "queue": queue_json(card),
        "at": card.at.to_string(),
        "queues": {"briefed": card.pipeline.queues.0, "queued": card.pipeline.queues.1},
        "pipeline": pipeline,
        "burn": burn,
        "routes": routes,
        "kinds": kinds,
        "assignments": assignments,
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
        let (kind, text, owner) = reason(why);
        let kind = match (kind, owner) {
            ("held", Some((Owner::Mayor, true))) => "held by the Mayor",
            ("held", Some((Owner::Mayor, false))) => "held by the Mayor, owner?",
            ("held", Some((Owner::Operator, _))) => "held by the operator",
            _ => kind,
        };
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

/// A past time, with its date where its weekday alone could name a day a
/// week or more before `now`, as the record's weeks of readings can, or one
/// ahead of it, as a gauge's clock can be.
fn past(at: Utc, now: Utc) -> String {
    if at <= now && now.0 - at.0 < 6 * 86_400 {
        return time(at);
    }
    let iso = at.to_string();
    format!("{} {}", &iso[..10], time(at))
}

/// A failed read: its kind, and since when, or `now` where the card's own
/// read is the first to fail.
fn failure_text(failure: &burn::Failure, now: Utc) -> String {
    if failure.since >= now {
        format!("{} now", failure.kind)
    } else {
        format!("{} since {}", failure.kind, past(failure.since, now))
    }
}

/// A credit pool's figures as the JSON gives them, in dollars.
fn credit_json(credit: &burn::CreditBurn) -> Value {
    let dollars = |micros: u64| micros as f64 / 1_000_000.0;
    json!({
        "remaining_usd": dollars(credit.remaining_micros),
        "burn_24h_usd": dollars(credit.burn_24h_micros),
        "burn_7d_usd": dollars(credit.burn_7d_micros),
        "daily_rate_usd": credit.daily_rate_micros.map(dollars),
        "days_remaining_est": credit.days_remaining_est,
        "anchored_at": credit.anchored_at.map(|at| at.to_string()),
        "basis": credit.basis,
        "assumed_grants": credit.assumed_grants,
        "burn_anomaly": credit.burn_anomaly,
        "model_drift": credit.model_drift,
    })
}

/// Money on the card: dollars and cents, the cents rounded down for a
/// balance and up for a spend.
pub(crate) fn dollars(micros: u64, round_up: bool) -> String {
    let cents = if round_up {
        micros.div_ceil(10_000)
    } else {
        micros / 10_000
    };
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// A date as `Mon D`: `Dec 18`.
fn month_day(at: Utc) -> String {
    let iso = at.to_string();
    let month = iso[5..7].parse::<usize>().unwrap_or(1).clamp(1, 12);
    let day = iso[8..10].parse::<u32>().unwrap_or(1);
    let names = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!("{} {day}", names[month - 1])
}

/// A credit pool's line: what the ledger estimates is left and the pace it
/// is spent at, or the word for a pool before its key or after its 402. The
/// word for a missing key follows the reading's basis, not its age, so an old
/// no-key reading still says so, and not a balance of zero.
fn credit_text(row: &Row, credit: &burn::CreditBurn, now: Utc) -> String {
    let mut result = if credit.basis == "unconfigured" {
        "unconfigured (no key)".to_owned()
    } else {
        let mut result = if credit.basis == "exhausted-402" {
            "exhausted (http 402)".to_owned()
        } else {
            let mut left = format!("~${} left", dollars(credit.remaining_micros, false));
            if credit.assumed_grants > 0 {
                left.push_str(&format!(" (+{} assumed)", credit.assumed_grants));
            }
            // Under twelve hours since the anchor, with spend, there is no
            // rate yet, and so no runway.
            if let Some(rate) = credit.daily_rate_micros {
                left.push_str(&format!(" · ${}/d", dollars(rate, true)));
                if let Some(days) = credit.days_remaining_est {
                    left.push_str(&format!(" (~{days}d est)"));
                }
            }
            left
        };
        result.push_str(" · est from ledger");
        if let Some(at) = credit.anchored_at {
            result.push_str(&format!(", anchored {}", month_day(at)));
        }
        if credit.burn_anomaly {
            result.push_str(" · spike");
        }
        result
    };
    if row.state == burn::State::Old {
        match row.as_of {
            Some(at) => result.push_str(&format!(" · as of {}", past(at, now))),
            None => result.push_str(" · as of an unknown time"),
        }
    }
    if let Some(failure) = &row.failure {
        result.push_str(&format!(" · {}", failure_text(failure, now)));
    }
    result
}

fn burn_text(row: &Row, now: Utc) -> String {
    if let Some(credit) = &row.credit {
        return credit_text(row, credit, now);
    }
    let Some(percent) = row.percent else {
        return match row.state {
            burn::State::NoGauge => "no gauge".into(),
            _ => format!(
                "missing: {}",
                row.failure
                    .as_ref()
                    .map(|f| failure_text(f, now))
                    .unwrap_or_else(|| "never read".into())
            ),
        };
    };
    let mut result = format!("{percent:>3}%");
    if row.state == burn::State::Old {
        match row.as_of {
            Some(at) => result.push_str(&format!("  as of {}", past(at, now))),
            None => result.push_str("  as of an unknown time"),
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
        result.push_str(&format!(" · {}", failure_text(failure, now)));
    }
    result
}

/// A meter within another shows its cap usage, cap warning, purpose and reset.
fn within_text(row: &Row, now: Utc) -> String {
    let mut result = match row.percent {
        Some(percent) => format!("{percent}% of its cap"),
        None => "missing".into(),
    };
    if row.state == burn::State::Old {
        match row.as_of {
            Some(at) => result.push_str(&format!(" as of {}", past(at, now))),
            None => result.push_str(" as of an unknown time"),
        }
    }
    if row.word.as_deref() == Some("over") {
        result.push_str(" · projected over cap");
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
        result.push_str(&format!(" · {}", failure_text(failure, now)));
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

/// A time as the queue's blocks give a day: `Thu 17 Dec`.
fn day(at: Utc) -> String {
    let weekday = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(at.0 / 86400 % 7) as usize];
    let month_day = month_day(at);
    let (month, day) = month_day.split_once(' ').unwrap_or_default();
    format!("{weekday} {day} {month}")
}

/// What the card calls a piece's change, part, or batch.
fn subject(piece: &Piece) -> String {
    let base = match (&piece.slug, piece.kind) {
        (Some(slug), _) => slug.clone(),
        (None, Kind::Expedite) => "an expedite finding".to_owned(),
        (None, Kind::Fixes) => "fixes".to_owned(),
        (None, _) => "a bead with no one slug".to_owned(),
    };
    match &piece.part {
        Some(part) => format!("{base} part {part}"),
        None => base,
    }
}

/// A piece as the card and the Mayor's mail name it.
pub(crate) fn describe(piece: &Piece) -> String {
    let repository = piece
        .repository
        .as_ref()
        .map_or_else(String::new, |repository| format!(", {repository}"));
    format!("{}{repository} · {}", subject(piece), piece.kind.name())
}

/// A piece among the ones that follow the next.
fn short(piece: &Piece) -> String {
    match (&piece.slug, piece.kind, &piece.repository) {
        (Some(_), kind, _) => format!("{}'s {}", subject(piece), kind.name()),
        (None, Kind::Fixes, Some(repository)) => format!("fixes in {repository}"),
        (None, _, Some(repository)) => format!("{} in {repository}", subject(piece)),
        (None, _, None) => subject(piece),
    }
}

/// A word as the shell reads it back whole.
fn quoted(word: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./:".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// The command that lists `rig`'s beads, or the city's.
fn listing(city: &Path, rig: Option<&str>) -> String {
    let rig = rig.map_or_else(String::new, |rig| format!(" --rig {}", quoted(rig)));
    format!("gc --city {} bd{rig} list", quoted(&city.to_string_lossy()))
}

/// The command that prints the piece's bead: by the labels of `wanted` that it
/// carries, or by its title where it carries none of them, since the card
/// prints no store ID.
fn find(city: &Path, piece: &Piece, wanted: &[Option<String>]) -> String {
    let rig = piece.scopes.first().and_then(Option::as_deref);
    let filters: Vec<_> = wanted
        .iter()
        .flatten()
        .filter(|label| piece.labels.contains(label))
        .map(|label| format!(" --label {}", quoted(label)))
        .collect();
    let filters = if filters.is_empty() {
        format!(" --title {}", quoted(&piece.title))
    } else {
        filters.concat()
    };
    format!("{}{filters}", listing(city, rig))
}

/// The act that begins or finishes a piece, one line each.
fn by(card: &Card, piece: &Piece) -> Vec<String> {
    let city = &card.city;
    let slug = piece.slug.clone();
    let phase = |name: &str| Some(format!("phase:{name}"));
    let member = piece
        .repository
        .as_ref()
        .map(|repository| format!("member:{repository}"));
    let carries = |label: &str| piece.labels.iter().any(|held| held == label);
    let lines: Vec<String> = match piece.kind {
        Kind::Expedite => vec![
            format!(
                "{} --metadata-field weforge.stage=expedite",
                listing(city, piece.scopes.first().and_then(Option::as_deref))
            ),
            "then charge a hand".into(),
        ],
        Kind::Plan => vec![
            find(city, piece, &[slug, phase("plan")]),
            "then charge a hand".into(),
        ],
        Kind::Build => {
            let part = piece
                .part
                .as_ref()
                .map_or_else(String::new, |part| format!(" --part {part}"));
            let mut lines = Vec::new();
            if !card.kinds.is_empty() {
                lines.push(find(city, piece, &[slug, member]));
                lines.push("gc weforge-method route assign <part>".into());
            }
            lines.push(format!(
                "gc weforge-method derive <the plan>{part} --dry-run"
            ));
            lines.push("then sling what it prints".into());
            lines
        }
        Kind::HandPart => vec![
            find(city, piece, &[slug, member]),
            "then charge a hand".into(),
        ],
        Kind::Phase => vec![
            find(city, piece, &[slug, phase("build")]),
            "then charge a hand on it, make the parts its plan names, or close it where they are \
             done"
                .into(),
        ],
        Kind::Settle if carries("phase:plan") || piece.title.starts_with("Plan: ") => vec![
            find(city, piece, &[slug, phase("plan")]),
            "then make the parts' beads and close it".into(),
        ],
        Kind::Settle => vec![
            find(city, piece, &[slug, member]),
            "then close a merged part as `Merged as <commit>`, or place its open task".into(),
            "for a part with no merge on record, find what became of its work first".into(),
        ],
        Kind::Deploy => {
            let label = if carries("phase:deploy") {
                phase("deploy")
            } else {
                Some("deploy".to_owned())
            };
            vec![
                find(city, piece, &[slug, label]),
                "then place it with the next delivery".into(),
            ]
        }
        Kind::Wake => vec![format!(
            "gc --city {} session wake {}",
            quoted(&city.to_string_lossy()),
            quoted(piece.alias.as_deref().unwrap_or_default())
        )],
        Kind::Fixes => {
            let mut lines: Vec<_> = piece
                .scopes
                .iter()
                .map(|rig| {
                    format!(
                        "{} --metadata-field weforge.stage=accepted --status open --no-assignee \
                         --sort created",
                        listing(city, rig.as_deref())
                    )
                })
                .collect();
            lines.push("then charge a hand with the five oldest that wait for nothing".into());
            lines
        }
    };
    lines
}

/// The pieces ready for a day or more, the longest first.
fn overdue(card: &Card) -> Vec<(&Piece, Utc)> {
    let mut overdue: Vec<_> = card
        .queue
        .pieces
        .iter()
        .filter_map(|piece| Some((piece, piece.since?)))
        .filter(|(_, since)| card.at.since(*since) >= 86_400)
        .collect();
    overdue.sort_by_key(|(_, since)| *since);
    overdue
}

/// Why a change carries a finding, as the card words it.
fn why(class: Class) -> &'static str {
    match class {
        Class::PhaseLabel => "a phase bead of it has no one phase label",
        Class::SlugLabel => "its epic has no plain label, or more than one",
        Class::Order => "a part's order is not recorded",
        Class::WaitBroken => "a wait of it names a bead that cannot meet it",
        Class::Unreadable => "a scope that may hold beads of it was not read",
        Class::NoPart => "its build phase is open and no part of it is",
        Class::PhasesClosed => "every phase is closed and no dated check is open under it",
        Class::Deferred => "its epic is deferred with no date",
        Class::Idle => "nothing of it is worked, ready, or waiting",
    }
}

/// A part by its number and repository.
fn part_name((number, repository): &(Option<String>, Option<String>)) -> String {
    [
        number.as_ref().map(|number| format!("part {number}")),
        repository.clone(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
}

fn state_word(state: queue::State) -> &'static str {
    match state {
        queue::State::Worked => "worked",
        queue::State::Ready => "ready",
        queue::State::Parked => "parked",
        queue::State::Waits => "waits",
        queue::State::Person => "person",
        queue::State::Stranded => "stranded",
    }
}

fn order_word(order: queue::Order) -> &'static str {
    match order {
        queue::Order::Recorded => "recorded",
        queue::Order::Missing => "missing",
        queue::Order::Broken => "broken",
        queue::Order::Lone => "lone",
        queue::Order::Early => "early",
        queue::Order::Merged => "merged",
    }
}

/// The queue's four blocks, at the head of the card.
fn queue_text(card: &Card) -> String {
    let queue = &card.queue;
    let mut out = String::new();
    if let Some(next) = queue.pieces.first() {
        out.push_str(&format!("Next      start    {}\n", describe(next)));
        for (index, line) in by(card, next).iter().enumerate() {
            let head = if index == 0 { "by" } else { "" };
            out.push_str(&format!("            {head:<6} {line}\n"));
        }
        let mut then: Vec<_> = queue.pieces.iter().skip(1).take(2).map(short).collect();
        if queue.pieces.len() > 3 {
            then.push(format!("{} more ready", queue.pieces.len() - 3));
        }
        if !then.is_empty() {
            out.push_str(&format!("          then     {}\n", then.join(" · ")));
        }
    } else if card.pipeline.unreadable.is_empty() {
        out.push_str("Next      nothing is ready\n");
    } else {
        out.push_str("Next      nothing is ready in what could be read\n");
    }
    for (index, (piece, since)) in overdue(card).into_iter().take(5).enumerate() {
        let head = if index == 0 { "Overdue" } else { "" };
        let waiting = match piece.holds {
            0 => String::new(),
            1 => ", 1 change waits on it".to_owned(),
            holds => format!(", {holds} changes wait on it"),
        };
        out.push_str(&format!(
            "{head:<10}{}   ready since {}{waiting}\n",
            short(piece),
            day(since)
        ));
    }
    for (index, finding) in queue.findings.iter().enumerate() {
        let head = if index == 0 { "Stranded" } else { "" };
        let name = finding.slug.as_ref().unwrap_or(&finding.title);
        let parts: Vec<_> = finding.parts.iter().map(part_name).collect();
        let parts = if parts.is_empty() {
            String::new()
        } else {
            format!(" ({})", parts.join("; "))
        };
        let since = finding
            .since
            .map_or_else(String::new, |since| format!(", found {}", day(since)));
        out.push_str(&format!(
            "{head:<10}{name}{parts}   {}{since}\n            fix    {}\n",
            why(finding.class),
            finding.class.remedy()
        ));
    }
    let count = |state| {
        queue
            .changes
            .iter()
            .filter(|change| change.state == state)
            .count()
    };
    out.push_str(&format!(
        "Changes   {} worked · {} ready · {} parked · {} waiting · {} with a person · \
         {} stranded · {} outside the loop · {} findings with no repository\n",
        count(queue::State::Worked),
        count(queue::State::Ready),
        count(queue::State::Parked),
        count(queue::State::Waits),
        count(queue::State::Person),
        count(queue::State::Stranded),
        queue.outside,
        queue.unplaced,
    ));
    out
}

fn queue_json(card: &Card) -> Value {
    let piece = |piece: &Piece| {
        json!({
            "kind": piece.kind.name(),
            "slug": piece.slug,
            "part": piece.part,
            "repository": piece.repository,
            "priority": piece.priority,
            "since": piece.since.map(|at| at.to_string()),
        })
    };
    let queue = &card.queue;
    let next = queue.pieces.first().map(|first| {
        let mut next = piece(first);
        next["by"] = json!(by(card, first));
        next
    });
    let overdue: Vec<_> = overdue(card)
        .into_iter()
        .map(|(late, _)| {
            let mut entry = piece(late);
            entry["holds"] = late.holds.into();
            entry
        })
        .collect();
    let stranded: Vec<_> = queue
        .findings
        .iter()
        .map(|finding| {
            json!({
                "class": finding.class.name(),
                "slug": finding.slug,
                "parts": finding.parts.iter().map(|(part, repository)| {
                    json!({"part": part, "repository": repository})
                }).collect::<Vec<_>>(),
                "since": finding.since.map(|at| at.to_string()),
                "fix": finding.class.remedy(),
            })
        })
        .collect();
    let changes: Vec<_> = queue
        .changes
        .iter()
        .map(|change| {
            json!({
                "slug": change.slug,
                "priority": change.priority,
                "state": state_word(change.state),
                "parts": change.parts.iter().map(|part| json!({
                    "part": part.part,
                    "repository": part.repository,
                    "order": order_word(part.order),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({
        "next": next,
        "ready": queue.pieces.iter().map(piece).collect::<Vec<_>>(),
        "overdue": overdue,
        "stranded": stranded,
        "changes": changes,
        "outside": queue.outside,
        "unplaced": queue.unplaced,
    })
}

/// Print the card from Next down. Heading and Room belong to the Mayor.
pub fn text(card: &Card) -> String {
    let mut out = queue_text(card);
    out.push_str(&format!(
        "Queues    for you: {} briefed · for the city: {} queued\nPipeline\n",
        card.pipeline.queues.0, card.pipeline.queues.1
    ));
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
    out.push_str("Burn      used now / window gone → at reset · to spare\n");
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
                within_text(row, card.at)
            ));
            continue;
        }
        above = Some(row.meter.as_str());
        out.push_str(&format!(
            "  {}{}{}\n",
            row.label,
            " ".repeat(label_width - row.label.chars().count() + 2),
            burn_text(row, card.at)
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
    if !card.kinds.is_empty() {
        let kinds: Vec<_> = card
            .kinds
            .iter()
            .map(|kind| {
                let providers: Vec<_> = kind
                    .providers
                    .iter()
                    .map(|provider| format!("{} {}", provider.model, proof_word(provider.proof)))
                    .collect();
                format!("{}: {} ({})", kind.kind, kind.tier, providers.join(", "))
            })
            .collect();
        out.push_str(&format!("Routes    {}\n", kinds.join(" · ")));
    }
    let standing: Vec<_> = card
        .assignments
        .iter()
        .map(|(scope, given)| {
            let given: Vec<_> = given.iter().map(assigned_text).collect();
            format!("{scope}: {}", given.join(", "))
        })
        .collect();
    if !standing.is_empty() {
        out.push_str(&format!("Routes    assigned {}\n", standing.join(" · ")));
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

/// How long from the card's start a provider's meter may take: its reader
/// asks to start no program once it has passed, and gives each the time left
/// to it (see [`readers::read_within`]). It is read while someone waits for
/// the card, and its store reads take some seconds of their own.
const READ_BOUND: Duration = Duration::from_secs(10);

/// How long past [`READ_BOUND`] the card takes a read before it gives it up as
/// a timeout, for a reader stopped at its bound to say so itself. A read that
/// ends later is a timeout, even where the card's stores took longer still.
const READ_GRACE: Duration = Duration::from_secs(2);

/// Read all inputs without creating or repairing capacity files. Each
/// provider's meter is read now, alongside the stores, by the reader the
/// meter uses; the record's readings are its history, never its present.
pub fn run(table: &Table, city: &Path, env: &Env, as_json: bool) -> i32 {
    let now = match Utc::now(env) {
        Ok(now) => now,
        Err(_) => {
            eprintln!("capacity: invalid clock");
            return 2;
        }
    };
    let live = read_meters(table, env, now);
    let sessions = read_sessions(city, env);
    print_card(table, city, env, as_json, now, live, sessions)
}

/// Start `gc session list` on a thread of its own, under the meters' bound, and
/// return what waits for it. `None` where it cannot be read.
fn read_sessions(city: &Path, env: &Env) -> impl FnOnce() -> Option<Vec<Value>> {
    let started = Instant::now();
    let (sender, receiver) = mpsc::channel();
    let (city, env) = (city.to_owned(), env.clone());
    let spawned = std::thread::Builder::new().spawn(move || {
        let args = [
            OsString::from("--city"),
            city.as_os_str().to_owned(),
            "session".into(),
            "list".into(),
            "--json".into(),
        ];
        let answer = process::run_bounded("gc".as_ref(), &args, &city, &env, &[], None, READ_BOUND)
            .ok()
            .and_then(|output| serde_json::from_str::<Value>(&output.stdout).ok())
            .and_then(|listing| listing["sessions"].as_array().cloned());
        let _ = sender.send(answer);
    });
    move || {
        spawned.ok()?;
        let deadline = started + READ_BOUND + READ_GRACE;
        receiver
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .ok()
            .flatten()
    }
}

/// Start each provider's read on a thread of its own and return what waits
/// for them: every read is in by [`READ_BOUND`] and [`READ_GRACE`] from now,
/// or is a timeout. A read left running is not waited for.
fn read_meters(table: &Table, env: &Env, now: Utc) -> impl FnOnce() -> Vec<Reading> {
    let started = Instant::now();
    let failure = move |provider: &str, failure: readers::Failure| Reading::Failure {
        at: now,
        provider: provider.to_owned(),
        failure: failure.to_string(),
    };
    let (sender, receiver) = mpsc::channel();
    let mut pending = BTreeSet::new();
    let mut failed = Vec::new();
    for (provider, config) in &table.providers {
        let (sender, reader, socket, name, env) = (
            sender.clone(),
            config.reader.clone(),
            config.socket.clone(),
            provider.clone(),
            env.clone(),
        );
        let spawned = std::thread::Builder::new().spawn(move || {
            let until = Some(started + READ_BOUND);
            let readings =
                readers::read_within(&reader, socket.as_deref(), &name, &env, now, until);
            let _ = sender.send((name, readings, Instant::now()));
        });
        match spawned {
            Ok(_) => {
                pending.insert(provider.clone());
            }
            Err(_) => failed.push(failure(provider, readers::Failure::Unreachable)),
        }
    }
    drop(sender);
    move || {
        let deadline = started + READ_BOUND + READ_GRACE;
        let mut live = failed;
        live.extend(collect(&receiver, pending, deadline, failure));
        live
    }
}

/// A read's answer: its provider, its readings and when it ended.
type Answer = (String, Vec<Reading>, Instant);

/// Take each pending provider's answer by `deadline`. A read that ended past
/// it is a timeout, though the card took its answer later still, and so is
/// one not in by then; one that ended without an answer panicked.
fn collect(
    receiver: &mpsc::Receiver<Answer>,
    mut pending: BTreeSet<String>,
    deadline: Instant,
    failure: impl Fn(&str, readers::Failure) -> Reading,
) -> Vec<Reading> {
    let mut live = Vec::new();
    let mut kind = readers::Failure::Timeout;
    while !pending.is_empty() {
        match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok((provider, _, ended)) if ended > deadline => {
                pending.remove(&provider);
                live.push(failure(&provider, readers::Failure::Timeout));
            }
            Ok((provider, readings, _)) => {
                pending.remove(&provider);
                live.extend(readings);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => break,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                kind = readers::Failure::Unreachable;
                break;
            }
        }
    }
    live.extend(pending.iter().map(|provider| failure(provider, kind)));
    live
}

/// Read the stores, the record and the host, take the live readings when they
/// are in, and print the card.
fn print_card(
    table: &Table,
    city: &Path,
    env: &Env,
    as_json: bool,
    now: Utc,
    live: impl FnOnce() -> Vec<Reading>,
    sessions: impl FnOnce() -> Option<Vec<Value>>,
) -> i32 {
    let dir = table.dir(city);
    let mut unreadable = Vec::new();
    let readings = readings::load(&dir).unwrap_or_else(|_| {
        unreadable.push("readings".to_owned());
        Vec::new()
    });
    let state = routes::load(&dir).unwrap_or_else(|_| {
        unreadable.push("routes".to_owned());
        State::default()
    });
    let (stores, failed) = pipeline::read(city, env);
    let scopes = failed.clone();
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
    let sessions = sessions();
    if sessions.is_none() {
        unreadable.push("sessions".to_owned());
    }
    pipeline.unreadable.extend(unreadable);
    pipeline.unreadable.sort();
    pipeline.unreadable.dedup();
    // A table of kinds reads each provider's harness as `route` does, so a
    // standing the route command derives as due is not shown as proven.
    let (harness, harness_warnings) = if table.shape() == Shape::Policy
        || (table.providers.len() > 1 && table.shape() == Shape::Groups)
    {
        harness::current(table, city, env)
    } else {
        (BTreeMap::new(), Vec::new())
    };
    let live = live();
    // The card is as of the time it is put together, so that a window that
    // reset while its stores and meters were read is not shown as current.
    let now = Utc::now(env).map_or(now, |then| then.max(now));
    let mut card = build(
        table,
        &readings,
        &live,
        &state,
        &stores.city,
        &harness,
        pipeline,
        machine,
        now,
    );
    card.warnings.extend(harness_warnings);
    card.city = city.to_owned();
    // The card lists closed beads, so it looks nothing up and remembers
    // nothing; the times are the sweep's.
    card.queue = queue::read(&queue::Facts {
        stores: &stores,
        closed: true,
        unreadable: &scopes,
        sessions: sessions.as_deref(),
        known: &queue::Known::default(),
        since: &crate::wake::first_found(city),
        quiet: crate::wake::quiet(city, env),
        now,
    });
    if as_json {
        println!("{}", json(&card));
    } else {
        print!("{}", text(&card));
    }
    i32::from(!card.pipeline.unreadable.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_that_ended_past_the_deadline_is_a_timeout_though_its_answer_waited() {
        // The stores took longer than the reads: every answer is queued when
        // the card collects them, past its deadline.
        let deadline = Instant::now();
        let now = Utc::parse("2026-11-12T12:00:00Z").unwrap();
        let reading = |provider: &str| Reading::Meter {
            at: now,
            provider: provider.into(),
            meter: provider.into(),
            percent: 70,
            resets_at: None,
            window_seconds: None,
            gauge_at: Some(now),
        };
        let failure = |provider: &str, failure: readers::Failure| Reading::Failure {
            at: now,
            provider: provider.into(),
            failure: failure.to_string(),
        };
        let (sender, receiver) = mpsc::channel();
        let early = deadline - Duration::from_millis(1);
        let late = deadline + Duration::from_millis(1);
        for (provider, ended) in [("claude", early), ("codex", deadline), ("gemini", late)] {
            sender
                .send((provider.to_owned(), vec![reading(provider)], ended))
                .unwrap();
        }
        let pending = ["claude", "codex", "gemini", "other"]
            .map(String::from)
            .into();
        let mut live = collect(&receiver, pending, deadline, failure);
        live.sort_by_key(|reading| match reading {
            Reading::Meter { provider, .. }
            | Reading::Failure { provider, .. }
            | Reading::Credit { provider, .. } => provider.clone(),
        });
        assert_eq!(
            live,
            vec![
                reading("claude"),
                reading("codex"),
                failure("gemini", readers::Failure::Timeout),
                failure("other", readers::Failure::Timeout),
            ]
        );
    }
}
