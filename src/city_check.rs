//! What the doctor asks of a city's stores: whether any bead in them is typed
//! `feature`. It is read and reported; nothing here writes.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::Duration;

use serde_json::Value as Json;

use crate::{process, rigs};

/// The beads typed `feature` in the city's scope and each rig's.
#[derive(Debug, Default)]
pub struct Features {
    /// One `feature: <scope> <bead id>` line each.
    pub found: Vec<String>,
    /// One `unread:` line for each scope that could not be listed.
    pub unread: Vec<String>,
}

/// How long one `gc` call has.
const CALL: Duration = Duration::from_secs(30);

/// List the beads typed `feature`, open or closed, in every scope of `city`.
pub fn features(city: &Path, env: &HashMap<OsString, OsString>) -> Result<Features, String> {
    let gc = |args: &[&str]| -> Result<Json, String> {
        let mut full: Vec<OsString> = vec!["--city".into(), city.into()];
        full.extend(args.iter().map(Into::into));
        let output = process::run_bounded(OsStr::new("gc"), &full, city, env, &[], None, CALL)
            .map_err(|error| error.to_string().replace('\n', " "))?;
        serde_json::from_str(&output.stdout).map_err(|_| "gc gave no JSON answer".to_string())
    };
    let listing = rigs::listing_or(city, || gc(&["rig", "list", "--json"]))?;
    let scopes = listing["rigs"]
        .as_array()
        .filter(|scopes| !scopes.is_empty())
        .ok_or("gc rig list named no scope")?;
    let mut features = Features::default();
    for scope in scopes {
        let name = scope["name"]
            .as_str()
            .ok_or("gc rig list named a scope with no name")?;
        let mut args = vec!["bd"];
        if scope["hq"].as_bool() != Some(true) {
            args.extend(["--rig", name]);
        }
        args.extend(["list", "--type", "feature", "--all", "--json", "-n", "0"]);
        let rows = gc(&args).and_then(|answer| match answer {
            Json::Array(rows) => Ok(rows),
            _ => Err("gc bd list gave no list".to_string()),
        });
        match rows {
            Ok(rows) => {
                let typed = rows.iter().filter(|row| row["issue_type"] == "feature");
                features.found.extend(
                    typed
                        .filter_map(|row| row["id"].as_str())
                        .map(|id| format!("feature: {name} {id}")),
                );
            }
            Err(why) => features.unread.push(format!("unread: {name}: {why}")),
        }
    }
    Ok(features)
}
