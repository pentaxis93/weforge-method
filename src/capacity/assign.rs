//! `route assign`: which provider implements and which reviews, for the rig a
//! part belongs to, chosen by the meters' room and the proven models; or which
//! provider the city's upkeep runs on.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::Env;
use super::burn::{self, Row};
use super::harness;
use super::readings;
use super::routes::{self, Assignment, Gc, Usable};
use super::table::{Class, Table, provider_of};
use crate::clock::Utc;
use crate::policy::resolve::{self, Move};
use crate::policy::tier_name;

/// What the caller asked of `route assign`.
pub struct Request {
    pub target: String,
    pub implement: Option<String>,
    pub review: Option<String>,
    /// The provider the city's upkeep runs on, named by the Mayor.
    pub upkeep: Option<String>,
    pub moves: Vec<String>,
    pub reason: Option<String>,
}

/// A provider's room, as its own meters say: the least spare of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Room {
    /// Every meter has a fresh reading, and the least spare among them.
    Known(i64),
    /// Every meter is fresh, and none has a pace yet to say what is spare.
    Early,
    /// A meter has no fresh reading.
    Stale,
}

impl Room {
    /// The order providers are chosen in: most room first, then a provider
    /// whose room is not known yet, then one with no fresh reading, and last
    /// a provider with no room, which is chosen only where no other can take
    /// the kind.
    fn rank(self) -> (u8, i64) {
        match self {
            Self::Known(spare) if spare > 0 => (0, -spare),
            Self::Early => (1, 0),
            Self::Stale => (2, 0),
            Self::Known(spare) => (3, -spare),
        }
    }

    fn has_room(self) -> bool {
        self.rank().0 < 3
    }

    /// The word the form prints for a provider, never its figures.
    fn word(self) -> &'static str {
        match self {
            Self::Known(spare) if spare > 0 => "has room",
            Self::Known(_) => "no room",
            Self::Early => "early",
            Self::Stale => "stale",
        }
    }
}

/// A provider's room from the meter rows `burn::rows` worked out: a meter
/// declared within another is left out.
fn room_of(rows: &[Row], provider: &str) -> Room {
    let own: Vec<_> = rows
        .iter()
        .filter(|row| provider_of(&row.meter) == provider && row.within.is_none())
        .collect();
    if own.is_empty()
        || own
            .iter()
            .any(|row| !matches!(row.state, burn::State::Fresh | burn::State::Early))
    {
        return Room::Stale;
    }
    match own.iter().filter_map(|row| row.spare).min() {
        Some(spare) => Room::Known(spare),
        None => Room::Early,
    }
}

fn word(direction: Move) -> &'static str {
    match direction {
        Move::Up => "up",
        Move::Down => "down",
    }
}

/// A kind's model on a provider, as the assignment names it.
struct Placed {
    provider: String,
    model: String,
    effort: String,
}

impl Placed {
    fn at(&self) -> String {
        format!("{}@{}", self.model, self.effort)
    }
}

fn parse_moves(request: &Request, kinds: &[&str]) -> Result<BTreeMap<String, Move>, String> {
    let mut moves = BTreeMap::new();
    for text in &request.moves {
        let (kind, direction) = text
            .split_once('=')
            .ok_or_else(|| format!("--move wants <kind>=<up|down>, not {text:?}"))?;
        if !kinds.contains(&kind) {
            return Err(format!(
                "cannot move {kind} for {}; its kinds are {}",
                request.target,
                kinds.join(", ")
            ));
        }
        let direction = match direction {
            "up" => Move::Up,
            "down" => Move::Down,
            other => return Err(format!("--move wants up or down, not {other:?}")),
        };
        if moves.insert(kind.to_owned(), direction).is_some() {
            return Err(format!("{kind} is moved twice"));
        }
    }
    Ok(moves)
}

/// A kind's tier before any move.
fn base_tier(table: &Table, kind: &str) -> Result<Class, String> {
    let (tier, _, _) = resolve::tier_of(table, kind)?;
    Ok(tier)
}

/// The model the kind takes on the provider, where the provider has one: at
/// the kind's tier, or, where the request moves the kind, at the next class up
/// or down for which the table holds a model on that provider.
fn placed(
    table: &Table,
    kind: &str,
    moves: &BTreeMap<String, Move>,
    provider: &str,
) -> Result<Option<Placed>, String> {
    let tier = base_tier(table, kind)?;
    let class = match moves.get(kind) {
        None => tier,
        Some(direction) => match resolve::step(table, kind, tier, provider, *direction) {
            Ok(class) => class,
            Err(_) => return Ok(None),
        },
    };
    let Some(named) = resolve::model_at(table, class, provider) else {
        return Ok(None);
    };
    let effort = named.effort.clone().ok_or_else(|| {
        format!(
            "the {} class for {provider} names no effort",
            tier_name(class)
        )
    })?;
    Ok(Some(Placed {
        provider: provider.to_owned(),
        model: named.id.clone(),
        effort,
    }))
}

/// The pair, or the one provider, the meters choose.
struct Choice {
    implement: String,
    review: String,
    /// Why one provider takes both kinds, where one does.
    why: Option<String>,
}

/// Choose providers for implement and review among those that can take each
/// kind, by room: the pair of two different providers with most room,
/// implementing on the richer; where only one provider can serve, both kinds
/// on it. A provider with no room is chosen only where no other can take the
/// kind.
fn choose(
    rooms: &BTreeMap<String, Room>,
    can_implement: &[String],
    can_review: &[String],
    named: (Option<&str>, Option<&str>),
) -> Option<Choice> {
    let allowed = |candidates: &[String], named: Option<&str>| -> Vec<String> {
        candidates
            .iter()
            .filter(|provider| named.is_none_or(|name| name == provider.as_str()))
            .cloned()
            .collect()
    };
    let implementers = allowed(can_implement, named.0);
    let reviewers = allowed(can_review, named.1);
    for with_room_only in [true, false] {
        let usable = |provider: &String| !with_room_only || rooms[provider].has_room();
        let mut order: Vec<_> = rooms.keys().filter(|p| usable(p)).collect();
        order.sort_by_key(|provider| (rooms[*provider].rank(), provider.as_str()));
        let position = |provider: &String| order.iter().position(|p| *p == provider);
        let mut best: Option<((usize, usize, usize), &String, &String)> = None;
        for implementer in implementers.iter().filter(|p| usable(p)) {
            for reviewer in reviewers.iter().filter(|p| usable(p)) {
                if implementer == reviewer {
                    continue;
                }
                let (Some(i), Some(r)) = (position(implementer), position(reviewer)) else {
                    continue;
                };
                let key = (i.min(r), i.max(r), i);
                if best.is_none_or(|(old, _, _)| key < old) {
                    best = Some((key, implementer, reviewer));
                }
            }
        }
        if let Some((_, implementer, reviewer)) = best {
            return Some(Choice {
                implement: implementer.clone(),
                review: reviewer.clone(),
                why: None,
            });
        }
        let single = order
            .iter()
            .find(|provider| implementers.contains(*provider) && reviewers.contains(*provider));
        if let Some(provider) = single {
            let others: Vec<String> = rooms
                .keys()
                .filter(|other| other != provider)
                .map(|other| {
                    let reason = if !can_implement.contains(other) && !can_review.contains(other) {
                        "can take neither kind".to_owned()
                    } else if !rooms[other].has_room() {
                        "has no room".to_owned()
                    } else {
                        "cannot take the other kind".to_owned()
                    };
                    format!("{other} {reason}")
                })
                .collect();
            let why = if others.is_empty() {
                format!("{provider} is the city's only provider")
            } else {
                others.join("; ")
            };
            return Some(Choice {
                implement: (*provider).clone(),
                review: (*provider).clone(),
                why: Some(why),
            });
        }
    }
    None
}

/// A standing build in the rig: an open convoy slung to run, with an open
/// drain unit naming it. A stopped build's drain is closed, so it is not
/// counted, and a derived convoy not yet slung carries no route.
fn running_build(rows: &[Value]) -> Option<String> {
    let meta = |row: &Value, key: &str| {
        row["metadata"][key]
            .as_str()
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let open = |row: &Value| row["status"] != "closed";
    rows.iter()
        .filter(|row| {
            open(row)
                && meta(row, "gc.plan.kind").as_deref() == Some("convoy")
                && meta(row, "gc.execution_routed_to").is_some()
        })
        .find(|convoy| {
            let id = convoy["id"].as_str().unwrap_or_default();
            rows.iter().any(|unit| {
                open(unit)
                    && meta(unit, "gc.kind").as_deref() == Some("drain")
                    && meta(unit, "gc.parent_convoy_id").as_deref() == Some(id)
            })
        })
        .map(|convoy| {
            convoy["title"]
                .as_str()
                .or_else(|| convoy["id"].as_str())
                .unwrap_or("a build")
                .to_owned()
        })
}

fn assigned_line(scope: &str, parts: &[(&str, &Placed)]) -> String {
    let parts: Vec<_> = parts
        .iter()
        .map(|(kind, placed)| format!("{kind} {} on {}", placed.at(), placed.provider))
        .collect();
    format!("assigned: {scope} {}", parts.join(", "))
}

pub fn run(table: &Table, city: &Path, env: &Env, request: Request) -> Result<bool, String> {
    let for_city = request.target == "city";
    let kinds: &[&str] = if for_city {
        &["upkeep"]
    } else {
        &["implement", "review"]
    };
    if for_city && (request.implement.is_some() || request.review.is_some()) {
        return Err(
            "the city is assigned upkeep alone; it names its provider with --upkeep, not implement or review"
                .into(),
        );
    }
    if !for_city && request.upkeep.is_some() {
        return Err(
            "--upkeep names the city's upkeep provider; a part names implement and review".into(),
        );
    }
    for name in request
        .implement
        .iter()
        .chain(&request.review)
        .chain(&request.upkeep)
    {
        if !table.providers.contains_key(name) {
            return Err(format!("{name} is not a provider of this city"));
        }
    }
    let moves = parse_moves(&request, kinds)?;
    let reason = request.reason.as_deref().map(str::trim);
    if (request.implement.is_some()
        || request.review.is_some()
        || request.upkeep.is_some()
        || !moves.is_empty())
        && reason.is_none_or(str::is_empty)
    {
        return Err("--reason is required with a named provider or a move".into());
    }
    let now = Utc::now(env).map_err(|_| "invalid clock".to_owned())?;
    let dir = table.dir(city);
    let _lock = routes::lock(&dir)?;
    let mut state = routes::load(&dir)?;
    routes::read_in_kinds(&mut state)?;
    let mut gc = Gc {
        city,
        env,
        failed: false,
    };
    let Some(ctx) = routes::kinds_context(&mut gc, table, city)? else {
        return Ok(true);
    };
    // The fragment writes a provider's entries only where the configuration
    // holds it, so only such a provider can be assigned.
    for name in request
        .implement
        .iter()
        .chain(&request.review)
        .chain(&request.upkeep)
    {
        if !ctx.providers.names.contains(name) {
            return Err(format!(
                "{name} is absent from the resolved city configuration"
            ));
        }
    }

    // The rig a part belongs to is the one whose prefix its id carries.
    let (scope, part) = if for_city {
        ("city".to_owned(), None)
    } else {
        let prefix = request
            .target
            .split_once('-')
            .map(|(prefix, _)| prefix)
            .filter(|prefix| !prefix.is_empty())
            .ok_or_else(|| format!("{} is not a part id", request.target))?;
        let Some(listing) = gc.json(&["rig", "list", "--json"]) else {
            return Ok(true);
        };
        let rig = listing["rigs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|rig| rig["hq"].as_bool() != Some(true))
            .find(|rig| rig["prefix"].as_str() == Some(prefix))
            .and_then(|rig| rig["name"].as_str())
            .ok_or_else(|| format!("no rig carries the prefix {prefix}"))?;
        (rig.to_owned(), Some(request.target.clone()))
    };
    // Every kind assigned has an agent in the rig, or in the city, to give
    // its entries to.
    routes::validate_kind_targets(table, &ctx.agents, &scope, kinds)?;

    let now_text = now.to_string();
    let rows = burn::rows(
        table,
        &readings::load(&dir).map_err(|e| e.to_string())?,
        now,
    );
    let rooms: BTreeMap<String, Room> = table
        .providers
        .keys()
        .filter(|provider| ctx.providers.names.contains(*provider))
        .map(|provider| (provider.clone(), room_of(&rows, provider)))
        .collect();
    let meters: Vec<String> = rooms
        .iter()
        .map(|(provider, room)| format!("meter: {provider} {}", room.word()))
        .collect();

    // A rig with an assigned build running keeps its assignment.
    if !for_city && let Some(standing) = state.assignments.get(&scope) {
        let Some(listing) = gc.json(&["bd", "--rig", &scope, "list", "--all", "--json", "-n", "0"])
        else {
            return Ok(true);
        };
        if let Some(build) = running_build(listing.as_array().map_or(&[][..], Vec::as_slice)) {
            let mut standing_parts = Vec::new();
            for kind in ["implement", "review"] {
                if let Some(provider) = standing.provider_of(kind)
                    && let Some(placed) = placed(table, kind, &standing.moves, provider)?
                {
                    standing_parts.push((kind, placed));
                }
            }
            let parts: Vec<_> = standing_parts.iter().map(|(k, p)| (*k, p)).collect();
            println!("{}", assigned_line(&scope, &parts));
            for line in &meters {
                println!("{line}");
            }
            println!("stands: {scope} runs {build}; the new build runs on it");
            return Ok(gc.failed);
        }
    }

    // The providers that can take each kind, then the choice.
    let can_take = |kind: &str| -> Result<Vec<String>, String> {
        let mut providers = Vec::new();
        for provider in rooms.keys() {
            if placed(table, kind, &moves, provider)?.is_some() {
                providers.push(provider.clone());
            }
        }
        Ok(providers)
    };
    let named = (request.implement.as_deref(), request.review.as_deref());
    let choice = if for_city {
        let candidates = can_take("upkeep")?;
        if let Some(name) = request.upkeep.as_deref()
            && !candidates.iter().any(|p| p == name)
        {
            let moved = match moves.get("upkeep") {
                Some(direction) => format!(", moved {}", word(*direction)),
                None => String::new(),
            };
            return Err(format!(
                "{name} has no model at upkeep's tier, {}{moved}",
                tier_name(base_tier(table, "upkeep")?)
            ));
        }
        let provider = candidates
            .iter()
            .filter(|p| {
                request
                    .upkeep
                    .as_deref()
                    .is_none_or(|name| name == p.as_str())
            })
            .filter(|p| rooms[*p].has_room())
            .chain(candidates.iter().filter(|p| {
                request
                    .upkeep
                    .as_deref()
                    .is_none_or(|name| name == p.as_str())
            }))
            .min_by_key(|p| (!rooms[*p].has_room(), rooms[*p].rank(), p.as_str()))
            .cloned();
        provider.map(|provider| Choice {
            implement: provider.clone(),
            review: provider,
            why: None,
        })
    } else {
        for (kind, name) in [("implement", named.0), ("review", named.1)] {
            if let Some(name) = name
                && !can_take(kind)?.iter().any(|p| p == name)
            {
                let moved = match moves.get(kind) {
                    Some(direction) => format!(", moved {}", word(*direction)),
                    None => String::new(),
                };
                return Err(format!(
                    "{name} has no model at {kind}'s tier, {}{moved}",
                    tier_name(base_tier(table, kind)?)
                ));
            }
        }
        choose(&rooms, &can_take("implement")?, &can_take("review")?, named)
    };
    let needs_choosing = if for_city {
        request.upkeep.is_none()
    } else {
        named.0.is_none() || named.1.is_none()
    };
    if needs_choosing && rooms.values().all(|room| *room == Room::Stale) {
        for line in &meters {
            println!("{line}");
        }
        return Err(if for_city {
            "no provider has a fresh reading; the Mayor names the upkeep provider with --upkeep and --reason"
        } else {
            "no provider has a fresh reading; the Mayor names the providers with --implement and --review"
        }
        .into());
    }
    let Some(choice) = choice else {
        return Err(format!(
            "no provider can take {} at this tier",
            kinds.join(" and ")
        ));
    };

    let chosen: Vec<(&str, Placed)> = if for_city {
        vec![(
            "upkeep",
            placed(table, "upkeep", &moves, &choice.implement)?
                .expect("a provider that can take it"),
        )]
    } else {
        vec![
            (
                "implement",
                placed(table, "implement", &moves, &choice.implement)?
                    .expect("a provider that can take it"),
            ),
            (
                "review",
                placed(table, "review", &moves, &choice.review)?
                    .expect("a provider that can take it"),
            ),
        ]
    };
    let parts: Vec<_> = chosen
        .iter()
        .map(|(kind, placed)| (*kind, placed))
        .collect();

    // Only then are the chosen models read through `usable`: where one is
    // unproven or due, the proof to run is named and nothing changes.
    let Some(proofs) = gc.list("route-proof") else {
        return Ok(true);
    };
    let (harness, _) = harness::current(table, city, env);
    let standing = routes::standing(table, &proofs, &harness);
    let unproven: Vec<_> = chosen
        .iter()
        .filter(|(kind, placed)| {
            routes::usable(table, &standing, kind, &placed.model) != Usable::Proven
        })
        .collect();
    if !unproven.is_empty() {
        for line in &meters {
            println!("{line}");
        }
        let pairs: Vec<_> = chosen
            .iter()
            .map(|(kind, placed)| format!("{kind}={}", placed.model))
            .collect();
        println!("prove: route prove --rig {scope} {}", pairs.join(" "));
        return Ok(gc.failed);
    }

    println!("{}", assigned_line(&scope, &parts));
    for line in &meters {
        println!("{line}");
    }
    if let Some(why) = &choice.why {
        println!("one model: {why}");
    }

    let entry = state.assignments.entry(scope.clone()).or_default();
    *entry = Assignment {
        implement: (!for_city).then(|| choice.implement.clone()),
        review: (!for_city).then(|| choice.review.clone()),
        upkeep: for_city.then(|| choice.implement.clone()),
        part: part.clone().unwrap_or_else(|| "city".to_owned()),
        at: now_text.clone(),
        moves: moves.clone(),
    };
    let changed = routes::save(table, &state, &dir, Some(&ctx))?;
    let written = changed
        .then(|| Utc::now(env))
        .transpose()
        .map_err(|_| "invalid clock".to_owned())?;

    if let Some(part) = &part {
        let mut text = format!(
            "Assigned: {} ({now_text})",
            parts
                .iter()
                .map(|(kind, placed)| format!("{kind} {} on {}", placed.at(), placed.provider))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if let (Some(reason), true) = (reason, named.0.is_some() || named.1.is_some()) {
            text.push_str(&format!("; named: {reason}"));
        }
        if gc
            .call(&["bd", "--rig", &scope, "comments", "add", part, &text])
            .is_some()
        {
            println!("recorded: {part}");
        }
        for (kind, direction) in &moves {
            let note = format!(
                "Moved: {kind} {}: {}",
                word(*direction),
                reason.unwrap_or_default()
            );
            gc.call(&["bd", "--rig", &scope, "comments", "add", part, &note]);
        }
        if !moves.is_empty() {
            let moved: Vec<_> = moves
                .iter()
                .map(|(kind, direction)| format!("{kind}:{}", word(*direction)))
                .collect();
            let mark = format!("weforge.policy.moved={}", moved.join(","));
            gc.call(&[
                "bd",
                "--rig",
                &scope,
                "update",
                part,
                "--set-metadata",
                &mark,
            ]);
        }
    }
    gc.reload_applied(table, &state, &dir, Some(&ctx), written);
    Ok(gc.failed)
}
