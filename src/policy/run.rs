//! Start a second harness with the city's model, effort and session defaults.

use std::ffi::{OsStr, OsString};
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use serde_json::json;

use crate::capacity::Env;
use crate::capacity::table::Table;
use crate::clock::Utc;

use super::resolve::{self, Resolved};
use super::{KINDS, SHORT_NAMES, may_give, record, tier_name};

/// Validate and audit the launch, then replace this process with the harness.
pub fn run(
    table: &Table,
    city: &Path,
    env: &Env,
    kind: &str,
    provider: &str,
    arguments: &[OsString],
) -> Result<(), String> {
    if !matches!(provider, "claude" | "codex") {
        return Err(format!("provider {provider} has no supported harness"));
    }
    validate_arguments(provider, arguments)?;
    may_give(env, kind)?;
    let alias = env.get(OsStr::new("GC_ALIAS"));
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let prepare = |moved: Option<&record::PendingMove>| -> Result<_, String> {
        let resolved = resolve::resolve(
            table,
            city,
            kind,
            Some(provider),
            moved.map(|m| m.direction),
        )?;
        let mut command = launch(table, city, env, &resolved)?;
        command.args(arguments);
        let mut line = json!({
            "at": now.to_string(), "door": "run",
            "session": env.get(OsStr::new("GC_SESSION_ID")).and_then(|v| v.to_str()),
            "alias": alias.and_then(|v| v.to_str()),
            "template": env.get(OsStr::new("GC_TEMPLATE")).and_then(|v| v.to_str()),
            "work_dir": std::env::current_dir().map_err(|error| error.to_string())?,
            "kind": kind, "tier": tier_name(resolved.tier), "provider": provider,
            "model": resolved.model, "effort": resolved.effort,
        });
        if let Some(moved) = moved {
            line["moved"] =
                serde_json::to_value(moved.direction).map_err(|error| error.to_string())?;
        }
        record::append(&table.dir(city), &[line], now).map_err(|error| error.to_string())?;
        Ok((command, true))
    };
    let mut command = if alias.is_some_and(|alias| alias == "mayor") {
        record::take_if(&table.dir(city), kind, now, None, |moved| {
            prepare(moved).map_err(io::Error::other)
        })
        .map_err(|error| error.to_string())?
    } else {
        prepare(None)?.0
    };
    Err(format!("cannot start {provider}: {}", command.exec()))
}

fn validate_arguments(provider: &str, arguments: &[OsString]) -> Result<(), String> {
    let mut args = arguments.iter();
    while let Some(arg) = args.next() {
        let Some(arg) = arg.to_str() else { continue };
        let flag = arg.split('=').next().unwrap_or(arg);
        let mut forbidden = ["--model", "--effort"].contains(&flag)
            || (arg.starts_with("-m") && !arg.starts_with("--"));
        forbidden |= match provider {
            "claude" => ["--fallback-model", "--settings", "--agents"].contains(&flag),
            "codex" => flag == "--profile" || (arg.starts_with("-p") && !arg.starts_with("--")),
            _ => false,
        };
        let setting = if provider != "codex" {
            None
        } else if matches!(arg, "-c" | "--config") {
            args.next().and_then(|value| value.to_str())
        } else if let Some(value) = arg.strip_prefix("--config=") {
            Some(value)
        } else if !arg.starts_with("--") {
            arg.strip_prefix("-c")
        } else {
            None
        };
        if let Some(setting) = setting {
            let key = setting
                .split('=')
                .next()
                .unwrap_or(setting)
                .trim()
                .trim_matches(['\'', '"']);
            forbidden |= ["model", "model_reasoning_effort", "review_model"].contains(&key);
        }
        if forbidden {
            return Err(format!(
                "policy run refuses model, effort or settings override {arg}; name the kind instead"
            ));
        }
    }
    Ok(())
}

fn launch(table: &Table, city: &Path, env: &Env, resolved: &Resolved) -> Result<Command, String> {
    let mut command = Command::new(&resolved.provider);
    command
        .env_clear()
        .envs(env)
        .env("GC_PROVIDER", &resolved.provider);
    let floor = resolve::resolve(table, city, "research", Some(&resolved.provider), None)?;
    let policy = table.policy.as_ref().ok_or("the city has no policy")?;
    if resolved.provider == "claude" {
        command.args(["--model", &resolved.model, "--effort", &resolved.effort]);
        command
            .env("CLAUDE_CODE_SUBAGENT_MODEL", &floor.model)
            .env("CLAUDE_CODE_SUBAGENT_EFFORT", &floor.effort);
        for (class, short) in SHORT_NAMES {
            if let Some(model) = resolve::model_at(table, class, "claude") {
                command.env(
                    format!("ANTHROPIC_DEFAULT_{}_MODEL", short.to_uppercase()),
                    &model.id,
                );
            }
        }
        if policy.speed == "standard" {
            command.env("CLAUDE_CODE_DISABLE_FAST_MODE", "1");
        }
        if policy.second == "none" {
            command.env("CLAUDE_CODE_DISABLE_ADVISOR_TOOL", "1");
        }
    } else {
        command.arg("--dangerously-bypass-hook-trust");
        for setting in [
            format!("agents.default_subagent_model={}", quote(&floor.model)),
            format!(
                "agents.default_subagent_reasoning_effort={}",
                quote(&floor.effort)
            ),
        ] {
            command.args(["-c", &setting]);
        }
        if policy.speed == "standard" {
            command.args(["-c", "features.fast_mode=false"]);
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
            command.args(["-c", &format!("hooks.{event}=[{}]", entries.join(","))]);
        }
        for kind in KINDS {
            command.args([
                "-c",
                &format!(
                    "agents.weforge-method-{kind}.description={}",
                    quote(&format!(
                        "Work of kind {kind}. The city's policy sets its model."
                    ))
                ),
            ]);
        }
        command.args([
            "--model",
            &resolved.model,
            "-c",
            &format!("model_reasoning_effort={}", quote(&resolved.effort)),
        ]);
    }
    Ok(command)
}

fn quote(value: &str) -> String {
    toml::Value::String(value.to_owned()).to_string()
}
