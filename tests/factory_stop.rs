//! `libexec/weforge-factory-stop`, the program that stops everything of a
//! city's account: its template, run against a unit whose states the test
//! lists, a stand-in for `tmux`, and a directory of processes the test writes.
//! Nothing here signals a process. `nix/checks/hosting.nix` holds the built
//! program to a real supervisor.

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

/// Pids no real process has, so that the program's own is never one of them.
const PARENT: u32 = 9_000_001;
const LEFT: u32 = 9_100_001;

const KILL: &str = "kill --signal=SIGINT --kill-whom=main";
const HALT: &str = "stop --no-block";

/// The unit's states as `systemctl show` gives them, one a question and the
/// last for good: state, substate, main process and last sign to the watchdog.
const RUNNING: &str = "active running 100 5\nactive running 100 5\nactive running 100 6\n";
const DOWN: &str = "inactive dead 0 0\n";
const STOPPING: &str = "deactivating stop-sigterm 100 6\nactivating auto-restart 0 6\n";
const STARTING: &str =
    "activating start 200 0\nactive running 200 1\nactive running 200 1\nactive running 200 2\n";

/// An account with one city, `srv/alpha`, registered.
struct Account {
    _temp: TempDir,
    root: PathBuf,
    city: PathBuf,
}

impl Account {
    fn new(unit: &str) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let city = root.join("srv/alpha");
        for directory in ["home/.gc", "proc", "state", "tools", "srv/alpha/.gc"] {
            fs::create_dir_all(root.join(directory)).unwrap();
        }
        let state = root.join("state").display().to_string();
        let path = std::env::var("PATH").unwrap();
        // Each act is written down with the state last shown, and puts the
        // states of the file of its name in place of the unit's. An interrupt
        // ends what `ends` names, as the supervisor's own stop does.
        support::stand_in(
            &root.join("tools/systemctl"),
            &format!(
                r#"#!/bin/sh
PATH='{path}'; cd '{state}'
shift
if [ "$1" = show ]; then
    read -r active sub main beat < unit
    printf 'ActiveState=%s\nSubState=%s\nMainPID=%s\nWatchdogTimestampMonotonic=%s\n' \
        "$active" "$sub" "$main" "$beat" | tee shown
    [ "$(wc -l < unit)" = 1 ] || sed -i 1d unit
    exit
fi
all="$*"
printf '%s\n' "${{all% weforge-factory.service}}" >> acts
cp shown "shown-at-$1"
cp "on-$1" unit
if [ "$1" = kill ]; then xargs rm -rf < ends; fi
"#
            ),
        );
        // A server is a file `tmux-<socket>`; `hangs` makes it answer no one.
        support::stand_in(
            &root.join("tools/tmux"),
            &format!(
                "#!/bin/sh\nPATH='{path}'; cd '{state}'\n\
                 [ ! -e hangs ] || exec sleep 60\n[ -e \"tmux-$2\" ]\n"
            ),
        );
        let account = Self {
            _temp: temp,
            root,
            city,
        };
        for (name, text) in [
            ("unit", unit),
            ("on-kill", STOPPING),
            ("on-stop", DOWN),
            ("ends", ""),
            ("acts", ""),
        ] {
            account.set(name, text);
        }
        account.register("");
        account
    }

    fn set(&self, name: &str, text: &str) {
        fs::write(self.root.join("state").join(name), text).unwrap();
    }

    fn acts(&self) -> Vec<String> {
        let acts = fs::read_to_string(self.root.join("state/acts")).unwrap();
        acts.lines().map(str::to_string).collect()
    }

    /// The main process and the sign that were last shown before `act`.
    fn shown_at(&self, act: &str) -> String {
        let shown = self.root.join("state").join(format!("shown-at-{act}"));
        let shown = fs::read_to_string(shown).unwrap();
        let values: Vec<&str> = shown
            .lines()
            .map(|l| l.split_once('=').unwrap().1)
            .collect();
        values.join(" ")
    }

    /// Register the city, with `more` in its row.
    fn register(&self, more: &str) {
        let text = format!("[[cities]]\npath = \"{}\"\n{more}", self.city.display());
        fs::write(self.root.join("home/.gc/cities.toml"), text).unwrap();
    }

    fn process(&self, pid: u32, parent: u32, cwd: &Path, args: &[&str]) {
        let directory = self.root.join("proc").join(pid.to_string());
        fs::create_dir_all(&directory).unwrap();
        symlink(cwd, directory.join("cwd")).unwrap();
        fs::write(directory.join("cmdline"), args.join("\0")).unwrap();
        // The name of a process may hold what ends it in this file.
        fs::write(
            directory.join("stat"),
            format!("{pid} (a) name) S {parent} 1\n"),
        )
        .unwrap();
    }

    /// A store the supervisor's own stop ends.
    fn store(&self) {
        self.process(LEFT, 1, &self.city, &["/bin/dolt", "sql-server"]);
        let ends = self.root.join("proc").join(LEFT.to_string());
        self.set("ends", &ends.display().to_string());
    }

    /// Run the program, whose waits last `seconds`, from inside the city and as
    /// a child of `PARENT`, so that it would count itself if it could.
    fn stop(&self, seconds: u32) -> Output {
        let mut program = include_str!("../factory/weforge-factory-stop.in").to_string();
        for (placeholder, value) in [
            (
                "@systemctl@",
                self.root.join("tools/systemctl").display().to_string(),
            ),
            ("@tmux@", self.root.join("tools/tmux").display().to_string()),
            ("@proc@", self.root.join("proc").display().to_string()),
            ("@wait@", seconds.to_string()),
        ] {
            assert!(program.contains(placeholder), "no {placeholder}");
            program = program.replace(placeholder, &value);
        }
        let file = self.root.join("weforge-factory-stop");
        fs::write(&file, program).unwrap();
        Command::new("/bin/sh")
            .arg("-c")
            .arg(
                "mkdir \"$1/$$\"; printf '%s (sh) S %s 1\\n' \"$$\" \"$4\" > \"$1/$$/stat\"; \
                 ln -s \"$2\" \"$1/$$/cwd\"; printf 'sh\\0%s\\0' \"$2\" > \"$1/$$/cmdline\"; \
                 exec python3 -I \"$3\"",
            )
            .arg("sh")
            .arg(self.root.join("proc"))
            .arg(&self.city)
            .arg(&file)
            .arg(PARENT.to_string())
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", std::env::var("PATH").unwrap())
            .output()
            .unwrap()
    }

    fn stops(&self) -> String {
        let output = self.stop(20);
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{said}");
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn fails(&self, seconds: u32) -> String {
        let output = self.stop(seconds);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

#[test]
fn a_supervisor_is_interrupted_once_past_its_first_pass_and_held_down_once_it_is_gone() {
    // A sign after the one first seen says that the pass is over, also of a
    // supervisor still starting, or one that replaces the one first seen.
    for (unit, at) in [
        (RUNNING, "active running 100 6"),
        (STARTING, "active running 200 2"),
        (
            "active running 90 5\nactive running 90 5\nactive running 100 9\nactive running 100 10\n",
            "active running 100 10",
        ),
    ] {
        let account = Account::new(unit);
        if unit == STARTING {
            account.set("on-kill", &STOPPING.replace("100", "200"));
        }
        account.store();
        let said = account.stops();
        assert!(said.contains(&account.city.display().to_string()), "{said}");
        assert_eq!(account.acts(), [KILL, HALT]);
        assert_eq!(account.shown_at("kill"), at);
        assert_eq!(account.shown_at("stop"), "activating auto-restart 0 6");
    }
}

#[test]
fn a_stopped_supervisor_is_not_started_and_what_it_left_is_named() {
    let account = Account::new(DOWN);
    assert!(account.stops().contains("was not running"));
    assert!(account.acts().is_empty());

    let account = Account::new(DOWN);
    account.set("tmux-alpha", "");
    account.store();
    let said = account.fails(3);
    assert!(
        said.contains("socket alpha") && said.contains("dolt"),
        "{said}"
    );
    assert!(account.acts().is_empty());

    // An editor in the city, or a tmux that does not answer, is told of.
    let account = Account::new(DOWN);
    account.process(LEFT, 1, &account.city, &["/bin/editor"]);
    assert!(account.fails(3).contains("editor"));
    assert!(account.acts().is_empty());
    let account = Account::new(DOWN);
    account.set("hangs", "");
    assert!(account.fails(3).contains("no answer from tmux"));
    assert!(account.acts().is_empty());

    // One that waits to be started again is held down.
    let account = Account::new("activating auto-restart 0 3\n");
    account.stops();
    assert_eq!(account.acts(), [HALT]);
}

#[test]
fn a_wait_that_runs_out_leaves_the_unit_as_it_was_found() {
    // No new sign: a running supervisor is left running.
    let account = Account::new("active running 100 5\n");
    assert!(account.fails(3).contains("3 seconds"));
    assert!(account.acts().is_empty());

    // An interrupted supervisor that does not end is not interrupted again.
    let account = Account::new(RUNNING);
    account.set("on-kill", "deactivating stop-sigterm 100 6\n");
    assert!(account.fails(3).contains("to stop"));
    assert_eq!(account.acts(), [KILL]);
}

#[test]
fn what_is_left_is_named_without_its_arguments_and_not_ended() {
    let account = Account::new(RUNNING);
    let site = "[[rig]]\npath = \"../near\"\n[[rig]]\npath = \"/rigs/beta\"\n";
    fs::write(account.city.join(".gc/site.toml"), site).unwrap();
    let near = account.root.join("srv/near/src");
    account.process(
        LEFT,
        1,
        &account.city.join("deep"),
        &["/bin/editor", "secret"],
    );
    account.process(LEFT + 1, 1, &near, &["make"]);
    account.process(
        LEFT + 2,
        PARENT,
        Path::new("/"),
        &["tail", "/rigs/beta/file"],
    );
    // Neither a neighboring path nor what the program descends from counts.
    let neighbor = account.root.join("srv/alpha-other");
    account.process(LEFT + 3, 1, &neighbor, &["serve"]);
    account.process(PARENT, 1, &account.city, &["sh"]);
    let said = account.fails(3);
    for (pid, program) in [(LEFT, "editor"), (LEFT + 1, "make"), (LEFT + 2, "tail")] {
        assert!(
            said.contains(&format!("process {pid} ({program})")),
            "{said}"
        );
    }
    assert_eq!(said.matches("process ").count(), 3, "{said}");
    assert!(!said.contains("secret"), "{said}");
    assert_eq!(account.acts(), [KILL, HALT]);
}

#[test]
fn a_city_s_socket_is_the_one_its_settings_or_its_names_give() {
    let named = "[session]\nsocket = \"named\"\n[workspace]\nname = \"city\"\n";
    for (city, site, row, sockets) in [
        (named, "workspace_name = \"site\"\n", "", &["named"][..]),
        (
            "",
            "workspace_name = \"site\"\n",
            "name = \"alias\"\n",
            &["alias", "site"],
        ),
        ("[workspace]\nname = \"city\"\n", "", "", &["city"]),
        ("", "", "", &["alpha"]),
    ] {
        let account = Account::new(RUNNING);
        fs::write(account.city.join("city.toml"), city).unwrap();
        fs::write(account.city.join(".gc/site.toml"), site).unwrap();
        account.register(row);
        for name in ["named", "alias", "site", "city", "alpha"] {
            account.set(&format!("tmux-{name}"), "");
        }
        let said = account.fails(3);
        let found: Vec<&str> = said
            .lines()
            .filter_map(|line| line.strip_prefix("a tmux server on the socket "))
            .collect();
        assert_eq!(found, sockets);
    }
}

#[test]
fn a_city_that_cannot_be_read_and_a_run_beside_another_stop_nothing() {
    for broken in ["home/.gc/cities.toml", "srv/alpha/city.toml"] {
        let account = Account::new(RUNNING);
        fs::write(account.root.join(broken), "[[cities]\n").unwrap();
        assert!(account.fails(3).contains(broken));
        assert!(account.acts().is_empty());
    }
    let account = Account::new(RUNNING);
    fs::remove_file(account.root.join("home/.gc/cities.toml")).unwrap();
    assert!(account.fails(3).contains("cities.toml"));
    assert!(account.acts().is_empty());

    let account = Account::new(RUNNING);
    let first = fs::File::open(account.root.join("home/.gc")).unwrap();
    first.lock().unwrap();
    assert!(account.fails(3).contains("Another run"));
    assert!(account.acts().is_empty());
}
