//! Codex. Its app-server is asked, which starts no agent.

use std::ops::ControlFlow;
use std::path::Path;

use serde_json::{Value, json};

use super::{
    Account, BOUND, Catalogue, Failure, Harness, Window, arguments, failed, home, left, model_id,
};
use crate::clock::Utc;
use crate::process::{Ended, Env, run_lines};

pub(super) const HARNESS: Harness = Harness {
    name: "codex",
    command: "codex",
    hand_template: "weforge-method.hand-on-codex",
    print_args,
    print_record,
    session,
    title: "Codex",
    read,
    models,
    phone_reachable: false,
    effort_in_model: false,
};

fn read(env: &Env) -> Result<Account, Failure> {
    account(&ask(env, "account/rateLimits/read", Value::Null)?)
}

fn models(env: &Env) -> Result<Catalogue, Failure> {
    let mut models = Catalogue::new();
    let mut cursor = Value::Null;
    loop {
        let result = ask(env, "model/list", json!({"limit": 100, "cursor": cursor}))?;
        let rows = result["data"].as_array().ok_or(Failure::Shape)?;
        for row in rows {
            models.insert(
                row["model"]
                    .as_str()
                    .and_then(model_id)
                    .ok_or(Failure::Shape)?,
            );
        }
        let next = &result["nextCursor"];
        if next.is_null() {
            return Ok(models);
        }
        if !next.is_string() || next == &cursor {
            return Err(Failure::Shape);
        }
        cursor = next.clone();
    }
}

fn ask(env: &Env, method: &str, params: Value) -> Result<Value, Failure> {
    let asked = [
        json!({"id": 1, "method": "initialize", "params": {
            "clientInfo": {"name": "weforge-method", "version": env!("CARGO_PKG_VERSION")}
        }}),
        json!({"method": "initialized"}),
        json!({"id": 2, "method": method, "params": params}),
    ]
    .map(|line| format!("{line}\n"))
    .concat();
    let mut answer = None;
    // It answers only while its input stays open, and never ends by itself.
    let lines = run_lines(
        "codex".as_ref(),
        &arguments(&["app-server"]),
        Path::new("/"),
        env,
        asked.as_bytes(),
        BOUND,
        |line| match serde_json::from_str::<Value>(line) {
            Ok(value) if value["id"] == 2 => {
                answer = Some(value);
                ControlFlow::Break(())
            }
            _ => ControlFlow::Continue(()),
        },
    )
    .map_err(failed)?;
    let answer = answer.ok_or(if lines.ended == Ended::TimedOut {
        Failure::Timeout
    } else {
        Failure::Unreachable
    })?;
    if let Some(error) = answer["error"]["message"].as_str() {
        return Err(if error.contains("authentication") {
            Failure::SignIn
        } else {
            Failure::Unreachable
        });
    }
    answer.get("result").cloned().ok_or(Failure::Shape)
}

fn account(result: &Value) -> Result<Account, Failure> {
    // Null means it cannot say, and the windows' figures do not say for it.
    let allowed = result["ordinaryUsageAllowed"]
        .as_bool()
        .ok_or(Failure::Shape)?;
    let windows = ["primary", "secondary"]
        .into_iter()
        .map(|key| &result["rateLimits"][key])
        .filter(|window| !window.is_null())
        .map(window)
        .collect::<Result<Vec<_>, _>>()?;
    if windows.is_empty() {
        return Err(Failure::Shape);
    }
    Ok(Account {
        windows,
        // It has no switch: once ordinary use has ended, a run draws on the
        // account's credits.
        paid: Some(true),
        ended: !allowed,
    })
}

fn window(window: &Value) -> Result<Window, Failure> {
    let minutes = window["windowDurationMins"].as_u64();
    let name = match minutes {
        Some(10_080) => "week".to_owned(),
        Some(minutes) => format!("{} hours", minutes / 60),
        None => return Err(Failure::Shape),
    };
    Ok(Window {
        name,
        left: Some(left(window["usedPercent"].as_u64().ok_or(Failure::Shape)?)),
        until: window["resetsAt"].as_u64().map(Utc),
        ..Window::default()
    })
}

fn print_args(
    command: &mut std::process::Command,
    run: &crate::models::table::Runs,
    flags: &[String],
    prompt: &str,
) -> Result<(), String> {
    super::print_flags(
        flags,
        &["--skip-git-repo-check"],
        &["--sandbox", "-s", "--cd", "-C", "--add-dir"],
    )?;
    command.args(["exec", "--json"]);
    if !flags
        .iter()
        .any(|arg| matches!(arg.split('=').next().unwrap_or(arg), "-s" | "--sandbox"))
    {
        command.args(["--sandbox", "read-only"]);
    }
    command
        .args([
            "--model",
            run.model.as_deref().unwrap(),
            "-c",
            &format!("model_reasoning_effort={}", run.effort.as_deref().unwrap()),
        ])
        .args(flags)
        .args(["--", prompt]);
    Ok(())
}

fn print_record(env: &Env, output: &str) -> Option<super::Proof> {
    let events: Vec<Value> = output
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()
        .ok()?;
    let session = events
        .iter()
        .find(|line| line["type"] == "thread.started")?;
    let session = super::session_key(session["thread_id"].as_str()?)?;
    events
        .iter()
        .find(|line| line["type"] == "turn.completed")?;
    let answer = events
        .iter()
        .rev()
        .find(|line| line["type"] == "item.completed" && line["item"]["type"] == "agent_message")?;
    let home = env
        .get(std::ffi::OsStr::new("CODEX_HOME"))
        .map(std::path::PathBuf::from)
        .or_else(|| home(env).ok().map(|home| home.join(".codex")))?;
    let record = crate::policy::records::codex(&home, session, &|_| Vec::new()).ok()??;
    Some(super::Proof {
        session: session.into(),
        models: record.turns.into_iter().map(|turn| turn.model).collect(),
        answer: answer["item"]["text"].as_str()?.into(),
    })
}

fn session(table: &crate::models::table::Table) -> Result<super::SessionSettings, String> {
    let research = table.kind("research", "codex", Some("codex"), None)?;
    let string = |value: String| toml::Value::String(value).to_string();
    // Keep the existing admission hook until the change-over updates the
    // sessions' instructions for direct print runs.
    let hook = "weforge-policy admit";
    let config = [
        format!(
            "agents.default_subagent_model={}",
            string(research.model.unwrap())
        ),
        format!(
            "agents.default_subagent_reasoning_effort={}",
            string(research.effort.unwrap())
        ),
        "features.fast_mode=false".into(),
        "features.multi_agent_v2.expose_spawn_agent_model_overrides=false".into(),
        format!(
            r#"hooks.PreToolUse=[{{matcher="Bash",hooks=[{{type="command",command="{hook}",timeout=10}}]}}]"#
        ),
    ];
    Ok(super::SessionSettings {
        args: std::iter::once("--dangerously-bypass-hook-trust".into())
            .chain(
                config
                    .into_iter()
                    .flat_map(|setting| ["-c".into(), setting]),
            )
            .collect(),
        ..Default::default()
    })
}
