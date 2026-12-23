//! The sweep's case `next`: read the queue, look up what the listings do not
//! tell, read it again, and tell the Mayor of the next piece of work. The
//! rules are [`queue`]'s; this is the reading, the questions, and the mail.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::time::Instant;

use serde_json::Value;

use super::{Beads, LIAISON, MAYOR, Mail, State, Sweep, Wake, lost, need, text};
use crate::capacity::card;
use crate::capacity::pipeline::{Stores, parent};
use crate::capacity::queue::{self, Ask, Asked, Facts, Kind, Known, NoAnswer, Piece, Queue, Rows};
use crate::clock::Utc;
use crate::wait;
use crate::workflow::{StoreRead, bd, rig_of};

/// The store calls one run may spend on questions.
const CALLS: usize = 10;

/// The most a build's question takes: its root and its convoy where they are
/// not listed, what the convoy tracks, and one task.
const BUILD_CALLS: usize = 4;

const DAY: u64 = 24 * 60 * 60;

impl Wake<'_> {
    /// Offer the Mayor the next piece of work, tell of pieces left a day, and
    /// tell the liaison where there is none. Nothing is changed before a
    /// shared read has failed.
    pub(super) fn next(
        &self,
        sweep: &Sweep,
        state: &mut State,
        path: &Path,
    ) -> Result<bool, String> {
        // No question begins after half of the case's time.
        let now = Instant::now();
        let until = now + self.deadline.saturating_duration_since(now) / 2;
        let run = sweep.run()?;
        let liaison_open = need(&sweep.liaison_open, "the open mail to the liaison")?;
        let beads = sweep.beads()?;
        let rigs = sweep.rigs()?;
        // Without the sessions no hand is woken and every claim is live.
        let sessions = sweep.sessions().ok();

        let stores = queue_stores(beads);
        let since: BTreeMap<String, Utc> = state
            .ready
            .iter()
            .chain(&state.faults)
            .filter_map(|(key, at)| Some((key.clone(), Utc::parse(at).ok()?)))
            .collect();
        let read = |known: &Known| -> Queue {
            queue::read(&Facts {
                stores: &stores,
                closed: false,
                unreadable: &[],
                sessions,
                known,
                since: &since,
                quiet: sweep.quiet,
                now: sweep.now,
            })
        };

        let mut known = state.known.clone();
        forget(&mut known, &stores);
        let mut queue = read(&known);
        if !queue.asks.is_empty() {
            let asked = Utc::to_string(&sweep.now);
            let bare = Known::default();
            let facts = Facts {
                stores: &stores,
                closed: false,
                unreadable: &[],
                sessions,
                known: &bare,
                since: &since,
                quiet: sweep.quiet,
                now: sweep.now,
            };
            let rows = Rows::new(&facts);
            let left = self.put(&queue.asks, &rows, rigs, &mut known, &asked, until);
            if left > 0 {
                println!("next: {left} question(s) not answered yet");
            }
            queue = read(&known);
        }
        // An epic found to have had a phase is a change for good.
        known
            .changes
            .extend(queue.changes.iter().map(|change| change.epic.clone()));
        state.known = known;

        let now = sweep.now.to_string();
        let kept = |held: &mut BTreeMap<String, String>, keys: Vec<String>| {
            let keys: BTreeSet<String> = keys.into_iter().collect();
            held.retain(|key, _| keys.contains(key));
            for key in keys {
                held.entry(key).or_insert_with(|| now.clone());
            }
        };
        kept(
            &mut state.ready,
            queue.pieces.iter().map(|piece| piece.key.clone()).collect(),
        );
        kept(
            &mut state.faults,
            queue.findings.iter().map(|finding| finding.key()).collect(),
        );
        // A wake is told by the case of the hands, and is no offer.
        let offered: Vec<(&Piece, u64)> = queue
            .pieces
            .iter()
            .filter(|piece| piece.kind != Kind::Wake)
            .map(|piece| {
                let age = state
                    .ready
                    .get(&piece.key)
                    .and_then(|at| Utc::parse(at).ok())
                    .map_or(0, |at| sweep.now.since(at).max(0) as u64);
                (piece, age)
            })
            .collect();
        let oldest = offered.iter().max_by_key(|(_, age)| *age).copied();
        let city = self.city.display();
        let mut mailed = false;
        if let (Some((next, _)), Some((_, age))) = (offered.first(), oldest)
            && age > sweep.quiet
        {
            mailed |= self.mail_to(
                MAYOR,
                run.open,
                &run,
                state,
                path,
                &Mail {
                    case: "next-offer",
                    identity: "next-offer",
                    every: None,
                    subject: "wake: work is ready to start",
                    body: &format!(
                        "The next piece of work is ready to start: {}.\nRead gc --city {city} weforge-method capacity.",
                        card::describe(next)
                    ),
                    label: "next-offer",
                },
            )?;
        }
        if let Some((longest, age)) = oldest
            && age >= DAY
        {
            let late = offered.iter().filter(|(_, age)| *age >= DAY).count();
            mailed |= self.mail_to(
                MAYOR,
                run.open,
                &run,
                state,
                path,
                &Mail {
                    case: "next-overdue",
                    identity: "next-overdue",
                    every: Some(DAY),
                    subject: "wake: work has been ready for a day",
                    body: &format!(
                        "Pieces ready for a day or more: {late}, the oldest for {}: {}.\nEach can start; no one has started it.\nRead gc --city {city} weforge-method capacity.",
                        lost::age_words(age),
                        card::describe(longest)
                    ),
                    label: "next-overdue",
                },
            )?;
        }
        if queue.pieces.is_empty() && queue.unanswered == 0 {
            mailed |= self.mail_to(
                LIAISON,
                liaison_open,
                &run,
                state,
                path,
                &Mail {
                    case: "next-empty",
                    identity: "next-empty",
                    every: Some(DAY),
                    subject: "wake: no work is ready",
                    body: &format!(
                        "No piece of work is ready to start, and no question is unanswered.\nRead gc --city {city} weforge-method capacity."
                    ),
                    label: "next-empty",
                },
            )?;
        }
        // The case `open-waits`, which runs last, tells of the findings too.
        sweep.findings.replace(Some(queue.findings));
        Ok(mailed)
    }

    /// Put the questions, those never asked first and then those asked longest
    /// ago, within the run's calls and until `until`, and record each one put.
    /// Returns how many were not put.
    fn put(
        &self,
        asks: &[Ask],
        rows: &Rows,
        rigs: &Value,
        known: &mut Known,
        at: &str,
        until: Instant,
    ) -> usize {
        let mut asks: Vec<&Ask> = asks.iter().collect();
        asks.sort_by_cached_key(|ask| known.asked.get(&ask.key()).map(|asked| asked.at.clone()));
        let bounded = Wake {
            deadline: until,
            ..*self
        };
        let mut calls = 0;
        let mut left = 0;
        for ask in asks {
            let needs = if matches!(ask, Ask::Build(_)) {
                BUILD_CALLS
            } else {
                1
            };
            if calls + needs > CALLS || Instant::now() >= until {
                left += 1;
                continue;
            }
            let answer = match bounded.look_up(ask, rows, rigs, known, &mut calls) {
                Ok(true) => None,
                Ok(false) => Some(NoAnswer::None),
                Err(_) => Some(NoAnswer::Failed),
            };
            match answer {
                Some(answer) => known.asked.insert(
                    ask.key(),
                    Asked {
                        at: at.to_owned(),
                        answer,
                    },
                ),
                None => known.asked.remove(&ask.key()),
            };
        }
        left
    }

    /// Put one question, adding the store calls it takes to `calls`. `true`:
    /// the answer is kept in `known`. `false`: the store answered that there is
    /// none. The store answers alike for a bead it does not hold and for a read
    /// that failed, so a bead's question has no `false`.
    fn look_up(
        &self,
        ask: &Ask,
        rows: &Rows,
        rigs: &Value,
        known: &mut Known,
        calls: &mut usize,
    ) -> Result<bool, String> {
        let show = |id: &str, calls: &mut usize| -> Result<Value, String> {
            match rows.bead(id) {
                Some(bead) => Ok(bead.clone()),
                None => {
                    *calls += 1;
                    self.show(id, rigs)
                }
            }
        };
        match ask {
            Ask::Bead(id) => {
                *calls += 1;
                let bead = self.show(id, rigs)?;
                if bead["status"] != "closed" {
                    return Err("the bead is open and not listed".into());
                }
                known.closed.insert(id.clone(), wait::is_merged(&bead));
                let parent = parent(&bead).unwrap_or_default();
                known.parents.insert(id.clone(), parent.to_owned());
                Ok(true)
            }
            Ask::Epic(id) => {
                *calls += 1;
                let found = queue::has_phase(&self.children(id, rigs)?);
                if found {
                    known.changes.insert(id.clone());
                }
                Ok(found)
            }
            Ask::Tasks(id) => {
                *calls += 1;
                let children = self.children(id, rigs)?;
                let found = children.iter().any(|child| !queue::is_finding(child));
                if found {
                    known.tasks.insert(id.clone());
                }
                Ok(found)
            }
            Ask::Build(root) => {
                let bead = show(root, calls)?;
                let Some(convoy) = text(&bead["metadata"], "gc.input_convoy_id") else {
                    known.builds.insert(root.clone(), String::new());
                    return Ok(true);
                };
                let listed = rows.bead(convoy).is_some();
                let convoy_bead = show(convoy, calls)?;
                if convoy_bead["metadata"]["gc.plan.kind"] != "convoy" {
                    known.builds.insert(root.clone(), String::new());
                    return Ok(true);
                }
                let first = if listed {
                    convoy_bead["dependencies"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .find(|edge| edge["type"] == "tracks")
                        .and_then(|edge| text(edge, "depends_on_id"))
                        .map(str::to_owned)
                } else {
                    *calls += 1;
                    let mut args = bd(rig_of(convoy, rigs)?.0);
                    args.extend(["dep", "list", convoy, "--type", "tracks", "--json"]);
                    self.json(&args)?
                        .as_array()
                        .and_then(|members| members.first())
                        .and_then(|member| text(member, "id"))
                        .map(str::to_owned)
                };
                let first = first.ok_or("the build's convoy tracks no task")?;
                let task = show(&first, calls)?;
                let part = parent(&task).ok_or("the build's task lies in no part")?;
                known.builds.insert(root.clone(), part.to_owned());
                Ok(true)
            }
        }
    }

    /// Every child of the bead `id`, closed ones among them.
    fn children(&self, id: &str, rigs: &Value) -> Result<Vec<Value>, String> {
        let mut args = bd(rig_of(id, rigs)?.0);
        args.extend([
            "list", "--parent", id, "--all", "--brief", "--json", "-n", "0",
        ]);
        match self.json(&args)? {
            Value::Array(rows) => Ok(rows),
            _ => Err("gc bd list did not return beads".into()),
        }
    }
}

/// The sweep's listings as the queue reads them: deferred beads are beads of
/// their changes.
pub(super) fn queue_stores(beads: &Beads) -> Stores {
    let mut stores = Stores {
        city: beads.stores.city.clone(),
        rigs: beads.stores.rigs.clone(),
    };
    for (name, rows) in &beads.deferred {
        let scope = match name {
            Some(name) => stores
                .rigs
                .iter_mut()
                .find(|(rig, _)| rig == name)
                .map(|(_, rows)| rows),
            None => Some(&mut stores.city),
        };
        if let Some(scope) = scope {
            scope.extend(rows.iter().cloned());
        }
    }
    stores
}

/// Drop what was remembered and the listings now say otherwise, or nothing
/// names any longer: a row in the listing always wins.
fn forget(known: &mut Known, stores: &Stores) {
    let rows: Vec<&Value> = std::iter::once(&stores.city)
        .chain(stores.rigs.iter().map(|(_, rows)| rows))
        .flatten()
        .collect();
    let listed: HashSet<&str> = rows.iter().filter_map(|row| text(row, "id")).collect();
    // The beads that an entry or an edge of a listed bead names.
    let mut named: HashSet<String> = HashSet::new();
    for row in &rows {
        named.extend(
            wait::waits_for(row)
                .ok()
                .flatten()
                .into_iter()
                .flatten()
                .map(|entry| entry.bead),
        );
        named.extend(
            row["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|edge| edge["type"] == "blocks")
                .filter_map(|edge| text(edge, "depends_on_id").map(str::to_owned)),
        );
    }
    let kept = |id: &str| !listed.contains(id) && named.contains(id);
    // A build's root is not closed while it, or a helper of it, is listed.
    let roots: HashSet<&str> = listed
        .iter()
        .copied()
        .chain(
            rows.iter()
                .filter_map(|row| text(&row["metadata"], "weforge.publish.caller_root")),
        )
        .collect();
    let tasked: HashSet<&str> = rows
        .iter()
        .filter(|row| !queue::is_finding(row))
        .filter_map(|row| parent(row))
        .collect();
    // A task made and closed between two runs shows only as its part's change.
    let changed: HashMap<&str, Utc> = rows
        .iter()
        .filter_map(|row| {
            let updated = Utc::parse(text(row, "updated_at")?).ok()?;
            Some((text(row, "id")?, updated))
        })
        .collect();
    known.changes.retain(|id| listed.contains(id.as_str()));
    known.closed.retain(|id, _| kept(id));
    known.parents.retain(|id, _| kept(id));
    known.tasks.retain(|id| listed.contains(id.as_str()));
    known.builds.retain(|root, _| roots.contains(root.as_str()));
    known.asked.retain(|key, asked| match key.split_once(':') {
        Some(("bead", id)) => kept(id),
        Some(("epic", id)) => listed.contains(id),
        Some(("tasks", id)) => {
            let since = Utc::parse(&asked.at).ok();
            listed.contains(id)
                && !tasked.contains(id)
                && !changed.get(id).is_some_and(|at| Some(*at) > since)
        }
        Some(("build", root)) => roots.contains(root),
        _ => false,
    });
}
