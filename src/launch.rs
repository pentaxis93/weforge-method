//! Start the harness for a hand on the provider fixed when it opened.
//!
//! Gas City gives an agent one list of arguments for all its sessions, so a
//! name that differs by session cannot be one of them. The launcher stands in
//! front of the program instead. It reads the session's alias, `GC_ALIAS`,
//! names the session `<slug> · <rig>` (`<slug> · city` for a hand at the city,
//! so that two changes' hands, or one change's hands in two rigs, never share a
//! name), and replaces itself with the program, which gets every argument Gas
//! City passed, in order, the prompt last. The two flags it adds, `--name` and
//! `--remote-control`, are Claude's, so they are added only in front of a
//! program called `claude`.
//!
//! The launcher writes nothing to the terminal when it starts a program. The
//! hand's pane is that terminal, and Gas City's guide asks a wrapper to keep
//! its diagnostics out of an interactive one. An alias it cannot read stops
//! nothing: the program starts under the name `hand · slug unread`, and a line
//! naming the alias goes to `launch.log` in the pack's directory under the
//! city. With a recorded kind, the launcher resolves the model and effort
//! on the recorded provider, applies any recorded tier move, and writes the
//! policy record before starting the harness. A Claude hand without a
//! record can still start on the defaults Gas City supplies. A Codex hand
//! requires a record. If the launcher cannot apply the policy it logs why
//! and exits.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::capacity::table;
use crate::policy::resolve::{self, Move};
use crate::policy::{CODEX_HAND, codex_policy_args, hands, record};

const CLAUDE: &str = "claude";
const CODEX: &str = "codex";

/// The exit status of a launcher that could not start the program.
const NOT_STARTED: i32 = 1;

/// The session's name from its alias, `<rig>/weforge-method.<slug>` or, at the
/// city, `weforge-method.<slug>`.
fn name(alias: &str) -> Option<String> {
    let (rig, rest) = alias.split_once('/').unwrap_or(("city", alias));
    let slug = rest.strip_prefix("weforge-method.")?;
    (!rig.is_empty() && !slug.is_empty() && !slug.contains('/')).then(|| format!("{slug} · {rig}"))
}

/// The arguments with the model and effort a hand's kind resolved to in place
/// of those Gas City passed, or in front of the others where it passed none.
///
/// For `claude` they are the words after `--model` and `--effort`; for `codex`,
/// the word after `--model` (or `-m`) and the value of the `-c` that sets
/// `model_reasoning_effort`. Any other program gets its arguments as they are.
fn with_policy(program: &OsStr, args: &[OsString], model: &str, effort: &str) -> Vec<OsString> {
    let (model_flags, effort_flag, effort_key): (&[&str], _, _) = match program_name(program) {
        Some(CLAUDE) => (&["--model"], "--effort", ""),
        Some(CODEX) => (&["--model", "-m"], "-c", "model_reasoning_effort="),
        _ => return args.to_vec(),
    };
    let mut out = args.to_vec();
    let mut front = Vec::new();
    for (flags, key, value) in [
        (model_flags, "", model),
        (&[effort_flag], effort_key, effort),
    ] {
        let word = OsString::from(format!("{key}{value}"));
        // Codex passes other `-c` flags, so the word must set `key`; an empty
        // key takes any word.
        let found = out.windows(2).position(|pair| {
            flags.iter().any(|flag| pair[0] == *flag)
                && pair[1].as_encoded_bytes().starts_with(key.as_bytes())
        });
        match found {
            Some(at) => out[at + 1] = word,
            None => front.extend([OsString::from(flags[0]), word]),
        }
    }
    front.extend(out);
    front
}

/// The program's file name as text, when it is UTF-8.
fn program_name(program: &OsStr) -> Option<&str> {
    Path::new(program).file_name()?.to_str()
}

/// Resolve the recorded kind on the provider fixed when the hand opened, and
/// record the launch in the same log that the harness's hooks use.
fn policy_for(
    env: &HashMap<OsString, OsString>,
    alias: Option<&str>,
    program: &OsStr,
    args: &[OsString],
) -> Result<Option<Vec<OsString>>, String> {
    let Some(city) = city(env) else {
        return Ok(None);
    };
    if !city.join("capacity.toml").exists() {
        return Ok(None);
    }
    let table = table::load(&city)?;
    let Some(policy) = &table.policy else {
        return Ok(None);
    };
    // An alias that cannot be read is logged on its own; it has no record.
    let Some(alias) = alias else {
        return Ok(None);
    };
    let dir = table.dir(&city);
    let provider = program_name(program).unwrap_or_default();
    let session = env
        .get(OsStr::new("GC_SESSION_ID"))
        .and_then(|v| v.to_str());
    let Some(entry) = hands::for_launch(&dir, alias, provider, session)? else {
        log(env, &format!("no record of a kind for alias '{alias}'"));
        return Ok(None);
    };
    let moved = match entry.moved.as_deref() {
        None => None,
        Some("up") => Some(Move::Up),
        Some("down") => Some(Move::Down),
        Some(other) => return Err(format!("the record for alias '{alias}' has move '{other}'")),
    };
    let resolved = resolve::resolve(&table, &city, &entry.kind, Some(&entry.provider), moved)?;
    let mut arguments = Vec::new();
    // Gas City's explicit resume command carries option defaults but drops
    // the provider's args_append. Restore the policy settings on resume.
    if provider == CODEX && args.first().is_some_and(|arg| arg == "resume") {
        let floor = resolve::resolve(&table, &city, "research", Some(provider), None)?;
        arguments.extend(
            codex_policy_args(policy, &floor)
                .into_iter()
                .map(OsString::from),
        );
    }
    arguments.extend(with_policy(
        program,
        args,
        &resolved.model,
        &resolved.effort,
    ));
    let now = crate::clock::now(env).map_err(|error| error.to_string())?;
    let mut line =
        record::run_line(env, now, &resolved, moved).map_err(|error| error.to_string())?;
    line["hand"] = serde_json::Value::Bool(true);
    if let Some(works) = entry.works {
        line["works"] = serde_json::json!(works);
    }
    record::append(&dir, &[line], now).map_err(|error| error.to_string())?;
    Ok(Some(arguments))
}

/// The city the session runs in: `GC_CITY_PATH`, else `GC_CITY`.
fn city(env: &HashMap<OsString, OsString>) -> Option<PathBuf> {
    ["GC_CITY_PATH", "GC_CITY"]
        .into_iter()
        .filter_map(|variable| env.get(OsStr::new(variable)))
        .find(|city| !city.is_empty())
        .map(PathBuf::from)
}

/// Start the program `args` names, in place of this process, and return the
/// status to exit with only when that fails. `args` are those after the
/// launcher's own name: the program, then its arguments.
pub fn run(args: Vec<OsString>, env: &HashMap<OsString, OsString>) -> i32 {
    if args.len() == 1 && args[0] == "--version" {
        println!("weforge-launch {}", crate::version::commit_and_version());
        return 0;
    }
    // The Codex provider inherits its base's entire argument list from Gas
    // City. The template supplies the executable without replacing that list.
    let codex_hand = env
        .get(OsStr::new("GC_TEMPLATE"))
        .and_then(|value| value.to_str())
        .is_some_and(|template| template.rsplit('/').next() == Some(CODEX_HAND));
    let (program, rest) = if codex_hand {
        (OsStr::new(CODEX), args.as_slice())
    } else if let Some((program, rest)) = args.split_first() {
        (program.as_os_str(), rest)
    } else {
        eprintln!("usage: weforge-launch <program> [argument...]");
        return 2;
    };

    let alias = env.get(OsStr::new("GC_ALIAS"));
    let named = alias
        .and_then(|alias| alias.to_str())
        .and_then(|alias| name(alias).map(|name| (alias, name)));
    let (readable, name) = match named {
        Some((alias, name)) => (Some(alias), name),
        None => {
            // The log names the alias, whatever made it unreadable.
            let alias = alias.map(|alias| alias.to_string_lossy());
            log(
                env,
                &format!(
                    "cannot read a rig and a slug from alias '{}'",
                    alias.unwrap_or_default()
                ),
            );
            (None, "hand · slug unread".to_owned())
        }
    };
    let rest = match policy_for(env, readable, program, rest) {
        Ok(Some(arguments)) => arguments,
        Ok(None) if codex_hand => {
            log(
                env,
                "a Codex hand needs its policy record; start it with gc weforge-method hand",
            );
            return NOT_STARTED;
        }
        Ok(None) => rest.to_vec(),
        Err(reason) => {
            // A parse error runs over several lines; the log keeps one line
            // to a start.
            let reason = reason.lines().next().unwrap_or_default();
            log(env, &format!("{reason}; the hand was not started"));
            return NOT_STARTED;
        }
    };
    let mut command = Command::new(program);
    if program_name(program) == Some(CLAUDE) {
        command.args(["--name", &name, "--remote-control", &name]);
    }
    let error = command.args(rest).exec();
    eprintln!(
        "weforge-launch: cannot start {}: {error}",
        program.to_string_lossy()
    );
    NOT_STARTED
}

/// Add `message` as a line to `launch.log` under the city, when there is a
/// city to write in and the write succeeds. A launcher that cannot log still
/// starts the program.
fn log(env: &HashMap<OsString, OsString>, message: &str) {
    let Some(city) = city(env) else {
        return;
    };
    let when =
        crate::clock::now(env).map_or_else(|_| "unknown time".to_string(), |at| at.to_string());
    let directory = crate::state::city_dir(&city);
    let _ = fs::create_dir_all(&directory);
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join("launch.log"))
    {
        let _ = writeln!(file, "{when} weforge-launch: {message}");
    }
}
