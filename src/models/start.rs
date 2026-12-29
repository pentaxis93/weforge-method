//! Choose the model for a new hand or a print run from the table and live room.

use std::ffi::OsStr;
use std::path::Path;

use super::for_now::Moves;
use super::table::{Runs, Shift, Table};
use super::{hold, in_force, readings};
use crate::clock::Utc;
use crate::harness;
use crate::process::Env;

#[derive(Debug, Default, clap::Args)]
pub struct Change {
    /// Use this harness's account.
    #[arg(long)]
    pub on: Option<String>,
    /// Move one tier from the table.
    #[arg(long)]
    pub tier: Option<Shift>,
    /// Why the account or tier is moved.
    #[arg(long)]
    pub reason: Option<String>,
}

impl Change {
    pub fn reason(&self) -> Result<Option<&str>, String> {
        if let Some(on) = self.on.as_deref()
            && harness::named(on).is_none()
        {
            return Err(format!(
                "{on} is no account; choose one shown by gc weforge-method models"
            ));
        }
        match (
            self.on.is_some() || self.tier.is_some(),
            self.reason.as_deref().map(str::trim),
        ) {
            (false, None) => Ok(None),
            (false, Some(_)) => Err("--reason goes with --on or --tier".into()),
            (true, Some(reason)) if !reason.is_empty() && !reason.chars().any(char::is_control) => {
                Ok(Some(reason))
            }
            (true, _) => Err("--on and --tier need --reason on one line".into()),
        }
    }
}

pub struct Choice {
    pub run: Runs,
    pub reason: Option<String>,
}

pub fn choose(
    city: &Path,
    rig: &str,
    env: &Env,
    kind: &str,
    change: &Change,
    not_by: Option<&str>,
    with_person: bool,
) -> Result<(Choice, Table), String> {
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let table = Table::read(&city.join("models.toml"))?;
    let mut moves = Moves::read(in_force::path(city).parent().unwrap())?;
    moves.expire(now);
    let explicit = change.reason()?;
    let (active_on, active_tier) = if explicit.is_some() {
        (table.kind_account(kind)?, None)
    } else {
        (moves.account(&table, kind, rig)?, moves.shift(kind, rig))
    };
    let account = if with_person {
        let phone = harness::ALL
            .iter()
            .find(|h| h.phone_reachable)
            .unwrap()
            .name;
        if change.on.as_deref().is_some_and(|on| on != phone) {
            return Err(format!(
                "a hand with a person needs {phone} for Remote Control"
            ));
        }
        Some(phone)
    } else {
        change.on.as_deref().or(active_on)
    };
    let own = env
        .get(OsStr::new("GC_PROVIDER"))
        .and_then(|name| name.to_str());
    let own = own.and_then(|name| {
        harness::ALL
            .iter()
            .find(|h| name == h.name || h.hand_template.ends_with(&format!(".{name}")))
    });
    let preferred = account.or(own.map(|h| h.name));
    let tier = change.tier.or(active_tier);
    let runs = |name| table.kind(kind, name, Some(name), tier);
    if let Some(on) = change.on.as_deref() {
        if Some(on) == not_by {
            return Err(format!(
                "--on {on} conflicts with --not-by {on}; name another account"
            ));
        }
        runs(on)?;
    } else if let Some(on) = preferred
        && not_by.is_none()
    {
        runs(on)?;
    }
    let answers = readings::ask(env);
    let mut available = Vec::new();
    let mut refused = Vec::new();
    for (harness, answer) in answers {
        let name = harness.name;
        if Some(name) == not_by {
            continue;
        }
        let Ok(run) = runs(name) else { continue };
        match answer {
            Ok(account) => match hold::room(name, &account, run.model.as_deref(), now) {
                Some(room) if room > 0 => {
                    let reset = account
                        .windows
                        .iter()
                        .find(|window| window.name == "week" && !window.one_model)
                        .and_then(|window| window.until)
                        .filter(|until| *until > now);
                    available.push((run, room, std::cmp::Reverse(reset.unwrap_or(Utc(u64::MAX)))));
                }
                Some(_) => refused.push(format!("{name} has no room above its reserve")),
                None => refused.push(format!("{name} has no current figure")),
            },
            Err(failure) => refused.push(format!("{name} {failure}")),
        }
    }
    let selected = preferred
        .and_then(|on| available.iter().position(|(run, _, _)| run.harness == on))
        .or_else(|| {
            (preferred.is_none() || (not_by.is_some() && change.on.is_none()))
                .then(|| {
                    available
                        .iter()
                        .enumerate()
                        .max_by_key(|(_, (_, room, reset))| (*room, *reset))
                })
                .flatten()
                .map(|(index, _)| index)
        });
    if let Some(index) = selected {
        let (run, _, _) = available.swap_remove(index);
        let reason = explicit
            .or_else(|| moves.reason_for(kind, rig, &run.harness))
            .map(str::to_owned);
        return Ok((Choice { run, reason }, table));
    }
    let options = available
        .iter()
        .map(|(run, _, _)| run.harness.as_str())
        .collect::<Vec<_>>();
    let why = if refused.is_empty() {
        "no eligible account offers this tier".into()
    } else {
        refused.join(", ")
    };
    let next = if options.is_empty() || with_person {
        "check `gc weforge-method models` for readings and resets".to_owned()
    } else {
        format!("choose --on with --reason from {}", options.join(", "))
    };
    Err(format!("{kind}: {why}; {next}"))
}
