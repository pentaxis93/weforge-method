//! The Gas City pack shares the root with the Method's hand-session packages.

mod support;

use std::fs;
use std::path::Path;

use toml::Table;
use weforge_method::policy::{AGENT_TYPES, KINDS};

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
fn the_pack_declares_only_itself_and_the_hand_providers() {
    let pack = read_pack();
    let mut keys: Vec<&str> = pack.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["pack", "providers"]);
    let providers = pack["providers"].as_table().unwrap();
    assert_eq!(providers.keys().collect::<Vec<_>>(), ["hand", "hand-codex"]);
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
    let codex = pack["providers"]["hand-codex"].as_table().unwrap();
    assert_eq!(codex["base"].as_str(), Some("codex"));
    assert_eq!(codex["command"].as_str(), Some("weforge-launch"));
    assert!(
        !codex.contains_key("args"),
        "Codex inherits its base's arguments"
    );
    assert_eq!(
        fs::read_to_string(Path::new(ROOT).join("agents/hand-codex/prompt.template.md")).unwrap(),
        fs::read_to_string(Path::new(ROOT).join("agents/hand/prompt.template.md")).unwrap(),
    );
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
            "checks.${system} = { programs = self.packages.${system}.weforge-method.overrideAttrs (_: { \
             doCheck = true;"
        ),
        "checks.programs must enable tests on the installed package"
    );
    assert!(
        flake.contains("GASCITY_PACKS_SRC = gascity-packs;"),
        "checks.programs must verify copy digests against the locked input"
    );
}

/// A city made from the factory's template gets no order, command or check of
/// the pin's: the program stays in the programs' package for the one city
/// that still follows the pack by its pin, and that city's own files run it.
#[test]
fn the_pack_ships_no_pin_order_command_or_check() {
    fn files(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files(&path, found);
            } else {
                found.push(path);
            }
        }
    }
    for gone in ["orders/pin.toml", "commands/pin", "doctor/pin-level"] {
        assert!(!Path::new(ROOT).join(gone).exists(), "{gone} is shipped");
    }
    let mut shipped = Vec::new();
    for pack in ["", "methodologies/superpowers"] {
        for dir in ["orders", "commands", "doctor"] {
            files(&Path::new(ROOT).join(pack).join(dir), &mut shipped);
        }
    }
    assert!(!shipped.is_empty());
    for path in shipped {
        assert!(
            !fs::read_to_string(&path).unwrap().contains("weforge-pin"),
            "{} names weforge-pin",
            path.display()
        );
    }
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
        "overlay",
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
fn the_claude_overlay_registers_the_policy_doors_with_one_command() {
    let settings: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(
            Path::new(ROOT).join("overlay/per-provider/claude/.claude/settings.json"),
        )
        .expect("Claude's policy settings must be staged by the pack"),
    )
    .unwrap();
    assert_eq!(settings.as_object().unwrap().len(), 1);
    let hooks = settings["hooks"].as_object().unwrap();
    assert_eq!(hooks.len(), 5);
    for (event, matchers) in [
        ("SessionStart", vec![None]),
        (
            "PreToolUse",
            vec![Some("Agent"), Some("Bash"), Some("Workflow")],
        ),
        ("PostToolUse", vec![Some("Agent")]),
        ("PreModelSwitch", vec![None]),
        ("UserPromptSubmit", vec![None]),
    ] {
        let entries = hooks[event].as_array().unwrap();
        assert_eq!(entries.len(), matchers.len(), "{event}");
        for (entry, matcher) in entries.iter().zip(matchers) {
            assert_eq!(entry.get("matcher").and_then(|v| v.as_str()), matcher);
            let commands: &[&str] = match event {
                "SessionStart" => &["weforge-policy admit", "weforge-item session"],
                "UserPromptSubmit" => &["weforge-item status"],
                _ => &["weforge-policy admit"],
            };
            let expected: Vec<_> = commands
                .iter()
                .map(|command| {
                    serde_json::json!({
                        "type": "command", "command": command, "timeout": 10
                    })
                })
                .collect();
            assert_eq!(entry["hooks"], serde_json::json!(expected), "{event}");
        }
    }
}

#[test]
fn the_claude_overlay_names_every_kind_without_a_model_or_effort() {
    let agents = Path::new(ROOT).join("overlay/per-provider/claude/.claude/agents");
    assert_eq!(fs::read_dir(&agents).unwrap().count(), KINDS.len());
    assert_eq!(AGENT_TYPES.len(), KINDS.len());
    for ((name, expected_description), kind) in AGENT_TYPES.into_iter().zip(KINDS) {
        assert_eq!(name, format!("weforge-method-{kind}"));
        let text = fs::read_to_string(agents.join(format!("{name}.md"))).unwrap();
        let (front, body) = text
            .strip_prefix("---\n")
            .unwrap()
            .split_once("\n---\n")
            .unwrap();
        let fields: std::collections::BTreeMap<_, _> = front
            .lines()
            .map(|line| line.split_once(':').unwrap())
            .map(|(key, value)| (key, value.trim()))
            .collect();
        assert_eq!(
            fields.keys().copied().collect::<Vec<_>>(),
            ["description", "name"]
        );
        assert_eq!(fields["name"], name);
        let description: String = serde_json::from_str(fields["description"]).unwrap();
        assert_eq!(description, expected_description);
        assert_eq!(body.trim(), description);
    }
    assert!(!Path::new(ROOT).join("overlay/per-provider/codex").exists());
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

    let readme = fs::read_to_string(Path::new(ROOT).join("docs/reference.md")).unwrap();
    let delivery = fs::read_to_string(Path::new(ROOT).join("docs/delivery.md")).unwrap();
    // The installed factory's check of its own profile.
    let verified: Vec<&str> = delivery
        .split_once("\n## Verification\n")
        .expect("docs/delivery.md has no Verification section")
        .1
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("command -v "))
        .expect("docs/delivery.md's Verification has no `command -v` line")
        .split_whitespace()
        .collect();
    // The factory's expression takes this one program out of its bin.
    let factory = fs::read_to_string(Path::new(ROOT).join("nix/factory.nix")).unwrap();
    assert!(factory.contains("rm \"$out/bin/weforge-pin\""));
    for program in programs {
        assert!(
            readme.contains(program),
            "docs/reference.md omits {program}"
        );
        assert!(
            delivery.contains(program),
            "docs/delivery.md omits {program}"
        );
        assert_eq!(
            verified.contains(&program),
            program != "weforge-pin",
            "docs/delivery.md's `command -v` line, on {program}"
        );
    }
}

#[test]
fn the_readme_describes_the_liaison_and_its_switch() {
    let readme = fs::read_to_string(Path::new(ROOT).join("docs/reference.md"))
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
        assert!(readme.contains(entry), "docs/reference.md omits {entry}");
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
fn the_readme_describes_the_hand_s_template() {
    let readme = fs::read_to_string(Path::new(ROOT).join("docs/reference.md"))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for entry in [
        "A person's own pack may define a template named `hand-design-research`",
        "at the end of its charge",
        "Otherwise the prompt renders nothing there",
    ] {
        assert!(readme.contains(entry), "docs/reference.md omits {entry}");
    }
}

#[test]
fn the_hand_s_template_has_its_record_and_the_own_pack_record_says_so() {
    let title =
        "The hand's prompt renders a template of a person's own pack at the end of its charge";
    let (filename, status) = record_section(title, "Status");
    assert!(
        status.starts_with("Proposed "),
        "the record stays Proposed until a release contains it"
    );
    let number = filename.split('-').next().unwrap();
    let (_, decision) = record_section(title, "Decision");
    for entry in ["`hand-design-research`", "interprets none", "minor version"] {
        assert!(
            decision.contains(entry),
            "the record's Decision omits {entry}"
        );
    }
    let own_pack = "A person's own pack is served at named templates and strategy hooks, and the factory interprets none of it";
    let (_, amended) = record_section(own_pack, "Status");
    let clause = format!(
        "by [ADR {number}]({filename}): a fourth template, hand-design-research, rendered at the end of the hand's charge."
    );
    assert!(amended.contains(&clause), "ADR 0028 lacks: {clause}");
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
fn the_continuity_record_and_its_ledger_stand() {
    let continuity = "A session's continuity is Gas City's, and the city lists each departure from upstream with its reason";
    let (_, status) = record_section(continuity, "Status");
    assert!(
        status.starts_with("Proposed "),
        "the continuity record stays Proposed until a release contains it"
    );
    let (_, text) = record_file(continuity);
    assert!(
        text.contains("](../upstream/departures.md)"),
        "the continuity record does not link the ledger of departures"
    );

    let ledger = fs::read_to_string(Path::new(ROOT).join("docs/upstream/departures.md"))
        .expect("the ledger of departures is missing");
    // The rows of the table that opens at `from` in `lines`: from its first line
    // that opens with `|` to the first line after that which does not.
    fn table_rows<'a>(lines: &[&'a str], from: usize) -> Vec<Vec<&'a str>> {
        lines[from..]
            .iter()
            .skip_while(|line| !line.starts_with('|'))
            .take_while(|line| line.starts_with('|'))
            .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
            .collect()
    }
    let lines: Vec<&str> = ledger.lines().collect();
    let heading = |name: &str| {
        lines
            .iter()
            .position(|line| line.starts_with('#') && line.contains(name))
            .unwrap_or_else(|| panic!("the ledger has no heading for {name}"))
    };

    let rows = table_rows(&lines, 0);
    assert_eq!(
        rows[0],
        [
            "What departs",
            "Where it lives",
            "Reason",
            "What retires it"
        ],
        "the ledger's columns"
    );
    assert!(
        rows[1].iter().all(|cell| cell.starts_with("---")),
        "the ledger's header is followed by its rule"
    );
    let entries = &rows[2..];
    assert!(
        entries.iter().any(|entry| entry[0].contains("#7497")),
        "the ledger lists #7497, the series' first patch"
    );
    assert!(
        entries
            .iter()
            .any(|entry| entry[0].contains("hook.timed_out")
                && entry[3].contains("gascity-hook.patch")),
        "the ledger lists the hook patch, the series' third, and names it as what retires it"
    );
    for entry in entries {
        assert_eq!(entry.len(), 4, "a ledger row has four cells: {entry:?}");
        assert!(
            entry.iter().all(|cell| !cell.is_empty()),
            "a ledger row leaves no cell empty: {entry:?}"
        );
        assert!(
            ["the pack", "WeForge's city", "the host's configuration"].contains(&entry[1]),
            "a ledger row says where it lives: {entry:?}"
        );
    }
    assert!(
        entries
            .iter()
            .any(|entry| entry[1] == "the host's configuration"),
        "the ledger lists a departure that lives in the host's configuration"
    );

    // The two parts that follow the table, each found by its heading.
    let additions = heading("What the city adds where upstream has nothing");
    let layer = heading("Upstream's optional layer not taken");
    let table_end = lines.iter().position(|line| line.starts_with('|')).unwrap() + rows.len();
    assert!(
        additions >= table_end,
        "the additions follow the departures' table"
    );
    assert!(
        additions < layer,
        "the optional layer follows the additions"
    );
    let added = table_rows(&lines[..layer], additions);
    assert_eq!(
        added[0],
        ["Addition", "What would retire it"],
        "the additions' columns"
    );
    assert!(
        added[1].iter().all(|cell| cell.starts_with("---")),
        "the additions' header is followed by its rule"
    );
    assert!(added.len() > 2, "the additions table lists no addition");
    for entry in &added[2..] {
        assert_eq!(entry.len(), 2, "an addition has two cells: {entry:?}");
        assert!(
            entry.iter().all(|cell| !cell.is_empty()),
            "an addition leaves no cell empty: {entry:?}"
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
    let readme = document("docs/reference.md");
    for entry in [
        "weforge-capacity meter",
        "capacity-meter",
        "gc weforge-method capacity",
        "gc weforge-method route",
        "capacity.toml",
        "routes.toml",
        "models-current",
    ] {
        assert!(readme.contains(entry), "docs/reference.md omits {entry}");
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
            readme.contains(&format!("](adr/{filename})")),
            "docs/reference.md does not link to {filename}"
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
fn the_watch_record_stands_and_amends_the_wake_s() {
    let watch =
        "The city's watch is Gas City's: the controller and programs notice, and the Mayor judges";
    let wake = "Work that stops wakes the Mayor, by Gas City's events where it fires them and a sweep where it does not";
    let (filename, status) = record_section(watch, "Status");
    assert!(
        status.starts_with("Proposed "),
        "the watch's record stays Proposed until a release contains it"
    );

    // The records it amends and cites are linked by the file names they have now.
    let linked = |number: &str| {
        let prefix = format!("{number}-");
        let record = fs::read_dir(Path::new(ROOT).join("docs/adr"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .find(|name| name.starts_with(&prefix))
            .unwrap_or_else(|| panic!("ADR {number} is missing"));
        format!("]({record})")
    };
    for (number, role) in [
        ("0024", "amends"),
        ("0033", "cites for the ledger"),
        ("0035", "cites for the order that keeps failing"),
    ] {
        assert!(
            status.contains(&linked(number)),
            "the watch's record does not link ADR {number}, which it {role}"
        );
    }

    // The record it amends says so, and a reader of the reference finds both.
    let (_, wake_status) = record_section(wake, "Status");
    assert!(
        wake_status.contains("Amended ") && wake_status.contains(&format!("]({filename})")),
        "ADR 0024's status must link the watch's record as an amendment"
    );
    let readme = fs::read_to_string(Path::new(ROOT).join("docs/reference.md")).unwrap();
    assert!(
        readme.contains(&format!("](adr/{filename})")),
        "docs/reference.md does not link to {filename}"
    );
}

#[test]
fn the_clean_close_decisions_are_recorded_and_amend_what_they_change() {
    let readme = fs::read_to_string(Path::new(ROOT).join("docs/reference.md")).unwrap();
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
            readme.contains(&format!("](adr/{filename})")),
            "docs/reference.md does not link to {filename}"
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
fn the_packet_record_and_the_documents_describe_the_builder() {
    let document = |name: &str| {
        fs::read_to_string(Path::new(ROOT).join(name))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let title = "The liaison cuts a packet by a program and one confined selector";
    let (filename, status) = record_section(title, "Status");
    assert!(
        status.starts_with("Proposed"),
        "the packet's record stays Proposed until a release contains it"
    );
    let (_, text) = record_file(title);
    for section in ["Context", "Decision", "Consequences"] {
        assert!(
            text.contains(&format!("\n## {section}\n")),
            "the packet's record has no {section} section"
        );
    }
    for entry in [
        "weforge-packet",
        "weforge-method.packet",
        "capacity.toml",
        "default-deny",
        "standing decisions",
        "recall",
        "precision",
    ] {
        assert!(text.contains(entry), "the packet's record omits {entry}");
    }
    // The record is public: it holds no home path, store ID or em-dash.
    let store_id = regex::Regex::new(r"\b(?:wm|wf)-[a-z0-9]{6}\b")
        .unwrap()
        .is_match(&text);
    for (entry, present) in [
        (
            "a home path",
            text.contains("/home/") || text.contains("~/"),
        ),
        ("an em-dash", text.contains('\u{2014}')),
        ("a store ID", store_id),
    ] {
        assert!(
            !present,
            "the packet's record holds {entry}, which it must not"
        );
    }
    for rejected in ["private home", "interim", "reading lists", "newest"] {
        assert!(
            text.contains(rejected),
            "the packet's record omits the declined alternative about {rejected}"
        );
    }

    let reference = document("docs/reference.md");
    for entry in [
        "gc weforge-method packet",
        "weforge-method.packet",
        &format!("](adr/{filename})"),
    ] {
        assert!(reference.contains(entry), "docs/reference.md omits {entry}");
    }
    let delivery = document("docs/delivery.md");
    for entry in ["gc weforge-method packet --help", "commands/packet/help.md"] {
        assert!(delivery.contains(entry), "docs/delivery.md omits {entry}");
    }
    let roadmap = document("docs/roadmap.md");
    for entry in ["gc weforge-method packet", "miss"] {
        assert!(roadmap.contains(entry), "docs/roadmap.md omits {entry}");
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

// Nothing is routed to the hand agent: no hand's claim takes routed work, and a
// route to it starts sessions of the hand agent with no alias and no person.
// Work reaches a hand by assignment to its alias alone. These are the shapes in
// which a file of the pack could send work to it; a shape not listed is not
// read: among those not read are a formula variable whose default names the
// agent (`default = "hand"`, passed into `gc.run_target` by a `{{ var }}`), a
// `gc sling` flag that takes a value before the target (`--formula f hand`) and
// a quoted, prefixed name (`"$CITY/hand"`). The agent is named `hand`, `weforge-method.hand` or, qualified by a
// rig, `<rig>/hand`.
const HAND: &str = r#"(?:[\w<>-]+/)?(?:weforge-method\.)?hand"#;
const AFTER_HAND: &str = r#"(?:["'\s,;\]\)}]|$)"#;

/// The patterns the scan reads, each with the shape it names.
fn routing_patterns() -> Vec<(&'static str, regex::Regex)> {
    let shapes = [
        (
            "gc.routed_to",
            format!(r#"gc\.routed_to["']?\s*[=:]\s*["']?{HAND}{AFTER_HAND}"#),
        ),
        (
            "gc.run_target",
            format!(r#"gc\.run_target["']?\s*[=:]\s*["']?{HAND}{AFTER_HAND}"#),
        ),
        (
            "a target, pool or routes key",
            format!(r#"\b(?:target|pool|routes)["']?\s*[=:]\s*\[?\s*["']?{HAND}{AFTER_HAND}"#),
        ),
        (
            "the target of gc sling",
            format!(r#"\bsling\s+(?:-\S+\s+)*["']?{HAND}{AFTER_HAND}"#),
        ),
    ];
    shapes
        .into_iter()
        .map(|(name, pattern)| (name, regex::Regex::new(&pattern).unwrap()))
        .collect()
}

/// The lines of `text` that route work to the hand agent, each with its shape.
fn routes_to_the_hand_agent(text: &str) -> Vec<String> {
    let patterns = routing_patterns();
    let mut found = Vec::new();
    for (number, line) in text.lines().enumerate() {
        for (name, pattern) in &patterns {
            if pattern.is_match(line) {
                found.push(format!("line {}: {name}: {}", number + 1, line.trim()));
            }
        }
    }
    found
}

/// The files of the pack that could route work, read under `root`:
/// everything under `formulas/`, `orders/`, `methodologies/superpowers/formulas/`
/// and `methodologies/superpowers/orders/`, with the step instructions and
/// scripts the formulas load from `assets/workflows/` and `assets/scripts/`,
/// each `commands/*/run.sh`, and each `src/**/*.rs` up to its test module.
fn routing_sources(root: &Path) -> Vec<(String, String)> {
    fn walk(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.push(path);
            }
        }
    }
    let mut files = Vec::new();
    for dir in [
        "formulas",
        "orders",
        "methodologies/superpowers/formulas",
        "methodologies/superpowers/orders",
        "assets/workflows",
        "assets/scripts",
    ] {
        walk(&root.join(dir), &mut files);
    }
    if let Ok(commands) = fs::read_dir(root.join("commands")) {
        for command in commands {
            let run = command.unwrap().path().join("run.sh");
            if run.is_file() {
                files.push(run);
            }
        }
    }
    let mut sources = Vec::new();
    walk(&root.join("src"), &mut sources);
    files.extend(
        sources
            .into_iter()
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs")),
    );
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let mut text = fs::read_to_string(&path).unwrap();
            if path.extension().is_some_and(|ext| ext == "rs") {
                // What follows the test module is not the program's.
                if let Some(at) = text.find("#[cfg(test)]") {
                    text.truncate(at);
                }
            }
            let name = path.strip_prefix(root).unwrap().display().to_string();
            (name, text)
        })
        .collect()
}

fn routings_under(root: &Path) -> Vec<String> {
    routing_sources(root)
        .into_iter()
        .flat_map(|(name, text)| {
            routes_to_the_hand_agent(&text)
                .into_iter()
                .map(move |found| format!("{name}: {found}"))
        })
        .collect()
}

#[test]
fn the_scan_sees_each_shape_of_a_route_to_the_hand_agent() {
    for routed in [
        r#"gc.routed_to = "weforge-method.hand""#,
        r#"gc.routed_to = "weforge-method/hand""#,
        r#""gc.routed_to": "hand""#,
        r#"--set-metadata 'gc.routed_to=weforge-method.hand'"#,
        r#"metadata = { "gc.run_target" = "weforge-method.hand" }"#,
        r#"metadata = { "gc.run_target" = "hand", "x" = "y" }"#,
        r#"target = "weforge-method.hand""#,
        r#"pool = "hand""#,
        r#"routes = ["weforge-method.hand"]"#,
        r#"gc sling weforge-method.hand wm-1"#,
        r#"gc --city "$CITY" sling hand wm-1"#,
        r#"gc sling --nudge <rig>/hand wm-1"#,
        r#"`gc --city "$GC_CITY" sling hand publish --formula`."#,
    ] {
        assert_eq!(
            routes_to_the_hand_agent(routed).len(),
            1,
            "the scan must see {routed:?}"
        );
    }
    for harmless in [
        r#"provider = "hand""#,
        r#"gc.routed_to = "weforge-method/superpowers.implementer""#,
        r#"gc.routed_to = "weforge-method.handover""#,
        r#"metadata = { "gc.run_target" = "superpowers.implementer" }"#,
        r#"metadata = { "gc.run_target" = "weforge-method.handover" }"#,
        r#"target = 95"#,
        r#"gc sling weforge-method.claude wm-1"#,
        r#"a hand is charged by assignment to its alias"#,
        r#"let hand = hand::resolve_target(&args);"#,
    ] {
        assert!(
            routes_to_the_hand_agent(harmless).is_empty(),
            "the scan must not see {harmless:?}"
        );
    }
}

#[test]
fn the_scan_fails_on_an_order_that_routes_to_the_hand_agent() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("orders")).unwrap();
    fs::write(
        root.path().join("orders/fixture.toml"),
        "[order]\nscope = \"city\"\ntarget = \"weforge-method.hand\"\nexec = 'true'\n",
    )
    .unwrap();
    let found = routings_under(root.path());
    assert_eq!(found.len(), 1, "the fixture order must be seen: {found:?}");
    assert!(found[0].starts_with("orders/fixture.toml: line 3: a target, pool or routes key"));
}

#[test]
fn the_scan_fails_on_a_formula_step_that_routes_to_the_hand_agent() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("formulas")).unwrap();
    fs::write(
        root.path().join("formulas/fixture.toml"),
        "[[steps]]\nid = \"work\"\nmetadata = { \"gc.run_target\" = \"weforge-method.hand\" }\n",
    )
    .unwrap();
    let found = routings_under(root.path());
    assert_eq!(found.len(), 1, "the fixture step must be seen: {found:?}");
    assert!(found[0].starts_with("formulas/fixture.toml: line 3: gc.run_target"));
}

#[test]
fn the_scan_fails_on_a_step_instruction_that_slings_to_the_hand_agent() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("assets/workflows/fixture")).unwrap();
    fs::write(
        root.path().join("assets/workflows/fixture/publish.md"),
        "Hand the work on.\n\n`gc --city \"$GC_CITY\" sling <rig>/hand publish --formula`\n",
    )
    .unwrap();
    let found = routings_under(root.path());
    assert_eq!(
        found.len(),
        1,
        "the fixture instruction must be seen: {found:?}"
    );
    assert!(
        found[0].starts_with("assets/workflows/fixture/publish.md: line 3: the target of gc sling")
    );
}

#[test]
fn nothing_of_the_pack_routes_work_to_the_hand_agent() {
    let found = routings_under(Path::new(ROOT));
    assert!(
        found.is_empty(),
        "the pack must route nothing to the hand agent; work reaches a hand by \
         assignment to its alias:\n{}",
        found.join("\n")
    );
}

#[test]
fn the_line_file_names_release_or_main() {
    let line = fs::read_to_string(Path::new(ROOT).join("nix/gascity-line.txt"))
        .expect("nix/gascity-line.txt must select a build line");
    assert!(
        matches!(line.trim(), "release" | "main"),
        "the selected build line must be release or main, got {line:?}"
    );
}

#[test]
fn the_base_file_names_a_rev_a_hash_a_time_a_date_and_a_patch() {
    let base: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(Path::new(ROOT).join("nix/gascity-main/base.json"))
            .expect("the main line must pin its base"),
    )
    .unwrap();
    let field = |name: &str| base[name].as_str().expect("base fields must be strings");
    assert!(
        regex::Regex::new(r"^[0-9a-f]{40}$")
            .unwrap()
            .is_match(field("rev"))
    );
    assert!(
        regex::Regex::new(r"^sha256-[A-Za-z0-9+/]{43}=$")
            .unwrap()
            .is_match(field("hash"))
    );
    let time = field("commitTime");
    assert!(
        regex::Regex::new(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$")
            .unwrap()
            .is_match(time)
    );
    assert_eq!(field("commitDate"), time[..10].replace('-', ""));
    assert!(
        regex::Regex::new(r"^\d+\.\d+\.\d+$")
            .unwrap()
            .is_match(field("nextPatch"))
    );
}

fn main_series_names() -> Vec<String> {
    fs::read_to_string(Path::new(ROOT).join("nix/gascity-main/series.txt"))
        .expect("the main line must list its series")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_main_series_names_each_patch_file_once() {
    let names = main_series_names();
    assert!(!names.is_empty(), "main must carry its patch series");
    let mut seen = std::collections::BTreeSet::new();
    let dir = Path::new(ROOT).join("nix/gascity-main");
    for name in &names {
        assert!(seen.insert(name.clone()), "{name} is listed twice");
        assert!(
            dir.join(format!("gascity-{name}.patch")).is_file(),
            "patch {name} is missing"
        );
    }
    for entry in fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(patch) = name
            .strip_prefix("gascity-")
            .and_then(|s| s.strip_suffix(".patch"))
        {
            assert!(seen.contains(patch), "patch {patch} is not listed");
        }
    }
}

#[test]
fn the_main_series_does_not_name_7497() {
    assert!(!main_series_names().iter().any(|name| name == "7497"));
}

#[test]
fn each_main_baseline_line_has_a_reason() {
    let baseline = fs::read_to_string(Path::new(ROOT).join("nix/gascity-main/test-baseline.txt"))
        .expect("main must have its own test baseline");
    for line in baseline
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        let (failure, reason) = line
            .split_once("  # ")
            .expect("each baseline entry needs a reason");
        // A class line names a package and a class the judge knows.
        let failure = failure.strip_prefix("class ").unwrap_or(failure);
        assert!(failure.starts_with("github.com/gastownhall/gascity/"));
        assert!(!reason.trim().is_empty(), "{failure} has no reason");
    }
}

#[test]
fn the_adr_on_the_main_line_is_found_by_its_title() {
    let found = fs::read_dir(Path::new(ROOT).join("docs/adr"))
        .unwrap()
        .filter_map(|entry| fs::read_to_string(entry.unwrap().path()).ok())
        .filter_map(|text| text.lines().next().map(str::to_lowercase))
        .any(|title| {
            title.starts_with("# ")
                && title.contains("carries a pinned gas city main line beside the release line")
        });
    assert!(
        found,
        "an ADR must name the pinned main line beside the release line in its title"
    );
}

fn series_names() -> Vec<String> {
    let path = Path::new(ROOT).join("nix/gascity-series.txt");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("nix/gascity-series.txt must list the patch series: {e}"))
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_series_names_each_patch_file_once() {
    let names = series_names();
    let mut seen = std::collections::BTreeSet::new();
    for name in &names {
        assert!(seen.insert(name.clone()), "{name} is listed twice");
        let file = Path::new(ROOT).join(format!("nix/gascity-{name}.patch"));
        assert!(
            file.is_file(),
            "{name} names nix/gascity-{name}.patch, which is missing"
        );
    }
    for entry in fs::read_dir(Path::new(ROOT).join("nix")).unwrap() {
        let file = entry.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(name) = file
            .strip_prefix("gascity-")
            .and_then(|rest| rest.strip_suffix(".patch"))
        {
            assert!(
                seen.contains(name),
                "{file} is not listed in nix/gascity-series.txt"
            );
        }
    }
}

#[test]
fn the_series_starts_with_7497() {
    assert_eq!(
        series_names().first().map(String::as_str),
        Some("7497"),
        "the series starts with the #7497 patch"
    );
}

#[test]
fn the_adr_is_found_by_its_title() {
    let found = fs::read_dir(Path::new(ROOT).join("docs/adr"))
        .unwrap()
        .filter_map(|entry| fs::read_to_string(entry.unwrap().path()).ok())
        .filter_map(|text| text.lines().next().map(str::to_lowercase))
        .any(|title| title.starts_with("# ") && title.contains("patch series"));
    assert!(
        found,
        "a record under docs/adr must name the patch series in its title line"
    );
}

fn judge_fixture(log: &str, baseline: &str, must_pass: &str) -> std::process::Output {
    let fixtures = Path::new(ROOT).join("tests/fixtures/gascity-series");
    std::process::Command::new("bash")
        .arg(Path::new(ROOT).join("nix/gascity-series.sh"))
        .arg("judge")
        .arg("--baseline")
        .arg(fixtures.join(baseline))
        .arg("--must-pass")
        .arg(fixtures.join(must_pass))
        .arg(fixtures.join(log))
        .output()
        .unwrap()
}

#[test]
fn judge_passes_a_log_whose_failures_are_all_in_the_baseline() {
    let output = judge_fixture("known-failure.json", "baseline.txt", "empty.txt");
    assert!(
        output.status.success(),
        "a recorded failure must pass judgment: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn judge_strips_a_reason_before_comparing() {
    let output = judge_fixture("known-failure.json", "baseline-reason.txt", "empty.txt");
    assert!(output.status.success(), "{output:?}");
}

fn judge_rejects(log: &str, baseline: &str, must_pass: &str, failure: &str) {
    let output = judge_fixture(log, baseline, must_pass);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(failure),
        "judgment must identify {failure}: {output:?}"
    );
}

#[test]
fn judge_fails_a_failure_the_baseline_lacks() {
    judge_rejects(
        "known-failure.json",
        "empty.txt",
        "empty.txt",
        "example.org/city/internal/fixture TestKnown",
    );
}

#[test]
fn judge_fails_a_must_pass_test_that_failed_though_in_the_baseline() {
    judge_rejects(
        "known-failure.json",
        "baseline.txt",
        "must-pass-test.txt",
        "must-pass failure: example.org/city/internal/fixture TestKnown",
    );
}

#[test]
fn judge_fails_a_must_pass_package_that_did_not_build() {
    judge_rejects(
        "build-failure.json",
        "package-baseline.txt",
        "must-pass-package.txt",
        "must-pass failure: example.org/city/internal/fixture",
    );
}

#[test]
fn judge_matches_a_subtest_to_its_test_entry() {
    judge_rejects(
        "subtest-failure.json",
        "subtest-baseline.txt",
        "must-pass-test.txt",
        "must-pass failure: example.org/city/internal/fixture TestKnown/subtest",
    );
}

#[test]
fn judge_fails_a_baseline_line_a_must_pass_entry_matches() {
    judge_rejects(
        "pass.json",
        "baseline-reason.txt",
        "must-pass-test.txt",
        "must-pass baseline entry: example.org/city/internal/fixture TestKnown",
    );
}

#[test]
fn judge_matches_test_and_package_boundaries_exactly() {
    let output = judge_fixture("known-failure.json", "baseline.txt", "must-pass-nearby.txt");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn judge_passes_failures_of_a_recorded_class_by_their_own_output() {
    // Under load the unchanged base refuses on the controller lock or times
    // out a status probe; a class line covers a failed test, or the parent of
    // a failed subtest, whose own output shows it.
    let output = judge_fixture("lock-refusal.json", "class-baseline.txt", "empty.txt");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn judge_fails_a_failure_outside_a_recorded_class() {
    // The class covers the refusal, not a test that failed for another reason
    // in the same package, nor a package the class does not name.
    judge_rejects(
        "lock-refusal-and-other.json",
        "class-baseline.txt",
        "empty.txt",
        "failing outside the baseline: example.org/city/internal/fixture TestOther",
    );
    judge_rejects(
        "lock-refusal.json",
        "class-other-package-baseline.txt",
        "empty.txt",
        "failing outside the baseline: example.org/city/internal/fixture TestRefused",
    );
}

#[test]
fn judge_fails_a_parent_whose_refusing_subtest_passed() {
    // Only a test that failed can be covered by its own output, and only a
    // failed subtest covers its parents. A passing subtest that printed the
    // refusal leaves its parent's unrelated failure outside the class.
    judge_rejects(
        "lock-refusal-in-passing-child.json",
        "class-baseline.txt",
        "empty.txt",
        "failing outside the baseline: example.org/city/internal/fixture TestGroup",
    );
}

#[test]
fn judge_fails_a_must_pass_test_a_recorded_class_covers() {
    judge_rejects(
        "lock-refusal.json",
        "class-baseline.txt",
        "must-pass-refused.txt",
        "must-pass failure: example.org/city/internal/fixture TestRefused",
    );
}

#[test]
fn judge_requires_a_test_result() {
    let output = judge_fixture("empty.txt", "empty.txt", "empty.txt");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}

#[test]
fn the_routine_knows_line_base_base_test_and_judge() {
    let output = std::process::Command::new("bash")
        .arg(Path::new(ROOT).join("nix/gascity-series.sh"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let usage = String::from_utf8_lossy(&output.stderr);
    for command in ["--line", "base", "base-test", "judge"] {
        assert!(
            usage.split_whitespace().any(|word| word == command),
            "usage lacks {command}: {usage}"
        );
    }
}

struct SeriesRoutine {
    temp: tempfile::TempDir,
}

impl SeriesRoutine {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("nix/gascity-main")).unwrap();
        fs::create_dir(root.join("bin")).unwrap();
        fs::copy(
            Path::new(ROOT).join("nix/gascity-series.sh"),
            root.join("nix/gascity-series.sh"),
        )
        .unwrap();
        for file in [
            "gascity-series.txt",
            "gascity-test-baseline.txt",
            "gascity-main/series.txt",
            "gascity-main/test-baseline.txt",
            "gascity-main/must-pass.txt",
        ] {
            fs::write(root.join("nix").join(file), "").unwrap();
        }
        fs::create_dir(root.join("source")).unwrap();
        fs::write(root.join("source/tree.txt"), "base\n").unwrap();
        fs::write(
            root.join("go.json"),
            fs::read(Path::new(ROOT).join("tests/fixtures/gascity-series/known-failure.json"))
                .unwrap(),
        )
        .unwrap();
        support::stand_in(
            &root.join("bin/nix"),
            r#"#!/bin/sh
set -eu
printf '%s\n' "$@" >> "$FIXTURE_ROOT/calls"
case "$1" in
  build) echo "$FIXTURE_ROOT/source" ;;
  flake) echo '{"hash":"sha256-fixture"}' ;;
  shell)
    pwd >> "$FIXTURE_ROOT/calls"
    cat tree.txt >> "$FIXTURE_ROOT/calls"
    cat "$FIXTURE_ROOT/go.json"
    exit "${FIXTURE_GO_STATUS:-1}" ;;
  *) exit 2 ;;
esac
"#,
        );
        Self { temp }
    }

    fn path(&self) -> &Path {
        self.temp.path()
    }

    fn run(&self, args: &[&str]) -> std::process::Output {
        std::process::Command::new("bash")
            .arg(self.path().join("nix/gascity-series.sh"))
            .args(args)
            .env(
                "PATH",
                std::env::join_paths(
                    std::iter::once(self.path().join("bin"))
                        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
                )
                .unwrap(),
            )
            .env("FIXTURE_ROOT", self.path())
            .env(
                "FIXTURE_GO_STATUS",
                fs::read_to_string(self.path().join("go.status"))
                    .unwrap_or_else(|_| "1".into())
                    .trim(),
            )
            .env("GIT_CONFIG_COUNT", "1")
            .env(
                "GIT_CONFIG_KEY_0",
                "url.file://".to_owned()
                    + self.path().join("upstream").to_str().unwrap()
                    + ".insteadOf",
            )
            .env(
                "GIT_CONFIG_VALUE_0",
                "https://github.com/gastownhall/gascity.git",
            )
            .env("TMPDIR", self.path())
            .output()
            .unwrap()
    }

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=Series fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_AUTHOR_DATE", "2026-11-20T23:30:00-02:00")
            .env("GIT_COMMITTER_DATE", "2026-11-20T23:30:00-02:00")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn checkout(&self) -> std::path::PathBuf {
        let checkout = self.path().join("checkout");
        let output = self.run(&["--line", "main", "checkout", checkout.to_str().unwrap()]);
        assert!(output.status.success(), "{output:?}");
        checkout
    }
}

#[test]
fn series_base_reports_the_commit_time_hash_and_next_semver_patch() {
    let routine = SeriesRoutine::new();
    let upstream = routine.path().join("upstream");
    fs::create_dir(&upstream).unwrap();
    routine.git(&upstream, &["init", "--quiet"]);
    routine.git(&upstream, &["commit", "--allow-empty", "-m", "Base"]);
    let base = routine.git(&upstream, &["rev-parse", "HEAD"]);
    routine.git(&upstream, &["tag", "v1.9.9"]);
    routine.git(&upstream, &["commit", "--allow-empty", "-m", "Later"]);
    routine.git(&upstream, &["tag", "v1.10.2"]);
    routine.git(&upstream, &["tag", "v2.0.0-rc.1"]);
    let output = routine.run(&["base", &base]);
    assert!(output.status.success(), "{output:?}");
    let values: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        values,
        serde_json::json!({
            "rev": base, "hash": "sha256-fixture", "commitTime": "2026-11-21T01:30:00Z",
            "commitDate": "20261121", "nextPatch": "1.10.3"
        })
    );
    let calls = fs::read_to_string(routine.path().join("calls")).unwrap();
    assert!(
        calls.contains(&format!("github:gastownhall/gascity/{base}")),
        "{calls}"
    );
    assert!(fs::read_dir(routine.path()).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("gascity-base.")
    }));
}

#[test]
fn series_checkout_preserves_executables_and_makes_store_sources_writable() {
    use std::os::unix::fs::PermissionsExt;

    let routine = SeriesRoutine::new();
    let script = routine.path().join("source/generate.sh");
    fs::write(&script, "#!/bin/sh\nprintf 'generated\\n'\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o555)).unwrap();
    fs::set_permissions(
        routine.path().join("source/tree.txt"),
        fs::Permissions::from_mode(0o444),
    )
    .unwrap();

    let checkout = routine.checkout();
    let output = std::process::Command::new(checkout.join("generate.sh")).output();
    assert!(
        output.is_ok(),
        "the source's executable script must run: {output:?}"
    );
    assert_eq!(output.unwrap().stdout, b"generated\n");
    for name in ["generate.sh", "tree.txt"] {
        let mode = fs::metadata(checkout.join(name))
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(mode & 0o200, 0, "{name} must be editable after checkout");
    }
    let mode = fs::metadata(checkout.join("tree.txt"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0, "ordinary source must stay non-executable");
}

#[test]
fn series_checkout_records_ignored_files_present_in_the_fetched_source() {
    let routine = SeriesRoutine::new();
    fs::write(routine.path().join("source/.gitignore"), "generated/\n").unwrap();
    fs::create_dir(routine.path().join("source/generated")).unwrap();
    fs::write(routine.path().join("source/generated/asset.txt"), "asset\n").unwrap();

    let checkout = routine.checkout();
    let files = routine.git(&checkout, &["ls-tree", "-r", "--name-only", "series-base"]);
    assert!(
        files.lines().any(|file| file == "generated/asset.txt"),
        "the base must include the fetched source's generated assets: {files}"
    );
}

#[test]
fn series_main_checkout_and_export_use_the_main_line() {
    let routine = SeriesRoutine::new();
    fs::write(routine.path().join("nix/gascity-line.txt"), "main\n").unwrap();
    let checkout = routine.path().join("checkout");
    let output = routine.run(&["checkout", checkout.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    let calls = fs::read_to_string(routine.path().join("calls")).unwrap();
    assert!(calls.contains("#gc-unwrapped-main.src"), "{calls}");
    fs::write(checkout.join("tree.txt"), "patched\n").unwrap();
    routine.git(&checkout, &["commit", "-am", "Change the tree"]);
    fs::write(
        routine.path().join("nix/gascity-main/series.txt"),
        "fixture\n",
    )
    .unwrap();
    let output = routine.run(&["export", checkout.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        routine
            .path()
            .join("nix/gascity-main/gascity-fixture.patch")
            .is_file()
    );
    assert!(!routine.path().join("nix/gascity-fixture.patch").exists());
    let reapplied = routine.path().join("reapplied");
    let output = routine.run(&["checkout", reapplied.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        fs::read_to_string(reapplied.join("tree.txt")).unwrap(),
        "patched\n"
    );
}

#[test]
fn series_base_test_uses_the_base_without_must_pass_and_cleans_its_worktree() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    fs::write(checkout.join("tree.txt"), "patched\n").unwrap();
    routine.git(&checkout, &["commit", "-am", "Change the tree"]);
    let head = routine.git(&checkout, &["rev-parse", "HEAD"]);
    fs::write(checkout.join("tree.txt"), "dirty\n").unwrap();
    for file in ["test-baseline.txt", "must-pass.txt"] {
        fs::copy(
            Path::new(ROOT).join("tests/fixtures/gascity-series/baseline.txt"),
            routine.path().join("nix/gascity-main").join(file),
        )
        .unwrap();
    }
    let output = routine.run(&["--line", "main", "base-test", checkout.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    let calls = fs::read_to_string(routine.path().join("calls")).unwrap();
    assert!(calls.contains("#gascity-go-main"), "{calls}");
    assert!(calls.contains("\nbase\n"), "{calls}");
    assert_eq!(routine.git(&checkout, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        fs::read_to_string(checkout.join("tree.txt")).unwrap(),
        "dirty\n"
    );
    assert_eq!(
        routine
            .git(&checkout, &["worktree", "list", "--porcelain"])
            .matches("worktree ")
            .count(),
        1
    );
    let output = routine.run(&["--line", "main", "test", checkout.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("must-pass failure: example.org/city/internal/fixture TestKnown"),
        "{output:?}"
    );
}

#[test]
fn series_base_test_reports_new_failures_and_cleans_up_after_failure() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    let output = routine.run(&["--line", "main", "base-test", checkout.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("example.org/city/internal/fixture TestKnown"),
        "{output:?}"
    );
    assert_eq!(
        routine
            .git(&checkout, &["worktree", "list", "--porcelain"])
            .matches("worktree ")
            .count(),
        1
    );
}

#[test]
fn series_explicit_release_overrides_the_selected_main_line() {
    let routine = SeriesRoutine::new();
    fs::write(routine.path().join("nix/gascity-line.txt"), "main\n").unwrap();
    let checkout = routine.path().join("checkout");
    let output = routine.run(&["--line", "release", "checkout", checkout.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    fs::write(
        routine.path().join("go.json"),
        fs::read(Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json")).unwrap(),
    )
    .unwrap();
    let output = routine.run(&["--line", "release", "test", checkout.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    let calls = fs::read_to_string(routine.path().join("calls")).unwrap();
    for attr in ["#gc-unwrapped-release.src", "#gascity-go-release"] {
        assert!(calls.contains(attr), "{calls}");
    }
}

#[test]
fn series_rejects_an_aborted_suite_even_after_a_passing_result() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    fs::write(
        routine.path().join("go.json"),
        fs::read(Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json")).unwrap(),
    )
    .unwrap();
    fs::write(routine.path().join("go.status"), "2").unwrap();
    let output = routine.run(&["--line", "main", "test", checkout.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}

#[test]
fn series_suites_keep_the_shell_when_bd_is_removed_from_path() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let routine = SeriesRoutine::new();
    let bin = routine.path().join("bin");
    // Model the supervisor's merged tool directory, with both bd and sh.
    let shell = std::process::Command::new("sh")
        .args(["-c", "command -v sh"])
        .output()
        .unwrap();
    let shell = String::from_utf8(shell.stdout).unwrap();
    symlink(shell.trim(), bin.join("sh")).unwrap();
    fs::write(bin.join("bd"), "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(bin.join("bd"), fs::Permissions::from_mode(0o755)).unwrap();
    let checkout = routine.checkout();
    // Inspect the actual suite environment at the Nix boundary. A suite test
    // removes every bd directory, so no such directory may also contain sh.
    support::stand_in(
        &bin.join("nix"),
        r#"#!/bin/sh
set -eu
[ "$1" = shell ]
original_ifs=$IFS
IFS=:
for dir in $PATH; do
  if [ -x "$dir/bd" ] && [ -x "$dir/sh" ]; then
    echo 'bd and sh still share a PATH directory' >&2
    exit 2
  fi
done
IFS=$original_ifs
command -v bd >/dev/null
sh -c ':'
cat "$FIXTURE_ROOT/go.json"
"#,
    );
    fs::copy(
        Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json"),
        routine.path().join("go.json"),
    )
    .unwrap();
    for line in ["release", "main"] {
        for verb in ["base-test", "test"] {
            let output = routine.run(&["--line", line, verb, checkout.to_str().unwrap()]);
            assert!(output.status.success(), "{line} {verb}: {output:?}");
        }
    }
}

#[test]
fn series_suites_bound_whole_packages_at_sixty_minutes() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    fs::copy(
        Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json"),
        routine.path().join("go.json"),
    )
    .unwrap();
    support::stand_in(
        &routine.path().join("bin/nix"),
        r#"#!/bin/sh
set -eu
previous=
bounded=false
for arg do
  if [ "$previous" = -timeout ] && [ "$arg" = 60m ]; then bounded=true; fi
  previous=$arg
done
if [ "$bounded" != true ]; then
  echo 'whole-package suite command omits -timeout 60m' >&2
  exit 2
fi
cat "$FIXTURE_ROOT/go.json"
"#,
    );
    for line in ["release", "main"] {
        for verb in ["base-test", "test"] {
            let output = routine.run(&["--line", line, verb, checkout.to_str().unwrap()]);
            assert!(output.status.success(), "{line} {verb}: {output:?}");
        }
    }
}

#[test]
fn series_suites_split_build_and_test_temporaries_and_clean_up() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    fs::write(
        routine.path().join("runtime-test"),
        r#"set -eu
test "${GOTMPDIR+set}" != set
test "$(dirname "$TMPDIR")" = /tmp
touch "$TMPDIR/runtime-leftover"
printf 'runtime\n' >> "$FIXTURE_ROOT/runtime-calls"
"#,
    )
    .unwrap();
    support::stand_in(
        &routine.path().join("bin/nix"),
        r#"#!/bin/sh
set -eu
[ "$1" = shell ]
test -n "${GOTMPDIR:-}" && test -n "${TMPDIR:-}"
test -d "$GOTMPDIR" && test -d "$TMPDIR"
test "$(dirname "$GOTMPDIR")" = "$FIXTURE_ROOT"
test "$(dirname "$TMPDIR")" = /tmp
test "$GOTMPDIR" != "$TMPDIR"
printf '%s\n%s\n' "$GOTMPDIR" "$TMPDIR" > "$FIXTURE_ROOT/temporary-paths"
touch "$GOTMPDIR/go-build-leftover" "$TMPDIR/test-leftover"
test_exec=
previous=
for arg do
  if [ "$previous" = -exec ]; then test_exec=$arg; fi
  previous=$arg
done
# Go splits -exec into words before prepending it to each test binary.
$test_exec sh "$FIXTURE_ROOT/runtime-test"
cat "$FIXTURE_ROOT/go.json"
exit "$(cat "$FIXTURE_ROOT/go.status")"
"#,
    );
    fs::copy(
        Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json"),
        routine.path().join("go.json"),
    )
    .unwrap();
    for line in ["release", "main"] {
        for verb in ["base-test", "test"] {
            for status in ["0", "2"] {
                fs::write(routine.path().join("go.status"), status).unwrap();
                let output = routine.run(&["--line", line, verb, checkout.to_str().unwrap()]);
                assert_eq!(
                    output.status.success(),
                    status == "0",
                    "{line} {verb} status {status}: {output:?}"
                );
                let paths = fs::read_to_string(routine.path().join("temporary-paths"))
                    .expect("suite must reach Go with build files on disk and test files in /tmp");
                for path in paths.lines() {
                    assert!(
                        !Path::new(path).exists(),
                        "temporary files remain at {path}"
                    );
                }
            }
        }
    }
    assert_eq!(
        fs::read_to_string(routine.path().join("runtime-calls"))
            .unwrap()
            .lines()
            .count(),
        8,
        "each suite must launch its test binary with local runtime temporaries"
    );
}

#[test]
fn delivery_gives_the_weekly_rebase_its_procedure() {
    let delivery = fs::read_to_string(Path::new(ROOT).join("docs/delivery.md")).unwrap();
    let start = delivery
        .lines()
        .position(|line| line.starts_with('#') && line.contains("The weekly rebase"))
        .expect("docs/delivery.md has no heading `The weekly rebase`");
    let section: String = delivery
        .lines()
        .skip(start + 1)
        .take_while(|line| !line.starts_with("## "))
        .collect::<Vec<_>>()
        .join("\n");
    // The section names each routine verb and each rule the weekly rebase turns on.
    for entry in [
        "nix/gascity-series.sh",
        "base-test",
        "checkout --line main",
        "test --line main",
        "nix/gascity-main/",
        "deps.env",
        "go.mod",
        "R2",
        "1.2 times",
        "gc-main-lane",
        "liaison",
        "Readings, deploys and lane changes",
    ] {
        assert!(
            section.contains(entry),
            "The weekly rebase in docs/delivery.md omits {entry}"
        );
    }
}

/// The words a session and a deploying hand are given for the outbound check
/// name what the programs read and print.
#[test]
fn the_outbound_check_s_words_name_what_the_programs_use() {
    let document = |path: &str| fs::read_to_string(Path::new(ROOT).join(path)).unwrap();
    let record = fs::read_dir(Path::new(ROOT).join("docs/adr"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .find(|name| name.contains("passes-the-project-s-own-check"))
        .expect("no record of the outbound check");
    let record = document(&format!("docs/adr/{record}"));
    let delivery = document("docs/delivery.md");
    for name in [
        "/etc/weforge/github-send",
        "/var/lib/weforge-github-send",
        "weforge-github-send",
        weforge_method::github_send::TIMEOUT_VARIABLE,
    ] {
        for (from, text) in [("the record", &record), ("the guide", &delivery)] {
            assert!(text.contains(name), "{from} omits {name}");
        }
    }
    for path in [
        "agents/hand/prompt.template.md",
        "template-fragments/weforge-method-mayor.template.md",
        "assets/workflows/publish/propose.md",
        "assets/workflows/publish/merge.md",
    ] {
        assert_eq!(
            document(path).matches("outbound-check").count(),
            1,
            "{path} says what to do at the refusal once"
        );
    }
}
