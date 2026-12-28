//! What guards the city and no bead shows: a check that is down, a disk that
//! fills, an order that keeps failing, a public output that is overdue, a slow
//! controller and mail no session will take.

use std::fs;
use std::io::ErrorKind;
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use super::{LIAISON, MAYOR, Miss, Out, Reads, State, need};
use crate::benchmark::trace;
use crate::channel::carrier;
use crate::city::City;
use crate::clock::Utc;
use crate::events::Event;
use crate::wake::{letters, mailboxes};
use crate::workspace;

/// The checks the alarm and the proposals' clock look after themselves.
const OTHERS_CHECKS: [&str; 2] = ["city-alarm", "mayor-escalation"];
/// A disk is told of from this share, in percent, until it is under the lower.
const FULL: u64 = 70;
const ROOMY: u64 = 65;
/// Runs in a row that failed or declared a part or a skip.
const KEEPS_FAILING: u32 = 3;
/// Runs that end this soon after a controller starts are not counted.
const SETTLING: u64 = 10 * 60;
/// The watchdog's guard on the tick's p95, in seconds, which stays as it was.
const SLOW_TICK: f64 = 90.0;
/// Mail is lost once it has stood this long, as for `lost`.
const LOST: u64 = 15 * 60;

/// Each check that is down but the alarm's own and the proposals', to the
/// liaison where the settings say it guards something public.
pub(super) fn a_check_is_down(
    city: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let settings = need(&reads.settings)?;
    let from_file = &settings.wake.checks_key;
    let Some(key) =
        crate::settings::integration(city.env, "WEFORGE_WAKE_CHECKS_KEY", from_file.as_ref())
    else {
        return Ok(());
    };
    for check in carrier::read_checks(&key, city.env, city.deadline)? {
        if check.status != "down" || OTHERS_CHECKS.contains(&check.name.as_str()) {
            continue;
        }
        let to = match settings.watch.public_checks.contains(&check.name) {
            true => LIAISON,
            false => MAYOR,
        };
        let line = format!("Healthchecks says a check is down: {}.", check.name);
        out.tell(format!("check:{}", check.name), to, line);
    }
    Ok(())
}

pub(super) fn a_disk_fills(
    _: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let mut fault = None;
    for disk in &need(&reads.settings)?.watch.disks {
        match workspace::fill(disk) {
            Ok(fill) => {
                let (disk, percent) = (disk.display(), fill.percent());
                let key = format!("disk:{disk}");
                if percent >= FULL {
                    let line = format!("The disk of {disk} is {percent}% full.");
                    out.tell(key, MAYOR, line).held();
                } else if percent >= ROOMY {
                    out.keep(&key);
                }
            }
            Err(reason) => fault = Some(reason),
        }
    }
    Ok(fault.map_or(Ok(()), Err)?)
}

/// An order's runs that failed or did a part, in a row.
#[derive(Default, Serialize, Deserialize)]
pub(super) struct Streak {
    runs: u32,
    /// The runs before the last completion, which a declaration beside it goes
    /// on from.
    prior: u32,
}

/// Count an order's outcome. A completion and the part or skip declared beside
/// it are one run, judged by the declaration.
pub(super) fn order_ran(state: &mut State, event: &Event) {
    let settling = Utc::parse(&event.ts)
        .is_ok_and(|at| state.started > 0 && at.0.saturating_sub(state.started) < SETTLING);
    if settling || event.subject == "watch" {
        return;
    }
    let streak = state.orders.entry(event.subject.clone()).or_default();
    match event.kind.as_str() {
        "order.completed" => (streak.prior, streak.runs) = (streak.runs, 0),
        "order.failed" => {
            streak.runs += 1;
            streak.prior = streak.runs;
        }
        _ => streak.runs = streak.prior + 1,
    }
}

pub(super) fn an_order_keeps_failing(
    _: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    need(&reads.log)?;
    for (order, streak) in &state.orders {
        if streak.runs >= KEEPS_FAILING {
            let line = format!("The order {order} has failed or done only a part 3 runs in a row.");
            out.tell(format!("order:{order}"), MAYOR, line);
        }
    }
    Ok(())
}

/// What the bridge publishes is overdue where its mark is older than the
/// settings allow, or was never made in that time since the setting was first
/// read.
pub(super) fn a_public_output_is_overdue(
    _: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let Some(public) = &need(&reads.settings)?.watch.published else {
        return Ok(());
    };
    let made = match fs::metadata(&public.mark).and_then(|mark| mark.modified()) {
        Ok(at) => at
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs()),
        Err(error) if error.kind() == ErrorKind::NotFound => out.since("public:unmade"),
        Err(error) => return Err(format!("{}: {error}", public.mark.display()).into()),
    };
    if reads.now.0.saturating_sub(made) > public.within.secs {
        let line = "What the bridge publishes is overdue.";
        out.tell("public:bridge".into(), LIAISON, line.into());
    }
    Ok(())
}

pub(super) fn the_controller_is_slow(
    city: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let mut ticks = trace::cycles(&city.city.join(".gc").join(trace::ROOT), reads.now)?;
    ticks.sort_by(f64::total_cmp);
    // An hour with no tick on record shows no recovery.
    if ticks.is_empty() {
        out.keep("controller:slow");
    }
    if trace::nearest_rank(&ticks, 0.95).is_some_and(|p95| p95 > SLOW_TICK) {
        let line = "The controller is slow: its tick's p95 over the last hour is above 90 seconds.";
        out.tell("controller:slow".into(), MAYOR, line.into());
    }
    Ok(())
}

/// A letter no session will take, as the standing list gives it.
#[derive(Serialize, Deserialize)]
pub(super) struct Unanswered {
    pub(super) id: String,
    pub(super) to: String,
    pub(super) from: Option<String>,
    pub(super) age_seconds: u64,
}

/// Mail at an address no open session answers, each letter told once.
pub(super) fn mail_no_session_will_take(
    _: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let (mail, records) = (need(&reads.mail)?, need(&reads.records)?);
    let found = letters(mail, &mailboxes(records), reads.now, LOST);
    state.lost.clear();
    for letter in &found.items {
        state.lost.push(Unanswered {
            id: letter.id.to_owned(),
            to: letter.to.to_owned(),
            from: letter.from.map(str::to_owned),
            age_seconds: letter.age,
        });
        let line = "Mail stands at an address no open session answers.";
        out.tell(format!("mail:{}", letter.id), MAYOR, line.into())
            .bead(letter.id);
    }
    Ok(found.whole()?)
}
