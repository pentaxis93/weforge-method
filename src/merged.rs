//! Read-only publish gate: the proposal the workflow root records is merged at
//! the tested head, with a merge commit and passing or absent CI.
//!
//! The dispatcher supplies the iteration (`GC_BEAD_ID`), not the root. The forge
//! is `WEFORGE_FORGE_CMD`, one executable path and never a shell command string,
//! or else `weforge-forge` found on `PATH`; `gc` is found on `PATH` too.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use serde_json::{Map, Value};

use crate::process;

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

/// The commit a proposal merged as, when `state` (the forge's answer) reads
/// merged at the `tested` head with a nonempty merge commit and CI that passed
/// or is absent. `check` and `weforge-close` both judge a merge by this rule.
pub fn merged_commit(state: &Value, tested: &str) -> Option<String> {
    let state = state.as_object()?;
    let commit = state
        .get("merged_commit")
        .and_then(Value::as_str)
        .filter(|commit| !commit.trim().is_empty())?;
    let merged = state.get("status").and_then(Value::as_str) == Some("merged")
        && state.get("head").and_then(Value::as_str) == Some(tested)
        && matches!(
            state.get("ci").and_then(Value::as_str),
            Some("pass" | "none")
        );
    merged.then(|| commit.to_string())
}

/// Check the gate for the bead `GC_BEAD_ID` names; `Err` carries the message.
pub fn check(env: &Env) -> Result<(), String> {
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
        // Python tested truthiness: a falsy non-string is as good as absent.
        Some(Value::Bool(false)) => {}
        Some(Value::Number(number)) if number.as_f64() == Some(0.0) => {}
        Some(Value::Array(items)) if items.is_empty() => {}
        Some(Value::Object(items)) if items.is_empty() => {}
        Some(_) => return Err("gc.root_bead_id must be a string".into()),
    }
    let proposal = nonempty(&root, "weforge.forge.propose.id")
        .ok_or("workflow root has no recorded proposal")?
        .to_string();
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
    if merged_commit(&state, &tested).is_none() {
        return Err(
            "proposal is not merged at the tested head with a commit and passing or absent CI"
                .into(),
        );
    }
    Ok(())
}
