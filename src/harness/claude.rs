//! Claude Code. Its account is asked at the usage address with its own sign-in,
//! which reaches `curl` on its standard input and nowhere else.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{
    Account, BOUND, Catalogue, Failure, Harness, ModelScope, Window, arguments, failed, home, left,
    model_id,
};
use crate::clock::Utc;
use crate::process::{Env, run_bounded};

pub(super) const HARNESS: Harness = Harness {
    name: "claude",
    command: "claude",
    hand_template: "weforge-method.hand-on-claude",
    print_args,
    print_record,
    session,
    title: "Claude",
    read,
    models,
    phone_reachable: true,
    effort_in_model: false,
};

fn read(env: &Env) -> Result<Account, Failure> {
    account(&get(env, "/api/oauth/usage")?)
}

fn models(env: &Env) -> Result<Catalogue, Failure> {
    let data = get(env, "/v1/models?limit=100")?;
    if data["has_more"].as_bool() != Some(false) {
        return Err(Failure::Shape);
    }
    data["data"]
        .as_array()
        .ok_or(Failure::Shape)?
        .iter()
        .map(|row| row["id"].as_str().and_then(model_id).ok_or(Failure::Shape))
        .collect()
}

fn get(env: &Env, path: &str) -> Result<Value, Failure> {
    let url = format!("https://api.anthropic.com{path}");
    let config = format!("header = \"Authorization: Bearer {}\"\n", token(env)?);
    let args = arguments(&[
        // First, so that no `.curlrc` can trace the token into a file.
        "--disable",
        "--silent",
        "--config",
        "-",
        "--header",
        "anthropic-beta: oauth-2025-04-20",
        "--header",
        "anthropic-version: 2023-06-01",
        "--write-out",
        "\\n%{http_code}",
        &url,
    ]);
    let output = run_bounded(
        "curl".as_ref(),
        &args,
        Path::new("/"),
        env,
        &[],
        Some(config.as_bytes()),
        BOUND,
    )
    .map_err(failed)?;
    let (body, status) = output
        .stdout
        .trim_end()
        .rsplit_once('\n')
        .ok_or(Failure::Unreachable)?;
    match status.parse() {
        Ok(200) => serde_json::from_str(body).map_err(|_| Failure::Shape),
        Ok(401 | 403) => Err(Failure::SignIn),
        Ok(status) => Err(Failure::Http(status)),
        Err(_) => Err(Failure::Unreachable),
    }
}

/// The sign-in's token, which must not end its line of `curl`'s configuration.
fn token(env: &Env) -> Result<String, Failure> {
    let text = fs::read_to_string(home(env)?.join(".claude/.credentials.json"))
        .map_err(|_| Failure::SignIn)?;
    let data: Value = serde_json::from_str(&text).map_err(|_| Failure::SignIn)?;
    data["claudeAiOauth"]["accessToken"]
        .as_str()
        .filter(|token| !token.is_empty() && !token.contains(['"', '\\', '\n']))
        .map(str::to_owned)
        .ok_or(Failure::SignIn)
}

fn account(data: &Value) -> Result<Account, Failure> {
    let windows = data["limits"]
        .as_array()
        .filter(|limits| !limits.is_empty())
        .ok_or(Failure::Shape)?
        .iter()
        .map(window)
        .collect::<Result<_, _>>()?;
    // The switch for extra usage, and whether credits can pay even so: a run
    // stops only where the account says no to both.
    let extra = &data["extra_usage"];
    let paid = match (
        extra["is_enabled"].as_bool(),
        extra["credits_can_pay"].as_str(),
    ) {
        (Some(true), _) | (_, Some("yes")) => Some(true),
        (Some(false), Some("no")) => Some(false),
        _ => None,
    };
    Ok(Account {
        windows,
        paid,
        ended: false,
    })
}

fn window(limit: &Value) -> Result<Window, Failure> {
    let name = match limit["group"].as_str() {
        Some("weekly") => "week",
        Some("session") => "5 hours",
        Some(other) => other,
        None => return Err(Failure::Shape),
    };
    let scope = &limit["scope"]["model"];
    let display = scope["display_name"].as_str();
    let model = scope["id"]
        .as_str()
        .and_then(model_id)
        .map(ModelScope::Id)
        .or_else(|| {
            let name = display?.trim().to_ascii_lowercase();
            let name = name.strip_prefix("claude ").unwrap_or(&name);
            model_id(&format!("claude-{}", name.replace([' ', '.'], "-"))).map(ModelScope::Display)
        });
    let until = match limit["resets_at"].as_str() {
        None => None,
        // It names UTC as `+00:00`.
        Some(text) => Some(Utc::parse(&text.replace("+00:00", "Z")).map_err(|_| Failure::Shape)?),
    };
    let name = display.map_or_else(|| name.to_owned(), |model| format!("{name}, {model}"));
    Ok(Window {
        // It reaches a terminal, where a control character could hide a line.
        name: name.replace(char::is_control, ""),
        left: Some(left(limit["percent"].as_u64().ok_or(Failure::Shape)?)),
        until,
        one_model: !limit["scope"].is_null(),
        model,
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
        &[
            "--permission-mode",
            "--max-turns",
            "--add-dir",
            "--disallowedTools",
            "--allowedTools",
        ],
    )?;
    command
        .args([
            "--print",
            "--output-format",
            "json",
            "--permission-mode",
            "plan",
            "--model",
            run.model.as_deref().unwrap(),
            "--effort",
            run.effort.as_deref().unwrap(),
        ])
        .args(flags)
        .args(["--", prompt]);
    Ok(())
}

fn print_record(env: &Env, output: &str) -> Option<super::Proof> {
    let result: Value = serde_json::from_str(output).ok()?;
    if result["is_error"] != false {
        return None;
    }
    let session = super::session_key(result["session_id"].as_str()?)?;
    let record = crate::policy::records::claude(&home(env).ok()?, session).ok()??;
    Some(super::Proof {
        session: session.into(),
        models: record
            .turns
            .into_iter()
            .map(|turn| turn.model)
            .filter(|model| model != "<synthetic>")
            .collect(),
        answer: result["result"].as_str()?.into(),
    })
}

fn session(table: &crate::models::table::Table) -> Result<super::SessionSettings, String> {
    use crate::models::table::Tier::{Heavyweight, Lightweight, Middleweight};
    use serde_json::json;
    let mut settings = super::SessionSettings::default();
    let mut agents = serde_json::Map::new();
    for (name, why) in table.kinds() {
        let run = table.kind(name, "claude", Some("claude"), None)?;
        agents.insert(
            format!("weforge-method-{name}"),
            json!({
                "description": why, "prompt": "", "model": run.model, "effort": run.effort
            }),
        );
    }
    settings
        .args
        .extend(["--agents".into(), Value::Object(agents).to_string()]);
    let research = table.kind("research", "claude", Some("claude"), None)?;
    settings.env.extend([
        ("CLAUDE_CODE_SUBAGENT_MODEL", research.model.unwrap()),
        ("CLAUDE_CODE_SUBAGENT_EFFORT", research.effort.unwrap()),
        ("CLAUDE_CODE_DISABLE_FAST_MODE", "1".into()),
        ("CLAUDE_CODE_DISABLE_ADVISOR_TOOL", "1".into()),
    ]);
    for (name, tier) in [
        ("ANTHROPIC_DEFAULT_OPUS_MODEL", Heavyweight),
        ("ANTHROPIC_DEFAULT_SONNET_MODEL", Middleweight),
        ("ANTHROPIC_DEFAULT_HAIKU_MODEL", Lightweight),
    ] {
        if let Some(model) = table.model_at("claude", tier) {
            settings.env.insert(name, model.into());
        }
    }
    if super::native_admission() {
        settings.args.extend([
            "--settings".into(),
            json!({"permissions": {"deny": [
                "Agent(model:*)", "Agent(Explore)", "Agent(Plan)",
                "Bash(claude *-p *)", "Bash(claude *--print *)", "Bash(claude *--print=*)",
                "Bash(agy *-p *)", "Bash(agy *--print *)", "Bash(agy *--print=*)",
                "Bash(agy *--prompt *)", "Bash(agy *--prompt=*)", "Bash(agy *-p=*)",
                "Bash(codex exec *)", "Bash(codex * exec *)", "Bash(codex e *)", "Bash(codex * e *)"
            ]}})
            .to_string(),
        ]);
    }
    Ok(settings)
}
