//! Codex. Its app-server is asked, which starts no agent.

use std::ops::ControlFlow;
use std::path::Path;

use serde_json::{Value, json};

use super::{Account, BOUND, Failure, Harness, Window, arguments, failed, left};
use crate::clock::Utc;
use crate::process::{Ended, Env, run_lines};

pub(super) const HARNESS: Harness = Harness {
    name: "codex",
    title: "Codex",
    read,
    effort_in_model: false,
};

fn read(env: &Env) -> Result<Account, Failure> {
    let asked = [
        json!({"id": 1, "method": "initialize", "params": {
            "clientInfo": {"name": "weforge-method", "version": env!("CARGO_PKG_VERSION")}
        }}),
        json!({"method": "initialized"}),
        json!({"id": 2, "method": "account/rateLimits/read"}),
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
    account(&answer)
}

fn account(answer: &Value) -> Result<Account, Failure> {
    if let Some(error) = answer["error"]["message"].as_str() {
        return Err(if error.contains("authentication") {
            Failure::SignIn
        } else {
            Failure::Unreachable
        });
    }
    let result = &answer["result"];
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
