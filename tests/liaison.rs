//! The liaison's agent, its prompt and its channel.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const CHARTER_LINE: &str =
    r#"{{- with templateFirst . "liaison-charter" }}{{ . }}{{ "\n\n" }}{{- end -}}"#;
const COMMONS_ID: &str = "rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY";

fn directory() -> PathBuf {
    Path::new(ROOT).join("agents").join("liaison")
}

fn read(path: &Path) -> String {
    assert!(path.is_file(), "{} is missing", path.display());
    fs::read_to_string(path).unwrap()
}

fn prompt() -> String {
    read(&directory().join("prompt.template.md"))
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_liaison_is_city_scoped_in_its_own_directory() {
    let agent: Table = read(&directory().join("agent.toml")).parse().unwrap();
    assert_eq!(
        agent["description"].as_str(),
        Some(
            "The operator's standing session: talks with the operator and carries their word to the Mayor"
        )
    );
    assert_eq!(agent["scope"].as_str(), Some("city"));
    assert_eq!(agent["work_dir"].as_str(), Some(".gc/agents/liaison"));
    for key in ["prompt_mode", "args", "patch"] {
        assert!(!agent.contains_key(key), "the agent has no {key}");
    }
    assert!(directory().join("prompt.template.md").is_file());
}

#[test]
fn the_prompt_opens_with_the_charter_s_slot() {
    let text = prompt();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(CHARTER_LINE));
    assert!(
        lines.next().is_some_and(|line| line.starts_with("{{- /*")),
        "a template comment follows the charter's line"
    );
}

#[test]
fn the_strategy_passage_renders_only_with_the_entry() {
    let text = prompt();
    let open = "{{- $tool := templateFirst . \"strategy-tool\" }}\n{{- if $tool }}";
    assert_eq!(text.matches("$tool :=").count(), 1);
    let at = text.find(open).expect("the passage opens on the tool");
    assert!(text.trim_end().ends_with("{{- end }}"));
    assert_eq!(text.matches("{{- if $tool }}").count(), 1);
    let before = &text[..at];
    assert!(
        !before.contains("$tool"),
        "the entry is rendered only inside"
    );
    let passage = squash(&text[at + open.len()..]);
    assert!(passage.contains("{{ $tool }}"));
    for phrase in [
        "where the operator shapes",
        "your conversation itself",
        "the tool's own instructions",
        "serving strategy hooks is for the Mayor",
        "you serve none",
        "cannot reach the tool",
        "fresh start",
    ] {
        assert!(passage.contains(phrase), "the passage lacks: {phrase}");
    }
}

#[test]
fn the_prompt_declares_what_the_liaison_never_does() {
    let text = squash(&prompt());
    for phrase in [
        "You dispatch nothing",
        "You file no work",
        "You close no bead that is the Mayor's or another session's to close",
        "You have no `escalate` tool",
        "You send nothing to `human`",
        "You serve no strategy hook",
    ] {
        assert!(text.contains(phrase), "the prompt lacks: {phrase}");
    }
}

#[test]
fn the_prompt_names_its_commands_tool_and_standing_bead() {
    let text = squash(&prompt());
    for phrase in [
        "/weforge-method.leave-note",
        "/weforge-method.fresh-start",
        "weforge-method.handover",
        "`alert`",
        "`standing-word`",
        "gc weforge-method capacity",
        "CONTRIBUTING.md",
        COMMONS_ID,
    ] {
        assert!(text.contains(phrase), "the prompt lacks: {phrase}");
    }
}

#[test]
fn the_prompt_names_no_tool_host_person_or_path() {
    let text = prompt();
    let words = Regex::new(
        r"(?i)\b(babbie|metal-1|compute-1|oreb|mani|claude|anthropic|openai|gpt|gemini|codex|opus|sonnet|haiku|fable)\b",
    )
    .unwrap();
    assert_eq!(words.find(&text).map(|m| m.as_str()), None);
    for part in [".ts.net", "/home/", "/var/", "/run/secrets", "~/"] {
        assert!(!text.contains(part), "the prompt names: {part}");
    }
    for found in Regex::new(r"rad:\w+").unwrap().find_iter(&text) {
        assert_eq!(found.as_str(), COMMONS_ID, "only the commons' ID is named");
    }
}

#[test]
fn the_channel_is_the_liaison_s_and_names_no_path() {
    let path = directory()
        .join("mcp")
        .join("weforge-channel.template.toml");
    let text = read(&path);
    let channel: Table = text.parse().unwrap();
    assert_eq!(channel["name"].as_str(), Some("weforge-channel"));
    assert!(
        channel["description"]
            .as_str()
            .is_some_and(|d| !d.is_empty())
    );
    assert_eq!(channel["command"].as_str(), Some("weforge-channel"));
    let args: Vec<_> = channel["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap())
        .collect();
    assert_eq!(args, ["serve"]);
    let env = channel["env"].as_table().unwrap();
    assert_eq!(env.len(), 1);
    assert_eq!(
        env["WEFORGE_CHANNEL_ESCALATION_PING"].as_str(),
        Some("{{ .WEFORGE_CHANNEL_ESCALATION_PING }}")
    );
    for part in ["/home/", "/var/", "/run/", "~/", ".ts.net"] {
        assert!(!text.contains(part), "the channel names: {part}");
    }
}
