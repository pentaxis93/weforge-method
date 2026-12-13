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
//! policy audit record before starting the harness. A Claude hand without a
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

/// Between the slug and the rig in a session's name.
const SEPARATOR: &str = " · ";

/// What the pack's agents' aliases carry between the rig and the slug.
const PACK_PREFIX: &str = "weforge-method.";

/// The name of a session whose alias could not be read.
const UNREAD: &str = "hand · slug unread";

/// The program whose flags the launcher knows.
const CLAUDE: &str = "claude";

/// The other program whose model and effort flags the launcher knows.
const CODEX: &str = "codex";

/// The exit status of a launcher that was given no program.
const USAGE: i32 = 2;

/// The exit status of a launcher that could not start the program.
const NOT_STARTED: i32 = 1;

/// The session's name from its alias, `<rig>/weforge-method.<slug>` or, at the
/// city, `weforge-method.<slug>`; or the reason the alias cannot be read.
pub fn name(alias: Option<&str>) -> Result<String, String> {
    let alias = alias.ok_or("GC_ALIAS is not set")?;
    let (rig, rest) = match alias.split_once('/') {
        Some((rig, rest)) => (Some(rig), rest),
        None => (None, alias),
    };
    if rig == Some("") {
        return Err(format!("alias {alias:?} has an empty rig"));
    }
    let Some(slug) = rest.strip_prefix(PACK_PREFIX) else {
        return Err(format!("alias {alias:?} is not one of the pack's agents"));
    };
    if slug.is_empty() || slug.contains('/') {
        return Err(format!("alias {alias:?} has no slug"));
    }
    Ok(format!("{slug}{SEPARATOR}{}", rig.unwrap_or("city")))
}

/// The arguments the program is started with: `rest` as Gas City passed it,
/// with Claude's `--name` and `--remote-control` for `name` in front when the
/// program is Claude.
pub fn arguments(program: &OsStr, name: &str, rest: &[OsString]) -> Vec<OsString> {
    if Path::new(program).file_name() != Some(OsStr::new(CLAUDE)) {
        return rest.to_vec();
    }
    ["--name", name, "--remote-control", name]
        .into_iter()
        .map(OsString::from)
        .chain(rest.iter().cloned())
        .collect()
}

/// The arguments with the model and effort a hand's kind resolved to in place
/// of those Gas City passed, and nothing else changed.
///
/// For `claude` the word after `--model` and after `--effort` is replaced;
/// for `codex`, the word after `--model` (or `-m`) and the value of the `-c`
/// that sets `model_reasoning_effort`. Where Gas City passed none, the pair
/// goes in front of the other arguments. Any other program gets its arguments
/// as they are.
pub fn with_policy(program: &OsStr, args: &[OsString], model: &str, effort: &str) -> Vec<OsString> {
    let model_flags: &[&str] = match program_name(program) {
        Some(CLAUDE) => &["--model"],
        Some(CODEX) => &["--model", "-m"],
        _ => return args.to_vec(),
    };
    let claude = program_name(program) == Some(CLAUDE);
    let mut out = args.to_vec();
    let model_set = set_after(&mut out, model_flags, model);
    let effort_set = if claude {
        set_after(&mut out, &["--effort"], effort)
    } else {
        set_codex_effort(&mut out, effort)
    };
    let mut front = Vec::new();
    if !model_set {
        front.extend(["--model", model].map(OsString::from));
    }
    if !effort_set {
        if claude {
            front.extend(["--effort", effort].map(OsString::from));
        } else {
            front.extend(["-c".to_owned(), format!("{CODEX_EFFORT}{effort}")].map(OsString::from));
        }
    }
    front.extend(out);
    front
}

/// The `-c` key Codex's reasoning effort is set by, with its `=`.
const CODEX_EFFORT: &str = "model_reasoning_effort=";

/// The program's file name as text, when it is UTF-8.
fn program_name(program: &OsStr) -> Option<&str> {
    Path::new(program).file_name()?.to_str()
}

/// Put `value` after the first of `flags` found in `args`, in place of the
/// word that was there, or after it where it ends the arguments. Returns
/// whether a flag was found.
fn set_after(args: &mut Vec<OsString>, flags: &[&str], value: &str) -> bool {
    let Some(at) = args
        .iter()
        .position(|arg| flags.iter().any(|flag| arg == flag))
    else {
        return false;
    };
    match args.get_mut(at + 1) {
        Some(word) => *word = OsString::from(value),
        None => args.push(OsString::from(value)),
    }
    true
}

/// Replace the value of the `-c` that sets Codex's reasoning effort. Returns
/// whether one was found.
fn set_codex_effort(args: &mut [OsString], effort: &str) -> bool {
    let found = args.windows(2).position(|pair| {
        pair[0] == "-c"
            && pair[1]
                .to_str()
                .is_some_and(|value| value.starts_with(CODEX_EFFORT))
    });
    let Some(at) = found else {
        return false;
    };
    args[at + 1] = OsString::from(format!("{CODEX_EFFORT}{effort}"));
    true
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
        return USAGE;
    };

    let alias = env.get(OsStr::new("GC_ALIAS"));
    let readable = alias.and_then(|alias| alias.to_str());
    // The log names the alias, whatever made it unreadable.
    let name = name(readable).unwrap_or_else(|_| {
        log(
            env,
            &format!(
                "cannot read a rig and a slug from alias '{}'",
                alias
                    .map(|alias| alias.to_string_lossy())
                    .unwrap_or_default()
            ),
        );
        UNREAD.to_string()
    });
    let rest = match policy_for(env, readable.filter(|_| name != UNREAD), program, rest) {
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
    let error = Command::new(program)
        .args(arguments(program, &name, &rest))
        .exec();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rig_alias_gives_the_slug_then_the_rig() {
        assert_eq!(
            name(Some("alpha/weforge-method.twin")),
            Ok("twin · alpha".to_string())
        );
    }

    #[test]
    fn a_city_alias_gives_the_slug_then_city() {
        assert_eq!(
            name(Some("weforge-method.twin")),
            Ok("twin · city".to_string())
        );
    }

    #[test]
    fn an_adhoc_alias_reads_as_a_slug() {
        assert_eq!(
            name(Some("alpha/weforge-method.hand-adhoc-3f2a")),
            Ok("hand-adhoc-3f2a · alpha".to_string())
        );
    }

    #[test]
    fn an_alias_that_is_not_a_rig_and_a_slug_gives_its_reason() {
        for (alias, reason) in [
            (None, "GC_ALIAS is not set"),
            (Some(""), "is not one of the pack's agents"),
            (Some("mayor"), "is not one of the pack's agents"),
            (Some("alpha/weforge-method."), "has no slug"),
            (Some("weforge-method."), "has no slug"),
            (
                Some("weforge-method.a/b"),
                "is not one of the pack's agents",
            ),
            (Some("/weforge-method.twin"), "has an empty rig"),
            (Some("alpha/other.twin"), "is not one of the pack's agents"),
        ] {
            let error = name(alias).expect_err(&format!("{alias:?} must not be readable"));
            assert!(
                error.contains(reason),
                "{alias:?}: {error:?} lacks {reason:?}"
            );
        }
    }

    fn os(strings: &[&str]) -> Vec<OsString> {
        strings.iter().map(OsString::from).collect()
    }

    #[test]
    fn claude_gets_the_name_and_remote_control_before_its_arguments() {
        for program in ["claude", "/usr/bin/claude", "dir/claude"] {
            assert_eq!(
                arguments(OsStr::new(program), "n", &os(&["a", "b"])),
                os(&["--name", "n", "--remote-control", "n", "a", "b"]),
                "{program}"
            );
        }
    }

    #[test]
    fn another_program_gets_its_arguments_alone() {
        for program in ["codex", "claude-code", "/opt/claude/run", "claude "] {
            assert_eq!(
                arguments(OsStr::new(program), "n", &os(&["a", "b"])),
                os(&["a", "b"]),
                "{program}"
            );
        }
    }

    #[test]
    fn claude_gets_the_model_and_effort_in_front_where_gas_city_passed_none() {
        assert_eq!(
            with_policy(
                OsStr::new("claude"),
                &os(&["--permission-mode", "x", "the prompt"]),
                "claude-sonnet-5-5",
                "high"
            ),
            os(&[
                "--model",
                "claude-sonnet-5-5",
                "--effort",
                "high",
                "--permission-mode",
                "x",
                "the prompt"
            ])
        );
    }

    #[test]
    fn claude_has_its_model_and_effort_replaced_where_gas_city_passed_them() {
        assert_eq!(
            with_policy(
                OsStr::new("/usr/bin/claude"),
                &os(&[
                    "--model",
                    "old",
                    "--permission-mode",
                    "x",
                    "--effort",
                    "low",
                    "the prompt"
                ]),
                "new",
                "max"
            ),
            os(&[
                "--model",
                "new",
                "--permission-mode",
                "x",
                "--effort",
                "max",
                "the prompt"
            ])
        );
    }

    #[test]
    fn claude_has_one_replaced_and_the_other_inserted_in_front() {
        assert_eq!(
            with_policy(
                OsStr::new("claude"),
                &os(&["--effort", "low", "a", "p"]),
                "m",
                "high"
            ),
            os(&["--model", "m", "--effort", "high", "a", "p"])
        );
        assert_eq!(
            with_policy(
                OsStr::new("claude"),
                &os(&["a", "--model", "old", "p"]),
                "m",
                "high"
            ),
            os(&["--effort", "high", "a", "--model", "m", "p"])
        );
    }

    #[test]
    fn codex_gets_its_model_and_effort_inserted_in_front() {
        assert_eq!(
            with_policy(OsStr::new("codex"), &os(&["exec", "p"]), "gpt-x", "xhigh"),
            os(&[
                "--model",
                "gpt-x",
                "-c",
                "model_reasoning_effort=xhigh",
                "exec",
                "p"
            ])
        );
    }

    #[test]
    fn codex_has_its_model_and_effort_replaced_where_gas_city_passed_them() {
        assert_eq!(
            with_policy(
                OsStr::new("codex"),
                &os(&[
                    "-c",
                    "other=1",
                    "-c",
                    "model_reasoning_effort=low",
                    "--model",
                    "old",
                    "p"
                ]),
                "gpt-x",
                "high"
            ),
            os(&[
                "-c",
                "other=1",
                "-c",
                "model_reasoning_effort=high",
                "--model",
                "gpt-x",
                "p"
            ])
        );
    }

    #[test]
    fn another_program_has_nothing_replaced_or_inserted() {
        for program in ["claude-code", "/opt/claude/run", "gemini"] {
            assert_eq!(
                with_policy(OsStr::new(program), &os(&["a", "b"]), "m", "high"),
                os(&["a", "b"]),
                "{program}"
            );
        }
    }
}
