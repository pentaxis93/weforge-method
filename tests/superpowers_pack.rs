//! The Superpowers integration is a Gas City pack beside the WeForge pack. It
//! carries the shadow of the Superpowers formulas' check paths, and none of
//! the unloaded material it replaced.

use std::fs;
use std::path::{Path, PathBuf};

use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const CHECKS: &str = "../assets/scripts/checks/";

fn pack_dir() -> PathBuf {
    Path::new(ROOT).join("methodologies/superpowers")
}

fn read_toml(path: &Path) -> Table {
    fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("{} is missing", path.display()))
        .parse()
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The check path of every `[[steps]]` and `[[template]]` entry that has one,
/// with the entry's id. The formula is read as TOML, so a copy's header
/// comments do not count.
fn check_paths(formula: &Table) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for kind in ["steps", "template"] {
        let Some(entries) = formula.get(kind).and_then(|e| e.as_array()) else {
            continue;
        };
        for entry in entries {
            let entry = entry.as_table().unwrap();
            let path = entry
                .get("check")
                .and_then(|c| c.get("check"))
                .and_then(|c| c.get("path"))
                .and_then(|p| p.as_str());
            if let Some(path) = path {
                found.push((entry["id"].as_str().unwrap().to_string(), path.to_string()));
            }
        }
    }
    found
}

fn formula(name: &str) -> Table {
    read_toml(&pack_dir().join(format!("formulas/{name}.formula.toml")))
}

#[test]
fn the_pack_is_named_and_imports_nothing() {
    let pack = read_toml(&pack_dir().join("pack.toml"));
    assert_eq!(pack.keys().collect::<Vec<_>>(), ["pack"]);
    let table = pack["pack"].as_table().unwrap();
    assert_eq!(table.len(), 2);
    assert_eq!(table["name"].as_str(), Some("weforge-superpowers"));
    assert_eq!(table["schema"].as_integer(), Some(2));
}

#[test]
fn the_pack_holds_only_what_a_pack_of_this_kind_needs() {
    let allowed = [
        "pack.toml",
        "upstream.toml",
        "README.md",
        "formulas",
        "doctor",
    ];
    for entry in fs::read_dir(pack_dir()).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(allowed.contains(&name.as_str()), "{name} is not the pack's");
    }
}

#[test]
fn the_material_is_gone() {
    for retired in [
        "contract.toml",
        "agent-types.toml",
        "routes.toml",
        "brainstorming.md",
        "planning.md",
        "executing.md",
        "working.md",
        "finishing.md",
        "ship.md",
    ] {
        assert!(!pack_dir().join(retired).exists(), "{retired} remains");
    }
    let readme = fs::read_to_string(pack_dir().join("README.md")).unwrap();
    for line in readme.lines().filter(|line| line.starts_with('#')) {
        let heading = line.trim_start_matches('#').trim();
        for retired in ["Qualification scenarios", "Delegation", "Contract"] {
            assert_ne!(heading, retired, "the README keeps the material's heading");
        }
    }
}

#[test]
fn no_check_path_names_a_directory_nothing_creates() {
    for entry in fs::read_dir(pack_dir().join("formulas")).unwrap() {
        let path = entry.unwrap().path();
        let paths = check_paths(&read_toml(&path));
        for (id, check) in paths {
            assert!(
                !check.starts_with(".gc/scripts/checks/"),
                "{}: {id} checks {check}",
                path.display()
            );
        }
    }
}

#[test]
fn each_copy_checks_through_the_gascity_packs_scripts() {
    let build = format!("{CHECKS}build-artifact-valid.sh");
    let approved = format!("{CHECKS}implementation-review-approved.sh");
    let expected: [(&str, Vec<(&str, &str)>); 4] = [
        (
            "superpowers-development",
            vec![("implement", build.as_str())],
        ),
        (
            "superpowers-development-item",
            vec![("implement-item", build.as_str())],
        ),
        (
            "superpowers-code-review",
            vec![
                ("{target}.superpowers-code-review-loop", approved.as_str()),
                ("{target}", build.as_str()),
            ],
        ),
        (
            "superpowers-task-review",
            vec![("{target}.superpowers-task-review-loop", approved.as_str())],
        ),
    ];
    for (name, want) in expected {
        let mut got = check_paths(&formula(name));
        got.sort();
        let mut want: Vec<(String, String)> = want
            .into_iter()
            .map(|(id, path)| (id.to_string(), path.to_string()))
            .collect();
        want.sort();
        assert_eq!(got, want, "{name}");
    }
}
