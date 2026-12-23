//! The selector: one read-only model run, on the model `capacity.toml` gives
//! the `research` kind, in the staged workspace. It reads the question, the
//! scan and the repositories' own documents and answers with a ranked
//! selection; the program keeps every `direct` hit whatever it answers.
//!
//! Nothing else names a model. The harness is `claude`, the only provider with
//! a read confinement the program has verified (`--restricted`, with the tools
//! limited to `Read,Glob,Grep`).

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use super::config::Config;
use super::selection::Selection;
use super::stage::{self, Inputs};
use super::{Env, PacketError, deps, privacy, scan::read_question};
use crate::capacity::table::{self, Class, Shape, same_model};
use crate::policy::resolve;
use crate::process::{self, CommandError};

/// The one provider the selector runs on.
const PROVIDER: &str = "claude";

/// What a cut gives the selector.
pub struct Args<'a> {
    pub scan: &'a Path,
    pub question: &'a Path,
    pub decisions: Option<&'a Path>,
    pub dest: &'a str,
    pub allow_private: &'a [String],
    pub active_working: Option<&'a str>,
    /// `--provider`; otherwise the kind's tie, else the city's provider.
    pub provider: Option<&'a str>,
}

/// The model the harness was asked for, and the models that ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readback {
    pub provider: String,
    pub requested: String,
    /// The keys of the reply's `modelUsage`, sorted.
    pub actual: Vec<String>,
    /// Whether a model ran and each that did is the requested one.
    pub verified: bool,
}

impl Readback {
    /// The summary's `selector:` text.
    pub fn line(&self) -> String {
        let ran = if self.actual.is_empty() {
            "no model reported".to_string()
        } else {
            self.actual.join(", ")
        };
        format!(
            "{} ({}: {ran}, via {})",
            self.requested,
            if self.verified {
                "verified"
            } else {
                "unverified"
            },
            self.provider
        )
    }

    /// The manifest's `selector` object.
    pub fn to_json(&self) -> Value {
        json!({
            "provider": self.provider, "requested": self.requested,
            "actual": self.actual, "verified": self.verified,
        })
    }

    /// The summary's warning when the model that ran is not the one asked for.
    pub fn warning(&self) -> Option<String> {
        (!self.verified).then(|| {
            format!(
                "the selector's model was not verified: {} was requested and {} ran",
                self.requested,
                if self.actual.is_empty() {
                    "no model was reported".to_string()
                } else {
                    self.actual.join(", ")
                }
            )
        })
    }
}

/// The selector's answer and what ran it.
#[derive(Debug)]
pub struct Chosen {
    pub selection: Selection,
    pub readback: Readback,
    /// The harness's reply as it came, to keep if the cut refuses it.
    pub reply: String,
}

/// Where a reply the cut refused is kept, beside the ledger.
const REFUSED: &str = "refused-replies";

/// Keep `reply` beside the ledger, so that a refused cut does not lose the model
/// run, and give `error` with where it is kept. It may quote what the selector
/// read, so it is for its owner alone.
pub fn keep_reply(config: &Config, reply: &str, error: PacketError) -> PacketError {
    let write = || -> std::io::Result<PathBuf> {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let dir = config.dir.join(REFUSED);
        fs::create_dir_all(&dir)?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let path = dir.join(format!("{nanos}-{}.json", std::process::id()));
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)?
            .write_all(reply.as_bytes())?;
        Ok(path)
    };
    let kept = match write() {
        Ok(path) => format!("the selector's reply is kept at {}", path.display()),
        Err(cannot) => format!(
            "the selector's reply could not be kept ({})",
            cannot.kind().to_string().to_lowercase()
        ),
    };
    let with = |message: String| format!("{message}; {kept}");
    match error {
        PacketError::Failed(message) => PacketError::Failed(with(message)),
        PacketError::Usage(message) => PacketError::Usage(with(message)),
        PacketError::Refused(message) => PacketError::Refused(with(message)),
    }
}

/// The harness's model, effort and the environment the city's policy asks for.
#[derive(Debug, PartialEq, Eq)]
struct Model {
    provider: String,
    id: String,
    effort: Option<String>,
    env: Vec<(&'static str, &'static str)>,
}

/// The model `capacity.toml` gives the cut, and nothing else. An unreadable
/// table is a usage error (exit `2`); a provider the selector cannot run on, or
/// one with no model, fails the cut (exit `1`).
fn model(city: &Path, provider: Option<&str>) -> Result<Model, PacketError> {
    let table = table::load(city).map_err(PacketError::Usage)?;
    let found = match table.shape() {
        Shape::Policy => {
            // The kind's tie decides unless `--provider` is given.
            let resolved = resolve::resolve(&table, city, "research", provider, None)
                .map_err(PacketError::Failed)?;
            let policy = table
                .policy
                .as_ref()
                .expect("the policy shape has a policy");
            let mut env = Vec::new();
            if policy.speed == "standard" {
                env.push(("CLAUDE_CODE_DISABLE_FAST_MODE", "1"));
            }
            if policy.second == "none" {
                env.push(("CLAUDE_CODE_DISABLE_ADVISOR_TOOL", "1"));
            }
            Model {
                provider: resolved.provider,
                id: resolved.model,
                effort: Some(resolved.effort),
                env,
            }
        }
        Shape::Groups => {
            let provider = match provider {
                Some(provider) => provider.to_string(),
                None => resolve::city_provider(city).map_err(PacketError::Usage)?,
            };
            only_claude(&provider)?;
            let id = resolve::model_at(&table, Class::Middleweight, &provider)
                .map(|model| model.id.clone())
                .ok_or_else(|| {
                    PacketError::Failed(format!(
                        "capacity.toml has no middleweight model for {provider}"
                    ))
                })?;
            Model {
                provider,
                id,
                effort: None,
                env: Vec::new(),
            }
        }
    };
    only_claude(&found.provider)?;
    Ok(found)
}

fn only_claude(provider: &str) -> Result<(), PacketError> {
    match provider {
        PROVIDER => Ok(()),
        "codex" => Err(PacketError::Failed(
            "codex has no read confinement; the selector runs on claude".into(),
        )),
        other => Err(PacketError::Failed(format!(
            "{other} has no verified read confinement; the selector runs on claude"
        ))),
    }
}

/// The harness's arguments for `model`, the prompt last.
fn arguments(model: &Model, prompt: &str) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = [
        "--print",
        "--restricted",
        "--strict-mcp-config",
        "--permission-mode",
        "plan",
        "--tools",
        "Read,Glob,Grep",
        "--no-session-persistence",
        "--output-format",
        "json",
        "--model",
        &model.id,
    ]
    .iter()
    .map(OsString::from)
    .collect();
    if let Some(effort) = &model.effort {
        arguments.extend(["--effort".into(), effort.into()]);
    }
    arguments.push(prompt.into());
    arguments
}

fn prompt(dest: &str) -> String {
    format!(
        "Read {inputs}/README.md and follow {inputs}/selection-rules.md. Answer with the \
         selection for the destination `{dest}` as one JSON object in a fenced `json` block.",
        inputs = stage::INPUTS
    )
}

/// Why a harness that did not give a reply failed, without its output, which
/// may hold what the selector read.
fn failure(error: &CommandError) -> PacketError {
    let why = if error.status == -1 {
        error.output.clone()
    } else {
        format!("it exited {}", error.status)
    };
    PacketError::Failed(format!(
        "the selector did not run ({why}); rerun with --no-model to cut without it"
    ))
}

fn unusable(why: &str) -> PacketError {
    PacketError::Failed(format!(
        "the selector's reply cannot be used ({why}); rerun with --no-model to cut without it"
    ))
}

/// The last fenced `json` block of `text`, else `text` whole.
fn fenced(text: &str) -> &str {
    text.rsplit_once("```json")
        .and_then(|(_, rest)| rest.split_once("```"))
        .map_or(text, |(block, _)| block)
}

/// The selection and the models that ran, from the harness's JSON reply.
pub fn parse_reply(reply: &str) -> Result<(Selection, Vec<String>), PacketError> {
    let reply: Value = serde_json::from_str(reply).map_err(|_| unusable("it is not JSON"))?;
    if reply.get("is_error").and_then(Value::as_bool) == Some(true) {
        return Err(unusable("the harness reported an error"));
    }
    let result = reply
        .get("result")
        .and_then(Value::as_str)
        .ok_or_else(|| unusable("it has no result"))?;
    let selection = Selection::parse(fenced(result).trim().as_bytes())
        .map_err(|error| unusable(&error.to_string()))?;
    let mut actual: Vec<String> = reply
        .get("modelUsage")
        .and_then(Value::as_object)
        .map(|usage| usage.keys().cloned().collect())
        .unwrap_or_default();
    actual.sort();
    Ok((selection, actual))
}

/// Add what the selector's own search patterns find to `scan.json`: each public
/// reader as a direct hit, each repository outside the cut that holds one, and
/// the flag when a reader lies out of reach.
fn widen(
    env: &Env,
    config: &Config,
    admitted: &privacy::Admitted,
    active_working: Option<&str>,
    scan_path: &Path,
    patterns: &[String],
) -> Result<(), PacketError> {
    deps::check(patterns).map_err(|_| unusable("a search pattern of its selection is unusable"))?;
    let readers = deps::search(env, config, admitted, active_working, patterns)?;
    let write = |error: std::io::Error| {
        PacketError::Failed(format!(
            "scan.json cannot be written ({})",
            error.kind().to_string().to_lowercase()
        ))
    };
    let mut scan: Value = serde_json::from_slice(&fs::read(scan_path).map_err(write)?)
        .map_err(|error| PacketError::Failed(format!("scan.json is not valid: {error}")))?;
    let held = |scan: &Value, key: &str, matches: &dyn Fn(&Value) -> bool| {
        scan[key]
            .as_array()
            .is_some_and(|items| items.iter().any(matches))
    };
    let veil = admitted
        .dest
        .as_ref()
        .map(|dest| privacy::Veil::new(config, dest));
    let veil = veil.ok_or_else(|| unusable("the cut has no destination"))?;
    for reader in &readers.hits {
        let same = |hit: &Value| {
            hit["repo"] == reader.repo.as_str()
                && hit["path"] == reader.path.as_str()
                && hit["slice"] == "outside-readers"
        };
        if held(&scan, "direct", &same) {
            continue;
        }
        let why = veil.template(&privacy::reason(
            config,
            &reader.repo,
            "outside-readers",
            &reader.path,
            &format!("incoming reader of {}", reader.pattern),
        ));
        if let Some(direct) = scan["direct"].as_array_mut() {
            direct.push(json!({
                "repo": reader.repo, "path": reader.path,
                "slice": "outside-readers", "why": why,
            }));
        }
    }
    for (member, pinned) in &readers.pinned {
        if held(&scan, "repos", &|repo| repo["name"] == pinned.name.as_str()) {
            continue;
        }
        if let Some(repos) = scan["repos"].as_array_mut() {
            repos.push(json!({
                "name": pinned.name, "commit": pinned.commit, "branch": pinned.branch,
                "public": !member.private, "target": member.target,
                "dirty": pinned.dirty, "files": pinned.files.len(),
            }));
            repos.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        }
    }
    if readers.out_of_reach {
        scan["out_of_reach_readers_detected"] = Value::Bool(true);
    }
    let mut text = serde_json::to_string_pretty(&scan).expect("scan.json is serializable");
    text.push('\n');
    fs::write(scan_path, text).map_err(write)
}

/// Run the selector on the cut `scan.json` describes, and give its selection
/// and the readback of its model. When the selection has search patterns of its
/// own, `scan.json` is widened with what they find.
pub fn run(env: &Env, city: &Path, config: &Config, args: &Args) -> Result<Chosen, PacketError> {
    let model = model(city, args.provider)?;
    let question = read_question(args.question)?;
    let decisions = args
        .decisions
        .map(|path| {
            fs::read(path)
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .map_err(|error| {
                    PacketError::Usage(format!(
                        "the operator's decisions cannot be read ({})",
                        error.kind().to_string().to_lowercase()
                    ))
                })
        })
        .transpose()?;
    let staged = stage::make(
        env,
        city,
        config,
        &Inputs {
            scan: args.scan,
            question: &question,
            decisions: decisions.as_deref(),
            dest: args.dest,
            allow_private: args.allow_private,
            active_working: args.active_working,
        },
    )?;

    // The caller's environment, with the two settings the policy asks for.
    let mut call_env = env.clone();
    for (key, value) in &model.env {
        call_env.insert(OsString::from(key), OsString::from(value));
    }
    let output = process::run_bounded(
        OsStr::new(PROVIDER),
        &arguments(&model, &prompt(args.dest)),
        staged.dir.path(),
        &call_env,
        &[],
        None,
        Duration::from_secs(config.selector_timeout_seconds),
    )
    .map_err(|error| failure(&error))?;
    let reply = output.stdout;
    let read = || -> Result<(Selection, Readback), PacketError> {
        let (selection, actual) = parse_reply(&reply)?;
        let readback = Readback {
            provider: model.provider.clone(),
            verified: !actual.is_empty() && actual.iter().all(|ran| same_model(ran, &model.id)),
            requested: model.id.clone(),
            actual,
        };
        if !selection.extra_dep_patterns.is_empty() {
            widen(
                env,
                config,
                &staged.admitted,
                args.active_working,
                args.scan,
                &selection.extra_dep_patterns,
            )?;
        }
        Ok((selection, readback))
    };
    match read() {
        Ok((selection, readback)) => Ok(Chosen {
            selection,
            readback,
            reply,
        }),
        Err(error) => Err(keep_reply(config, &reply, error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SELECTION: &str = r#"{"schema": 1, "dest": "site", "items": []}"#;

    fn reply(result: &str, usage: Value) -> String {
        json!({"type": "result", "is_error": false, "result": result, "modelUsage": usage})
            .to_string()
    }

    #[test]
    fn the_last_fenced_block_is_the_selection() {
        let text =
            format!("A draft:\n```json\n{{}}\n```\nThe selection:\n```json\n{SELECTION}\n```\n");
        let (selection, actual) = parse_reply(&reply(&text, json!({"m": {}, "a": {}}))).unwrap();
        assert_eq!(selection.dest, "site");
        assert_eq!(actual, ["a", "m"]);
    }

    #[test]
    fn a_reply_without_a_fence_is_the_selection_whole() {
        let (selection, actual) = parse_reply(&reply(SELECTION, json!(null))).unwrap();
        assert_eq!(selection.dest, "site");
        assert!(actual.is_empty());
    }

    #[test]
    fn a_reply_that_cannot_be_used_fails_with_exit_1() {
        for bad in [
            "not json".to_string(),
            json!({"is_error": true, "result": SELECTION}).to_string(),
            json!({"is_error": false}).to_string(),
            reply("no selection here", json!({})),
            reply(
                &SELECTION.replace("\"schema\": 1", "\"schema\": 2"),
                json!({}),
            ),
            reply(
                &SELECTION.replace("\"items\": []", "\"items\": [{}]"),
                json!({}),
            ),
        ] {
            let error = parse_reply(&bad).unwrap_err();
            assert_eq!(error.exit_code(), 1, "{bad}");
            assert!(error.to_string().contains("--no-model"), "{bad}: {error}");
        }
    }

    #[test]
    fn the_readback_says_what_ran() {
        let mut readback = Readback {
            provider: "claude".into(),
            requested: "model-mid".into(),
            actual: vec!["model-mid".into()],
            verified: true,
        };
        assert_eq!(
            readback.line(),
            "model-mid (verified: model-mid, via claude)"
        );
        assert!(readback.warning().is_none());
        readback.actual = vec!["a".into(), "b".into()];
        readback.verified = false;
        assert_eq!(readback.line(), "model-mid (unverified: a, b, via claude)");
        assert!(
            readback
                .warning()
                .unwrap()
                .contains("model-mid was requested")
        );
    }

    #[test]
    fn only_claude_runs_the_selector() {
        assert!(only_claude("claude").is_ok());
        for other in ["codex", "agy"] {
            assert_eq!(only_claude(other).unwrap_err().exit_code(), 1, "{other}");
        }
    }

    #[test]
    fn the_arguments_are_the_decisions_list() {
        let model = Model {
            provider: "claude".into(),
            id: "model-mid".into(),
            effort: Some("high".into()),
            env: Vec::new(),
        };
        let text: Vec<String> = arguments(&model, "go")
            .iter()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            text.join(" "),
            "--print --restricted --strict-mcp-config --permission-mode plan --tools \
             Read,Glob,Grep --no-session-persistence --output-format json --model model-mid \
             --effort high go"
        );
    }
}
