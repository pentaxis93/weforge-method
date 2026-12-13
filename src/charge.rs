//! A hand's charge's record: the comment on its bead that says what it is
//! charged with and whether it works alone.

use serde_json::Value;

use crate::clock::Utc;
use crate::close::HAND_PREFIX;

/// Who drives a hand's session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Works {
    Alone,
    #[serde(rename = "with a person")]
    WithPerson,
}

/// A charge's record, as far as the sweep reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Charge {
    pub works: Works,
    pub at: Utc,
}

/// What the first line of a record opens with, before the alias.
pub const OPENING: &str = "Charge for ";

/// The record for `alias` among a bead's comments, by the form the fragment
/// `weforge-method-charge-record` states.
///
/// The newest comment whose first line is `Charge for <alias>` governs, by its
/// `created_at`, and a later one in the list where two share a time. A newer
/// record that cannot be read is no record: an older one never takes its
/// place, as the fragment says a hand that cannot read its charge does not
/// guess. A comment with no readable time cannot be placed among the others
/// and is passed by. `at` is the governing comment's time.
pub fn record(comments: &[Value], alias: &str) -> Option<Charge> {
    let first = format!("{OPENING}{alias}");
    comments
        .iter()
        .filter(|comment| {
            comment["text"]
                .as_str()
                .and_then(|text| text.lines().next())
                .is_some_and(|line| line.trim_end() == first)
        })
        .filter_map(|comment| {
            let at = Utc::parse(comment["created_at"].as_str()?).ok()?;
            Some((at, comment["text"].as_str()?))
        })
        .max_by_key(|(at, _)| *at)
        .and_then(|(at, text)| {
            Some(Charge {
                works: works(text)?,
                at,
            })
        })
}

/// The aliases the records among a bead's comments are for, each once, in the
/// order the comments first name them.
pub fn aliases(comments: &[Value]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for comment in comments {
        let alias = comment["text"]
            .as_str()
            .and_then(|text| text.lines().next())
            .and_then(|line| line.trim_end().strip_prefix(OPENING));
        if let Some(alias) = alias.filter(|alias| !alias.is_empty())
            && !found.iter().any(|held| held == alias)
        {
            found.push(alias.to_owned());
        }
    }
    found
}

/// The form's second and third lines.
fn works(text: &str) -> Option<Works> {
    let mut lines = text.lines().skip(1).map(str::trim_end);
    let works = match lines.next()?.strip_prefix("Works: ")? {
        "alone" => Works::Alone,
        "with a person" => Works::WithPerson,
        _ => return None,
    };
    let place = lines.next()?.strip_prefix("Charge: ")?;
    let known = place == "below"
        || place == "with the person"
        || place
            .strip_prefix("at ")
            .is_some_and(|path| !path.trim().is_empty());
    known.then_some(works)
}

/// Whether `alias` is a hand's: `weforge-method.<slug>`, or the same under a
/// rig's prefix, `<rig>/weforge-method.<slug>`, with a `<slug>` that is not
/// the liaison's. What else a bead may be assigned to, a pool worker's session
/// or the Mayor, is no hand.
pub fn is_hand_alias(alias: &str) -> bool {
    let name = match alias.split_once('/') {
        Some((rig, name)) if !rig.is_empty() && !name.contains('/') => name,
        Some(_) => return false,
        None => alias,
    };
    name.strip_prefix(HAND_PREFIX)
        .is_some_and(|slug| !slug.is_empty() && slug != "liaison")
}
