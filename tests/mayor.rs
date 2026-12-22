//! The Mayor arrives from the pack: its agent, its prompt with the slots an
//! owner fills, and its channel in a working directory of its own.

use std::fs;
use std::path::Path;

use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PROMPT: &str = "agents/mayor/prompt.template.md";
const CHARTER_SLOT: &str =
    r#"{{- with templateFirst . "mayor-charter" }}{{ . }}{{ "\n\n" }}{{- end -}}"#;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn table(path: &str) -> Table {
    read(path).parse().unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_mayor_is_city_scoped_in_its_own_directory() {
    let agent = table("agents/mayor/agent.toml");
    assert_eq!(agent["scope"].as_str(), Some("city"));
    assert_eq!(agent["work_dir"].as_str(), Some(".gc/agents/mayor"));
    assert!(!agent["description"].as_str().unwrap().is_empty());
}

#[test]
fn the_prompt_opens_with_the_charter_s_slot() {
    let prompt = read(PROMPT);
    let mut lines = prompt.lines();
    assert_eq!(lines.next(), Some(CHARTER_SLOT));
    assert!(lines.next().unwrap().starts_with("{{- /*"));
    // The comment closes before the copy of Gas City's template begins, and
    // the slot renders nothing without a charter, so the file defines no
    // fallback of its own.
    assert!(prompt.contains("*/ -}}\n# Mayor\n"));
    assert!(!prompt.contains("mayor-charter-none"));
    assert!(!prompt.contains("define \"mayor-charter\""));
}

#[test]
fn the_prompt_names_no_city_s_facts() {
    let prompt = read(PROMPT);
    for fact in [
        "/var/",
        "/home/",
        "/run/secrets",
        "Babbie",
        "Oreb",
        "Mani",
        "metal-1",
        "compute-1",
        "weforge-commons",
        "weforge-infra",
        "weforge-explorer",
        "weforge-internal",
        "`weforge`",
        "rad:z",
        "ADR",
        "wf-",
        "deploy",
        "ssh ",
    ] {
        assert!(!prompt.contains(fact), "the prompt says {fact}");
    }
}

#[test]
fn the_prompt_takes_the_city_from_gas_city() {
    let prompt = read(PROMPT);
    for text in [
        "{{ .CityRoot }}",
        "gc rig list",
        "marked HQ",
        "templateFirst . \"city-facts\"",
        "templateFirst . \"weforge-methodology\"",
        "{{ template \"weforge-method-mayor\" . }}",
        "mayor-slash-note-default",
    ] {
        assert!(prompt.contains(text), "the prompt lacks {text}");
    }
    assert!(!prompt.contains(".IssuePrefix"));
    // A city fresh from the template has no prefix in its site.toml.
    assert!(!prompt.contains("site.toml"));
    // The city's facts come before the methodology's line, and both before the
    // role's duties.
    let at = |text: &str| prompt.find(text).unwrap();
    assert!(at("\"city-facts\"") < at("\"weforge-methodology\""));
    assert!(at("\"weforge-methodology\"") < at("\"weforge-method-mayor\""));
}

#[test]
fn the_channel_is_the_mayor_s_and_expands_nothing() {
    let path = "agents/mayor/mcp/weforge-channel.toml";
    let channel = table(path);
    assert_eq!(channel["name"].as_str(), Some("weforge-channel"));
    assert_eq!(channel["command"].as_str(), Some("weforge-channel"));
    assert_eq!(
        channel["args"].as_array().unwrap(),
        &[toml::Value::from("serve")]
    );
    assert!(!channel.contains_key("env"));
    assert!(!read(path).contains("{{"));
}

#[test]
fn the_methodology_line_is_the_integration_s() {
    let fragment =
        read("methodologies/superpowers/template-fragments/weforge-methodology.template.md");
    assert!(fragment.starts_with("{{ define \"weforge-methodology\" -}}\n"));
    assert!(
        fragment
            .contains("Its methodology's continuation formula is `superpowers-build-from-convoy`.")
    );
    assert!(!read(PROMPT).contains("superpowers"));
}
