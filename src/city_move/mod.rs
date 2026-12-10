//! Planning and reversible filesystem operations for a city's move.

pub mod apply;
pub mod harness;
pub mod journal;
pub mod notebook;
pub mod observe;
pub mod plan;
pub mod run;

use std::path::Path;

use observe::{Inspection, collect_facts};
use plan::build_plan;

/// The command's read-only boundary, with observed locations supplied by the
/// caller so fixtures never inspect a person's processes or harness state.
pub fn check(
    city: &Path,
    name: &str,
    commit: Option<&str>,
    locations: &Inspection,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> u8 {
    let facts = collect_facts(city, name, commit, locations);
    let plan = build_plan(&facts, name, commit);
    for step in &plan.steps {
        if writeln!(stdout, "{step}").is_err() {
            return 2;
        }
    }
    for reason in &plan.refusals {
        if writeln!(stderr, "{reason}").is_err() {
            return 2;
        }
    }
    if plan.refusals.is_empty() { 0 } else { 2 }
}
