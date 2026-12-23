//! `libexec/weforge-factory-stop`, the program that stops everything of a
//! city's account: its template, run against a stand-in unit, stand-ins for
//! `gc` and `tmux`, and a directory of processes the test writes. Nothing here
//! signals a process. The built program is held by
//! `checks.x86_64-linux.factory`.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Pids no real process has, so that the program's own is never one of them.
const PARENT: u32 = 9_000_001;
const GRANDPARENT: u32 = 9_000_002;

const KILL: &str = "systemctl --user kill --signal=SIGINT --kill-whom=main weforge-factory.service";
const STOP: &str = "systemctl --user stop weforge-factory.service";
const START: &str = "systemctl --user start --no-block weforge-factory.service";

/// The unit as `systemctl show` gives it: state, substate, main process and
/// the last sign to the watchdog.
const RUNNING: &str = "active running 100 5";
const DOWN: &str = "inactive dead 0 0";

fn script(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn found(program: &str) -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|directory| directory.join(program))
        .find(|path| path.is_file())
        .unwrap_or_else(|| panic!("no {program} on the test's PATH"))
}

/// An account: its home, the processes the program reads, and stand-ins whose
/// state is files of `state`.
struct Account {
    _temp: TempDir,
    root: PathBuf,
    program: PathBuf,
}

impl Account {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        for directory in ["home/.gc", "proc", "state", "srv"] {
            fs::create_dir_all(root.join(directory)).unwrap();
        }
        let state = root.join("state").display().to_string();
        let path = std::env::var("PATH").unwrap();
        let head = format!("#!/bin/sh\nPATH='{path}'\nS='{state}'\n");

        // The unit is one line of `unit`; each `show` moves it on to the next
        // line of `next`. An interrupt queues `on-kill`, and ends what `ends`
        // names, as the supervisor's own stop does. A start queues `on-start`.
        script(
            &root.join("tools/systemctl"),
            &format!(
                r#"{head}printf 'systemctl %s\n' "$*" >> "$S/calls"
queue() {{
    head -n 1 "$1" > "$S/unit"
    tail -n +2 "$1" > "$S/next"
}}
case $2 in
show)
    read -r active sub main beat < "$S/unit"
    printf 'ActiveState=%s\nSubState=%s\nMainPID=%s\nWatchdogTimestampMonotonic=%s\n' \
        "$active" "$sub" "$main" "$beat"
    if [ -s "$S/next" ]; then
        cp "$S/next" "$S/queued"
        queue "$S/queued"
    fi
    ;;
kill)
    cp "$S/unit" "$S/killed-at"
    queue "$S/on-kill"
    while read -r path; do rm -rf "$path"; done < "$S/ends"
    ;;
stop)
    echo '{DOWN}' > "$S/unit"
    : > "$S/next"
    ;;
start) queue "$S/on-start" ;;
*) exit 64 ;;
esac
"#
            ),
        );
        script(
            &root.join("tools/gc"),
            &format!(
                "{head}printf 'gc %s\\n' \"$*\" >> \"$S/calls\"\nexit \"$(cat \"$S/gc-exit\")\"\n"
            ),
        );
        script(
            &root.join("tools/tmux"),
            &format!(
                "{head}printf 'tmux %s [%s]\\n' \"$*\" \"$TMUX_TMPDIR\" >> \"$S/calls\"\n\
                 [ -e \"$S/tmux-$2\" ]\n"
            ),
        );

        let program = root.join("weforge-factory-stop");
        let source = fs::read_to_string(Path::new(ROOT).join("factory/weforge-factory-stop.in"))
            .expect("factory/weforge-factory-stop.in");
        assert!(
            source.starts_with("#!@sh@\n"),
            "the build puts the definition's sh on the first line"
        );
        let mut built = source;
        for (placeholder, value) in [
            ("@sh@", "/bin/sh".to_string()),
            (
                "@systemctl@",
                root.join("tools/systemctl").display().to_string(),
            ),
            ("@gc@", root.join("tools/gc").display().to_string()),
            ("@tmux@", root.join("tools/tmux").display().to_string()),
            ("@python@", found("python3").display().to_string()),
            ("@proc@", root.join("proc").display().to_string()),
            ("@wait@", "2".to_string()),
        ] {
            assert!(built.contains(placeholder), "no {placeholder}");
            built = built.replace(placeholder, &value);
        }
        script(&program, &built);

        let account = Self {
            _temp: temp,
            root,
            program,
        };
        account.set("unit", RUNNING);
        account.set("next", "");
        // The unit restarts on any exit, so an interrupted supervisor is
        // waiting to be started again unless the unit is stopped.
        account.set(
            "on-kill",
            "deactivating stop-sigterm 100 5\ndeactivating stop-sigterm 100 5\n\
             activating auto-restart 0 5\n",
        );
        // Ready before its cities are taken up: the watchdog hears of that pass.
        account.set(
            "on-start",
            "activating start 200 0\nactive running 200 1\nactive running 200 1\n\
             active running 200 1\nactive running 200 2\n",
        );
        account.set("ends", "");
        account.set("gc-exit", "0");
        account.set("calls", "");
        account
    }

    fn set(&self, name: &str, text: &str) {
        fs::write(self.root.join("state").join(name), text).unwrap();
    }

    fn get(&self, name: &str) -> String {
        fs::read_to_string(self.root.join("state").join(name)).unwrap()
    }

    /// A city at `srv/<name>` with these settings, not yet registered.
    fn city(&self, name: &str, city_toml: &str, site_toml: &str) -> PathBuf {
        let city = self.root.join("srv").join(name);
        fs::create_dir_all(city.join(".gc")).unwrap();
        fs::write(city.join("city.toml"), city_toml).unwrap();
        fs::write(city.join(".gc/site.toml"), site_toml).unwrap();
        city
    }

    fn register(&self, cities: &[&Path]) {
        // The registry holds other tables than the cities.
        let mut text = "[[rigs]]\nname = \"elsewhere\"\npath = \"/elsewhere\"\n".to_string();
        for city in cities {
            text.push_str(&format!("[[cities]]\npath = \"{}\"\n", city.display()));
        }
        fs::write(self.root.join("home/.gc/cities.toml"), text).unwrap();
    }

    /// One city, `srv/alpha`, registered.
    fn alpha(&self) -> PathBuf {
        let city = self.city("alpha", "", "");
        self.register(&[&city]);
        city
    }

    fn process(&self, pid: u32, parent: u32, cwd: &Path, args: &[&str]) -> PathBuf {
        let directory = self.root.join("proc").join(pid.to_string());
        fs::create_dir_all(&directory).unwrap();
        symlink(cwd, directory.join("cwd")).unwrap();
        let line: String = args.iter().map(|arg| format!("{arg}\0")).collect();
        fs::write(directory.join("cmdline"), line).unwrap();
        // The name of a process may hold what ends it in this file.
        fs::write(
            directory.join("stat"),
            format!("{pid} (a) name) S {parent} 1 1 0\n"),
        )
        .unwrap();
        directory
    }

    /// A process the supervisor's own stop ends.
    fn of_the_supervisor(&self, pid: u32, cwd: &Path) {
        let directory = self.process(pid, 1, cwd, &["sleep", "3600"]);
        let ends = self.get("ends");
        self.set("ends", &format!("{ends}{}\n", directory.display()));
    }

    /// Run the program as a child of `PARENT`, from `cwd` and naming it, so
    /// that the program itself would count if it did not leave itself out.
    /// What it runs with has no `PATH` to find a program on.
    fn stop_from(&self, cwd: &Path) -> Output {
        Command::new("/bin/sh")
            .arg("-c")
            .arg(
                "mkdir -p \"$1/$$\"; printf '%s (sh) S %s 1\\n' \"$$\" \"$4\" > \"$1/$$/stat\"; \
                 ln -s \"$2\" \"$1/$$/cwd\"; printf 'sh\\0%s\\0' \"$2\" > \"$1/$$/cmdline\"; \
                 PATH=/nowhere; export PATH; exec \"$3\"",
            )
            .arg("sh")
            .arg(self.root.join("proc"))
            .arg(cwd)
            .arg(&self.program)
            .arg(PARENT.to_string())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var("PATH").unwrap())
            .output()
            .unwrap()
    }

    fn stop(&self) -> Output {
        self.stop_from(&self.root)
    }

    fn calls(&self) -> Vec<String> {
        self.get("calls").lines().map(str::to_string).collect()
    }

    fn count(&self, call: &str) -> usize {
        self.calls().iter().filter(|line| *line == call).count()
    }

    fn at(&self, call: &str) -> usize {
        self.calls()
            .iter()
            .position(|line| line == call)
            .unwrap_or_else(|| panic!("no call {call:?} in {:#?}", self.calls()))
    }

    fn asked_tmux(&self, socket: &str) -> bool {
        let start = format!("tmux -L {socket} list-sessions ");
        self.calls().iter().any(|line| line.starts_with(&start))
    }
}

fn out(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn err(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn succeeded(output: &Output) -> String {
    assert!(output.status.success(), "{}{}", out(output), err(output));
    out(output)
}

fn failed(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(1), "{}{}", out(output), err(output));
    err(output)
}

#[test]
fn an_active_supervisor_is_interrupted_once_and_the_program_waits() {
    let account = Account::new();
    let city = account.alpha();
    account.of_the_supervisor(9_100_001, &city);
    let said = succeeded(&account.stop());
    assert!(said.contains(&city.display().to_string()), "{said}");
    assert_eq!(account.count(KILL), 1);
    assert_eq!(account.count(START), 0);
    // It waits until the supervisor has exited, and then keeps the unit from
    // starting it again.
    assert!(account.at(KILL) < account.at(STOP));
    let shows = account.calls()[account.at(KILL)..account.at(STOP)]
        .iter()
        .filter(|line| line.starts_with("systemctl --user show "))
        .count();
    assert!(shows >= 3, "{:#?}", account.calls());
    assert_eq!(account.get("unit").trim(), DOWN);
}

#[test]
fn a_plain_stop_that_left_programs_is_started_and_interrupted() {
    let account = Account::new();
    let city = account.alpha();
    account.set("unit", DOWN);
    account.of_the_supervisor(9_100_001, &city);
    succeeded(&account.stop());
    assert!(account.at(START) < account.at(KILL));
    assert!(account.at("gc supervisor status") < account.at(KILL));
    // The interrupt comes after the supervisor's first pass over its cities,
    // not when the unit first says that it is ready.
    assert_eq!(account.get("killed-at").trim(), "active running 200 2");
    assert_eq!(account.get("unit").trim(), DOWN);

    // A tmux server alone, too, is something left.
    let account = Account::new();
    account.alpha();
    account.set("unit", DOWN);
    account.set("tmux-alpha", "");
    let ends = account.root.join("state/tmux-alpha");
    account.set("ends", &format!("{}\n", ends.display()));
    succeeded(&account.stop());
    assert_eq!(account.count(KILL), 1);
}

#[test]
fn a_city_that_runs_nothing_is_left_as_it_is() {
    let account = Account::new();
    let city = account.alpha();
    account.set("unit", DOWN);
    let said = succeeded(&account.stop());
    assert!(said.contains(&city.display().to_string()), "{said}");
    assert_eq!(account.count(START), 0);
    assert_eq!(account.count(KILL), 0);
}

#[test]
fn a_supervisor_waiting_to_be_started_again_is_held_down() {
    let account = Account::new();
    account.alpha();
    account.set("unit", "activating auto-restart 0 3");
    succeeded(&account.stop());
    assert_eq!(account.count(STOP), 1);
    assert_eq!(account.count(KILL), 0);
}

#[test]
fn a_supervisor_still_starting_is_let_take_up_its_cities() {
    let account = Account::new();
    account.alpha();
    account.set("unit", "activating start 100 0");
    account.set(
        "next",
        "activating start 100 0\nactive running 100 1\nactive running 100 1\n\
         active running 100 2\n",
    );
    succeeded(&account.stop());
    assert_eq!(account.get("killed-at").trim(), "active running 100 2");
}

#[test]
fn what_is_left_is_named_and_not_killed() {
    let account = Account::new();
    let city = account.alpha();
    let left = account.process(9_100_002, 1, &city.join("deep"), &["/bin/editor"]);
    let said = failed(&account.stop());
    assert!(said.contains("9100002") && said.contains("editor"), "{said}");
    assert!(said.contains(&city.display().to_string()), "{said}");
    assert!(left.exists());
    assert_eq!(account.count(KILL), 1);
}

#[test]
fn a_process_under_a_rig_s_path_is_found() {
    let account = Account::new();
    let elsewhere = account.root.join("rigs/beta");
    let site = format!(
        "[[rig]]\nname = \"near\"\npath = \"../near\"\n\
         [[rig]]\nname = \"beta\"\npath = \"{}\"\n",
        elsewhere.display()
    );
    let city = account.city("alpha", "", &site);
    account.register(&[&city]);
    // A relative path is the city's: by a working directory, and by an argument.
    account.process(9_100_003, 1, &account.root.join("srv/near/src"), &["make"]);
    let under = elsewhere.join("file").display().to_string();
    account.process(9_100_004, 1, &account.root, &["tail", "-f", &under]);
    let said = failed(&account.stop());
    assert!(said.contains("9100003"), "{said}");
    assert!(said.contains("9100004"), "{said}");
}

#[test]
fn a_neighboring_path_is_not_the_city_s() {
    let account = Account::new();
    account.alpha();
    let neighbor = account.root.join("srv/alpha-other");
    let named = neighbor.display().to_string();
    account.process(9_100_005, 1, &neighbor, &["serve", &named]);
    account.process(9_100_006, 1, &account.root.join("srv"), &["serve"]);
    succeeded(&account.stop());
}

#[test]
fn the_program_and_its_parents_are_not_counted() {
    let account = Account::new();
    let city = account.alpha();
    let named = city.display().to_string();
    account.process(PARENT, GRANDPARENT, &city, &["sh", &named]);
    account.process(GRANDPARENT, 1, &city, &["login", &named]);
    // Run from inside the city, by parents that are in it too.
    succeeded(&account.stop_from(&city));

    // Another child of the same parent is no part of the program.
    let account = Account::new();
    let city = account.alpha();
    account.process(PARENT, 1, &city, &["sh"]);
    account.process(9_100_007, PARENT, &city, &["beside"]);
    let said = failed(&account.stop_from(&city));
    assert!(said.contains("9100007"), "{said}");
    assert!(!said.contains(&PARENT.to_string()), "{said}");
}

#[test]
fn a_named_socket_is_read_from_the_city_s_settings() {
    let account = Account::new();
    let city = account.city(
        "alpha",
        "[session]\nsocket = \"named\"\n[workspace]\nname = \"from-city\"\n",
        "workspace_name = \"from-site\"\n",
    );
    account.register(&[&city]);
    // A server the supervisor's stop did not end.
    account.set("tmux-named", "");
    let said = failed(&account.stop());
    assert!(said.contains("named"), "{said}");
    assert!(account.asked_tmux("named"));
    assert!(!account.asked_tmux("from-site") && !account.asked_tmux("from-city"));
    // tmux keeps a socket in /tmp, or in the directory a session's environment
    // names, which on NixOS can be the account's runtime directory.
    let calls = account.get("calls");
    assert!(calls.contains("tmux -L named list-sessions []"), "{calls}");
    assert!(calls.contains("tmux -L named list-sessions [/run/user/"), "{calls}");
}

#[test]
fn the_socket_falls_back_to_the_workspace_name_and_then_the_directory() {
    let account = Account::new();
    let alpha = account.city(
        "alpha",
        "[workspace]\nname = \"from-city\"\n",
        "workspace_name = \"from-site\"\n",
    );
    let beta = account.city("beta", "[workspace]\nname = \"named-in-city\"\n", "");
    let gamma = account.city("gamma", "", "");
    account.register(&[&alpha, &beta, &gamma]);
    let said = succeeded(&account.stop());
    for socket in ["from-site", "named-in-city", "gamma"] {
        assert!(account.asked_tmux(socket), "{socket}");
    }
    assert!(!account.asked_tmux("from-city"));
    // One line for each city.
    for city in [&alpha, &beta, &gamma] {
        let named = city.display().to_string();
        assert_eq!(
            said.lines().filter(|line| line.contains(&named)).count(),
            1,
            "{said}"
        );
    }
}

#[test]
fn a_wait_that_runs_out_exits_1() {
    let account = Account::new();
    account.alpha();
    account.set("on-kill", "deactivating stop-sigterm 100 5\n");
    let said = failed(&account.stop());
    assert!(said.contains("2 seconds") && said.contains("to stop"), "{said}");

    // A supervisor that was started again and never answers.
    let account = Account::new();
    let city = account.alpha();
    account.set("unit", DOWN);
    account.set("gc-exit", "1");
    account.of_the_supervisor(9_100_001, &city);
    let said = failed(&account.stop());
    assert!(said.contains("2 seconds") && said.contains("answer"), "{said}");
    assert_eq!(account.count(KILL), 0);
}

#[test]
fn gc_stop_is_never_called() {
    for unit in [RUNNING, DOWN] {
        let account = Account::new();
        let city = account.alpha();
        account.set("unit", unit);
        account.of_the_supervisor(9_100_001, &city);
        succeeded(&account.stop());
        for call in account.calls() {
            if call.starts_with("gc ") {
                assert_eq!(call, "gc supervisor status");
            }
        }
    }
}

#[test]
fn the_cities_are_read_before_anything_is_stopped() {
    // What cannot be read is named, and nothing is stopped.
    for broken in ["home/.gc/cities.toml", "srv/alpha/city.toml"] {
        let account = Account::new();
        account.alpha();
        fs::write(account.root.join(broken), "[[cities]\n").unwrap();
        let said = failed(&account.stop());
        assert!(said.contains(broken), "{said}");
        assert_eq!(account.calls(), Vec::<String>::new());
    }

    // The supervisor's stop takes the files away; the city is still the one
    // that was read.
    let account = Account::new();
    let city = account.alpha();
    let registry = account.root.join("home/.gc/cities.toml");
    account.set(
        "ends",
        &format!(
            "{}\n{}\n",
            registry.display(),
            city.join("city.toml").display()
        ),
    );
    account.process(9_100_008, 1, &city, &["left"]);
    let said = failed(&account.stop());
    assert!(said.contains("9100008"), "{said}");
}

#[test]
fn an_account_with_no_registry_has_its_supervisor_stopped() {
    let account = Account::new();
    let said = succeeded(&account.stop());
    assert!(said.contains("cities.toml"), "{said}");
    assert_eq!(account.count(KILL), 1);
}
