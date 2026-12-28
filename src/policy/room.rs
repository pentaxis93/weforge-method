//! Where work has room: the provider with the most left to take a kind of work,
//! of another family than its authors', and Codex's own word on whether a run
//! would be paid.

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::path::Path;

use crate::capacity::Env;
use crate::capacity::burn::{self, Room, account};
use crate::capacity::readers;
use crate::capacity::readings;
use crate::capacity::table::Table;
use crate::clock::Utc;

use super::resolve;

/// Refuse a Codex run that would be paid from the account's credits. Where
/// Codex gives no answer the run goes on.
pub fn codex_allows(env: &Env) -> Result<(), String> {
    let Some(used_up) = readers::codex_used_up(env) else {
        return Ok(());
    };
    let until = used_up
        .until
        .map_or("its reset".to_owned(), Utc::weekday_time);
    Err(format!(
        "codex is used up until {until}, and a run would be paid from credits; \
         gc weforge-method policy room <kind> --author <family> names who has room"
    ))
}

/// `<provider> <model>: <points>% left until <reset>`, or why no provider can
/// take the work. A provider whose reading is missing or too old is named on
/// standard error, and the answer comes from the rest.
pub fn room(
    table: &Table,
    city: &Path,
    env: &Env,
    kind: &str,
    authors: &[String],
) -> Result<String, String> {
    let (tier, _, _) = resolve::tier_of(table, kind)?;
    let families: BTreeSet<&str> = table
        .providers
        .keys()
        .filter(|name| table.has_models(name))
        .map(|name| account(name))
        .collect();
    if let Some(unknown) = authors
        .iter()
        .find(|author| !families.contains(account(author)))
    {
        return Err(format!(
            "{unknown} is not a family of this city; they are {}",
            families.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let readings = readings::load(&table.dir(city)).unwrap_or_default();
    let rows = burn::rows(table, &readings, now);
    let mut open = Vec::new();
    let mut resets = Vec::new();
    for provider in table.providers.keys() {
        let Some(model) = resolve::model_at(table, tier, provider) else {
            continue;
        };
        if authors
            .iter()
            .any(|author| account(author) == account(provider))
        {
            continue;
        }
        match burn::room(&rows, provider, now) {
            Room::Left(points, until) => open.push((Reverse(points), provider, model, until)),
            Room::UsedUp(until) => resets.push(until),
            Room::Unread => eprintln!("policy: {provider}'s reading is missing or too old"),
        }
    }
    open.sort_by_key(|(points, provider, _, _)| (*points, *provider));
    for (Reverse(points), provider, model, until) in open {
        // The record may be an hour behind, and a Codex run past its allowance
        // is refused.
        if provider == "codex"
            && let Some(used_up) = readers::codex_used_up(env)
        {
            resets.extend(used_up.until.or(until));
            continue;
        }
        let until = until.map_or(String::new(), |at| format!(" until {}", at.weekday_time()));
        return Ok(format!("{provider} {}: {points}% left{until}", model.id));
    }
    Err(match resets.into_iter().min() {
        Some(reset) => format!(
            "no provider has room for {kind}; the next reset is {}",
            reset.weekday_time()
        ),
        None => format!("no provider is known to have room for {kind}"),
    })
}
