//! The model policy: the vocabulary the city's `capacity.toml` is read
//! against, the pack's defaults for it, and the resolver that turns a kind of
//! work into a provider, a model and an effort.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::capacity::Env;
use crate::capacity::table::{Class, Table};

pub mod admit;
pub mod check;
pub mod fragment;
pub mod hands;
pub mod lead;
pub mod look;
pub mod program;
pub mod record;
pub mod records;
pub mod resolve;
pub mod room;
pub mod run;
pub mod shadow;
pub mod shell;

/// The kinds of work, the pack's fixed vocabulary. A city sets a kind's tier,
/// reason, tie and roles, and adds no kind of its own.
pub const KINDS: [&str; 9] = [
    "design",
    "plan",
    "critique",
    "orchestrate",
    "implement",
    "review",
    "research",
    "upkeep",
    "deploy",
];

/// The pack's harness agent types. Claude's hand-authored overlay files and
/// Codex's declarations use these names and descriptions, leaving model and
/// effort to the city's policy.
pub const AGENT_TYPES: [(&str, &str); 9] = [
    (
        "weforge-method-design",
        "Work of kind design. The city's policy sets its model.",
    ),
    (
        "weforge-method-plan",
        "Work of kind plan. The city's policy sets its model.",
    ),
    (
        "weforge-method-critique",
        "Work of kind critique. The city's policy sets its model.",
    ),
    (
        "weforge-method-orchestrate",
        "Work of kind orchestrate. The city's policy sets its model.",
    ),
    (
        "weforge-method-implement",
        "Work of kind implement. The city's policy sets its model.",
    ),
    (
        "weforge-method-review",
        "Work of kind review. The city's policy sets its model.",
    ),
    (
        "weforge-method-research",
        "Work of kind research. The city's policy sets its model.",
    ),
    (
        "weforge-method-upkeep",
        "Work of kind upkeep. The city's policy sets its model.",
    ),
    (
        "weforge-method-deploy",
        "Work of kind deploy. The city's policy sets its model.",
    ),
];

fn quote(text: &str) -> String {
    toml::Value::String(text.to_owned()).to_string()
}

/// Codex's research floor, speed setting, admission hooks and agent types.
pub(crate) fn codex_policy_args(
    policy: &crate::capacity::table::Policy,
    floor: &resolve::Resolved,
) -> Vec<String> {
    let mut settings = vec![
        format!("agents.default_subagent_model={}", quote(&floor.model)),
        format!(
            "agents.default_subagent_reasoning_effort={}",
            quote(&floor.effort)
        ),
    ];
    if policy.speed == "standard" {
        settings.push("features.fast_mode=false".into());
    }
    let hook = r#"{type="command",command="weforge-policy admit",timeout=10}"#;
    for (event, matchers) in [
        ("SessionStart", vec![None]),
        ("PreToolUse", vec![Some(".*spawn_agent"), Some("Bash")]),
        ("SubagentStart", vec![None]),
    ] {
        let entries: Vec<_> = matchers
            .iter()
            .map(|matcher| {
                let matcher = matcher
                    .map(|value| format!("matcher={},", quote(value)))
                    .unwrap_or_default();
                format!("{{{matcher}hooks=[{hook}]}}")
            })
            .collect();
        settings.push(format!("hooks.{event}=[{}]", entries.join(",")));
    }
    for (name, description) in AGENT_TYPES {
        settings.push(format!("agents.{name}.description={}", quote(description)));
    }
    std::iter::once("--dangerously-bypass-hook-trust".to_owned())
        .chain(
            settings
                .into_iter()
                .flat_map(|setting| ["-c".to_owned(), setting]),
        )
        .collect()
}

const ORDINARY_KINDS: [&str; 4] = ["research", "implement", "review", "critique"];

/// The Mayor and a person at a terminal may give any kind of work or make a move.
pub(super) fn privileged(env: &Env) -> bool {
    env.get(OsStr::new("GC_ALIAS"))
        .is_none_or(|alias| alias == "mayor")
}

/// Apply the caller's kind permissions at both the agent tool and `policy run`.
pub(super) fn may_give(env: &Env, kind: &str) -> Result<(), &'static str> {
    if privileged(env) || ORDINARY_KINDS.contains(&kind) {
        Ok(())
    } else {
        Err("this session may give only research, implement, review or critique")
    }
}

/// The efforts a class may take, lowest first: the five Claude Code takes and
/// the five Codex's catalog lists for every model the city names.
pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

/// The Claude short name of each class: the four names Claude Code's agent
/// tool takes, one for each class.
pub const SHORT_NAMES: [(Class, &str); 4] = [
    (Class::Premium, "fable"),
    (Class::Heavyweight, "opus"),
    (Class::Middleweight, "sonnet"),
    (Class::Lightweight, "haiku"),
];

/// The variable `policy run` gives the harness it starts: the id of the `run`
/// line it started under. The harness's hooks inherit it, and `admit` writes
/// it on the harness's `session` lines, by which `look` joins the two.
pub const RUN_ID_ENV: &str = "WEFORGE_POLICY_RUN";

/// The hand templates, whose kind comes from the charge.
pub const HAND: &str = "weforge-method.hand";
pub const CODEX_HAND: &str = "weforge-method.hand-codex";

pub fn is_hand_template(template: &str) -> bool {
    let name = template.rsplit('/').next().unwrap_or(template);
    matches_role("hand", name) || matches_role("hand-codex", name) || new_hand_template(name)
}

pub fn new_hand_template(name: &str) -> bool {
    crate::harness::ALL.iter().any(|harness| {
        matches_role(
            harness.hand_template.trim_start_matches("weforge-method."),
            name,
        )
    })
}

/// The provider a hand's template starts its harness on: Codex for the Codex
/// hand's, Claude for the hand's.
pub fn hand_base(template: &str) -> &'static str {
    let name = template.rsplit('/').next().unwrap_or(template);
    if matches_role("hand-codex", name) {
        "codex"
    } else {
        "claude"
    }
}

/// Whether an agent, by its name or qualified name, is Gas City's control
/// dispatcher, which the policy gives no entry: Gas City keeps it alive while a
/// control bead is open only while it names no provider
/// (`internal/config/config.go`, `IsDeterministicControlDispatcher`).
pub fn is_control_dispatcher(agent: &str) -> bool {
    agent.rsplit(['/', '.']).next() == Some("control-dispatcher")
}

/// Whether a model's id names its own effort as its last part, as a Gemini
/// slug such as `gemini-4-neon-high` does. Antigravity refuses `--effort`
/// beside such a slug, so no effort option is written for it.
pub fn carries_effort(model: &str) -> bool {
    model
        .rsplit_once('-')
        .is_some_and(|(_, last)| EFFORTS.contains(&last))
}

/// Whether a role matches an agent. The agent is named with its rig removed,
/// and a role matches it when it is the name or the name once its binding is
/// removed too: `dog` matches `bd.dog`, and `hand` matches
/// `weforge-method.hand`.
pub fn matches_role(role: &str, agent: &str) -> bool {
    role == agent || agent.split_once('.').is_some_and(|(_, rest)| rest == role)
}

/// What an ambiguity names in place of a kind for a key of `[launch.agents]`.
pub const LAUNCH_AGENTS: &str = "[launch.agents]";

/// A role that matches more than one agent of one scope, the rig or the city.
#[derive(Debug, PartialEq, Eq)]
pub struct Ambiguity {
    pub kind: String,
    pub role: String,
    /// The scope: a rig's name, or `None` for the city.
    pub scope: Option<String>,
    /// The matching agents, by their qualified names.
    pub agents: Vec<String>,
}

impl std::fmt::Display for Ambiguity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let scope = self
            .scope
            .as_deref()
            .map_or_else(|| "the city".to_owned(), |rig| format!("the rig {rig}"));
        let names = if self.kind == LAUNCH_AGENTS {
            format!("{LAUNCH_AGENTS} names {}", self.role)
        } else {
            format!("kind {} lists role {}", self.kind, self.role)
        };
        write!(
            f,
            "{names} which matches more than one agent of {scope}: {}",
            self.agents.join(" ")
        )
    }
}

/// Each role of each kind that matches two or more of the agents, named by
/// their qualified names, within one scope. A rig's agent is `rig/name`, and
/// the city's has no rig. The same name in two scopes is two agents.
pub fn ambiguous_roles(table: &Table, agents: &[String]) -> Vec<Ambiguity> {
    let mut found = Vec::new();
    // A key of `[launch.agents]` names agents as a role does.
    let launch = std::iter::once((
        LAUNCH_AGENTS,
        table.launch.agents.keys().collect::<Vec<_>>(),
    ));
    let kinds = table
        .kinds
        .iter()
        .map(|(kind, entry)| (kind.as_str(), entry.roles.iter().collect::<Vec<_>>()));
    for (kind, roles) in kinds.chain(launch) {
        for role in roles {
            let mut by_scope: BTreeMap<Option<&str>, Vec<&String>> = BTreeMap::new();
            for qualified in agents {
                let (scope, name) = match qualified.split_once('/') {
                    Some((rig, name)) => (Some(rig), name),
                    None => (None, qualified.as_str()),
                };
                if matches_role(role, name) {
                    by_scope.entry(scope).or_default().push(qualified);
                }
            }
            for (scope, matching) in by_scope {
                // An agent named exactly as the role takes it over the ones
                // that only end with it, as Gas City takes a city's own agent
                // over a pack's of the same name. So a city that keeps its own
                // Mayor beside the pack's has one Mayor to name.
                let exact = matching
                    .iter()
                    .filter(|qualified| {
                        qualified
                            .split_once('/')
                            .map_or(qualified.as_str(), |(_, name)| name)
                            == role.as_str()
                    })
                    .count();
                if matching.len() > 1 && exact != 1 {
                    found.push(Ambiguity {
                        kind: kind.to_owned(),
                        role: role.clone(),
                        scope: scope.map(str::to_owned),
                        agents: matching.into_iter().cloned().collect(),
                    });
                }
            }
        }
    }
    found
}

/// The classes, lowest first, each with the name `capacity.toml` writes it by.
pub const TIERS: [(Class, &str); 4] = [
    (Class::Lightweight, "lightweight"),
    (Class::Middleweight, "middleweight"),
    (Class::Heavyweight, "heavyweight"),
    (Class::Premium, "premium"),
];

/// The name `capacity.toml` writes a class by.
pub fn tier_name(class: Class) -> &'static str {
    TIERS
        .iter()
        .find_map(|&(tier, name)| (tier == class).then_some(name))
        .expect("every class is in TIERS")
}

/// The Claude short name of a class.
pub fn short_name(class: Class) -> &'static str {
    SHORT_NAMES
        .iter()
        .find_map(|&(tier, name)| (tier == class).then_some(name))
        .expect("every class has a short name")
}

/// The pack's default for one kind of work.
#[derive(Debug, Deserialize)]
pub struct KindDefault {
    pub tier: Class,
    pub why: String,
}

/// The pack's defaults, a tier and a reason for each of the nine kinds. The
/// file is the program's own, installed with it, so its defaults move with the
/// pack's pin and no city can lose them.
pub fn defaults() -> &'static BTreeMap<String, KindDefault> {
    static DEFAULTS: OnceLock<BTreeMap<String, KindDefault>> = OnceLock::new();
    DEFAULTS.get_or_init(|| {
        let text = include_str!("defaults.toml");
        let defaults: BTreeMap<String, KindDefault> =
            toml::from_str(text).expect("the pack's defaults.toml is well formed");
        assert!(
            KINDS.iter().all(|kind| defaults.contains_key(*kind)) && defaults.len() == KINDS.len(),
            "the pack's defaults.toml holds exactly the nine kinds"
        );
        defaults
    })
}

/// The pack's default for `kind`, or none for a name outside the vocabulary.
pub fn default_of(kind: &str) -> Option<&'static KindDefault> {
    defaults().get(kind)
}
