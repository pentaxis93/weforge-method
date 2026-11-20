//! The city's rigs, read from the city's files instead of from `gc rig list`.
//!
//! `gc rig list --json` loads the city and checks every cached pack checkout
//! with git, which on Babbie starts about 120 processes and takes seconds
//! each time; the pack asked it about four and a half times a minute. The
//! answer the pack uses (each scope's name, path, prefix and whether it is the
//! city's own) is in files: the city's name and prefix in `.gc/site.toml`, each
//! rig's name in `city.toml`, its path in `site.toml` and its prefix in
//! `city.toml` or, where the rig names none, the city's `.beads/routes.jsonl`
//! and the rig's own `.beads/metadata.json` (`dolt_database`, which beads sets
//! to the prefix unless the store was made over an existing database); the two
//! must agree where both name it.
//!
//! [`listing`] answers in the shape of `gc rig list --json`, and answers
//! `None` whenever the files cannot give the whole answer, so that the caller
//! asks `gc` as it did before: a file it cannot read, a rig with no path or no
//! prefix, a prefix the two sources give differently, a city with a `[storage]`
//! binding (whose beads are not all in the work stores `bd` would open), or an
//! `include` that defines rigs of its own.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use crate::process;

/// `bd` run in the scope at `root`, naming its store, within `bound`, and its
/// JSON answer. The error says how the call ended, not what `bd` printed.
pub fn bd_json(
    root: &Path,
    env: &HashMap<OsString, OsString>,
    args: &[&str],
    bound: Duration,
) -> Result<Value, String> {
    let mut env = env.clone();
    env.insert("BEADS_DIR".into(), root.join(".beads").into_os_string());
    let named = args.first().copied().unwrap_or("");
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let output = process::run_bounded(OsStr::new("bd"), &args, root, &env, &[], None, bound)
        .map_err(|error| {
            if error.status == -1 {
                format!("bd {named}: {}", error.output.trim())
            } else {
                format!("bd {named} exited {}", error.status)
            }
        })?;
    serde_json::from_str(&output.stdout).map_err(|_| format!("bd {named}: no JSON answer"))
}

/// A `gc` call that selects a store, `bd [--rig <name>] <args>`, run by `bd`
/// itself in that store's directory where the city's files name it, which
/// skips the cost `gc` adds to every call. `None` when the call is not of that
/// shape or the files do not name the store, and the caller then asks `gc`.
/// `@city` names the city's own store, as the card's resolver does.
pub fn bd_direct(
    city: &Path,
    env: &HashMap<OsString, OsString>,
    args: &[&str],
    bound: Duration,
) -> Option<Result<Value, String>> {
    let (scope, rest) = match args {
        ["bd", "--rig", rig, rest @ ..] => (*rig, rest),
        ["bd", rest @ ..] => ("@city", rest),
        _ => return None,
    };
    let listing = listing(city)?;
    let rigs = listing["rigs"].as_array()?;
    let root = rigs.iter().find(|rig| {
        let hq = rig["hq"].as_bool() == Some(true);
        if scope == "@city" {
            hq
        } else {
            !hq && rig["name"].as_str() == Some(scope)
        }
    })?["path"]
        .as_str()?;
    Some(bd_json(Path::new(root), env, rest, bound))
}

/// The rigs of `city` from its files, or else from `ask`, which runs
/// `gc rig list --json` as the caller always did.
pub fn listing_or<E>(city: &Path, ask: impl FnOnce() -> Result<Value, E>) -> Result<Value, E> {
    match listing(city) {
        Some(found) => Ok(found),
        None => ask(),
    }
}

/// The rigs of `city`, as `gc rig list --json` lists them, or `None` when the
/// city's files do not give the whole answer.
pub fn listing(city: &Path) -> Option<Value> {
    let config: toml::Table = fs::read_to_string(city.join("city.toml"))
        .ok()?
        .parse()
        .ok()?;
    let site: toml::Table = fs::read_to_string(city.join(".gc/site.toml"))
        .ok()?
        .parse()
        .ok()?;
    if config.contains_key("storage") || includes_rigs(city, &config) {
        return None;
    }
    let city = std::path::absolute(city).ok()?;
    let city = city.as_path();
    let name = string(&site, "workspace_name")?;
    let prefix = string(&site, "workspace_prefix")?;
    let mut rigs = vec![json!({
        "name": name,
        "path": city,
        "prefix": prefix,
        "hq": true,
    })];
    let paths = site.get("rig").and_then(toml::Value::as_array)?;
    for rig in config
        .get("rigs")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
    {
        let rig = rig.as_table()?;
        let rig_name = string(rig, "name")?;
        let path = paths
            .iter()
            .filter_map(toml::Value::as_table)
            .find(|row| string(row, "name").as_deref() == Some(rig_name.as_str()))
            .and_then(|row| string(row, "path"))
            .or_else(|| string(rig, "path"))?;
        // A relative path is the city's.
        let path = city.join(path).to_string_lossy().into_owned();
        let rig_prefix = match string(rig, "prefix") {
            Some(prefix) => prefix,
            None => beads_prefix(city, Path::new(&path))?,
        };
        let mut row = json!({
            "name": rig_name,
            "path": path,
            "prefix": rig_prefix,
            "hq": false,
        });
        if let Some(branch) = string(rig, "default_branch") {
            row["default_branch"] = json!(branch);
        }
        rigs.push(row);
    }
    Some(json!({ "city_path": city, "ok": true, "rigs": rigs }))
}

fn string(table: &toml::Table, key: &str) -> Option<String> {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .map(str::to_string)
}

/// The prefix beads gave a scope's issues: its database's name, which the
/// city's routes must not contradict.
fn beads_prefix(city: &Path, root: &Path) -> Option<String> {
    let text = fs::read_to_string(root.join(".beads/metadata.json")).ok()?;
    let metadata: Value = serde_json::from_str(&text).ok()?;
    let database = metadata
        .get("dolt_database")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())?;
    match routed_prefix(city, root) {
        Some(routed) if routed != database => None,
        _ => Some(database.to_string()),
    }
}

/// The prefix the city's `.beads/routes.jsonl` gives the scope at `root`.
fn routed_prefix(city: &Path, root: &Path) -> Option<String> {
    let beads = city.join(".beads");
    let wanted = fs::canonicalize(root).ok()?;
    let routes = fs::read_to_string(beads.join("routes.jsonl")).ok()?;
    routes
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|route| {
            route["path"]
                .as_str()
                .and_then(|path| fs::canonicalize(beads.join(path)).ok())
                .is_some_and(|path| path == wanted)
        })?["prefix"]
        .as_str()
        .map(str::to_string)
}

/// Whether a file `city.toml` includes defines rigs of its own, which this
/// reading would miss. A file that cannot be read counts as one that does.
fn includes_rigs(city: &Path, config: &toml::Table) -> bool {
    let Some(includes) = config.get("include").and_then(toml::Value::as_array) else {
        return false;
    };
    includes.iter().any(|include| {
        let Some(path) = include.as_str() else {
            return true;
        };
        let path = PathBuf::from(path);
        let path = if path.is_absolute() {
            path
        } else {
            city.join(path)
        };
        match fs::read_to_string(path).map(|text| text.parse::<toml::Table>()) {
            Ok(Ok(table)) => table.contains_key("rigs") || table.contains_key("rig"),
            _ => true,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn city(config: &str, site: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("city.toml"), config).unwrap();
        fs::create_dir_all(dir.path().join(".gc")).unwrap();
        fs::write(dir.path().join(".gc/site.toml"), site).unwrap();
        dir
    }

    fn rig_dir(name: &str, database: &str) -> tempfile::TempDir {
        let dir = tempfile::Builder::new().prefix(name).tempdir().unwrap();
        fs::create_dir_all(dir.path().join(".beads")).unwrap();
        fs::write(
            dir.path().join(".beads/metadata.json"),
            format!(r#"{{"dolt_database": "{database}"}}"#),
        )
        .unwrap();
        dir
    }

    fn site(rigs: &[(&str, &Path)]) -> String {
        let mut text = "workspace_name = \"town\"\nworkspace_prefix = \"tn\"\n".to_string();
        for (name, path) in rigs {
            text += &format!(
                "[[rig]]\nname = \"{name}\"\npath = \"{}\"\n",
                path.display()
            );
        }
        text
    }

    #[test]
    fn the_listing_has_the_city_first_then_each_rig_in_the_order_of_city_toml() {
        let one = rig_dir("one", "ab");
        let two = rig_dir("two", "cd");
        let city = city(
            "[[rigs]]\nname = \"one\"\ndefault_branch = \"main\"\n\
             [[rigs]]\nname = \"two\"\nprefix = \"zz\"\n",
            &site(&[("two", two.path()), ("one", one.path())]),
        );
        let listing = listing(city.path()).unwrap();
        let rigs = listing["rigs"].as_array().unwrap();
        let seen: Vec<_> = rigs
            .iter()
            .map(|rig| {
                (
                    rig["name"].as_str().unwrap(),
                    rig["prefix"].as_str().unwrap(),
                    rig["hq"].as_bool().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                ("town", "tn", true),
                ("one", "ab", false),
                ("two", "zz", false)
            ]
        );
        assert_eq!(rigs[0]["path"], city.path().to_str().unwrap());
        assert_eq!(rigs[1]["path"], one.path().to_str().unwrap());
        assert_eq!(rigs[1]["default_branch"], "main");
    }

    #[test]
    fn a_rig_whose_path_or_prefix_is_unknown_leaves_the_answer_to_gc() {
        let bare = tempfile::tempdir().unwrap();
        let city_a = city("[[rigs]]\nname = \"one\"\n", &site(&[("two", bare.path())]));
        assert!(listing(city_a.path()).is_none(), "no path for the rig");
        let city_b = city("[[rigs]]\nname = \"one\"\n", &site(&[("one", bare.path())]));
        assert!(listing(city_b.path()).is_none(), "no prefix anywhere");
    }

    #[test]
    fn an_include_that_defines_rigs_leaves_the_answer_to_gc() {
        let one = rig_dir("one", "ab");
        let extra = tempfile::NamedTempFile::new().unwrap();
        fs::write(extra.path(), "[[rigs]]\nname = \"more\"\n").unwrap();
        let config = format!(
            "include = [\"{}\"]\n[[rigs]]\nname = \"one\"\n",
            extra.path().display()
        );
        let city = city(&config, &site(&[("one", one.path())]));
        assert!(listing(city.path()).is_none());
        fs::write(extra.path(), "[routes]\nx = 1\n").unwrap();
        assert!(
            listing(city.path()).is_some(),
            "an include of other tables is fine"
        );
    }

    #[test]
    fn a_city_with_a_storage_binding_is_left_to_gc() {
        let one = rig_dir("one", "ab");
        let city = city(
            "[storage]\nx = 1\n[[rigs]]\nname = \"one\"\n",
            &site(&[("one", one.path())]),
        );
        assert!(listing(city.path()).is_none());
    }

    #[test]
    fn a_relative_rig_path_is_the_citys() {
        let city = city(
            "[[rigs]]\nname = \"one\"\nprefix = \"ab\"\n",
            "workspace_name = \"town\"\nworkspace_prefix = \"tn\"\n\
             [[rig]]\nname = \"one\"\npath = \"../one\"\n",
        );
        let found = listing(city.path()).unwrap();
        assert_eq!(
            found["rigs"][1]["path"],
            city.path().join("../one").to_str().unwrap()
        );
    }

    #[test]
    fn the_citys_routes_must_agree_with_a_stores_database_name() {
        let one = rig_dir("one", "ab");
        let config = "[[rigs]]\nname = \"one\"\n";
        let city = city(config, &site(&[("one", one.path())]));
        fs::create_dir_all(city.path().join(".beads")).unwrap();
        let route = |prefix: &str| {
            format!(
                "{{\"prefix\":\"{prefix}\",\"path\":\"{}\"}}\n",
                one.path().display()
            )
        };
        fs::write(city.path().join(".beads/routes.jsonl"), route("ab")).unwrap();
        assert!(listing(city.path()).is_some(), "the routes agree");
        fs::write(city.path().join(".beads/routes.jsonl"), route("zz")).unwrap();
        assert!(listing(city.path()).is_none(), "the routes disagree");
    }

    #[test]
    fn a_city_with_no_files_is_left_to_gc() {
        let empty = tempfile::tempdir().unwrap();
        assert!(listing(empty.path()).is_none());
    }
}
