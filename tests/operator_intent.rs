//! The pack holds the rule on what crosses from the operator's conversation
//! once, as a fragment, and the hand's prompt renders it in its charge.

use std::fs;
use std::path::Path;

const SOURCE: &str = "template-fragments/weforge-method-operator-intent.template.md";
const HAND: &str = "agents/hand/prompt.template.md";
const LIAISON: &str = "agents/liaison/prompt.template.md";
const MAYOR: &str = "template-fragments/weforge-method-mayor.template.md";
const CALL: &str = "{{ template \"weforge-method-operator-intent\" . }}";

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    assert!(path.is_file(), "{relative} is missing");
    fs::read_to_string(path).unwrap()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_rule_is_one_named_template() {
    let text = read(SOURCE);
    assert!(text.starts_with("{{ define \"weforge-method-operator-intent\" -}}\n"));
    let second = text.lines().nth(1).unwrap_or_default();
    assert!(
        second.starts_with("{{- /*"),
        "the second line is not the template comment: {second:?}"
    );
    assert!(text.trim_end().ends_with("{{- end }}"));
    assert_eq!(text.matches("{{ define").count(), 1, "more than one define");
    assert!(!text.contains("{{ template"), "the rule calls a template");
    assert!(
        text.lines().all(|line| !line.starts_with('#')),
        "the rule has a heading of its own"
    );
}

#[test]
fn the_rule_says_what_crosses_and_how_a_decision_is_recorded() {
    let text = squash(&read(SOURCE));
    for declaration in [
        "The operator owns what the city is to achieve and why",
        "most of what they say is conversation",
        "They talk freely because you take from it only what they mean",
        "Two things cross",
        "Their intent",
        "the goal, the constraints and the reason",
        "in your own words, so that a session that was not in the conversation can act on it",
        "Their decisions",
        "a priority, the route among changes, a change to open, an answer to a proposal, an approval, a choice among options put to them",
        "When you judge that the operator has decided, write the decision on the bead it concerns",
        "what was decided, the reason, that it is the operator's, and the date",
        "tell the operator in one line what you recorded",
        "A correction is a later comment that says what it replaces",
        "it is the one that holds",
        "the first stays",
        "Where they gave no reason, ask for it in the same exchange, before you record the decision",
        "a decision recorded without its reason is read afterwards as a rule",
        "The reason is theirs to give, so you supply none",
        "where the exchange ends without one, the record says that none was given",
        "Where you are unsure whether they decided, ask them then, in the conversation",
        "Quote the operator only where the words are themselves the constraint",
        "a name, a figure, a text to be used as written, or a phrase they say must stand as said",
    ] {
        assert!(text.contains(declaration), "missing {declaration:?}");
    }
}

#[test]
fn the_last_paragraph_names_the_quoting_rule() {
    let text = read(SOURCE);
    let body = text.trim_end().trim_end_matches("{{- end }}").trim_end();
    let last = body.rsplit("\n\n").next().unwrap();
    assert!(
        squash(last).contains("quoting rule"),
        "the last paragraph does not name the quoting rule: {last:?}"
    );
}

#[test]
fn the_hand_renders_the_rule_in_its_charge() {
    let text = read(HAND);
    assert_eq!(text.matches(CALL).count(), 1, "the call is not made once");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = charge.split("\n## ").next().unwrap();
    assert!(charge.contains(CALL), "the call is not in `## Your charge`");
    assert!(
        charge.contains(&format!("\n\n{CALL}\n\n")),
        "the call is not alone between blank lines"
    );
}

#[test]
fn the_liaison_renders_the_rule() {
    let text = read(LIAISON);
    assert_eq!(text.matches(CALL).count(), 1, "the call is not made once");
    let section = text
        .split_once("\n## The operator's intent and decisions")
        .expect("the section is missing")
        .1;
    let section = section.split("\n## ").next().unwrap();
    assert!(
        section.contains(&format!("\n\n{CALL}\n\n")),
        "the call is not alone between blank lines in the section"
    );
}

#[test]
fn the_mayor_s_fragment_renders_the_rule_in_record_first() {
    let text = read(MAYOR);
    assert_eq!(text.matches(CALL).count(), 1, "the call is not made once");
    let section = text
        .split_once("\n### Record first\n")
        .expect("the section is missing")
        .1;
    let section = section.split("\n### ").next().unwrap();
    let (before, after) = section
        .split_once(CALL)
        .expect("the call is not in `### Record first`");
    assert!(
        !before.trim().contains("\n\n"),
        "the call is not directly after the section's first paragraph"
    );
    assert!(
        before.ends_with("\n\n") && after.starts_with("\n\n"),
        "the call is not alone between blank lines"
    );
    let sentence = squash(after.trim_start().split("\n\n").next().unwrap()).to_lowercase();
    for part in [
        "a question",
        "conversation",
        "holds no work that is running",
    ] {
        assert!(
            sentence.contains(part),
            "the sentence after the call is missing {part:?}: {sentence:?}"
        );
    }
}

#[test]
fn no_prompt_repeats_the_rule() {
    // One phrase from each of the rule's paragraphs but its opening sentence,
    // which the statements of ownership share.
    let source = squash(&read(SOURCE));
    let prompts: Vec<(&str, String)> = [HAND, LIAISON, MAYOR]
        .into_iter()
        .map(|path| (path, squash(&read(path))))
        .collect();
    for phrase in [
        "most of what they say is conversation",
        "Carry it in your own words",
        "tell the operator in one line",
        "Quote the operator only where",
    ] {
        assert!(source.contains(phrase), "the rule lacks {phrase:?}");
        for (path, text) in &prompts {
            assert!(!text.contains(phrase), "{path} repeats {phrase:?}");
        }
    }
}
