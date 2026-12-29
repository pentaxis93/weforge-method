//! Subscription holds stay with the account and the window that caused them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::readings::Answers;
use super::table::Runs;
use crate::clock::Utc;
use crate::harness::{Account, ModelScope};

const RESERVE: u32 = 5;
const LAST_TWELVE_HOURS: u64 = 12 * 3600;

pub(super) type Holds = BTreeMap<String, Vec<Limit>>;

#[derive(Deserialize, Serialize)]
pub(super) struct Limit {
    name: String,
    model: Option<ModelScope>,
    until: Option<Utc>,
}

impl Limit {
    fn applies(&self, run: &Runs) -> bool {
        self.model.as_ref().is_none_or(|scope| {
            run.model
                .as_deref()
                .is_some_and(|model| scope.matches(model))
        })
    }
}

/// A failed read can retain a hold only until the renewal we already know.
pub(super) fn update(holds: &mut Holds, answers: &Answers, now: Utc) {
    for (harness, answer) in answers {
        if let Ok(account) = answer {
            holds.insert(harness.name.into(), limits(harness.name, account, now));
        }
    }
    holds.retain(|_, limits| {
        limits.retain(|limit| limit.until.is_none_or(|until| until > now));
        !limits.is_empty()
    });
}

fn reserve_ends(account: &Account, now: Utc) -> Option<Utc> {
    account
        .windows
        .iter()
        .find(|window| window.name == "week" && !window.one_model)
        .and_then(|window| window.until)
        .filter(|until| *until > now)
        .map(|until| Utc(until.0.saturating_sub(LAST_TWELVE_HOURS)))
}

fn floor(harness: &str, reserve_ends: Option<Utc>, now: Utc) -> u32 {
    if crate::harness::named(harness).is_some_and(|harness| harness.phone_reachable)
        && reserve_ends.is_none_or(|until| until > now)
    {
        RESERVE
    } else {
        0
    }
}

/// The least live allowance left above the reserve. With no model, this
/// counts only windows that limit every run on the account.
pub fn room(harness: &str, account: &Account, model: Option<&str>, now: Utc) -> Option<u32> {
    if account.ended {
        return Some(0);
    }
    let floor = floor(harness, reserve_ends(account, now), now);
    account
        .windows
        .iter()
        .filter(|window| {
            window.until.is_none_or(|until| until > now)
                && (!window.one_model
                    || window
                        .model
                        .as_ref()
                        .is_some_and(|scope| model.is_some_and(|model| scope.matches(model))))
        })
        .filter_map(|window| window.left)
        .map(|left| left.saturating_sub(floor))
        .min()
}

fn limits(harness: &str, account: &Account, now: Utc) -> Vec<Limit> {
    let release_reserve = reserve_ends(account, now);
    let floor = floor(harness, release_reserve, now);
    let mut limits: Vec<_> = account
        .windows
        .iter()
        .filter_map(|window| {
            let left = window.left?;
            if window.until.is_some_and(|until| until <= now) || left > floor {
                return None;
            }
            let model = if window.one_model {
                Some(window.model.clone()?)
            } else {
                None
            };
            let until = if left > 0 {
                window.until.into_iter().chain(release_reserve).min()
            } else {
                window.until
            };
            Some(Limit {
                name: window.name.clone(),
                model,
                until,
            })
        })
        .collect();
    if account.ended && !limits.iter().any(|limit| limit.model.is_none()) {
        // Codex can say that ordinary use ended while its figures still show room.
        let until = account
            .windows
            .iter()
            .filter(|window| !window.one_model)
            .filter_map(|window| window.until)
            .filter(|until| *until > now)
            .min();
        limits.push(Limit {
            name: "ordinary use ended".into(),
            model: None,
            until,
        });
    }
    limits
}

pub(super) fn blocked<'a>(holds: &'a Holds, run: &Runs) -> Option<&'a str> {
    holds
        .get(&run.harness)?
        .iter()
        .find(|limit| limit.applies(run))
        .map(|limit| limit.name.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harness::Window;

    fn blocked_by(account: &Account, run: &Runs, now: Utc) -> Option<String> {
        limits(&run.harness, account, now)
            .into_iter()
            .find(|limit| limit.applies(run))
            .map(|limit| limit.name)
    }

    #[test]
    fn only_a_matching_model_is_held_by_a_scoped_window() {
        let now = Utc(100);
        let account = Account {
            windows: vec![Window {
                name: "week, Fable".into(),
                left: Some(0),
                one_model: true,
                model: Some(ModelScope::Display("claude-fable".into())),
                ..Window::default()
            }],
            paid: None,
            ended: false,
        };
        let mut run = Runs {
            provider: "claude".into(),
            harness: "claude".into(),
            model: Some("claude-fable-5".into()),
            effort: None,
        };
        assert_eq!(
            blocked_by(&account, &run, now).as_deref(),
            Some("week, Fable")
        );
        run.model = Some("claude-opus-5".into());
        assert_eq!(blocked_by(&account, &run, now), None);
    }

    #[test]
    fn the_claude_reserve_releases_at_twelve_hours_but_an_empty_window_holds() {
        let now = Utc(100);
        let until = now.plus(LAST_TWELVE_HOURS + 1);
        let mut account = Account {
            windows: vec![
                Window {
                    name: "week".into(),
                    left: Some(30),
                    until: Some(until),
                    ..Window::default()
                },
                Window {
                    name: "5 hours".into(),
                    left: Some(5),
                    until: Some(now.plus(1800)),
                    ..Window::default()
                },
            ],
            paid: None,
            ended: false,
        };
        let run = Runs {
            provider: "claude".into(),
            harness: "claude".into(),
            model: None,
            effort: None,
        };
        assert_eq!(blocked_by(&account, &run, now).as_deref(), Some("5 hours"));
        assert_eq!(blocked_by(&account, &run, now.plus(1)), None);
        account.windows[1].left = Some(0);
        assert_eq!(
            blocked_by(&account, &run, now.plus(1)).as_deref(),
            Some("5 hours")
        );
    }
}
