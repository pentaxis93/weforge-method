//! Running a program that streams, read a line at a time, and what a
//! program is run with.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::ops::ControlFlow;
use std::path::Path;
use std::time::{Duration, Instant};

use weforge_method::process::{Ended, run, run_bounded, run_lines};

fn sh(script: &str, timeout: Duration, stop_at: Option<&str>) -> (Vec<String>, Ended, String) {
    let env: HashMap<OsString, OsString> = std::env::var_os("PATH")
        .map(|path| ("PATH".into(), path))
        .into_iter()
        .collect();
    let mut lines = Vec::new();
    let read = run_lines(
        OsStr::new("sh"),
        &["-c".into(), script.into()],
        Path::new("/"),
        &env,
        timeout,
        |line| {
            lines.push(line.to_owned());
            match Some(line) == stop_at {
                true => ControlFlow::Break(()),
                false => ControlFlow::Continue(()),
            }
        },
    )
    .unwrap();
    (lines, read.ended, read.stderr)
}

#[test]
fn a_line_cut_off_at_the_end_is_not_handed_on() {
    let (lines, ended, _) = sh("printf 'one\\ntwo\\nthr'", Duration::from_secs(10), None);
    assert_eq!(lines, ["one", "two"]);
    assert_eq!(ended, Ended::Exited(0));
}

#[test]
fn a_reader_that_has_enough_ends_a_stream_at_once() {
    let started = Instant::now();
    let (lines, ended, _) = sh(
        "echo one; echo two; exec sleep 60",
        Duration::from_secs(30),
        Some("two"),
    );
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(lines, ["one", "two"]);
    assert_eq!(ended, Ended::Stopped);
}

#[test]
fn a_stream_cut_short_by_its_time_keeps_what_was_read_and_its_errors() {
    let started = Instant::now();
    let (lines, ended, stderr) = sh(
        "echo one; echo trouble >&2; sleep 60 & wait",
        Duration::from_secs(1),
        None,
    );
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(lines, ["one"]);
    assert_eq!(ended, Ended::TimedOut);
    assert_eq!(stderr, "trouble\n");
}

#[test]
fn a_program_that_fails_says_its_status() {
    let (_, ended, stderr) = sh("echo broken >&2; exit 3", Duration::from_secs(10), None);
    assert_eq!(ended, Ended::Exited(3));
    assert_eq!(stderr, "broken\n");
}

#[test]
fn a_stream_faster_than_its_reader_still_ends_at_its_time() {
    let env: HashMap<OsString, OsString> = std::env::var_os("PATH")
        .map(|path| ("PATH".into(), path))
        .into_iter()
        .collect();
    let started = Instant::now();
    let read = run_lines(
        OsStr::new("yes"),
        &[],
        Path::new("/"),
        &env,
        Duration::from_secs(1),
        |_| {
            std::thread::sleep(Duration::from_millis(1));
            ControlFlow::Continue(())
        },
    )
    .unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(read.ended, Ended::TimedOut);
}

#[test]
fn bd_is_run_with_its_metrics_off_unless_the_environment_says_otherwise() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    for name in ["bd", "other"] {
        let script = dir.path().join(name);
        std::fs::write(
            &script,
            "#!/bin/sh\nprintf '%s\\n' \"${DO_NOT_TRACK-unset}\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let bare = HashMap::new();
    // An explicitly empty value is the account's own word, as `gc` takes it.
    let empty = HashMap::from([(OsString::from("DO_NOT_TRACK"), OsString::new())]);
    for (name, env, said) in [
        ("bd", &bare, "1"),
        ("bd", &empty, ""),
        ("other", &bare, "unset"),
    ] {
        let program = dir.path().join(name).into_os_string();
        let here = dir.path();
        let time = Duration::from_secs(10);
        let whole = run(&program, &[], here, env, &[]).unwrap().stdout;
        let bounded = run_bounded(&program, &[], here, env, &[], None, time)
            .unwrap()
            .stdout;
        assert_eq!(
            (whole.trim_end(), bounded.trim_end()),
            (said, said),
            "{name}"
        );
        let mut lines = Vec::new();
        run_lines(&program, &[], here, env, time, |line| {
            lines.push(line.to_owned());
            ControlFlow::Continue(())
        })
        .unwrap();
        assert_eq!(lines, [said], "{name}");
    }
}
