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
