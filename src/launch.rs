//! The command of the pack's `hand` provider: it names a hand's session and
//! starts Remote Control, then becomes the provider's program.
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
//! city. The
//! launcher answers for itself only when it starts nothing: `--version` alone,
//! or no program at all.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Between the slug and the rig in a session's name.
const SEPARATOR: &str = " · ";

/// What the pack's agents' aliases carry between the rig and the slug.
const PACK_PREFIX: &str = "weforge-method.";

/// The name of a session whose alias could not be read.
const UNREAD: &str = "hand · slug unread";

/// The program whose flags the launcher knows.
const CLAUDE: &str = "claude";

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

/// Start the program `args` names, in place of this process, and return the
/// status to exit with only when that fails. `args` are those after the
/// launcher's own name: the program, then its arguments.
pub fn run(args: Vec<OsString>, env: &HashMap<OsString, OsString>) -> i32 {
    let Some((program, rest)) = args.split_first() else {
        eprintln!("usage: weforge-launch <program> [argument...]");
        return USAGE;
    };
    if args.len() == 1 && program == "--version" {
        println!("weforge-launch {}", crate::version::commit_and_version());
        return 0;
    }

    let alias = env.get(OsStr::new("GC_ALIAS"));
    // The log names the alias, whatever made it unreadable.
    let name = name(alias.and_then(|alias| alias.to_str())).unwrap_or_else(|_| {
        log(
            env,
            &alias
                .map(|alias| alias.to_string_lossy())
                .unwrap_or_default(),
        );
        UNREAD.to_string()
    });
    let error = Command::new(program)
        .args(arguments(program, &name, rest))
        .exec();
    eprintln!(
        "weforge-launch: cannot start {}: {error}",
        program.to_string_lossy()
    );
    NOT_STARTED
}

/// Add a line naming the unreadable `alias` to `launch.log` under the city,
/// when there is a city to write in and the write succeeds. An absent alias is
/// named as the empty one. A launcher that cannot log still starts the program.
fn log(env: &HashMap<OsString, OsString>, alias: &str) {
    let Some(city) = ["GC_CITY_PATH", "GC_CITY"]
        .into_iter()
        .filter_map(|variable| env.get(OsStr::new(variable)))
        .find(|city| !city.is_empty())
        .map(PathBuf::from)
    else {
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
        let _ = writeln!(
            file,
            "{when} weforge-launch: cannot read a rig and a slug from alias '{alias}'"
        );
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
}
