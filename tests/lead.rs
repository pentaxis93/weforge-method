//! No load of a city resolves an agent against a new pack by the old routes.
//! `weforge-pin` moves a pack under a city that the real `gc` composes, and the city is loaded where a controller could load it: at
//! the reload asked for ahead of the move, and between the pack's move and the
//! last write of the routes. The package's check provides `gc`; a run
//! elsewhere without it says it was skipped.
//!
//! Everything but `gc`'s reading of a city is stood in for: the forge, the
//! store, the reload, and the other checks.

mod support;

use std::fs;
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
    /// A city that imports the pack by `import` and includes the routes from
    /// the table's directory `dir`.
    fn new(gc: PathBuf, dir: &str, import: impl Fn(&Path) -> String) -> City {
        let h = Harness::new();
        let root = h.root.path().canonicalize().unwrap();
        let path = root.join("city");
        for dir in ["home", "proc"] {
            fs::create_dir(root.join(dir)).unwrap();
        }
        let supervisor = Supervisor::new(&root);
        let city = City {
            fragment: path.join(dir).join("routes.toml"),
            h,
            root,
            path,
            gc,
            supervisor,
        };
        city.gc_stand_in(&city.h.bin.join("gc"));
        // `observe <point>` keeps the first load of the city at each point, and
        // kills the mover there where the file `kill` names the point. The
        // reload `weforge-policy` asks for is the point `apply`.
        let (gc, at) = (city.gc.display(), city.root.display());
        stand_in(
            &city.root.join("observe"),
            &format!(
                r#"unset GIT_DIR GIT_INDEX_FILE
cd '{at}'
at=$1 mover= p=$$
while [ "$p" -gt 1 ] && [ -z "$mover" ]; do
    case $(cat /proc/$p/comm) in
    weforge-policy) at=apply ;;
    weforge-pin) mover=$p ;;
    esac
    read -r _ _ _ p _ </proc/$p/stat
done
[ -e $at.err ] || '{gc}' --city city config show --json >$at.json 2>$at.err || rm $at.json
if [ "$at" = reload ] && [ -f dirty-on-reload ]; then mv dirty-on-reload city/models.toml; fi
if [ -n "$mover" ] && [ "$(cat kill 2>/dev/null)" = $at ]; then rm kill; kill -9 $mover; fi
"#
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
    if [ "$3 $4" = 'bd create' ]; then printf '%s\n' "$@" >'{root}/pin-task'; fi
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
        self.forget();
    }

    /// Forget every load kept so far.
    fn forget(&self) {
        for point in ["reload", "moved", "apply", "end"] {
            for kind in ["json", "err"] {
                let _ = fs::remove_file(self.root.join(point).with_extension(kind));
            }
        }
    }

    /// What the city loads now, as [`City::loaded`] gives it.
    fn loads(&self) -> Option<Vec<String>> {
        self.forget();
        self.succeeds(&self.root.join("observe").display().to_string(), &["end"]);
        self.loaded("end")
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
        assert_eq!(self.loads().unwrap(), names);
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
    let city = City::new(gc, dir, source);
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
state) echo '{{"status":"open","ci":"none"}}' ;;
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

fn pinned_models(gc: PathBuf) -> City {
    let city = pinned(gc);
    let fragment = city.path.join(".gc/weforge-models/in-force.toml");
    write(&fragment, "");
    write(
        &city.path.join("city.toml"),
        &format!(
            "include = [{:?}]\n[workspace]\nprovider = \"codex\"\n",
            fragment
        ),
    );
    write(
        &city.path.join("models.toml"),
        r#"
effort = "high"
[models.claude]
middleweight = "sonnet"
heavyweight = "opus"
[models.codex]
middleweight = "terra"
heavyweight = "sol"
[start]
tier = "heavyweight"
on = "claude"
[kinds.implement]
tier = "middleweight"
on = "claude"
roles = ["weforge-method.worker"]
why = "Build from a plan."
[kinds.review]
tier = "heavyweight"
on = "codex"
why = "Review by another maker."
"#,
    );
    for program in ["agy", "codex"] {
        stand_in(&city.h.bin.join(program), "exit 1\n");
    }
    let models = env!("CARGO_BIN_EXE_weforge-models");
    let at = city.path.display().to_string();
    city.succeeds(models, &["--city", &at, "refresh"]);
    assert!(
        fs::read_to_string(&fragment)
            .unwrap()
            .contains("weforge-method.liaison")
    );
    city.commit("city");
    city.forget();

    pack(&city.root.join("pack"), &["worker"]);
    let head = city.commit("pack");
    stand_in(
        &city.root.join("installed"),
        &format!("echo 'weforge-forge {head}'\n"),
    );
    city
}

#[test]
fn a_pin_with_models_in_force_can_retire_a_role_and_refresh_the_next_pack() {
    let Some(gc) = real_gc() else { return };
    let city = pinned_models(gc);
    let fragment = city.path.join(".gc/weforge-models/in-force.toml");
    let head = city.git("pack", &["rev-parse", "HEAD"]);
    std::os::unix::fs::symlink(&city.path, city.root.join("linked-city")).unwrap();
    let output = city.run(
        env!("CARGO_BIN_EXE_weforge-pin"),
        &["--city", "linked-city"],
    );

    assert!(
        output.status.success() && said(&output).contains("moved: pin"),
        "{}\n{}",
        said(&output),
        fs::read_to_string(city.root.join("pin-task")).unwrap_or_default()
    );
    let during: Value =
        serde_json::from_slice(&fs::read(city.root.join("moved.json")).unwrap()).unwrap();
    let worker = during["config"]["Agents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|agent| agent["Name"] == "worker")
        .unwrap();
    let provider = worker["Provider"].as_str().filter(|name| !name.is_empty());
    assert_eq!(
        provider.or(during["config"]["Workspace"]["Provider"].as_str()),
        Some("codex")
    );
    let after = fs::read_to_string(&fragment).unwrap();
    assert!(!after.contains("weforge-method.liaison"));
    assert!(after.contains("weforge-method.worker"));
    assert!(
        city.git("city", &["show", "HEAD:pack.toml"])
            .contains(&head)
    );
    assert!(
        !fs::read_to_string(&city.fragment)
            .unwrap()
            .contains("worker")
    );
}

#[test]
fn a_model_pin_restores_last_good_lines_on_failure_and_can_resume_after_pruning() {
    let Some(gc) = real_gc() else { return };
    let city = pinned_models(gc);
    let fragment = city.path.join(".gc/weforge-models/in-force.toml");
    let before = fs::read_to_string(&fragment).unwrap();
    let original = fs::read_to_string(city.path.join("models.toml")).unwrap();
    let old = city.git("city", &["rev-parse", "HEAD"]);
    write(&city.root.join("dirty-on-reload"), "effort =");

    let output = pin(&city);
    assert_eq!(output.status.code(), Some(1), "{}", said(&output));
    assert!(
        said(&output).contains("cannot move to"),
        "{}",
        said(&output)
    );
    assert_eq!(city.git("city", &["rev-parse", "HEAD"]), old);
    assert_eq!(fs::read_to_string(&fragment).unwrap(), before);

    write(&city.path.join("models.toml"), &original);
    fs::remove_dir_all(city.supervisor.home.join("cache")).unwrap();
    // Pruning keeps the running pack and can remove a candidate whose
    // scratch city has already been removed.
    let running = city.path.display().to_string();
    city.succeeds("gc", &["--city", &running, "import", "install"]);
    let output = pin(&city);
    assert!(output.status.success(), "{}", said(&output));
    assert!(
        said(&output).contains("moved: resumed"),
        "{}",
        said(&output)
    );
    let after = fs::read_to_string(&fragment).unwrap();
    assert!(!after.contains("weforge-method.liaison"));
    assert!(after.contains("weforge-method.worker"));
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

/// Kill the mover at `point`, and say what the city loads after it.
fn killed(city: &City, point: &str, run: impl Fn() -> Output) -> Option<Vec<String>> {
    write(&city.root.join("kill"), point);
    let output = run();
    assert_eq!(output.status.code(), None, "{point}: {}", said(&output));
    city.loads()
}

/// A mover killed at each step leaves a city that loads right or is refused,
/// and the next run ends its move.
#[test]
fn a_move_killed_at_any_step_is_ended_by_the_next_run() {
    let Some(gc) = real_gc() else { return };
    // Before the pack moves it lacks the agent the routes led in name.
    for (point, loads) in [("reload", false), ("moved", true), ("apply", true)] {
        let city = pinned(gc.clone());
        let all = ["liaison", "mayor", "mayor"];
        let left = killed(&city, point, || pin(&city));
        assert_eq!(left.is_some(), loads, "{point}");
        let output = pin(&city);
        assert_eq!(output.status.code(), Some(0), "{point}: {}", said(&output));
        city.ends_with(&all);
    }
}

/// The next run may not be able to move the pack: the city then has the routes
/// of the pack it still runs.
#[test]
fn a_pin_killed_before_its_move_leaves_a_city_that_loads_where_the_next_cannot_move() {
    let Some(gc) = real_gc() else { return };
    let city = pinned(gc);
    assert_eq!(killed(&city, "reload", || pin(&city)), None);
    // A change of the city's own keeps its checkout from the merge.
    let lock = city.path.join("packs.lock");
    let text = fs::read_to_string(&lock).unwrap();
    write(&lock, &format!("{text}\n# held\n"));

    let output = pin(&city);

    let said = said(&output);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.contains("cannot move to"), "{said}");
    city.ends_with(&["liaison", "mayor"]);
}
