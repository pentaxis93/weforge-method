//! The Gas City pack shares the root with the Method's hand-session packages.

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
fn the_pack_declares_only_itself_and_the_hand_s_provider() {
    let pack = read_pack();
    let mut keys: Vec<&str> = pack.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["pack", "providers"]);
    let providers = pack["providers"].as_table().unwrap();
    assert_eq!(providers.keys().collect::<Vec<_>>(), ["hand"]);
}

#[test]
fn the_pack_declares_the_hand_s_provider() {
    let pack = read_pack();
    let provider = pack["providers"]["hand"].as_table().unwrap();
    let mut keys: Vec<&str> = provider.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["args", "base", "command"]);
    assert_eq!(provider["base"].as_str(), Some("claude"));
    assert_eq!(provider["command"].as_str(), Some("weforge-launch"));
    let args: Vec<&str> = provider["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap())
        .collect();
    assert_eq!(args, ["claude"]);
    // Gas City makes an implicit pool worker of every provider's name unless
    // an agent of that name exists, so the provider is named for the hand.
    assert!(
        Path::new(ROOT).join("agents").join("hand").is_dir(),
        "the provider's name must be an agent's directory under agents/"
    );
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
    let flake = flake_text();
    assert!(
        flake.contains(
            "checks.${system} = { programs = self.packages.${system}.default.overrideAttrs (_: { \
             doCheck = true;"
        ),
        "checks.programs must enable tests on the installed package"
    );
    assert!(
        flake.contains("GASCITY_PACKS_SRC = gascity-packs;"),
        "checks.programs must verify copy digests against the locked input"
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

#[test]
fn the_readme_describes_the_liaison_and_its_switch() {
    let readme = fs::read_to_string(Path::new(ROOT).join("README.md"))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for entry in [
        "name = \"liaison\"",
        "suspended = true",
        "liaison-charter",
        "leave-note",
        "fresh-start",
        "handover",
        "weforge-method.notebook",
        "WEFORGE_LIAISON_NOTEBOOK",
        "WEFORGE_WATCHDOG_LIAISON_BOUND",
    ] {
        assert!(readme.contains(entry), "README.md omits {entry}");
    }
}

/// The record's file name and its whole text, found by the end of its title.
fn record_file(title: &str) -> (String, String) {
    // Find by title so integration can renumber records without changing the test.
    let records = fs::read_dir(Path::new(ROOT).join("docs/adr")).unwrap();
    for entry in records {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        if text
            .lines()
            .next()
            .is_some_and(|heading| heading.ends_with(title))
        {
            let filename = path.file_name().unwrap().to_str().unwrap().to_string();
            return (filename, text);
        }
    }
    panic!("missing architecture record: {title}");
}

/// The record's file name and the text of its section, from its heading to the next, whitespace squashed.
fn record_section(title: &str, section: &str) -> (String, String) {
    let (filename, text) = record_file(title);
    let body = text
        .split(&format!("\n## {section}\n"))
        .nth(1)
        .unwrap_or_else(|| panic!("{title} has no {section} section"))
        .split("\n## ")
        .next()
        .unwrap();
    (
        filename,
        body.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

#[test]
fn the_liaison_record_states_what_was_built_and_the_records_it_amends_say_so() {
    let liaison = "The operator talks with a liaison, which brings the Mayor the what and takes a proposal first";
    let (filename, status) = record_section(liaison, "Status");
    assert!(
        status.starts_with("Proposed "),
        "the liaison's record stays Proposed until a release contains it"
    );
    let (_, consequences) = record_section(liaison, "Consequences");
    for entry in [
        "`alert`",
        "`pinged_at`",
        "`delivered_by`",
        "`liaison`",
        "`conversation`",
        "`WEFORGE_WATCHDOG_LIAISON_BOUND`",
        "`.gc/agents/liaison`",
        "owed turn",
    ] {
        assert!(
            consequences.contains(entry),
            "the liaison's record omits {entry} from its Consequences"
        );
    }

    let number = filename.split('-').next().unwrap();
    for (title, clause) in [
        (
            "The Mayor's interface is an MCP server in the pack, and Healthchecks is its first carrier",
            "a proposal reaches a running liaison before the carrier.",
        ),
        (
            "A person's own pack is served at named templates and strategy hooks, and the factory interprets none of it",
            "a third template, liaison-charter, and the strategy tool's entry rendered in the liaison's prompt.",
        ),
    ] {
        let (_, status) = record_section(title, "Status");
        assert!(
            status.starts_with("Proposed "),
            "{title} stays Proposed until a release contains it"
        );
        let line = format!("Amended 2026-11-15 by [ADR {number}]({filename}): {clause}");
        assert!(status.contains(&line), "{title} lacks: {line}");
    }
}

#[test]
fn the_notebook_record_stands_beside_the_liaison_s() {
    let notebook = "The liaison keeps a notebook of its own, private and without authority, and its instructions change only with the operator's consent";
    let liaison = "The operator talks with a liaison, which brings the Mayor the what and takes a proposal first";
    let (_, status) = record_section(notebook, "Status");
    assert!(
        status.starts_with("Proposed "),
        "the notebook's record stays Proposed until a release contains it"
    );
    let (_, text) = record_file(notebook);
    let (liaison_file, _) = record_file(liaison);
    for entry in [
        "weforge-method.notebook",
        "WEFORGE_LIAISON_NOTEBOOK",
        &format!("]({liaison_file})"),
    ] {
        assert!(text.contains(entry), "the notebook's record omits {entry}");
    }
    for entry in ["CLAUDE_CODE", "Amends"] {
        assert!(
            !text.contains(entry),
            "the notebook's record holds {entry}, which it must not"
        );
    }
}

#[test]
fn capacity_tools_and_their_decisions_are_discoverable() {
    let document = |name: &str| {
        fs::read_to_string(Path::new(ROOT).join(name))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let readme = document("README.md");
    for entry in [
        "weforge-capacity meter",
        "capacity-meter",
        "gc weforge-method capacity",
        "gc weforge-method route",
        "capacity.toml",
        "routes.toml",
        "models-current",
    ] {
        assert!(readme.contains(entry), "README.md omits {entry}");
    }

    let delivery = document("docs/delivery.md");
    for entry in [
        "gc --city <city> order list",
        "capacity-meter",
        "gc weforge-method capacity --help",
    ] {
        assert!(delivery.contains(entry), "docs/delivery.md omits {entry}");
    }
    let roadmap = document("docs/roadmap.md");
    for entry in [
        "gc weforge-method capacity",
        "capacity-meter",
        "gc weforge-method route",
    ] {
        assert!(roadmap.contains(entry), "docs/roadmap.md omits {entry}");
    }

    // Find by title so integration can renumber records without changing the test.
    let records: Vec<_> = fs::read_dir(Path::new(ROOT).join("docs/adr"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    for title in [
        "A city's capacity is its subscriptions' burn, read by a meter, shown by a card and steered by the Mayor",
        "A route's proof belongs to a pair and is kept standing",
    ] {
        let record = records
            .iter()
            .find(|path| {
                fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .next()
                    .is_some_and(|heading| heading.ends_with(title))
            })
            .unwrap_or_else(|| panic!("missing architecture record: {title}"));
        let filename = record.file_name().unwrap().to_str().unwrap();
        assert!(
            readme.contains(&format!("docs/adr/{filename}")),
            "README.md does not link to {filename}"
        );
        if title.starts_with("A route's proof") {
            let wake_record = records
                .iter()
                .find(|path| {
                    path.file_name()
                        .unwrap()
                        .to_str()
                        .unwrap()
                        .starts_with("0024-")
                })
                .unwrap();
            let wake = fs::read_to_string(wake_record).unwrap();
            let status = wake
                .split("## Status")
                .nth(1)
                .unwrap()
                .split("## Context")
                .next()
                .unwrap();
            assert!(
                status.contains("Amended ") && status.contains(filename),
                "ADR 0024's status must link its standing-proofs amendment"
            );
        }
    }
}

#[test]
fn the_clean_close_decisions_are_recorded_and_amend_what_they_change() {
    let readme = fs::read_to_string(Path::new(ROOT).join("README.md")).unwrap();
    let records: Vec<_> = fs::read_dir(Path::new(ROOT).join("docs/adr"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    let status = |text: &str| {
        text.split("## Status")
            .nth(1)
            .unwrap()
            .split("## Context")
            .next()
            .unwrap()
            .to_string()
    };
    // Each record is found by title, so integration can renumber it without
    // changing the test; the amended record is found by its number, which
    // never changes.
    for (title, amended_prefix) in [
        (
            "What merged work leaves is removed by the step that confirms the merge",
            "0011-",
        ),
        (
            "The city's pin follows the pack by an order and never names a pack whose programs are not installed",
            "0019-",
        ),
    ] {
        let record = records
            .iter()
            .find(|path| {
                fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .next()
                    .is_some_and(|heading| heading.ends_with(title))
            })
            .unwrap_or_else(|| panic!("missing architecture record: {title}"));
        let filename = record.file_name().unwrap().to_str().unwrap();
        let text = fs::read_to_string(record).unwrap();
        assert!(
            readme.contains(&format!("docs/adr/{filename}")),
            "README.md does not link to {filename}"
        );
        assert!(
            status(&text).trim().starts_with("Proposed"),
            "{filename} must be Proposed until a release contains it"
        );
        for heading in ["## Context", "## Decision", "## Consequences"] {
            assert!(text.contains(heading), "{filename} lacks {heading}");
        }
        assert!(!text.contains('\u{2014}'), "{filename} has an em-dash");

        let amended = records
            .iter()
            .find(|path| {
                path.file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .starts_with(amended_prefix)
            })
            .unwrap();
        let amended_status = status(&fs::read_to_string(amended).unwrap());
        assert!(
            amended_status.lines().any(
                |line| line.starts_with("Amended ") && line.contains(&format!("]({filename})"))
            ),
            "{} must carry an Amended line linking {filename}",
            amended.file_name().unwrap().to_str().unwrap()
        );
    }
}

#[test]
fn the_flake_hands_the_build_its_commit() {
    assert!(
        flake_text().contains("WEFORGE_BUILD_COMMIT = self.rev or \"unknown\""),
        "the package must hand the build the commit it is made from"
    );
}

#[test]
fn the_flake_reads_the_version_from_cargo_toml() {
    let flake = flake_text();
    assert!(
        flake.contains("builtins.fromTOML (builtins.readFile ./Cargo.toml)"),
        "the definition must read its version from the root Cargo.toml"
    );
    assert!(
        !flake.contains(&format!("version = \"{}\"", env!("CARGO_PKG_VERSION"))),
        "the package and wrapper must use Cargo's version instead of a literal"
    );
    assert!(
        !flake.contains(&format!("weforge-factory {} ", env!("CARGO_PKG_VERSION"))),
        "the pins check must use the shared version instead of a literal"
    );
}
