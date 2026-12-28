//! What guards the city and no bead shows: a check that is down, a disk that
//! fills, an order that keeps failing, a public output that is overdue, a
//! supervisor that died, a slow controller and mail no session will take.

use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::time::{Duration, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::{LIAISON, MAYOR, Miss, Out, Reads, State, need};
use crate::benchmark::trace;
use crate::capacity::queue::Rows;
use crate::channel::carrier;
use crate::city::City;
use crate::clock::Utc;
use crate::events::Event;
use crate::wake::{as_listed, letters, mailboxes, successors, waits};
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
/// Mail and waits are lost once they have stood this long, as for `lost`.
const LOST: u64 = 15 * 60;
const SYSTEMD_BOUND: Duration = Duration::from_secs(10);

/// Each check that is down but the alarm's own and the proposals', to the
/// liaison where the settings say it guards something public.
pub(super) fn checks(city: &City<'_>, _: &Reads, _: &mut State, out: &mut Out) -> Result<(), Miss> {
    let settings = crate::settings::load_or_report(city.city);
    let from_file = settings.wake.checks_key;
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

pub(super) fn disks(city: &City<'_>, _: &Reads, _: &mut State, out: &mut Out) -> Result<(), Miss> {
    let mut fault = None;
    for disk in crate::settings::load_or_report(city.city).watch.disks {
        match workspace::fill(&disk) {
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
    if settling || event.subject == "watch" || !event.kind.starts_with("order.") {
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

pub(super) fn orders(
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

/// Each public output whose mark is older than the settings allow, or was never
/// made in that time since the setting was first read.
pub(super) fn outputs(
    city: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let now = reads.now.0;
    for (order, public) in crate::settings::load_or_report(city.city).watch.published {
        let made = match fs::metadata(&public.mark).and_then(|mark| mark.modified()) {
            Ok(at) => at
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                out.since(&format!("public:unmade:{order}"))
            }
            Err(error) => return Err(format!("{}: {error}", public.mark.display()).into()),
        };
        if now.saturating_sub(made) > public.within.secs {
            let line = format!("The public output of the order {order} is overdue.");
            out.tell(format!("public:{order}"), LIAISON, line);
        }
    }
    Ok(())
}

/// A supervisor that systemd restarted by itself, which a planned restart does
/// not count as.
pub(super) fn supervisor(
    city: &City<'_>,
    _: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let Some(unit) = city.env.get(OsStr::new("GC_SUPERVISOR_SYSTEMD_UNIT")) else {
        return Ok(());
    };
    let unit = unit.to_string_lossy();
    let args = ["--user", "show", &unit, "-p", "NRestarts", "--value"].map(Into::into);
    let count: u64 = city
        .call("systemctl", &args, None, SYSTEMD_BOUND)?
        .trim()
        .parse()
        .map_err(|_| "systemctl did not give the supervisor's restarts".to_owned())?;
    if state.restarts.is_some_and(|before| count > before) {
        let line = "The supervisor died, and systemd restarted it.";
        out.tell(format!("supervisor:{count}"), MAYOR, line.into());
    }
    state.restarts = Some(count);
    Ok(())
}

pub(super) fn controller(
    city: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let mut ticks = trace::cycles(&city.city.join(".gc").join(trace::ROOT), reads.now)?;
    ticks.sort_by(f64::total_cmp);
    if trace::nearest_rank(&ticks, 0.95).is_some_and(|p95| p95 > SLOW_TICK) {
        let line = "The controller is slow: its tick's p95 over the last hour is above 90 seconds.";
        out.tell("controller:slow".into(), MAYOR, line.into());
    }
    Ok(())
}

/// Mail at an address no open session answers, told once while any stands. The
/// standing list gets it here, with the waits that name nothing.
pub(super) fn mail(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let (mail, records) = (need(&reads.mail)?, need(&reads.records)?);
    let (beads, rigs) = (need(&reads.beads)?, need(&reads.rigs)?);
    let found = letters(mail, &mailboxes(records), reads.now, LOST);
    let rows = Rows::new(beads.rows(), false, reads.now);
    let waiting = waits(beads, reads.now, LOST, &rows);
    let successors = successors(city, &found.items, records, rigs);
    state.lost = as_listed(&found.items, &successors, &waiting.items);
    if !found.items.is_empty() {
        let line = "Mail stands at an address no open session answers.";
        let told = out.tell("mail:stands".into(), MAYOR, line.into());
        for letter in &found.items {
            told.bead(letter.id);
        }
    }
    found.whole().and(waiting.whole())?;
    Ok(())
}
