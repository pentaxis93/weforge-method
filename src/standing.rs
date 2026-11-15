//! liaison-agent: the rule of a standing session, written once.
//!
//! A standing session is one the operator's city keeps running beside its work:
//! the Mayor and the liaison. A program reads whether one runs from the rows of
//! a `gc session list --json` it has already read. A read that failed, timed
//! out or answered what the program cannot read gives it no rows, which is the
//! same as no session. Nothing else says whether a liaison runs: no setting,
//! no file.

use serde_json::Value;

/// The names of the standing sessions.
pub const NAMES: [&str; 2] = ["mayor", "liaison"];

/// The row of the running session called `name`: its `alias` is the name, or
/// its `template`'s last dot-separated element is, with `closed` not true and
/// `state` `active` or `awake`. The first such row answers.
pub fn running<'a>(sessions: &'a [Value], name: &str) -> Option<&'a Value> {
    sessions.iter().find(|row| {
        let text = |field: &str| row.get(field).and_then(Value::as_str);
        let named = text("alias") == Some(name)
            || text("template").and_then(|template| template.rsplit('.').next()) == Some(name);
        named && row["closed"] != true && matches!(text("state"), Some("active" | "awake"))
    })
}
