//! Codex. Its app-server is asked, which starts no agent.

use std::ops::ControlFlow;
use std::path::Path;

use serde_json::{Value, json};

use super::{
    Account, BOUND, Catalogue, Failure, Harness, Window, arguments, failed, left, model_id,
};
use crate::clock::Utc;
use crate::process::{Ended, Env, run_lines};

pub(super) const HARNESS: Harness = Harness {
    name: "codex",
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
