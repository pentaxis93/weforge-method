//! How Gas City starts each of the pack's agents, and the channel the Mayor and
//! the liaison speak through. What their prompts hold is `render.rs`'s.

use std::fs;
use std::path::Path;

use toml::{Table, Value};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn table(path: &str) -> Table {
    let text =
        fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.parse().unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_mayor_and_the_liaison_are_the_city_s_each_in_a_directory_of_its_own() {
    for name in ["mayor", "liaison"] {
        let agent = table(&format!("agents/{name}/agent.toml"));
        assert_eq!(agent["scope"].as_str(), Some("city"), "{name}");
        assert_eq!(
            agent["work_dir"].as_str(),
            Some(format!(".gc/agents/{name}").as_str())
        );
    }
    // Every start of the liaison is a first start, and the harness keeps no
    // memory beside the notebook.
    let liaison = table("agents/liaison/agent.toml");
    assert_eq!(liaison["wake_mode"].as_str(), Some("fresh"));
    assert_eq!(
        liaison["env"]["CLAUDE_CODE_DISABLE_AUTO_MEMORY"].as_str(),
        Some("1")
    );
}

/// A hand takes its work from its own hook. A template that Gas City may size
/// would start pool workers under a hand's prompt.
#[test]
fn no_hand_template_can_spawn_a_pool_worker() {
    let mut hands = 0;
    for entry in fs::read_dir(Path::new(ROOT).join("agents")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if !name.starts_with("hand") {
            continue;
        }
        hands += 1;
        let agent = table(&format!("agents/{name}/agent.toml"));
        for key in ["min_active_sessions", "max_active_sessions"] {
            assert_eq!(
                agent.get(key).and_then(Value::as_integer),
                Some(0),
                "{name} {key}"
            );
        }
        assert_eq!(agent["provider"].as_str(), Some(name.as_str()), "{name}");
        assert_eq!(agent["wake_mode"].as_str(), Some("fresh"), "{name}");
        if name != "hand-on-antigravity" {
            assert_eq!(agent["prompt_mode"].as_str(), Some("arg"), "{name}");
        }
        assert_eq!(
            agent["work_dir"].as_str(),
            Some(
                "{{ if .RigRoot }}{{.RigRoot}}/worktrees{{ else }}{{.CityRoot}}/.gc/worktrees{{ end }}/{{.AgentBase}}"
            ),
            "{name}"
        );
    }
    assert!(hands > 0);
}

/// The channel reads its ping file itself, so its declaration expands nothing
/// a city would have to set.
#[test]
fn the_mayor_and_the_liaison_run_the_channel_and_expand_nothing() {
    for name in ["mayor", "liaison"] {
        let channel = table(&format!("agents/{name}/mcp/weforge-channel.toml"));
        assert_eq!(channel["name"].as_str(), Some("weforge-channel"), "{name}");
        assert_eq!(
            channel["command"].as_str(),
            Some("weforge-channel"),
            "{name}"
        );
        assert_eq!(
            channel["args"].as_array(),
            Some(&vec![Value::from("serve")]),
            "{name}"
        );
        assert!(!channel.contains_key("env"), "{name}");
        assert!(!channel.to_string().contains("{{"), "{name}");
    }
}
