//! The restart commands `docs/delivery.md` gives, run as written, with
//! stand-ins for every program they name that acts.

use std::fs;
use std::path::Path;

#[path = "support/stand_in.rs"]
mod stand_in;

use stand_in::stand_in;

/// Step 2 of `docs/delivery.md`.
fn delivery_step_2() -> String {
    let delivery =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/delivery.md")).unwrap();
    delivery
        .split_once("\n2. ")
        .expect("docs/delivery.md has no step 2")
        .1
        .split("\n3. ")
        .next()
        .unwrap()
        .to_owned()
}

/// The command step 2 gives for a restart run from Babbie itself, from its
/// `systemd-run` to the end of its `sh -c` script.
fn restart_command_from_babbie() -> String {
    let step = delivery_step_2();
    let start = step
        .find("systemd-run --user")
        .expect("step 2 gives no user-unit command for Babbie");
    let command = &step[start..];
    let end = command
        .find("\n         '")
        .expect("Babbie's command does not end in its script");
    command[..end + "\n         '".len()].to_owned()
}

/// Babbie's restart command, run as written, with stand-ins for every program
/// it names that acts: `systemd-run`, `flock`, `bin/deploy`, `gc`,
/// `weforge-benchmark`, `logger`, `git`, `date` and `sleep`. `bin/deploy
/// --restart --prepare` exits `prepared`; the broadcast and the mark take the
/// time given, by a clock the stand-ins keep; the notice's archive `works` or
/// `fails`, or in `moved` works while the checkout's `HEAD` has moved since the
/// broadcast.
/// Returns the exit status and the log, one act to a line. Nothing is sent,
/// and nothing is deployed.
fn run_restart_from_babbie(
    prepared: i32,
    broadcast_takes: u64,
    mark_takes: u64,
    archive: &str,
) -> (Option<i32>, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let stubs = dir.path().join("stubs");
    let bin = dir.path().join("bin");
    fs::create_dir_all(&stubs).unwrap();
    fs::create_dir_all(&bin).unwrap();
    let advance = |by: &str| format!("echo $(($(cat \"$CLOCK\") + {by})) >\"$CLOCK\"");
    let log = |line: &str| format!("echo \"{line}\" >>\"$LOG\"");
    for (name, script) in [
        (
            "systemd-run",
            "user=0; path_set=0; city_set=0; tmux_set=0; workdir=\"\"; out=\"\"; err=\"\"\n\
             while [ $# -gt 0 ]; do\n\
               case \"$1\" in\n\
                 --user) user=1; shift ;;\n\
                 --collect) exit 91 ;;\n\
                 --unit=*) shift ;;\n\
                 --working-directory=*) workdir=${1#--working-directory=}; shift ;;\n\
                 --setenv=PATH=*) export PATH=\"${1#--setenv=PATH=}\"; path_set=1; shift ;;\n\
                 --setenv=GC_CITY=*) export GC_CITY=\"${1#--setenv=GC_CITY=}\"; city_set=1; shift ;;\n\
                 --setenv=TMUX_TMPDIR) tmux_set=1; shift ;;\n\
                 --setenv=*=*) export \"${1#--setenv=}\"; shift ;;\n\
                 --setenv=*) shift ;;\n\
                 --property=StandardOutput=append:*) out=${1#--property=StandardOutput=append:}; shift ;;\n\
                 --property=StandardError=inherit) err=inherit; shift ;;\n\
                 --property=*) shift ;;\n\
                 --*) exit 92 ;;\n\
                 *) break ;;\n\
               esac\n\
             done\n\
             [ \"$user\" = 1 ] && [ \"$path_set\" = 1 ] && [ \"$city_set\" = 1 ] && [ \"$tmux_set\" = 1 ] || exit 93\n\
             [ -n \"$workdir\" ] && [ -n \"$out\" ] && [ \"$err\" = inherit ] || exit 94\n\
             cd \"$workdir\"\n\
             exec \"$@\" >>\"$out\" 2>&1"
                .to_owned(),
        ),
        ("flock", format!("{}\nshift\nexec \"$@\"", log("lock $1"))),
        ("logger", log("note $3")),
        (
            "date",
            "[ \"$*\" = '-u +%s' ] && exec cat \"$CLOCK\"\nPATH=$REAL_PATH\nexec date \"$@\""
                .to_owned(),
        ),
        ("sleep", advance("$1")),
        ("git", "cat \"$HEAD_FILE\"".to_owned()),
        (
            "weforge-benchmark",
            format!(
                "{}\n{}",
                log("mark $(cat \"$CLOCK\") $*"),
                advance("MARK_TAKES")
            ),
        ),
        (
            "gc",
            format!(
                "case \"$*\" in\n\
                 *'mail send --all'*) {}\n {}\n [ \"$ARCHIVE\" != moved ] || echo other >\"$HEAD_FILE\" ;;\n\
                 *'mail send mayor'*'--notify'*'--from controller'*) {} ;;\n\
                 *'mail archive'*)\n all=$*\n \
                 while [ $# -gt 0 ] && [ \"$1\" != --subject-prefix ]; do shift; done\n \
                 case \"$2\" in 'restart at '??:??:??' UTC:') ;; *) exit 2 ;; esac\n \
                 {}\n [ \"$ARCHIVE\" != fails ] ;;\n\
                 *) exit 2 ;;\nesac",
                log("broadcast $(cat \"$CLOCK\") $*"),
                advance("BROADCAST_TAKES"),
                log("failed-mail $(cat \"$CLOCK\") $*"),
                log("archive $(cat \"$CLOCK\") $all"),
            ),
        ),
    ] {
        stand_in(&stubs.join(name), &script);
    }
    stand_in(
        &bin.join("deploy"),
        &format!(
            "case \"$*\" in\n\
             *--prepare*) kind=prepare status=$PREPARED ;;\n\
             *--restart*) kind=activate status=0 ;;\n\
             *) kind=plain status=0 ;;\nesac\n{}\nexit $status",
            log("$kind $(cat \"$CLOCK\") $*")
        ),
    );
    let clock = dir.path().join("clock");
    let acts = dir.path().join("acts");
    let head = dir.path().join("head");
    fs::write(&head, "prepared\n").unwrap();
    fs::write(&clock, "1795953630").unwrap();
    fs::write(&acts, "").unwrap();
    let command = restart_command_from_babbie()
        .replace("<city>", "/city")
        .replace("<minutes>", "30")
        .replace("/var/mnt/scratch/restart-deploy/<UTC>.log", "out.log")
        .replace("<UTC>", "2026-11-30T12:00:30Z");
    let real = std::env::var("PATH").unwrap_or_default();
    let status = std::process::Command::new("sh")
        .arg("-c")
        .arg(&command)
        .current_dir(dir.path())
        .env("PATH", format!("{}:{real}", stubs.display()))
        .env("REAL_PATH", &real)
        .env("CLOCK", &clock)
        .env("LOG", &acts)
        .env("HEAD_FILE", &head)
        .env("PREPARED", prepared.to_string())
        .env("BROADCAST_TAKES", broadcast_takes.to_string())
        .env("MARK_TAKES", mark_takes.to_string())
        .env("ARCHIVE", archive)
        .status()
        .expect("sh runs");
    let acts = fs::read_to_string(&acts)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    (status.code(), acts)
}

/// The acts of a log, by their first word, a journal note's by its first two.
fn kinds(log: &[String]) -> Vec<String> {
    log.iter()
        .map(|line| {
            let mut words = line.split(' ');
            let first = words.next().unwrap();
            match first {
                "note" => format!("note {}", words.next().unwrap().trim_end_matches(':')),
                _ => first.to_owned(),
            }
        })
        .collect()
}

fn act<'a>(log: &'a [String], kind: &str) -> &'a str {
    log.iter()
        .find(|line| line.starts_with(&format!("{kind} ")))
        .unwrap_or_else(|| panic!("no {kind}: {log:?}"))
}

#[test]
fn the_restart_from_babbie_prepares_announces_marks_and_then_activates() {
    for archive in ["works", "fails"] {
        let (status, log) = run_restart_from_babbie(0, 60, 60, archive);
        assert_eq!(status, Some(0), "{log:?}");
        assert_eq!(
            kinds(&log),
            [
                "lock",
                "prepare",
                "note prepared",
                "broadcast",
                "note broadcast",
                "mark",
                "note mark",
                "archive",
            ]
            .into_iter()
            .chain((archive == "fails").then_some("note the"))
            .chain(["note activation", "activate"])
            .collect::<Vec<_>>(),
            "{log:?}"
        );
        assert_eq!(act(&log, "lock"), "lock /var/mnt/scratch/heavy-run.lock");
        assert!(act(&log, "prepare").ends_with(" --restart --prepare --skip-checks .#metal-1"));
        assert!(act(&log, "activate").ends_with(" --restart --skip-checks .#metal-1"));
        for kind in ["broadcast", "mark"] {
            assert!(act(&log, kind).contains("--city /city "), "{log:?}");
        }
        // The notice goes out at 1795953630, 12:00:30 UTC, and names the time
        // five minutes on, at which its unread copies are archived and the
        // prepared candidate is activated.
        assert!(act(&log, "broadcast").contains("restart at 12:05:30 UTC: Babbie"));
        assert!(act(&log, "archive").starts_with("archive 1795953930 "));
        assert!(act(&log, "archive").contains(" --city /city mail archive "));
        assert!(act(&log, "archive").contains(" --subject-prefix restart at 12:05:30 UTC: "));
        assert!(act(&log, "note prepared:").contains("12:05:30"));
        assert!(act(&log, "activate").starts_with("activate 1795953930 "));
    }
}

#[test]
fn the_restart_from_babbie_deploys_plainly_where_babbie_keeps_running() {
    let (status, log) = run_restart_from_babbie(4, 0, 0, "works");
    assert_eq!(status, Some(0), "{log:?}");
    assert_eq!(
        kinds(&log),
        ["lock", "prepare", "note plain", "plain"],
        "{log:?}"
    );
    assert!(act(&log, "plain").ends_with(" --skip-checks .#metal-1"));
    assert!(!act(&log, "plain").contains("--restart"));
}

#[test]
fn the_restart_from_babbie_gives_no_notice_when_the_preparation_is_refused() {
    for refused in [3, 1] {
        let (status, log) = run_restart_from_babbie(refused, 0, 0, "works");
        assert_eq!(status, Some(refused), "{log:?}");
        assert_eq!(
            kinds(&log),
            ["lock", "prepare", "note refused", "failed-mail"],
            "{log:?}"
        );
    }
}

/// A broadcast or a mark that returns after the announced time deploys
/// nothing: the hands were told a time that has passed.
#[test]
fn the_restart_from_babbie_deploys_nothing_after_a_late_notice_or_mark() {
    for (broadcast_takes, mark_takes, marked) in [(400, 0, false), (60, 600, true)] {
        let (status, log) = run_restart_from_babbie(0, broadcast_takes, mark_takes, "works");
        assert_eq!(status, Some(1), "{log:?}");
        let kinds = kinds(&log);
        assert_eq!(kinds.contains(&"mark".to_owned()), marked, "{log:?}");
        assert_eq!(
            &kinds[kinds.len() - 2..],
            ["note late", "failed-mail"],
            "{log:?}"
        );
        assert_eq!(deploys(&log), ["prepare"], "{log:?}");
    }
}

/// The acts of `bin/deploy` in a log.
fn deploys(log: &[String]) -> Vec<String> {
    let mut acts = kinds(log);
    acts.retain(|act| ["prepare", "activate", "plain"].contains(&act.as_str()));
    acts
}

/// A checkout that moved since the preparation deploys nothing: the second
/// `bin/deploy` would clear and build another commit than the one prepared,
/// which no one has checked.
#[test]
fn the_restart_from_babbie_deploys_nothing_from_a_checkout_that_moved() {
    let (status, log) = run_restart_from_babbie(0, 0, 0, "moved");
    assert_eq!(status, Some(1), "{log:?}");
    let kinds = kinds(&log);
    assert_eq!(
        &kinds[kinds.len() - 2..],
        ["note moved", "failed-mail"],
        "{log:?}"
    );
    assert_eq!(deploys(&log), ["prepare"], "{log:?}");
}

/// The documented restart command, run with a clock the test sets and `ssh`
/// and `sleep` stubs that take the time the test gives them. The `ssh` stub
/// runs the broadcast's remote script in a subshell, with a `gc` that logs. It returns the
/// command's exit status and the log its stubs wrote, whose lines are
/// `broadcast <clock> ...`, `mark <clock>`, `archive <clock> ...`,
/// `sleep <seconds>` and
/// `deploy <clock>`. Nothing is sent, and nothing is deployed.
fn run_restart_command(start: u64, broadcast_takes: u64, mark_takes: u64) -> (bool, String) {
    run_restart(start, broadcast_takes, mark_takes, "works")
}

/// [`run_restart_command`], where the archive of the notice's unread copies
/// `works`, `fails`, finds Babbie `unreachable`, is `dateless`, Babbie giving
/// it no time, or is `hung`, its ssh never returning of itself. The `gc` stub
/// takes the archive only where the whole subject prefix is one argument. The
/// `timeout` stub ends a hung ssh at the bound given it and lets the clock
/// stand that much later; a hung ssh under no bound ends the script.
fn run_restart(start: u64, broadcast_takes: u64, mark_takes: u64, archive: &str) -> (bool, String) {
    let delivery =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/delivery.md")).unwrap();
    let body = delivery
        .split_once("nohup sh -c '\n")
        .expect("docs/delivery.md gives no detached command")
        .1
        .split_once("\n       ' >deploy.log")
        .expect("the detached command does not end in its log")
        .0
        .replace("<city>", "weforge")
        .replace("<minutes>", "30")
        .replace("bin/deploy --skip-checks .#metal-1", "record");
    assert!(body.contains("record"), "the command gives no deploy");
    let stubs = r#"
gc() {
  case "$*" in
    *"mail archive"*)
      while [ $# -gt 0 ] && [ "$1" != --subject-prefix ]; do shift; done
      case "$2" in "restart at "??:??:??" UTC:") ;; *) return 2 ;; esac
      [ "$3" = --limit ] || return 2
      echo "archive $(cat "$CLOCK") $2" >>"$LOG"; [ "$ARCHIVE" = works ]; return ;;
    *) echo "broadcast $(cat "$CLOCK") $*" >>"$LOG" ;;
  esac
}
timeout() {
  limit=$2; shift 2
  if [ "$1 $ARCHIVE" = "ssh hung" ]; then
    case "$*" in *"mail archive"*) echo $(($(cat "$CLOCK") + limit)) >"$CLOCK"; return 124 ;; esac
  fi
  "$@"
}
ssh() {
  c=$(cat "$CLOCK")
  case "$*" in
    *"mail send"*) ( shift; eval "$1" ); took=$BROADCAST_TAKES ;;
    *"mail archive"*)
      for script; do :; done
      [ "$ARCHIVE" != unreachable ] || return 255
      [ "$ARCHIVE" != hung ] || exit 99
      ( date() { [ "$ARCHIVE" != dateless ] && command date "$@"; }; eval "$script" )
      return ;;
    *) echo "mark $c" >>"$LOG"; took=$MARK_TAKES ;;
  esac
  echo $((c + took)) >"$CLOCK"
}
sleep() { echo "sleep $1" >>"$LOG"; echo $(($(cat "$CLOCK") + $1)) >"$CLOCK"; }
date() { if [ "$*" = "-u +%s" ]; then cat "$CLOCK"; else command date "$@"; fi; }
record() { echo "deploy $(cat "$CLOCK")" >>"$LOG"; }
"#;
    let dir = tempfile::tempdir().unwrap();
    let clock = dir.path().join("clock");
    let log = dir.path().join("log");
    fs::write(&clock, start.to_string()).unwrap();
    fs::write(&log, "").unwrap();
    let status = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!("{stubs}{body}"))
        .env("CLOCK", &clock)
        .env("LOG", &log)
        .env("BROADCAST_TAKES", broadcast_takes.to_string())
        .env("MARK_TAKES", mark_takes.to_string())
        .env("ARCHIVE", archive)
        .stderr(std::process::Stdio::null())
        .status()
        .expect("sh runs");
    (status.success(), fs::read_to_string(&log).unwrap())
}

/// The clock of the log line that begins with `kind`.
fn logged_clock(log: &str, kind: &str) -> Option<u64> {
    log.lines()
        .find(|line| line.starts_with(kind))
        .map(|line| line.split(' ').nth(1).unwrap().parse().unwrap())
}

/// The restart command gives Decision 25's interval: the broadcast names the
/// time five minutes after it is sent, however the seconds fall and however
/// long the two ssh calls take within those minutes, and the deploy starts at
/// that time, five minutes after the broadcast.
#[test]
fn the_restart_command_deploys_five_minutes_after_the_broadcast() {
    // 2026-11-29 12:00:00 UTC is 1_795_953_600; the day starts at 1_795_910_400.
    let midday = 1_795_953_600_u64;
    let day = midday - midday % 86_400;
    for seconds in [0, 1, 30, 59] {
        for (broadcast_takes, mark_takes) in [(0, 0), (5, 5), (60, 60), (60, 120)] {
            let start = midday + seconds;
            let (ok, log) = run_restart_command(start, broadcast_takes, mark_takes);
            let case = format!(
                "seconds {seconds}, broadcast takes {broadcast_takes}, mark takes {mark_takes}"
            );
            assert!(ok, "the command fails ({case}): {log}");
            let sent = logged_clock(&log, "broadcast").unwrap();
            let named = log
                .split("restart at ")
                .nth(1)
                .unwrap_or_else(|| panic!("no time named ({case}): {log}"));
            let named = day
                + named[..2].parse::<u64>().unwrap() * 3600
                + named[3..5].parse::<u64>().unwrap() * 60
                + named[6..8].parse::<u64>().unwrap();
            assert_eq!(
                named,
                sent + 300,
                "the broadcast does not name the time five minutes on ({case}): {log}"
            );
            let marked = logged_clock(&log, "mark").unwrap();
            let deployed =
                logged_clock(&log, "deploy").unwrap_or_else(|| panic!("no deploy ({case}): {log}"));
            assert!(
                marked >= sent,
                "the mark comes before the broadcast ({case})"
            );
            assert_eq!(
                deployed,
                sent + 300,
                "the deploy does not start five minutes after the broadcast ({case}): {log}"
            );
        }
    }
}

/// At the time the broadcast named, and before the deploy, the command
/// archives the notice's unread copies by the subject the broadcast gave, and
/// an archive that fails does not hold the deploy.
#[test]
fn the_restart_command_archives_its_notice_at_the_time_it_named() {
    // Whatever keeps the archive from being made, the deploy goes on at its
    // time, and nothing is archived by a subject with no time in it.
    for archive in ["unreachable", "dateless"] {
        let (ok, log) = run_restart(1_795_953_630, 5, 5, archive);
        assert!(ok, "{archive}: {log}");
        assert_eq!(logged_clock(&log, "archive"), None, "{archive}: {log}");
        assert_eq!(logged_clock(&log, "deploy"), Some(1_795_953_930));
    }
    // An ssh that never returns is outlasted: the deploy follows at the bound.
    let (ok, log) = run_restart(1_795_953_630, 5, 5, "hung");
    assert!(ok, "{log}");
    assert_eq!(
        logged_clock(&log, "deploy"),
        Some(1_795_953_930 + 90),
        "{log}"
    );
    for archive in ["works", "fails"] {
        let (ok, log) = run_restart(1_795_953_630, 5, 5, archive);
        assert!(ok, "{log}");
        let subject = |kind: &str| {
            let line = log.lines().find(|line| line.starts_with(kind)).unwrap();
            let named = &line[line.find("restart at ").unwrap()..];
            named[..named.find("UTC:").unwrap() + 4].to_owned()
        };
        assert_eq!(subject("archive"), subject("broadcast"), "{log}");
        assert_eq!(logged_clock(&log, "archive"), logged_clock(&log, "deploy"));
        let at = |kind: &str| log.lines().position(|line| line.starts_with(kind)).unwrap();
        assert!(
            at("mark") < at("archive") && at("archive") < at("deploy"),
            "{log}"
        );
    }
}

/// A planned-restart mark that returns after the announced time deploys
/// nothing: the hands were told a time that has passed, and the deploy does not
/// start at a later time no one was told.
#[test]
fn the_restart_command_deploys_nothing_after_a_slow_mark() {
    for seconds in [0, 1, 30, 59] {
        let start = 1_795_953_600 + seconds;
        // The announced time is 300 seconds after the broadcast, so a mark of
        // 600 seconds always returns after it.
        let (ok, log) = run_restart_command(start, 60, 600);
        assert!(
            !ok,
            "a mark past the announced time does not stop the command: {log}"
        );
        assert!(
            logged_clock(&log, "broadcast").is_some() && logged_clock(&log, "mark").is_some(),
            "the case does not reach the mark: {log}"
        );
        assert!(
            logged_clock(&log, "deploy").is_none(),
            "a mark past the announced time is followed by the deploy: {log}"
        );
    }
}

/// A broadcast that came back after the announced time opens no mark and
/// deploys nothing.
#[test]
fn the_restart_command_deploys_nothing_after_a_late_broadcast() {
    for seconds in [0, 30, 59] {
        let (ok, log) = run_restart_command(1_795_953_600 + seconds, 400, 0);
        assert!(!ok, "a late broadcast does not stop the command: {log}");
        assert!(
            logged_clock(&log, "deploy").is_none() && logged_clock(&log, "mark").is_none(),
            "a late broadcast is followed by the mark or the deploy: {log}"
        );
    }
}
