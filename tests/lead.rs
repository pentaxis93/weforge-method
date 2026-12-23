//! No load of a city resolves an agent against a new pack by the old routes.
//! `weforge-pin` and `weforge-upgrade` move a pack under a city that the real
//! `gc` composes, and the city is loaded where a controller could load it: at
//! the reload asked for ahead of the move, and between the pack's move and the
//! last write of the routes. The package's check provides `gc`; a run
//! elsewhere without it says it was skipped.
//!
//! Everything but `gc`'s reading of a city is stood in for: the forge, the
//! profile's switch, the store, the reload, and the other checks.

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use support::{Harness, Supervisor, stand_in};

/// Every routed agent runs on Claude, and the workspace on Codex, so that an
/// agent the routes miss shows.
const TABLE: &str = concat!(
    include_str!("fixtures/close/capacity.toml"),
    "[launch]\nprovider = \"claude\"\n"
);
const WORKSPACE: &str =
    "[workspace]\nprovider = \"codex\"\n\n[providers.codex]\nbase = \"builtin:codex\"\n";

/// The real `gc`, or `None` where there is none to compose a city with.
fn real_gc() -> Option<PathBuf> {
    let found = std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join("gc"))
        .find(|path| path.is_file());
    if found.is_none() {
        assert!(
            std::env::var_os("NIX_BUILD_TOP").is_none(),
            "the package's check has no gc to compose a city with"
        );
        eprintln!("skipped: no gc on PATH to compose a city with");
    }
    found
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Make `dir` a pack with these agents.
fn pack(dir: &Path, agents: &[&str]) {
    write(
        &dir.join("pack.toml"),
        "[pack]\nname = \"weforge-method\"\nschema = 2\n",
    );
    let _ = fs::remove_dir_all(dir.join("agents"));
    for name in agents {
        let agent = dir.join("agents").join(name);
        write(&agent.join("agent.toml"), "scope = \"city\"\n");
        write(&agent.join("prompt.template.md"), name);
    }
}

fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// A city with a Mayor of its own beside the pack's agents.
struct City {
    h: Harness,
    root: PathBuf,
    path: PathBuf,
    fragment: PathBuf,
    gc: PathBuf,
    /// Says the city is ready, at the `GC_HOME` every program is given.
    supervisor: Supervisor,
}

impl City {
    /// A city that imports the pack by `import` and includes the routes as
    /// `include`, from the table's directory `dir`.
    fn new(gc: PathBuf, dir: &str, include: &str, import: impl Fn(&Path) -> String) -> City {
        let h = Harness::new();
        let root = h.root.path().canonicalize().unwrap();
        let path = root.join("city");
        for dir in ["home", "proc"] {
            fs::create_dir(root.join(dir)).unwrap();
        }
        let supervisor = Supervisor::new(&root);
        let city = City {
            fragment: path.join(include),
            h,
            root,
            path,
            gc,
            supervisor,
        };
        city.gc_stand_in(&city.h.bin.join("gc"));
        // `observe <point>` keeps the first load of the city at each point.
        let (gc, at) = (city.gc.display(), city.root.display());
        stand_in(
            &city.root.join("observe"),
            &format!(
                "unset GIT_DIR GIT_INDEX_FILE\ncd '{at}'\n[ -e $1.err ] || \
                 '{gc}' --city city config show --json >$1.json 2>$1.err || rm $1.json\n"
            ),
        );
        pack(&city.path, &["mayor"]);
        write(
            &city.path.join("pack.toml"),
            &format!(
                "[pack]\nname = \"city\"\nschema = 2\n\n[imports.weforge-method]\n{}",
                import(&city.root)
            ),
        );
        write(
            &city.path.join(".gc/site.toml"),
            "workspace_name = \"city\"\n",
        );
        write(
            &city.path.join("capacity.toml"),
            &TABLE.replace("dir = \"state\"", &format!("dir = \"{dir}\"")),
        );
        write(
            &city.path.join("city.toml"),
            &format!("include = [\"{}\"]\n\n{WORKSPACE}", city.fragment.display()),
        );
        // The providers, without which a city no `apply` has written yet does
        // not load.
        write(
            &city.fragment,
            "[providers.claude]\nbase = \"builtin:claude\"\n",
        );
        city
    }

    /// `gc` as the programs call it: the real one for what composes the city,
    /// and a reload or a read of a store answered only where the city loads.
    fn gc_stand_in(&self, at: &Path) {
        let (gc, root) = (self.gc.display(), self.root.display());
        stand_in(
            at,
            &format!(
                r#"case "$3" in
reload | bd)
    [ "$3" = bd ] || '{root}/observe' reload
    '{gc}' --city "$2" config show >/dev/null 2>&1 || {{ echo 'parsing city.toml' >&2; exit 1; }}
    if [ "$4" = list ]; then echo '[]'; else echo '{{}}'; fi ;;
lint | doctor | mail) ;;
rig) echo '{{"rigs":[]}}' ;;
*) exec '{gc}' "$@" ;;
esac
"#
            ),
        );
    }

    /// Run `program` with the stand-ins ahead of the built programs, and no
    /// city, store or supervisor of the machine's in reach.
    fn run(&self, program: &str, args: &[&str]) -> Output {
        let built = Path::new(env!("CARGO_BIN_EXE_weforge-pin"))
            .parent()
            .unwrap();
        let path = format!(
            "{}:{}:{}",
            self.h.bin.display(),
            built.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        Command::new(program)
            .args(args)
            .env_clear()
            .envs(self.h.env())
            .env("PATH", path)
            .env("HOME", self.root.join("home"))
            .env("GC_HOME", &self.supervisor.home)
            .env("WEFORGE_PIN_INSTALLED_FORGE", self.root.join("installed"))
            .env("WEFORGE_PIN_PROC", self.root.join("proc"))
            .env_remove("XDG_STATE_HOME")
            .current_dir(&self.root)
            .output()
            .unwrap()
    }

    fn succeeds(&self, program: &str, args: &[&str]) -> String {
        let output = self.run(program, args);
        assert!(
            output.status.success(),
            "{program} {args:?}: {}",
            said(&output)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    /// Write the routes of the pack the city has, before any move.
    fn apply(&self) {
        let city = self.path.display().to_string();
        let policy = env!("CARGO_BIN_EXE_weforge-policy");
        self.succeeds(policy, &["apply", "--city", &city]);
        for kind in ["json", "err"] {
            fs::remove_file(self.root.join("reload").with_extension(kind)).unwrap();
        }
    }

    /// The names of the agents the city loaded at `point`, each on its route,
    /// or `None` where gc refused an entry for an agent it lacks.
    fn loaded(&self, point: &str) -> Option<Vec<String>> {
        let read = |kind| fs::read_to_string(self.root.join(point).with_extension(kind));
        let Ok(config) = read("json") else {
            let refusal = read("err").expect(point);
            assert!(
                refusal.contains("not found in merged config"),
                "the load at {point} failed otherwise: {refusal}"
            );
            return None;
        };
        let config: Value = serde_json::from_str(&config).unwrap();
        let mut names = Vec::new();
        for agent in config["config"]["Agents"].as_array().unwrap() {
            // The providers' own agents have no prompt.
            if agent["PromptTemplate"].as_str().is_none_or(str::is_empty) {
                continue;
            }
            let name = agent["Name"].as_str().unwrap().to_owned();
            assert_eq!(agent["Provider"], "claude", "{name} at {point}");
            let model = agent["OptionDefaults"]["model"].as_str();
            assert!(model.is_some_and(|model| !model.is_empty()), "{name}");
            names.push(name);
        }
        names.sort();
        Some(names)
    }

    /// The city as the move left it: the new routes alone, every agent on one.
    fn ends_with(&self, names: &[&str]) {
        let fragment = fs::read_to_string(&self.fragment).unwrap();
        assert!(!fragment.contains("Led in ahead"), "{fragment}");
        self.succeeds(&self.root.join("observe").display().to_string(), &["end"]);
        assert_eq!(self.loaded("end").unwrap(), names);
    }

    fn git(&self, dir: &str, args: &[&str]) -> String {
        let dir = self.root.join(dir).display().to_string();
        self.succeeds("git", &[&["-C", dir.as_str()], args].concat())
    }

    fn commit(&self, dir: &str) -> String {
        self.git(dir, &["add", "-A"]);
        self.git(dir, &["commit", "-q", "-m", "c"]);
        self.git(dir, &["rev-parse", "HEAD"])
    }
}

/// A city pinned to the pack's first commit, whose routes are applied, and the
/// pack's checkout at its second, which adds an agent of the name of the
/// city's own Mayor: it takes the old routes' patch of the bare name.
fn pinned(gc: PathBuf) -> City {
    let source = |root: &Path| format!("source = \"file://{}/pack\"\n", root.display());
    let dir = ".gc/weforge-capacity";
    let city = City::new(gc, dir, &format!("{dir}/routes.toml"), source);
    pack(&city.root.join("pack"), &["liaison"]);
    for dir in ["pack", "city"] {
        city.git(dir, &["init", "-q", "-b", "main"]);
        city.git(dir, &["config", "user.name", "Lead Test"]);
        city.git(dir, &["config", "user.email", "lead@test"]);
    }
    let first = city.commit("pack");
    let pack_toml = city.path.join("pack.toml");
    let import = fs::read_to_string(&pack_toml).unwrap();
    write(&pack_toml, &format!("{import}version = \"sha:{first}\"\n"));
    write(&city.path.join(".gitignore"), ".gc/\n");
    let at = city.path.display().to_string();
    city.succeeds("gc", &["--city", &at, "import", "install"]);
    city.commit("city");
    city.apply();

    pack(&city.root.join("pack"), &["liaison", "mayor"]);
    let head = city.commit("pack");
    let root = city.root.display();
    stand_in(
        &city.root.join("installed"),
        &format!("echo 'weforge-forge {head}'\n"),
    );
    stand_in(
        &city.h.bin.join("weforge-forge"),
        &format!(
            r#"case "$3" in
default-branch) printf '{{"branch":"main","head":"%s"}}' "$(git -C "$2" rev-parse main)" ;;
propose) echo "$5" >'{root}/proposed'; echo '{{"id":"p1"}}' ;;
merge) printf '{{"merged_commit":"%s"}}' "$(cat '{root}/proposed')" ;;
esac
"#
        ),
    );
    // The pack moves in the running city by this merge.
    stand_in(
        &city.path.join(".git/hooks/post-merge"),
        &format!("exec '{root}/observe' moved\n"),
    );
    city
}

fn pin(city: &City) -> Output {
    let at = city.path.display().to_string();
    city.run(env!("CARGO_BIN_EXE_weforge-pin"), &["--city", &at])
}

#[test]
fn a_pins_move_that_adds_an_agent_never_loads_it_or_its_namesake_unrouted() {
    let Some(gc) = real_gc() else { return };
    let city = pinned(gc);

    let output = pin(&city);

    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    // Ahead of the move the old pack lacks the new agent and is refused.
    assert_eq!(city.loaded("reload"), None);
    assert_eq!(city.loaded("moved").unwrap(), ["liaison", "mayor", "mayor"]);
    city.ends_with(&["liaison", "mayor", "mayor"]);
}

#[test]
fn a_pins_move_on_whose_routes_apply_would_fail_moves_nothing() {
    let Some(gc) = real_gc() else { return };
    let city = pinned(gc);
    // A declaration of the city's own, ahead of the fragment's, keeps Gas City
    // from the fragment's launch default.
    let city_toml = city.path.join("city.toml");
    let text = fs::read_to_string(&city_toml).unwrap();
    write(
        &city_toml,
        &format!("{text}\n[providers.claude]\nbase = \"builtin:claude\"\n"),
    );
    let head = city.commit("city");
    let fragment = fs::read_to_string(&city.fragment).unwrap();

    let output = pin(&city);

    let said = said(&output);
    assert!(said.contains("failed: routes at"), "{said}");
    assert_eq!(city.git("city", &["rev-parse", "HEAD"]), head);
    assert_eq!(fs::read_to_string(&city.fragment).unwrap(), fragment);
    assert!(!city.root.join("reload.err").exists());
}

/// A city of a factory whose pack has the agents `old`, and the built factory
/// whose pack has `new`.
fn factories(gc: PathBuf, old: &[&str], new: &[&str]) -> (City, String) {
    let city = City::new(gc, "state", "routes.toml", |_| {
        "source = \"./factory/packs/weforge-method\"\n".to_owned()
    });
    let factory = |name: &str, revision: &str, agents: &[&str]| {
        let dir = city.root.join(name);
        write(
            &dir.join("share/weforge-factory/release.toml"),
            &format!("version = \"0.1.0\"\nrevision = \"{revision}\"\n"),
        );
        pack(&dir.join("packs/weforge-method"), agents);
        fs::create_dir(dir.join("bin")).unwrap();
        city.gc_stand_in(&dir.join("bin/gc"));
        stand_in(&dir.join("bin/weforge-settings"), "");
        dir
    };
    let installed = factory("installed-factory", &"1".repeat(40), old);
    let candidate = factory("candidate-factory", &"2".repeat(40), new);

    let profile = city
        .root
        .join("home/.local/state/nix/profiles/weforge-factory");
    fs::create_dir_all(profile.parent().unwrap()).unwrap();
    symlink(&installed, profile.with_file_name("weforge-factory-1-link")).unwrap();
    symlink("weforge-factory-1-link", &profile).unwrap();
    symlink(&profile, city.path.join("factory")).unwrap();
    // The pack moves in the running city by the profile's switch.
    let root = city.root.display();
    stand_in(
        &city.h.bin.join("nix-env"),
        &format!(
            "[ \"$3\" = --set ] || exit 0\n\
             if [ -e '{root}/kill' ]; then rm '{root}/kill'; kill -9 $PPID; exit 0; fi\n\
             ln -sfn \"$4\" \"$2\"; '{root}/observe' moved\n"
        ),
    );
    for tool in ["nix-store", "flock", "systemctl"] {
        stand_in(&city.h.bin.join(tool), "");
    }
    write(
        &city.supervisor.home.join("cities.toml"),
        &format!("[[cities]]\nname = \"city\"\npath = \"{root}/city\"\n"),
    );
    city.apply();
    (city, candidate.display().to_string())
}

fn upgrade(city: &City, target: &str) -> Output {
    city.run(env!("CARGO_BIN_EXE_weforge-upgrade"), &[target])
}

#[test]
fn an_upgrade_that_adds_an_agent_never_loads_it_or_its_namesake_unrouted() {
    let Some(gc) = real_gc() else { return };
    let (city, target) = factories(gc, &["liaison"], &["liaison", "mayor"]);

    let output = upgrade(&city, &target);

    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    assert_eq!(city.loaded("reload"), None);
    assert_eq!(city.loaded("moved").unwrap(), ["liaison", "mayor", "mayor"]);
    city.ends_with(&["liaison", "mayor", "mayor"]);
}

/// The checks ahead of a move refuse a pack that drops a routed agent, and
/// they are stood in for here: the switch itself holds for one too.
#[test]
fn a_switch_that_drops_an_agent_keeps_it_routed_until_it() {
    let Some(gc) = real_gc() else { return };
    let (city, target) = factories(gc, &["liaison", "scribe"], &["liaison"]);

    let output = upgrade(&city, &target);

    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    assert_eq!(
        city.loaded("reload").unwrap(),
        ["liaison", "mayor", "scribe"]
    );
    // Until the new routes stand alone, the entry of the agent dropped refuses
    // the load.
    assert_eq!(city.loaded("moved"), None);
    city.ends_with(&["liaison", "mayor"]);
}

#[test]
fn an_upgrade_killed_before_its_switch_is_mended_by_the_next_run() {
    let Some(gc) = real_gc() else { return };
    let (city, target) = factories(gc, &["liaison"], &["liaison", "scribe"]);
    write(&city.root.join("kill"), "");
    assert!(!upgrade(&city, &target).status.success());
    // The routes led in name an agent the installed pack lacks, so the city
    // does not load, and neither does a read of its store.
    assert_eq!(city.loaded("reload"), None);

    let output = upgrade(&city, &target);

    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    assert!(said(&output).contains("mending: the routes of city"));
    city.ends_with(&["liaison", "mayor", "scribe"]);
}
