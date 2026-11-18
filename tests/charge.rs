//! The pack states the charge's record once, as a fragment: the comment by
//! which whoever charges a hand tells it what it is charged with and whether
//! it works alone.

use std::fs;
use std::path::Path;

const SOURCE: &str = "template-fragments/weforge-method-charge-record.template.md";

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    assert!(path.is_file(), "{relative} is missing");
    fs::read_to_string(path).unwrap()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_record_is_a_named_template() {
    let text = read(SOURCE);
    assert!(text.starts_with("{{ define \"weforge-method-charge-record\" -}}\n"));
    assert!(text.trim_end().ends_with("{{- end }}"));
    assert_eq!(text.matches("{{ define").count(), 1, "more than one define");
}

#[test]
fn the_record_has_its_three_lines() {
    let text = read(SOURCE);
    let (_, rest) = text
        .split_once("\n```text\n")
        .expect("the fragment has no fenced `text` block");
    let (block, _) = rest
        .split_once("\n```")
        .expect("the fenced `text` block is not closed");
    assert_eq!(
        block.lines().collect::<Vec<_>>(),
        [
            "Charge for <alias>",
            "Works: alone | with a person",
            "Charge: at <path> | below | with the person",
        ]
    );
    assert_eq!(text.matches("```text").count(), 1, "more than one block");
}

#[test]
fn the_record_says_what_governs() {
    let text = squash(&read(SOURCE));
    for declaration in [
        "newest",
        "own alias",
        "public text",
        "does not guess",
        "waits",
    ] {
        assert!(text.contains(declaration), "missing {declaration:?}");
    }
}

#[test]
fn the_record_names_no_place() {
    let text = read(SOURCE);
    for place in ["/var/", "/home/", "~/", "Babbie"] {
        assert!(!text.contains(place), "the record names {place:?}");
    }
}

const SKILL: &str = "skills/handover/SKILL.md";
const FIRST_MARKER: &str =
    "<!-- the charge's record, as weforge-method-charge-record states it -->";
const LAST_MARKER: &str = "<!-- end of the charge's record -->";
const CALL: &str = r#"{{ template "weforge-method-charge-record" . }}"#;

/// The fragment's body: the text between its define line and its end line.
fn fragment_body() -> String {
    let text = read(SOURCE);
    let (_, rest) = text
        .split_once("{{ define \"weforge-method-charge-record\" -}}")
        .expect("the fragment has no define line");
    let (body, _) = rest
        .rsplit_once("{{- end }}")
        .expect("the fragment has no end line");
    body.trim().to_string()
}

/// What a text that renders the record must hold: the template call once, and
/// no line of the record's own.
fn renders_the_record(text: &str) -> Result<(), String> {
    let calls = text.matches(CALL).count();
    if calls != 1 {
        return Err(format!("holds the template call {calls} times, not once"));
    }
    if text.contains("Charge for <alias>") {
        return Err("holds the line `Charge for <alias>` of its own".to_string());
    }
    Ok(())
}

#[test]
fn the_handover_skill_copies_the_record() {
    let skill = read(SKILL);
    for marker in [FIRST_MARKER, LAST_MARKER] {
        assert_eq!(
            skill.lines().filter(|line| *line == marker).count(),
            1,
            "{SKILL} must hold the line {marker:?} once"
        );
    }
    let (_, rest) = skill.split_once(FIRST_MARKER).unwrap();
    let (copy, _) = rest
        .split_once(LAST_MARKER)
        .unwrap_or_else(|| panic!("{SKILL}: the end marker comes before the first"));
    assert_eq!(
        copy.trim(),
        fragment_body(),
        "the skill's copy of the record differs from the fragment's body"
    );
}

#[test]
fn the_prompt_and_the_role_render_the_record() {
    for relative in [
        "agents/hand/prompt.template.md",
        "template-fragments/weforge-method-mayor.template.md",
    ] {
        if let Err(reason) = renders_the_record(&read(relative)) {
            panic!("{relative} {reason}");
        }
    }
}

#[test]
fn the_check_sees_a_second_call_and_a_line_of_its_own() {
    assert_eq!(renders_the_record(CALL), Ok(()));
    assert!(renders_the_record("").is_err(), "no call must fail");
    assert!(
        renders_the_record(&format!("{CALL}\n\n{CALL}")).is_err(),
        "a second call must fail"
    );
    assert!(
        renders_the_record(&format!("{CALL}\n\nCharge for <alias>\nWorks: alone")).is_err(),
        "a line of the record's own must fail"
    );
}
