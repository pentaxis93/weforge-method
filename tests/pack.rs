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
fn the_pack_imports_nothing() {
    let pack = read_pack();
    assert_eq!(pack.keys().collect::<Vec<_>>(), ["pack"]);
}

fn flake_text() -> String {
    fs::read_to_string(Path::new(ROOT).join("flake.nix"))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_installed_package_does_not_run_tests() {
    assert!(
        flake_text().contains("doCheck = false;"),
        "the installed package must disable its tests"
    );
}

#[test]
fn the_programs_check_runs_the_packages_tests() {
    assert!(
        flake_text().contains(
            "checks.${system}.programs = self.packages.${system}.default.overrideAttrs (_: { \
             doCheck = true; });"
        ),
        "checks.programs must enable tests on the installed package"
    );
}

#[test]
fn the_package_names_the_forge_as_its_main_program() {
    assert!(
        flake_text().contains("meta.mainProgram = \"weforge-forge\";"),
        "the package must name weforge-forge as its main program"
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

#[test]
fn the_documents_name_every_program_the_package_installs() {
    // The flake's `postInstall` removes only the test double.
    let manifest: Table = fs::read_to_string(Path::new(ROOT).join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let programs: Vec<&str> = manifest["bin"]
        .as_array()
        .unwrap()
        .iter()
        .map(|bin| bin["name"].as_str().unwrap())
        .filter(|name| *name != "weforge-test-double")
        .collect();
    assert!(programs.contains(&"weforge-stop"));

    let readme = fs::read_to_string(Path::new(ROOT).join("README.md")).unwrap();
    let delivery = fs::read_to_string(Path::new(ROOT).join("docs/delivery.md")).unwrap();
    let verification = delivery
        .lines()
        .find(|line| line.trim_start().starts_with("command -v "))
        .expect("docs/delivery.md has no `command -v` line");
    for program in programs {
        assert!(readme.contains(program), "README.md omits {program}");
        assert!(
            delivery.contains(program),
            "docs/delivery.md omits {program}"
        );
        assert!(
            verification.contains(program),
            "docs/delivery.md's `command -v` line omits {program}"
        );
    }
}
