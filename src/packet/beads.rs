//! The standing decisions and the beads context of a cut: the standing
//! decisions with every comment, the beads of the change's slug, and the open
//! epics of each target repository that is a rig. A store that cannot be read
//! fails the cut (exit `1`). The text is rendered with the beads' titles,
//! statuses and words; no bead's own id field is ever rendered. The caller
//! redacts the store IDs that remain in the words.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::{Env, PacketError};
use crate::rigs::bd_json;

/// How long one read of a store may take.
const BOUND: Duration = Duration::from_secs(20);

const DECISIONS: [&str; 8] = [
    "list",
    "--label",
    "standing-decision",
    "--json",
    "-n",
    "0",
    "--status",
    "open",
];
const EPICS: [&str; 8] = [
    "list", "--type", "epic", "--status", "open", "--json", "-n", "0",
];

/// The rendered context: the standing decisions, then (with a `slug`) its
/// beads, then the open epics of every rig among `targets` (repository
/// directories), found in `listing`, the city's rigs.
pub fn render(
    env: &Env,
    city: &Path,
    listing: &Value,
    slug: Option<&str>,
    targets: &[&Path],
) -> Result<String, PacketError> {
    let mut text = String::from("## Standing decisions\n\n");
    let decisions = rows(
        bd_json(city, env, &DECISIONS, BOUND),
        "the standing decisions",
    )?;
    if decisions.is_empty() {
        text.push_str("No standing decision is open.\n\n");
    }
    for decision in &decisions {
        text.push_str(&format!("**{}**\n\n", word(decision, "title")));
        let id = decision["id"].as_str().ok_or_else(|| {
            PacketError::Failed(
                "a standing decision has no id, so its comments cannot be read".into(),
            )
        })?;
        let mut comments = rows(
            bd_json(city, env, &["comments", id, "--json"], BOUND),
            "a standing decision's comments",
        )?;
        comments.sort_by(|a, b| word(a, "created_at").cmp(word(b, "created_at")));
        for comment in &comments {
            let author = match word(comment, "author") {
                "" => "unknown",
                author => author,
            };
            text.push_str(&format!(
                "### {} by {author}\n\n{}\n\n",
                word(comment, "created_at"),
                word(comment, "text").trim_end()
            ));
        }
    }

    if let Some(slug) = slug {
        if slug.starts_with('-') {
            return Err(PacketError::Usage("--slug cannot begin with a dash".into()));
        }
        text.push_str("## Beads of the feature\n\n");
        let beads = rows(
            bd_json(
                city,
                env,
                &["list", "--label", slug, "--json", "-n", "0", "--all"],
                BOUND,
            ),
            "the slug's beads",
        )?;
        if beads.is_empty() {
            text.push_str("No bead carries the slug.\n\n");
        }
        for bead in &beads {
            text.push_str(&format!(
                "**{}** ({})\n\n",
                word(bead, "title"),
                word(bead, "status")
            ));
            let description = word(bead, "description").trim();
            if !description.is_empty() {
                text.push_str(&format!("{description}\n\n"));
            }
        }
    }

    let rigs = listing["rigs"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    for rig in rigs {
        let Some(path) = rig["path"].as_str() else {
            continue;
        };
        if !targets.iter().any(|target| same(target, Path::new(path))) {
            continue;
        }
        text.push_str(&format!("## Open epics of {}\n\n", word(rig, "name")));
        let epics = rows(
            bd_json(Path::new(path), env, &EPICS, BOUND),
            "a rig's open epics",
        )?;
        if epics.is_empty() {
            text.push_str("No epic is open.\n\n");
        }
        for epic in &epics {
            text.push_str(&format!(
                "- {} ({})\n",
                word(epic, "title"),
                word(epic, "status")
            ));
        }
        if !epics.is_empty() {
            text.push('\n');
        }
    }
    Ok(text)
}

/// The list a read of a store answered, or the cut's failure.
fn rows(answer: Result<Value, String>, what: &str) -> Result<Vec<Value>, PacketError> {
    match answer {
        Ok(Value::Array(rows)) => Ok(rows),
        Ok(_) => Err(PacketError::Failed(format!(
            "{what} did not come back as a list"
        ))),
        Err(error) => Err(PacketError::Failed(format!(
            "{what} cannot be read: {error}"
        ))),
    }
}

/// A string field, empty where it is absent.
fn word<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or("")
}

/// Whether two directories are the same one.
fn same(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_missing_field_is_empty_and_a_non_list_is_a_failure() {
        assert_eq!(word(&json!({"a": 1}), "a"), "");
        assert_eq!(word(&json!({}), "a"), "");
        let error = rows(Ok(json!({})), "x").unwrap_err();
        assert_eq!(error.exit_code(), 1);
        let error = rows(Err("bd list exited 1".into()), "x").unwrap_err();
        assert_eq!(error.exit_code(), 1);
        assert_eq!(rows(Ok(json!([1])), "x").unwrap().len(), 1);
    }

    #[test]
    fn a_path_is_the_same_by_its_canonical_form() {
        let dir = std::env::temp_dir();
        assert!(same(&dir, &dir.join(".")));
        assert!(!same(&dir, &dir.join("a-directory-that-is-not-there")));
    }
}
