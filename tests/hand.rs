//! The hand is the pack's session for a person: interactive, takes its work
//! from its hook, never drains.

use std::fs;
use std::path::Path;

use regex::Regex;

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    assert!(path.is_file(), "{relative} is missing");
    fs::read_to_string(path).unwrap()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_hand_manifest_declares_an_interactive_session() {
    let table: toml::Table = read("agents/hand/agent.toml").parse().unwrap();
    let mut keys: Vec<&str> = table.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "description",
            "max_active_sessions",
            "min_active_sessions",
            "prompt_mode",
            "provider",
            "wake_mode",
            "work_dir"
        ]
    );
    assert_eq!(
        table["description"].as_str().unwrap(),
        "A session for a person, or for a part no rig can take: interactive, it takes its work from its hook and never drains"
    );
    assert_eq!(table["prompt_mode"].as_str().unwrap(), "arg");
    assert_eq!(table["provider"].as_str().unwrap(), "hand");
    assert_eq!(table["wake_mode"].as_str().unwrap(), "fresh");
    assert_eq!(
        table["work_dir"].as_str().unwrap(),
        "{{ if .RigRoot }}{{.RigRoot}}/worktrees{{ else }}{{.CityRoot}}/.gc/worktrees{{ end }}/{{.AgentBase}}"
    );
}

#[test]
fn neither_hand_template_can_spawn_a_pool_worker() {
    for name in ["hand", "hand-codex"] {
        let table: toml::Table = read(&format!("agents/{name}/agent.toml")).parse().unwrap();
        for key in ["min_active_sessions", "max_active_sessions"] {
            assert_eq!(
                table.get(key).and_then(toml::Value::as_integer),
                Some(0),
                "{name} {key}"
            );
        }
    }
}

#[test]
fn the_prompt_names_the_hands_duties() {
    let text = squash(&read("agents/hand/prompt.template.md"));
    assert!(text.contains("# Hand"));
    for duty in [
        "never drains",
        "runs no formula",
        "before asking anything",
        "starts from nothing else",
        "loads no skill",
        "answers in one line",
        "gc hook --claim --json",
        "weforge-method-charge-record",
        "gc prime",
        "context cycle",
        "gc handoff \"HANDOFF:",
        "gc bd --city {{ .CityRoot }}",
        "weforge-method.loop",
        "$GC_ALIAS",
        "where it would become text",
        "by its slug",
    ] {
        assert!(text.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn the_prompt_keeps_to_what_a_hand_may_do() {
    let text = read("agents/hand/prompt.template.md");
    for forbidden in [
        "drain-ack",
        "gc runtime request-restart",
        "gc mail send human",
    ] {
        assert!(!text.contains(forbidden), "contains {forbidden:?}");
    }
    assert!(
        squash(&text).contains("never acknowledges a drain"),
        "the prompt must say a hand never acknowledges a drain"
    );
    let ids = Regex::new(r"\b(?:wf|wc|wm|wi)-[a-z0-9]+\b").unwrap();
    assert!(!ids.is_match(&text));
}

#[test]
fn the_prompt_notes_the_work_on_the_bead_its_charge_names() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("## ").next().unwrap());
    for duty in [
        "the bead its charge names",
        "where the work stands",
        "as a note",
        "at each step it finishes",
        "begins from those notes",
    ] {
        assert!(charge.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn the_claim_sets_the_bead_in_progress() {
    let text = read("agents/hand/prompt.template.md");
    assert!(
        !text.contains("update <bead> --status in_progress"),
        "the claim sets the bead in progress; the prompt must not say to"
    );
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("\n## ").next().unwrap());
    assert!(
        charge.contains("whoever the loop names"),
        "the hand still leaves the bead's close to whoever the loop names"
    );
}

#[test]
fn the_claim_comes_before_anything_else() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = charge.split("\n## ").next().unwrap();
    let claim = charge
        .find("gc hook --claim --json")
        .expect("`## Your charge` must give `gc hook --claim --json`");
    for later in ["skill", "gc bd show", "gc mail"] {
        let at = charge
            .find(later)
            .unwrap_or_else(|| panic!("`## Your charge` must mention {later:?}"));
        assert!(claim < at, "{later:?} comes before the claim");
    }
}

#[test]
fn a_hand_with_a_person_waits_and_warns_of_the_clear() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("\n## ").next().unwrap());
    for part in [
        "where the last note left off",
        "a fresh start is asked of the hand, which hands off",
        "clear",
        "without its instructions",
        "wait",
    ] {
        assert!(charge.contains(part), "missing {part:?}");
    }
}

#[test]
fn an_empty_hook_drains_nothing() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("\n## ").next().unwrap());
    for part in ["drain", "empty", "claims again"] {
        assert!(charge.contains(part), "missing {part:?}");
    }
}

#[test]
fn a_spoken_charge_is_recorded_before_the_work() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("\n## ").next().unwrap());
    for part in ["the record", "its own alias", "before the work"] {
        assert!(charge.contains(part), "missing {part:?}");
    }
}

#[test]
fn the_prompt_states_what_the_hand_owns() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("\n## ").next().unwrap());
    for duty in [
        "owns the work its charge names",
        "whoever gives the charge owns what it asks and why",
        "how the work is done and its record",
    ] {
        assert!(charge.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn the_rule_s_reach_for_a_hand_is_its_own_sentence() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("\n## ").next().unwrap());
    for duty in [
        "holds where a person works with the hand in its session",
        "enters a hand's session directly",
        "records on the phase bead",
        "each decision they give",
        "the brainstorm's phase bead",
        "explains",
        "operator's intent",
        "their decisions",
        "their reasons",
    ] {
        assert!(charge.contains(duty), "missing {duty:?}");
    }
    assert!(
        charge.contains("a spec you write") || charge.contains("a spec the hand writes"),
        "missing the spec the hand writes"
    );
}

#[test]
fn a_hand_looks_for_the_bead_it_holds_and_knows_the_design_desk() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = charge.split("\n## ").next().unwrap();
    let search = squash(charge.split_once("\n3. ").unwrap().1);
    let search = search.split("The hand owns the work").next().unwrap();
    for status in ["in_progress", "blocked"] {
        assert!(search.contains(status), "step 3 must search {status}");
    }
    assert!(
        squash(&text).contains("weforge-method.design-desk"),
        "the prompt must name the design desk's skill"
    );
}

#[test]
fn the_hand_s_prompt_says_how_a_hand_ends_and_to_work_from_pwd_p() {
    let text = squash(&read("agents/hand/prompt.template.md"));
    for required in [
        "Send the outcome mail to the Mayor once, before closing the last bead",
        "A hand's last act, after its mail, is to clear its piece: `gc weforge-method clear --done",
        "A hand whose work another is to merge is cleared by the Mayor when it has landed",
        "a hand removes nothing else of itself",
        "The session works from `pwd -P`, since the path Gas City starts it in may pass through a link",
    ] {
        assert!(text.contains(required), "the prompt must say: {required}");
    }
    let charge = text.find("## Your charge").unwrap();
    let not_do = text.find("## What you do not do").unwrap();
    let store = text.find("## The store").unwrap();
    let pwd = text.find("`pwd -P`").unwrap();
    let ends = text.find("`gc weforge-method clear --done").unwrap();
    assert!(
        charge < pwd && pwd < not_do,
        "pwd -P belongs under the charge"
    );
    assert!(
        not_do < ends && ends < store,
        "the ending belongs under what a hand does not do"
    );
}

#[test]
fn the_prompt_has_a_section_on_a_command_the_provider_refused() {
    let text = read("agents/hand/prompt.template.md");
    let section = text
        .split_once("\n## A command the provider refused\n")
        .expect("the prompt has no section on a command the provider refused")
        .1;
    assert!(!section.split("\n## ").next().unwrap().trim().is_empty());
}

const DESIGN_RESEARCH_SLOT: &str =
    "{{- with templateFirst . \"hand-design-research\" }}\n\n{{ . }}\n{{- end }}\n";

#[test]
fn the_charge_ends_with_the_slot_for_a_person_s_own_pack() {
    let text = read("agents/hand/prompt.template.md");
    assert_eq!(
        text.matches("templateFirst").count(),
        1,
        "the prompt has one slot"
    );
    let at = text
        .find(DESIGN_RESEARCH_SLOT)
        .expect("the slot is written in its mid-file form");
    let before = &text[..at];
    assert!(
        before.ends_with(".\n") && !before.ends_with("\n\n"),
        "the slot follows the charge's last sentence with no blank line between"
    );
    let heading = before.rfind("\n## ").expect("a section precedes the slot");
    assert!(
        before[heading..].starts_with("\n## Your charge\n"),
        "the slot is the end of the charge's section"
    );
    let after = &text[at + DESIGN_RESEARCH_SLOT.len()..];
    assert!(
        after.starts_with("\n{{ template \"weforge-method-what-and-how\" . }}\n"),
        "one blank line, then the Sovereignty Boundary's call, follows the slot"
    );
}

#[test]
fn a_hand_edits_no_autonomy_line() {
    let text = squash(&read("agents/hand/prompt.template.md"));
    assert!(text.contains(
        "No hand edits the city's `[autonomy]` table in `weforge.toml`, which is the operator's alone."
    ));
}

#[test]
fn the_hand_s_prompt_cites_the_loop_skill_and_no_radicle_id() {
    let text = read("agents/hand/prompt.template.md");
    assert!(text.contains("`weforge-method.loop`"));
    assert!(!text.contains("rad:z"));
    assert!(!text.contains("CONTRIBUTING"));
}

/// The five passages every session that hands work on reads, in their order.
fn passages() -> [String; 5] {
    [
        "what-and-how",
        "to-a-person",
        "nothing-checks-itself",
        "reason-sets-reach",
        "unequal-clocks",
    ]
    .map(|name| {
        let text = read(&format!(
            "template-fragments/weforge-method-{name}.template.md"
        ));
        let body = text.split_once("*/ -}}").unwrap().1;
        body.rsplit_once("{{- end }}").unwrap().0.trim().to_owned()
    })
}

/// A prompt holds each passage once, whole and in order, with the role's own
/// part between the second and the third, and every heading it points at.
fn check_passages(agent: &str, printed: &str) {
    let mut end = 0;
    for (index, passage) in passages().iter().enumerate() {
        assert_eq!(
            printed.matches(passage.as_str()).count(),
            1,
            "{agent}: {index}"
        );
        let start = printed.find(passage.as_str()).unwrap();
        assert!(end <= start, "{agent}: passage {index} is out of order");
        let between = printed[end..start].trim();
        match index {
            0 => {}
            2 => assert!(between.starts_with("### At "), "{agent}: {between:?}"),
            _ => assert_eq!(between, "", "{agent}: before passage {index}"),
        }
        end = start + passage.len();
    }
    for span in printed.split('`').skip(1).step_by(2) {
        // A span that wraps across lines reads as one, as Markdown renders it.
        let pointer = span
            .lines()
            .map(str::trim_start)
            .collect::<Vec<_>>()
            .join(" ");
        if pointer.starts_with("## ") || pointer.starts_with("### ") {
            assert!(
                printed.lines().any(|line| line == pointer),
                "{agent}: points at {pointer:?}, which it does not hold"
            );
        }
    }
}

/// The skills that point at a passage name a heading the passages hold.
#[test]
fn the_skills_point_at_headings_the_passages_hold() {
    let [boundary, _, checks, ..] = passages();
    for (skill, pointer, passage) in [
        ("handover", "The Sovereignty Boundary", boundary),
        ("notebook", "## Nothing checks itself", checks),
    ] {
        assert!(
            squash(&read(&format!("skills/{skill}/SKILL.md"))).contains(&format!("`{pointer}`"))
        );
        assert!(passage.lines().next().unwrap().ends_with(pointer));
    }
}

/// The six prompts, rendered by Gas City's own renderer from the pack as a
/// city imports it: each holds the shared passages, and a hand's claim is its
/// first act.
#[test]
fn the_six_prompts_render_the_passages_and_a_hand_claims_first() {
    let pack = env!("CARGO_MANIFEST_DIR");
    let shared = Path::new(pack).join("agents/hand-codex/prompt.template.md");
    assert_eq!(
        fs::read_link(shared).unwrap(),
        Path::new("../hand/prompt.template.md")
    );
    assert!(Path::new(pack).join("skills/loop/SKILL.md").is_file());

    let fixture = tempfile::tempdir().unwrap();
    let city = fixture.path().join("city");
    let rig = fixture.path().join("rig");
    fs::create_dir_all(city.join(".gc")).unwrap();
    fs::create_dir_all(&rig).unwrap();
    fs::write(
        city.join("pack.toml"),
        format!(
            "[pack]\nname = \"fixture\"\nschema = 2\n\n[imports.weforge-method]\nsource = {pack:?}\n"
        ),
    )
    .unwrap();
    fs::write(
        city.join("city.toml"),
        format!(
            "[workspace]\nprovider = \"claude\"\n\n[providers.claude]\nbase = \"builtin:claude\"\n\n[providers.codex]\nbase = \"builtin:codex\"\n\n[[rigs]]\nname = \"rig\"\n\n[rigs.imports.weforge-method]\nsource = {pack:?}\n"
        ),
    )
    .unwrap();
    fs::write(
        city.join(".gc/site.toml"),
        format!("workspace_name = \"fixture\"\n\n[[rig]]\nname = \"rig\"\npath = {rig:?}\n"),
    )
    .unwrap();

    for agent in [
        "weforge-method.mayor",
        "weforge-method.liaison",
        "weforge-method.hand",
        "weforge-method.hand-codex",
        "rig/weforge-method.hand",
        "rig/weforge-method.hand-codex",
    ] {
        let out = std::process::Command::new("gc")
            .arg("--city")
            .arg(&city)
            .args(["prime", "--strict", agent])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", fixture.path())
            .env("GC_HOME", fixture.path().join("gc"))
            .output();
        let out = match out {
            Ok(out) => out,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                assert!(
                    std::env::var_os("NIX_BUILD_TOP").is_none(),
                    "the package's check has no gc to render the hand's prompt"
                );
                eprintln!("skipped: no gc on PATH to render the six prompts");
                return;
            }
            Err(error) => panic!("gc did not run: {error}"),
        };
        let printed = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && !printed.contains("{{"),
            "gc cannot render {agent}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        check_passages(agent, &printed);
        if !agent.contains("hand") {
            continue;
        }
        assert!(
            printed.contains(&format!("gc bd --city {}", city.display())),
            "{agent}: the city's path is not rendered"
        );
        // What a city renders holds no machine's path of the pack's and
        // no pointer to a file the factory does not ship.
        let given = printed
            .replace(&fixture.path().display().to_string(), "")
            .replace(pack, "");
        for name in [
            "/var/mnt/",
            "/var/home/",
            "/home/",
            "/run/secrets",
            "babbie",
            "rad:z",
            "CONTRIBUTING",
        ] {
            assert!(!given.contains(name), "{agent}: renders {name:?}");
        }
        let claim = printed.find("gc hook --claim --json").unwrap();
        for later in ["gc bd show", "gc mail", "weforge-method.loop"] {
            let at = printed
                .find(later)
                .unwrap_or_else(|| panic!("{agent}: missing {later}"));
            assert!(claim < at, "{agent}: {later} comes before the claim");
        }
    }
}
