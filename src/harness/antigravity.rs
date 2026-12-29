//! Antigravity, the CLI the city's Gemini work runs on. `agy -p` answers
//! `/usage` and `/credits` from the account without an agent turn.
//!
//! It is asked with the sign-in kept in agy's file, which leaves the stored
//! sign-in and a session beside it as they were, and with its log sent nowhere,
//! so that `cli.log` stays the last real run's.

use std::path::Path;

use serde_json::Value;

use super::{
    Account, BOUND, Catalogue, Failure, Harness, Window, arguments, failed, home, model_id,
};
use crate::clock::Utc;
use crate::process::{Env, run_bounded};

pub(super) const HARNESS: Harness = Harness {
    name: "antigravity",
    command: "agy",
    hand_template: "weforge-method.hand-on-antigravity",
    print_args,
    print_record,
    session,
    title: "Gemini",
    read,
    models,
    phone_reachable: false,
    effort_in_model: true,
};

fn read(env: &Env) -> Result<Account, Failure> {
    // Without a stored sign-in agy waits for one until it is killed; only the
    // file's presence is looked at.
    if !home(env)?
        .join(".gemini/antigravity-cli/antigravity-oauth-token")
        .is_file()
    {
        return Err(Failure::SignIn);
    }
    let data = ask(env, "/usage")?;
    // The account's other group, of other makers' models, is not read: the city
    // runs nothing on it.
    let windows: Vec<_> = data["groups"]
        .as_array()
        .ok_or(Failure::Shape)?
        .iter()
        .filter_map(|group| group["buckets"].as_array())
        .flatten()
        .filter_map(window)
        .collect();
    // agy has shown the five-hour window disabled, in another shape, while the
    // week was spent: the week is the one it must give.
    if !windows.iter().any(|window| window.name == "week") {
        return Err(Failure::Shape);
    }
    // It reports the credits left and not whether it may use them: with none,
    // nothing can pay. Asked only once a window is spent.
    let paid = if windows.iter().any(|window| window.left == Some(0)) {
        ask(env, "/credits")
            .ok()
            .and_then(|data| data["remaining_credits"].as_f64())
            .filter(|credits| *credits == 0.0)
            .map(|_| false)
    } else {
        None
    };
    Ok(Account {
        windows,
        paid,
        ended: false,
    })
}

fn models(env: &Env) -> Result<Catalogue, Failure> {
    let output = agy(env, &["--log-file", "/dev/null", "models"])?;
    let models: Catalogue = output
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter_map(|(id, _)| model_id(id))
        .collect();
    if models.is_empty() {
        Err(Failure::Shape)
    } else {
        Ok(models)
    }
}

/// The data of agy's answer to one of its read-only commands.
fn ask(env: &Env, command: &str) -> Result<Value, Failure> {
    // `-p` takes the next word as its prompt, so it comes last.
    let output = agy(
        env,
        &[
            "--output-format",
            "json",
            "--log-file",
            "/dev/null",
            "-p",
            command,
        ],
    )?;
    let mut answer: Value = serde_json::from_str(&output).map_err(|_| Failure::Shape)?;
    if answer["status"] != "SUCCESS" {
        let error = answer["error"].as_str().unwrap_or_default();
        return Err(if error.contains("authentication") {
            Failure::SignIn
        } else {
            Failure::Unreachable
        });
    }
    Ok(answer["command"]["data"].take())
}

fn agy(env: &Env, args: &[&str]) -> Result<String, Failure> {
    let mut env = env.clone();
    env.insert("AGY_CLI_FORCE_FILE_TOKEN_STORAGE".into(), "true".into());
    run_bounded(
        "agy".as_ref(),
        &arguments(args),
        Path::new("/"),
        &env,
        &[],
        None,
        BOUND,
    )
    .map(|output| output.stdout)
    .map_err(failed)
}

/// A window of Gemini's group.
fn window(bucket: &Value) -> Option<Window> {
    let name = match bucket["id"].as_str()? {
        "gemini-weekly" => "week",
        "gemini-5h" => "5 hours",
        _ => return None,
    };
    let remaining = bucket["remaining_fraction"].as_f64()?;
    // A reset that cannot be read costs the window its reset, not its figure.
    let until = bucket["reset_time"]
        .as_str()
        .and_then(|text| Utc::parse(text).ok());
    Some(Window {
        name: name.to_owned(),
        left: Some((remaining * 100.0).round() as u32),
        // A window that has not begun is given the epoch.
        until: until.filter(|at| at.0 > 0),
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
        &[],
        &["--mode", "--print-timeout", "--add-dir", "--log-file"],
    )?;
    command
        .env("AGY_CLI_FORCE_FILE_TOKEN_STORAGE", "true")
        .args([
            "--output-format",
            "json",
            "--mode",
            "plan",
            "--model",
            run.model.as_deref().unwrap(),
        ])
        .args(flags)
        .arg(format!("--print={prompt}"));
    Ok(())
}

fn print_record(env: &Env, output: &str) -> Option<super::Proof> {
    let result: Value = serde_json::from_str(output).ok()?;
    if result["status"] != "SUCCESS" {
        return None;
    }
    let session = super::session_key(result["conversation_id"].as_str()?)?;
    let path = home(env)
        .ok()?
        .join(".gemini/antigravity-cli/brain")
        .join(session)
        .join(".system_generated/logs/transcript_full.jsonl");
    let record = std::fs::read_to_string(path).ok()?;
    let lines: Vec<Value> = record
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()
        .ok()?;
    Some(super::Proof {
        session: session.into(),
        models: lines
            .iter()
            .filter_map(|line| line["model"].as_str().map(str::to_owned))
            .collect(),
        answer: result["response"].as_str()?.into(),
    })
}

fn session(_: &crate::models::table::Table) -> Result<super::SessionSettings, String> {
    Ok(super::SessionSettings::default())
}
