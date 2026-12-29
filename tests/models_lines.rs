//! The table of models and the lines written from it for Gas City. What Gas
//! City says of the city comes from a stand-in `gc`.

use std::collections::{BTreeMap, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};
use weforge_method::models::in_force::{self, Options};
use weforge_method::models::table::Table;

#[path = "support/stand_in.rs"]
mod stand_in;

const TABLE: &str = r#"
effort = "high"
[models.claude]
heavyweight = "opus"
middleweight = "sonnet"
[models.codex]
middleweight = "terra"
heavyweight = "sol"
[models.antigravity]
heavyweight = "gemini-neon-high"
[start]
tier = "heavyweight"
on = "claude"
effort = { codex = "medium" }
[kinds.implement]
tier = "middleweight"
on = "claude"
roles = ["gc.publisher"]
why = "w"
[kinds.review]
tier = "heavyweight"
on = "antigravity"
roles = ["gc.judge"]
why = "w"
[kinds.research]
tier = "middleweight"
why = "Follows the caller's account"
"#;

fn read(text: &str) -> Result<Table, String> {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("models.toml");
    fs::write(&file, text).unwrap();
    Table::read(&file)
}

#[test]
fn a_table_that_breaks_a_rule_is_refused() {
    read(TABLE).unwrap();
    for (from, to, why) in [
        (
            "on = \"claude\"\neffort",
            "on = \"cluade\"\neffort",
            "is no harness",
        ),
        ("effort = \"high\"", "effort = \"hihg\"", "is no effort"),
        ("on = \"antigravity\"", "on = \"claude\"", "one maker"),
        ("\"gc.judge\"", "\"gc.publisher\"", "listed twice"),
        ("why = \"w\"", "why = \" \"", "no reason"),
        (
            "middleweight = \"sonnet\"",
            "",
            "names no middleweight model",
        ),
        (
            "tier = \"middleweight\"\non = \"claude\"",
            "tier = \"middleweight\"",
            "needs on",
        ),
        ("\"sonnet\"", "\"\"", "an empty model"),
        ("[start]", "[starts]", "unknown field"),
    ] {
        let error = read(&TABLE.replacen(from, to, 1)).expect_err(why);
        assert!(error.contains(why), "{why}: {error}");
    }
}

/// An agent of the fixture: its rig, bare name, qualified name and provider,
/// and what it should be written.
type Agent = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Value,
);

fn claude(model: &str) -> Value {
    json!(["claude", {"model": model, "effort": "high"}])
}

fn agents() -> Vec<Agent> {
    vec![
        (
            "r",
            "publisher",
            "r/gc.publisher",
            "codex",
            claude("sonnet"),
        ),
        ("", "planner", "gc.planner", "codex", claude("opus")),
        (
            "r",
            "judge",
            "r/gc.judge",
            "codex",
            json!(["antigravity", {"model": "gemini-neon-high"}]),
        ),
        (
            "r",
            "codex",
            "r/codex",
            "codex",
            json!(["codex", {"model": "sol", "effort": "medium"}]),
        ),
        (
            "r",
            "hand",
            "r/pack.hand",
            "hand",
            json!(["hand", {"model": "opus", "effort": "high"}]),
        ),
        ("r", "script", "r/script", "", Value::Null),
        (
            "r",
            "control-dispatcher",
            "r/core.control-dispatcher",
            "",
            Value::Null,
        ),
    ]
}

struct City {
    dir: tempfile::TempDir,
    env: HashMap<OsString, OsString>,
}

impl City {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let city = dir.path().join("city");
        let file = in_force::path(&city);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::create_dir(dir.path().join("bin")).unwrap();
        fs::write(
            &file,
            "# weforge-policy apply writes this file; city.toml includes it.\n",
        )
        .unwrap();
        let include = format!("include = [{:?}]\n", file.display().to_string());
        fs::write(city.join("city.toml"), include).unwrap();
        fs::write(city.join("models.toml"), TABLE).unwrap();
        let path = std::env::var("PATH").unwrap();
        let path = format!("{}:{path}", dir.path().join("bin").display());
        let env = HashMap::from([
            ("PATH".into(), path.into()),
            ("WEFORGE_NOW".into(), "2026-11-15T12:00:00Z".into()),
        ]);
        let city = Self { dir, env };
        fs::write(city.dir.path().join("builds.json"), "[]").unwrap();
        for harness in ["agy", "codex"] {
            city.harness(harness, "exit 1");
        }
        city.answers(&agents(), &agents());
        let at = city.dir.path().display();
        stand_in::stand_in(
            &city.dir.path().join("bin/gc"),
            &format!(
                r#"
city=$2; shift 2
case "$1 $2" in
"config show")
    [ ! -e {at}/kill ] || kill -9 $PPID
    cd "$city"
    if grep -qs 'patches.agent' "$(sed -n 's/^include = \["\([^"]*\)".*/\1/p' city.toml)"
    then cat {at}/loaded.json; else cat {at}/bare.json; fi ;;
"agent list")
    if [ -e {at}/held-listing.json ] && grep -qs 'suspended = true' "$city/models-candidate.toml"
    then cat {at}/held-listing.json; else cat {at}/listing.json; fi ;;
"bd --rig") cat {at}/builds.json ;;
"reload --soft") echo "$city" >> {at}/reloads; [ ! -e {at}/no-reload ] ;;
"mail send")
    if ! grep -Fqs -- "--dedup $5 " {at}/mail; then printf '%s\n' "$*" >> {at}/mail; fi
    if [ -e {at}/lose-mail-answer ]; then rm {at}/lose-mail-answer; exit 1; fi ;;
esac
"#
            ),
        );
        city
    }

    /// What `gc` answers: the agents listed, and those the loaded lines give.
    fn answers(&self, listed: &[Agent], loaded: &[Agent]) {
        let listing: Vec<Value> = listed
            .iter()
            .map(|(dir, name, qualified, provider, _)| {
                json!({"dir": dir, "name": name, "qualified_name": qualified, "provider": provider})
            })
            .collect();
        let shown = |written: bool| {
            let agents: Vec<Value> = loaded
                .iter()
                .map(|(dir, name, _, provider, runs)| match runs {
                    Value::Array(runs) if written => {
                        json!({"Dir": dir, "Name": name, "Provider": runs[0], "OptionDefaults": runs[1]})
                    }
                    // An agent with its own command keeps it under any line.
                    _ if runs.is_null() || *name == "script" => {
                        json!({"Dir": dir, "Name": name, "StartCommand": "serve"})
                    }
                    _ => json!({"Dir": dir, "Name": name, "Provider": provider}),
                })
                .collect();
            json!({"validation": {"ok": true}, "config": {
                "Agents": agents,
                "Workspace": {"Provider": "codex"},
                "Providers": {
                    "claude": {"Base": "builtin:claude", "OptionDefaults": {"model": "opus", "effort": "high"}},
                    "codex": {"Base": "builtin:codex", "OptionDefaults": {"model": "sol", "effort": "medium"}},
                    "antigravity": {"Base": "builtin:antigravity"},
                    "hand": {"Base": "claude"},
                },
            }})
        };
        let write = |name: &str, value: Value| {
            fs::write(self.dir.path().join(name), value.to_string()).unwrap();
        };
        write("listing.json", json!({"agents": listing}));
        write("bare.json", shown(false));
        write("loaded.json", shown(true));
    }

    /// Change what `gc` answers once the lines are loaded.
    fn loaded(&self, from: &str, to: &str) {
        let file = self.dir.path().join("loaded.json");
        let answer = fs::read_to_string(&file).unwrap();
        assert!(answer.contains(from), "{answer}");
        fs::write(file, answer.replace(from, to)).unwrap();
    }

    fn harness(&self, name: &str, body: &str) {
        stand_in::stand_in(&self.dir.path().join("bin").join(name), body);
    }

    fn move_kind(&self, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_weforge-models"))
            .arg("--city")
            .arg(self.path())
            .env_clear()
            .envs(&self.env)
            .arg("for-now")
            .args(args)
            .output()
            .unwrap()
    }

    fn held_listing(&self, roles: &[&str]) {
        let listing = self.dir.path().join("listing.json");
        let mut listing: Value = serde_json::from_slice(&fs::read(listing).unwrap()).unwrap();
        for agent in listing["agents"].as_array_mut().unwrap() {
            if agent["qualified_name"]
                .as_str()
                .is_some_and(|name| roles.contains(&name))
            {
                agent["suspended"] = json!(true);
            }
        }
        fs::write(
            self.dir.path().join("held-listing.json"),
            listing.to_string(),
        )
        .unwrap();
    }

    fn claude_windows(&mut self, used: u32, scoped: u32) {
        let home = self.dir.path().join("home");
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::write(
            home.join(".claude/.credentials.json"),
            r#"{"claudeAiOauth":{"accessToken":"fixture"}}"#,
        )
        .unwrap();
        self.env.insert("HOME".into(), home.into_os_string());
        let reply = json!({"limits": [
            {"group": "weekly", "percent": used, "scope": null},
            {"group": "weekly", "percent": scoped, "scope": {"model": {"id": "sonnet", "display_name": "Sonnet"}}}
        ]});
        self.harness(
            "curl",
            &format!(
                r#"
cat >/dev/null
case "$*" in *api/oauth/usage*) printf '%s\n200\n' '{reply}' ;; *) exit 1 ;; esac
"#
            ),
        );
    }

    fn codex_catalogue(&self, models: &[&str]) {
        let data: Vec<_> = models.iter().map(|model| json!({"model": model})).collect();
        let reply = json!({"id": 2, "result": {"data": data, "nextCursor": null}});
        self.harness(
            "codex",
            &format!(
                r#"
read -r _; read -r _; read -r request
case "$request" in *model/list*) echo '{reply}' ;; *) exit 1 ;; esac
"#
            ),
        );
    }

    fn path(&self) -> PathBuf {
        self.dir.path().join("city")
    }

    fn refresh(&self, options: Options) -> Result<(), String> {
        in_force::refresh(&self.path(), &self.env, &options)
    }

    /// The directories beside the city, a shadow left there among them.
    fn beside(&self) -> usize {
        let entries = fs::read_dir(self.dir.path()).unwrap().flatten();
        entries.filter(|entry| entry.path().is_dir()).count()
    }

    /// The program itself, told the city as `named`.
    fn program(&self, named: impl AsRef<OsStr>) -> Command {
        let mut program = Command::new(env!("CARGO_BIN_EXE_weforge-models"));
        program.arg("--city").arg(named).arg("refresh");
        program.env_clear().envs(&self.env);
        program
    }

    fn file(&self) -> String {
        fs::read_to_string(in_force::path(&self.path())).unwrap()
    }

    fn reloads(&self) -> usize {
        fs::read_to_string(self.dir.path().join("reloads")).map_or(0, |text| text.lines().count())
    }
}

/// Each agent line of the file as `rig name provider model effort`.
fn lines(file: &str) -> Vec<String> {
    let file: toml::Table = file.parse().unwrap();
    let text = |value: Option<&toml::Value>| {
        value
            .and_then(toml::Value::as_str)
            .unwrap_or("-")
            .to_owned()
    };
    file["patches"]["agent"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            let option = |key| text(line["option_defaults"].get(key));
            let [rig, name, provider] = ["rig", "name", "provider"].map(|key| text(line.get(key)));
            format!(
                "{rig} {name} {provider} {} {}",
                option("model"),
                option("effort")
            )
        })
        .collect()
}

#[test]
fn the_lines_say_what_the_table_says_for_each_agent() {
    let city = City::new();
    city.refresh(Options::default()).unwrap();
    assert_eq!(
        lines(&city.file()),
        [
            "* codex codex sol medium",
            "* script claude opus high",
            "* gc.judge antigravity gemini-neon-high -",
            "* gc.planner claude opus high",
            "* gc.publisher claude sonnet high",
            "* pack.hand hand opus high",
        ]
    );
    assert_eq!(city.reloads(), 1);
}

#[test]
fn a_refused_table_or_result_leaves_the_last_lines() {
    let city = City::new();
    city.refresh(Options::default()).unwrap();
    let good = city.file();

    fs::write(city.path().join("models.toml"), "effort = ").unwrap();
    city.refresh(Options::default())
        .expect_err("a table cut short");

    let table = TABLE.replace("\"sonnet\"", "\"sonnet-next\"");
    fs::write(city.path().join("models.toml"), table).unwrap();
    let error = city
        .refresh(Options::default())
        .expect_err("Gas City keeps the old model");
    assert!(
        error.contains("r/gc.publisher: written claude sonnet-next high"),
        "{error}"
    );

    // Gas City's answer cannot tell two agents of one name apart, so each is
    // held to all it gives under that name.
    let mut twins = agents();
    twins.push(("r", "publisher", "r/publisher", "codex", claude("opus")));
    city.answers(&agents(), &twins);
    fs::write(city.path().join("models.toml"), TABLE).unwrap();
    city.refresh(Options::default())
        .expect_err("the other publisher runs something else");

    // An effort Gas City would pass beside a model that carries its own, here
    // the provider's, which the judge's line leaves standing.
    city.answers(&agents(), &agents());
    city.loaded(
        r#""builtin:antigravity""#,
        r#""builtin:antigravity","OptionDefaults":{"effort":"low"}"#,
    );
    city.refresh(Options::default())
        .expect_err("the judge is given an effort");

    // A role the table names may not run its own command instead.
    let mut scripted = agents();
    scripted[2].4 = Value::Null;
    city.answers(&agents(), &scripted);
    city.refresh(Options::default())
        .expect_err("the judge runs a script");

    city.answers(&agents(), &agents());
    city.loaded(
        r#""ok":true"#,
        r#""ok":false,"errors":["flag needs prompt_flag"]"#,
    );
    let error = city.refresh(Options::default()).expect_err("not valid");
    assert!(error.contains("flag needs prompt_flag"), "{error}");

    assert_eq!(city.file(), good);
    assert_eq!(city.reloads(), 1);
}

#[test]
fn a_reload_that_was_not_answered_is_asked_again() {
    let city = City::new();
    fs::write(city.dir.path().join("no-reload"), "").unwrap();
    city.refresh(Options::default()).expect_err("no answer");
    fs::remove_file(city.dir.path().join("no-reload")).unwrap();
    city.refresh(Options::default()).unwrap();
    city.refresh(Options::default()).unwrap();
    assert_eq!(city.reloads(), 2);
}

#[test]
fn a_city_that_reads_another_file_is_not_written() {
    let city = City::new();
    let theirs = in_force::path(&City::new().path());
    let old = city.path().join(".gc/weforge-capacity/routes.toml");
    let before = city.file();
    for include in [vec![theirs], vec![old, in_force::path(&city.path())]] {
        let include = format!("include = {include:?}\n");
        fs::write(city.path().join("city.toml"), include).unwrap();
        city.refresh(Options::default()).expect_err("another file");
        assert_eq!(city.file(), before);
    }
}

#[test]
fn a_killed_run_leaves_nothing_that_stays_or_stops_the_next() {
    let city = City::new();
    let beside = city.beside();
    fs::write(city.dir.path().join("kill"), "").unwrap();
    let status = city.program(city.path()).status().unwrap();
    assert_eq!(status.code(), None, "the run is killed");
    assert!(city.beside() > beside, "and leaves its shadow");

    fs::remove_file(city.dir.path().join("kill")).unwrap();
    city.refresh(Options::default()).unwrap();
    assert_eq!(city.beside(), beside);
}

#[test]
fn a_city_named_by_a_bare_word_is_reloaded_as_itself() {
    // `gc` takes a bare word for the city registered under it.
    let city = City::new();
    let status = city.program("city").current_dir(city.dir.path()).status();
    assert!(status.unwrap().success());
    let reloaded = fs::read_to_string(city.dir.path().join("reloads")).unwrap();
    let whole = fs::canonicalize(city.path()).unwrap();
    assert_eq!(reloaded, format!("{}\n", whole.display()));
}

/// Every file under `dir`, with what it holds.
fn tree(dir: &Path) -> BTreeMap<PathBuf, String> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(tree(&path));
        } else {
            files.insert(path.clone(), fs::read_to_string(&path).unwrap());
        }
    }
    files
}

#[test]
fn check_writes_nothing() {
    let city = City::new();
    // A table kept under a name the shadow uses is read and left alone.
    let proposed = city.path().join("models-candidate.toml");
    fs::write(&proposed, TABLE).unwrap();
    let before = tree(city.dir.path());
    city.refresh(Options {
        check: true,
        table: Some(proposed),
        ..Options::default()
    })
    .unwrap();
    assert_eq!(tree(city.dir.path()), before);
}

#[test]
fn the_hold_is_kept_on_a_failed_read_and_lifted_at_renewal() {
    let mut city = City::new();
    let codex = city.dir.path().join("bin/codex");
    city.held_listing(&["r/codex"]);
    let reset = weforge_method::clock::Utc::parse("2026-11-16T00:00:00Z").unwrap();
    let answer = json!({"id": 2, "result": {"ordinaryUsageAllowed": false,
        "rateLimits": {"primary": {"usedPercent": 100, "windowDurationMins": 10080, "resetsAt": reset.0}}}});
    stand_in::stand_in(
        &codex,
        &format!("read -r _; read -r _; read -r _; echo '{answer}'"),
    );
    city.refresh(Options::default()).unwrap();
    assert!(city.file().contains("suspended = true"), "{}", city.file());

    stand_in::stand_in(&codex, "exit 1");
    city.refresh(Options::default()).unwrap();
    assert!(city.file().contains("suspended = true"));

    city.env
        .insert("WEFORGE_NOW".into(), reset.to_string().into());
    city.refresh(Options::default()).unwrap();
    assert!(!city.file().contains("suspended = true"));
    city.refresh(Options::default()).unwrap();
    let mail = fs::read_to_string(city.dir.path().join("mail")).unwrap();
    assert_eq!(mail.lines().count(), 2, "{mail}");
}

#[test]
fn a_rig_move_is_counted_from_the_table_and_expires() {
    let mut city = City::new();
    let mut moved = agents();
    moved[0].4 = json!(["codex", {"model": "sol", "effort": "high"}]);
    city.answers(&agents(), &moved);
    let output = city.move_kind(&[
        "implement",
        "--rig",
        "r",
        "--on",
        "codex",
        "--tier",
        "up",
        "--until",
        "2026-11-16",
        "--reason",
        "trial",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        lines(&city.file())
            .iter()
            .any(|line| line.ends_with("gc.publisher codex sol high"))
    );
    city.answers(&agents(), &agents());
    city.env
        .insert("WEFORGE_NOW".into(), "2026-11-16T00:00:00Z".into());
    city.refresh(Options::default()).unwrap();
    assert!(
        lines(&city.file())
            .iter()
            .any(|line| line.ends_with("gc.publisher claude sonnet high"))
    );
    let moves = fs::read_to_string(city.path().join(".gc/weforge-models/for-now.toml")).unwrap();
    assert!(!moves.contains("trial"), "{moves}");
}

#[test]
fn the_catalogue_warns_on_check_and_mails_once_for_a_new_offer() {
    let mut city = City::new();
    city.codex_catalogue(&["sol"]);
    city.refresh(Options::default()).unwrap();
    assert!(!city.dir.path().join("mail").exists());

    city.harness("codex", "exit 1");
    city.refresh(Options::default()).unwrap();
    city.codex_catalogue(&["astra"]);
    let checked = city.program(city.path()).arg("--check").output().unwrap();
    assert!(checked.status.success());
    assert!(String::from_utf8_lossy(&checked.stderr).contains("codex does not list model \"sol\""));
    assert!(!city.dir.path().join("mail").exists());

    fs::write(city.dir.path().join("lose-mail-answer"), "").unwrap();
    city.refresh(Options::default())
        .expect_err("mail reached the mailbox but lost its answer");
    city.claude_windows(100, 0);
    city.held_listing(&["gc.planner", "r/gc.publisher"]);
    city.refresh(Options::default()).unwrap();
    city.refresh(Options::default()).unwrap();
    let mail = fs::read_to_string(city.dir.path().join("mail")).unwrap();
    assert_eq!(
        mail.matches("Codex offers new models -m astra").count(),
        1,
        "{mail}"
    );
    assert_eq!(mail.matches("Claude pool hold began").count(), 1, "{mail}");
    assert_eq!(mail.lines().count(), 2);
}

#[test]
fn a_running_build_keeps_its_old_maker_out_of_review() {
    let city = City::new();
    let mut moved = agents();
    moved[0].4 = json!(["codex", {"model": "sol", "effort": "high"}]);
    city.answers(&agents(), &moved);
    let builds = city.dir.path().join("builds.json");
    fs::write(
        &builds,
        json!([{"id": "sample-build", "status": "in_progress",
        "metadata": {"gc.kind": "workflow", "gc.input_convoy_id": "sample-convoy"}}])
        .to_string(),
    )
    .unwrap();
    let moved = city.move_kind(&[
        "implement",
        "--rig",
        "r",
        "--on",
        "codex",
        "--tier",
        "up",
        "--until",
        "2026-11-16",
        "--reason",
        "trial",
    ]);
    assert!(
        moved.status.success(),
        "{}",
        String::from_utf8_lossy(&moved.stderr)
    );
    let before = city.file();
    let refused = city.move_kind(&[
        "review",
        "--rig",
        "r",
        "--on",
        "claude",
        "--until",
        "2026-11-16",
        "--reason",
        "trial",
    ]);
    assert!(!refused.status.success());
    assert!(
        String::from_utf8_lossy(&refused.stderr)
            .contains("running build has implementation from claude")
    );
    assert_eq!(city.file(), before);
    let refused = city.move_kind(&[
        "review",
        "--rig",
        "r",
        "--on",
        "codex",
        "--until",
        "2026-11-16",
        "--reason",
        "trial",
    ]);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("one maker"));
    assert_eq!(city.file(), before);
}

#[test]
fn removing_a_rig_takes_out_its_move_and_leaves_refresh_working() {
    let city = City::new();
    let mut moved = agents();
    moved[0].4 = json!(["codex", {"model": "sol", "effort": "high"}]);
    city.answers(&agents(), &moved);
    let output = city.move_kind(&[
        "implement",
        "--rig",
        "r",
        "--on",
        "codex",
        "--tier",
        "up",
        "--until",
        "2026-11-16",
        "--reason",
        "trial",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let city_agents: Vec<_> = agents()
        .into_iter()
        .filter(|agent| agent.0.is_empty())
        .collect();
    city.answers(&city_agents, &city_agents);
    city.refresh(Options::default()).unwrap();
    let moves = fs::read_to_string(city.path().join(".gc/weforge-models/for-now.toml")).unwrap();
    assert!(!moves.contains("trial"), "{moves}");
}

#[test]
fn a_kind_that_follows_its_caller_can_move_without_routing_every_account() {
    let city = City::new();
    city.harness("codex", r#"read -r _; read -r _; read -r _
echo '{"id":2,"result":{"ordinaryUsageAllowed":false,"rateLimits":{"primary":{"usedPercent":100,"windowDurationMins":10080}}}}'"#);
    city.held_listing(&["r/codex"]);

    for args in [
        vec![
            "research",
            "--on",
            "claude",
            "--until",
            "2026-11-16",
            "--reason",
            "trial",
        ],
        vec![
            "research",
            "--tier",
            "up",
            "--until",
            "2026-11-16",
            "--reason",
            "trial",
        ],
        vec!["research", "--end"],
    ] {
        let output = city.move_kind(&args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn the_hold_refusal_looks_for_room_on_the_requested_kinds_model() {
    let mut city = City::new();
    city.claude_windows(0, 100);
    let output = city.move_kind(&[
        "implement",
        "--on",
        "claude",
        "--until",
        "2026-11-16",
        "--reason",
        "trial",
    ]);
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("claude is held (week, Sonnet)"), "{error}");
    assert!(
        error.contains("Accounts with room: none confirmed"),
        "{error}"
    );
}

#[test]
fn the_mayor_hears_when_a_scoped_hold_expands_and_eases() {
    let mut city = City::new();
    city.claude_windows(0, 100);
    city.held_listing(&["r/gc.publisher"]);
    city.refresh(Options::default()).unwrap();

    city.claude_windows(100, 100);
    city.held_listing(&["gc.planner", "r/gc.publisher"]);
    city.refresh(Options::default()).unwrap();

    city.claude_windows(0, 100);
    city.held_listing(&["r/gc.publisher"]);
    city.refresh(Options::default()).unwrap();

    let mail = fs::read_to_string(city.dir.path().join("mail")).unwrap();
    assert_eq!(mail.lines().count(), 3, "{mail}");
    assert!(
        mail.contains("--from controller -s Claude pool hold expanded -m Held gc.planner"),
        "{mail}"
    );
    assert!(mail.contains("--from controller -s Claude pool hold eased -m Lifted the subscription hold on gc.planner"), "{mail}");
}

#[test]
fn a_retired_tier_does_not_strand_an_expired_move_during_a_build() {
    let mut city = City::new();
    let table = city.path().join("models.toml");
    // The retired slot was used only by the temporary implement move.
    let without_retired = TABLE.replace("middleweight = \"terra\"\n", "").replace(
        "[kinds.research]\ntier = \"middleweight\"",
        "[kinds.research]\ntier = \"heavyweight\"",
    );
    fs::write(
        &table,
        without_retired.replace("[models.codex]", "[models.codex]\nmiddleweight = \"swift\""),
    )
    .unwrap();
    let mut moved = agents();
    moved[0].4 = json!(["codex", {"model": "swift", "effort": "high"}]);
    city.answers(&agents(), &moved);
    fs::write(
        city.dir.path().join("builds.json"),
        json!([{"id": "sample-build", "status": "in_progress",
        "metadata": {"gc.kind": "workflow", "gc.input_convoy_id": "sample-convoy"}}])
        .to_string(),
    )
    .unwrap();
    let output = city.move_kind(&[
        "implement",
        "--rig",
        "r",
        "--on",
        "codex",
        "--until",
        "2026-11-16",
        "--reason",
        "trial",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    fs::write(table, without_retired).unwrap();
    city.env
        .insert("WEFORGE_NOW".into(), "2026-11-16T00:00:00Z".into());
    city.answers(&agents(), &agents());
    city.refresh(Options::default()).unwrap();
    assert!(
        lines(&city.file())
            .iter()
            .any(|line| line.ends_with("gc.publisher claude sonnet high"))
    );
}

#[test]
fn the_writer_of_the_included_file_selects_the_start_path() {
    let city = City::new();
    let path = city.dir.path().join("city");
    let file = in_force::path(&path);
    assert!(!in_force::active(&path).unwrap());
    fs::write(
        &file,
        "# weforge-models refresh writes this file; city.toml includes it.\n",
    )
    .unwrap();
    assert!(in_force::active(&path).unwrap());
    fs::write(
        path.join("city.toml"),
        r#"include = [".gc/weforge-capacity/routes.toml"]"#,
    )
    .unwrap();
    assert!(!in_force::active(&path).unwrap());
}
