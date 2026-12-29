//! Bring the city's pin level with the pack whenever the pack's programs are
//! installed.
//!
//! Three commits of weforge-method decide a run: the pin in the city's
//! `packs.lock`, the head of the forge's default branch in the checkout the
//! city imports the pack from, and the installed build, which the programs
//! print. The pin is the head and the programs are level: the run does
//! nothing. The pin is not the head and the programs are level: the run moves
//! the pin through a scratch copy of the city. The programs differ: the run
//! waits, with one task and one mail. A build that prints no commit differs.
//!
//! In a city of the policy's shape the move leads the new pack's routes in
//! ahead of the running checkout ([`crate::policy::lead`]), and it is not
//! done until `policy apply` has passed after it. When weforge-models wrote
//! the included fragment, the move checks the next pack against its table
//! and leaves out retired roles before bringing the running checkout level.
//!
//! A move left at its proposal is merged by the next run. A proposal that does
//! not merge because the target moved past it is made again on the new target;
//! one the forge refuses for good is told once and held, never merged again.
//! The operator's merge, checks unfinished or failed, a repository's rule that
//! withholds the merge and a head that still reads as the factory's are not for
//! good: the proposal stays recorded and the next run tries it again.
//!
//! Its lines, one each on standard output: `level:`, `waiting:`, `moved:`,
//! `dropped:`, `failed:`, `held:`, `opened:`, `blocked:` and `left:`; with
//! `--check`, `behind:` and `recorded:` or `unrecorded:`.
//!
//! Exit 0 done or level; 1 a command failed (with `--check`, the pin is not
//! level); 2 refused (with `--check`, the commits could not be read).

use std::collections::{BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::calls::{Gc, argv, call, forge, git, meta, say, short, text};
use crate::hand::Stop;
use crate::models::in_force;
use crate::policy::lead;
use crate::scratch_city::{
    add_worktree, copy_env, read_toml, remove_worktree, stop_processes, write_site,
};
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};
use crate::{ORDER_MAIL_SENDER, process};

pub type Env = HashMap<OsString, OsString>;

/// The paths Babbie builds the programs from; the installed build and the head
/// are level when nothing differs between them under these.
/// `docs/delivery.md` states the same list.
pub const PROGRAM_PATHS: [&str; 7] = [
    "src/",
    "Cargo.toml",
    "Cargo.lock",
    "flake.nix",
    "flake.lock",
    "nix/",
    "rust-toolchain.toml",
];

/// Where Babbie's system profile installs the programs, and the supervisor's
/// `PATH` directory joins. Never one an order's override puts ahead of it.
const INSTALLED_FORGE: &str = "/run/current-system/sw/bin/weforge-forge";

/// Another path for the installed `weforge-forge`, for the tests alone.
const INSTALLED_VAR: &str = "WEFORGE_PIN_INSTALLED_FORGE";

/// The process table a move reads, `/proc` unless `WEFORGE_PIN_PROC` names
/// another directory laid out the same way (the tests fill it).
const PROC_VAR: &str = "WEFORGE_PIN_PROC";

/// The label of every task the pin writes.
const LABEL: &str = "weforge-pin";
const COPY_PREFIX: &str = "weforge-pin.";

/// The directories whose files are the route: a formula, a step's prompt, a
/// check or the worker role. Under the pack's root and under
/// `methodologies/superpowers/`. The programs they run are listed apart.
const ROUTE_DIRS: [&str; 4] = ["formulas/", "assets/", "doctor/", "agents/"];
const SUPERPOWERS: &str = "methodologies/superpowers/";
/// Under `methodologies/superpowers/` alone: the worker role's fragment. The
/// pack root's fragments are the Mayor's, not the route.
const SUPERPOWERS_ROUTE_DIRS: [&str; 1] = ["template-fragments/"];

/// The sources of the programs the route's steps and gates run, which the route
/// audit reads as it does a changed check: `weforge-forge`,
/// `weforge-evidence-check`, `weforge-merged-check`, `weforge-stop` and
/// `weforge-clear`, the two commands' launchers, and the modules their code
/// names. A module named only further down is left out: following every name
/// reaches most of the crate. `tests/pin.rs` derives this list from the route's
/// files and the sources, and fails when they part.
pub const ROUTE_PROGRAM_PATHS: [&str; 37] = [
    "commands/clear/run.sh",
    "commands/stop/run.sh",
    "src/bin/clear.rs",
    "src/bin/evidence_check.rs",
    "src/bin/forge.rs",
    "src/bin/merged_check.rs",
    "src/bin/stop.rs",
    "src/calls.rs",
    "src/clear.rs",
    "src/clear/find.rs",
    "src/clear/landed.rs",
    "src/clear/looks.rs",
    "src/clear/record.rs",
    "src/clear/remove.rs",
    "src/clear/session.rs",
    "src/clock.rs",
    "src/close.rs",
    "src/close/build.rs",
    "src/evidence.rs",
    "src/forge/github.rs",
    "src/forge/issues.rs",
    "src/forge/mod.rs",
    "src/forge/project.rs",
    "src/forge/radicle.rs",
    "src/github_settings.rs",
    "src/github_token.rs",
    "src/hand.rs",
    "src/litter.rs",
    "src/merged.rs",
    "src/process.rs",
    "src/radicle_settings.rs",
    "src/rigs.rs",
    "src/settings.rs",
    "src/state.rs",
    "src/stop.rs",
    "src/version.rs",
    "src/wait.rs",
];

/// Whether `path`, relative to the pack's repository, is a file of the route.
pub fn on_route(path: &str) -> bool {
    if ROUTE_PROGRAM_PATHS.contains(&path) {
        return true;
    }
    match path.strip_prefix(SUPERPOWERS) {
        Some(rest) => ROUTE_DIRS
            .iter()
            .chain(&SUPERPOWERS_ROUTE_DIRS)
            .any(|dir| rest.starts_with(dir)),
        None => ROUTE_DIRS.iter().any(|dir| path.starts_with(dir)),
    }
}

/// The imports whose `version` line the move rewrites.
const IMPORT_TABLES: [&str; 6] = [
    "[imports.weforge-method]",
    "[imports.weforge-superpowers]",
    "[rigs.imports.weforge-method]",
    "[rigs.imports.weforge-superpowers]",
    "[defaults.rig.imports.weforge-method]",
    "[defaults.rig.imports.weforge-superpowers]",
];

/// What the command was asked for.
pub struct Args {
    /// Read the three commits, print and change nothing.
    pub check: bool,
    /// The city, when `GC_CITY` does not name it.
    pub city: Option<PathBuf>,
}

/// Run the command; the status is its exit code.
pub fn run(args: Args, env: &Env) -> i32 {
    match pin(&args, env) {
        Ok(status) => status,
        Err(Stop::Refused(message)) => {
            eprintln!("pin: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("pin: {message}");
            1
        }
    }
}

/// The three commits and what the programs differ in.
struct Commits {
    /// The checkout the city imports the pack from.
    checkout: PathBuf,
    /// The forge's default branch there.
    branch: String,
    pin: String,
    head: String,
    installed: String,
    /// Why the programs are not level; `None` when they are.
    differ: Option<String>,
}

/// The move's progress, kept in `pin.json`.
struct Progress {
    head: String,
    branch: String,
    city_commit: String,
    proposal: String,
    merged_commit: String,
    /// The new pack's routes, for a resumed move to lead in too.
    routes: Option<String>,
    /// `proposed`, `merged` or `level`: the last step done.
    step: String,
}

struct Ctx<'a> {
    env: &'a Env,
    city: PathBuf,
}

impl Ctx<'_> {
    fn gc(&self) -> Gc<'_> {
        Gc {
            env: self.env,
            city: &self.city,
            rig: None,
        }
    }

    /// Where `pin.json` lives: the pack's own directory for the city, which
    /// the move this program makes leaves in place. An earlier pin's copy is
    /// never taken up: a progress record outlives no move it did not finish.
    fn state_file(&self) -> PathBuf {
        crate::state::city_dir(&self.city).join("pin.json")
    }
}

fn pin(args: &Args, env: &Env) -> Result<i32, Stop> {
    let city = crate::calls::find_city(args.city.clone(), env)?;
    let city = city
        .canonicalize()
        .map_err(|error| Stop::Refused(format!("{}: {error}", city.display())))?;
    if !args.check && city_ready(&city, env) == Readiness::NotYet {
        return Ok(skip_for_start("pin", env));
    }
    let ctx = Ctx { env, city };

    let unfinished = read_progress(&ctx)?;
    if args.check {
        return check(&ctx, unfinished.as_ref());
    }
    remove_late_shims(&ctx.city.join(".gc/worktrees"));
    if let Some(progress) = unfinished {
        resume(&ctx, progress)?;
    }

    let commits = read_commits(&ctx)?;
    let tasks = open_tasks(&ctx)?;
    let overrides = path_overrides(&ctx.city)?;
    let head12 = short(&commits.head).to_string();

    if let Some(differ) = &commits.differ {
        wait(&ctx, &commits, &tasks, &overrides, differ)?;
        return Ok(0);
    }
    if commits.pin == commits.head {
        say(&format!("level: pin {head12} is the head"));
        close_waiting(&ctx, &tasks, &head12, "already the head", &overrides)?;
        return Ok(0);
    }
    for (case, why) in [
        ("check-failed", "the check failed"),
        ("merge-refused", "the merge was refused"),
    ] {
        if find(&tasks, case, &commits.head).is_some() {
            say(&format!("held: {why} at {head12}"));
            return Ok(0);
        }
    }
    match move_pin(&ctx, &commits, &tasks, &overrides)? {
        Move::Moved => {
            say(&format!("moved: pin {}..{head12}", short(&commits.pin)));
            close_waiting(&ctx, &tasks, &head12, "moved", &overrides)?;
            Ok(0)
        }
        Move::CheckFailed => Ok(0),
        Move::Blocked => Ok(1),
    }
}

/// Write the routes fragment from the moved city, in a city of the policy's
/// shape, and reload. A failure keeps the move unfinished.
fn apply_policy(ctx: &Ctx) -> Result<(), Stop> {
    if !lead::has_policy(&ctx.city) {
        return Ok(());
    }
    let args = argv!["apply", "--city", &ctx.city];
    match call(ctx.env, &ctx.city, "weforge-policy", &args, &[0]) {
        Ok(_) => {
            say("policy: applied");
            Ok(())
        }
        Err(Stop::Refused(message) | Stop::Failed(message)) => {
            Err(Stop::Failed(format!("policy: apply failed: {message}")))
        }
    }
}

fn models_active(ctx: &Ctx) -> Result<bool, Stop> {
    in_force::active(&ctx.city).map_err(models_failed)
}

fn models_failed(error: String) -> Stop {
    Stop::Failed(format!("models: {error}"))
}

fn refresh_models(ctx: &Ctx) -> Result<(), Stop> {
    in_force::refresh(&ctx.city, ctx.env, &in_force::Options::default()).map_err(models_failed)
}

// The three commits.

fn read_commits(ctx: &Ctx) -> Result<Commits, Stop> {
    let unreadable = |what: String| Stop::Refused(what);
    let pack = read_toml(&ctx.city.join("pack.toml"))?;
    let source = pack["imports"]["weforge-method"]["source"]
        .as_str()
        .ok_or_else(|| unreadable("pack.toml has no [imports.weforge-method] source".into()))?
        .to_string();
    let path = source
        .strip_prefix("file://")
        .ok_or_else(|| unreadable(format!("the import {source} is not a file:// checkout")))?;
    let checkout = PathBuf::from(path);
    let lock = read_toml(&ctx.city.join("packs.lock"))?;
    let pin = lock["packs"][source.as_str()]["commit"]
        .as_str()
        .ok_or_else(|| unreadable(format!("packs.lock has no commit for {source}")))?
        .to_string();

    let answer = forge(ctx.env, &checkout, &[OsStr::new("default-branch")])
        .map_err(|error| unreadable(format!("the head of {}: {error}", checkout.display())))?;
    let head = text(&answer, "head")
        .ok_or_else(|| unreadable("weforge-forge default-branch named no head".into()))?
        .to_string();
    let branch = text(&answer, "branch").unwrap_or("main").to_string();

    let installed = installed_build(ctx.env);
    let differ = programs_differ(ctx.env, &checkout, &installed, &head);
    Ok(Commits {
        checkout,
        branch,
        pin,
        head,
        installed,
        differ,
    })
}

/// The commit the installed `weforge-forge` was built from, or `unknown`. Read
/// from its own path, never from `PATH`.
fn installed_build(env: &Env) -> String {
    let program = env
        .get(OsStr::new(INSTALLED_VAR))
        .filter(|path| !path.is_empty())
        .cloned()
        .unwrap_or_else(|| OsString::from(INSTALLED_FORGE));
    let here = Path::new("/");
    let output = process::run(&program, &[OsString::from("--version")], here, env, &[]);
    output
        .ok()
        .and_then(|output| output.stdout.split_whitespace().nth(1).map(str::to_string))
        .unwrap_or_else(|| "unknown".to_string())
}

fn is_commit(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Why the installed programs are not the head's, or `None` when nothing
/// differs under `PROGRAM_PATHS`. `unknown`, or a commit the checkout lacks,
/// differs.
fn programs_differ(env: &Env, checkout: &Path, installed: &str, head: &str) -> Option<String> {
    if installed == head {
        return None;
    }
    if !is_commit(installed) {
        return Some("every program path, since the installed build names no commit".to_string());
    }
    let mut rest = vec![
        OsStr::new("diff"),
        OsStr::new("--name-only"),
        OsStr::new(installed),
        OsStr::new(head),
        OsStr::new("--"),
    ];
    rest.extend(PROGRAM_PATHS.iter().map(OsStr::new));
    match git(env, checkout, &rest, &[]) {
        Ok(output) if output.stdout.trim().is_empty() => None,
        Ok(output) => Some(
            output
                .stdout
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(", "),
        ),
        Err(_) => Some(format!(
            "every program path, since the checkout lacks {}",
            short(installed)
        )),
    }
}

// The pin's tasks.

fn open_tasks(ctx: &Ctx) -> Result<Vec<Value>, Stop> {
    let listing = ctx
        .gc()
        .bd_json(&["list", "--label", LABEL, "--status", "open", "--json"])?;
    Ok(match listing {
        Value::Array(tasks) => tasks,
        _ => Vec::new(),
    })
}

/// The open task of `case` that records `head`.
fn find<'a>(tasks: &'a [Value], case: &str, head: &str) -> Option<&'a Value> {
    tasks.iter().find(|task| {
        meta(task, "weforge.pin.case") == Some(case) && meta(task, "weforge.pin.head") == Some(head)
    })
}

fn waiting_task(tasks: &[Value]) -> Option<&Value> {
    tasks
        .iter()
        .find(|task| meta(task, "weforge.pin.case") == Some("waiting"))
}

/// The orders whose override in `city.toml` sets `PATH`.
pub fn path_overrides(city: &Path) -> Result<Vec<String>, Stop> {
    let Ok(text) = fs::read_to_string(city.join("city.toml")) else {
        return Ok(Vec::new());
    };
    let table: toml::Table = text
        .parse()
        .map_err(|error| Stop::Refused(format!("city.toml: {error}")))?;
    let mut names = Vec::new();
    for entry in table
        .get("orders")
        .and_then(|orders| orders.get("overrides"))
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
    {
        let sets = entry
            .get("env")
            .and_then(toml::Value::as_table)
            .is_some_and(|env| env.contains_key("PATH"));
        if sets {
            names.push(
                entry
                    .get("name")
                    .and_then(toml::Value::as_str)
                    .unwrap_or("unnamed")
                    .to_string(),
            );
        }
    }
    Ok(names)
}

/// The two lines of the Mayor's mail: the case, and where to read.
pub fn mail_body(city: &Path, case: &str) -> String {
    format!(
        "{case}\nRead gc --city {} bd list --label {LABEL}",
        city.display()
    )
}

/// The title of the task that records the pin waiting.
pub fn waiting_title(head: &str) -> String {
    format!(
        "weforge: the pin waits for weforge-method's programs at {}",
        short(head)
    )
}

/// What the waiting task says: the head, the installed commit and what differs.
pub fn waiting_description(pin: &str, head: &str, installed: &str, differ: &str) -> String {
    format!(
        "The installed programs differ from weforge-method's head, so the pin stays at {pin}.\n\
         Head: {head}\nInstalled: {installed}\nDiffering: {differ}\n\
         Deliver the programs as docs/delivery.md says; the pin then follows by itself."
    )
}

/// The title of the task that records a failed check.
pub fn check_failed_title(head: &str) -> String {
    format!(
        "weforge: the pin's check failed at weforge-method {}",
        short(head)
    )
}

/// What the check-failed task says: the check, and its output's last 40 lines.
pub fn check_failed_description(check: &str, head: &str, output: &str) -> String {
    let lines: Vec<&str> = output.lines().collect();
    let tail = lines[lines.len().saturating_sub(40)..].join("\n");
    format!(
        "The check `{check}` failed in the scratch copy for weforge-method {}. \
         The pin did not move. Its last lines:\n\n{tail}",
        short(head)
    )
}

/// The title of the task that records a proposal the forge will not merge.
pub fn merge_refused_title(head: &str) -> String {
    format!(
        "weforge: the pin's proposal was refused at weforge-method {}",
        short(head)
    )
}

/// What the merge-refused task says: the proposal and the forge's reason.
pub fn merge_refused_description(proposal: &str, head: &str, reason: &str) -> String {
    format!(
        "The forge refused to merge the pin's proposal {proposal} for weforge-method {} \
         as {reason}, and the move cannot be made again by itself. The pin did not move and \
         the proposal was left as it is. Look at it; close this task for the pin to try this \
         head again.",
        short(head)
    )
}

/// The title of the task that asks for the route audit.
pub fn route_audit_title(head: &str) -> String {
    format!(
        "weforge: route audit for the pin's move to weforge-method {}",
        short(head)
    )
}

/// What the route audit task says: the paths, the pins and the gascity packs' pin.
pub fn route_audit_description(changed: &[String], old: &str, new: &str, gascity: &str) -> String {
    format!(
        "The pin's move changes the route. Changed paths:\n{}\n\n\
         Old pin: {old}\nNew pin: {new}\nThe gascity packs' pin: {gascity}\n\n\
         This audit is information for the Mayor: it holds no pair back and nothing slung. \
         A pair stays proven across a pin move; its smoke test is due only when its harness, \
         its model's version or its effort changes.",
        changed.join("\n")
    )
}

/// Mail the Mayor once for a task: the dedup key names the case and the head.
fn mail(ctx: &Ctx, case: &str, head: &str, title: &str) -> Result<(), Stop> {
    let body = mail_body(&ctx.city, case);
    let key = format!("weforge.pin.{case}.{}", short(head));
    ctx.gc().call(&[
        "mail",
        "send",
        "mayor",
        "--notify",
        "--from",
        ORDER_MAIL_SENDER,
        "--dedup",
        &key,
        "-s",
        title,
        "-m",
        &body,
    ])?;
    Ok(())
}

fn create_task(
    ctx: &Ctx,
    title: &str,
    description: &str,
    metadata: Value,
    extra_label: Option<&str>,
) -> Result<(), Stop> {
    let labels = match extra_label {
        Some(extra) => format!("{LABEL},{extra}"),
        None => LABEL.to_string(),
    };
    ctx.gc().call(&[
        "bd",
        "create",
        "--title",
        title,
        "--labels",
        &labels,
        "--description",
        description,
        "--metadata",
        &metadata.to_string(),
        "--json",
    ])?;
    Ok(())
}

/// The programs differ: record it in one task and mail once.
fn wait(
    ctx: &Ctx,
    commits: &Commits,
    tasks: &[Value],
    overrides: &[String],
    differ: &str,
) -> Result<(), Stop> {
    let head12 = short(&commits.head);
    let title = waiting_title(&commits.head);
    let description = waiting_description(&commits.pin, &commits.head, &commits.installed, differ);
    let overrides_text = overrides.join(",");
    if let Some(task) = waiting_task(tasks) {
        let id = text(task, "id").unwrap_or_default();
        let moved = meta(task, "weforge.pin.head") != Some(commits.head.as_str());
        let recorded = meta(task, "weforge.pin.overrides").unwrap_or_default();
        if !id.is_empty() && (moved || recorded != overrides_text) {
            let mut args = vec!["bd", "update", id];
            let head_meta = format!("weforge.pin.head={}", commits.head);
            let installed_meta = format!("weforge.pin.installed={}", commits.installed);
            let overrides_meta = format!("weforge.pin.overrides={overrides_text}");
            if moved {
                args.extend([
                    "--title",
                    &title,
                    "--description",
                    &description,
                    "--set-metadata",
                    &head_meta,
                    "--set-metadata",
                    &installed_meta,
                ]);
            }
            args.extend(["--set-metadata", &overrides_meta]);
            ctx.gc().call(&args)?;
        }
    } else {
        let mut metadata = json!({
            "weforge.pin.case": "waiting",
            "weforge.pin.head": commits.head,
            "weforge.pin.installed": commits.installed,
        });
        if !overrides.is_empty() {
            metadata["weforge.pin.overrides"] = json!(overrides_text);
        }
        create_task(ctx, &title, &description, metadata, None)?;
        mail(ctx, "waiting", &commits.head, &title)?;
    }
    say(&format!(
        "waiting: programs {} differ from the head {head12} in {differ}",
        short(&commits.installed)
    ));
    Ok(())
}

/// The programs are level: close the waiting task with the outcome, unless an
/// override still sets a `PATH`.
fn close_waiting(
    ctx: &Ctx,
    tasks: &[Value],
    head12: &str,
    outcome: &str,
    overrides: &[String],
) -> Result<(), Stop> {
    let Some(task) = waiting_task(tasks) else {
        return Ok(());
    };
    if let Some(name) = overrides.first() {
        say(&format!("left: override {name} sets PATH"));
        return Ok(());
    }
    let id = text(task, "id").unwrap_or_default();
    if id.is_empty() {
        return Ok(());
    }
    ctx.gc().call(&[
        "bd",
        "close",
        id,
        "--reason",
        &format!("Level at {head12}: {outcome}"),
    ])?;
    Ok(())
}

// --check.

fn check(ctx: &Ctx, unfinished: Option<&Progress>) -> Result<i32, Stop> {
    let commits = read_commits(ctx)?;
    let tasks = open_tasks(ctx)?;
    let head12 = short(&commits.head);
    let mut behind = false;
    if let Some(progress) = unfinished {
        say(&format!(
            "behind: a move to {} is unfinished at {}",
            short(&progress.head),
            progress.step
        ));
        behind = true;
    }
    if commits.pin != commits.head {
        say(&format!(
            "behind: the pin {} is not the head {head12}",
            short(&commits.pin)
        ));
        behind = true;
    }
    if let Some(differ) = &commits.differ {
        say(&format!(
            "behind: the installed programs {} differ from the head {head12} in {differ}",
            short(&commits.installed)
        ));
        behind = true;
        if waiting_task(&tasks)
            .is_some_and(|task| meta(task, "weforge.pin.head") == Some(commits.head.as_str()))
        {
            say(&format!(
                "recorded: a waiting task records the head {head12}"
            ));
        } else {
            say("unrecorded: no waiting task records it");
        }
    }
    if !behind {
        say(&format!("level: pin {head12} is the head"));
    }
    // Not one of the three commits, so the status does not change: the
    // `pin-level` check reads these lines.
    for name in path_overrides(&ctx.city)? {
        say(&format!(
            "override: {name} sets PATH; remove it once the installed build is level"
        ));
    }
    Ok(i32::from(behind))
}

// Progress.

fn read_progress(ctx: &Ctx) -> Result<Option<Progress>, Stop> {
    let file = ctx.state_file();
    let Ok(contents) = fs::read_to_string(&file) else {
        return Ok(None);
    };
    let value: Value = serde_json::from_str(&contents)
        .map_err(|error| Stop::Refused(format!("{}: {error}", file.display())))?;
    let field = |name: &str| text(&value, name).unwrap_or_default().to_string();
    Ok(Some(Progress {
        head: field("head"),
        branch: field("branch"),
        city_commit: field("city_commit"),
        proposal: field("proposal"),
        merged_commit: field("merged_commit"),
        routes: text(&value, "routes").map(str::to_owned),
        step: field("step"),
    }))
}

/// Write the progress whole, by rename.
fn write_progress(ctx: &Ctx, progress: &Progress) -> Result<(), Stop> {
    let file = ctx.state_file();
    let failed = |error: std::io::Error| Stop::Failed(format!("{}: {error}", file.display()));
    fs::create_dir_all(file.parent().unwrap_or(Path::new("."))).map_err(failed)?;
    let temporary = file.with_extension("json.tmp");
    let body = json!({
        "head": progress.head,
        "branch": progress.branch,
        "city_commit": progress.city_commit,
        "proposal": progress.proposal,
        "merged_commit": progress.merged_commit,
        "routes": progress.routes,
        "step": progress.step,
    });
    fs::write(&temporary, body.to_string()).map_err(failed)?;
    fs::rename(&temporary, &file).map_err(failed)
}

fn clear_progress(ctx: &Ctx) -> Result<(), Stop> {
    let file = ctx.state_file();
    match fs::remove_file(&file) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(Stop::Failed(format!("{}: {error}", file.display()))),
    }
}

/// Finish a move an earlier run left: merge an open proposal, bring the
/// running checkout to the merged commit, install and apply in the running
/// city, and only then clear the record. A proposal that cannot merge has its
/// record dropped instead, and the run goes on.
fn resume(ctx: &Ctx, mut progress: Progress) -> Result<(), Stop> {
    let file = ctx.state_file();
    let refuse = |why: &str| Stop::Refused(format!("{}: {why}; look at it", file.display()));
    match progress.step.as_str() {
        "proposed" if progress.proposal.is_empty() => {
            return Err(refuse("a proposed move names no proposal"));
        }
        "proposed" | "merged" | "level" => {}
        other => {
            return Err(refuse(&format!(
                "the step {other:?} is not one this program writes"
            )));
        }
    }
    if progress.step == "proposed" {
        progress.merged_commit = match merge(ctx, &ctx.city, &progress) {
            Ok(commit) => commit,
            Err(unmerged) => match settle(ctx, &progress, unmerged.refused.as_deref())? {
                Settled::Merged(commit) => commit,
                Settled::Dropped => return Ok(()),
                Settled::Kept => return Err(unmerged.error),
            },
        };
        progress.step = "merged".into();
        write_progress(ctx, &progress)?;
    }
    if progress.step == "merged" {
        // A forge may write the merged commit itself, as a squash does: this
        // read brings it into the city before the checkout moves to it.
        default_head(ctx)?;
        move_running(ctx, &progress, None)?;
        progress.step = "level".into();
        write_progress(ctx, &progress)?;
    }
    if progress.step == "level" {
        finish_in_city(ctx)?;
    }
    clear_progress(ctx)?;
    say(&format!(
        "moved: resumed the move to {}",
        short(&progress.head)
    ));
    Ok(())
}

/// Why the recorded proposal gave no merged commit.
struct Unmerged {
    /// The forge's refusal, when it was one.
    refused: Option<String>,
    error: Stop,
}

impl Unmerged {
    fn failed(error: Stop) -> Unmerged {
        Unmerged {
            refused: None,
            error,
        }
    }
}

/// `weforge-forge`'s answer in `repo`, exit 3 being its refusal with a reason.
fn ask_forge(env: &Env, repo: &Path, words: &[OsString]) -> Result<(process::Output, Value), Stop> {
    let mut args = argv!["--repo", repo].to_vec();
    args.extend_from_slice(words);
    let output = call(env, repo, "weforge-forge", &args, &[3])?;
    let answer = serde_json::from_str(&output.stdout)
        .map_err(|error| Stop::Failed(format!("weforge-forge: {error}")))?;
    Ok((output, answer))
}

fn refusal(output: &process::Output) -> Stop {
    Stop::Failed(format!("weforge-forge exited 3: {}", output.stdout.trim()))
}

/// Merge the recorded proposal once its checks have ended, at the commit this
/// program proposed and no other, and read the merged commit. Where the forge
/// merges only reviewed work, it is told what is true of this change: a program
/// made it and no session read it.
fn merge(ctx: &Ctx, repo: &Path, progress: &Progress) -> Result<String, Unmerged> {
    let ask = |verb: &str, option: &str, value: &OsStr| {
        let words = argv![
            verb,
            &progress.proposal,
            "--head",
            &progress.city_commit,
            option,
            value
        ];
        let (output, answer) = ask_forge(ctx.env, repo, &words).map_err(Unmerged::failed)?;
        if output.status == 3 {
            return Err(Unmerged {
                refused: text(&answer, "refused").map(str::to_string),
                error: refusal(&output),
            });
        }
        Ok(answer)
    };
    // The wait's own 300 seconds sit well inside the order's timeout.
    let wait = ["state", &progress.proposal, "--wait"];
    forge(ctx.env, repo, &wait).map_err(Unmerged::failed)?;
    // A run by hand may have no `GC_CITY`, so the merge is told its city.
    let merge = || ask("merge", "--city", ctx.city.as_os_str());
    let answer = match merge() {
        Err(unmerged) if unmerged.refused.as_deref() == Some("unreviewed") => {
            ask("unread", "--to", OsStr::new(&progress.head))?;
            merge()?
        }
        answer => answer?,
    };
    text(&answer, "merged_commit")
        .map(str::to_string)
        .ok_or_else(|| Unmerged::failed(Stop::Failed("the forge named no merged commit".into())))
}

/// What a recorded proposal that did not merge calls for.
enum Settled {
    /// The forge holds it merged: finish the move.
    Merged(String),
    /// Its record is dropped: the run goes on.
    Dropped,
    /// Nothing is decided: the next run tries the merge again.
    Kept,
}

/// Read why the recorded proposal did not merge. One the forge holds merged is
/// finished, and one closed without a merge is held. An open one the default
/// branch has moved past, still ending in the factory's own commit, is deleted,
/// and the run makes the move again. Any other that cannot merge is told once
/// and holds the head; the proposal is left as it is, since it may hold a
/// commit the factory did not make. A reading that fails decides nothing.
fn settle(ctx: &Ctx, progress: &Progress, refused: Option<&str>) -> Result<Settled, Stop> {
    let proposal = OsStr::new(&progress.proposal);
    let Ok(state) = forge(ctx.env, &ctx.city, &[OsStr::new("state"), proposal]) else {
        return Ok(Settled::Kept);
    };
    let held = |reason: &str| hold(ctx, progress, reason).map(|()| Settled::Dropped);
    match text(&state, "status").unwrap_or_default() {
        "open" => {}
        // The operator's merge: the forge's `merge` refuses it all the same.
        "merged" => {
            return Ok(match text(&state, "merged_commit") {
                Some(commit) => Settled::Merged(commit.to_string()),
                None => Settled::Kept,
            });
        }
        "" => return Ok(Settled::Kept),
        closed => return held(closed),
    }
    let Ok(moved) = target_moved(ctx, &progress.city_commit) else {
        return Ok(Settled::Kept);
    };
    let ours = text(&state, "head") == Some(progress.city_commit.as_str());
    if moved && ours {
        // The record goes first: a deleted proposal it still named would be
        // merged, and fail, in every later run.
        clear_progress(ctx)?;
        say(&format!(
            "dropped: proposal {}, which the target moved past",
            progress.proposal
        ));
        if let Err(error) = forge(ctx.env, &ctx.city, &[OsStr::new("delete"), proposal]) {
            say(&format!(
                "left: proposal {} stays open: {error}",
                progress.proposal
            ));
        }
        return Ok(Settled::Dropped);
    }
    match refused {
        // Refusals that say not yet: the operator's merge, checks to finish or
        // run again, the repository's rules.
        Some("operator-merge" | "ci-pending" | "ci-failed" | "blocked") => Ok(Settled::Kept),
        // The head moved and reads as the factory's commit again.
        Some("head-moved") if ours => Ok(Settled::Kept),
        Some(reason) => held(reason),
        None => Ok(Settled::Kept),
    }
}

/// The head of the city's default branch on the forge, fetched into the city.
fn default_head(ctx: &Ctx) -> Result<String, Stop> {
    let answer = forge(ctx.env, &ctx.city, &[OsStr::new("default-branch")])?;
    text(&answer, "head")
        .map(str::to_string)
        .ok_or_else(|| Stop::Failed("the city's default branch has no head".into()))
}

/// Whether the default branch holds a commit `proposed` lacks and lacks
/// `proposed` itself, so that it cannot be fast-forwarded to it.
fn target_moved(ctx: &Ctx, proposed: &str) -> Result<bool, Stop> {
    let head = default_head(ctx)?;
    let holds = |ancestor: &str, descendant: &str| {
        let rest = [
            OsStr::new("merge-base"),
            OsStr::new("--is-ancestor"),
            OsStr::new(ancestor),
            OsStr::new(descendant),
        ];
        // Exit 1 says no; a commit the checkout lacks is an error.
        git(ctx.env, &ctx.city, &rest, &[1]).map(|output| output.status == 0)
    };
    Ok(!holds(&head, proposed)? && !holds(proposed, &head)?)
}

/// The forge will not merge the proposal and the move cannot be made again:
/// mail once, hold the head in a task and drop the record. The mail goes first,
/// since its key sends it once however often this is tried, and the record is
/// dropped only after both.
fn hold(ctx: &Ctx, progress: &Progress, reason: &str) -> Result<(), Stop> {
    let title = merge_refused_title(&progress.head);
    let description = merge_refused_description(&progress.proposal, &progress.head, reason);
    mail(ctx, "merge-refused", &progress.head, &title)?;
    create_task(
        ctx,
        &title,
        &description,
        json!({"weforge.pin.case": "merge-refused", "weforge.pin.head": progress.head}),
        None,
    )?;
    clear_progress(ctx)?;
    say(&format!(
        "failed: merge of {} at {}: {reason}",
        progress.proposal,
        short(&progress.head)
    ));
    Ok(())
}

fn install_in_city(ctx: &Ctx) -> Result<(), Stop> {
    ctx.gc().call(&["import", "install"])?;
    Ok(())
}

/// What the running city takes after its checkout has moved: the install, and
/// in a city of the policy's shape the apply.
fn finish_in_city(ctx: &Ctx) -> Result<(), Stop> {
    let installed = install_in_city(ctx);
    if models_active(ctx)? {
        refresh_models(ctx)?;
        installed.or_else(|_| install_in_city(ctx))?;
    } else if lead::has_policy(&ctx.city) {
        apply_policy(ctx)?;
        // An install fails where the city does not load, as on a fragment that
        // names an agent the city has since lost, which the apply mends.
        installed.or_else(|_| install_in_city(ctx))?;
    } else {
        installed?;
    }
    // A move leaves the old pack's clone in the cache, which is no failure.
    if let Err(Stop::Failed(error) | Stop::Refused(error)) =
        ctx.gc().call(&["import", "prune", "--apply"])
    {
        say(&error);
    }
    Ok(())
}

/// Bring the running checkout to the merged commit with the new pack's routes
/// led in ahead of it. Routes that cannot be led in stop the move.
fn move_running(ctx: &Ctx, progress: &Progress, copy: Option<&Path>) -> Result<(), Stop> {
    if models_active(ctx)? {
        let take = |next: &Path| {
            in_force::move_to(&ctx.city, next, ctx.env, || {
                bring_level(ctx, &progress.branch, &progress.merged_commit)
            })
            .map_err(models_failed)?
        };
        return match copy {
            Some(copy) => take(copy),
            None => with_copy(ctx, &progress.merged_commit, &progress.head, |copy| {
                write_site(&ctx.city, copy, "weforge-pin-rigs").map_err(failed)?;
                in_force::install_next(&ctx.city, copy, ctx.env).map_err(models_failed)?;
                take(copy)
            }),
        };
    }
    let policy = |error: String| Stop::Failed(format!("policy: {error}"));
    // Routes that a run stopped short led in are put right first, so that a
    // move that fails puts back routes the pack here loads with.
    if lead::left(&ctx.city)
        && let Err(Stop::Failed(error) | Stop::Refused(error)) = apply_policy(ctx)
    {
        say(&error);
    }
    let led = progress
        .routes
        .as_deref()
        .map(|routes| lead::lead(&ctx.city, routes, ctx.env).map_err(policy))
        .transpose()?;
    let moved = bring_level(ctx, &progress.branch, &progress.merged_commit);
    if let Some(led) = led {
        let ended = if moved.is_ok() {
            led.settle()
        } else {
            led.back()
        };
        ended.map_err(policy)?;
    }
    moved
}

// The move.

enum Move {
    Moved,
    CheckFailed,
    Blocked,
}

/// How the steps inside the copy ended.
enum Inside {
    Done,
    /// The failing check's name and its output; recorded after the copy is gone.
    CheckFailed(String, String),
}

/// Fast-forward `repo`, which must be on `branch` with no change to a tracked
/// file, to `commit`. The reason is given when it cannot.
fn fast_forward(env: &Env, repo: &Path, branch: &str, commit: &str) -> Result<(), String> {
    let Some(current) = crate::calls::can_fast_forward(env, repo, branch, commit)? else {
        return Ok(());
    };
    if crate::merged::holds(env, repo, &current, commit) {
        return Err(format!("it has commits past {}", short(commit)));
    }
    crate::calls::merge_ff_only(env, repo, commit)
}

/// `fast_forward` of the running city, a failure of the move. A checkout that
/// already holds `commit`, pulled past it, is there: failing it would fail
/// every later run.
fn bring_level(ctx: &Ctx, branch: &str, commit: &str) -> Result<(), Stop> {
    if crate::merged::holds(ctx.env, &ctx.city, "HEAD", commit) {
        return Ok(());
    }
    fast_forward(ctx.env, &ctx.city, branch, commit).map_err(|reason| {
        Stop::Failed(format!(
            "the running checkout {} cannot move to {}: {reason}",
            ctx.city.display(),
            short(commit)
        ))
    })
}

fn move_pin(
    ctx: &Ctx,
    commits: &Commits,
    tasks: &[Value],
    overrides: &[String],
) -> Result<Move, Stop> {
    // 1. The import checkout holds the head on its default branch.
    if let Err(reason) = fast_forward(ctx.env, &commits.checkout, &commits.branch, &commits.head) {
        say(&format!(
            "blocked: {}: {reason}",
            commits.checkout.display()
        ));
        return Ok(Move::Blocked);
    }

    // 2. The scratch copy of the city, its rigs bound to empty directories.
    let base = forge(ctx.env, &ctx.city, &[OsStr::new("default-branch")])?;
    let base_commit = text(&base, "head")
        .ok_or_else(|| Stop::Failed("the city's default branch has no head".into()))?
        .to_string();
    let city_branch = text(&base, "branch").unwrap_or("main").to_string();
    match with_copy(ctx, &base_commit, &commits.head, |copy| {
        in_copy(ctx, commits, tasks, copy, &base_commit, &city_branch)
    })? {
        Inside::Done => Ok(Move::Moved),
        Inside::CheckFailed(name, output) => {
            record_failed_check(ctx, commits, overrides, &name, &output)?;
            Ok(Move::CheckFailed)
        }
    }
}

fn with_copy<T>(
    ctx: &Ctx,
    commit: &str,
    head: &str,
    run: impl FnOnce(&Path) -> Result<T, Stop>,
) -> Result<T, Stop> {
    let copy = ctx
        .city
        .join(format!(".gc/worktrees/{COPY_PREFIX}{}", short(head)));
    remove_worktree(ctx.env, &ctx.city, &copy);
    add_worktree(ctx.env, &ctx.city, &copy, commit)?;
    let result = run(&copy);
    stop_processes(ctx.env, PROC_VAR, &copy);
    remove_worktree(ctx.env, &ctx.city, &copy);
    result
}

// Gas City can recreate its generated Beads shim after Git removes the copy.
// The next pin run clears this remnant, even when the pin is already level.
fn remove_late_shims(worktrees: &Path) {
    let Ok(entries) = fs::read_dir(worktrees) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(head) = name
            .to_str()
            .and_then(|name| name.strip_prefix(COPY_PREFIX))
        else {
            continue;
        };
        if head.len() != 12 || !head.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            continue;
        }
        let copy = entry.path();
        let gc = copy.join(".gc");
        let scripts = gc.join("scripts");
        let shim = scripts.join("gc-beads-bd.sh");
        if entry.file_type().is_ok_and(|kind| kind.is_dir())
            && only_entry(&copy, ".gc", true)
            && only_entry(&gc, "scripts", true)
            && only_entry(&scripts, "gc-beads-bd.sh", false)
            && fs::read_to_string(&shim)
                .is_ok_and(|text| text.starts_with("#!/bin/sh\n# Generated by gc — do not edit."))
            && fs::remove_file(shim).is_ok()
        {
            // Nonrecursive removal leaves any concurrent write in place.
            let _ = fs::remove_dir(scripts);
            let _ = fs::remove_dir(gc);
            let _ = fs::remove_dir(copy);
        }
    }
}

fn only_entry(dir: &Path, name: &str, directory: bool) -> bool {
    let Ok(mut entries) = fs::read_dir(dir) else {
        return false;
    };
    matches!(entries.next(), Some(Ok(entry)) if entry.file_name() == name
        && entry.file_type().is_ok_and(|kind| if directory { kind.is_dir() } else { kind.is_file() }))
        && entries.next().is_none()
}

/// A check failed in the copy: hold the head in a task and mail once.
fn record_failed_check(
    ctx: &Ctx,
    commits: &Commits,
    overrides: &[String],
    name: &str,
    output: &str,
) -> Result<(), Stop> {
    let head12 = short(&commits.head);
    let title = check_failed_title(&commits.head);
    let description = check_failed_description(name, &commits.head, output);
    let mut metadata = json!({
        "weforge.pin.case": "check-failed",
        "weforge.pin.head": commits.head,
        "weforge.pin.installed": commits.installed,
    });
    if !overrides.is_empty() {
        metadata["weforge.pin.overrides"] = json!(overrides.join(","));
    }
    create_task(ctx, &title, &description, metadata, None)?;
    mail(ctx, "check-failed", &commits.head, &title)?;
    say(&format!("failed: {name} at {head12}"));
    Ok(())
}

/// A refusal made after step 1 has changed the import checkout is a failure:
/// exit 2 is kept for refusals made before anything changes.
fn failed(error: Stop) -> Stop {
    match error {
        Stop::Refused(message) => Stop::Failed(message),
        other => other,
    }
}

/// Steps 2 to 7, inside the copy.
fn in_copy(
    ctx: &Ctx,
    commits: &Commits,
    tasks: &[Value],
    copy: &Path,
    base: &str,
    city_branch: &str,
) -> Result<Inside, Stop> {
    let head12 = short(&commits.head).to_string();
    write_site(&ctx.city, copy, "weforge-pin-rigs").map_err(failed)?;

    let lock = copy.join("packs.lock");
    let locked = fs::read_to_string(&lock).unwrap_or_default();

    // 3. The twelve version lines, and nothing else.
    for name in ["pack.toml", "city.toml"] {
        let file = copy.join(name);
        let old = fs::read_to_string(&file)
            .map_err(|error| Stop::Failed(format!("{}: {error}", file.display())))?;
        let new = rewrite_versions(&old, &commits.head).map_err(failed)?;
        fs::write(&file, new)
            .map_err(|error| Stop::Failed(format!("{}: {error}", file.display())))?;
    }

    // 4. The checks, in the copy, naming no city but the copy.
    let copy_env = copy_env(ctx.env);
    let models = models_active(ctx)?;
    let original = if models {
        match in_force::stage_next(&ctx.city, copy, &copy_env) {
            Ok(config) => Some(config),
            Err(error) => return Ok(Inside::CheckFailed("models".into(), error)),
        }
    } else {
        None
    };
    let copy_arg = copy.to_string_lossy().into_owned();
    let checks: [(&str, Vec<&str>); 3] = [
        ("import install", vec!["import", "install"]),
        ("lint", vec!["lint", copy_arg.as_str()]),
        (
            "doctor",
            vec![
                "doctor",
                "--check-timeout",
                "5m",
                "--check",
                "weforge-method:formulas-win",
                "--check",
                "weforge-superpowers:formulas-win",
            ],
        ),
    ];
    let mut failure: Option<(&str, String)> = None;
    for (name, rest) in &checks {
        if models && *name == "import install" {
            continue;
        }
        let mut args = argv!["--city", copy].to_vec();
        args.extend(rest.iter().map(OsString::from));
        if let Err(error) = process::run(OsStr::new("gc"), &args, copy, &copy_env, &[]) {
            failure = Some((name, error.output));
            break;
        }
    }

    // Then the routes the new pack will need, while the copy holds it.
    let mut routes = None;
    if let Some(original) = original {
        fs::write(copy.join("city.toml"), original).map_err(|error| {
            Stop::Failed(format!("cannot restore the copy's city.toml: {error}"))
        })?;
    } else if failure.is_none() {
        match lead::ahead(&ctx.city, copy, &copy_env) {
            Ok(found) => routes = found,
            Err(error) => failure = Some(("routes", error)),
        }
    }

    // 5. The copy's own store processes.
    stop_processes(ctx.env, PROC_VAR, copy);

    if let Some((name, output)) = failure {
        return Ok(Inside::CheckFailed(name.to_string(), output));
    }

    // 6. The route audit, once per head, before the commit.
    let changed = changed_route(ctx.env, commits)?;
    if !changed.is_empty() && find(tasks, "route-audit", &commits.head).is_none() {
        let title = route_audit_title(&commits.head);
        let description = route_audit_description(
            &changed,
            &commits.pin,
            &commits.head,
            &gascity_pins(&ctx.city),
        );
        create_task(
            ctx,
            &title,
            &description,
            json!({"weforge.pin.case": "route-audit", "weforge.pin.head": commits.head}),
            Some("route-audit"),
        )?;
        mail(ctx, "route-audit", &commits.head, &title)?;
        say(&format!("opened: route-audit for {head12}"));
    }

    // 7. Commit, propose, merge, bring the running checkout level, install.
    let subject = format!("Move the WeForge packs' pin to {head12}");
    let date = committed_at(ctx.env, commits)?;
    if let Ok(installed) = fs::read_to_string(&lock) {
        fs::write(&lock, stamp_lock(&locked, &installed, &date))
            .map_err(|error| Stop::Failed(format!("{}: {error}", lock.display())))?;
    }
    let mut add = vec![OsStr::new("add"), OsStr::new("--")];
    let files: Vec<&str> = ["pack.toml", "city.toml", "packs.lock"]
        .into_iter()
        .filter(|name| copy.join(name).exists())
        .collect();
    add.extend(files.iter().map(OsStr::new));
    git(ctx.env, copy, &add, &[])?;
    let staged = ["diff", "--cached", "--quiet"].map(OsStr::new);
    if git(ctx.env, copy, &staged, &[1])?.status == 0 {
        // The default branch already holds the move, made by another since the
        // running checkout was brought level: there is nothing to propose.
        // Recorded as a merged move is, so that a later run finishes it.
        let mut progress = Progress {
            head: commits.head.clone(),
            branch: city_branch.to_string(),
            city_commit: base.to_string(),
            proposal: String::new(),
            merged_commit: base.to_string(),
            routes,
            step: "merged".into(),
        };
        write_progress(ctx, &progress)?;
        move_running(ctx, &progress, Some(copy))?;
        progress.step = "level".into();
        write_progress(ctx, &progress)?;
        finish_in_city(ctx)?;
        clear_progress(ctx)?;
        return Ok(Inside::Done);
    }
    let mut dated = ctx.env.clone();
    dated.insert("GIT_AUTHOR_DATE".into(), date.clone().into());
    dated.insert("GIT_COMMITTER_DATE".into(), date.into());
    git(
        &dated,
        copy,
        &[
            OsStr::new("commit"),
            OsStr::new("-q"),
            OsStr::new("-m"),
            OsStr::new(&subject),
        ],
        &[],
    )?;
    let commit = git(
        ctx.env,
        copy,
        &[OsStr::new("rev-parse"), OsStr::new("HEAD")],
        &[],
    )?
    .stdout
    .trim()
    .to_string();
    let body = copy.join(".gc/weforge-pin-body.md");
    fs::write(
        &body,
        format!(
            "Moves the WeForge packs' pin from {} to {}, the head of weforge-method's default branch.\n",
            short(&commits.pin),
            head12
        ),
    )
    .map_err(|error| Stop::Failed(format!("{}: {error}", body.display())))?;
    let done = |what: &str, next: &str, error: Stop| {
        Stop::Failed(format!(
            "step 7 failed after the commit {}: {error}; done: {what}; the next run {next}",
            short(&commit)
        ))
    };
    let restarts = "starts again from step 1";
    let resumes = "resumes from the recorded proposal";
    let branch = format!("pin-{head12}");
    let words = argv![
        "propose",
        "--head",
        &commit,
        "--base",
        base,
        "--title",
        &subject,
        "--body-file",
        &body,
        "--branch",
        &branch
    ];
    let proposal =
        propose(ctx, copy, &words).map_err(|error| done("the commit", restarts, error))?;
    let mut progress = Progress {
        head: commits.head.clone(),
        branch: city_branch.to_string(),
        city_commit: commit.clone(),
        proposal: proposal.clone(),
        merged_commit: String::new(),
        routes,
        step: "proposed".into(),
    };
    write_progress(ctx, &progress).map_err(|error| {
        done(
            "the commit and the proposal, which is open and not recorded",
            restarts,
            error,
        )
    })?;
    progress.merged_commit = merge(ctx, copy, &progress)
        .map_err(|unmerged| done("the commit and the proposal", resumes, unmerged.error))?;
    progress.step = "merged".into();
    write_progress(ctx, &progress)?;
    move_running(ctx, &progress, Some(copy)).map_err(|error| done("the merge", resumes, error))?;
    progress.step = "level".into();
    write_progress(ctx, &progress)?;
    finish_in_city(ctx).map_err(|error| done("the merge and the checkout", resumes, error))?;
    clear_progress(ctx)?;
    Ok(Inside::Done)
}

/// Propose the move's commit and return the proposal. One the pin's branch
/// still holds, made on an older city head, is withdrawn first.
fn propose(ctx: &Ctx, copy: &Path, words: &[OsString]) -> Result<String, Stop> {
    let (mut output, mut answer) = ask_forge(ctx.env, copy, words)?;
    if output.status == 3
        && text(&answer, "refused") == Some("proposal-exists")
        && let Some(older) = text(&answer, "id")
    {
        forge(ctx.env, copy, &["delete", older])?;
        (output, answer) = ask_forge(ctx.env, copy, words)?;
    }
    if output.status == 3 {
        return Err(refusal(&output));
    }
    text(&answer, "id")
        .map(str::to_string)
        .ok_or_else(|| Stop::Failed("the forge named no proposal".into()))
}

/// The pack head's committer date, as `YYYY-MM-DDTHH:MM:SSZ`. The move's commit
/// and its lock take it, so that a run that starts again on the same city head
/// makes the same commit, which the forge knows a lost proposal by.
fn committed_at(env: &Env, commits: &Commits) -> Result<String, Stop> {
    let mut utc = env.clone();
    utc.insert("TZ".into(), "UTC0".into());
    let args = [
        "log",
        "-1",
        "--date=format-local:%Y-%m-%dT%H:%M:%SZ",
        "--format=%cd",
        &commits.head,
    ];
    let output = git(&utc, &commits.checkout, &args, &[])?;
    Ok(output.stdout.trim().to_string())
}

/// The `packs.lock` the install wrote, with `date` as the `fetched` of each
/// entry it changed from `before`. An entry it left keeps its own, so that a
/// city that already holds the move has nothing to commit.
fn stamp_lock(before: &str, installed: &str, date: &str) -> String {
    let kept: BTreeSet<&str> = before.split("\n[").map(str::trim_end).collect();
    let fetched = format!("fetched = \"{date}\"");
    let entries: Vec<String> = installed
        .split("\n[")
        .map(|entry| {
            if kept.contains(entry.trim_end()) {
                return entry.to_string();
            }
            let lines: Vec<&str> = entry
                .split('\n')
                .map(|line| {
                    if line.starts_with("fetched = ") {
                        fetched.as_str()
                    } else {
                        line
                    }
                })
                .collect();
            lines.join("\n")
        })
        .collect();
    entries.join("\n[")
}

/// `text` with the `version` line of each import table set to `sha:<head>`,
/// refusing when any other line would change.
fn rewrite_versions(text: &str, head: &str) -> Result<String, Stop> {
    let version = format!("version = \"sha:{head}\"");
    let mut table = String::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut set: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            table = trimmed.to_string();
            if IMPORT_TABLES.contains(&table.as_str()) {
                seen.insert(table.clone());
            }
        }
        let key = trimmed.split('=').next().map(str::trim);
        if IMPORT_TABLES.contains(&table.as_str()) && key == Some("version") {
            set.insert(table.clone());
            out.push(version.clone());
        } else {
            out.push(line.to_string());
        }
    }
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    let before: Vec<&str> = text.lines().collect();
    let after: Vec<&str> = joined.lines().collect();
    let other = before.len() != after.len()
        || before
            .iter()
            .zip(&after)
            .any(|(old, new)| old != new && !old.trim_start().starts_with("version"));
    if other {
        return Err(Stop::Refused(
            "the rewrite of the version lines changes another line".into(),
        ));
    }
    if let Some(unpinned) = seen.difference(&set).next() {
        return Err(Stop::Refused(format!(
            "{unpinned} has no version line to move"
        )));
    }
    Ok(joined)
}

/// The paths a move from the pin to the head changes in the route.
fn changed_route(env: &Env, commits: &Commits) -> Result<Vec<String>, Stop> {
    let output = git(
        env,
        &commits.checkout,
        &[
            OsStr::new("diff"),
            OsStr::new("--name-only"),
            OsStr::new(&commits.pin),
            OsStr::new(&commits.head),
        ],
        &[],
    )?;
    Ok(output
        .stdout
        .lines()
        .filter(|path| on_route(path))
        .map(str::to_string)
        .collect())
}

/// The gascity packs' pin, from the city's `packs.lock`.
fn gascity_pins(city: &Path) -> String {
    let Ok(lock) = read_toml(&city.join("packs.lock")) else {
        return "unknown".into();
    };
    let pins: BTreeSet<String> = lock
        .get("packs")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flatten()
        .filter(|(key, _)| key.contains("gascity-packs"))
        .filter_map(|(_, entry)| entry.get("commit").and_then(toml::Value::as_str))
        .map(str::to_string)
        .collect();
    if pins.is_empty() {
        "unknown".into()
    } else {
        pins.into_iter().collect::<Vec<_>>().join(", ")
    }
}
