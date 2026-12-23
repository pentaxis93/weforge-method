//! No load of a city resolves an agent against a new pack by the old routes.
//! `weforge-pin` and `weforge-upgrade` move a pack under a city that the real
//! `gc` composes, and the city is loaded at each point of the move at which a
//! controller could load it: between the two writes, the pack's and the
//! routes', and when the controller answers the reload asked for ahead of the
//! pack's. The package's check provides `gc`; a run elsewhere without it says
//! it was skipped.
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

/// What the city's own policy gives an agent that runs on Claude.
const TABLE: &str = r#"dir = "DIR"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"

[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "high" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
codex = { id = "gpt-6.1-terra", name = "Terra", effort = "high" }

[policy]
speed = "standard"
second = "none"

[launch]
provider = "claude"

[kinds.design]
tier = "heavyweight"
[kinds.critique]
tier = "heavyweight"
[kinds.plan]
tier = "heavyweight"
[kinds.orchestrate]
tier = "heavyweight"
provider = "claude"
roles = ["mayor", "weforge-method.liaison"]
"#;

/// The city's workspace provider is Codex, so that an agent the routes miss
/// shows: every routed agent runs on Claude.
const WORKSPACE: &str = "[workspace]\nprovider = \"codex\"\n";

/// The fragment of a city no `apply` has written yet: its providers, without
/// which it does not load.
const PROVIDERS: &str = "[providers.claude]\nbase = \"builtin:claude\"\n\
                         [providers.codex]\nbase = \"builtin:codex\"\n";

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

fn agent(dir: &Path, name: &str) {
    write(
        &dir.join("agents").join(name).join("agent.toml"),
        "scope = \"city\"\n",
    );
    write(
        &dir.join("agents").join(name).join("prompt.template.md"),
        name,
    );
}

/// The pack's `pack.toml` and its agents.
fn pack(dir: &Path, agents: &[&str]) {
    write(
        &dir.join("pack.toml"),
        "[pack]\nname = \"weforge-method\"\nschema = 2\n",
    );
    let _ = fs::remove_dir_all(dir.join("agents"));
    for name in agents {
        agent(dir, name);
    }
}

/// What a load gave: each agent's name, provider and model, or gc's refusal.
type Load = Result<Vec<(String, String, String)>, String>;

struct City {
    h: Harness,
    root: PathBuf,
    path: PathBuf,
    gc: PathBuf,
    /// Says the city is ready, at the `GC_HOME` every program is given.
    supervisor: Supervisor,
}

impl City {
    fn new(gc: PathBuf) -> City {
        let h = Harness::new();
        let root = h.root.path().canonicalize().unwrap();
        let path = root.join("city");
        fs::create_dir_all(root.join("home")).unwrap();
        fs::create_dir_all(root.join("loads")).unwrap();
        fs::create_dir_all(root.join("proc")).unwrap();
        let supervisor = Supervisor::new(&root);
        let city = City {
            h,
            root,
            path,
            gc,
            supervisor,
        };
        city.gc_stand_in(&city.h.bin.join("gc"));
        city.observer();
        agent(&city.path, "mayor");
        write(
            &city.path.join(".gc/site.toml"),
            "workspace_name = \"city\"\n",
        );
        city
    }

    /// `gc` as the programs call it: the real one for what composes the city,
    /// and a reload answered as a controller would, by loading the city.
    fn gc_stand_in(&self, at: &Path) {
        let (gc, root) = (self.gc.display(), self.root.display());
        stand_in(
            at,
            &format!(
                r#"#!/bin/sh
case "$3" in
reload)
    '{root}/observe' reload
    if ! said=$('{gc}' --city "$2" config show --json 2>&1); then
        printf 'parsing city.toml: %s\n' "$said" >&2
        exit 1
    fi ;;
lint | doctor | mail) ;;
# gc reads a store only in a city it can load.
bd)
    '{gc}' --city "$2" config show --json >/dev/null 2>&1 || {{ echo 'gc bd: loading config' >&2; exit 1; }}
    if [ "$4" = list ]; then echo '[]'; else echo '{{}}'; fi ;;
rig) echo '{{"rigs":[]}}' ;;
*) exec '{gc}' "$@" ;;
esac
"#
            ),
        );
    }

    /// `observe <label>` loads the city as a controller would and keeps what
    /// it got.
    fn observer(&self) {
        let (gc, root, city) = (self.gc.display(), self.root.display(), self.path.display());
        stand_in(
            &self.root.join("observe"),
            &format!(
                r#"#!/bin/sh
unset GIT_DIR GIT_INDEX_FILE
n=$(ls '{root}/loads' | grep -c 'status$')
at='{root}/loads/'$((100 + n))-$1
'{gc}' --city '{city}' config show --json >"$at.json" 2>"$at.err"
echo $? >"$at.status"
"#
            ),
        );
    }

    /// The command with the stand-ins ahead of the built programs, and no
    /// city, store or supervisor of the machine's in reach.
    fn command(&self, program: &str) -> Command {
        let built = Path::new(env!("CARGO_BIN_EXE_weforge-pin"))
            .parent()
            .unwrap();
        let path = format!(
            "{}:{}:{}",
            self.h.bin.display(),
            built.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new(program);
        command
            .env_clear()
            .envs(self.h.env())
            .env("PATH", path)
            .env("HOME", self.root.join("home"))
            .env("GC_HOME", &self.supervisor.home)
            .env_remove("XDG_STATE_HOME")
            .current_dir(&self.root);
        command
    }

    fn run(&self, program: &str, args: &[&str]) -> Output {
        self.command(program).args(args).output().unwrap()
    }

    fn succeeds(&self, program: &str, args: &[&str]) -> String {
        let output = self.run(program, args);
        assert!(
            output.status.success(),
            "{program} {args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    /// The fragment the city last applied, before any move: `apply` writes it.
    fn apply(&self, fragment: &Path) -> Output {
        write(fragment, PROVIDERS);
        let city = self.path.display().to_string();
        self.run(
            env!("CARGO_BIN_EXE_weforge-policy"),
            &["apply", "--city", &city],
        )
    }

    /// The loads observed since [`City::forget`], in order, each by the label
    /// of the point it was made at.
    fn loads(&self) -> Vec<(String, Load)> {
        let mut files: Vec<PathBuf> = fs::read_dir(self.root.join("loads"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|kind| kind == "status"))
            .collect();
        files.sort();
        files
            .iter()
            .map(|status| {
                let stem = status.file_stem().unwrap().to_string_lossy();
                let label = stem.split_once('-').unwrap().1.to_string();
                let read = |kind: &str| fs::read_to_string(status.with_extension(kind)).unwrap();
                let load = if read("status").trim() == "0" {
                    Ok(agents(&read("json")))
                } else {
                    Err(read("err"))
                };
                (label, load)
            })
            .collect()
    }

    fn forget(&self) {
        fs::remove_dir_all(self.root.join("loads")).unwrap();
        fs::create_dir(self.root.join("loads")).unwrap();
    }
}

/// The agents of a load that are a pack's or the city's own, with what each
/// runs on. The providers' own agents are left out.
fn agents(json: &str) -> Vec<(String, String, String)> {
    let config: Value = serde_json::from_str(json).unwrap();
    config["config"]["Agents"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|agent| {
            !agent["PromptTemplate"]
                .as_str()
                .unwrap_or_default()
                .is_empty()
        })
        .map(|agent| {
            let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
            (
                text(&agent["Name"]),
                text(&agent["Provider"]),
                text(&agent["OptionDefaults"]["model"]),
            )
        })
        .collect()
}

/// Every load either failed on an agent it lacks, or gave every agent its
/// route. A load that is neither is the city running an agent unrouted.
fn every_load_is_whole_or_refused(city: &City) {
    let loads = city.loads();
    assert!(!loads.is_empty(), "the city was not loaded during the move");
    for (at, load) in &loads {
        match load {
            Ok(agents) => {
                for (name, provider, model) in agents {
                    assert!(
                        provider == "claude" && !model.is_empty(),
                        "the load at {at} runs {name} on provider {provider:?}, model {model:?}: \
                         {agents:?}"
                    );
                }
            }
            Err(refusal) => assert!(
                refusal.contains("not found in merged config"),
                "the load at {at} failed otherwise: {refusal}"
            ),
        }
    }
}

/// The names of the load at the last point of `label`, sorted.
fn names(city: &City, label: &str) -> Option<Vec<String>> {
    let loads = city.loads();
    let (_, load) = loads.iter().rev().find(|(at, _)| at == label)?;
    let mut names: Vec<String> = load.as_ref().ok()?.iter().map(|a| a.0.clone()).collect();
    names.sort();
    Some(names)
}

/// A city pinned to the pack at its first commit, whose routes are applied,
/// and the pack's checkout at its second.
struct Pinned {
    city: City,
    fragment: PathBuf,
    before: String,
}

impl Pinned {
    fn new(gc: PathBuf, old: &[&str], new: &[&str]) -> Pinned {
        let city = City::new(gc);
        let checkout = city.root.join("weforge-method");
        let commit = |dir: &Path| {
            city.succeeds("git", &["-C", &dir.display().to_string(), "add", "-A"]);
            city.succeeds(
                "git",
                &["-C", &dir.display().to_string(), "commit", "-q", "-m", "c"],
            );
            city.succeeds(
                "git",
                &["-C", &dir.display().to_string(), "rev-parse", "HEAD"],
            )
        };
        let init = |dir: &Path| {
            fs::create_dir_all(dir).unwrap();
            let at = dir.display().to_string();
            city.succeeds("git", &["-C", &at, "init", "-q", "-b", "main"]);
            city.succeeds("git", &["-C", &at, "config", "user.name", "Lead Test"]);
            city.succeeds("git", &["-C", &at, "config", "user.email", "lead@test"]);
        };
        init(&checkout);
        pack(&checkout, old);
        let first = commit(&checkout);

        let dir = city.path.join(".gc/weforge-capacity");
        let fragment = dir.join("routes.toml");
        write(
            &city.path.join("capacity.toml"),
            &TABLE.replace("DIR", &dir.display().to_string()),
        );
        write(
            &city.path.join("city.toml"),
            &format!("include = [\"{}\"]\n\n{WORKSPACE}", fragment.display()),
        );
        write(
            &city.path.join("pack.toml"),
            &format!(
                "[pack]\nname = \"city\"\nschema = 2\n\n[imports.weforge-method]\n\
                 source = \"file://{}\"\nversion = \"sha:{first}\"\n",
                checkout.display()
            ),
        );
        write(&city.path.join(".gitignore"), ".gc/\n");
        write(&fragment, PROVIDERS);
        let at = city.path.display().to_string();
        city.succeeds("gc", &["--city", &at, "import", "install"]);
        init(&city.path);
        let before = commit(&city.path);
        let applied = city.apply(&fragment);
        assert!(
            applied.status.success(),
            "apply: {}",
            String::from_utf8_lossy(&applied.stderr)
        );

        pack(&checkout, new);
        let head = commit(&checkout);
        stand_in(
            &city.root.join("installed"),
            &format!("#!/bin/sh\necho 'weforge-forge {head}'\n"),
        );
        let root = city.root.display();
        stand_in(
            &city.h.bin.join("weforge-forge"),
            &format!(
                r#"#!/bin/sh
case "$3" in
default-branch) printf '{{"branch":"main","head":"%s"}}' "$(git -C "$2" rev-parse main)" ;;
propose) echo "$5" >'{root}/proposed'; echo '{{"id":"p1"}}' ;;
merge) printf '{{"merged_commit":"%s"}}' "$(cat '{root}/proposed')" ;;
esac
"#
            ),
        );
        // The pack moves in the running city by this merge, and the routes are
        // settled after it.
        let hook = city.path.join(".git/hooks/post-merge");
        stand_in(&hook, &format!("#!/bin/sh\nexec '{root}/observe' moved\n"));
        city.forget();
        Pinned {
            city,
            fragment,
            before,
        }
    }

    fn pin(&self) -> Output {
        self.city
            .command(env!("CARGO_BIN_EXE_weforge-pin"))
            .args(["--city", &self.city.path.display().to_string()])
            .env(
                "WEFORGE_PIN_INSTALLED_FORGE",
                self.city.root.join("installed"),
            )
            .env("WEFORGE_PIN_PROC", self.city.root.join("proc"))
            .output()
            .unwrap()
    }

    fn head(&self) -> String {
        let at = self.city.path.display().to_string();
        self.city.succeeds("git", &["-C", &at, "rev-parse", "HEAD"])
    }
}

fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn a_pins_move_that_adds_an_agent_never_loads_it_or_its_namesake_unrouted() {
    let Some(gc) = real_gc() else { return };
    // The pack brings an agent of the city's own Mayor's name, which takes the
    // old routes' patch of the bare name.
    let p = Pinned::new(gc, &["liaison"], &["liaison", "mayor"]);

    let output = p.pin();

    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    every_load_is_whole_or_refused(&p.city);
    assert_eq!(
        names(&p.city, "moved").unwrap(),
        ["liaison", "mayor", "mayor"]
    );
    // The routes are left as the new pack's alone.
    let fragment = fs::read_to_string(&p.fragment).unwrap();
    assert!(!fragment.contains("Led in ahead"), "{fragment}");
    assert!(
        said(&output).contains("policy: applied"),
        "{}",
        said(&output)
    );
}

#[test]
fn a_pins_move_on_whose_routes_apply_would_fail_moves_nothing() {
    let Some(gc) = real_gc() else { return };
    let p = Pinned::new(gc, &["liaison"], &["liaison", "mayor"]);
    // A declaration of the city's own, ahead of the fragment's, keeps Gas City
    // from the fragment's launch default.
    let city_toml = p.city.path.join("city.toml");
    let mut text = fs::read_to_string(&city_toml).unwrap();
    text.push_str("\n[providers.claude]\nbase = \"builtin:claude\"\n");
    fs::write(&city_toml, text).unwrap();
    let at = p.city.path.display().to_string();
    p.city
        .succeeds("git", &["-C", &at, "commit", "-q", "-am", "declare"]);
    let (head, fragment) = (p.head(), fs::read_to_string(&p.fragment).unwrap());
    assert_ne!(head, p.before);

    let output = p.pin();

    assert!(
        said(&output).contains("failed: routes at"),
        "{}",
        said(&output)
    );
    assert_eq!(p.head(), head);
    assert_eq!(fs::read_to_string(&p.fragment).unwrap(), fragment);
    assert!(p.city.loads().is_empty());
}

/// Upgrade a city's factory from one whose pack has `old` to one whose pack
/// has `new`, and return the city. Where `killed`, a first run is killed
/// between the write of the routes and the switch.
fn upgraded(gc: PathBuf, old: &[&str], new: &[&str], killed: bool) -> City {
    let city = City::new(gc);
    let store = city.root.join("store");
    let factory = |name: &str, revision: &str, agents: &[&str]| {
        let dir = store.join(name);
        write(
            &dir.join("share/weforge-factory/release.toml"),
            &format!("version = \"0.1.0\"\nrevision = \"{revision}\"\n"),
        );
        pack(&dir.join("packs/weforge-method"), agents);
        fs::create_dir_all(dir.join("bin")).unwrap();
        city.gc_stand_in(&dir.join("bin/gc"));
        stand_in(&dir.join("bin/weforge-settings"), "#!/bin/sh\n");
        dir
    };
    let installed = factory("installed", &"1".repeat(40), old);
    let candidate = factory("candidate", &"2".repeat(40), new);

    let profiles = city.root.join("home/.local/state/nix/profiles");
    let profile = profiles.join("weforge-factory");
    fs::create_dir_all(&profiles).unwrap();
    symlink(&installed, profiles.join("weforge-factory-1-link")).unwrap();
    symlink("weforge-factory-1-link", &profile).unwrap();
    // The pack moves in the running city by the profile's switch.
    let root = city.root.display();
    stand_in(
        &city.h.bin.join("nix-env"),
        &format!(
            "#!/bin/sh\n[ \"$3\" = --set ] || exit 0\n\
             if [ -e '{root}/kill' ]; then rm '{root}/kill'; kill -9 $PPID; exit 0; fi\n\
             ln -sfn \"$4\" \"$2\"; '{root}/observe' moved\n"
        ),
    );
    for tool in ["nix-store", "flock", "systemctl"] {
        stand_in(&city.h.bin.join(tool), "#!/bin/sh\n");
    }

    symlink(&profile, city.path.join("factory")).unwrap();
    write(
        &city.path.join("capacity.toml"),
        &TABLE.replace("DIR", "state"),
    );
    write(
        &city.path.join("city.toml"),
        &format!("include = [\"routes.toml\"]\n\n{WORKSPACE}"),
    );
    write(
        &city.path.join("pack.toml"),
        "[pack]\nname = \"city\"\nschema = 2\n\n[imports.weforge-method]\n\
         source = \"./factory/packs/weforge-method\"\n",
    );
    write(
        &city.root.join("gc-home/cities.toml"),
        &format!(
            "[[cities]]\nname = \"city\"\npath = \"{}\"\n",
            city.path.display()
        ),
    );
    let applied = city.apply(&city.path.join("routes.toml"));
    assert!(
        applied.status.success(),
        "apply: {}",
        String::from_utf8_lossy(&applied.stderr)
    );
    city.forget();

    let target = candidate.display().to_string();
    let upgrade = || city.run(env!("CARGO_BIN_EXE_weforge-upgrade"), &[&target]);
    if killed {
        write(&city.root.join("kill"), "");
        assert!(!upgrade().status.success());
        let at = city.path.display().to_string();
        let load = city.run("gc", &["--city", &at, "config", "show"]);
        assert!(!load.status.success(), "the city loads: {}", said(&load));
    }
    let output = upgrade();

    assert_eq!(output.status.code(), Some(0), "{}", said(&output));
    assert!(said(&output).contains("switched:"), "{}", said(&output));
    assert_eq!(
        said(&output).contains("mending: the routes of city"),
        killed,
        "{}",
        said(&output)
    );
    every_load_is_whole_or_refused(&city);
    let fragment = fs::read_to_string(city.path.join("routes.toml")).unwrap();
    assert!(!fragment.contains("Led in ahead"), "{fragment}");
    city
}

/// Whether the load at the point of `label` first observed was accepted.
fn accepted(city: &City, label: &str) -> bool {
    let loads = city.loads();
    let found = loads.iter().find(|(at, _)| at == label);
    found
        .unwrap_or_else(|| panic!("no load at {label}: {loads:?}"))
        .1
        .is_ok()
}

#[test]
fn an_upgrade_that_adds_an_agent_never_loads_it_or_its_namesake_unrouted() {
    let Some(gc) = real_gc() else { return };

    let city = upgraded(gc, &["liaison"], &["liaison", "mayor"], false);

    // Ahead of the switch the old pack lacks the new agent and is refused.
    assert!(!accepted(&city, "reload"));
    assert!(accepted(&city, "moved"));
    assert_eq!(
        names(&city, "moved").unwrap(),
        ["liaison", "mayor", "mayor"]
    );
}

/// The checks ahead of a move refuse a pack that drops a routed agent, and
/// they are stood in for here: the switch itself holds for one too.
#[test]
fn a_switch_that_drops_an_agent_keeps_it_routed_until_it() {
    let Some(gc) = real_gc() else { return };

    let city = upgraded(gc, &["liaison", "scribe"], &["liaison"], false);

    // Ahead of the switch the old pack loads whole; after it, until the new
    // routes stand alone, the entry of the agent dropped refuses the load.
    assert!(accepted(&city, "reload"));
    assert!(!accepted(&city, "moved"));
    assert_eq!(names(&city, "reload").unwrap(), ["liaison", "mayor"]);
}

#[test]
fn an_upgrade_killed_before_its_switch_is_mended_by_the_next_run() {
    let Some(gc) = real_gc() else { return };

    // The routes led in name an agent the installed pack lacks, so the city
    // does not load, and neither does a read of its store.
    let city = upgraded(gc, &["liaison"], &["liaison", "scribe"], true);

    assert_eq!(
        names(&city, "moved").unwrap(),
        ["liaison", "mayor", "scribe"]
    );
}
