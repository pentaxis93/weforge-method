//! The reusable Mayor fragment carries the pack's coordination contract.
//! Carried from `tests/test_fragment.py`.

use std::fs;
use std::path::Path;

use regex::Regex;

fn read_fragment() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("template-fragments/weforge-method-mayor.template.md");
    assert!(path.is_file(), "the Mayor's fragment is missing");
    fs::read_to_string(path).unwrap()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// POSIX-shell word splitting for the plain quoting the fragment uses.
fn shlex(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut quote: Option<char> = None;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some('"'), '\\') => word.extend(chars.next()),
            (Some(_), c) => word.push(c),
            (None, '\'' | '"') => {
                quote = Some(c);
                started = true;
            }
            (None, '\\') => {
                word.extend(chars.next());
                started = true;
            }
            (None, c) if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            (None, c) => {
                word.push(c);
                started = true;
            }
        }
    }
    assert!(quote.is_none(), "unterminated quote in {line:?}");
    if started {
        words.push(word);
    }
    words
}

fn strs(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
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
        "gc ready --json",
        "gc bd --rig <rig>",
        "mail",
        "P1",
        "priority order",
        "city's scope",
        "topology",
        "predecessor",
        "unslung",
        "running",
        "orphan sweep",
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
        "hand session",
        "briefing line",
    ] {
        assert!(commands.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn the_fragment_names_gcs_two_claim_mechanisms() {
    let text = squash(&read_fragment());
    for claim in [
        "A claim whose holder died is released by gc's orphan sweep",
        "one whose lease expired by gc's lease recovery",
        "nothing else in the city releases a claim",
    ] {
        assert!(text.contains(claim), "missing {claim:?}");
    }
    assert!(!text.contains("reclaim"), "the Mayor reclaims no claim");
}

#[test]
fn the_fragment_resumes_a_park_in_place() {
    let text = squash(&read_fragment());
    for resume in [
        "A park's mail names the rig, the task, the step and the reason",
        "through the third door with `waits`",
        "gc --city <city> bd --rig <rig> update <step> --status open --assignee \"\" --unset-metadata gc.work_outcome --unset-metadata gc.failure_reason",
        "`weforge.publish.resumed_at=<UTC>` on its root",
        "reopen `push` (`gc bd reopen`)",
        "`gc weforge-method stop <build root>` and re-sling the same convoy",
        "never an escalation in itself",
        "Do not bypass a park by making another convoy, forcing delivery, or slinging a later part",
    ] {
        assert!(text.contains(resume), "missing {resume:?}");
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
fn a_session_not_started_is_created_again() {
    let text = squash(&read_fragment());
    assert!(text.contains(
        "A session you created that has not started within the reconciler's ten-minute lease is closed and created again."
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
    assert!(text.contains("`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`"));
    assert!(text.contains(
        "0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md"
    ));
}

#[test]
fn convoy_commands_name_the_city_and_keep_delivery_enabled() {
    let text = read_fragment().replace("\\\n", " ");
    let commands: Vec<Vec<String>> = text
        .lines()
        .filter(|line| line.starts_with("gc "))
        .map(shlex)
        .collect();
    assert!(
        !commands.is_empty(),
        "the Mayor needs runnable command examples"
    );
    for command in &commands {
        assert_eq!(command[..3], strs(&["gc", "--city", "<city>"])[..]);
    }
    assert!(commands.contains(&strs(&[
        "gc",
        "--city",
        "<city>",
        "convoy",
        "--rig",
        "<rig>",
        "create",
        "--json",
        "<slug>",
        "<first-task>",
    ])));
    assert!(commands.contains(&strs(&[
        "gc",
        "--city",
        "<city>",
        "convoy",
        "--rig",
        "<rig>",
        "add",
        "<convoy>",
        "<next-task>",
    ])));
    let slings: Vec<&Vec<String>> = commands.iter().filter(|c| c[3] == "sling").collect();
    assert_eq!(slings.len(), 1);
    let sling = slings[0];
    assert_eq!(
        sling[3..8],
        strs(&[
            "sling",
            "<rig>/gc.run-operator",
            "<convoy>",
            "--on",
            "<continuation>"
        ])[..]
    );
    let flags: Vec<&String> = sling[8..].iter().step_by(2).collect();
    assert_eq!(flags.len(), 7);
    assert!(flags.iter().all(|flag| *flag == "--var"));
    let mut values: Vec<&str> = sling[9..].iter().step_by(2).map(String::as_str).collect();
    values.sort();
    values.dedup();
    let mut expected = vec![
        "artifact_root=docs/superpowers/builds/<slug>/",
        "requirements_path=docs/superpowers/builds/<slug>/requirements.md",
        "plan_path=docs/superpowers/builds/<slug>/implementation-plan.md",
        "decomposition_path=docs/superpowers/builds/<slug>/tasks.md",
        "interaction_mode=autonomous",
        "push=true",
        "open_pr=true",
    ];
    expected.sort();
    assert_eq!(values, expected);
}

#[test]
fn the_continuation_is_the_citys_to_name() {
    let text = squash(&read_fragment());
    assert!(text.contains(
        "Here `<continuation>` is the methodology's continuation formula, which the city's \
         prompt names in its section on this city, in the line \"Its methodology's \
         continuation formula is `<name>`\"."
    ));
    for methodology in ["build-from-convoy", "superpowers-build", "superpowers."] {
        assert!(!text.contains(methodology), "names {methodology:?}");
    }
}

#[test]
fn the_mayor_closes_a_completed_change_and_recommends_the_next() {
    let text = squash(&read_fragment());
    for duty in [
        "every part listed in the change's brief is closed",
        "completion condition",
        "recorded merges",
        "close the epic",
        "with that evidence",
        "recommend the next change",
        "briefing",
    ] {
        assert!(text.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn the_fragment_keeps_forge_operations_behind_the_contract() {
    let text = read_fragment();
    assert!(text.contains("weforge-forge"));
    assert!(!text.contains("assets/scripts/forge"));
    let forbidden = Regex::new(r"\b(?:rad|gh)\s|refs/|git push").unwrap();
    assert!(!forbidden.is_match(&text));
    assert!(!text.contains("gascity-pilot"));
    let ids = Regex::new(r"\b(?:wf|wc)-[a-z0-9]+\b").unwrap();
    assert!(!ids.is_match(&text));
}
