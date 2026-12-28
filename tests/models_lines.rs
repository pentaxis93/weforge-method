//! The table of models and the lines written from it for Gas City. What Gas
//! City says of the city comes from a stand-in `gc`.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};
use weforge_method::models::in_force::{self, Options};
use weforge_method::models::table::Table;

#[path = "support/stand_in.rs"]
mod stand_in;

const TABLE: &str = r#"
effort = "high"
[models.claude]
heavyweight = "opus"
middleweight = "sonnet"
[models.codex]
heavyweight = "sol"
[models.antigravity]
heavyweight = "neon-high"
[start]
tier = "heavyweight"
on = "claude"
effort = { codex = "medium" }
[kinds.implement]
tier = "middleweight"
on = "claude"
roles = ["gc.publisher"]
why = "w"
[kinds.review]
tier = "heavyweight"
on = "antigravity"
roles = ["gc.judge"]
why = "w"
"#;

fn read(text: &str) -> Result<Table, String> {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("models.toml");
    fs::write(&file, text).unwrap();
    Table::read(&file)
}

#[test]
fn a_table_that_breaks_a_rule_is_refused() {
    read(TABLE).unwrap();
    for (from, to, why) in [
        (
            "on = \"claude\"\neffort",
            "on = \"cluade\"\neffort",
            "is no harness",
        ),
        ("effort = \"high\"", "effort = \"hihg\"", "is no effort"),
        ("on = \"antigravity\"", "on = \"claude\"", "one maker"),
        ("\"gc.judge\"", "\"gc.publisher\"", "listed twice"),
        ("why = \"w\"", "why = \" \"", "no reason"),
        (
            "middleweight = \"sonnet\"",
            "",
            "names no middleweight model",
        ),
        (
            "tier = \"middleweight\"\non = \"claude\"",
            "tier = \"middleweight\"",
            "needs on",
        ),
        ("[start]", "[starts]", "unknown field"),
    ] {
        let error = read(&TABLE.replacen(from, to, 1)).expect_err(why);
        assert!(error.contains(why), "{why}: {error}");
    }
}

/// An agent of the fixture: its rig, bare name, qualified name and provider,
/// and what it should be written.
type Agent = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Value,
);

fn agents() -> Vec<Agent> {
    let claude = |model: &str| json!(["claude", {"model": model, "effort": "high"}]);
    vec![
        (
            "r",
            "publisher",
            "r/gc.publisher",
            "codex",
            claude("sonnet"),
        ),
        ("", "planner", "gc.planner", "codex", claude("opus")),
        (
            "r",
            "judge",
            "r/gc.judge",
            "codex",
            json!(["antigravity", {"model": "neon-high"}]),
        ),
        (
            "r",
            "codex",
            "r/codex",
            "codex",
            json!(["codex", {"model": "sol", "effort": "medium"}]),
        ),
        (
            "r",
            "hand",
            "r/pack.hand",
            "hand",
            json!(["hand", {"model": "opus", "effort": "high"}]),
        ),
        (
            "r",
            "control-dispatcher",
            "r/core.control-dispatcher",
            "",
            Value::Null,
        ),
    ]
}

struct City {
    dir: tempfile::TempDir,
    env: HashMap<OsString, OsString>,
}

impl City {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let city = dir.path().join("city");
        let file = in_force::path(&city);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::create_dir(dir.path().join("bin")).unwrap();
        fs::write(
            &file,
            "# weforge-policy apply writes this file; city.toml includes it.\n",
        )
        .unwrap();
        let include = format!("include = [{:?}]\n", file.display().to_string());
        fs::write(city.join("city.toml"), include).unwrap();
        fs::write(city.join("models.toml"), TABLE).unwrap();
        let path = std::env::var("PATH").unwrap();
        let path = format!("{}:{path}", dir.path().join("bin").display());
        let env = HashMap::from([("PATH".into(), path.into())]);
        let city = Self { dir, env };
        city.answers(&agents(), &agents());
        let at = city.dir.path().display();
        stand_in::stand_in(
            &city.dir.path().join("bin/gc"),
            &format!(
                r#"
city=$2; shift 2
case "$1 $2" in
"config show")
    cp "$city/city.toml" {at}/seen.toml
    if grep -qs 'patches.agent' "$city/models-candidate.toml"; then cat {at}/loaded.json
    else cat {at}/bare.json; fi ;;
"agent list") cat "$city/listing.json" ;;
"reload --soft") echo >> {at}/reloads; [ ! -e {at}/no-reload ] ;;
esac
"#
            ),
        );
        city
    }

    /// What `gc` answers: the agents listed, and those the loaded lines give.
    /// A city's listing is its own, which its shadow links.
    fn answers(&self, listed: &[Agent], loaded: &[Agent]) {
        let listing: Vec<Value> = listed
            .iter()
            .map(|(dir, name, qualified, provider, _)| {
                json!({"dir": dir, "name": name, "qualified_name": qualified, "provider": provider})
            })
            .collect();
        let shown = |written: bool| {
            let agents: Vec<Value> = loaded
                .iter()
                .map(|(dir, name, _, provider, runs)| match runs {
                    Value::Array(runs) if written => {
                        json!({"Dir": dir, "Name": name, "Provider": runs[0], "OptionDefaults": runs[1]})
                    }
                    _ => json!({"Dir": dir, "Name": name, "Provider": provider}),
                })
                .collect();
            json!({"config": {
                "Agents": agents,
                "Workspace": {"Provider": "codex"},
                "Providers": {
                    "claude": {"Base": "builtin:claude", "OptionDefaults": {"model": "opus", "effort": "high"}},
                    "codex": {"Base": "builtin:codex", "OptionDefaults": {"model": "sol", "effort": "medium"}},
                    "antigravity": {"Base": "builtin:antigravity"},
                    "hand": {"Base": "claude"},
                },
            }})
        };
        let write = |name: &str, value: Value| {
            fs::write(self.dir.path().join(name), value.to_string()).unwrap();
        };
        write("city/listing.json", json!({"agents": listing}));
        write("bare.json", shown(false));
        write("loaded.json", shown(true));
    }

    fn path(&self) -> PathBuf {
        self.dir.path().join("city")
    }

    fn refresh(&self, options: Options) -> Result<(), String> {
        in_force::refresh(&self.path(), &self.env, &options)
    }

    fn file(&self) -> String {
        fs::read_to_string(in_force::path(&self.path())).unwrap()
    }

    fn reloads(&self) -> usize {
        fs::read_to_string(self.dir.path().join("reloads")).map_or(0, |text| text.lines().count())
    }
}

/// Each agent line of the file as `rig name provider model effort`.
fn lines(file: &str) -> Vec<String> {
    let file: toml::Table = file.parse().unwrap();
    let text = |value: Option<&toml::Value>| {
        value
            .and_then(toml::Value::as_str)
            .unwrap_or("-")
            .to_owned()
    };
    file["patches"]["agent"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            let option = |key| text(line["option_defaults"].get(key));
            let [rig, name, provider] = ["rig", "name", "provider"].map(|key| text(line.get(key)));
            format!(
                "{rig} {name} {provider} {} {}",
                option("model"),
                option("effort")
            )
        })
        .collect()
}

#[test]
fn the_lines_say_what_the_table_says_for_each_agent() {
    let city = City::new();
    city.refresh(Options::default()).unwrap();
    assert_eq!(
        lines(&city.file()),
        [
            "* codex codex sol medium",
            "* gc.judge antigravity neon-high -",
            "* gc.planner claude opus high",
            "* gc.publisher claude sonnet high",
            "* pack.hand hand opus high",
        ]
    );
    // The shadow leaves out the file in force and takes the candidate.
    let seen = fs::read_to_string(city.dir.path().join("seen.toml")).unwrap();
    assert!(
        seen.contains("include = [\"models-candidate.toml\"]"),
        "{seen}"
    );
    assert_eq!(city.reloads(), 1);
    assert_eq!(
        fs::read_dir(city.dir.path())
            .unwrap()
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".city.models-")
            })
            .count(),
        0
    );
}

#[test]
fn a_refused_table_or_result_leaves_the_last_lines() {
    let city = City::new();
    city.refresh(Options::default()).unwrap();
    let good = city.file();

    fs::write(city.path().join("models.toml"), "effort = ").unwrap();
    city.refresh(Options::default())
        .expect_err("a table cut short");

    let table = TABLE.replace("\"sonnet\"", "\"sonnet-next\"");
    fs::write(city.path().join("models.toml"), table).unwrap();
    let error = city
        .refresh(Options::default())
        .expect_err("Gas City keeps the old model");
    assert!(
        error.contains("r/gc.publisher: written claude sonnet-next high"),
        "{error}"
    );

    assert_eq!(city.file(), good);
    assert_eq!(city.reloads(), 1);
}

#[test]
fn a_reload_that_was_not_answered_is_asked_again() {
    let city = City::new();
    fs::write(city.dir.path().join("no-reload"), "").unwrap();
    city.refresh(Options::default()).expect_err("no answer");
    fs::remove_file(city.dir.path().join("no-reload")).unwrap();
    city.refresh(Options::default()).unwrap();
    city.refresh(Options::default()).unwrap();
    assert_eq!(city.reloads(), 2);
}

#[test]
fn a_role_the_next_pack_lacks_gets_no_line() {
    let city = City::new();
    // The next city lists the same agents less the publisher.
    let mut kept = agents();
    kept.retain(|agent| agent.1 != "publisher");
    let next = City::new();
    next.answers(&kept, &kept);
    city.refresh(Options {
        next: Some(next.path()),
        ..Options::default()
    })
    .unwrap();
    assert!(!city.file().contains("gc.publisher"), "{}", city.file());
}

#[test]
fn check_writes_nothing() {
    let city = City::new();
    let before = city.file();
    city.refresh(Options {
        check: true,
        ..Options::default()
    })
    .unwrap();
    assert_eq!(city.file(), before);
    assert!(!city.path().join(".gc/weforge-models/lock").exists());
    assert_eq!(city.reloads(), 0);
}
