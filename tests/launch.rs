//! `weforge-launch` stands in front of a provider's command: it names a hand's
//! session from its alias, asks Claude for Remote Control under that name, and
//! replaces itself with the program, so that Gas City sees and feeds the
//! program's own process. Each scenario runs the built launcher in front of a
//! stand-in program, a shell script that records how it was started.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const LAUNCHER: &str = env!("CARGO_BIN_EXE_weforge-launch");

/// A hand's alias when the pack's agent has a rig and a slug.
const RIG_ALIAS: &str = "alpha/weforge-method.twin";

/// What Gas City passes a Claude session: the permission mode, the settings
/// file, the conversation id and, last, the prompt.
const GAS_CITY_ARGUMENTS: [&str; 7] = [
    "--permission-mode",
    "x",
    "--settings",
    "s",
    "--session-id",
    "i",
    "the prompt",
];

/// What the stand-in program wrote about its own start.
struct Started {
    program: String,
    alias: String,
    directory: String,
    pid: u32,
    arguments: Vec<String>,
}

/// A directory holding a stand-in program, and the directory it is run from.
struct Stand {
    dir: tempfile::TempDir,
    work: tempfile::TempDir,
    program: PathBuf,
}

impl Stand {
    /// A stand-in whose file name is `name`: `claude` for Claude, anything
    /// else for another program.
    fn named(name: &str) -> Stand {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join(name);
        // Only shell built-ins, so that the record does not depend on PATH,
        // which the launcher is run without.
        let script = r#"#!/bin/sh
record="${0%/*}/record"
{
    printf 'program=%s\n' "$0"
    printf 'alias=%s\n' "$GC_ALIAS"
    printf 'directory=%s\n' "$(pwd)"
    printf 'pid=%s\n' "$$"
    for argument in "$@"; do
        printf 'argument=%s\n' "$argument"
    done
} > "$record"
exit 0
"#;
        fs::write(&program, script).unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        Stand {
            dir,
            work: tempfile::tempdir().unwrap(),
            program,
        }
    }

    /// The launcher, told to start the stand-in with `arguments` after it, in
    /// an environment of only what a test sets.
    fn command(&self, arguments: &[&str]) -> Command {
        let mut command = Command::new(LAUNCHER);
        command
            .arg(&self.program)
            .args(arguments)
            .env_clear()
            .current_dir(self.work.path());
        command
    }

    /// Run the launcher with the alias and city given and read what the
    /// stand-in recorded.
    fn started(&self, alias: Option<&str>, city: Option<&Path>, arguments: &[&str]) -> Started {
        let mut command = self.command(arguments);
        if let Some(alias) = alias {
            command.env("GC_ALIAS", alias);
        }
        if let Some(city) = city {
            command.env("GC_CITY_PATH", city);
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "the launcher must end with the program's status 0, got {:?}",
            output.status.code()
        );
        assert_silent(&output);
        self.record()
    }

    fn record(&self) -> Started {
        let text = fs::read_to_string(self.dir.path().join("record"))
            .expect("the stand-in program must have been started and have written its record");
        let mut program = String::new();
        let mut alias = String::new();
        let mut directory = String::new();
        let mut pid = 0;
        let mut arguments = Vec::new();
        for line in text.lines() {
            let (key, value) = line.split_once('=').unwrap();
            match key {
                "program" => program = value.to_string(),
                "alias" => alias = value.to_string(),
                "directory" => directory = value.to_string(),
                "pid" => pid = value.parse().unwrap(),
                "argument" => arguments.push(value.to_string()),
                other => panic!("unknown record line {other}"),
            }
        }
        Started {
            program,
            alias,
            directory,
            pid,
            arguments,
        }
    }
}

/// The launcher writes nothing to the terminal it shares with the hand.
fn assert_silent(output: &Output) {
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "the launcher must write nothing to standard output"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "",
        "the launcher must write nothing to standard error"
    );
}

/// The arguments Claude should receive for `name`: the two flags, then what
/// Gas City passed.
fn named_and_remote(name: &str, rest: &[&str]) -> Vec<String> {
    ["--name", name, "--remote-control", name]
        .into_iter()
        .chain(rest.iter().copied())
        .map(str::to_string)
        .collect()
}

fn strings(arguments: &[&str]) -> Vec<String> {
    arguments
        .iter()
        .map(|argument| argument.to_string())
        .collect()
}

#[test]
fn a_rig_hand_is_named_by_its_slug_then_its_rig() {
    let stand = Stand::named("claude");
    let started = stand.started(Some(RIG_ALIAS), None, &GAS_CITY_ARGUMENTS);
    assert_eq!(
        started.arguments,
        named_and_remote("twin · alpha", &GAS_CITY_ARGUMENTS),
        "Claude must get both flags first, then every argument in order, the prompt last"
    );
    assert_eq!(started.alias, RIG_ALIAS, "the alias must reach the program");
}

#[test]
fn a_city_hand_says_it_is_the_city_s() {
    let stand = Stand::named("claude");
    let started = stand.started(Some("weforge-method.twin"), None, &GAS_CITY_ARGUMENTS);
    assert_eq!(
        started.arguments,
        named_and_remote("twin · city", &GAS_CITY_ARGUMENTS)
    );
}

#[test]
fn an_adhoc_alias_reads_as_a_slug() {
    let stand = Stand::named("claude");
    let started = stand.started(
        Some("alpha/weforge-method.hand-adhoc-3f2a"),
        None,
        &GAS_CITY_ARGUMENTS,
    );
    assert_eq!(
        started.arguments,
        named_and_remote("hand-adhoc-3f2a · alpha", &GAS_CITY_ARGUMENTS)
    );
}

#[test]
fn an_alias_it_cannot_read_starts_the_program_all_the_same() {
    let unreadable: [Option<&str>; 5] = [
        None,
        Some(""),
        Some("mayor"),
        Some("alpha/weforge-method."),
        Some("weforge-method.a/b"),
    ];
    for alias in unreadable {
        let stand = Stand::named("claude");
        let city = tempfile::tempdir().unwrap();
        let started = stand.started(alias, Some(city.path()), &GAS_CITY_ARGUMENTS);
        assert_eq!(
            started.arguments,
            named_and_remote("hand · slug unread", &GAS_CITY_ARGUMENTS),
            "alias {alias:?}: the session must say its slug could not be read, \
             and keep every argument Gas City passed"
        );
        let log = fs::read_to_string(
            city.path()
                .join(".gc/runtime/packs/weforge-method/launch.log"),
        )
        .unwrap_or_else(|error| panic!("alias {alias:?}: launch.log must be written: {error}"));
        assert_eq!(
            log.lines().count(),
            1,
            "alias {alias:?}: launch.log must gain one line, got {log:?}"
        );
        let line = log.lines().next().unwrap();
        let (when, said) = line
            .split_once(" weforge-launch: ")
            .unwrap_or_else(|| panic!("alias {alias:?}: no `weforge-launch:` in {line:?}"));
        let bytes = when.as_bytes();
        assert!(
            bytes.len() == 20
                && bytes[4] == b'-'
                && bytes[7] == b'-'
                && bytes[10] == b'T'
                && bytes[13] == b':'
                && bytes[16] == b':'
                && bytes[19] == b'Z',
            "alias {alias:?}: the line must begin with a UTC time, got {when:?}"
        );
        assert_eq!(
            said,
            format!(
                "cannot read a rig and a slug from alias '{}'",
                alias.unwrap_or("")
            ),
            "alias {alias:?}: the line must be the Decisions' line"
        );
    }
}

#[test]
fn an_alias_that_is_not_utf8_is_logged_as_the_alias_it_is() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let stand = Stand::named("claude");
    let city = tempfile::tempdir().unwrap();
    let output = stand
        .command(&GAS_CITY_ARGUMENTS)
        .env(
            "GC_ALIAS",
            OsStr::from_bytes(b"alpha/weforge-method.tw\xffn"),
        )
        .env("GC_CITY_PATH", city.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_silent(&output);
    // The record holds the alias's own bytes, which are not UTF-8.
    let record =
        String::from_utf8_lossy(&fs::read(stand.dir.path().join("record")).unwrap()).into_owned();
    assert!(
        record
            .lines()
            .any(|line| line == "argument=hand · slug unread"),
        "the session must say its slug could not be read, got {record:?}"
    );
    let log = fs::read_to_string(
        city.path()
            .join(".gc/runtime/packs/weforge-method/launch.log"),
    )
    .unwrap();
    assert!(
        log.trim_end().ends_with(
            "cannot read a rig and a slug from alias 'alpha/weforge-method.tw\u{fffd}n'"
        ),
        "got {log:?}"
    );
}

#[test]
fn a_program_that_cannot_start_is_exit_1_with_one_line_on_standard_error() {
    let work = tempfile::tempdir().unwrap();
    let output = Command::new(LAUNCHER)
        .arg(work.path().join("no-such-program"))
        .env_clear()
        .current_dir(work.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.lines().count(), 1, "got {stderr:?}");
    assert!(
        stderr.starts_with("weforge-launch: cannot start ") && stderr.contains("no-such-program"),
        "the line must name the launcher and the program, got {stderr:?}"
    );
}

#[test]
fn no_city_means_no_log_and_no_failure() {
    let stand = Stand::named("claude");
    let started = stand.started(Some("mayor"), None, &GAS_CITY_ARGUMENTS);
    assert_eq!(
        started.arguments,
        named_and_remote("hand · slug unread", &GAS_CITY_ARGUMENTS)
    );
    assert_eq!(
        fs::read_dir(stand.work.path()).unwrap().count(),
        0,
        "with no city to log in, the launcher must write no file where it was run"
    );
}

#[test]
fn another_program_gets_nothing_added() {
    for alias in [
        Some(RIG_ALIAS),
        Some("weforge-method.twin"),
        Some("mayor"),
        None,
    ] {
        let stand = Stand::named("codex");
        let started = stand.started(alias, None, &GAS_CITY_ARGUMENTS);
        assert_eq!(
            started.arguments,
            strings(&GAS_CITY_ARGUMENTS),
            "alias {alias:?}: a program that is not Claude must get exactly the arguments given"
        );
    }
}

#[test]
fn the_launcher_is_replaced_by_the_program() {
    let stand = Stand::named("claude");
    let mut child = stand
        .command(&GAS_CITY_ARGUMENTS)
        .env("GC_ALIAS", RIG_ALIAS)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let id = child.id();
    assert!(child.wait().unwrap().success());
    let started = stand.record();
    assert_eq!(
        started.pid, id,
        "the program must run as the process Gas City started, not as a child of the launcher"
    );
    assert_eq!(
        Path::new(&started.program),
        stand.program,
        "the program must be started by the path it was given"
    );
    assert_eq!(
        Path::new(&started.directory).canonicalize().unwrap(),
        stand.work.path().canonicalize().unwrap(),
        "the program must start where the launcher was run"
    );
}

#[test]
fn the_version_is_the_launcher_s_own() {
    let output = Command::new(LAUNCHER)
        .arg("--version")
        .env_clear()
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "weforge-launch {} {}\n",
            weforge_method::version::COMMIT,
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn a_version_flag_after_the_program_is_the_programs() {
    let stand = Stand::named("claude");
    let started = stand.started(Some(RIG_ALIAS), None, &["--version"]);
    assert_eq!(
        started.arguments,
        named_and_remote("twin · alpha", &["--version"]),
        "every argument after the program is the program's, even one the launcher also answers"
    );
}

#[test]
fn no_program_is_usage() {
    let output = Command::new(LAUNCHER).env_clear().output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        stderr.lines().count(),
        1,
        "usage must be one line, got {stderr:?}"
    );
}
