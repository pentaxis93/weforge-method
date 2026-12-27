//! The reusable Mayor fragment carries the pack's coordination contract.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

#[path = "support/stand_in.rs"]
mod stand_in;

use stand_in::stand_in;

fn read_fragment() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("template-fragments/weforge-method-mayor.template.md");
    assert!(path.is_file(), "the Mayor's fragment is missing");
    fs::read_to_string(path).unwrap()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_fragment_is_a_named_template() {
    let text = read_fragment();
    let text = text.trim();
    assert!(text.starts_with("{{ define \"weforge-method-mayor\" -}}"));
    assert!(text.ends_with("{{- end }}"));
}

#[test]
fn the_fragment_names_the_mayors_duties() {
    let text = squash(&read_fragment());
    // Ignore the global city selector when checking command names.
    let commands = text.replace("gc --city <city>", "gc");
    for duty in [
        "continuation formula",
        "mail",
        "lines",
        "priority order",
        "city's scope",
        "topology",
        "predecessor",
        "unslung",
        "running",
        "start",
        "prime",
        "briefing",
        "no state of your own",
        "register",
        "before slinging",
        "friction notes",
        "Write no code",
        "No parent or blocking edge",
        "position header",
        "open proposals first",
        "escalate",
        "three doors",
        "lazy consensus",
        "72 hours",
        "deadline",
        "acknowledged_at",
        "closed_by=mayor",
        "Passed by lazy consensus",
        "waits",
        "never a rubber stamp",
        "--notify",
        "mark-read",
    ] {
        assert!(commands.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn capacity_follows_the_phase_duties() {
    let text = read_fragment();
    let phases = text
        .split_once("### The feature and its phase beads")
        .expect("missing the phase duties")
        .1;
    assert!(
        phases
            .split("\n### ")
            .nth(1)
            .is_some_and(|section| section.starts_with("Capacity\n")),
        "Capacity must follow the phase duties"
    );
}

#[test]
fn the_record_comes_first() {
    let text = read_fragment();
    let record = text.split_once("### Record first\n").unwrap().1;
    let record = squash(record.split("\n### ").next().unwrap()).to_lowercase();
    for source in [
        "meters read out",
        "stores",
        "lines",
        "every open feature with phase beads",
        "priority order",
    ] {
        assert!(record.contains(source), "missing {source:?}");
    }
}

/// The Capacity section gives its paragraph on premium models and its swap to
/// the city's table and the route's assignment. This names only what is
/// retired, so a revision of the words that replace them breaks nothing.
#[test]
fn capacity_gives_way_to_the_table_and_the_assignment() {
    let text = read_fragment();
    let capacity = text
        .split_once("### Capacity\n")
        .expect("missing the Capacity section")
        .1;
    let capacity = squash(capacity.split("\n### ").next().unwrap()).to_lowercase();
    for retired in ["no convoy role runs on a premium model", "- **swap:**"] {
        assert!(!capacity.contains(retired), "retains {retired:?}");
    }
}

const OPENING: &str = "rendered: opening";
const CLOSING: &str = "rendered: closing";
const CALL: &str = "{{ template \"weforge-method-mayor\" . }}";

/// Gas City's own renderer parses and runs the fragment with the pack's other
/// fragments, in a scratch city of its own: `gc prime --strict` leaves the
/// prompt unexpanded on an action it cannot parse, a block it cannot close, a
/// template no fragment defines, or a call that errors when it runs. The check
/// reads no word of the fragment, so a revision of its words cannot break it.
#[test]
fn the_fragment_renders_with_the_packs_other_fragments() {
    let fragments = Path::new(env!("CARGO_MANIFEST_DIR")).join("template-fragments");
    let city = tempfile::tempdir().unwrap();
    let root = city.path().join("city");
    let agent = root.join("agents/mayor");
    let copies = root.join("template-fragments");
    fs::create_dir_all(&agent).unwrap();
    fs::create_dir_all(&copies).unwrap();
    fs::write(
        root.join("pack.toml"),
        "[pack]\nname = \"fixture\"\nschema = 2\n",
    )
    .unwrap();
    fs::write(root.join("city.toml"), "[workspace]\nname = \"fixture\"\n").unwrap();
    fs::write(agent.join("agent.toml"), "scope = \"city\"\n").unwrap();
    fs::write(
        agent.join("prompt.template.md"),
        format!("{OPENING}\n{CALL}\n{CLOSING}\n"),
    )
    .unwrap();
    for entry in fs::read_dir(fragments).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.ends_with(".template.md") {
            fs::copy(&path, copies.join(&name)).unwrap();
        }
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let out = std::process::Command::new("gc")
        .arg("--city")
        .arg(&root)
        .args(["prime", "--strict", "mayor"])
        .env_clear()
        .env("PATH", &path)
        .env("HOME", city.path())
        .env("GC_HOME", city.path().join("gc"))
        .output();
    let out = match out {
        Ok(out) => out,
        // The package's check (`nix flake check`) provides gc and builds in a
        // sandbox that names itself, so there a missing gc fails the check. A
        // run elsewhere without gc cannot render, and says so.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            assert!(
                std::env::var_os("NIX_BUILD_TOP").is_none(),
                "the package's check has no gc to render the fragment"
            );
            eprintln!("skipped: no gc on PATH to render the fragment");
            return;
        }
        Err(error) => panic!("gc did not run: {error}"),
    };
    // `gc prime --strict` exits 0 when a template fails and prints the prompt
    // unexpanded, markers and all, so the render is read from what it prints:
    // the call is gone from the prompt only if the whole template ran.
    let printed = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success()
            && printed.starts_with(OPENING)
            && printed.trim_end().ends_with(CLOSING)
            && !printed.contains(CALL),
        "gc cannot render the fragment: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_fragment_names_no_provider_model_or_figure() {
    let text = read_fragment();
    let names = Regex::new(r"(?i)\b(?:Claude|Codex|Fable|Sonnet|Opus|Sol|95)\b").unwrap();
    assert!(
        !names.is_match(&text),
        "names a provider, model or target figure"
    );
}

#[test]
fn the_briefing_opens_with_the_card() {
    let text = read_fragment();
    let briefing = text.split_once("### The briefing\n").unwrap().1;
    let briefing = squash(briefing.split("\n### ").next().unwrap());
    let heading = briefing
        .find("Capacity · <the card's time>")
        .expect("missing the card's heading");
    let room = briefing
        .find("Room")
        .expect("missing the Mayor's Room line");
    let output = briefing
        .find("program's output")
        .expect("missing the program's output");
    let position = briefing
        .find("position header")
        .expect("missing the position header");
    assert!(heading < room && room < output && output < position);
    for rule in [
        "opens with the card",
        "Mayor writes",
        "lines in flight",
        "prints from `Next` down",
        "`Room next: <pool>, <why> · brainstorm: <yes or no>, <why>`",
        "next: no pool",
        "given again",
        "in a reply",
        "a line's stage",
        "a meter's room",
        "a route",
        "has changed",
        "whenever the operator asks",
    ] {
        assert!(briefing.contains(rule), "missing {rule:?}");
    }
}

/// Ready work is started, not kept back: a piece that should wait has a wait
/// recorded on it, and the program reads it there.
#[test]
fn the_fragment_records_every_wait_and_holds_nothing() {
    let text = squash(&read_fragment());
    for name in [
        "gc weforge-method wait",
        "weforge.wait.for",
        "Merged as",
        "Fix batch: ",
    ] {
        assert!(text.contains(name), "missing {name:?}");
    }
    assert!(
        !text.contains("weforge.capacity.hold"),
        "the fragment names a hold"
    );
}

#[test]
fn nothing_assumes_a_slot() {
    let text = squash(&read_fragment()).to_lowercase();
    for retired in [
        "the change in the slot",
        "focus slot",
        "at p1 in priority order",
    ] {
        assert!(!text.contains(retired), "retains {retired:?}");
    }
}

#[test]
fn the_fragment_requires_one_chain() {
    let text = squash(&read_fragment());
    assert!(text.contains(
        "A part's blocking edges must form one chain, each task blocked by the one before it alone, since the stacked worktree joins nothing; check the edge shape before the sling."
    ));
}

#[test]
fn the_fragment_mails_no_one_but_a_session_that_must_act() {
    let text = squash(&read_fragment());
    for forbidden in [
        "mail send human",
        "mail to `human`",
        "brief the operator by mail",
    ] {
        assert!(!text.contains(forbidden), "contains {forbidden:?}");
    }
    assert!(text.contains("never to `human`"));
}

#[test]
fn the_fragment_cites_the_loop_skill_and_no_radicle_id() {
    let text = read_fragment();
    assert!(text.contains("`weforge-method.loop`"));
    assert!(!text.contains("rad:z"));
    assert!(!text.contains("CONTRIBUTING"));
}

#[test]
fn the_fragment_points_at_the_design_desk_and_its_waits() {
    let text = squash(&read_fragment());
    for pointer in ["weforge-method.design-desk", "weforge.wait.on", "pinch"] {
        assert!(text.contains(pointer), "missing {pointer:?}");
    }
}

#[test]
fn the_continuation_is_the_citys_to_name() {
    let text = squash(&read_fragment());
    for methodology in ["build-from-convoy", "superpowers-build", "superpowers."] {
        assert!(!text.contains(methodology), "names {methodology:?}");
    }
}

#[test]
fn the_mayor_closes_a_completed_change_and_recommends_the_next() {
    let text = squash(&read_fragment());
    for duty in [
        "every part listed in the feature's brief is closed",
        "completion condition",
        "recorded merges",
        "close the epic",
        "with that evidence",
        "recommend the next feature",
        "briefing",
    ] {
        assert!(text.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn the_fragment_keeps_forge_operations_behind_the_contract() {
    let text = read_fragment();
    assert!(!text.contains("assets/scripts/forge"));
    let forbidden = Regex::new(r"\b(?:rad|gh)\s|refs/|git push").unwrap();
    // The contract's own verb names the ref it pushes.
    let contract = text.replace("push-ref refs/heads/<slug>", "push-ref");
    assert!(!forbidden.is_match(&contract));
    assert!(!text.contains("gascity-pilot"));
    let ids = Regex::new(r"\b(?:wf|wc)-[a-z0-9]+\b").unwrap();
    assert!(!ids.is_match(&text));
}

/// The section on hands, from its heading to the next.
#[test]
fn the_fragment_closes_an_epics_issues_through_the_contract() {
    let text = squash(&read_fragment());
    for required in [
        "close-issue <issue> --solved --slug <slug> --proposal <id>",
        "`--in <repository>`",
    ] {
        assert!(text.contains(required), "missing {required:?}");
    }
}

fn hands_section(text: &str) -> &str {
    let section = text
        .split_once("### Hands and work that stops")
        .expect("missing the section on hands")
        .1;
    section.split("\n### ").next().unwrap()
}

#[test]
fn the_fragment_renders_the_charge_record_from_its_one_source_and_no_metadata() {
    let text = read_fragment();
    let section = hands_section(&text);
    assert_eq!(
        section
            .matches(r#"{{ template "weforge-method-charge-record" . }}"#)
            .count(),
        1,
        "the section on hands renders the charge's record once, from its one source"
    );
    // The sweep reads a hand from its bead's assignment, so the charge is a
    // record and an assignment and nothing more is written on the bead.
    assert!(
        !text.contains("weforge.charge"),
        "the fragment names the charge's metadata"
    );
    assert!(
        !squash(&text).contains("the charge's metadata"),
        "the fragment names the charge's metadata"
    );
}

#[test]
fn the_fragment_carries_the_closure() {
    let text = squash(&read_fragment());
    for phrase in [
        // A hand's merge ends with the close, and work that will never merge
        // is discarded on a recorded decision.
        "The form for merging a hand's branch ends with `gc weforge-method close hand`.",
        "Work that will never merge is discarded on your decision, recorded on the bead in your words, and then with `--discard`.",
        // A part's closure: publish's, and whoever closes the last task's.
        "Publish closes a merged part's convoy and the part.",
        "Whoever closes the last task of a part left open, its merge recorded on it as `weforge.close.merged_commit`, closes the part with `Merged as <commit>`.",
        // The factory is its owner's to upgrade, and what waits says so.
        "The installed factory is upgraded at its owner's command.",
        "A `weforge-upgrade` waiting task in your scope says that an upgrade waits",
        // What a removed rig and a closing epic need.
        "After `gc rig remove`, run `gc weforge-method close sweep`.",
        "Before a feature's epic closes, `gc doctor --check weforge-method:left-behind` reports nothing of the feature",
    ] {
        assert!(text.contains(phrase), "missing {phrase:?}");
    }
    assert!(
        !text.contains(
            "publish closes the part after a confirmed merge and after all of its tasks have closed"
        ),
        "the old sentence on task closure and part closure stands"
    );
    assert!(
        !text.contains("assembl"),
        "the fragment still describes an assembly that publish no longer makes"
    );
    // The closure is written once, where the closer reads it.
    for once in [
        "gc weforge-method close sweep",
        "weforge-method:left-behind",
        "`Merged as <commit>`",
    ] {
        assert_eq!(
            text.matches(once).count(),
            1,
            "{once:?} is not written once"
        );
    }
}

#[test]
fn the_fragment_no_longer_moves_the_pin() {
    let text = squash(&read_fragment());
    let moves = Regex::new(
        r"(?i)\b(move|moves|bump|bumps|advance|advances|update|updates|change|changes|set|sets)\s+(the|its|your)\s+(city's\s+)?pins?\b",
    )
    .unwrap();
    assert!(
        !moves.is_match(&text),
        "the fragment tells the Mayor to move the pin: {:?}",
        moves.find(&text).map(|m| m.as_str())
    );
}

#[test]
fn a_change_opens_at_its_brief_with_its_phase_beads() {
    let text = read_fragment();
    let phases = text
        .split_once("### The feature and its phase beads\n")
        .unwrap()
        .1;
    let phases = squash(phases.split("\n### ").next().unwrap()).to_lowercase();
    for rule in [
        "the mayor makes a feature's epic and phase beads when its handover brief is written",
        "each blocked by the one before",
        "in the order brainstorm, plan, build.",
    ] {
        assert!(phases.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn who_sets_each_phase_bead_in_progress() {
    let text = read_fragment();
    let phases = text
        .split_once("### The feature and its phase beads\n")
        .unwrap()
        .1;
    let phases = squash(phases.split("\n### ").next().unwrap()).to_lowercase();
    for rule in [
        "a phase bead goes to in progress when its work starts",
        "the brainstorm's and the plan's by their hand, on its charge",
        "the build's by the mayor at the first part's sling or its first hand's charge",
    ] {
        assert!(phases.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn the_fragment_leaves_upstream_mechanics_to_upstream() {
    let text = squash(&read_fragment());
    for retired in [
        "convoy create",
        "convoy add",
        "bd --rig <rig> create",
        "dep add",
        "--var artifact_root",
        "docs/superpowers/builds/",
        "gc.build.requirements.v1",
        "gc.build.plan.v1",
        "gc.build.decomposition.v1",
        "ready --json",
        "list --label",
        "Always pass `--city",
        "orphan sweep",
        "lease recovery",
    ] {
        assert!(!text.contains(retired), "retains {retired:?}");
    }
    let commands = text.replace("gc --city <city>", "gc");
    assert!(!commands.contains("convoy --rig <rig> create"));
    assert!(!commands.contains("convoy --rig <rig> add"));
    assert!(!commands.contains("bd create"));
}

#[test]
fn the_fragment_keeps_relationships_and_observations_in_their_scope() {
    let text = squash(&read_fragment());
    for rule in [
        "slug",
        "parts",
        "No parent or blocking edge",
        "across scopes",
        "Order between parts is yours",
        "rig work in that rig",
        "city coordination",
        "repositories outside the rigs in the city scope",
        "Name what you filed in your next briefing before slinging it",
        "Public text, including mail, names each feature by its slug",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn the_fragment_names_who_closes_each_phase() {
    let text = squash(&read_fragment()).to_lowercase();
    for rule in [
        "epic and phase beads",
        "nothing of a feature is slung while its plan bead is open",
        "brainstorm",
        "approved spec",
        "brainstorm's session",
        "rewrites the epic's brief from the spec",
        "approved plan merged",
        "every part's beads made",
        "mayor",
        "plan's review passes",
        "build",
        "every part that carries the slug is closed in every scope",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn the_fragment_hands_off_at_a_seam_and_records_the_context_trial() {
    let text = squash(&read_fragment()).to_lowercase();
    for rule in [
        "seam",
        "nothing is in the mayor's own hands for any feature",
        "a build running in the city",
        "first line",
        "handoff is due",
        "next seam",
        "second",
        "overdue",
        "nothing of its own is half-done",
        "nothing forces",
        "never comes between a person's message and your reply to it",
        "whatever is not yet a record becomes one",
        "stores hold the position, the claims, the proposals and the decisions",
        "gc handoff",
        "only what is in motion and where its record is",
        "memory",
        "the why",
        "read the stores, read the note, give the briefing",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn the_strategy_section_is_rendered_only_when_a_pack_defines_the_tool() {
    let text = read_fragment();
    let opening = "{{- $tool := templateFirst . \"strategy-tool\" }}\n{{- if $tool }}";
    let (before, conditional) = text
        .split_once(opening)
        .expect("missing the strategy-tool conditional");
    assert!(before.contains("### The handoff\n"));
    assert!(before.ends_with("reads the stores again.\n"));
    let (strategy, _) = conditional
        .split_once("\n{{- end }}\n\n### The briefing\n")
        .expect("the strategy conditional must end before The briefing");
    assert!(strategy.starts_with("\n\n### The operator's strategy tool\n"));
    assert!(strategy.lines().any(|line| line == "{{ $tool }}"));
    assert_eq!(strategy.matches("\n### ").count(), 1);
    assert_eq!(text.matches(opening).count(), 1);
}

fn read_strategy_section() -> String {
    let text = read_fragment();
    text.split_once("### The operator's strategy tool\n")
        .expect("missing the strategy section")
        .1
        .split_once("\n{{- end }}\n\n### The briefing\n")
        .expect("missing the end of the strategy section")
        .0
        .to_owned()
}

#[test]
fn the_section_names_every_strategy_hook() {
    let text = read_strategy_section();
    let hooks: Vec<_> = text
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            let cells: Vec<_> = line.split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 4, "a hook needs its name and city event");
            (cells[1], cells[2])
        })
        .collect();
    assert_eq!(
        hooks,
        [
            (
                "`feature-opened`",
                "The Mayor made a feature's epic and its phase beads"
            ),
            ("`spec-approved`", "A brainstorm ended at its approved spec"),
            (
                "`plan-approved`",
                "A plan was approved and its parts' beads made"
            ),
            ("`decision`", "A call was made that binds later work"),
            (
                "`course-changed`",
                "Something the plans did not foresee stopped, reordered, deferred or dropped a feature"
            ),
            (
                "`feature-closed`",
                "A feature was closed against its completion condition"
            ),
            (
                "`position`",
                "A line moved from one stage of the pipeline to another"
            ),
        ]
    );
}

#[test]
fn the_section_runs_the_command_at_every_seam() {
    let text = squash(&read_strategy_section());
    for rule in [
        "The stores stay the record of what happened",
        "The tool holds what the operator makes of it",
        "each by the tool's own instructions for it",
        "which the words above say how to find",
        "You interpret nothing of the tool for yourself",
        "Where its instructions say nothing of a strategy hook, there is nothing to do",
        "At every seam, run `gc weforge-method strategy owed`",
        "record is not begun, begin it with `gc weforge-method strategy start`",
        "Serve each strategy hook it lists and read the result back",
        "gc weforge-method strategy served --through <the listing's through time>",
        "<key>...`, naming the keys you served",
        "Which decisions and course changes are consequential is yours to judge",
        "the same call passes over the rest",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn the_section_serves_change_opened_in_both_states() {
    let text = squash(&read_strategy_section());
    for rule in [
        "A feature that began in the tool is served `feature-opened` as you open it",
        "read its source in the tool and carry it into the epic's brief",
        "have the tool note that the feature was taken",
        "one you opened while the tool was out of reach",
        "has its epic already",
        "give the tool the feature as the epic has it",
        "carry into the brief whatever the tool held of it",
        "Either way the brief must stand on its own",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
    for concept in ["began here", "conversation", "with the operator"] {
        assert!(text.contains(concept), "missing {concept:?}");
    }
}

#[test]
fn the_section_lets_a_hand_read_it_with_gc_prime_mayor() {
    let text = squash(&read_strategy_section());
    for rule in [
        "How you serve is yours to choose",
        "A subagent of your own spares your context",
        "reaches only what your session reaches",
        "A hand is a session of its own, for when yours cannot reach the tool",
        "record its charge on the standing bead",
        "have it read this section with `gc prime mayor`",
        "a hand's prompt does not hold it",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn a_hand_s_serving_is_recorded_and_the_hand_closed() {
    let text = squash(&read_strategy_section());
    for rule in [
        "The charge, the hand's notes and its closing mail name features by slug and strategy hooks by name",
        "hold nothing of the tool: no word of its content and no identifier of its own",
        "On the hand's closing mail, record what it served with `gc weforge-method strategy served <key>...`, with no `--through`",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
    assert!(
        text.contains("`gc weforge-method close hand`"),
        "the section must name the command that closes a hand"
    );
    assert!(
        !text.contains("the charge's keys"),
        "the close of a hand has no charge metadata left to remove"
    );
}

#[test]
fn the_tool_is_given_slugs_and_hook_names_never_a_store_id() {
    let text = squash(&read_strategy_section());
    assert!(text.contains(
        "Give the tool features by slug and strategy hooks by name, never a key or a store ID"
    ));
}

#[test]
fn the_city_never_waits_for_the_tool() {
    let text = squash(&read_strategy_section());
    for rule in [
        "The city never waits for the tool",
        "If it cannot be reached, open the feature from what the operator said",
        "record nothing as served",
        "say once in the briefing that the tool is out of reach and what is owed, and go on",
        "The command lists the same strategy hooks at the next seam",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn nothing_the_tool_holds_is_copied_into_the_city_s_scope() {
    let text = squash(&read_strategy_section());
    assert!(
        text.contains("Nothing the tool holds is copied into the city's scope, which is public")
    );
}

#[test]
fn the_section_names_no_tool() {
    let text = read_strategy_section();
    assert!(text.contains("The operator"));
    let entry_detail = Regex::new(r"(?i)://|\bmcp\b|(?:^|\s)/").unwrap();
    assert!(
        !entry_detail.is_match(&text),
        "the entry owns tool access details"
    );
    let names = Regex::new(r"(?i)\b(?:Claude|Codex|Fable|Sonnet|Opus|Sol|95)\b").unwrap();
    assert!(
        !names.is_match(&text),
        "names a provider, model or target figure"
    );
    let text = text.to_lowercase();
    for name in ["pentaxis93", "babbie", "tmux", "pane", "claude", "codex"] {
        assert!(!text.contains(name), "names {name:?}");
    }
    let private_path = Regex::new(r"/(?:var/home|home|users)/").unwrap();
    assert!(!private_path.is_match(&text));
}

#[test]
fn the_fragment_records_before_briefing_or_acting() {
    let text = squash(&read_fragment()).to_lowercase();
    for rule in [
        "record first",
        "briefing is the stores and the meters read out",
        "nothing enters it that is not a record first, or a meter as the card reads it",
        "a decision the operator gives the mayor",
        "on the bead it concerns",
        "before the mayor acts on it",
        "proposal's bead before the mayor closes it",
        "a session that was not in the conversation can read what binds the city",
        "never the conversation",
        "holds no work that is running",
        "mayor's own calls",
        "comment on the feature's epic when made",
        "with its reason",
        "private rig's record is written in that rig's scope",
        "city's scope says of it the slug, the rig and the state",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn the_fragment_states_the_mayors_posture_and_upstream_boundary() {
    let text = squash(&read_fragment()).to_lowercase();
    for rule in [
        "what the plans did not foresee",
        "decide, act on and record with its reason",
        "the operator owns what the city is to achieve and why",
        "a real trade-off of values, what the project is, a public commitment in their name, a cost",
        "the mayor owns how and when",
        "the order of the work along the route the operator set",
        "nothing else waits for the operator, because an approval is never a gate",
        "reaches them as a proposal",
        "a session someone is attached to is not a present operator",
        "no formal approvals but the checkpoints",
        "the mayor posts upstream filings",
        "without the operator reading them first",
        "one contribution is open to a project at a time",
        "commits the operator, takes a position for them or touches anything private, goes to the operator first",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
    assert!(
        !text.contains("a proposal through the three doors, a public commitment"),
        "a proposal is not among the decisions that are the operator's"
    );
}

#[test]
fn the_fragment_names_no_person_device_or_pane() {
    let text = read_fragment().to_lowercase();
    assert!(text.contains("the operator"));
    for name in ["pentaxis93", "babbie", "tmux", "pane", "claude", "codex"] {
        assert!(!text.contains(name), "names {name:?}");
    }
    let private_path = Regex::new(r"/(?:var/home|home|users)/").unwrap();
    assert!(!private_path.is_match(&text));
}

#[test]
fn the_ping_files_are_the_settings_file_s() {
    let text = squash(&read_fragment());
    assert!(
        !text.contains("/run/secrets"),
        "names a machine's secrets path"
    );
    assert!(text.contains("`weforge.toml`"), "names no settings file");
}

#[test]
fn the_fragment_has_no_first_week_rule() {
    assert!(
        !squash(&read_fragment())
            .to_lowercase()
            .contains("first week")
    );
}

/// The text of one section, up to the next heading, squashed.
fn section(text: &str, heading: &str) -> String {
    let after = text
        .split_once(&format!("### {heading}\n"))
        .unwrap_or_else(|| panic!("missing the section {heading:?}"))
        .1;
    squash(after.split("\n### ").next().unwrap())
}

#[test]
fn the_fragment_has_the_liaison_s_section() {
    let text = read_fragment();
    let last = text.rsplit("\n### ").next().unwrap();
    assert!(
        last.starts_with("The liaison\n"),
        "the liaison's section must be the fragment's last"
    );
    let before = text.split_once("\n### The liaison\n").unwrap().0;
    assert!(
        before.contains("### Mail, observations and ping files"),
        "the liaison's section must follow the mail section"
    );
    let liaison = section(&text, "The liaison");
    for phrase in [
        "standing session, `liaison`",
        "positive pole",
        "The *how* stays yours",
        "do not comply in silence",
        "Mail it no progress",
        "Make the epic from that brief",
        "reaches the liaison first",
        "answered by whoever can see the truth of it best",
        "one that a decision on record settles, from that decision",
        "one that turns on what the system shows, by its own judgment",
        "what is theirs and no decision of theirs yet settles",
        "says whose answer it is, the operator's or the liaison's own",
        "you act on either",
        "rests on something the live system contradicts, say so by mail before you act on it",
        "each comment saying whether the decision is the operator's or the liaison's own",
        "the operator's intent, as the liaison carries it",
        "The bead of the operator's standing decisions",
        "A decision the operator gives you directly is still theirs, under Record first",
        "Where no liaison runs, a proposal reaches the operator as before",
    ] {
        assert!(liaison.contains(phrase), "missing {phrase:?}");
    }
    assert!(
        !liaison.contains("standing bead"),
        "the pack's text says the bead of the operator's standing decisions"
    );
}

#[test]
fn the_five_sentences_name_the_liaison() {
    let text = read_fragment();
    for (heading, phrase) in [
        (
            "The feature and its phase beads",
            "when its handover brief is written, by the liaison's mail or in the Mayor's own session",
        ),
        (
            "Escalation: the `escalate` tool and lazy consensus",
            "`escalate` is the tool by which a proposal is put, to the liaison where one runs and to the operator where none does",
        ),
    ] {
        assert!(
            section(&text, heading).contains(phrase),
            "{heading:?} is missing {phrase:?}"
        );
    }
}

#[test]
fn the_handoff_begins_with_the_claim() {
    // Each paragraph as `main` held it, the second with the claim and the
    // context cycle added.
    let text = read_fragment();
    let handoff: &[&str] = &[
        r#"A seam is a moment when nothing is in the Mayor's own hands for any feature; a build running in the city is not in its hands, since its state is in the store. At the advisory's first line a handoff is due and the Mayor takes the next seam. At the second it is overdue and it takes the next point at which nothing of its own is half-done. Nothing forces a handoff, and it never comes between a person's message and your reply to it: give the reply, say in it that a handoff follows, and take the seam. A message is what you can see; when an exchange has ended, you cannot."#,
        r#"Before a handoff whatever is not yet a record becomes one. The stores hold the position, the claims, the proposals and the decisions; the handoff's note (`gc handoff`) only what is in motion and where its record is; memory the why, the lessons and the operator's standing rules. Every start is the same: run `gc hook --claim --json` first, so that work slung to the Mayor in upstream's way is found, then read the stores, read the note, give the briefing. A mail titled `context cycle` from the Mayor itself means its context was compacted: it runs `gc prime` and reads the stores again."#,
    ];
    let section = section(&text, "The handoff");
    // The conditional starts after the handoff's prose and before the next heading.
    let section = section
        .strip_suffix(r#" {{- $tool := templateFirst . "strategy-tool" }} {{- if $tool }}"#)
        .unwrap_or(&section);
    assert_eq!(
        section,
        handoff.join(" "),
        "the handoff holds more or less than it did"
    );

    let claim = section
        .find("gc hook --claim --json")
        .expect("the handoff must have the Mayor claim its hook");
    let stores = section
        .find("read the stores")
        .expect("the handoff must have the Mayor read the stores");
    assert!(claim < stores, "the claim comes before the reading");
    for phrase in ["context cycle", "gc prime"] {
        assert!(section.contains(phrase), "missing {phrase:?}");
    }
}

/// A planned restart is announced with upstream's broadcast, after the liaison
/// has been asked. The test holds the commands the passage names, which the
/// machinery has, and no more of its words.
#[test]
fn the_mayor_announces_a_planned_restart_with_the_broadcast() {
    let liaison = section(&read_fragment(), "The liaison");
    for command in ["mail send --all", "--notify"] {
        assert!(
            liaison.contains(command),
            "the section \"The liaison\" does not name `{command}`"
        );
    }
    let asked = liaison.find("--notify").unwrap();
    let announced = liaison.find("mail send --all").unwrap();
    assert!(
        asked < announced,
        "the liaison is asked before the broadcast goes out"
    );
}

/// The Mayor's passage on a restart of the city's host keeps the rule, its
/// reason and what is the operator's, names which case each rule is for, puts
/// the broadcast ahead of the mark, and leaves the commands to the procedure
/// that city's documents give.
#[test]
fn the_mayor_runs_a_restart_of_the_city_s_host_by_the_city_s_own_procedure() {
    let liaison = section(&read_fragment(), "The liaison");
    let rule = liaison
        .split_once("A restart of the city's host whose moment the city controls is yours to run")
        .expect("the liaison's section has no rule on a restart of the city's host")
        .1;
    for part in [
        // Who runs it, by what, and why.
        "from that host, and it follows the procedure the city's own documents give",
        "The rule is for this: the restart stops every session of the city",
        "a change merged and waiting to be deployed should wait on no one's hand",
        "confirmed after the boot",
        // What is the operator's, its notice, and what ends the wait it leaves.
        "A restart of the host that is the operator's to run goes in a proposal that waits",
        "These are the operator's, from a workstation",
        "a change to a protected path",
        "any deploy whose refusal says it is theirs",
        "and recovery",
        "That broadcast is the only notice: you ask the liaison nothing in advance",
        "your later restarts refused too until the operator's deploy has advanced the check's base",
        "the line of that deploy's report naming the new base",
    ] {
        assert!(rule.contains(part), "missing {part:?}");
    }
    let (before, after) = rule
        .split_once("send the broadcast")
        .expect("the rule sends no broadcast");
    // Each of the two comes before the broadcast, in no order between them.
    for condition in [
        "everything that can refuse or fail ahead of the restart has succeeded",
        "the liaison has answered that it has set down the item in hand",
    ] {
        assert!(before.contains(condition), "not ahead: {condition:?}");
    }
    assert!(
        !before.contains("planned-restart"),
        "the mark comes before the broadcast"
    );
    let (_, after_mark) = after
        .split_once("planned-restart mark")
        .expect("no mark after the broadcast");
    assert!(after_mark.contains("at the time the notice names"));
    for of_one_host in ["bin/", "--restart", "delivery.md"] {
        assert!(!rule.contains(of_one_host), "names {of_one_host:?}");
    }
}

/// Step 2 of `docs/delivery.md`.
fn delivery_step_2() -> String {
    let delivery =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/delivery.md")).unwrap();
    delivery
        .split_once("\n2. ")
        .expect("docs/delivery.md has no step 2")
        .1
        .split("\n3. ")
        .next()
        .unwrap()
        .to_owned()
}

/// The command step 2 gives for a restart run from Babbie itself, from its
/// `systemd-run` to the end of its `sh -c` script.
fn restart_command_from_babbie() -> String {
    let step = delivery_step_2();
    let start = step
        .find("systemd-run --user")
        .expect("step 2 gives no user-unit command for Babbie");
    let command = &step[start..];
    let end = command
        .find("\n         '")
        .expect("Babbie's command does not end in its script");
    command[..end + "\n         '".len()].to_owned()
}

/// Step 2 of `docs/delivery.md` gives a deploy that restarts Babbie in
/// Decision 25's order, from Babbie and from a workstation: the broadcast, the
/// planned-restart mark, then the deploy. From Babbie the candidate is
/// prepared before the broadcast.
#[test]
fn the_restart_deploy_gives_its_commands_in_decision_25_s_order() {
    let babbie = restart_command_from_babbie();
    let step = delivery_step_2();
    let workstation = step
        .split_once("nohup sh -c '\n")
        .expect("step 2 gives no command for a workstation")
        .1;
    for (command, order) in [
        (
            babbie.as_str(),
            &[
                "bin/deploy --restart --prepare",
                "mail send --all",
                "--planned-restart",
                "bin/deploy --restart",
            ][..],
        ),
        (
            workstation,
            &["mail send --all", "--planned-restart", "bin/deploy"][..],
        ),
    ] {
        let mut rest = command;
        for part in order {
            rest = rest
                .split_once(part)
                .unwrap_or_else(|| panic!("no `{part}` in its order: {command}"))
                .1;
        }
    }
}

/// Babbie's restart command, run as written, with stand-ins for every program
/// it names that acts: `systemd-run`, `flock`, `bin/deploy`, `gc`,
/// `weforge-benchmark`, `logger`, `git`, `date` and `sleep`. `bin/deploy
/// --restart --prepare` exits `prepared`; the broadcast and the mark take the
/// time given, by a clock the stand-ins keep; the notice's archive `works` or
/// `fails`, or in `moved` works while the checkout's `HEAD` has moved since the
/// broadcast.
/// Returns the exit status and the log, one act to a line. Nothing is sent,
/// and nothing is deployed.
fn run_restart_from_babbie(
    prepared: i32,
    broadcast_takes: u64,
    mark_takes: u64,
    archive: &str,
) -> (Option<i32>, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let stubs = dir.path().join("stubs");
    let bin = dir.path().join("bin");
    fs::create_dir_all(&stubs).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let advance = |by: &str| format!("echo $(($(cat \"$CLOCK\") + {by})) >\"$CLOCK\"");
    let log = |line: &str| format!("echo \"{line}\" >>\"$LOG\"");
    for (name, script) in [
        (
            "systemd-run",
            "user=0; path_set=0; city_set=0; tmux_set=0; workdir=\"\"; out=\"\"; err=\"\"\n\
             while [ $# -gt 0 ]; do\n\
               case \"$1\" in\n\
                 --user) user=1; shift ;;\n\
                 --collect) exit 91 ;;\n\
                 --unit=*) shift ;;\n\
                 --working-directory=*) workdir=${1#--working-directory=}; shift ;;\n\
                 --setenv=PATH=*) export PATH=\"${1#--setenv=PATH=}\"; path_set=1; shift ;;\n\
                 --setenv=GC_CITY=*) export GC_CITY=\"${1#--setenv=GC_CITY=}\"; city_set=1; shift ;;\n\
                 --setenv=TMUX_TMPDIR) tmux_set=1; shift ;;\n\
                 --setenv=*=*) export \"${1#--setenv=}\"; shift ;;\n\
                 --setenv=*) shift ;;\n\
                 --property=StandardOutput=append:*) out=${1#--property=StandardOutput=append:}; shift ;;\n\
                 --property=StandardError=inherit) err=inherit; shift ;;\n\
                 --property=*) shift ;;\n\
                 --*) exit 92 ;;\n\
                 *) break ;;\n\
               esac\n\
             done\n\
             [ \"$user\" = 1 ] && [ \"$path_set\" = 1 ] && [ \"$city_set\" = 1 ] && [ \"$tmux_set\" = 1 ] || exit 93\n\
             [ -n \"$workdir\" ] && [ -n \"$out\" ] && [ \"$err\" = inherit ] || exit 94\n\
             cd \"$workdir\"\n\
             exec \"$@\" >>\"$out\" 2>&1"
                .to_owned(),
        ),
        ("flock", format!("{}\nshift\nexec \"$@\"", log("lock $1"))),
        ("logger", log("note $3")),
        (
            "date",
            "[ \"$*\" = '-u +%s' ] && exec cat \"$CLOCK\"\nPATH=$REAL_PATH\nexec date \"$@\""
                .to_owned(),
        ),
        ("sleep", advance("$1")),
        ("git", "cat \"$HEAD_FILE\"".to_owned()),
        (
            "weforge-benchmark",
            format!(
                "{}\n{}",
                log("mark $(cat \"$CLOCK\") $*"),
                advance("MARK_TAKES")
            ),
        ),
        (
            "gc",
            format!(
                "case \"$*\" in\n\
                 *'mail send --all'*) {}\n {}\n [ \"$ARCHIVE\" != moved ] || echo other >\"$HEAD_FILE\" ;;\n\
                 *'mail send mayor'*'--notify'*'--from controller'*) {} ;;\n\
                 *'mail archive'*)\n all=$*\n \
                 while [ $# -gt 0 ] && [ \"$1\" != --subject-prefix ]; do shift; done\n \
                 case \"$2\" in 'restart at '??:??:??' UTC:') ;; *) exit 2 ;; esac\n \
                 {}\n [ \"$ARCHIVE\" != fails ] ;;\n\
                 *) exit 2 ;;\nesac",
                log("broadcast $(cat \"$CLOCK\") $*"),
                advance("BROADCAST_TAKES"),
                log("failed-mail $(cat \"$CLOCK\") $*"),
                log("archive $(cat \"$CLOCK\") $all"),
            ),
        ),
    ] {
        stand_in(&stubs.join(name), &script);
    }
    stand_in(
        &bin.join("deploy"),
        &format!(
            "case \"$*\" in\n\
             *--prepare*) kind=prepare status=$PREPARED ;;\n\
             *--restart*) kind=activate status=0 ;;\n\
             *) kind=plain status=0 ;;\nesac\n{}\nexit $status",
            log("$kind $(cat \"$CLOCK\") $*")
        ),
    );
    let clock = dir.path().join("clock");
    let acts = dir.path().join("acts");
    let head = dir.path().join("head");
    fs::write(&head, "prepared\n").unwrap();
    fs::write(&clock, "1795953630").unwrap();
    fs::write(&acts, "").unwrap();
    let command = restart_command_from_babbie()
        .replace("<city>", "/city")
        .replace("<minutes>", "30")
        .replace("/var/mnt/scratch/restart-deploy/<UTC>.log", "out.log")
        .replace("<UTC>", "2026-11-30T12:00:30Z");
    let real = std::env::var("PATH").unwrap_or_default();
    let status = std::process::Command::new("sh")
        .arg("-c")
        .arg(&command)
        .current_dir(dir.path())
        .env("PATH", format!("{}:{real}", stubs.display()))
        .env("REAL_PATH", &real)
        .env("CLOCK", &clock)
        .env("LOG", &acts)
        .env("HEAD_FILE", &head)
        .env("PREPARED", prepared.to_string())
        .env("BROADCAST_TAKES", broadcast_takes.to_string())
        .env("MARK_TAKES", mark_takes.to_string())
        .env("ARCHIVE", archive)
        .status()
        .expect("sh runs");
    let acts = fs::read_to_string(&acts)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    (status.code(), acts)
}

/// The acts of a log, by their first word, a journal note's by its first two.
fn kinds(log: &[String]) -> Vec<String> {
    log.iter()
        .map(|line| {
            let mut words = line.split(' ');
            let first = words.next().unwrap();
            match first {
                "note" => format!("note {}", words.next().unwrap().trim_end_matches(':')),
                _ => first.to_owned(),
            }
        })
        .collect()
}

fn act<'a>(log: &'a [String], kind: &str) -> &'a str {
    log.iter()
        .find(|line| line.starts_with(&format!("{kind} ")))
        .unwrap_or_else(|| panic!("no {kind}: {log:?}"))
}

#[test]
fn the_restart_from_babbie_prepares_announces_marks_and_then_activates() {
    for archive in ["works", "fails"] {
        let (status, log) = run_restart_from_babbie(0, 60, 60, archive);
        assert_eq!(status, Some(0), "{log:?}");
        assert_eq!(
            kinds(&log),
            [
                "lock",
                "prepare",
                "note prepared",
                "broadcast",
                "note broadcast",
                "mark",
                "note mark",
                "archive",
            ]
            .into_iter()
            .chain((archive == "fails").then_some("note the"))
            .chain(["note activation", "activate"])
            .collect::<Vec<_>>(),
            "{log:?}"
        );
        assert_eq!(act(&log, "lock"), "lock /var/mnt/scratch/heavy-run.lock");
        assert!(act(&log, "prepare").ends_with(" --restart --prepare --skip-checks .#metal-1"));
        assert!(act(&log, "activate").ends_with(" --restart --skip-checks .#metal-1"));
        for kind in ["broadcast", "mark"] {
            assert!(act(&log, kind).contains("--city /city "), "{log:?}");
        }
        // The notice goes out at 1795953630, 12:00:30 UTC, and names the time
        // five minutes on, at which its unread copies are archived and the
        // prepared candidate is activated.
        assert!(act(&log, "broadcast").contains("restart at 12:05:30 UTC: Babbie"));
        assert!(act(&log, "archive").starts_with("archive 1795953930 "));
        assert!(act(&log, "archive").contains(" --city /city mail archive "));
        assert!(act(&log, "archive").contains(" --subject-prefix restart at 12:05:30 UTC: "));
        assert!(act(&log, "note prepared:").contains("12:05:30"));
        assert!(act(&log, "activate").starts_with("activate 1795953930 "));
    }
}

#[test]
fn the_restart_from_babbie_deploys_plainly_where_babbie_keeps_running() {
    let (status, log) = run_restart_from_babbie(4, 0, 0, "works");
    assert_eq!(status, Some(0), "{log:?}");
    assert_eq!(
        kinds(&log),
        ["lock", "prepare", "note plain", "plain"],
        "{log:?}"
    );
    assert!(act(&log, "plain").ends_with(" --skip-checks .#metal-1"));
    assert!(!act(&log, "plain").contains("--restart"));
}

#[test]
fn the_restart_from_babbie_gives_no_notice_when_the_preparation_is_refused() {
    for refused in [3, 1] {
        let (status, log) = run_restart_from_babbie(refused, 0, 0, "works");
        assert_eq!(status, Some(refused), "{log:?}");
        assert_eq!(
            kinds(&log),
            ["lock", "prepare", "note refused", "failed-mail"],
            "{log:?}"
        );
    }
}

/// A broadcast or a mark that returns after the announced time deploys
/// nothing: the hands were told a time that has passed.
#[test]
fn the_restart_from_babbie_deploys_nothing_after_a_late_notice_or_mark() {
    for (broadcast_takes, mark_takes, marked) in [(400, 0, false), (60, 600, true)] {
        let (status, log) = run_restart_from_babbie(0, broadcast_takes, mark_takes, "works");
        assert_eq!(status, Some(1), "{log:?}");
        let kinds = kinds(&log);
        assert_eq!(kinds.contains(&"mark".to_owned()), marked, "{log:?}");
        assert_eq!(
            &kinds[kinds.len() - 2..],
            ["note late", "failed-mail"],
            "{log:?}"
        );
        assert_eq!(deploys(&log), ["prepare"], "{log:?}");
    }
}

/// The acts of `bin/deploy` in a log.
fn deploys(log: &[String]) -> Vec<String> {
    let mut acts = kinds(log);
    acts.retain(|act| ["prepare", "activate", "plain"].contains(&act.as_str()));
    acts
}

/// A checkout that moved since the preparation deploys nothing: the second
/// `bin/deploy` would clear and build another commit than the one prepared,
/// which no one has checked.
#[test]
fn the_restart_from_babbie_deploys_nothing_from_a_checkout_that_moved() {
    let (status, log) = run_restart_from_babbie(0, 0, 0, "moved");
    assert_eq!(status, Some(1), "{log:?}");
    let kinds = kinds(&log);
    assert_eq!(
        &kinds[kinds.len() - 2..],
        ["note moved", "failed-mail"],
        "{log:?}"
    );
    assert_eq!(deploys(&log), ["prepare"], "{log:?}");
}

/// The documented restart command, run with a clock the test sets and `ssh`
/// and `sleep` stubs that take the time the test gives them. The `ssh` stub
/// runs the broadcast's remote script in a subshell, with a `gc` that logs. It returns the
/// command's exit status and the log its stubs wrote, whose lines are
/// `broadcast <clock> ...`, `mark <clock>`, `archive <clock> ...`,
/// `sleep <seconds>` and
/// `deploy <clock>`. Nothing is sent, and nothing is deployed.
fn run_restart_command(start: u64, broadcast_takes: u64, mark_takes: u64) -> (bool, String) {
    run_restart(start, broadcast_takes, mark_takes, "works")
}

/// [`run_restart_command`], where the archive of the notice's unread copies
/// `works`, `fails`, finds Babbie `unreachable`, is `dateless`, Babbie giving
/// it no time, or is `hung`, its ssh never returning of itself. The `gc` stub
/// takes the archive only where the whole subject prefix is one argument. The
/// `timeout` stub ends a hung ssh at the bound given it and lets the clock
/// stand that much later; a hung ssh under no bound ends the script.
fn run_restart(start: u64, broadcast_takes: u64, mark_takes: u64, archive: &str) -> (bool, String) {
    let delivery =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/delivery.md")).unwrap();
    let body = delivery
        .split_once("nohup sh -c '\n")
        .expect("docs/delivery.md gives no detached command")
        .1
        .split_once("\n       ' >deploy.log")
        .expect("the detached command does not end in its log")
        .0
        .replace("<city>", "weforge")
        .replace("<minutes>", "30")
        .replace("bin/deploy --skip-checks .#metal-1", "record");
    assert!(body.contains("record"), "the command gives no deploy");
    let stubs = r#"
gc() {
  case "$*" in
    *"mail archive"*)
      while [ $# -gt 0 ] && [ "$1" != --subject-prefix ]; do shift; done
      case "$2" in "restart at "??:??:??" UTC:") ;; *) return 2 ;; esac
      [ "$3" = --limit ] || return 2
      echo "archive $(cat "$CLOCK") $2" >>"$LOG"; [ "$ARCHIVE" = works ]; return ;;
    *) echo "broadcast $(cat "$CLOCK") $*" >>"$LOG" ;;
  esac
}
timeout() {
  limit=$2; shift 2
  if [ "$1 $ARCHIVE" = "ssh hung" ]; then
    case "$*" in *"mail archive"*) echo $(($(cat "$CLOCK") + limit)) >"$CLOCK"; return 124 ;; esac
  fi
  "$@"
}
ssh() {
  c=$(cat "$CLOCK")
  case "$*" in
    *"mail send"*) ( shift; eval "$1" ); took=$BROADCAST_TAKES ;;
    *"mail archive"*)
      for script; do :; done
      [ "$ARCHIVE" != unreachable ] || return 255
      [ "$ARCHIVE" != hung ] || exit 99
      ( date() { [ "$ARCHIVE" != dateless ] && command date "$@"; }; eval "$script" )
      return ;;
    *) echo "mark $c" >>"$LOG"; took=$MARK_TAKES ;;
  esac
  echo $((c + took)) >"$CLOCK"
}
sleep() { echo "sleep $1" >>"$LOG"; echo $(($(cat "$CLOCK") + $1)) >"$CLOCK"; }
date() { if [ "$*" = "-u +%s" ]; then cat "$CLOCK"; else command date "$@"; fi; }
record() { echo "deploy $(cat "$CLOCK")" >>"$LOG"; }
"#;
    let dir = tempfile::tempdir().unwrap();
    let clock = dir.path().join("clock");
    let log = dir.path().join("log");
    fs::write(&clock, start.to_string()).unwrap();
    fs::write(&log, "").unwrap();
    let status = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!("{stubs}{body}"))
        .env("CLOCK", &clock)
        .env("LOG", &log)
        .env("BROADCAST_TAKES", broadcast_takes.to_string())
        .env("MARK_TAKES", mark_takes.to_string())
        .env("ARCHIVE", archive)
        .stderr(std::process::Stdio::null())
        .status()
        .expect("sh runs");
    (status.success(), fs::read_to_string(&log).unwrap())
}

/// The clock of the log line that begins with `kind`.
fn logged_clock(log: &str, kind: &str) -> Option<u64> {
    log.lines()
        .find(|line| line.starts_with(kind))
        .map(|line| line.split(' ').nth(1).unwrap().parse().unwrap())
}

/// The restart command gives Decision 25's interval: the broadcast names the
/// time five minutes after it is sent, however the seconds fall and however
/// long the two ssh calls take within those minutes, and the deploy starts at
/// that time, five minutes after the broadcast.
#[test]
fn the_restart_command_deploys_five_minutes_after_the_broadcast() {
    // 2026-11-29 12:00:00 UTC is 1_795_953_600; the day starts at 1_795_910_400.
    let midday = 1_795_953_600_u64;
    let day = midday - midday % 86_400;
    for seconds in [0, 1, 30, 59] {
        for (broadcast_takes, mark_takes) in [(0, 0), (5, 5), (60, 60), (60, 120)] {
            let start = midday + seconds;
            let (ok, log) = run_restart_command(start, broadcast_takes, mark_takes);
            let case = format!(
                "seconds {seconds}, broadcast takes {broadcast_takes}, mark takes {mark_takes}"
            );
            assert!(ok, "the command fails ({case}): {log}");
            let sent = logged_clock(&log, "broadcast").unwrap();
            let named = log
                .split("restart at ")
                .nth(1)
                .unwrap_or_else(|| panic!("no time named ({case}): {log}"));
            let named = day
                + named[..2].parse::<u64>().unwrap() * 3600
                + named[3..5].parse::<u64>().unwrap() * 60
                + named[6..8].parse::<u64>().unwrap();
            assert_eq!(
                named,
                sent + 300,
                "the broadcast does not name the time five minutes on ({case}): {log}"
            );
            let marked = logged_clock(&log, "mark").unwrap();
            let deployed =
                logged_clock(&log, "deploy").unwrap_or_else(|| panic!("no deploy ({case}): {log}"));
            assert!(
                marked >= sent,
                "the mark comes before the broadcast ({case})"
            );
            assert_eq!(
                deployed,
                sent + 300,
                "the deploy does not start five minutes after the broadcast ({case}): {log}"
            );
        }
    }
}

/// At the time the broadcast named, and before the deploy, the command
/// archives the notice's unread copies by the subject the broadcast gave, and
/// an archive that fails does not hold the deploy.
#[test]
fn the_restart_command_archives_its_notice_at_the_time_it_named() {
    // Whatever keeps the archive from being made, the deploy goes on at its
    // time, and nothing is archived by a subject with no time in it.
    for archive in ["unreachable", "dateless"] {
        let (ok, log) = run_restart(1_795_953_630, 5, 5, archive);
        assert!(ok, "{archive}: {log}");
        assert_eq!(logged_clock(&log, "archive"), None, "{archive}: {log}");
        assert_eq!(logged_clock(&log, "deploy"), Some(1_795_953_930));
    }
    // An ssh that never returns is outlasted: the deploy follows at the bound.
    let (ok, log) = run_restart(1_795_953_630, 5, 5, "hung");
    assert!(ok, "{log}");
    assert_eq!(
        logged_clock(&log, "deploy"),
        Some(1_795_953_930 + 90),
        "{log}"
    );
    for archive in ["works", "fails"] {
        let (ok, log) = run_restart(1_795_953_630, 5, 5, archive);
        assert!(ok, "{log}");
        let subject = |kind: &str| {
            let line = log.lines().find(|line| line.starts_with(kind)).unwrap();
            let named = &line[line.find("restart at ").unwrap()..];
            named[..named.find("UTC:").unwrap() + 4].to_owned()
        };
        assert_eq!(subject("archive"), subject("broadcast"), "{log}");
        assert_eq!(logged_clock(&log, "archive"), logged_clock(&log, "deploy"));
        let at = |kind: &str| log.lines().position(|line| line.starts_with(kind)).unwrap();
        assert!(
            at("mark") < at("archive") && at("archive") < at("deploy"),
            "{log}"
        );
    }
}

/// A planned-restart mark that returns after the announced time deploys
/// nothing: the hands were told a time that has passed, and the deploy does not
/// start at a later time no one was told.
#[test]
fn the_restart_command_deploys_nothing_after_a_slow_mark() {
    for seconds in [0, 1, 30, 59] {
        let start = 1_795_953_600 + seconds;
        // The announced time is 300 seconds after the broadcast, so a mark of
        // 600 seconds always returns after it.
        let (ok, log) = run_restart_command(start, 60, 600);
        assert!(
            !ok,
            "a mark past the announced time does not stop the command: {log}"
        );
        assert!(
            logged_clock(&log, "broadcast").is_some() && logged_clock(&log, "mark").is_some(),
            "the case does not reach the mark: {log}"
        );
        assert!(
            logged_clock(&log, "deploy").is_none(),
            "a mark past the announced time is followed by the deploy: {log}"
        );
    }
}

/// A broadcast that came back after the announced time opens no mark and
/// deploys nothing.
#[test]
fn the_restart_command_deploys_nothing_after_a_late_broadcast() {
    for seconds in [0, 30, 59] {
        let (ok, log) = run_restart_command(1_795_953_600 + seconds, 400, 0);
        assert!(!ok, "a late broadcast does not stop the command: {log}");
        assert!(
            logged_clock(&log, "deploy").is_none() && logged_clock(&log, "mark").is_none(),
            "a late broadcast is followed by the mark or the deploy: {log}"
        );
    }
}

/// The Mayor's broadcast carries Decision 25's subject, which names the time
/// as well as what restarts.
#[test]
fn the_mayor_s_broadcast_subject_names_the_time() {
    let text = squash(&read_fragment());
    let send = text
        .split_once("mail send --all --notify --from mayor")
        .expect("the Mayor's role gives no broadcast")
        .1;
    assert!(
        send.trim_start()
            .starts_with("-s \"restart at <UTC>: <what restarts>\""),
        "the broadcast's subject is not `restart at <UTC>: <what restarts>`: {send}"
    );
}

/// The Mayor clears what the sweep counts through the listing, and spends a
/// notice of a restart through upstream's archive filter.
#[test]
fn the_fragment_names_the_listing_and_the_archive_of_a_notice() {
    let text = squash(&read_fragment());
    for command in [
        "weforge-method lost",
        "mail archive --all-recipients --from mayor --subject-prefix \"restart at <UTC>:\"",
    ] {
        assert!(text.contains(command), "missing {command:?}");
    }
}

/// Every file under `dir`, found by walking it.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files_under(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[test]
fn no_runtime_text_names_the_pilot() {
    // The text a session or an operator reads while the pack runs describes what the
    // pack does now: every prompt under `assets/`, every command's help, every order
    // and every file of a check.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut runtime = files_under(&root.join("assets"));
    runtime.extend(files_under(&root.join("doctor")));
    for entry in fs::read_dir(root.join("commands")).unwrap() {
        let help = entry.unwrap().path().join("help.md");
        if help.is_file() {
            runtime.push(help);
        }
    }
    for entry in fs::read_dir(root.join("orders")).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            runtime.push(path);
        }
    }
    assert!(
        runtime.len() > 20,
        "found only {} runtime files, so the walk is wrong",
        runtime.len()
    );
    let naming: Vec<String> = runtime
        .iter()
        .filter(|path| {
            String::from_utf8_lossy(&fs::read(path).unwrap())
                .to_lowercase()
                .contains("gascity-pilot")
        })
        .map(|path| path.strip_prefix(root).unwrap().display().to_string())
        .collect();
    assert!(
        naming.is_empty(),
        "runtime text names the pilot: {naming:?}"
    );
}

#[test]
fn the_fragment_names_a_build_stopped_at_its_proposal() {
    let text = squash(&read_fragment());
    for rule in [
        "A park whose reason is `operator-merge` is a build stopped at its proposal",
        "the briefing names the feature, the part and the proposal that wait",
        "when the operator has merged the tested head, resume `open-pr` in place",
        "after a rebase or a squash",
        "`gc weforge-method stop <build root>`",
        "`Merged as <commit> (by the operator)`",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
}

#[test]
fn what_waits_for_the_operator_is_the_city_s_lines() {
    let text = squash(&read_fragment());
    assert!(!text.contains("No step waits for the operator"));
    assert!(text.contains(
        "What waits for the operator, and what does not, is what the city's `[autonomy]` lines say, and nothing else waits for the operator"
    ));
}

#[test]
fn the_fragment_reads_the_autonomy_at_every_start() {
    let text = squash(&read_fragment());
    for rule in [
        "### The factory's autonomy",
        "`merge`",
        "`proposal_deadline`",
        "`publish_stores`",
        "The programs that perform these acts hold them, whatever you intend",
        "Read `gc weforge-method autonomy` at every start, and give its lines in the briefing after the card",
    ] {
        assert!(text.contains(rule), "missing {rule:?}");
    }
    assert!(!text.contains("72 hours by default"));
}

#[test]
fn no_session_edits_the_autonomy_table() {
    let text = squash(&read_fragment());
    assert!(
        text.contains(
            "The table is the operator's alone: no session of the city edits `[autonomy]`"
        )
    );
}

#[test]
fn the_briefing_gives_the_autonomy_between_the_card_and_the_position() {
    let text = squash(&read_fragment());
    let briefing = text.split("### The briefing").nth(1).unwrap();
    let briefing = briefing.split("### Escalation").next().unwrap();
    assert!(briefing.contains(
        "At every start the lines of `gc weforge-method autonomy` follow the card, before the position header."
    ));
}

#[test]
fn the_fragment_knows_three_phases_and_no_deploy() {
    let text = read_fragment();
    let phases = text
        .split_once("### The feature and its phase beads\n")
        .unwrap()
        .1;
    let phases = squash(phases.split("\n### ").next().unwrap());
    assert!(phases.contains("in the order brainstorm, plan, build."));
    assert!(phases.contains("it ends at its merge"));
    assert!(!phases.contains("deploy"), "{phases}");
    let text = squash(&text);
    for gone in ["deploy task", "`deploy`", "plan, build and deploy"] {
        assert!(!text.contains(gone), "still says {gone:?}");
    }
}

#[test]
fn the_fragment_makes_a_seam_for_an_upgrade() {
    let text = squash(&read_fragment());
    for phrase in [
        "says that an upgrade waits, for which revision and since when, and in which case",
        "How soon it matters is yours to judge",
        "a routine upgrade can wait for a natural seam, and a fix the city needs is worth making one",
        "sling no next part and start no new line's build, in any rig",
        "The pause is your own and is written on no line, so the card goes on naming what is ready",
        "Never stop a running build for it",
        "a build stopped at its proposal for the operator does not hold the seam",
        "run `gc weforge-method upgrade` with what the waiting task names in `weforge.upgrade.target`, and take up lifting again",
        "say in Room that the city is paused for an upgrade",
        "The watch still says what work can start, every six hours while it stands",
        "so you complete an upgrade and never begin one",
        "gets the new prompt and new skills at its next start",
        "a resumed build reads the new text of a prompt read from a file",
        "`gc weforge-method upgrade --rollback`, which waits for the same seam and holds the revision it left until you close its `rolled-back` task",
        "The route audit an upgrade opens",
        "A proven pair stays proven across upgrades",
        "An upgrade's switch restarts no session",
    ] {
        assert!(text.contains(phrase), "missing {phrase:?}");
    }
}

#[test]
fn the_fragment_names_no_pin_order() {
    let text = squash(&read_fragment());
    for gone in [
        "The pin follows the pack",
        "`pin` order",
        "weforge-pin",
        "pin move",
        "pin's move",
        "the paths and the pins",
    ] {
        assert!(!text.contains(gone), "still says {gone:?}");
    }
}
