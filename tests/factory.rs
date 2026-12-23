//! What the installed factory places in an account: the supervisor's starter,
//! its unit and the account contract. The layout of the built factory and the
//! scripts it ships are held by `checks.x86_64-linux.factory`.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn text(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn script(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    support::stand_in(path, body);
}

/// An account's home with a factory at the profile's path, a `gc` that prints
/// what it was started with, and a login shell that prints what it was asked.
struct Account {
    _temp: tempfile::TempDir,
    home: PathBuf,
    starter: PathBuf,
    shell: PathBuf,
}

impl Account {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().to_path_buf();
        // A home a shell would split if the starter left it unquoted.
        let home = root.join("home dir");
        script(
            &home.join(".local/state/nix/profiles/weforge-factory/bin/gc"),
            "#!/bin/sh\nprintf 'gc: %s\\n' \"$*\"\nprintf 'PATH: %s\\n' \"$PATH\"\nenv\n",
        );
        let shell = root.join("login-shell");
        // A login shell: it runs its startup files, which build a PATH, then
        // the command it was given. This one reads no positional words, as
        // fish does not.
        script(
            &shell,
            "#!/bin/sh\nprintf 'shell: %s %s | %s\\n' \"$1\" \"$2\" \"$3\"\n\
             [ \"$1 $2 $#\" = '-l -c 3' ] || exit 64\n\
             PATH=/account/bin:$PATH\nexport PATH\nexec /bin/sh -c \"$3\"\n",
        );
        // The password database answers with the login shell too.
        script(
            &root.join("tools/getent"),
            &format!(
                "#!/bin/sh\nprintf 'u:x:1:1::/nowhere:%s\\n' '{}'\n",
                shell.display()
            ),
        );
        let starter = root.join("weforge-supervisor");
        let source = text("factory/weforge-supervisor.in");
        assert!(
            source.starts_with("#!@sh@\n"),
            "the build puts the definition's sh on the first line"
        );
        script(
            &starter,
            &source
                .replace("@sh@", "/bin/sh")
                .replace("@self@", &starter.display().to_string())
                .replace("@getent@", &root.join("tools/getent").display().to_string())
                .replace("@id@", "id")
                .replace("@cut@", "cut")
                .replace("@printenv@", "printenv"),
        );
        Self {
            _temp: temp,
            home,
            starter,
            shell,
        }
    }

    fn start(&self, env: &[(&str, &str)]) -> Output {
        let mut command = Command::new(&self.starter);
        command
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", std::env::var("PATH").unwrap());
        for (key, value) in env {
            command.env(key, value);
        }
        command.output().unwrap()
    }

    fn profile(&self) -> String {
        self.home
            .join(".local/state/nix/profiles/weforge-factory")
            .display()
            .to_string()
    }
}

fn stdout(output: &Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn the_starter_runs_the_supervisor_through_the_login_shell_with_the_factory_first() {
    let account = Account::new();
    let shell = account.shell.display().to_string();
    let profile = account.profile();
    // A service manager gives $SHELL to a user unit; where none is set, the
    // password database names the account's shell.
    for env in [vec![("SHELL", shell.as_str())], vec![]] {
        let out = stdout(&account.start(&env));
        let line = format!(
            "shell: -l -c | exec {} --in-login-shell\n",
            account.starter.display()
        );
        assert!(out.contains(&line), "{out}");
        assert!(out.contains("gc: supervisor run\n"), "{out}");
        assert!(
            out.lines()
                .any(|line| line.starts_with(&format!("PATH: {profile}/bin:/account/bin:"))),
            "the factory's bin goes ahead of the PATH the shell built: {out}"
        );
    }
}

#[test]
fn an_account_with_no_shell_to_log_in_to_starts_through_sh() {
    let account = Account::new();
    for shell in ["/usr/sbin/nologin", "/bin/false"] {
        let out = stdout(&account.start(&[("SHELL", shell)]));
        assert!(out.contains("gc: supervisor run\n"), "{shell}: {out}");
    }
}

#[test]
fn the_starter_drops_the_old_store_variables() {
    let account = Account::new();
    let shell = account.shell.display().to_string();
    let out = stdout(&account.start(&[
        ("SHELL", &shell),
        ("BEADS_DIR", "/old/.beads"),
        ("BEADS_DOLT_SERVER_MODE", "1"),
        ("BEADS_DOLT_SERVER_PORT", "3307"),
        ("BEADS_KEPT", "yes"),
    ]));
    assert!(out.lines().any(|line| line == "BEADS_KEPT=yes"), "{out}");
    for gone in ["BEADS_DIR=", "BEADS_DOLT_SERVER_"] {
        assert!(
            !out.lines().any(|line| line.starts_with(gone)),
            "{gone} reached the supervisor: {out}"
        );
    }
}

/// Where a Nix for every account keeps its tools: NixOS's, then the Nix
/// project's installer's.
const NIX_DIRECTORIES: &str = "/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin";

#[test]
fn the_starter_puts_nix_s_directories_after_the_account_s_own_path() {
    let account = Account::new();
    let shell = account.shell.display().to_string();
    let out = stdout(&account.start(&[("SHELL", &shell)]));
    let wanted = format!(
        "PATH: {}/bin:/account/bin:{}:{NIX_DIRECTORIES}",
        account.profile(),
        std::env::var("PATH").unwrap()
    );
    assert!(out.lines().any(|line| line == wanted), "{out}");
}

#[test]
fn the_wrapper_puts_nix_s_directories_last() {
    let temp = tempfile::tempdir().unwrap();
    let binary = temp.path().join("gc");
    script(&binary, "#!/bin/sh\nprintf '%s\\n' \"$PATH\"\n");
    let wrapper = temp.path().join("wrapper");
    let mut source = text("nix/gc-wrapper.sh");
    // The stand-in runs it under /bin/sh and reads this line as a comment.
    assert!(
        source.starts_with("#!@sh@\n"),
        "the build puts the definition's sh on the first line"
    );
    for (placeholder, value) in [
        ("@sh@", "/bin/sh"),
        ("@binary@", &binary.display().to_string()),
        ("@python@", "/python"),
        ("@realpath@", "realpath"),
        ("@util_linux@", "/util-linux"),
        ("@procps@", "/procps"),
        ("@lsof@", "/lsof"),
        ("@version@", "0"),
        ("@revision@", "0"),
    ] {
        source = source.replace(placeholder, value);
    }
    script(&wrapper, &source);
    // With no GC_HOME the wrapper runs no program of its own before gc.
    let out = stdout(
        &Command::new(&wrapper)
            .env_clear()
            .env("HOME", temp.path())
            .env("PATH", "/caller")
            .output()
            .unwrap(),
    );
    assert_eq!(
        out,
        format!("/caller:/util-linux/bin:/procps/bin:/lsof/bin:{NIX_DIRECTORIES}\n")
    );
}

#[test]
fn the_unit_keeps_the_running_unit_s_settings() {
    let unit = text("factory/weforge-factory.service.in");
    let lines: Vec<&str> = unit.lines().collect();
    for setting in [
        "ExecStart=%h/.local/state/nix/profiles/weforge-factory/libexec/weforge-supervisor",
        // A supervisor that hangs is restarted, one that exits is started
        // again, and a duplicate that lost the API's port is not.
        "Type=notify",
        "NotifyAccess=main",
        "WatchdogSec=10min",
        "WatchdogSignal=SIGTERM",
        "Restart=always",
        "RestartSec=5s",
        "RestartPreventExitStatus=3",
        // A restart or a session killed for memory leaves the sessions up.
        "KillMode=process",
        "OOMPolicy=continue",
        "StandardOutput=journal",
        "StandardError=journal",
        "Environment=GC_SUPERVISOR_LOG_TEE=0",
        "Environment=GC_SUPERVISOR_PRESERVE_SESSIONS_ON_SIGNAL=1",
        "Environment=GC_DISABLE_USAGE_METRICS=1",
        "Environment=DO_NOT_TRACK=1",
        "Environment=DOLT_DISABLE_EVENT_FLUSH=1",
        "WantedBy=default.target",
    ] {
        assert!(lines.contains(&setting), "the unit lacks {setting}");
    }
    assert_eq!(
        lines.iter().filter(|line| line.starts_with("Exec")).count(),
        1,
        "the unit runs the starter and nothing else"
    );
}

/// The manifest's entries: path, kind, who makes it, what removes it, and
/// whether a city's account keeps it when the city leaves the hosting.
fn manifest() -> Vec<[String; 5]> {
    let table: Table = text("factory/manifest.toml").parse().unwrap();
    assert_eq!(table.keys().collect::<Vec<_>>(), ["entry"]);
    table["entry"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            let entry = entry.as_table().unwrap();
            let mut keys: Vec<&str> = entry.keys().map(String::as_str).collect();
            keys.sort();
            assert_eq!(
                keys,
                ["kept", "kind", "made_by", "path", "removed_by", "why"],
                "{entry:?}"
            );
            assert!(!entry["why"].as_str().unwrap().is_empty());
            ["path", "kind", "made_by", "removed_by", "kept"]
                .map(|key| entry[key].as_str().unwrap().to_string())
        })
        .collect()
}

/// The one entry of `path`: kind, who makes it, what removes it, and whether
/// it is kept.
fn entry(path: &str) -> [String; 4] {
    let found: Vec<[String; 5]> = manifest()
        .into_iter()
        .filter(|entry| entry[0] == path)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "the manifest has not one entry of {path}: {found:?}"
    );
    let [_, kind, made_by, removed_by, kept] = found.into_iter().next().unwrap();
    [kind, made_by, removed_by, kept]
}

#[test]
fn the_manifest_lists_every_entry_and_how_it_is_removed() {
    let entries = manifest();
    for [path, kind, made_by, removed_by, _] in &entries {
        assert!(
            ["profile", "link", "file", "directory", "setting"].contains(&kind.as_str()),
            "{path}: {kind}"
        );
        assert!(
            [
                "install",
                "the machine module",
                "gc",
                "the bridge",
                "the programs",
                "the person",
                "dolt",
                "bd",
                "nix"
            ]
            .contains(&made_by.as_str()),
            "{path}: {made_by}"
        );
        assert!(
            ["uninstall", "the person"].contains(&removed_by.as_str()),
            "{path}: {removed_by}"
        );
    }
    let listed: Vec<[&str; 4]> = entries
        .iter()
        .map(|[path, kind, made_by, removed_by, _]| {
            [path, kind, made_by, removed_by].map(String::as_str)
        })
        .collect();
    let unit = "~/.config/systemd/user/weforge-factory.service";
    let wanted = "~/.config/systemd/user/default.target.wants/weforge-factory.service";
    for entry in [
        [
            "~/.local/state/nix/profiles/weforge-factory",
            "profile",
            "install",
            "uninstall",
        ],
        [unit, "link", "install", "uninstall"],
        [wanted, "link", "install", "uninstall"],
        // An uninstall cannot know that no other service needs it by then.
        [
            "/var/lib/systemd/linger/<account>",
            "setting",
            "the machine module",
            "the person",
        ],
        ["~/.gc", "directory", "gc", "uninstall"],
        [
            "~/.gc/supervisor.toml",
            "file",
            "the machine module",
            "uninstall",
        ],
        ["~/.gitconfig", "file", "the machine module", "uninstall"],
        [
            "~/.local/share/weforge/beads",
            "directory",
            "the bridge",
            "uninstall",
        ],
        [
            "~/.local/state/weforge-method",
            "directory",
            "the programs",
            "uninstall",
        ],
        [
            "~/.local/state/weforge-method/.upgrade",
            "directory",
            "the programs",
            "uninstall",
        ],
        [
            "~/.local/state/weforge/gh",
            "directory",
            "the programs",
            "uninstall",
        ],
        ["~/.config/weforge", "directory", "the person", "the person"],
        // The identity is the person's, like git's.
        ["~/.dolt", "directory", "the machine module", "the person"],
        ["~/.cache/beads", "directory", "bd", "uninstall"],
        [
            "the person's shell PATH",
            "setting",
            "the machine module",
            "the person",
        ],
    ] {
        assert!(listed.contains(&entry), "the manifest lacks {entry:?}");
    }
}

#[test]
fn every_entry_says_whether_a_city_s_account_keeps_it() {
    let entries = manifest();
    assert!(!entries.is_empty());
    for [path, .., kept] in &entries {
        assert!(["yes", "no"].contains(&kept.as_str()), "{path}: {kept}");
    }
}

#[test]
fn lingering_the_port_and_the_identities_are_the_machine_module_s() {
    for path in [
        "/var/lib/systemd/linger/<account>",
        "~/.gc/supervisor.toml",
        "~/.gitconfig",
        "~/.dolt",
    ] {
        let [_, made_by, _, kept] = entry(path);
        assert_eq!(made_by, "the machine module", "{path}");
        assert_eq!(kept, "no", "{path}");
    }
}

#[test]
fn the_account_keeps_the_hubs_and_the_notebooks() {
    let kept: Vec<String> = manifest()
        .into_iter()
        .filter(|entry| entry[4] == "yes")
        .map(|[path, ..]| path)
        .collect();
    assert_eq!(
        kept,
        [
            "~/.local/share/weforge/beads",
            "~/.local/state/weforge-method"
        ]
    );
}

#[test]
fn the_upgrade_s_state_is_removed_and_the_notebooks_beside_it_are_kept() {
    let notebooks = "~/.local/state/weforge-method";
    let upgrade = "~/.local/state/weforge-method/.upgrade";
    assert_eq!(entry(notebooks)[3], "yes");
    assert_eq!(entry(upgrade)[3], "no");
    // Whoever removes a city keeps the parent without this one child of it.
    assert_eq!(Path::new(upgrade).parent(), Some(Path::new(notebooks)));
}

#[test]
fn nothing_the_person_removes_is_marked_as_kept() {
    for [path, _, _, removed_by, kept] in manifest() {
        if removed_by == "the person" {
            assert_eq!(kept, "no", "{path}");
        }
    }
}

#[test]
fn no_entry_names_a_shell_s_startup_file() {
    for [path, ..] in manifest() {
        let name = Path::new(&path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        assert!(
            ![
                ".profile",
                ".bash_profile",
                ".bash_login",
                ".bashrc",
                ".zshrc",
                ".zshenv",
                ".zprofile",
                "config.fish",
                "config.nu",
                "env.nu",
            ]
            .contains(&name.as_str()),
            "{path}"
        );
    }
}

#[test]
fn the_manifest_says_what_the_harnesses_and_nix_keep() {
    let entries = manifest();
    for path in [
        "~/.claude",
        "~/.claude.json",
        "~/.codex",
        "~/.gemini",
        "~/.nix-defexpr",
        "~/.cache/nix",
    ] {
        let entry = entries
            .iter()
            .find(|entry| entry[0] == path)
            .unwrap_or_else(|| panic!("the manifest lacks {path}"));
        assert_eq!(
            entry[3], "the person",
            "{path} is not the factory's to remove"
        );
    }
}

#[test]
fn the_manifest_lists_no_programs_state() {
    // The programs keep their state in Gas City's directory for the pack,
    // inside the city, which is no part of an install.
    for [path, ..] in manifest() {
        assert!(
            !path.contains(".gc/runtime") && !path.contains("runtime/packs"),
            "{path}"
        );
    }
}
