//! The Gas City pack shares the root with the Method's hand-session packages.
//! Carried from `tests/test_pack.py`.

use std::fs;
use std::path::Path;

use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
// gc 1.5.1: internal/config/revision.go (conventionDiscoveryDirNames),
// internal/config/pack.go (overlay), and docs/reference/specs/pack-spec.md
// section 1.1 (reserved directories, including private assets).
const PACK_DIRECTORIES: [&str; 10] = [
    "agents",
    "assets",
    "commands",
    "doctor",
    "formulas",
    "orders",
    "skills",
    "mcp",
    "template-fragments",
    "overlay",
];

fn read_pack() -> Table {
    let path = Path::new(ROOT).join("pack.toml");
    assert!(path.is_file(), "pack.toml is missing");
    fs::read_to_string(path).unwrap().parse().unwrap()
}

#[test]
fn the_pack_is_named_for_its_repository() {
    let pack = read_pack();
    let table = pack["pack"].as_table().unwrap();
    assert_eq!(table.len(), 2);
    assert_eq!(table["name"].as_str(), Some("weforge-method"));
    assert_eq!(table["schema"].as_integer(), Some(2));
}

#[test]
fn the_pack_imports_superpowers_pinned() {
    let pack = read_pack();
    let imports = pack["imports"].as_table().unwrap();
    assert_eq!(imports.len(), 1);
    let superpowers = imports["superpowers"].as_table().unwrap();
    assert_eq!(superpowers.len(), 2);
    assert_eq!(
        superpowers["source"].as_str(),
        Some("https://github.com/gastownhall/gascity-packs/tree/main/superpowers")
    );
    assert_eq!(
        superpowers["version"].as_str(),
        Some("sha:0b0d96250f661a1e4f22bd9c89227dcbe58e4adc")
    );
}

#[test]
fn no_pack_directory_shadows_a_method_directory() {
    let owned = [
        "agents",
        "assets",
        "commands",
        "doctor",
        "formulas",
        "orders",
        "skills",
        "template-fragments",
    ];
    for entry in fs::read_dir(ROOT).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() && PACK_DIRECTORIES.contains(&name.as_str()) {
            assert!(
                owned.contains(&name.as_str()),
                "{name} shadows a Method directory"
            );
        }
    }
}
