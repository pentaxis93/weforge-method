//! Start a hand in a change's worktree: make the worktree, start the hand
//! session in it with the slug as its alias, and attach.
//!
//! Exit 0 done, 1 failed (git, gc or the forge), 2 usage or refused.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::calls::{git, list_worktrees};
use crate::capacity::table::{self, Table};
use crate::charge::{self, Works};
use crate::policy::resolve::{self, Move, Resolved};
use crate::policy::{CODEX_HAND, HAND, KINDS, hands, matches_role, room, tier_name};

mod models;
use crate::{identity, litter, process, state, workspace};

type Env = HashMap<OsString, OsString>;

/// What the command was asked for.
pub struct Args {
    /// A rig's name, or `city`.
    pub target: String,
    /// The feature's slug.
    pub slug: String,
    /// The repository, for `city` only.
    pub repo: Option<PathBuf>,
    /// The city, when `GC_CITY` does not name it.
    pub city: Option<PathBuf>,
    /// Create the session without attaching to it.
    pub no_attach: bool,
    /// The kind of work, where the hand's bead does not tell it.
    pub kind: Option<String>,
    /// The Mayor's move of the kind's tier, with its reason.
    pub moved: Option<Move>,
    pub change: crate::models::start::Change,
}

/// Why the command stopped: refused (exit 2) or failed (exit 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    Refused(String),
    Failed(String),
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stop::Refused(message) | Stop::Failed(message) => f.write_str(message),
        }
    }
}

impl From<process::CommandError> for Stop {
    fn from(error: process::CommandError) -> Stop {
        Stop::Failed(error.to_string())
    }
}

macro_rules! argv {
    ($($arg:expr),* $(,)?) => { [$(OsString::from($arg)),*] };
}

/// Where the hand works and what it is called.
pub struct Target {
    /// The repository the worktree belongs to.
    pub repo: PathBuf,
    /// The directory the change's worktree goes in.
    pub worktrees: PathBuf,
    /// The session's template: `<rig>/weforge-method.hand` or `weforge-method.hand`.
    pub template: String,
    /// The session's alias: `<rig>/weforge-method.<slug>` or `weforge-method.<slug>`.
    pub alias: String,
}

/// Run the command; the status is its exit code.
pub fn run(args: Args, env: &Env) -> i32 {
    match start(&args, env) {
        Ok(()) => 0,
        Err(Stop::Refused(message)) => {
            eprintln!("hand: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("hand: {message}");
            1
        }
    }
}

fn start(args: &Args, env: &Env) -> Result<(), Stop> {
    let here = std::env::current_dir().map_err(|error| Stop::Failed(error.to_string()))?;
    check_slug(&args.slug, &here, env)?;
    let city = find_city(args, env)?;
    let mut target = resolve_target(args, &city, &here, env)?;
    let using_models = crate::models::in_force::active(&city).map_err(Stop::Failed)?;
    let policy = if using_models {
        None
    } else {
        read_policy(&city)?
    };
    if !using_models && (args.change.on.is_some() || args.change.tier.is_some()) {
        return Err(Stop::Refused(
            "--on and --tier need weforge-models in force; use --move for the old policy".into(),
        ));
    }
    // Keep the alias lookup, kind record and session creation together, and
    // keep a clear of the same alias out.
    let start_lock = start_lock(&city, &target.alias).map_err(Stop::Failed)?;
    let (session, new_hand) = if using_models {
        let listing = session_list(&city, &here, env)?;
        let session = open_session(&listing, &target.alias);
        let new_hand = models::plan(args, &city, &target, session, &here, env)?;
        (
            session
                .and_then(|session| session["id"].as_str())
                .map(str::to_owned),
            new_hand,
        )
    } else {
        (None, None)
    };
    // Settle the kind before anything is made.
    let started = match &policy {
        Some(table) => Some(plan_start(table, args, &city, &target, &here, env)?),
        None if using_models => None,
        None => {
            if args.kind.is_some() || args.moved.is_some() || args.change.reason.is_some() {
                return Err(Stop::Refused(
                    "--kind and --move need a policy: the city has no capacity.toml".into(),
                ));
            }
            None
        }
    };
    // Commits under a person's name would follow a start that could not set the
    // factory's.
    identity::write(&target.repo, env).map_err(Stop::Failed)?;
    // The worktrees directory is often a link; the path printed, and the one
    // git lists, is the real one.
    fs::create_dir_all(&target.worktrees)
        .map_err(|error| Stop::Failed(format!("{}: {error}", target.worktrees.display())))?;
    let worktree = fs::canonicalize(&target.worktrees)
        .map_err(|error| Stop::Failed(format!("{}: {error}", target.worktrees.display())))?
        .join(format!("weforge-method.{}", args.slug));
    let (made, branch) = ensure_worktree(&target, &worktree, &args.slug, env)?;
    say(&format!(
        "worktree: {} {}",
        worktree.display(),
        if made { "made" } else { "reused" }
    ));
    say(&format!(
        "branch: {} {}",
        args.slug,
        if branch { "made" } else { "existing" }
    ));
    // A session's files are no work, and the piece's scratch is here.
    litter::exclude(env, &target.repo)?;
    if let Some(dir) = workspace::scratch(env).map_err(Stop::Failed)? {
        let dir = dir.join(&args.slug);
        fs::create_dir_all(&dir)
            .map_err(|error| Stop::Failed(format!("{}: {error}", dir.display())))?;
        say(&format!("scratch: {}", dir.display()));
    }
    let existing = match &started {
        Some(started) => started.existing.clone(),
        None if using_models => session,
        None => find_session(&city, &target.alias, &here, env)?,
    };
    if let (Some(table), Some(started)) = (&policy, &started) {
        record_kind(table, started, args, &city, &target, &here, env)?;
    }
    if started
        .and_then(|start| start.resolved)
        .is_some_and(|resolved| resolved.provider == "codex")
    {
        target.template = hand_template(&args.target, CODEX_HAND);
    }
    if let Some(hand) = &new_hand {
        let harness = crate::harness::named(&hand.choice.run.harness).unwrap();
        target.template = hand_template(&args.target, harness.hand_template);
        hand.record(args, &city, &here, env)?;
    }
    let launch = match (existing.as_deref(), new_hand.as_ref()) {
        (Some(id), _) => Launch::Existing(id),
        (None, Some(hand)) => Launch::New(hand),
        (None, None) => Launch::Legacy,
    };
    let outcome = start_or_attach(args, &city, &target, launch, &here, env, start_lock)?;
    say(&format!("session: {} {outcome}", target.alias));
    say(&format!("mail: {}", target.alias));
    Ok(())
}

/// The lock on one alias, which a hand's start and its clear hold.
pub fn start_lock(city: &Path, alias: &str) -> Result<fs::File, String> {
    let table = table::load(city).ok();
    let dir = table.map_or_else(|| state::city_dir(city), |table| table.dir(city));
    hands::session_lock(&dir, alias)
}

/// Whether the command takes `--kind` in `city`, which it does only where a
/// `capacity.toml` gives it a policy. A program that starts hands in any city
/// passes a kind only where this holds.
pub fn takes_kind(city: &Path) -> Result<bool, String> {
    if crate::models::in_force::active(city)? {
        return Ok(true);
    }
    if !city.join("capacity.toml").exists() {
        return Ok(false);
    }
    table::load(city).map(|_| true)
}

/// Read the table. A city with no `capacity.toml` has no policy.
fn read_policy(city: &Path) -> Result<Option<Box<Table>>, Stop> {
    if !city.join("capacity.toml").exists() {
        return Ok(None);
    }
    table::load(city)
        .map(|table| Some(Box::new(table)))
        .map_err(Stop::Failed)
}

/// What the policy check settled before the worktree is made.
struct Started {
    /// The open session for the alias, if there is one.
    existing: Option<String>,
    resolved: Option<Resolved>,
    works: Option<Works>,
    /// The bead the Mayor's move is written on.
    bead: Option<String>,
    /// Whether that bead is in the rig's store and not the city's.
    bead_in_rig: bool,
}

/// A bead assigned to the alias, with the store it was found in.
struct Charge {
    bead: Value,
    /// In the rig's store; false is the city's.
    in_rig: bool,
}

/// Who is starting the hand, from `GC_ALIAS` (Decision 18): the Mayor's
/// session has the alias `mayor`, a person at a terminal has none, and any
/// other session is another agent's.
#[derive(PartialEq, Eq)]
enum Caller {
    Mayor,
    Person,
    Session,
}

fn caller(env: &Env) -> Caller {
    match env
        .get(OsStr::new("GC_ALIAS"))
        .and_then(|alias| alias.to_str())
    {
        None | Some("") => Caller::Person,
        Some("mayor") => Caller::Mayor,
        Some(_) => Caller::Session,
    }
}

/// The kinds any session may give a hand; the rest are the Mayor's and a
/// person's alone.
const OPEN_KINDS: [&str; 4] = ["research", "implement", "review", "critique"];

/// The kind a bead's phase gives.
fn kind_of_phase(phase: &str) -> Option<&'static str> {
    match phase {
        "brainstorm" => Some("design"),
        "plan" => Some("plan"),
        "build" => Some("implement"),
        "deploy" => Some("deploy"),
        _ => None,
    }
}

/// The beads the alias holds, open, in progress or blocked: in the city's store
/// and, for a rig's hand, in the rig's too, since the Mayor assigns a charge in
/// either. A hand whose work waits keeps its charge, so it is restarted on it.
fn alias_beads(
    args: &Args,
    city: &Path,
    alias: &str,
    here: &Path,
    env: &Env,
) -> Result<Vec<Charge>, Stop> {
    let mut found = Vec::new();
    let scopes: &[bool] = if args.target == "city" {
        &[false]
    } else {
        &[false, true]
    };
    for &in_rig in scopes {
        let mut rest = bead_store(args, in_rig);
        rest.extend([
            "list",
            "--assignee",
            alias,
            "--status",
            "open,in_progress,blocked",
            "--json",
            "-n",
            "0",
        ]);
        let listed = gc_json(city, &rest, here, env)?;
        let beads = listed
            .as_array()
            .ok_or_else(|| Stop::Failed("gc bd list did not return beads".into()))?;
        found.extend(beads.iter().cloned().map(|bead| Charge { bead, in_rig }));
    }
    Ok(found)
}

/// The phase a bead carries, from its `phase:<name>` label.
fn phase_of(bead: &Value) -> Option<String> {
    bead["labels"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .find_map(|label| label.strip_prefix("phase:"))
        .map(str::to_owned)
}

/// Settle the hand's kind and tier, refusing before anything is made.
fn plan_start(
    table: &Table,
    args: &Args,
    city: &Path,
    target: &Target,
    here: &Path,
    env: &Env,
) -> Result<Started, Stop> {
    let alias = &target.alias;
    let existing = find_session(city, alias, here, env)?;
    if let Some(id) = &existing {
        if args.kind.is_some() || args.moved.is_some() || args.change.reason.is_some() {
            return Err(Stop::Refused(format!(
                "{alias} has an open session, which keeps the tier it started with: \
                 --kind, --move and --reason are for a new session"
            )));
        }
        check_recorded_kind(table, args, city, alias, id, here, env)?;
        return Ok(Started {
            existing,
            resolved: None,
            works: None,
            bead: None,
            bead_in_rig: false,
        });
    }

    if args.change.reason.is_some() && args.moved.is_none() {
        return Err(Stop::Refused("--reason goes with --move".into()));
    }
    if let Some(kind) = &args.kind {
        if !KINDS.contains(&kind.as_str()) {
            return Err(Stop::Refused(format!(
                "{kind:?} is not a kind of work; the kinds are {}",
                KINDS.join(", ")
            )));
        }
        if matches!(kind.as_str(), "orchestrate" | "upkeep") {
            return Err(Stop::Refused(format!(
                "a hand is never of kind {kind}: that is the standing sessions' and the janitor's"
            )));
        }
        if !OPEN_KINDS.contains(&kind.as_str()) && caller(env) == Caller::Session {
            return Err(Stop::Refused(format!(
                "--kind {kind} is taken only from the Mayor or a person; \
                 a session may give {}",
                OPEN_KINDS.join(", ")
            )));
        }
    }
    if args.moved.is_some() {
        if args
            .change
            .reason
            .as_deref()
            .is_none_or(|reason| reason.trim().is_empty())
        {
            return Err(Stop::Refused("--move needs --reason".into()));
        }
        if caller(env) == Caller::Session {
            return Err(Stop::Refused(
                "--move is the Mayor's or a person's: this session is neither".into(),
            ));
        }
    }

    let beads = alias_beads(args, city, alias, here, env)?;
    if beads.len() > 1 {
        return Err(Stop::Refused(format!(
            "{} beads are assigned to {alias}; a hand works one charge",
            beads.len()
        )));
    }
    let charge = beads.first();
    let bead = charge.map(|charge| &charge.bead);
    let phase_kind = bead
        .and_then(phase_of)
        .and_then(|phase| kind_of_phase(&phase));
    let kind = match (phase_kind, &args.kind) {
        (Some(from_phase), Some(named)) => {
            return Err(Stop::Refused(format!(
                "the bead's phase gives kind {from_phase}; --kind {named} cannot go round it"
            )));
        }
        (Some(from_phase), None) => from_phase.to_owned(),
        (None, Some(named)) => named.clone(),
        (None, None) => {
            return Err(Stop::Refused(if bead.is_some() {
                format!(
                    "the bead assigned to {alias} carries no phase that gives a kind: pass --kind"
                )
            } else {
                format!("no bead is assigned to {alias} yet: pass --kind")
            }));
        }
    };
    let bead_id = bead.and_then(|bead| bead["id"].as_str()).map(str::to_owned);
    if args.moved.is_some() && bead_id.is_none() {
        return Err(Stop::Refused(format!(
            "--move is written on the hand's bead, and none is assigned to {alias}"
        )));
    }
    let works = charge_works(charge, args, city, alias, here, env)?;
    // Keep Remote Control available unless the charge says the hand works alone.
    let provider = (works != Some(Works::Alone)).then_some("claude");
    let resolved =
        resolve::resolve(table, city, &kind, provider, args.moved).map_err(Stop::Refused)?;
    if !matches!(resolved.provider.as_str(), "claude" | "codex") {
        return Err(Stop::Refused(format!(
            "kind {kind} resolves to {}, which has no hand template",
            resolved.provider
        )));
    }
    if resolved.provider == "codex" {
        room::codex_allows(env).map_err(Stop::Refused)?;
    }
    Ok(Started {
        existing: None,
        resolved: Some(resolved),
        works,
        bead: bead_id,
        bead_in_rig: charge.is_some_and(|charge| charge.in_rig),
    })
}

fn charge_works(
    charge: Option<&Charge>,
    args: &Args,
    city: &Path,
    alias: &str,
    here: &Path,
    env: &Env,
) -> Result<Option<Works>, Stop> {
    let Some(charge) = charge else {
        return Ok(None);
    };
    let Some(id) = charge.bead["id"].as_str() else {
        return Ok(None);
    };
    if charge.bead["comment_count"].as_u64() == Some(0) {
        return Ok(None);
    }
    let mut query = bead_store(args, charge.in_rig);
    query.extend(["comments", id, "--json"]);
    let comments = gc_json(city, &query, here, env)?;
    let comments = comments
        .as_array()
        .ok_or_else(|| Stop::Failed(format!("gc bd comments did not return comments on {id}")))?;
    Ok(charge::record(comments, alias).map(|charge| charge.works))
}

/// An open session whose recorded kind is not the one its bead's phase now
/// gives is refused, as is handing an open Codex session to a person.
fn check_recorded_kind(
    table: &Table,
    args: &Args,
    city: &Path,
    alias: &str,
    session_id: &str,
    here: &Path,
    env: &Env,
) -> Result<(), Stop> {
    let Some(entry) = hands::get(&table.dir(city), alias).map_err(Stop::Failed)? else {
        return Ok(());
    };
    if entry.session.as_deref().is_some_and(|id| id != session_id) {
        return Ok(());
    }
    let beads = alias_beads(args, city, alias, here, env)?;
    let [charge] = beads.as_slice() else {
        return Ok(());
    };
    if entry.provider == "codex"
        && charge_works(Some(charge), args, city, alias, here, env)? == Some(Works::WithPerson)
    {
        return Err(Stop::Refused(format!(
            "{alias} runs on Codex, and its charge now says Works: with a person. Run `gc session close {alias}` and start the hand again for Claude Remote Control"
        )));
    }
    if let Some(from_phase) = phase_of(&charge.bead).and_then(|phase| kind_of_phase(&phase))
        && from_phase != entry.kind
    {
        return Err(Stop::Refused(format!(
            "{alias} runs as kind {}, and its bead's phase now gives {from_phase}: \
             run `gc session close {alias}` and start the hand again",
            entry.kind
        )));
    }
    Ok(())
}

/// Write the move, the record and the kind line, after the worktree and
/// before the session starts.
fn record_kind(
    table: &Table,
    started: &Started,
    args: &Args,
    city: &Path,
    target: &Target,
    here: &Path,
    env: &Env,
) -> Result<(), Stop> {
    let Some(resolved) = &started.resolved else {
        return Ok(());
    };
    let way = match args.moved {
        Some(Move::Up) => Some("up"),
        Some(Move::Down) => Some("down"),
        None => None,
    };
    if let (Some(way), Some(bead), Some(reason)) = (way, &started.bead, &args.change.reason) {
        // The comment and the mark go to the store the bead is in.
        let base = bead_store(args, started.bead_in_rig);
        let comment = format!("Policy move: {} one tier {way}: {reason}", resolved.kind);
        let mut comments = base.clone();
        comments.extend(["comments", "add", bead, &comment]);
        call(env, here, "gc", &gc_args(city, &comments), &[])?;
        let mark = format!("weforge.policy.moved={}:{way}", resolved.kind);
        let mut update = base;
        update.extend(["update", bead, "--set-metadata", &mark]);
        call(env, here, "gc", &gc_args(city, &update), &[])?;
    }
    let at = crate::clock::now(env).map_err(|error| Stop::Failed(error.to_string()))?;
    hands::write(
        &table.dir(city),
        &target.alias,
        hands::Entry {
            kind: resolved.kind.clone(),
            provider: resolved.provider.clone(),
            session: None,
            works: started.works,
            moved: way.map(str::to_owned),
            at: at.to_string(),
        },
    )
    .map_err(Stop::Failed)?;
    say(&format!(
        "kind: {} {} {}@{}{}",
        resolved.kind,
        tier_name(resolved.tier),
        resolved.model,
        resolved.effort,
        way.map(|way| format!(" moved {way}")).unwrap_or_default()
    ));
    Ok(())
}

fn bead_store(args: &Args, in_rig: bool) -> Vec<&str> {
    let mut scope = vec!["bd"];
    if in_rig {
        scope.extend(["--rig", &args.target]);
    }
    scope
}

fn say(line: &str) {
    println!("{line}");
    let _ = std::io::stdout().flush();
}

fn call(
    env: &Env,
    cwd: &Path,
    program: &str,
    args: &[OsString],
    allowed: &[i32],
) -> Result<process::Output, Stop> {
    Ok(process::run(OsStr::new(program), args, cwd, env, allowed)?)
}

/// A slug is a valid branch name and one path component.
pub fn check_slug(slug: &str, here: &Path, env: &Env) -> Result<(), Stop> {
    if slug.contains('/') {
        return Err(Stop::Refused(format!("the slug {slug:?} holds a slash")));
    }
    // `--branch` expands `@{-N}` to the branch last checked out, so the slug
    // is a branch name only when git prints it back unchanged.
    let valid = process::run(
        OsStr::new("git"),
        &argv!["check-ref-format", "--branch", slug],
        here,
        env,
        &(1..=255).collect::<Vec<_>>(),
    )
    .map(|output| output.status == 0 && output.stdout.trim() == slug)
    .unwrap_or(false);
    if valid && !slug.starts_with('-') {
        Ok(())
    } else {
        Err(Stop::Refused(format!(
            "the slug {slug:?} is not a valid branch name"
        )))
    }
}

/// The city: `--city`, else `GC_CITY`.
fn find_city(args: &Args, env: &Env) -> Result<PathBuf, Stop> {
    args.city
        .clone()
        .or_else(|| {
            env.get(OsStr::new("GC_CITY"))
                .filter(|city| !city.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| Stop::Refused("the city is unknown: set GC_CITY or pass --city".into()))
}

/// `resolve_target`: the repository, the worktrees directory and the names of
/// the hand session, from a rig's entry in the city or from `--repo`.
pub fn resolve_target(args: &Args, city: &Path, here: &Path, env: &Env) -> Result<Target, Stop> {
    if args.target == "city" {
        let repo = args
            .repo
            .clone()
            .ok_or_else(|| Stop::Refused("city needs --repo <path>".into()))?;
        let is_repository = process::run(
            OsStr::new("git"),
            &argv!["-C", &repo, "rev-parse", "--git-dir"],
            here,
            env,
            &(1..=255).collect::<Vec<_>>(),
        )
        .map(|output| output.status == 0)
        .unwrap_or(false);
        if !is_repository {
            return Err(Stop::Refused(format!(
                "{} is not a git repository",
                repo.display()
            )));
        }
        return Ok(Target {
            repo,
            worktrees: city.join(".gc/worktrees"),
            template: hand_template(&args.target, HAND),
            alias: format!("weforge-method.{}", args.slug),
        });
    }
    if args.repo.is_some() {
        return Err(Stop::Refused("--repo is for city only".into()));
    }
    let listing = crate::rigs::listing_or(city, || {
        gc_json(city, &["rig", "list", "--json"], here, env)
    })?;
    let rig = listing["rigs"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|rig| {
            rig["name"].as_str() == Some(args.target.as_str()) && rig["hq"].as_bool() != Some(true)
        })
        .ok_or_else(|| Stop::Refused(format!("no rig named {}", args.target)))?;
    let path = rig["path"]
        .as_str()
        .filter(|path| !path.is_empty())
        .ok_or_else(|| Stop::Failed(format!("the rig {} lists no path", args.target)))?;
    let repo = PathBuf::from(path);
    Ok(Target {
        worktrees: repo.join("worktrees"),
        repo,
        template: hand_template(&args.target, HAND),
        alias: format!("{}/weforge-method.{}", args.target, args.slug),
    })
}

fn gc_args(city: &Path, rest: &[&str]) -> Vec<OsString> {
    let mut full = argv!["--city", city].to_vec();
    full.extend(rest.iter().map(OsString::from));
    full
}

fn hand_template(target: &str, template: &str) -> String {
    if target == "city" {
        template.to_owned()
    } else {
        format!("{target}/{template}")
    }
}

fn gc_json(city: &Path, rest: &[&str], here: &Path, env: &Env) -> Result<Value, Stop> {
    let output = call(env, here, "gc", &gc_args(city, rest), &[])?;
    serde_json::from_str(&output.stdout)
        .map_err(|error| Stop::Failed(format!("gc {}: {error}", rest.join(" "))))
}

/// `ensure_worktree`: the change's worktree, made on its branch or reused.
/// Returns whether the worktree was made and whether the branch was.
pub fn ensure_worktree(
    target: &Target,
    worktree: &Path,
    slug: &str,
    env: &Env,
) -> Result<(bool, bool), Stop> {
    let repo = &target.repo;
    let worktrees = list_worktrees(env, repo)?;
    let present = fs::symlink_metadata(worktree).is_ok();
    let listed = worktrees
        .iter()
        .find(|held| same_path(&held.path, worktree));
    // Git's lock says whose a folder is, so that a clear finds it.
    let owner = format!("piece {}", target.alias);
    if present && let Some(held) = listed {
        if held.locked.is_none() {
            git(
                env,
                repo,
                &argv!["worktree", "lock", "--reason", &owner, worktree],
                &[],
            )?;
        }
        return Ok((false, false));
    }
    if present && !is_litter_directory(worktree) {
        return Err(Stop::Refused(format!(
            "{} exists and is not a worktree of {}",
            worktree.display(),
            repo.display()
        )));
    }
    if present {
        // A session's files alone are no change's work: take the path as
        // absent, as a worktree is made at it below.
        fs::remove_dir_all(worktree)
            .map_err(|error| Stop::Failed(format!("{}: {error}", worktree.display())))?;
    }
    let branch = format!("refs/heads/{slug}");
    let exists = call(
        env,
        repo,
        "git",
        &argv!["-C", repo, "rev-parse", "--verify", "--quiet", &branch],
        &[1],
    )?
    .status
        == 0;
    if exists {
        call(
            env,
            repo,
            "git",
            &argv![
                "-C", repo, "worktree", "add", "--lock", "--reason", &owner, worktree, slug
            ],
            &[],
        )?;
        return Ok((true, false));
    }
    let head = default_head(repo, env)?;
    call(
        env,
        repo,
        "git",
        &argv![
            "-C", repo, "worktree", "add", "--lock", "--reason", &owner, "-b", slug, worktree, head
        ],
        &[],
    )?;
    Ok((true, true))
}

/// A directory, not a link to one, holding nothing but a session's files.
fn is_litter_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
        && litter::only_litter(path).unwrap_or(false)
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// The forge's canonical head of the default branch.
fn default_head(repo: &Path, env: &Env) -> Result<String, Stop> {
    let output = call(
        env,
        repo,
        "weforge-forge",
        &argv!["--repo", repo, "default-branch"],
        &[],
    )?;
    let answer: Value = serde_json::from_str(&output.stdout)
        .map_err(|error| Stop::Failed(format!("weforge-forge default-branch: {error}")))?;
    answer["head"]
        .as_str()
        .filter(|head| head.len() == 40 && head.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(String::from)
        .ok_or_else(|| Stop::Failed("weforge-forge default-branch gave no full head commit".into()))
}

/// `find_session`: the id of an open session with the alias, if any.
pub fn find_session(
    city: &Path,
    alias: &str,
    here: &Path,
    env: &Env,
) -> Result<Option<String>, Stop> {
    let listing = session_list(city, here, env)?;
    Ok(
        open_session(&listing, alias)
            .map(|session| session["id"].as_str().unwrap_or("").to_owned()),
    )
}

fn session_closed(row: &Value) -> bool {
    row["closed"] == true || row["state"] == "closed"
}

fn open_session<'a>(listing: &'a Value, alias: &str) -> Option<&'a Value> {
    listing["sessions"]
        .as_array()?
        .iter()
        .find(|session| session["alias"] == alias && !session_closed(session))
}

fn session_list(city: &Path, here: &Path, env: &Env) -> Result<Value, Stop> {
    gc_json(
        city,
        &["session", "list", "--json", "--state", "all"],
        here,
        env,
    )
}

/// The create API accepts a request before the session is stored. To attach,
/// also let the reconciler deliver the first prompt, as attaching to a
/// still-pending record can start the harness outside that path.
fn wait_for_start(
    city: &Path,
    name: &str,
    active: bool,
    here: &Path,
    env: &Env,
) -> Result<String, Stop> {
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let listing = session_list(city, here, env)?;
        let row = listing["sessions"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|row| row["id"] == name || (row["alias"] == name && !session_closed(row)));
        if let Some(row) = row {
            if session_closed(row) || row["state"] == "failed-create" {
                return Err(Stop::Failed(format!("session {name} failed to start")));
            }
            if (!active || row["state"] == "active")
                && let Some(id) = row["id"].as_str().filter(|id| !id.is_empty())
            {
                return Ok(id.to_owned());
            }
        }
        if Instant::now() >= deadline {
            return Err(Stop::Failed(format!(
                "session {name} did not start within 2 minutes"
            )));
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

enum Launch<'a> {
    Existing(&'a str),
    New(&'a models::NewHand),
    Legacy,
}

/// `start_or_attach`: attach to the open session, or start one. Returns the
/// session's outcome for the output: `started`, `existing` or `attached`.
fn start_or_attach(
    args: &Args,
    city: &Path,
    target: &Target,
    launch: Launch<'_>,
    here: &Path,
    env: &Env,
    start_lock: fs::File,
) -> Result<String, Stop> {
    // The inner tmux client refuses to start inside a pane of the same server;
    // dropping TMUX bypasses that on purpose.
    let mut inner = env.clone();
    inner.remove(OsStr::new("TMUX"));
    match launch {
        Launch::Existing(id) if args.no_attach => {
            Ok(format!("existing {id}").trim_end().to_string())
        }
        Launch::Existing(_) => {
            drop(start_lock);
            attach(city, &target.alias, here, &inner)?;
            Ok("attached".into())
        }
        Launch::New(hand) => {
            hand.create(args, city, target, &inner)?;
            let id = wait_for_start(city, &target.alias, false, here, &inner)?;
            drop(start_lock);
            if !args.no_attach {
                wait_for_start(city, &id, true, here, &inner)?;
                attach(city, &id, here, &inner)?;
            }
            Ok("started".into())
        }
        Launch::Legacy => {
            let mut rest = vec![
                "session",
                "new",
                &target.template,
                "--alias",
                &args.slug,
                "--title",
                &args.slug,
            ];
            if args.no_attach {
                rest.push("--no-attach");
                call(&inner, here, "gc", &gc_args(city, &rest), &[])?;
            } else {
                rest.extend(["--no-attach", "--json"]);
                let session = gc_json(city, &rest, here, &inner)?;
                drop(start_lock);
                let id = session["session_id"]
                    .as_str()
                    .filter(|id| !id.is_empty())
                    .ok_or_else(|| Stop::Failed("gc session new returned no session ID".into()))?;
                if session["deferred_start"] == true {
                    wait_for_start(city, id, true, here, &inner)?;
                }
                attach(city, id, here, &inner)?;
            }
            Ok("started".into())
        }
    }
}

fn attach(city: &Path, alias: &str, here: &Path, env: &Env) -> Result<(), Stop> {
    run_attached(env, here, &gc_args(city, &["session", "attach", alias]))
}

fn run_attached(env: &Env, here: &Path, args: &[OsString]) -> Result<(), Stop> {
    let status = process::run_attached(OsStr::new("gc"), args, here, env)?;
    if status == 0 {
        Ok(())
    } else {
        Err(Stop::Failed(format!("gc exited {status}")))
    }
}
