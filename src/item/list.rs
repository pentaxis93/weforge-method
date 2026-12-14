use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use super::bead::{CALL_BOUND, Item, Party, State};
use super::load::Load;
use super::open::{self, BeadReads, Deadline, Reader};
use super::{Env, ItemError, store::Store};
use crate::clock::Utc;

pub(super) const ONE_DAY: u64 = 86_400;

pub(super) fn read(store: &Store, env: &Env) -> Result<Vec<Item>, ItemError> {
    read_bounded(store, env, CALL_BOUND)
}

pub(super) fn read_bounded(
    store: &Store,
    env: &Env,
    bound: Duration,
) -> Result<Vec<Item>, ItemError> {
    let unread = |why: &str| ItemError::Failed(format!("liaison store could not be read: {why}"));
    if !store.exists() {
        return Err(unread(&ItemError::NoStore.to_string()));
    }
    let answer = store
        .bd(
            env,
            &[
                "list",
                "--json",
                "-n",
                "0",
                "--status",
                "open,in_progress,blocked",
            ],
            bound,
        )
        .map_err(|why| unread(&why))?;
    let rows = answer
        .as_array()
        .ok_or_else(|| unread("bd list returned no item array"))?;
    rows.iter()
        .filter(|row| row["status"].as_str() != Some(State::Closed.status()))
        .map(|row| Item::from_bead(row).map_err(|why| unread(&why.to_string())))
        .collect()
}

pub(super) fn render(items: &[Item], city: &Path, env: &Env, now: Utc) -> String {
    let ids: BTreeSet<_> = items
        .iter()
        .flat_map(|item| open::bead_ids(item).chain(waited_bead(item)))
        .collect();
    let (beads, _) = Reader::new(city, env, Instant::now() + CALL_BOUND).beads(ids);
    let deadlines = items
        .iter()
        .map(|item| (item.id.as_str(), open::deadline(item, &beads)))
        .collect();
    let ended_waits = items
        .iter()
        .filter(|item| {
            waited_bead(item).and_then(|id| bead_status(&beads, id)) == Some(State::Closed.status())
        })
        .map(|item| item.id.as_str())
        .collect();
    let mut lines: Vec<_> = order(items, &deadlines, &ended_waits, now)
        .into_iter()
        .map(|row| row.display(&beads))
        .collect();
    lines.push(Load::line(Store::at(city).root(), None));
    lines.join("\n")
}

fn waited_bead(item: &Item) -> Option<&str> {
    if item.state != State::Waiting || item.private {
        return None;
    }
    item.waiting_on.as_deref()?.strip_prefix("bead:")
}

fn bead_status<'a>(beads: &'a BeadReads, id: &str) -> Option<&'a str> {
    beads.get(id)?.as_ref().ok()?["status"].as_str()
}

struct Row<'a> {
    item: &'a Item,
    deadline: Deadline,
    state: State,
    wait_ended: bool,
    waiting_seconds: Option<i64>,
    last_in_hand: bool,
}

impl<'a> Row<'a> {
    fn order_key(&self, now: Utc) -> (u8, bool, Option<Utc>, u8, Utc, &'a str) {
        let group = match self.state {
            State::InHand => 0,
            State::Queued => 1,
            State::Waiting => 2,
            State::Closed => 3,
        };
        let urgent = match self.deadline {
            Deadline::At(at) if self.state == State::Queued && at <= now.plus(ONE_DAY) => Some(at),
            _ => None,
        };
        (
            group,
            urgent.is_none(),
            urgent,
            self.item.priority,
            self.item.created_at,
            &self.item.id,
        )
    }

    fn display(&self, beads: &BeadReads) -> String {
        let item = self.item;
        let state = match self.state {
            State::InHand => "in hand",
            State::Queued => "queued",
            State::Waiting => "waiting",
            State::Closed => "closed",
        };
        let last = if self.last_in_hand {
            " | last in hand"
        } else {
            ""
        };
        let party = item.party.label().trim_start_matches("to:");
        let mut line = format!(
            "item: {} | title: {} | party: {party} | priority: {} | deadline: {} | state: {state}{last}",
            item.id, item.title, item.priority, self.deadline
        );
        if self.wait_ended {
            line.push_str(" | its wait has ended");
        } else if self.state == State::Waiting {
            if !item.private
                && let Some(waiting_on) = &item.waiting_on
            {
                line.push_str(&format!(" | waiting on: {waiting_on}"));
            }
            if let Some(seconds) = self.waiting_seconds {
                line.push_str(&format!(" | waiting for: {seconds}s"));
            } else {
                line.push_str(" | waiting for: unread");
            }
            if let Some(id) = waited_bead(item)
                && bead_status(beads, id).is_none()
            {
                line.push_str(" | wait status: unread");
            }
        }
        for id in open::bead_ids(item) {
            if let Some(Err(why)) = beads.get(id) {
                line.push_str(&format!(" | not read: bead:{id}: {why}"));
            }
        }
        line
    }
}

fn order<'a>(
    items: &'a [Item],
    deadlines: &BTreeMap<&str, Deadline>,
    ended_waits: &BTreeSet<&str>,
    now: Utc,
) -> Vec<Row<'a>> {
    let last = items
        .iter()
        .filter(|item| item.party == Party::Operator && item.taken_at.is_some())
        .max_by_key(|item| (item.taken_at, item.id.as_str()))
        .map(|item| item.id.as_str());
    let mut rows: Vec<_> = items
        .iter()
        .map(|item| {
            let wait_ended = item.state == State::Waiting && ended_waits.contains(item.id.as_str());
            let state = if wait_ended {
                State::Queued
            } else {
                item.state
            };
            Row {
                item,
                deadline: deadlines
                    .get(item.id.as_str())
                    .copied()
                    .unwrap_or(Deadline::None),
                state,
                wait_ended,
                waiting_seconds: item.since.map(|since| now.since(since).max(0)),
                last_in_hand: last == Some(item.id.as_str()),
            }
        })
        .collect();
    rows.sort_by_key(|row| row.order_key(now));
    rows
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(id: &str, state: &str, priority: u8, created_at: u64) -> Item {
        Item::from_bead(&json!({
            "id": id,
            "title": id,
            "labels": ["to:operator"],
            "priority": priority,
            "status": state,
            "created_at": Utc(created_at).to_string(),
        }))
        .unwrap()
    }

    #[test]
    fn puts_the_next_day_first_by_deadline_then_the_rest_by_priority_and_age() {
        let now = Utc(100_000);
        let items = [
            item("later", "open", 0, 3),
            item("younger", "open", 1, 2),
            item("boundary", "open", 4, 4),
            item("overdue", "open", 4, 5),
            item("older", "open", 1, 1),
            item("tomorrow", "open", 4, 6),
            item("in-hand", "in_progress", 4, 7),
        ];
        let deadlines = BTreeMap::from([
            ("later", Deadline::At(now.plus(86_401))),
            ("boundary", Deadline::At(now.plus(86_400))),
            ("tomorrow", Deadline::At(now.plus(30))),
            ("overdue", Deadline::At(Utc(99_999))),
        ]);

        let rows = order(&items, &deadlines, &BTreeSet::new(), now);
        let ids = rows
            .iter()
            .map(|row| row.item.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            [
                "in-hand", "overdue", "tomorrow", "boundary", "later", "older", "younger"
            ]
        );
    }

    #[test]
    fn keeps_an_active_wait_apart_and_orders_an_ended_wait_with_the_queue() {
        let now = Utc(500);
        let mut items = [
            item("active", "blocked", 0, 1),
            item("ended", "blocked", 1, 2),
            item("queued", "open", 2, 1),
        ];
        items[0].since = Some(Utc(400));
        let ended_waits = BTreeSet::from(["ended"]);

        let rows = order(&items, &BTreeMap::new(), &ended_waits, now);
        let ids = rows
            .iter()
            .map(|row| row.item.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["ended", "queued", "active"]);
        assert_eq!(rows[0].state, State::Queued);
        assert!(rows[0].wait_ended);
        assert_eq!(rows[2].state, State::Waiting);
        assert_eq!(rows[2].waiting_seconds, Some(100));
    }

    #[test]
    fn marks_the_newest_operator_take_up_even_after_it_returns_to_the_queue() {
        let mut items = [
            item("older", "open", 0, 1),
            item("last", "open", 1, 2),
            item("liaison", "in_progress", 0, 3),
        ];
        items[0].taken_at = Some(Utc(10));
        items[1].taken_at = Some(Utc(20));
        items[2].taken_at = Some(Utc(30));
        items[2].party = Party::Liaison;

        let rows = order(&items, &BTreeMap::new(), &BTreeSet::new(), Utc(40));
        let marked = rows
            .iter()
            .filter(|row| row.last_in_hand)
            .map(|row| row.item.id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(marked, ["last"]);
    }
}
