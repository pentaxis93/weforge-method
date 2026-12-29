//! What the city knows of each harness, one file for each and one entry in
//! [`ALL`]. Nothing here runs an agent or spends an allowance.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::clock::Utc;
use crate::models::table::Runs;
use crate::process::{CommandError, Env};

mod antigravity;
mod claude;
mod codex;

pub type Catalogue = BTreeSet<String>;

pub struct Harness {
    /// Gas City's name for the provider.
    pub name: &'static str,
    pub command: &'static str,
    pub hand_template: &'static str,
    pub print_args: fn(&mut Command, &Runs, &[String], &str) -> Result<(), String>,
    pub print_record: fn(&Env, &str) -> Option<Proof>,
    pub(crate) session: fn(&crate::models::table::Table) -> Result<SessionSettings, String>,
    /// What the Mayor calls its account.
    pub title: &'static str,
    /// Whether the operator can reach a session on this harness from a phone.
    pub phone_reachable: bool,
    /// Whether a model's name carries its effort, so none is given beside it.
    pub effort_in_model: bool,
    /// Ask its account what is left, at the moment of the call.
    pub read: fn(&Env) -> Result<Account, Failure>,
    pub models: fn(&Env) -> Result<Catalogue, Failure>,
}

pub const ALL: [Harness; 3] = [claude::HARNESS, codex::HARNESS, antigravity::HARNESS];

pub fn named(name: &str) -> Option<&'static Harness> {
    ALL.iter().find(|harness| harness.name == name)
}

pub struct Proof {
    pub session: String,
    pub models: BTreeSet<String>,
    pub answer: String,
}

/// Allow print options that leave the selected model and the fresh session
/// record under the launcher's control. A prompt is passed separately.
fn print_flags(flags: &[String], switches: &[&str], values: &[&str]) -> Result<(), String> {
    let mut flags = flags.iter();
    while let Some(word) = flags.next() {
        let (key, inline) = word
            .split_once('=')
            .map_or((word.as_str(), None), |(key, value)| (key, Some(value)));
        if switches.contains(&key) && inline.is_none() {
            continue;
        }
        if values.contains(&key)
            && inline
                .or_else(|| flags.next().map(String::as_str))
                .is_some_and(|value| !value.is_empty() && !value.starts_with('-'))
        {
            continue;
        }
        if !key.starts_with('-') {
            return Err("give the prompt as one quoted argument after the print options".into());
        }
        return Err(format!(
            "print option {key} is refused; name the work kind, --on or --tier to select a model"
        ));
    }
    Ok(())
}

fn session_key(key: &str) -> Option<&str> {
    (!key.is_empty() && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')).then_some(key)
}

/// What an account says of itself.
pub struct Account {
    pub windows: Vec<Window>,
    /// Whether a run past the allowance would be paid; `None` where the
    /// account does not say.
    pub paid: Option<bool>,
    /// The account says itself that ordinary use has ended.
    pub ended: bool,
}

/// One window of an account's allowance.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Window {
    pub name: String,
    /// Percent left; none once it has renewed, until it is read again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<u32>,
    /// When it renews, where it has begun.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<Utc>,
    /// It limits one model alone, so the account's other runs go on past it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub one_model: bool,
    /// A model ID or family named by the meter, used only while it is live.
    #[serde(skip)]
    pub model: Option<ModelScope>,
    /// Points gained or lost over the last three hours, from the record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum ModelScope {
    Id(String),
    Display(String),
}

impl ModelScope {
    pub fn matches(&self, model: &str) -> bool {
        match self {
            Self::Id(id) => model == id,
            Self::Display(name) => {
                model == name
                    || model.strip_prefix(name).is_some_and(|rest| {
                        rest.strip_prefix('-').is_some_and(|version| {
                            version.starts_with(|c: char| c.is_ascii_digit())
                        })
                    })
            }
        }
    }
}

/// Why an account was not read. It never carries the harness's own words,
/// which could hold a credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    SignIn,
    Timeout,
    Unreachable,
    Http(u16),
    Shape,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SignIn => f.write_str("is not signed in"),
            Self::Timeout => f.write_str("gave no answer in time"),
            Self::Unreachable => f.write_str("could not be reached"),
            Self::Http(status) => write!(f, "answered http {status}"),
            Self::Shape => f.write_str("answered in a form not understood"),
        }
    }
}

/// How long one question to a harness may take; someone waits for the answer.
const BOUND: Duration = Duration::from_secs(15);

fn home(env: &Env) -> Result<PathBuf, Failure> {
    env.get(OsStr::new("HOME"))
        .map(PathBuf::from)
        .ok_or(Failure::SignIn)
}

fn arguments(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

/// A program that ran out of its bound timed out; any other failure to run it
/// leaves its account unreached.
fn failed(error: CommandError) -> Failure {
    if error.output.starts_with("timed out") {
        Failure::Timeout
    } else {
        Failure::Unreachable
    }
}

/// The share a window has left, from the share it has used.
fn left(used: u64) -> u32 {
    100u64.saturating_sub(used) as u32
}

fn model_id(id: &str) -> Option<String> {
    (!id.is_empty()
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.:".contains(&c)))
    .then(|| id.to_owned())
}

/// Replace the old admission hook and update its callers in the same version.
/// The Claude overlay still contains that hook during the change-over.
fn native_admission() -> bool {
    !include_str!("../../overlay/per-provider/claude/.claude/settings.json")
        .contains("weforge-policy admit")
}

#[derive(Default)]
pub(crate) struct SessionSettings {
    pub args: Vec<String>,
    pub env: std::collections::BTreeMap<&'static str, String>,
}

pub fn guard_print() -> Result<(), String> {
    let event: serde_json::Value = serde_json::from_reader(std::io::stdin().lock())
        .map_err(|_| "the print guard could not read its tool event".to_owned())?;
    let codex = event["hook_event_name"] == "PreToolUse" && event["tool_name"] == "Bash";
    let antigravity =
        event["hookEventName"] == "PreToolUse" && event["toolCall"]["name"] == "run_command";
    let command = if codex {
        event["tool_input"]["command"].as_str()
    } else if antigravity {
        event["toolCall"]["args"]["CommandLine"].as_str()
    } else {
        None
    };
    let forbidden = command.is_some_and(|command| {
        crate::policy::shell::programs(command).any(|(program, args)| {
            let mut args = args.iter().take_while(|arg| *arg != "--");
            match program.as_str() {
                "codex" => args
                    .into_iter()
                    .any(|arg| matches!(arg.as_str(), "exec" | "e")),
                "claude" | "agy" => args.any(|arg| {
                    let flag = arg.split('=').next().unwrap_or(arg);
                    matches!(flag, "-p" | "--print")
                        || (program == "agy" && flag == "--prompt")
                        || (program == "claude"
                            && flag.starts_with('-')
                            && !flag.starts_with("--")
                            && flag.contains('p'))
                }),
                _ => false,
            }
        })
    });
    let reason = "Start a print run with gc weforge-method models run <kind> -- <arguments>";
    if forbidden && codex {
        println!(
            "{}",
            serde_json::json!({"hookSpecificOutput": {
                "hookEventName": "PreToolUse", "permissionDecision": "deny",
                "permissionDecisionReason": reason
            }})
        );
    } else if forbidden {
        println!(
            "{}",
            serde_json::json!({"decision":"deny", "reason":reason})
        );
    } else if antigravity {
        println!(r#"{{"decision":"allow"}}"#);
    }
    Ok(())
}
