//! A city the watch runs in: a strict double of `gc` beside the supervisor's
//! stand-in.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Map, Value, json};

use crate::support::{Harness, Supervisor};

pub struct WakeTest {
    pub h: Harness,
    pub city: PathBuf,
    pub state: PathBuf,
    /// The supervisor's API, which says the city is ready unless a test says
    /// it is starting.
    pub supervisor: Supervisor,
    pub answers: Map<String, Value>,
}

impl WakeTest {
    pub fn new() -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        // The pack's own directory, which no move of the pin changes; the
        // order is given the one its pinned cache names.
        let state = city.join(".gc/runtime/packs/weforge-method");
        fs::create_dir(&city).unwrap();
        fs::create_dir_all(&state).unwrap();
        let supervisor = Supervisor::new(h.root.path());
        // The city's pending list, empty unless a test puts a prompt in it.
        supervisor.pending("city", &[], PROMPT_MARKER);
        Self {
            h,
            city,
            state,
            supervisor,
            answers: Map::new(),
        }
    }

    pub fn answer(&mut self, args: &[&str], answer: Value) {
        let mut full = vec!["--city", self.city.to_str().unwrap()];
        full.extend_from_slice(args);
        let key = json!(["gc", full]).to_string();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(answer);
    }

    pub fn command(&self) -> Command {
        self.program("weforge-wake")
    }

    /// One of the pack's programs, run in this city.
    pub fn program(&self, name: &str) -> Command {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("GC_PACK_STATE_DIR".into(), pinned_dir(&self.city));
        env.insert("GC_HOME".into(), self.supervisor.home.display().to_string());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        // A `curl` double reaches the supervisor's stand-in as the real one.
        env.insert(
            "STUB_CURL_LOOPBACK".into(),
            self.supervisor.endpoint.port.to_string(),
        );
        env.insert("STUB_NUDGES".into(), self.nudge_log().display().to_string());
        // The environment's workspace configuration, absent unless a test
        // writes it, so that no run reads the account's own scratch share.
        env.insert(
            "WEFORGE_WORKSPACE_SETTINGS".into(),
            self.workspace().display().to_string(),
        );
        let mut command =
            Command::new(Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name(name));
        command.current_dir(&self.city).env_clear().envs(env);
        command
    }

    /// The file the wake reads as the environment's workspace configuration.
    pub fn workspace(&self) -> PathBuf {
        self.h.root.path().join("workspace.toml")
    }

    pub fn nudge_log(&self) -> PathBuf {
        self.h.root.path().join("nudges.jsonl")
    }

    /// The nudges the double's gc delivered, in order: who and by which call.
    pub fn nudges(&self) -> Vec<Value> {
        fs::read_to_string(self.nudge_log())
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    pub fn calls(&self) -> Vec<Vec<String>> {
        self.h
            .calls()
            .iter()
            .filter(|call| call["tool"] == "gc")
            .map(|call| {
                assert_eq!(call["argv"][0], "--city");
                assert_eq!(call["argv"][1], self.city.to_str().unwrap());
                call["argv"].as_array().unwrap()[2..]
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_string())
                    .collect()
            })
            .collect()
    }
}

/// The state directory Gas City gives an order of the pack pinned by a
/// version: one named by the cache's hash, which each move of the pin changes.
pub fn pinned_dir(city: &Path) -> String {
    city.join(".gc/runtime/packs")
        .join("7ac9c7c334e26a40bfd726c4ed914a382da9ab47537539ece200bd97239e2dc7")
        .display()
        .to_string()
}

pub fn success(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

pub fn answer_json(t: &mut WakeTest, args: &[&str], value: Value) {
    t.answer(args, json!({"stdout":value.to_string()}));
}

pub fn rigs(t: &mut WakeTest) {
    answer_json(
        t,
        &["rig", "list", "--json"],
        json!({"rigs":[
            {"name":"weforge-method", "prefix":"wm", "hq":false},
            {"name":"weforge", "prefix":"wf", "hq":true}
        ]}),
    );
}

/// What the double's pending prompt shows in its dialog: a mail never holds
/// it, so a test looks for it in every send's arguments.
pub const PROMPT_MARKER: &str = "synthetic-prompt-marker-4f2a";
