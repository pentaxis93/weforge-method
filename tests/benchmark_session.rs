//! `weforge-benchmark session create` makes the benchmark's session bead once,
//! in the city's store, in a state of its own that Gas City's reconciler skips
//! (Decision 17), and keeps its ID in the pack's state directory.
//!
//! `bd` here is a stand-in script, not the answers double: the metadata holds
//! the creation time, so the call's argv cannot be keyed ahead. The script logs
//! each call as one block of lines (its working directory, then each argument),
//! and answers `bd create --json` with a bead's ID.
//!
//! `gc` is a stand-in script too. It prints the city's resolved configuration
//! for `config show`, as `gc` does with the packs' agents merged in. For `hook
//! run` it logs the environment the hook runs under and writes, into the fake
//! `/proc` the benchmark reads (`WEFORGE_BENCHMARK_PROC`), the hook's own
//! process and a `gc` child of it with the `bd` children the hook "starts"
//! under that child, then stays alive for a few polls. Any other command
//! answers with a config-load line.

mod support;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use support::Harness;

/// The bead the stand-in `bd create` answers with.
const BEAD: &str = "sess-1";

/// What the stand-in `bd` does: log the call, answer a create with a bead.
const BD: &str = r#"
{
    echo "cwd $(pwd -P)"
    echo "beads_dir ${BEADS_DIR-}"
    for arg in "$@"; do echo "arg $arg"; done
    echo "end"
} >> "$BD_LOG"
case "$1" in
    create) echo '{"id":"sess-1"}' ;;
    show) cat "$BD_SHOWN" ;;
    *) echo "unexpected bd call: $*" >&2; exit 99 ;;
esac
"#;

/// What the stand-in `gc` does. The hook's tree is written for the process
/// the benchmark started: `$$` is that process, since a stand-in runs in the
/// shell the program was started as.
const GC: &str = r#"
# Write the call and its identity in one append so parallel hook runs cannot interleave.
printf 'call %s\tenv GC_SESSION_ID=%s GC_ALIAS=%s GC_SESSION_NAME=%s\n' \
    "$*" "${GC_SESSION_ID-}" "${GC_ALIAS-}" "${GC_SESSION_NAME-}" >> "$GC_LOG"
cmdline() { printf '%s\0' "$@"; }
process() { # pid ppid start, then the command line
    pid=$1; ppid=$2; start=$3; shift 3
    mkdir -p "$WEFORGE_BENCHMARK_PROC/$pid"
    cmdline "$@" > "$WEFORGE_BENCHMARK_PROC/$pid/cmdline"
    printf '%s (%s) S %s 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 %s 0 0
'         "$pid" "$1" "$ppid" "$start" > "$WEFORGE_BENCHMARK_PROC/$pid/stat"
}
case "$*" in
    *"config show"*) cat "$GC_CONFIG" ;;
    *"hook run"*)
        case "$*" in
            *"mail check"*) bds=${HOOK_MAIL_BDS-3} ;;
            *) bds=${HOOK_NUDGE_BDS-2} ;;
        esac
        [ -n "${HOOK_NO_IDENTITY-}" ] && echo "no mail identity resolved" >&2
        process $$ 1 100 gc hook run --timeout 15s --timeout-exit-code 0 -- "$@"
        process $(($$ * 10)) $$ 150 gc "$@"
        i=1
        while [ "$i" -le "$bds" ]; do
            process $(($$ * 10 + i)) $(($$ * 10)) 200 bd list --json
            i=$((i + 1))
        done
        sleep 0.5
        ;;
    *) echo "gc: config loads: 1" >&2 ;;
esac
"#;

struct Fixture {
    h: Harness,
    city: PathBuf,
    log: PathBuf,
    /// The configuration the stand-in `gc config show` prints.
    config: PathBuf,
    /// The log of the stand-in `gc`, and the fake `/proc`.
    gc_log: PathBuf,
    proc: PathBuf,
}

/// One logged call of the stand-in `bd`.
struct Call {
    cwd: PathBuf,
    /// The `BEADS_DIR` the call ran with.
    beads_dir: String,
    args: Vec<String>,
}

impl Fixture {
    fn new() -> Fixture {
        let h = Harness::new();
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        // A city whose config names no agent `benchmark`.
        fs::write(city.join("city.toml"), "[workspace]\nname = \"city\"\n").unwrap();
        let city = city.canonicalize().unwrap();
        support::stand_in(&h.bin.join("bd"), BD);
        support::stand_in(&h.bin.join("gc"), GC);
        let log = h.root.path().join("bd.log");
        let config = h.root.path().join("config-show.toml");
        // The resolved configuration of a city whose agents come from packs:
        // none of them is called `benchmark`.
        fs::write(
            &config,
            "[workspace]\nname = \"city\"\n\n[[agent]]\nname = \"worker\"\n\n\
             [[named_session]]\ntemplate = \"mayor\"\n\n\
             [[named_session]]\nname = \"liaison\"\ntemplate = \"liaison-agent\"\n",
        )
        .unwrap();
        let gc_log = h.root.path().join("gc.log");
        let proc = h.root.path().join("proc");
        fs::create_dir(&proc).unwrap();
        Fixture {
            h,
            city,
            log,
            config,
            gc_log,
            proc,
        }
    }

    /// The configuration `gc config show` prints.
    fn configure(&self, text: &str) {
        fs::write(&self.config, text).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        let mut env: HashMap<String, String> = self.h.env();
        env.insert("BD_LOG".into(), self.log.display().to_string());
        env.insert("BD_SHOWN".into(), self.shown().display().to_string());
        env.insert("GC_LOG".into(), self.gc_log.display().to_string());
        env.insert("GC_CONFIG".into(), self.config.display().to_string());
        env.insert(
            "WEFORGE_BENCHMARK_PROC".into(),
            self.proc.display().to_string(),
        );
        // Every session of the city carries a `BEADS_DIR`, and `bd` takes it over
        // its working directory: the caller's names a store that is not the city's.
        env.insert("BEADS_DIR".into(), "/somewhere/else/.beads".into());
        Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
            .args(args)
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }

    fn create(&self) -> Output {
        self.run(&[
            "session",
            "create",
            "--city",
            &self.city.display().to_string(),
        ])
    }

    /// The file holding what `bd show` answers.
    fn shown(&self) -> PathBuf {
        self.h.root.path().join("shown.json")
    }

    /// `bd show` answers with a bead of this status and state.
    fn show(&self, status: &str, state: &str) {
        let bead =
            serde_json::json!([{"id": BEAD, "status": status, "metadata": {"state": state}}]);
        fs::write(self.shown(), bead.to_string()).unwrap();
    }

    /// The calls `bd` has had, in order.
    fn calls(&self) -> Vec<Call> {
        let text = fs::read_to_string(&self.log).unwrap_or_default();
        let mut calls = Vec::new();
        let mut current: Option<Call> = None;
        for line in text.lines() {
            if let Some(cwd) = line.strip_prefix("cwd ") {
                current = Some(Call {
                    cwd: PathBuf::from(cwd),
                    beads_dir: String::new(),
                    args: Vec::new(),
                });
            } else if let Some(dir) = line.strip_prefix("beads_dir ") {
                current.as_mut().expect("a dir after a cwd").beads_dir = dir.into();
            } else if let Some(arg) = line.strip_prefix("arg ") {
                current
                    .as_mut()
                    .expect("an arg after a cwd")
                    .args
                    .push(arg.into());
            } else if line == "end" {
                calls.extend(current.take());
            }
        }
        calls
    }

    /// The pack's state directory in the city, where the bead's ID is kept.
    fn kept(&self) -> PathBuf {
        self.city
            .join(".gc/runtime/packs/weforge-method/benchmark/session")
    }
}

/// The argument after `flag`, if the call has it.
fn after<'a>(call: &'a Call, flag: &str) -> Option<&'a str> {
    let at = call.args.iter().position(|arg| arg == flag)?;
    call.args.get(at + 1).map(String::as_str)
}

#[test]
fn the_bead_is_made_in_a_state_of_its_own() {
    let f = Fixture::new();

    let output = f.create();

    assert!(output.status.success(), "{output:?}");
    let calls = f.calls();
    assert_eq!(calls.len(), 1, "one bd call, the create: {:?}", {
        calls.iter().map(|call| &call.args).collect::<Vec<_>>()
    });
    let call = &calls[0];
    // In the city's own store, whatever store the caller's `BEADS_DIR` names.
    assert_eq!(call.cwd, f.city);
    assert_eq!(call.beads_dir, f.city.join(".beads").display().to_string());
    assert_eq!(call.args[0], "create", "{:?}", call.args);
    // A session bead of the kind Gas City lists, at the priority that keeps it
    // out of ordinary work, and no template: no agent starts from it.
    assert_eq!(after(call, "-t"), Some("session"), "{:?}", call.args);
    assert_eq!(
        after(call, "--labels"),
        Some("gc:session"),
        "{:?}",
        call.args
    );
    assert_eq!(after(call, "--priority"), Some("1"), "{:?}", call.args);
    assert!(
        !call.args.iter().any(|arg| arg.contains("template")),
        "no template: {:?}",
        call.args
    );
    // The alias, and a state the reconciler does not know, with the three
    // stamps that make it write nothing.
    let metadata: Value = serde_json::from_str(
        after(call, "--metadata").unwrap_or_else(|| panic!("no --metadata: {:?}", call.args)),
    )
    .expect("the metadata is JSON");
    let text = |key: &str| {
        metadata[key]
            .as_str()
            .unwrap_or_else(|| panic!("{key}: {metadata}"))
    };
    assert_eq!(text("alias"), "benchmark");
    assert_eq!(text("session_name"), "benchmark");
    assert_eq!(text("state"), "benchmark-fixture");
    assert_eq!(text("unknown_state_value"), "benchmark-fixture");
    let created = text("unknown_state_first_seen");
    assert_eq!(text("unknown_state_escalated_at"), created);
    assert!(
        created.len() >= 20 && created.contains('T') && created.ends_with('Z'),
        "an RFC 3339 time in UTC: {created}"
    );
    // The bead's ID is kept where the next call finds it.
    assert_eq!(
        fs::read_to_string(f.kept())
            .map(|id| id.trim().to_string())
            .ok()
            .as_deref(),
        Some(BEAD)
    );
    assert!(Path::new(&f.kept()).is_file());
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn the_session_is_made_once() {
    let f = Fixture::new();
    f.show("open", "benchmark-fixture");

    assert!(f.create().status.success());
    let second = f.create();

    assert!(second.status.success(), "{second:?}");
    // The second call made nothing: its only bd call reads the bead.
    let calls = f.calls();
    let verbs: Vec<&str> = calls.iter().map(|call| call.args[0].as_str()).collect();
    assert_eq!(verbs, ["create", "show"], "{verbs:?}");
    assert_eq!(calls[1].args, ["show", BEAD, "--json"]);
}

#[test]
fn its_alias_matches_no_configured_agent() {
    // The city's own file names none: the agent, or the named session, comes in
    // with the resolved configuration, as a pack's does.
    for (what, config) in [
        (
            "an agent",
            "[[agent]]\nname = \"worker\"\n\n[[agent]]\nname = \"benchmark\"\n",
        ),
        (
            "a named session",
            "[[named_session]]\nname = \"benchmark\"\ntemplate = \"worker\"\n",
        ),
        (
            "a named session called by its template",
            "[[named_session]]\ntemplate = \"benchmark\"\n",
        ),
    ] {
        let f = Fixture::new();
        f.configure(config);

        let output = f.create();

        assert_eq!(output.status.code(), Some(2), "{what}: {output:?}");
        assert!(
            stderr(&output).contains("agent or a named session `benchmark`"),
            "{what}: {output:?}"
        );
        assert!(f.calls().is_empty(), "{what}: refused before any bd call");
        assert!(!f.kept().exists(), "{what}");
        let asked = fs::read_to_string(&f.gc_log).unwrap();
        assert!(asked.contains("config show"), "{what}: {asked}");
    }
}

#[test]
fn a_config_that_cannot_be_read_stops_before_the_bead_is_made() {
    let f = Fixture::new();
    f.configure("this is = not [toml");

    let output = f.create();

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(f.calls().is_empty(), "no bd call");
    assert!(!f.kept().exists());
}

#[test]
fn the_env_names_the_bead_and_the_alias() {
    let f = Fixture::new();
    assert!(f.create().status.success());

    let output = f.run(&["session", "env", "--city", &f.city.display().to_string()]);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "GC_SESSION_ID=sess-1\nGC_ALIAS=benchmark\nGC_SESSION_NAME=benchmark\n"
    );
    assert_eq!(f.calls().len(), 1, "the env makes no bd call of its own");
}

#[test]
fn the_env_before_the_session_is_made_is_refused() {
    let f = Fixture::new();

    let output = f.run(&["session", "env", "--city", &f.city.display().to_string()]);

    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(f.calls().is_empty());
}

#[test]
fn a_gone_bead_is_refused_and_not_remade() {
    for (status, state) in [("closed", "benchmark-fixture"), ("open", "active")] {
        let f = Fixture::new();
        f.show("open", "benchmark-fixture");
        assert!(f.create().status.success());
        f.show(status, state);

        let output = f.create();

        assert_eq!(
            output.status.code(),
            Some(2),
            "{status}/{state}: {output:?}"
        );
        assert!(stderr(&output).contains("not made again"), "{output:?}");
        let verbs: Vec<String> = f.calls().iter().map(|call| call.args[0].clone()).collect();
        assert_eq!(
            verbs,
            ["create", "show"],
            "{status}/{state}: no second create"
        );
    }
}

/// The counts of a run of `counts --hook`, by name.
fn counted(output: &Output) -> HashMap<String, String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(what, n)| (what.to_string(), n.to_string()))
        .collect()
}

impl Fixture {
    /// `counts --hook` in the city.
    fn hook_counts(&self, extra_env: &[(&str, &str)]) -> Output {
        let mut env: HashMap<String, String> = self.h.env();
        env.insert("BD_LOG".into(), self.log.display().to_string());
        env.insert("BD_SHOWN".into(), self.shown().display().to_string());
        env.insert("GC_LOG".into(), self.gc_log.display().to_string());
        env.insert("GC_CONFIG".into(), self.config.display().to_string());
        env.insert(
            "WEFORGE_BENCHMARK_PROC".into(),
            self.proc.display().to_string(),
        );
        for (name, value) in extra_env {
            env.insert((*name).into(), (*value).into());
        }
        Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
            .args([
                "counts",
                "--city",
                &self.city.display().to_string(),
                "--bead",
                "any-bead",
                "--hook",
            ])
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }
}

#[test]
fn the_hook_count_runs_under_the_benchmarks_session() {
    let f = Fixture::new();
    assert!(f.create().status.success());
    f.show("open", "benchmark-fixture");

    let output = f.hook_counts(&[]);

    assert!(output.status.success(), "{output:?}");
    // Each hook's `bd` are those of its own tree, found by ancestry: three under
    // the mail check's `gc`, two under the nudge drain's, none counted twice.
    let counts = counted(&output);
    assert_eq!(counts["hook-mail-check-bd"], "3", "{output:?}");
    assert_eq!(counts["hook-nudge-drain-bd"], "2", "{output:?}");
    // The hooks ran as the provider runs them, under the session's identity and
    // never another: both, and only they, carry it.
    let asked = fs::read_to_string(&f.gc_log).unwrap();
    let entries: Vec<(&str, &str)> = asked
        .lines()
        .map(|line| {
            line.split_once('\t')
                .unwrap_or_else(|| panic!("expected call and env on one line: {line:?}\n{asked}"))
        })
        .collect();
    let hooks: Vec<&str> = entries
        .iter()
        .map(|(call, _)| *call)
        .filter(|call| call.starts_with("call ") && call.contains("hook run"))
        .collect();
    assert_eq!(hooks.len(), 2, "{asked}");
    for form in ["mail check --inject", "nudge drain --inject"] {
        assert!(
            hooks.iter().any(|call| call.ends_with(&format!(
                "hook run --timeout 15s --timeout-exit-code 0 -- {form}"
            ))),
            "{form}: {hooks:?}"
        );
    }
    let identity = "env GC_SESSION_ID=sess-1 GC_ALIAS=benchmark GC_SESSION_NAME=benchmark";
    for (call, env) in entries {
        if call.contains("hook run") {
            assert_eq!(env, identity, "{asked}");
        } else {
            assert_eq!(
                env, "env GC_SESSION_ID= GC_ALIAS= GC_SESSION_NAME=",
                "{asked}"
            );
        }
    }
    // The only `bd` call is the check that the session is still its own.
    let verbs: Vec<String> = f.calls().iter().map(|call| call.args[0].clone()).collect();
    assert_eq!(verbs, ["create", "show"], "{verbs:?}");
}

#[test]
fn the_hook_count_needs_the_session_made_and_its_own() {
    // Not made: refused before any call.
    let f = Fixture::new();
    let output = f.hook_counts(&[]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(!f.gc_log.exists(), "no gc call was made");

    // Made, and gone since: refused, and no hook is run.
    let f = Fixture::new();
    assert!(f.create().status.success());
    f.show("closed", "benchmark-fixture");
    let output = f.hook_counts(&[]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let asked = fs::read_to_string(&f.gc_log).unwrap();
    assert!(!asked.contains("hook run"), "{asked}");
    assert!(
        !asked.contains("mail check"),
        "no command ran for a session that is gone: {asked}"
    );
}

#[test]
fn a_hook_that_ran_under_no_identity_is_no_count() {
    let f = Fixture::new();
    assert!(f.create().status.success());
    f.show("open", "benchmark-fixture");

    let output = f.hook_counts(&[("HOOK_NO_IDENTITY", "1")]);

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(stderr(&output).contains("no identity"), "{output:?}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("hook-"));
}

#[test]
fn the_check_reads_the_bead_from_the_citys_own_store() {
    let f = Fixture::new();
    assert!(f.create().status.success());
    f.show("open", "benchmark-fixture");
    // The second create finds the bead kept, and checks it.
    assert!(f.create().status.success());

    let calls = f.calls();
    let shows: Vec<&Call> = calls.iter().filter(|call| call.args[0] == "show").collect();
    assert_eq!(
        shows.len(),
        1,
        "{:?}",
        calls.iter().map(|c| &c.args).collect::<Vec<_>>()
    );
    assert_eq!(
        shows[0].beads_dir,
        f.city.join(".beads").display().to_string()
    );
}
