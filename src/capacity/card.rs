//! Read-only capacity facts and their text and JSON presentations.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::Env;
use super::burn::{self, Forecast, Row};
use super::harness::{self, Harness};
use super::readers;
use super::readings::{self, Reading};
use super::routes::{self, State, Usable};
use super::table::{Table, provider_of};
use crate::clock::Utc;
use crate::machine::{self, Machine};
use crate::work::{self, pipeline::Pipeline, queue::Rows};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proof {
    Proven,
    Due,
    Unproven,
}

/// One provider's model at a convoy kind's tier, with its standing.
pub struct KindProvider {
    pub provider: String,
    pub model: String,
    pub effort: String,
    pub proof: Proof,
}

/// A convoy kind: its tier and the providers that hold a model at it.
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
    pub effort: String,
    /// The one-tier move the assignment made from the kind's own tier.
    pub moved: Option<crate::policy::resolve::Move>,
    /// Whether an open proof gives the assignment, over any ordinary one.
    pub proof: bool,
}

pub struct Card {
    pub at: Utc,
    pub pipeline: Pipeline,
    pub burn: Vec<Row>,
    /// Each convoy kind with its tier and providers.
    pub kinds: Vec<KindRoute>,
    /// What each rig, or `city`, stands assigned, by kind: an open proof's
    /// entries over the ordinary assignment's.
    pub assignments: BTreeMap<String, Vec<Assigned>>,
    pub warnings: Vec<String>,
    pub machine: Machine,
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
    let mut kinds = Vec::new();
    let mut warnings = Vec::new();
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
    let assignments = assigned(table, state);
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
        kinds,
        assignments,
        warnings,
        machine,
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
            by_scope.entry(proof.rig.clone()).or_default().insert(
                kind,
                Assigned {
                    kind: kind.to_owned(),
                    provider: model.provider,
                    tier: crate::policy::tier_name(model.class).to_owned(),
                    model: model.name,
                    effort: model.effort,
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
    let mut details = vec![
        assigned.model.clone(),
        assigned.tier.clone(),
        assigned.effort.clone(),
    ];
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

/// The same facts as text, with optional facts represented by JSON null.
pub fn json(card: &Card) -> Value {
    let burn: Vec<_> =
        card.burn
            .iter()
            .map(|row| {
                let state = match row.state {
                    burn::State::Fresh => "fresh",
                    burn::State::Old => "old",
                    burn::State::Missing => "missing",
                    burn::State::NoGauge => "no_gauge",
                    burn::State::Unconfigured => "unconfigured",
                };
                let failure = row.failure.as_ref().map(
                    |failure| json!({"kind": failure.kind, "since": failure.since.to_string()}),
                );
                let (used_up_by, unused) = match row.forecast {
                    Some(Forecast::UsedUp(at)) => (Some(at.to_string()), None),
                    Some(Forecast::Unused(points)) => (None, Some(points)),
                    None => (None, None),
                };
                let mut burn = json!({
                    "label": row.label,
                    "kind": if row.is_credit { "credit" } else { "window" },
                    "meter": row.meter,
                    "state": state,
                    "percent": row.percent,
                    "left": row.left(),
                    "used_up_by": used_up_by,
                    "unused": unused,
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
        "pipeline": work::pipeline_json(&card.pipeline),
        "burn": burn,
        "kinds": kinds,
        "assignments": assignments,
        "warnings": warnings,
        "running": work::running_json(&card.pipeline.running),
        "machine": {
            "load": card.machine.load,
            "cores": card.machine.cores,
            "memory_available": card.machine.available,
            "memory_total": card.machine.total,
            "nix_build": card.machine.nix_build
        }
    })
}

/// A past time, with its date where its weekday alone could name a day a
/// week or more before `now`, as the record's weeks of readings can, or one
/// ahead of it, as a gauge's clock can be.
fn past(at: Utc, now: Utc) -> String {
    if at <= now && now.0 - at.0 < 6 * 86_400 {
        return at.weekday_time();
    }
    let iso = at.to_string();
    format!("{} {}", &iso[..10], at.weekday_time())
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
    let mut result = json!({
        "remaining_usd": dollars(credit.remaining_micros),
        "burn_24h_usd": dollars(credit.burn_24h_micros),
        "basis": credit.basis,
    });
    if let Some(verified) = credit.verified_credit {
        result["verified_credit"] = json!({
            "remaining_usd": dollars(verified.remaining_micros),
            "next_expiry": verified.next_expiry.map(|expiry| json!({
                "at": Utc(expiry.at).to_string(),
                "usd": dollars(expiry.micros),
            })),
        });
    }
    result
}

/// Money on the card: dollars and cents, the cents rounded down for a
/// balance and up for a spend.
fn dollars(micros: u64, round_up: bool) -> String {
    let cents = if round_up {
        micros.div_ceil(10_000)
    } else {
        micros / 10_000
    };
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// A credit pool's line: what is left of a month's credit and the last day's
/// spend, or the word for a pool before its key or after its 402. The
/// word for a missing key follows the reading's basis, not its age, so an old
/// no-key reading still says so, and not a balance of zero.
fn credit_text(row: &Row, credit: &burn::CreditBurn, now: Utc) -> String {
    let mut result = match (credit.basis.as_str(), credit.verified_credit) {
        ("unconfigured", _) => "unconfigured (no key)".to_owned(),
        ("exhausted-402", _) => "exhausted (http 402)".to_owned(),
        (_, Some(verified)) => {
            let mut line = format!(
                "~${} verified credit left",
                dollars(verified.remaining_micros, false)
            );
            if let Some(expiry) = verified.next_expiry {
                let at = Utc(expiry.at).to_string();
                let day = at.split_once('T').map_or(at.as_str(), |(day, _)| day);
                line.push_str(&format!(
                    " · ${} drops on {day}",
                    dollars(expiry.micros, false)
                ));
            }
            line.push_str(&format!(
                " · ${} in 24h",
                dollars(credit.burn_24h_micros, true)
            ));
            line
        }
        (_, None) => format!(
            "~${} of a month's credit left · ${} in 24h",
            dollars(credit.remaining_micros, false),
            dollars(credit.burn_24h_micros, true)
        ),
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
    let until = row.resets_at.filter(|reset| *reset > now);
    let mut result = if let Some(until) = row.used_up(now) {
        let paid = if provider_of(&row.meter) == "codex" {
            ", and a run would be paid"
        } else {
            ""
        };
        format!("used up until {}{paid}", until.weekday_time())
    } else {
        let left = row.left().unwrap_or_default();
        match until {
            Some(until) => format!(
                "{percent:>3}% used · {left}% left until {}",
                until.weekday_time()
            ),
            None => format!("{percent:>3}% used"),
        }
    };
    result.push_str(&tail(row, now));
    result
}

/// What every meter's line ends with: the time of a reading that is not the
/// meter now, where the last day's use leads, and a failed read.
fn tail(row: &Row, now: Utc) -> String {
    let mut result = String::new();
    if row.state == burn::State::Old {
        match row.as_of {
            Some(at) => result.push_str(&format!(" · as of {}", past(at, now))),
            None => result.push_str(" · as of an unknown time"),
        }
    }
    match row.forecast {
        Some(Forecast::UsedUp(at)) => {
            result.push_str(&format!(" · used up by {}", at.weekday_time()))
        }
        Some(Forecast::Unused(points)) => result.push_str(&format!(" · {points}% unused then")),
        None => {}
    }
    if let Some(failure) = &row.failure {
        result.push_str(&format!(" · {}", failure_text(failure, now)));
    }
    result
}

/// A short window within a meter, such as Gemini's five hours, is shown only
/// from this many points used until its reset.
const NEARLY_USED_UP: u32 = 80;

fn shown(row: &Row, now: Utc) -> bool {
    row.within.is_none()
        || !row.short
        || (row.percent >= Some(NEARLY_USED_UP) && row.resets_at.is_some_and(|reset| reset > now))
}

/// A meter within another shows its use against its own cap, and its purpose.
fn within_text(row: &Row, now: Utc) -> String {
    let until = row
        .resets_at
        .filter(|reset| *reset > now)
        .map(Utc::weekday_time);
    let mut result = match (row.used_up(now), row.percent, until) {
        (Some(reset), _, _) => format!("used up until {}", reset.weekday_time()),
        (None, Some(percent), Some(until)) => format!("{percent}% of its cap until {until}"),
        (None, Some(percent), None) => format!("{percent}% of its cap"),
        (None, None, _) => "missing".into(),
    };
    if let Some(purpose) = &row.purpose {
        result.push_str(&format!(" · {purpose} only"));
    }
    result.push_str(&tail(row, now));
    result
}

/// Print the card from Queues down. Heading and Room belong to the Mayor.
pub fn text(card: &Card) -> String {
    let mut out = work::stages_text(&card.pipeline);
    out.push_str("Burn      used · left until the reset · where the last day's use leads\n");
    let label_width = card
        .burn
        .iter()
        .filter(|row| row.within.is_none())
        .map(|row| row.label.chars().count())
        .max()
        .unwrap_or(0);
    let mut above = None;
    for row in card.burn.iter().filter(|row| shown(row, card.at)) {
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
    out.push_str(&work::running_text(&card.pipeline.running));
    out.push_str(&format!("Machine   {}\n", card.machine.text()));
    out.push_str(&work::unreadable_text(&card.pipeline));
    out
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
    print_card(table, city, env, as_json, now, live)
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
    let (stores, mut pipeline) = work::read(city, env);
    let machine = machine::read(&machine::root(env));
    if !machine.complete() {
        unreadable.push("machine".to_owned());
    }
    pipeline.unreadable.extend(unreadable);
    pipeline.unreadable.sort();
    pipeline.unreadable.dedup();
    // Read each provider's harness as `route` does, so a standing the route
    // command derives as due is not shown as proven.
    let (harness, harness_warnings) = harness::current(table, city, env);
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
    let rows = Rows::new(stores.rows(), true, now);
    let queue = rows.queue();
    if as_json {
        let mut card = json(&card);
        card["queue"] = json!(queue);
        println!("{card}");
    } else {
        print!("{}{}", work::queue_text(&queue), text(&card));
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
