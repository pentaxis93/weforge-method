//! Read-only publish gate. It passes in two cases and no other: the proposal
//! the workflow root records is merged, as the forge says, whatever head it
//! merged at and whatever its checks did; or the build ended at its proposal,
//! which waits for its owner. The module also says whether a commit is proven
//! merged.
//!
//! The dispatcher supplies the iteration (`GC_BEAD_ID`), not the root. The forge
//! is `WEFORGE_FORGE_CMD`, one executable path and never a shell command string,
//! or else `weforge-forge` found on `PATH`; `gc` is found on `PATH` too.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use serde_json::{Map, Value};

use crate::{process, settings};

const DEFAULT_FORGE: &str = "weforge-forge";

type Env = HashMap<OsString, OsString>;

fn read_json(env: &Env, program: &OsStr, args: &[&str]) -> Result<Value, String> {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let name = program.to_string_lossy();
    // Any nonzero status is a failure of the gate, whatever it was.
    let output = process::run(program, &args, Path::new("."), env, &[]).map_err(|error| {
        if error.status == -1 {
            error.output.clone()
        } else {
            format!(
                "{name} exited {}: {}",
                error.status,
                tail(&error.output, 400)
            )
        }
    })?;
    serde_json::from_str(&output.stdout).map_err(|error| error.to_string())
}

/// The last `count` characters of `text`.
fn tail(text: &str, count: usize) -> &str {
    let skip = text.chars().count().saturating_sub(count);
    match text.char_indices().nth(skip) {
        Some((index, _)) => &text[index..],
        None => text,
    }
}

/// The metadata of a bead shown as a list or an object.
fn metadata(bead: Value) -> Result<Map<String, Value>, String> {
    let bead = match bead {
        Value::Array(mut items) if !items.is_empty() => items.swap_remove(0),
        Value::Array(_) => Value::Object(Map::new()),
        other => other,
    };
    match bead {
        Value::Object(mut object) => match object.remove("metadata") {
            Some(Value::Object(metadata)) => Ok(metadata),
            _ => Err("bead metadata is missing or malformed".into()),
        },
        _ => Err("bead metadata is missing or malformed".into()),
    }
}

fn nonempty<'a>(root: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    root.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
}

/// What the forge says a merged proposal merged as: the commit that landed on
/// the default branch and the head the proposal had when it merged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    pub commit: String,
    pub head: String,
}

/// The merge `state` (the forge's answer) reads, when its `status` is `merged`
/// and its `merged_commit` is a full commit. It asks nothing else: not the head
/// the proposal merged at, not its checks. Where the answer names no head,
/// `head` is empty, which holds nothing.
pub fn merged(state: &Value) -> Option<Merged> {
    let state = state.as_object()?;
    if state.get("status").and_then(Value::as_str) != Some("merged") {
        return None;
    }
    let commit = state
        .get("merged_commit")
        .and_then(Value::as_str)
        .filter(|commit| crate::wait::is_commit(commit))?;
    let head = state
        .get("head")
        .and_then(Value::as_str)
        .unwrap_or_default();
    Some(Merged {
        commit: commit.to_string(),
        head: head.to_string(),
    })
}

/// Whether `holder` is `commit` or descends from it in `repo`. A commit the
/// repository lacks is not held.
pub fn holds(env: &Env, repo: &Path, holder: &str, commit: &str) -> bool {
    // Neither is ever an option to git, nor empty.
    if holder.is_empty() || commit.is_empty() || holder.starts_with('-') || commit.starts_with('-')
    {
        return false;
    }
    if holder == commit {
        return true;
    }
    let args: Vec<OsString> = ["merge-base", "--is-ancestor", commit, holder]
        .iter()
        .map(OsString::from)
        .collect();
    // Status 1 is "not an ancestor"; any other status, an absent object.
    process::run(
        OsStr::new("git"),
        &args,
        repo,
        env,
        &(1..=255).collect::<Vec<_>>(),
    )
    .is_ok_and(|output| output.status == 0)
}

/// Whether `commit` is proven merged: the merged head holds it, or the default
/// branch's head does.
pub fn proven(env: &Env, repo: &Path, merged: &Merged, default_head: &str, commit: &str) -> bool {
    holds(env, repo, &merged.head, commit) || holds(env, repo, default_head, commit)
}

/// Why the gate passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passed {
    /// The forge says the proposal merged.
    Merged,
    /// The build ended at its reviewed proposal, which waits for its owner.
    Proposed,
}

/// Whether an open proposal is one the build may end at. A wait begins only on
/// a proposal the factory would itself have merged, in a city whose owner
/// merges, so that no session closes the step where the factory merges or at a
/// proposal nobody reviewed. The city's line is read as `weforge-forge merge`
/// reads it: from the city `GC_CITY` names, by the settings' own loader.
fn waits_for_owner(
    env: &Env,
    state: &Value,
    tested: &str,
    reviews: impl FnOnce() -> Result<Value, String>,
) -> Result<(), String> {
    let city = env
        .get(OsStr::new("GC_CITY"))
        .filter(|city| !city.is_empty())
        .ok_or("there is no city to read the merge line of: GC_CITY is not set")?;
    let city = settings::load(Path::new(city))
        .map_err(|error| format!("the city's settings file is invalid: {error}"))?;
    if city.autonomy.merge {
        return Err("the city's factory merges, so no proposal waits for an owner".into());
    }
    let text = |key: &str| state.get(key).and_then(Value::as_str);
    if text("status") != Some("open") || text("head") != Some(tested) {
        return Err("the proposal is not open at the tested commit".into());
    }
    if !matches!(text("ci"), Some("pass" | "none")) {
        return Err("the proposal's checks have not passed".into());
    }
    let accepted = reviews()?["reviews"]
        .as_array()
        .ok_or("the forge gave no list of reviews")?
        .iter()
        .any(|review| {
            review["counts"] == true && review["verdict"] == "accept" && review["head"] == tested
        });
    if !accepted {
        return Err("no review that counts accepts the tested commit".into());
    }
    Ok(())
}

/// Check the gate for the bead `GC_BEAD_ID` names; `Err` carries the message.
pub fn check(env: &Env) -> Result<Passed, String> {
    let bead_id = env
        .get(OsStr::new("GC_BEAD_ID"))
        .map(|id| id.to_string_lossy().into_owned())
        .filter(|id| !id.is_empty())
        .ok_or("GC_BEAD_ID is required")?;
    let gc = OsStr::new("gc");
    let mut root = metadata(read_json(env, gc, &["bd", "show", &bead_id, "--json"])?)?;
    match root.get("gc.root_bead_id") {
        None | Some(Value::Null) => {}
        Some(Value::String(root_id)) => {
            if !root_id.is_empty() && *root_id != bead_id {
                let root_id = root_id.clone();
                root = metadata(read_json(env, gc, &["bd", "show", &root_id, "--json"])?)?;
            }
        }
        // A false, zero or empty value names no root, as an absent one does.
        Some(Value::Bool(false)) => {}
        Some(Value::Number(number)) if number.as_f64() == Some(0.0) => {}
        Some(Value::Array(items)) if items.is_empty() => {}
        Some(Value::Object(items)) if items.is_empty() => {}
        Some(_) => return Err("gc.root_bead_id must be a string".into()),
    }
    let proposal = nonempty(&root, "weforge.forge.propose.id")
        .ok_or("workflow root has no recorded proposal")?
        .to_string();
    // The publish records the tested commit; a root without one is no publish's.
    let tested = nonempty(&root, "weforge.publish.tested_commit")
        .ok_or("workflow root has no tested commit")?
        .to_string();
    // Read the forge from the repository the merge step uses; gc runs this
    // check in the rig's checkout, which is the default.
    let repository = match root.get("weforge.publish.repository") {
        None => ".".to_string(),
        Some(Value::String(path)) if !path.trim().is_empty() => path.clone(),
        Some(_) => return Err("weforge.publish.repository must be a nonempty path".into()),
    };
    let forge = env
        .get(OsStr::new("WEFORGE_FORGE_CMD"))
        .filter(|forge| !forge.is_empty())
        .cloned()
        .unwrap_or_else(|| OsString::from(DEFAULT_FORGE));
    let state = read_json(env, &forge, &["--repo", &repository, "state", &proposal])?;
    if !state.is_object() {
        return Err("forge state must be an object".into());
    }
    if merged(&state).is_some() {
        return Ok(Passed::Merged);
    }
    if nonempty(&root, "gc.build.publish_reason") != Some("proposed") {
        return Err("proposal is not merged, or the forge names no merge commit".into());
    }
    waits_for_owner(env, &state, &tested, || {
        read_json(env, &forge, &["--repo", &repository, "reviews", &proposal])
    })?;
    Ok(Passed::Proposed)
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use serde_json::json;

    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// A repository with two commits, the second on the first.
    fn repository() -> (tempfile::TempDir, String, String) {
        let dir = tempfile::tempdir().expect("temporary directory");
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .args([
                    "-c",
                    "user.name=Merged Test",
                    "-c",
                    "user.email=merged@test",
                ])
                .args(args)
                .current_dir(dir.path())
                .env_remove("GIT_DIR")
                .output()
                .expect("git");
            assert!(output.status.success(), "git {args:?}");
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["commit", "-q", "--allow-empty", "-m", "First"]);
        let first = git(&["rev-parse", "HEAD"]);
        git(&["commit", "-q", "--allow-empty", "-m", "Second"]);
        let second = git(&["rev-parse", "HEAD"]);
        (dir, first, second)
    }

    fn env() -> Env {
        HashMap::from([(
            OsString::from("PATH"),
            std::env::var_os("PATH").expect("PATH"),
        )])
    }

    #[test]
    fn the_same_commit_is_held() {
        let (dir, first, _) = repository();
        assert!(holds(&env(), dir.path(), &first, &first));
    }

    #[test]
    fn a_descendant_holds_its_ancestor() {
        let (dir, first, second) = repository();
        assert!(holds(&env(), dir.path(), &second, &first));
        assert!(!holds(&env(), dir.path(), &first, &second));
    }

    #[test]
    fn an_absent_object_is_not_held() {
        let (dir, first, _) = repository();
        assert!(!holds(&env(), dir.path(), &first, A));
        assert!(!holds(&env(), dir.path(), A, &first));
    }

    #[test]
    fn an_empty_or_option_like_commit_is_not_held() {
        let (dir, first, _) = repository();
        for odd in ["", "-h", "--all"] {
            assert!(!holds(&env(), dir.path(), &first, odd), "{odd:?}");
            assert!(!holds(&env(), dir.path(), odd, &first), "{odd:?}");
        }
    }

    #[test]
    fn a_commit_is_proven_by_the_merged_head_or_the_default_head() {
        let (dir, first, second) = repository();
        let at = |head: &str| Merged {
            commit: A.to_string(),
            head: head.to_string(),
        };
        assert!(proven(&env(), dir.path(), &at(&second), A, &first));
        assert!(proven(&env(), dir.path(), &at(A), &second, &first));
        assert!(!proven(&env(), dir.path(), &at(A), A, &first));
    }

    #[test]
    fn merged_reads_status_and_a_full_commit_and_nothing_else() {
        let state = json!({"status": "merged", "head": "h", "merged_commit": A, "ci": "fail"});
        assert_eq!(
            merged(&state),
            Some(Merged {
                commit: A.into(),
                head: "h".into()
            })
        );
        for state in [
            json!({"status": "open", "merged_commit": A}),
            json!({"status": "archived", "merged_commit": A}),
            json!({"status": "merged"}),
            json!({"status": "merged", "merged_commit": "abc"}),
            json!({"status": "merged", "merged_commit": "A".repeat(40)}),
            json!({"status": "merged", "merged_commit": 7}),
            json!("merged"),
        ] {
            assert_eq!(merged(&state), None, "{state}");
        }
    }
}
