//! The pack states the rule of the what and the how once, as one shared
//! fragment, and the liaison's prompt and the Mayor's fragment render it; the
//! hand's prompt does not, and no other text of the pack repeats it. These
//! tests check that machinery and the pointers at the rule, and never the
//! rule's words, so that a revision of the words breaks none of them.

use regex::Regex;
use std::fs;
use std::path::Path;

const SOURCE: &str = "template-fragments/weforge-method-what-and-how.template.md";
const HAND: &str = "agents/hand/prompt.template.md";
const LIAISON: &str = "agents/liaison/prompt.template.md";
const MAYOR: &str = "template-fragments/weforge-method-mayor.template.md";
const HANDOVER: &str = "skills/handover/SKILL.md";
/// The call as the two prompts spell it, which their layout tests read.
const CALL: &str = "{{ template \"weforge-method-what-and-how\" . }}";
/// The pack's text that sessions read, where the rule could be repeated.
const PACK_TEXT: &[&str] = &[
    "AGENTS.md",
    "README.md",
    "docs/reference.md",
    "pack.toml",
    "agents",
    "assets",
    "commands",
    "doctor",
    "formulas",
    "methodologies",
    "orders",
    "skills",
    "template-fragments",
];

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    assert!(path.is_file(), "{relative} is missing");
    fs::read_to_string(path).unwrap()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text of a section from its heading to the next heading of its level.
fn section(text: &str, heading: &str) -> String {
    let marks = heading.split(' ').next().unwrap();
    let (_, rest) = text
        .split_once(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("the section {heading:?} is missing"));
    rest.split(&format!("\n{marks} "))
        .next()
        .unwrap()
        .to_string()
}

/// The rule as the fragment holds it, between its comment and its end.
fn passage() -> String {
    let text = read(SOURCE);
    let (_, rest) = text
        .split_once("*/ -}}\n")
        .expect("the template comment does not close");
    rest.rsplit_once("{{- end }}")
        .expect("the template does not end")
        .0
        .to_string()
}

/// The rule's own heading, without its marks.
fn heading() -> String {
    let passage = passage();
    let first = passage.lines().next().unwrap_or_default();
    first
        .strip_prefix("## ")
        .unwrap_or_else(|| panic!("the rule does not open with its heading: {first:?}"))
        .to_string()
}

/// Text with its markdown emphasis and list marks taken out, and its
/// whitespace squashed, so that a repetition is found whatever its markup.
fn plain(text: &str) -> String {
    squash(&text.replace(['*', '`', '#'], ""))
}

/// A call of the rule however it is spelled: with or without the trimming
/// marks, and with any spacing.
fn calls(text: &str) -> usize {
    Regex::new(r#"\{\{-?\s*template\s+"weforge-method-what-and-how""#)
        .unwrap()
        .find_iter(text)
        .count()
}

/// A definition of the rule however it is spelled.
fn defines(text: &str) -> bool {
    Regex::new(r#"\{\{-?\s*(define|block)\s+"weforge-method-what-and-how""#)
        .unwrap()
        .is_match(text)
}

/// The places in the rule a pointer can name: its headings and the labels of
/// its list items, read from the fragment.
fn places() -> Vec<String> {
    let label = Regex::new(r"^\* \*\*([^(:*]+)").unwrap();
    let mut places = Vec::new();
    for line in passage().lines() {
        if let Some(heading) = line.strip_prefix("## ").or(line.strip_prefix("### ")) {
            places.push(heading.trim().to_string());
        } else if let Some(found) = label.captures(line) {
            places.push(found[1].trim().to_string());
        }
    }
    places
}

/// Every file of the pack's text, with its path.
fn pack_files() -> Vec<(String, String)> {
    fn walk(root: &Path, path: &Path, out: &mut Vec<(String, String)>) {
        if path.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(path)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect();
            entries.sort();
            for entry in entries {
                walk(root, &entry, out);
            }
        } else if let Ok(text) = fs::read_to_string(path) {
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            out.push((relative, text));
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
    for entry in PACK_TEXT {
        let path = root.join(entry);
        assert!(path.exists(), "{entry} is missing");
        walk(root, &path, &mut out);
    }
    out
}

#[test]
fn the_rule_is_one_named_template() {
    let text = read(SOURCE);
    assert!(text.starts_with("{{ define \"weforge-method-what-and-how\" -}}\n"));
    let second = text.lines().nth(1).unwrap_or_default();
    assert!(
        second.starts_with("{{- /*"),
        "the second line is not the template comment: {second:?}"
    );
    assert!(text.trim_end().ends_with("{{- end }}"));
    let define = Regex::new(r"\{\{-?\s*(define|block)\s").unwrap();
    assert_eq!(define.find_iter(&text).count(), 1, "more than one define");
    let call = Regex::new(r"\{\{-?\s*template\s").unwrap();
    assert!(!call.is_match(&text), "the rule calls a template");
    heading();
}

#[test]
fn the_comment_assigns_approval_to_thinking_and_wording_to_revision() {
    let text = read(SOURCE);
    let comment = text
        .split_once("{{- /*")
        .unwrap()
        .1
        .split_once("*/ -}}")
        .unwrap()
        .0;
    let comment = squash(comment).to_lowercase();
    for concept in ["thinking", "2026-11-19", "approve", "wording"] {
        assert!(comment.contains(concept), "the comment lacks {concept:?}");
    }
    for pointer in ["operator's words", "words change"] {
        assert!(
            !comment.contains(pointer),
            "the comment retains {pointer:?}"
        );
    }
}

#[test]
fn only_the_liaison_and_the_mayor_render_the_rule() {
    let mut renderers = Vec::new();
    for (path, text) in pack_files() {
        if path != SOURCE {
            assert!(!defines(&text), "{path} defines the rule again");
        }
        let count = calls(&text);
        if count > 0 {
            assert_eq!(count, 1, "{path} renders the rule more than once");
            renderers.push(path);
        }
    }
    assert_eq!(renderers, [LIAISON, MAYOR], "the rule's renderers");
    assert_eq!(calls(&read(HAND)), 0, "the hand's prompt renders the rule");
}

#[test]
fn no_other_text_repeats_the_rule() {
    // Every clause of six words or more, taken from the fragment itself.
    let passage = passage();
    let clauses: Vec<String> = passage
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(|line| {
            plain(line)
                .split(['.', '?', ';', ':', '—', '(', ')'])
                .map(|clause| clause.trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|clause| clause.split(' ').count() >= 6)
        .collect();
    assert!(
        clauses.len() >= 6,
        "the rule yields too few clauses to check"
    );
    for (path, text) in pack_files() {
        if path == SOURCE {
            continue;
        }
        let text = plain(&text);
        for clause in &clauses {
            assert!(!text.contains(clause.as_str()), "{path} repeats {clause:?}");
        }
    }
}

#[test]
fn the_liaison_renders_the_rule_as_its_own_section() {
    let text = read(LIAISON);
    let (before, after) = text
        .split_once(&format!("\n\n{CALL}\n\n"))
        .expect("the call does not stand alone between blank lines");
    assert!(
        before
            .rsplit("\n## ")
            .next()
            .unwrap()
            .starts_with("The operator's intent and decisions\n"),
        "the rule does not follow the operator's intent and decisions"
    );
    assert!(
        after
            .split("\n## ")
            .next()
            .unwrap()
            .starts_with("### At your crossings\n"),
        "the liaison's own part does not follow the rule under its own heading"
    );
}

#[test]
fn the_mayor_s_fragment_opens_with_the_rule() {
    let text = read(MAYOR);
    assert!(
        text.starts_with(&format!(
            "{{{{ define \"weforge-method-mayor\" -}}}}\n{CALL}\n\n"
        )),
        "the rule does not open the Mayor's fragment"
    );
    let own = section(&text, "### At the Mayor's crossings");
    assert!(
        own.contains("\n## Your WeForge role\n"),
        "the Mayor's role does not follow its own part of the rule"
    );
}

#[test]
fn the_pointers_name_the_rule() {
    let heading = heading();
    let liaison = read(LIAISON);
    let mayor = read(MAYOR);
    for (place, text, pointer) in [
        (
            "the liaison's mail",
            section(&liaison, "## Your mail"),
            format!("`## {heading}`"),
        ),
        (
            "the Mayor's section on the liaison",
            section(&mayor, "### The liaison"),
            format!("`## {heading}`"),
        ),
        ("the handover skill", read(HANDOVER), format!("`{heading}`")),
    ] {
        assert!(
            squash(&text).contains(&pointer),
            "{place} does not point at {pointer}"
        );
    }
    // A part that puts the rule's test to its lines names a place in the rule,
    // and every heading it names is one the rule or its own file holds. The
    // places are read from the fragment, so the check rests on no wording.
    let places = places();
    let span = Regex::new(r"`([^`]+)`").unwrap();
    for (place, file, text) in [
        (
            "the liaison's mail",
            &liaison,
            section(&liaison, "## Your mail"),
        ),
        (
            "the Mayor's own part",
            &mayor,
            section(&mayor, "### At the Mayor's crossings")
                .split("\n## ")
                .next()
                .unwrap()
                .to_string(),
        ),
    ] {
        let named: Vec<String> = span
            .captures_iter(&squash(&text))
            .map(|found| found[1].to_string())
            .collect();
        let in_rule = |name: &str| {
            let bare = name.trim_start_matches('#').trim();
            places.iter().any(|place| place == bare)
        };
        assert!(
            named.iter().any(|name| in_rule(name)),
            "{place} names no place in the rule"
        );
        for name in named.iter().filter(|name| name.starts_with('#')) {
            assert!(
                in_rule(name) || file.contains(&format!("\n{name}\n")),
                "{place} names the heading {name:?}, which neither the rule nor its file holds"
            );
        }
    }
}

#[test]
fn the_handover_skill_keeps_no_test_of_its_own() {
    let text = read(HANDOVER);
    assert!(
        !text.contains("{{"),
        "the skill holds template syntax, which a skill does not render"
    );
    assert!(
        !text.contains("## One test"),
        "the skill keeps a test of its own"
    );
    assert!(
        text.contains("\n## Five ways a handover goes wrong\n"),
        "the skill does not keep its five ways"
    );
}
