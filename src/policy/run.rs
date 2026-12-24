//! Start a second harness with the city's model, effort and session defaults.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

use crate::capacity::Env;
use crate::capacity::table::Table;
use crate::clock::Utc;

use super::resolve::{self, Resolved};
use super::{RUN_ID_ENV, SHORT_NAMES, codex_policy_args, may_give, quote, record};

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
    if provider == "codex" {
        super::room::codex_allows(env)?;
    }
    let alias = env.get(OsStr::new("GC_ALIAS"));
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    // The audit joins the line written here to the one session this starts:
    // by the Claude session's id where this can know it before the start, else
    // by this id, which the harness's `session` line carries back.
    let id = run_id().map_err(|error| format!("cannot give this run an id: {error}"))?;
    let session = (provider == "claude")
        .then(|| claude_session(arguments, &id))
        .flatten();
    // The harness's hooks find the city by `GC_CITY` alone, so they are given
    // the one this run resolved, as `--city` may have named it.
    let exported = std::path::absolute(city)
        .map_err(|error| format!("cannot resolve {}: {error}", city.display()))?;
    let prepare = |moved: Option<&record::PendingMove>| -> Result<_, String> {
        let resolved = resolve::resolve(
            table,
            city,
            kind,
            Some(provider),
            moved.map(|m| m.direction),
        )?;
        let mut command = launch(table, city, env, &resolved)?;
        command.env(RUN_ID_ENV, &id).env("GC_CITY", &exported);
        if let Some((session, true)) = &session {
            command.args(["--session-id", session.as_str()]);
        }
        command.args(arguments);
        let mut line = record::run_line(env, now, &resolved, moved.map(|m| m.direction))
            .map_err(|error| error.to_string())?;
        line["run"] = id.as_str().into();
        if let Some((session, _)) = &session {
            line["harness_session"] = session.as_str().into();
        }
        Ok((command, line))
    };
    let dir = table.dir(city);
    // As at the hook: only a launch that uses a move writes its line under
    // the moves lock, and never waits there for a busy log.
    let (mut command, unwritten) = if alias.is_some_and(|alias| alias == "mayor") {
        let until = std::time::Instant::now() + record::BUSY_WAIT;
        record::take_if(&dir, kind, now, None, until, |moved| {
            let (command, line) = prepare(moved).map_err(io::Error::other)?;
            if moved.is_some() {
                record::append_held(&dir, std::slice::from_ref(&line), now, until)?;
                return Ok(((command, None), true));
            }
            Ok(((command, Some(line)), false))
        })
        .map_err(|error| error.to_string())?
    } else {
        let (command, line) = prepare(None)?;
        (command, Some(line))
    };
    if let Some(line) = unwritten {
        record::append(&dir, &[line], now).map_err(|error| error.to_string())?;
    }
    Err(format!("cannot start {provider}: {}", command.exec()))
}

/// A new version 4 UUID, the shape `claude --session-id` takes.
fn run_id() -> io::Result<String> {
    let mut bytes = [0_u8; 16];
    fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}

/// The id of the Claude session these arguments start, where it is known before
/// the start, and whether Claude must be told it with `--session-id`: the one
/// the arguments name themselves, else, for a print run that continues no
/// conversation, `id`. Codex takes no id, so none is known for it.
fn claude_session(arguments: &[OsString], id: &str) -> Option<(String, bool)> {
    let words: Vec<&str> = arguments
        .iter()
        .map(|argument| argument.to_str().unwrap_or_default())
        .take_while(|&word| word != "--")
        .collect();
    let named = words.iter().enumerate().find_map(|(at, word)| {
        let rest = word.strip_prefix("--session-id")?;
        match rest {
            "" => words.get(at + 1).copied(),
            _ => rest.strip_prefix('='),
        }
    });
    if let Some(named) = named {
        return Some((named.to_owned(), false));
    }
    let continues = words.iter().any(|word| {
        let flag = word.split('=').next().unwrap_or(word);
        ["--continue", "--resume", "--from-pr", "--teleport"].contains(&flag)
            // `-c` and `-r`, alone or among other short flags.
            || (word.starts_with('-') && !word.starts_with("--") && word.contains(['c', 'r']))
    });
    let prints = words.iter().any(|&word| word == "-p" || word == "--print");
    (prints && !continues).then(|| (id.to_owned(), true))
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
        command.args(codex_policy_args(policy, &floor));
        command.args([
            "--model",
            &resolved.model,
            "-c",
            &format!("model_reasoning_effort={}", quote(&resolved.effort)),
        ]);
    }
    Ok(command)
}
