//! `weforge-clear`: whoever finishes a piece of work, a hand's, a build or a
//! feature, clears it away, and no work is lost in doing so.
//!
//! The design is docs/superpowers/specs/2026-12-27-piece-end-clear-design.md.

use std::cell::RefCell;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::calls::{
    Env, Gc, HAND_PREFIX, ListedWorktree, argv, call, commit_at, default_branch, forge,
    forge_branches, git, list_worktrees, meta, real, say, text, text_or_number,
};
use crate::clock::Utc;
use crate::hand::Stop;
use crate::litter::LITTER;
use crate::merged::{self, Merged};
use crate::wait::MERGED_COMMIT;
use crate::{ORDER_MAIL_SENDER, state, workspace};

/// The record of a clearing on its bead.
const RECORD: &str = "weforge.clear";
/// What would let Gas City send a worker to the bead.
const ROUTES: [&str; 9] = [
    "gc.routed_to",
    "gc.run_target",
    "gc.work_branch",
    "gc.work_dir",
    "gc.session_id",
    "gc.session_name",
    "gc.claimed_at",
    "gc.continuation_group",
    "gc.session_affinity",
];
const UNCLOSED: &str = "open,in_progress,blocked,deferred";
/// How long the wait for Gas City's passes lasts, and how often it looks.
const WAIT: u64 = 1200;
const POLL: &str = "WEFORGE_CLEAR_POLL";
/// The process table, `/proc` unless a test names another.
const PROC: &str = "WEFORGE_CLOSE_PROC";

/// How the piece ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Word {
    Done,
    SetDown,
    GivenUp,
}

pub struct Args {
    /// A bead or a hand's alias; none is the caller's own.
    pub piece: Option<String>,
    pub ending: Option<(Word, String)>,
    pub proposal: Option<String>,
    /// The session that is to end, where the caller is not it.
    pub session: Option<String>,
    pub city: Option<PathBuf>,
    /// This run is the systemd unit's.
    pub unit: bool,
    /// The unit ended; tell the Mayor if it did not end well.
    pub lost: bool,
    pub scratch: Option<PathBuf>,
    /// The hand whose word the unit carries.
    pub by: Option<String>,
    /// The command's words as they were given, which the unit is given too.
    pub words: Vec<OsString>,
}

pub fn run(args: Args, env: &Env) -> u8 {
    if args.lost {
        return lost(&args, env);
    }
    let ended = clear(&args, env);
    if let Err(error) = &ended {
        eprintln!("clear: {error}");
    }
    // Nobody reads the unit's output: what is not clean goes to the Mayor.
    if args.unit {
        let what = match ended {
            Ok(left) if left.is_empty() => return 0,
            Ok(left) => format!("left:\n{}", left.join("\n")),
            Err(error) => format!("changed nothing: {error}"),
        };
        return u8::from(!tell(&args, env, &what));
    }
    match ended {
        Ok(left) => u8::from(!left.is_empty()),
        Err(_) => 2,
    }
}

/// What the unit's last command does, which systemd runs however it ended.
fn lost(args: &Args, env: &Env) -> u8 {
    let result = env.get(OsStr::new("SERVICE_RESULT"));
    if result.is_some_and(|result| result == "success") {
        return 0;
    }
    let what = "was cut off. Run it again with the bead to finish it.";
    u8::from(!tell(args, env, what))
}

/// Mail the Mayor about the piece; whether the mail was sent.
fn tell(args: &Args, env: &Env, what: &str) -> bool {
    let piece = args.piece.as_deref().unwrap_or("?");
    let Ok(city) = crate::calls::find_city(args.city.clone(), env) else {
        return false;
    };
    let mail = argv![
        "--city",
        &city,
        "mail",
        "send",
        "mayor",
        "--notify",
        "--from",
        ORDER_MAIL_SENDER,
        "-s",
        format!("clearing {piece} did not finish"),
        "-m",
        format!("The clearing of {piece} {what}"),
    ];
    call(env, &city, "gc", &mail, &[]).is_ok()
}

/// One clear: what it says goes to its log too.
struct Run<'a> {
    env: &'a Env,
    args: &'a Args,
    city: PathBuf,
    /// Each store: the rig's name (none for the city), its prefix and path.
    stores: Vec<(Option<String>, String, PathBuf)>,
    scratch: Option<PathBuf>,
    log: PathBuf,
    /// Each repository's default branch and head, read fresh once.
    heads: RefCell<HashMap<PathBuf, (String, String)>>,
    /// What stays on purpose, which is named and is not left over.
    kept: RefCell<Vec<String>>,
}

fn clear(args: &Args, env: &Env) -> Result<Vec<String>, Stop> {
    let run = Run::open(args, env)?;
    let piece = run.piece()?;
    // The caller's session cannot see the end of what closes it.
    if piece.session.is_some() && run.is_caller(&piece) && !args.unit {
        run.prepare(&piece)?;
        run.detach(&piece)?;
        return Ok(Vec::new());
    }
    // The lock that also guards a hand's start.
    let name = piece.alias.as_deref().unwrap_or(&piece.name);
    let _lock = crate::hand::start_lock(&run.city, name).map_err(Stop::Failed)?;
    let piece = run.piece()?;
    let (found, mut record) = run.prepare(&piece)?;
    run.write(&piece, &record, found.merge.as_ref())?;
    let mut left = run.carry_out(&piece, &found, &mut record);
    // Things are gone by now, so this is something left and no refusal.
    if let Err(error) = run.settle(&piece, &found, &record, &left) {
        let thing = format!("the bead {}: {error}", piece.name);
        run.say(&format!("left: {thing}"));
        left.push(thing);
    }
    Ok(left)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Hand,
    Build,
    Feature,
}

struct Piece {
    kind: Kind,
    /// The bead's ID, or the alias where there is no bead.
    name: String,
    bead: Option<Value>,
    rig: Option<String>,
    /// The repository of the bead's rig, or of the hand's.
    repo: PathBuf,
    alias: Option<String>,
    slug: String,
    session: Option<Value>,
    record: Option<Record>,
}

impl Piece {
    fn open_bead(&self) -> Option<&Value> {
        self.bead.as_ref().filter(|bead| bead["status"] != "closed")
    }

    /// Whether the hand worked under its feature's own slug, whose unlanded
    /// branches and scratch stay for the next phase.
    fn feature_owned(&self) -> bool {
        self.kind == Kind::Hand
            && self
                .bead
                .as_ref()
                .is_some_and(|bead| labels(bead).any(|label| label == self.slug))
    }
}

fn record_of(bead: &Value) -> Option<Record> {
    match &bead["metadata"][RECORD] {
        Value::String(json) => serde_json::from_str(json).ok(),
        json => serde_json::from_value(json.clone()).ok(),
    }
}

fn labels(bead: &Value) -> impl Iterator<Item = &str> {
    bead["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

impl<'a> Run<'a> {
    fn open(args: &'a Args, env: &'a Env) -> Result<Run<'a>, Stop> {
        let city = crate::calls::lasting_path(crate::calls::find_city(args.city.clone(), env)?)?;
        let listing = crate::rigs::listing_or(&city, || {
            let gc = Gc {
                env,
                city: &city,
                rig: None,
            };
            gc.json(&["rig", "list", "--json"])
        })?;
        let stores = listing["rigs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|rig| {
                let name = (rig["hq"] != true).then(|| text(rig, "name").map(String::from));
                Some((
                    name.flatten(),
                    text(rig, "prefix")?.to_string(),
                    PathBuf::from(text(rig, "path")?),
                ))
            })
            .collect();
        let scratch = match &args.scratch {
            Some(dir) => Some(dir.clone()),
            None => workspace::scratch(env).map_err(Stop::Failed)?,
        };
        let mut run = Run {
            env,
            args,
            city,
            stores,
            scratch,
            log: PathBuf::new(),
            heads: RefCell::default(),
            kept: RefCell::default(),
        };
        let piece = args.piece.as_deref().or(run.caller()).unwrap_or("self");
        let log = format!("clear-{}.log", piece.replace('/', "-"));
        run.log = state::city_dir(&run.city).join(log);
        Ok(run)
    }

    fn caller(&self) -> Option<&'a str> {
        self.env.get(OsStr::new("GC_ALIAS"))?.to_str()
    }

    fn now(&self) -> Result<u64, Stop> {
        let now = crate::clock::now(self.env).map_err(|e| Stop::Failed(e.to_string()))?;
        Ok(now.0)
    }

    /// Whether the caller is the session under the piece's alias.
    fn is_caller(&self, piece: &Piece) -> bool {
        let id = piece.session.as_ref().and_then(|s| text(s, "id"));
        let is = |name: &str, value: Option<&str>| {
            let have = self.env.get(OsStr::new(name));
            have.is_some_and(|have| value.is_some_and(|value| have == value))
        };
        is("GC_ALIAS", piece.alias.as_deref()) || is("GC_SESSION_ID", id)
    }

    fn say(&self, line: &str) {
        say(line);
        let _ = self.log(line);
    }

    fn log(&self, line: &str) -> std::io::Result<()> {
        fs::create_dir_all(state::city_dir(&self.city))?;
        let mut log = fs::OpenOptions::new();
        writeln!(log.create(true).append(true).open(&self.log)?, "{line}")
    }

    fn keep(&self, what: String) {
        self.say(&format!("kept: {what}"));
        self.kept.borrow_mut().push(what);
    }

    fn gc<'b>(&'b self, rig: Option<&'b str>) -> Gc<'b> {
        Gc {
            env: self.env,
            city: &self.city,
            rig,
        }
    }

    fn bd(&self, rig: Option<&str>, rest: &[&str]) -> Result<(), Stop> {
        let mut args = vec!["bd"];
        args.extend(rig.iter().flat_map(|rig| ["--rig", rig]));
        args.extend(rest);
        self.gc(rig).call(&args)?;
        Ok(())
    }

    fn list(&self, rig: Option<&str>, rest: &[&str]) -> Result<Vec<Value>, Stop> {
        let mut args = vec!["list", "--json", "-n", "0"];
        args.extend(rest);
        match self.gc(rig).bd_json(&args)? {
            Value::Array(beads) => Ok(beads),
            _ => Err(Stop::Failed("bd list gave no list".into())),
        }
    }

    fn sessions(&self) -> Result<Vec<Value>, Stop> {
        let listing = self
            .gc(None)
            .json(&["session", "list", "--json", "--state", "all"])?;
        let all = listing["sessions"].as_array().cloned().unwrap_or_default();
        Ok(all.into_iter().filter(|s| s["closed"] != true).collect())
    }

    fn piece(&self) -> Result<Piece, Stop> {
        let refuse = |why: String| Err(Stop::Refused(why));
        let own = self.caller().map(String::from);
        let Some(name) = self.args.piece.clone().or(own) else {
            return refuse("name a piece: there is no GC_ALIAS".into());
        };
        let store_of = |id: &str| {
            let prefix = id.split('-').next().unwrap_or(id);
            self.stores.iter().find(|store| store.1 == prefix)
        };
        let (rig, bead, alias) = if name.contains(HAND_PREFIX) {
            let rig = name.split_once('/').map(|(rig, _)| rig.to_string());
            let mut held = Vec::new();
            for scope in rig.iter().map(|rig| Some(rig.as_str())).chain([None]) {
                for bead in self.list(scope, &["--assignee", &name, "--status", UNCLOSED])? {
                    held.push((scope.map(String::from), bead));
                }
            }
            if held.len() > 1 {
                return refuse(format!("{name} holds several beads: name one"));
            }
            match held.pop() {
                Some((store, bead)) => (store, Some(bead), Some(name.clone())),
                None => (rig, None, Some(name.clone())),
            }
        } else {
            let Some(store) = store_of(&name) else {
                return refuse(format!("{name} is no hand's alias and no store's bead"));
            };
            let bead = self.gc(store.0.as_deref()).show(&name)?;
            (store.0.clone(), Some(bead), None)
        };
        let record = bead.as_ref().and_then(record_of);
        let held = bead.as_ref().and_then(|bead| text(bead, "assignee"));
        let held = held.filter(|held| held.contains(HAND_PREFIX));
        let recorded = record.as_ref().and_then(|record| record.alias.clone());
        let alias = alias.or_else(|| held.map(String::from)).or(recorded);
        let kind = match &bead {
            Some(bead) if alias.is_none() && bead["issue_type"] == "epic" => {
                if labels(bead).any(|label| label.starts_with("member:")) {
                    Kind::Build
                } else {
                    Kind::Feature
                }
            }
            _ => Kind::Hand,
        };
        let slug = match (&alias, &bead) {
            (Some(alias), _) => alias
                .rsplit_once(HAND_PREFIX)
                .map(|(_, slug)| slug.to_string()),
            (None, Some(bead)) if kind != Kind::Hand => labels(bead)
                .find(|label| !label.contains(':'))
                .map(String::from),
            _ => None,
        };
        let plain =
            |slug: &String| !slug.is_empty() && !slug.starts_with('.') && !slug.contains('/');
        let Some(slug) = slug.filter(plain) else {
            return refuse(format!("{name} names no hand and no slug"));
        };
        // The repository of the hand's rig, which may not be the bead's store.
        let home = match &alias {
            Some(alias) => alias.split_once('/').map(|(rig, _)| rig),
            None => rig.as_deref(),
        };
        let Some(repo) = self.stores.iter().find(|store| store.0.as_deref() == home) else {
            return refuse(format!("the city has no rig for {name}"));
        };
        let session = match &alias {
            Some(alias) => self
                .sessions()?
                .into_iter()
                .find(|session| text(session, "alias") == Some(alias)),
            None => None,
        };
        let name = bead
            .as_ref()
            .and_then(|bead| text(bead, "id"))
            .map_or(name, String::from);
        Ok(Piece {
            kind,
            name,
            bead,
            rig,
            repo: real(&repo.2),
            alias,
            slug,
            session,
            record,
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Folder {
    repo: PathBuf,
    path: PathBuf,
    /// The commit a worktree stands at; none for a build's files.
    head: Option<String>,
    branch: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Branch {
    repo: PathBuf,
    name: String,
    local: Option<String>,
    forge: Option<String>,
}

/// What a clearing writes on its bead before it changes anything.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    word: Option<Word>,
    why: String,
    by: String,
    alias: Option<String>,
    session: Option<String>,
    /// When the session was closed, seconds since the epoch.
    closed: Option<u64>,
    folders: Vec<Folder>,
    branches: Vec<Branch>,
    /// The commits a given-up word covers.
    given: Vec<String>,
    proposal: Option<String>,
    /// Whether the proposal's withdrawal was begun.
    withdrawn: bool,
}

impl Folder {
    /// A build's files, which are no worktree.
    fn files(repo: &Path, path: PathBuf) -> Folder {
        Folder {
            repo: real(repo),
            path,
            head: None,
            branch: None,
        }
    }
}

/// A build's delivery: its tasks land through it.
struct Delivery {
    source: String,
    tested: String,
    base: String,
}

#[derive(Default)]
struct Found {
    folders: Vec<Folder>,
    branches: Vec<Branch>,
    /// A task's parked attempts: repository, ref, commit.
    parked: Vec<(PathBuf, String, String)>,
    /// The proposal: repository, ID and the forge's answer.
    proposal: Option<(PathBuf, String, Value)>,
    merge: Option<Merged>,
    deliveries: Vec<Delivery>,
    /// A build's open tasks and convoys.
    tasks: Vec<String>,
    convoys: Vec<String>,
    /// Why the piece may not be cleared yet.
    early: Vec<String>,
    /// The repositories a feature's pieces were in.
    repos: Vec<PathBuf>,
    /// The branches the clearings of a feature's pieces recorded.
    recorded: Vec<Branch>,
}

/// The directory a repository's `.git` file or folder belongs to.
fn repository(dir: &Path) -> Option<PathBuf> {
    let link = dir.join(".git");
    if link.is_dir() {
        return Some(real(dir));
    }
    // `gitdir: <repository>/.git/worktrees/<name>`
    let text = fs::read_to_string(link).ok()?;
    let gitdir = Path::new(text.strip_prefix("gitdir: ")?.trim_end());
    Some(real(gitdir.parent()?.parent()?.parent()?))
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let read = fs::read_dir(dir).into_iter().flatten().flatten();
    read.map(|entry| entry.path())
}

impl Run<'_> {
    /// Where the worktrees of the store at `path` go.
    fn worktrees(&self, path: &Path) -> PathBuf {
        let city = real(path) == real(&self.city);
        real(&path.join(if city { ".gc/worktrees" } else { "worktrees" }))
    }

    /// Every repository that may hold a folder: the stores', and those that
    /// only have worktrees where the city keeps them.
    fn repositories(&self) -> Vec<PathBuf> {
        let mut repos: Vec<PathBuf> = Vec::new();
        for (_, _, path) in &self.stores {
            let kept = self.worktrees(path);
            let held = entries(&kept).filter_map(|dir| repository(&dir));
            for repo in repository(path).into_iter().chain(held) {
                if !repos.contains(&repo) {
                    repos.push(repo);
                }
            }
        }
        repos
    }

    fn find(&self, piece: &Piece) -> Result<Found, Stop> {
        let mut found = Found::default();
        let slug = &piece.slug;
        // The lock reasons that are this piece's, and the paths its folders
        // have by name.
        let mut owners = vec![piece.name.clone()];
        let mut names: Vec<PathBuf> = Vec::new();
        let mut proposal = None;
        let worktrees = self.worktrees(&piece.repo);
        match piece.kind {
            Kind::Hand => {
                owners.extend(piece.alias.clone());
                names.push(worktrees.join(format!("{HAND_PREFIX}{slug}")));
            }
            Kind::Build => {
                proposal = self.find_build(piece, &mut found, &mut owners, &mut names)?;
            }
            Kind::Feature => {
                for child in self.list(None, &["--parent", &piece.name, "--status", UNCLOSED])? {
                    let id = text(&child, "id").unwrap_or_default();
                    found.early.push(format!("{id} is not closed"));
                }
                for (rig, _, path) in &self.stores {
                    let beads = self.list(rig.as_deref(), &["--all", "--label", slug])?;
                    if rig.is_some() && !beads.is_empty() {
                        found.repos.push(real(path));
                    }
                    for bead in beads {
                        let Some(id) = text(&bead, "id") else {
                            continue;
                        };
                        if bead["status"] != "closed" && id != piece.name {
                            found.early.push(format!("{id} is not closed"));
                        }
                        owners.push(id.to_string());
                        // A repository with no rig and no folder is named there alone.
                        let record = record_of(&bead).into_iter();
                        found
                            .recorded
                            .extend(record.flat_map(|record| record.branches));
                    }
                    let prefix = rig.as_ref().map(|rig| format!("{rig}/"));
                    let prefix = prefix.unwrap_or_default();
                    owners.push(format!("{prefix}{HAND_PREFIX}{slug}"));
                    let worktrees = self.worktrees(path);
                    names.push(worktrees.join(format!("{HAND_PREFIX}{slug}")));
                    let build = format!("weforge-build.{slug}.");
                    let part = |dir: &PathBuf| {
                        let name = dir.file_name().and_then(|name| name.to_str());
                        let part = name.and_then(|name| name.strip_prefix(&build));
                        part.is_some_and(|part| part.parse::<u32>().is_ok())
                    };
                    let files = entries(&worktrees).filter(part);
                    found
                        .folders
                        .extend(files.map(|dir| Folder::files(path, dir)));
                }
            }
        }

        let repos = self.repositories();
        let mut listed: Vec<(PathBuf, ListedWorktree)> = Vec::new();
        for repo in &repos {
            let worktrees = list_worktrees(self.env, repo)?;
            listed.extend(worktrees.into_iter().skip(1).map(|w| (repo.clone(), w)));
        }
        let mine = |worktree: &ListedWorktree| match &worktree.locked {
            Some(reason) => reason
                .strip_prefix("piece ")
                .is_some_and(|owner| owners.iter().any(|own| own == owner)),
            None => names.contains(&real(&worktree.path)),
        };
        let chosen: Vec<PathBuf> = listed
            .iter()
            .filter(|(_, worktree)| mine(worktree))
            .map(|(_, worktree)| real(&worktree.path))
            .collect();
        for (repo, worktree) in &listed {
            let path = real(&worktree.path);
            if chosen.iter().any(|folder| path.starts_with(folder)) {
                found.folders.push(Folder {
                    repo: repo.clone(),
                    path,
                    head: Some(worktree.head.clone()),
                    branch: worktree.branch.clone(),
                });
            }
        }
        // An inner folder goes before the one around it.
        found
            .folders
            .sort_by_key(|folder| std::cmp::Reverse(folder.path.components().count()));
        self.find_branches(piece, &repos, proposal, &mut found)?;
        Ok(found)
    }

    /// A build's tasks, files, convoys, deliveries and open steps; the answer
    /// is the proposal its publish recorded.
    fn find_build(
        &self,
        piece: &Piece,
        found: &mut Found,
        owners: &mut Vec<String>,
        names: &mut Vec<PathBuf>,
    ) -> Result<Option<String>, Stop> {
        let rig = piece.rig.as_deref();
        let worktrees = self.worktrees(&piece.repo);
        let part = format!("weforge.publish.part={}", piece.name);
        let mut helpers = self.list(rig, &["--all", "--metadata-field", &part])?;
        for bead in &helpers {
            if bead["issue_type"] == "convoy" {
                found.convoys.extend(text(bead, "id").map(String::from));
            } else {
                found
                    .convoys
                    .extend(meta(bead, "weforge.publish.convoy").map(String::from));
            }
        }
        helpers.retain(|bead| bead["issue_type"] != "convoy");
        found.convoys.sort();
        found.convoys.dedup();

        for task in self.list(rig, &["--all", "--parent", &piece.name])? {
            let Some(id) = text(&task, "id") else {
                continue;
            };
            if task["issue_type"] == "convoy" {
                continue;
            }
            if task["status"] != "closed" {
                found.tasks.push(id.to_string());
            }
            owners.push(id.to_string());
            names.push(worktrees.join(id));
            let prefix = format!("refs/weforge/parked/{id}/");
            let refs = git(
                self.env,
                &piece.repo,
                &["for-each-ref", "--format=%(objectname) %(refname)", &prefix],
                &[],
            )?;
            for (commit, name) in refs.stdout.lines().filter_map(|l| l.split_once(' ')) {
                found
                    .parked
                    .push((piece.repo.clone(), name.into(), commit.into()));
            }
        }

        let mut roots = Vec::new();
        for convoy in &found.convoys {
            let input = format!("gc.input_convoy_id={convoy}");
            roots.extend(self.list(rig, &["--all", "--metadata-field", &input])?);
        }
        let part = piece.bead.as_ref();
        if let Some(n) = part.and_then(|b| text_or_number(&b["metadata"]["weforge.plan.part"])) {
            let files = worktrees.join(format!("weforge-build.{}.{n}", piece.slug));
            if files.is_dir() {
                found.folders.push(Folder::files(&piece.repo, files));
            }
        }
        for root in roots.iter().chain(&helpers) {
            if meta(root, "gc.kind") != Some("workflow") {
                continue;
            }
            let under = format!("gc.root_bead_id={}", text(root, "id").unwrap_or_default());
            for step in self.list(rig, &["--status", UNCLOSED, "--metadata-field", &under])? {
                let kind = meta(&step, "gc.kind").unwrap_or_default();
                let at = meta(&step, "gc.step_id").unwrap_or_default();
                let machinery = ["spec", "workflow", "workflow-finalize"].contains(&kind);
                if !machinery && at != "publish" && !at.ends_with(".publish") {
                    let id = text(&step, "id").unwrap_or_default();
                    found.early.push(format!("its step {id} ({at}) is open"));
                }
            }
        }
        for helper in &helpers {
            names.extend(meta(helper, "weforge.publish.worktree").map(|p| real(Path::new(p))));
            if let (Some(source), Some(tested), Some(base)) = (
                meta(helper, "weforge.publish.source_head"),
                meta(helper, "weforge.publish.tested_commit"),
                meta(helper, "weforge.publish.base"),
            ) {
                found.deliveries.push(Delivery {
                    source: source.into(),
                    tested: tested.into(),
                    base: base.into(),
                });
            }
        }
        let mut proposals = helpers.iter();
        Ok(proposals.find_map(|h| text_or_number(&h["metadata"]["weforge.forge.propose.id"])))
    }

    /// The proposal, and the branches the folders are on, the slug's, the
    /// proposal's and the record's, each as it stands here and on its forge.
    fn find_branches(
        &self,
        piece: &Piece,
        repos: &[PathBuf],
        proposal: Option<String>,
        found: &mut Found,
    ) -> Result<(), Stop> {
        let record = piece.record.as_ref();
        let asked = self.args.proposal.clone().or(proposal);
        if let Some(id) = asked.or_else(|| record.and_then(|r| r.proposal.clone())) {
            let mut folders = found.folders.iter();
            let own =
                |f: &&Folder| piece.kind == Kind::Hand && f.branch.as_deref() == Some(&piece.slug);
            let held = folders.find(own);
            let repo = held.map_or(&piece.repo, |folder| &folder.repo).clone();
            match forge(self.env, &repo, &["state", &id, "--fetch"]) {
                Ok(state) => {
                    found.merge = merged::merged(&state);
                    found.proposal = Some((repo, id, state));
                }
                // The forge may no longer know one whose withdrawal was begun.
                Err(error) if record.is_some_and(|r| r.withdrawn) => {
                    self.say(&format!("proposal {id}: {error}"));
                }
                Err(error) => return Err(error),
            }
        }
        // Each branch with its commit here; one that is only perhaps the
        // piece's is wanted where the repository has it.
        let mut wanted: BTreeMap<(PathBuf, String), Option<String>> = BTreeMap::new();
        let mut want = |repo: &Path, name: &str, sure: bool| -> Result<(), Stop> {
            if let Entry::Vacant(slot) = wanted.entry((repo.into(), name.into())) {
                let local = commit_at(self.env, repo, &format!("refs/heads/{name}"))?;
                if sure || local.is_some() {
                    slot.insert(local);
                }
            }
            Ok(())
        };
        for folder in &found.folders {
            if let Some(branch) = &folder.branch {
                want(&folder.repo, branch, true)?;
            }
        }
        for repo in repos.iter().filter(|_| piece.kind != Kind::Build) {
            let here = found.folders.iter().any(|f| f.repo == *repo);
            let own = piece.kind == Kind::Hand && *repo == piece.repo;
            let sure = here || own || found.repos.contains(repo);
            // Where a hand had nothing, the slug may be another hand's.
            if sure || piece.kind == Kind::Feature {
                want(repo, &piece.slug, sure)?;
            }
        }
        if let Some((repo, _, state)) = &found.proposal
            && let Some(branch) = text(state, "branch")
        {
            want(repo, branch, true)?;
        }
        let earlier = record.into_iter().flat_map(|record| &record.branches);
        for branch in earlier.chain(&found.recorded).filter(|b| b.repo.is_dir()) {
            want(&branch.repo, &branch.name, true)?;
        }
        let mut forges: HashMap<PathBuf, Vec<(String, String)>> = HashMap::new();
        for ((repo, name), local) in wanted {
            if self.head(&repo)?.0 == name {
                continue;
            }
            if !forges.contains_key(&repo) {
                forges.insert(repo.clone(), forge_branches(self.env, &repo)?);
            }
            let held = forges[&repo].iter().find(|(held, _)| *held == name);
            let forge = held.map(|(_, head)| head.clone());
            if local.is_some() || forge.is_some() {
                found.branches.push(Branch {
                    repo,
                    name,
                    local,
                    forge,
                });
            }
        }
        Ok(())
    }
}

impl Run<'_> {
    fn head(&self, repo: &Path) -> Result<(String, String), Stop> {
        if let Some(head) = self.heads.borrow().get(repo) {
            return Ok(head.clone());
        }
        let head = default_branch(self.env, repo)?;
        self.heads.borrow_mut().insert(repo.into(), head.clone());
        Ok(head)
    }

    fn holds(&self, repo: &Path, holder: &str, commit: &str) -> bool {
        merged::holds(self.env, repo, holder, commit)
    }

    fn on_main(&self, found: &Found, repo: &Path, commit: &str) -> Result<bool, Stop> {
        let main = self.head(repo)?.1;
        let merge = found.merge.as_ref();
        Ok(self.holds(repo, &main, commit)
            || merge.is_some_and(|merge| self.holds(repo, &merge.head, commit))
            || self.replayed(repo, &main, commit)?)
    }

    /// Whether each of `commit`'s commits is on `main` under another number:
    /// the same change to the byte, by the same author at the same second.
    fn replayed(&self, repo: &Path, main: &str, commit: &str) -> Result<bool, Stop> {
        let read = |args: &[&str]| git(self.env, repo, args, &[]).map(|out| out.stdout);
        let mine = format!("{main}..{commit}");
        // A merge holds what was settled in it, and a change to a binary file
        // has no text to compare.
        let numbers = read(&["log", "--numstat", "--format=", &mine])?;
        if !read(&["rev-list", "--merges", &mine])?.is_empty()
            || numbers.lines().any(|line| line.starts_with("-\t-\t"))
        {
            return Ok(false);
        }
        let changes = |range: &str| -> Result<Vec<String>, Stop> {
            let authors = read(&["log", "--format=%H %an %ae %at", range])?;
            let authors: HashMap<&str, &str> = authors
                .lines()
                .filter_map(|line| line.split_once(' '))
                .collect();
            // Through a pipe, so that no byte is read as text on the way.
            let script = "git log -p --no-merges --no-renames --format=medium \"$1\" \
                          | git patch-id --verbatim";
            let ids = call(self.env, repo, "sh", &argv!["-c", script, "sh", range], &[])?;
            Ok(ids
                .stdout
                .lines()
                .filter_map(|line| line.split_once(' '))
                .filter_map(|(id, commit)| Some(format!("{id} {}", authors.get(commit)?)))
                .collect())
        };
        let count = read(&["rev-list", "--count", &mine])?;
        let own = changes(&mine)?;
        let mut there = changes(&format!("{commit}..{main}"))?;
        // Each change there answers for one commit.
        let mut taken = |change| {
            let at = there.iter().position(|other| other == change);
            at.map(|at| there.swap_remove(at)).is_some()
        };
        Ok(!own.is_empty() && count.trim() == own.len().to_string() && own.iter().all(&mut taken))
    }

    /// Landed by itself, or through a delivery that landed: its source holds
    /// the commit, with no merge whose resolution a rebase would have dropped.
    fn landed(&self, found: &Found, repo: &Path, commit: &str) -> Result<bool, Stop> {
        if self.on_main(found, repo, commit)? {
            return Ok(true);
        }
        for delivery in &found.deliveries {
            let range = format!("{}..{}", delivery.base, delivery.source);
            if self.holds(repo, &delivery.source, commit)
                && self.on_main(found, repo, &delivery.tested)?
                && git(self.env, repo, &["rev-list", "--merges", &range], &[])?
                    .stdout
                    .is_empty()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// The first path of `paths` that is `dir` or lies below it.
fn inside<'p>(paths: &'p [PathBuf], dir: &Path) -> Option<&'p PathBuf> {
    paths.iter().find(|path| path.starts_with(dir))
}

/// Each Git checkout under `dir`.
fn checkouts(dir: &Path, found: &mut Vec<PathBuf>) {
    for path in entries(dir) {
        if path.ends_with(".git") {
            found.push(dir.into());
        } else if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir()) {
            checkouts(&path, found);
        }
    }
}

impl Run<'_> {
    /// The change `folder` holds that no commit has. Where a tracked settings
    /// file is all that differs, which is where Gas City writes its hooks, the
    /// difference is logged and passed over.
    fn change(&self, folder: &Path, inner: &[Folder]) -> Result<Option<String>, Stop> {
        const SETTINGS: &str = ".claude/settings.json";
        let status = git(
            self.env,
            folder,
            &["status", "--porcelain", "-z", "--untracked-files=normal"],
            &[],
        )?;
        let changes: Vec<&str> = status
            .stdout
            .split('\0')
            .filter(|entry| !entry.is_empty())
            .filter(|entry| match entry.strip_prefix("?? ") {
                Some(path) => {
                    let top = path.split('/').next().unwrap_or(path);
                    let path = folder.join(path.trim_end_matches('/'));
                    !LITTER.contains(&top) && !inner.iter().any(|other| other.path == path)
                }
                None => true,
            })
            .collect();
        if let [only] = changes[..]
            && only.get(3..) == Some(SETTINGS)
        {
            let diff = git(self.env, folder, &["diff", "HEAD", "--", SETTINGS], &[])?;
            let at = folder.display();
            let copy = format!("kept: the change of {SETTINGS} in {at}:\n{}", diff.stdout);
            self.log(&copy).map_err(failed)?;
            say(&copy);
            return Ok(None);
        }
        Ok(changes.first().map(|change| change.to_string()))
    }

    /// Who works in one of `dirs`: a session but `ending`'s, or a process but
    /// this one and those of `ending`.
    fn in_use(&self, dirs: &[&Path], ending: Option<&str>) -> Result<Option<String>, Stop> {
        for session in self.sessions()? {
            let works: Vec<PathBuf> = ["work_dir", "worker_dir"]
                .iter()
                .filter_map(|key| text(&session, key))
                .map(|dir| real(Path::new(dir)))
                .collect();
            if text(&session, "id") == ending {
                continue;
            }
            if let Some(dir) = dirs.iter().find(|dir| inside(&works, dir).is_some()) {
                let id = text(&session, "id").unwrap_or_default();
                return Ok(Some(format!("session {id} works in {}", dir.display())));
            }
        }
        let table = self.env.get(OsStr::new(PROC)).map(PathBuf::from);
        let table = table.unwrap_or_else(|| "/proc".into());
        for process in entries(&table) {
            let Some(pid) = process
                .file_name()
                .and_then(|name| name.to_str()?.parse::<u32>().ok())
                .filter(|pid| *pid != std::process::id())
            else {
                continue;
            };
            let read = |name: &str| fs::read(process.join(name)).unwrap_or_default();
            let named = ending.map(|id| format!("GC_SESSION_ID={id}"));
            if named.is_some_and(|named| {
                read("environ")
                    .split(|byte| *byte == 0)
                    .any(|variable| variable == named.as_bytes())
            }) {
                continue;
            }
            let words = read("cmdline");
            let words = String::from_utf8_lossy(&words);
            let cwd = fs::read_link(process.join("cwd")).unwrap_or_default();
            let mut uses: Vec<PathBuf> = words
                .split('\0')
                .flat_map(|word| [Some(word), word.split_once('=').map(|(_, value)| value)])
                .flatten()
                .map(|word| cwd.join(word))
                .collect();
            uses.push(cwd);
            uses.extend(entries(&process.join("fd")).filter_map(|fd| fs::read_link(fd).ok()));
            if let Some(dir) = dirs.iter().find(|dir| inside(&uses, dir).is_some()) {
                return Ok(Some(format!("process {pid} works in {}", dir.display())));
            }
        }
        Ok(None)
    }

    /// What the remotes of `dir` hold now, fetched without moving a ref of the
    /// checkout, whatever they are set to fetch: what a remote had at the last
    /// fetch is not what it has.
    fn remote_heads(&self, dir: &Path, remotes: &str) -> Result<Vec<String>, Stop> {
        let mut heads = Vec::new();
        for remote in remotes.lines() {
            let list = ["ls-remote", "--heads", "--tags", "--refs", remote];
            let listed = git(self.env, dir, &list, &[])?.stdout;
            let refs: Vec<(&str, &str)> =
                listed.lines().filter_map(|l| l.split_once('\t')).collect();
            if refs.is_empty() {
                continue;
            }
            let fetch = "fetch --quiet --no-tags --no-prune --no-write-fetch-head --refmap=";
            let mut fetch: Vec<&str> = fetch.split(' ').collect();
            fetch.push(remote);
            fetch.extend(refs.iter().map(|r| r.1));
            git(self.env, dir, &fetch, &[])?;
            heads.extend(refs.iter().map(|r| r.0.to_string()));
        }
        Ok(heads)
    }

    /// What a Git checkout under the scratch holds that only it has. One with
    /// no remote is a trial, and goes with the scratch.
    fn unsaved(&self, scratch: &Path) -> Result<Vec<String>, Stop> {
        let mut found = Vec::new();
        checkouts(scratch, &mut found);
        let mut unsaved = Vec::new();
        for dir in found {
            let read = |args: &[&str]| git(self.env, &dir, args, &[]).map(|out| out.stdout);
            let remotes = read(&["remote"])?;
            if remotes.is_empty() {
                continue;
            }
            let Ok(heads) = self.remote_heads(&dir, &remotes) else {
                unsaved.push(format!(
                    "{} has a remote that gives no answer",
                    dir.display()
                ));
                continue;
            };
            let mut only = vec!["rev-list", "--max-count=1", "--all", "--not"];
            only.extend(heads.iter().map(String::as_str));
            if !read(&["status", "--porcelain"])?.is_empty() {
                unsaved.push(format!("{} has a change no commit has", dir.display()));
            } else if !read(&only)?.is_empty() {
                unsaved.push(format!(
                    "{} has a commit no remote of it has",
                    dir.display()
                ));
            }
        }
        Ok(unsaved)
    }

    fn scratch_of(&self, piece: &Piece) -> Option<PathBuf> {
        let dir = real(self.scratch.as_ref()?).join(&piece.slug);
        // A link there would name what is not the piece's.
        let folder = fs::symlink_metadata(&dir).is_ok_and(|meta| meta.is_dir());
        (piece.kind != Kind::Build && folder).then_some(dir)
    }

    /// Find the piece's things, settle what the record will say, and refuse
    /// with every reason that stands against clearing it.
    fn prepare(&self, piece: &Piece) -> Result<(Found, Record), Stop> {
        let found = self.find(piece)?;
        let mut record = self.record(piece, &found)?;
        let mut against = found.early.clone();
        let id = piece.session.as_ref().and_then(|s| text(s, "id"));
        for folder in &found.folders {
            let Some(head) = &folder.head else {
                continue;
            };
            if folder.path.is_dir()
                && let Some(change) = self.change(&folder.path, &found.folders)?
            {
                let path = folder.path.display();
                against.push(format!("{path} has a change no commit has: {change}"));
            }
            if folder.branch.is_none()
                && !record.given.contains(head)
                && !self.landed(&found, &folder.repo, head)?
                && git(
                    self.env,
                    &folder.repo,
                    &["for-each-ref", "--contains", head, "refs/heads"],
                    &[],
                )?
                .stdout
                .is_empty()
            {
                against.push(format!(
                    "{} is at {head}, which has not landed and is on no branch",
                    folder.path.display()
                ));
            }
        }
        let another = |who| who != "mayor" && Some(who) != piece.alias.as_deref();
        if matches!(self.args.ending, Some((Word::GivenUp, _)))
            && self.caller().is_some_and(another)
        {
            against.push("another's piece is given up by the Mayor or a person alone".into());
        }
        if let Some((_, id, state)) = &found.proposal
            && let Some(branch) = text(state, "branch")
            && branch != piece.slug
            && !found
                .folders
                .iter()
                .any(|f| f.branch.as_deref() == Some(branch))
            && !piece
                .record
                .iter()
                .flat_map(|r| &r.branches)
                .any(|b| b.name == branch)
        {
            against.push(format!(
                "proposal {id} is of branch {branch}, which is not the piece's"
            ));
        }
        if record.word != Some(Word::GivenUp) && !found.tasks.is_empty() {
            against.push(format!("its tasks {} are open", found.tasks.join(", ")));
        }
        if let Some(alias) = &piece.alias {
            let rig = alias.split_once('/').map(|(rig, _)| rig);
            for scope in rig.map(Some).into_iter().chain([None]) {
                for holder in [Some(alias.as_str()), id].into_iter().flatten() {
                    for bead in self.list(scope, &["--assignee", holder, "--status", UNCLOSED])? {
                        let other = text(&bead, "id").unwrap_or_default();
                        if other != piece.name {
                            against.push(format!("the hand also holds {other}"));
                        }
                    }
                }
            }
        }
        let scratch = self.scratch_of(piece);
        let mut dirs: Vec<&Path> = found.folders.iter().map(|f| f.path.as_path()).collect();
        dirs.extend(scratch.as_deref());
        against.extend(self.in_use(&dirs, id)?);
        if let Some(scratch) = &scratch {
            against.extend(self.unsaved(scratch)?);
        }
        if let Some(session) = &piece.session {
            let time = |value: &Value, key| text(value, key).and_then(|t| Utc::parse(t).ok());
            let closed = piece.bead.as_ref().and_then(|b| time(b, "closed_at"));
            if closed.is_some_and(|closed| time(session, "created_at") > Some(closed)) {
                against.push("the session under the alias is newer than the closed bead".into());
            }
            if !self.is_caller(piece) && self.args.session.as_deref() != id {
                let id = id.unwrap_or_default();
                against.push(format!(
                    "session {id} runs under the alias: pass --session {id}"
                ));
            }
        }
        if against.is_empty() {
            record.session = id.map(String::from).or(record.session);
            Ok((found, record))
        } else {
            Err(Stop::Refused(against.join("\n")))
        }
    }

    fn record(&self, piece: &Piece, found: &Found) -> Result<Record, Stop> {
        let earlier = piece.record.clone();
        let said = self.args.ending.clone();
        if said.is_none() && piece.open_bead().is_some() && earlier.is_none() {
            return Err(Stop::Refused(
                "say how it ended: --done, --set-down or --given-up".into(),
            ));
        }
        if said.is_none() && piece.bead.is_none() {
            return Err(Stop::Refused("say how it ended".into()));
        }
        let by = self
            .args
            .by
            .as_deref()
            .or(self.caller())
            .unwrap_or("a person");
        let mut record = earlier.unwrap_or_else(|| Record {
            by: by.to_string(),
            alias: piece.alias.clone(),
            ..Record::default()
        });
        record.folders = found.folders.clone();
        record.branches = found.branches.clone();
        if let Some((_, id, _)) = &found.proposal {
            record.proposal = Some(id.clone());
        }
        // A word said now covers what stands now; an earlier one only what it
        // covered then.
        if let Some((word, why)) = said {
            (record.word, record.why) = (Some(word), why);
            record.by = by.to_string();
            record.given = Vec::new();
            if word == Word::GivenUp {
                let folders = found.folders.iter().filter_map(|f| f.head.clone());
                let branches = found.branches.iter();
                let branches = branches.flat_map(|b| [b.local.clone(), b.forge.clone()]);
                let parked = found.parked.iter().map(|parked| parked.2.clone());
                let proposed = found.proposal.iter().filter_map(|p| text(&p.2, "head"));
                record.given = folders
                    .chain(branches.flatten())
                    .chain(parked)
                    .chain(proposed.map(String::from))
                    .collect();
            }
        }
        Ok(record)
    }

    /// Write the record, and in the same write hand the bead to the Mayor,
    /// still in progress, only if it is held as it was read.
    fn write(&self, piece: &Piece, record: &Record, merge: Option<&Merged>) -> Result<(), Stop> {
        let Some(bead) = &piece.bead else {
            self.say(&format!("{}: {}", record.by, record.why));
            return Ok(());
        };
        let json = serde_json::to_string(record).map_err(|e| Stop::Failed(e.to_string()))?;
        let entry = format!("{RECORD}={json}");
        let merged = merge.map(|merge| format!("{MERGED_COMMIT}={}", merge.commit));
        let mut rest = vec!["update", &piece.name, "--set-metadata", &entry];
        rest.extend(merged.iter().flat_map(|m| ["--set-metadata", m]));
        if piece.open_bead().is_some() {
            let status = text(bead, "status").unwrap_or_default();
            let assignee = bead["assignee"].as_str().unwrap_or_default();
            rest.extend(["--status", "in_progress", "--assignee", "mayor"]);
            rest.extend(["--if-assignee", assignee, "--if-status", status]);
            rest.extend(ROUTES.iter().flat_map(|key| ["--unset-metadata", key]));
        }
        self.bd(piece.rig.as_deref(), &rest)
    }
}

impl Run<'_> {
    fn close_session(&self, piece: &Piece, record: &mut Record, id: &str) -> Result<(), Stop> {
        self.gc(None).call(&["session", "close", id])?;
        record.closed = Some(self.now()?);
        self.say(&format!("closed: session {id}"));
        self.write_again(piece, record)
    }

    /// The record alone, on the bead the Mayor now holds.
    fn write_again(&self, piece: &Piece, record: &Record) -> Result<(), Stop> {
        if piece.bead.is_none() {
            return Ok(());
        }
        let json = serde_json::to_string(record).map_err(|e| Stop::Failed(e.to_string()))?;
        let entry = format!("{RECORD}={json}");
        self.bd(
            piece.rig.as_deref(),
            &["update", &piece.name, "--set-metadata", &entry],
        )
    }

    /// Whether every pass of Gas City's controller under way at `closed` has
    /// ended, and a full one begun after it has too.
    fn passed(&self, closed: u64) -> Result<bool, Stop> {
        let now = self.now()?;
        let since = format!("{}s", now.saturating_sub(closed) + 1800);
        let trace = self
            .gc(None)
            .json(&["trace", "show", "--since", &since, "--json"])?;
        let records = trace["records"].as_array().cloned().unwrap_or_default();
        let of = |kind: &'static str| records.iter().filter(move |r| r["record_type"] == kind);
        let ends: HashMap<&str, &Value> = of("cycle_result")
            .filter_map(|r| Some((text(r, "tick_id")?, r)))
            .collect();
        // A pass cut short because the disk was slow did no work.
        let skipped: HashSet<&str> = records
            .iter()
            .filter(|r| {
                r["site_code"] == "supervisor.fs_pressure" && r["outcome_code"] == "skipped"
            })
            .filter_map(|r| text(r, "tick_id"))
            .collect();
        let controller = records.last().map(|r| &r["controller_instance_id"]);
        let (mut under_way, mut full) = (false, false);
        for start in of("cycle_start") {
            let tick = text(start, "tick_id").unwrap_or_default();
            let began = text(start, "ts").and_then(|ts| Utc::parse(ts).ok());
            let end = ends.get(tick);
            if began.is_some_and(|began| began.0 <= closed) {
                under_way |= end.is_none() && Some(&start["controller_instance_id"]) == controller;
            } else {
                full |= !skipped.contains(tick)
                    && end.is_some_and(|end| {
                        end["fields"]["phase"] == "tick" && end["completion_status"] == "completed"
                    });
            }
        }
        Ok(full && !under_way)
    }

    /// Wait until Gas City has let go of the closed session, closing one that
    /// came back.
    fn wait(&self, piece: &Piece, record: &mut Record) -> Result<(), Stop> {
        let Some(alias) = &piece.alias else {
            return Ok(());
        };
        let now = self.now()?;
        // Kept, so that a second run counts from the same time.
        if record.closed.is_none() {
            record.closed = Some(now);
            self.write_again(piece, record)?;
        }
        let closed = record.closed.unwrap_or(now);
        if now.saturating_sub(closed) > WAIT {
            return Ok(());
        }
        let poll = self
            .env
            .get(OsStr::new(POLL))
            .and_then(|v| v.to_str()?.parse().ok());
        let poll = poll.unwrap_or(60);
        self.say("waiting: for Gas City's passes to end");
        for _ in 0..WAIT / 60 {
            std::thread::sleep(Duration::from_secs(poll));
            if !self.passed(record.closed.unwrap_or(now))? {
                continue;
            }
            let back = self.sessions()?;
            let back = back.iter().find(|s| text(s, "alias") == Some(alias));
            match back.and_then(|session| text(session, "id")) {
                Some(id) => self.close_session(piece, record, id)?,
                None => return Ok(()),
            }
        }
        Err(Stop::Failed("Gas City had not let go of it".into()))
    }
}

/// What is left, and whether a step has failed, which stops the rest.
#[derive(Default)]
struct Left {
    things: Vec<String>,
    stopped: bool,
}

impl Left {
    fn step(&mut self, what: String, act: impl FnOnce() -> Result<Option<String>, Stop>) {
        let why = match act {
            _ if self.stopped => "not reached".into(),
            act => match act() {
                Ok(None) => return,
                Ok(Some(why)) => why,
                Err(error) => {
                    self.stopped = true;
                    error.to_string()
                }
            },
        };
        self.things.push(format!("{what}: {why}"));
    }
}

fn failed(error: std::io::Error) -> Stop {
    Stop::Failed(error.to_string())
}

impl Run<'_> {
    /// Do each step in order; what is left, with why.
    fn carry_out(&self, piece: &Piece, found: &Found, record: &mut Record) -> Vec<String> {
        let mut left = Left::default();
        left.step("the session".into(), || {
            if let Some(id) = piece.session.as_ref().and_then(|s| text(s, "id")) {
                self.close_session(piece, record, id)?;
            }
            self.wait(piece, record)?;
            Ok(None)
        });
        if record.word == Some(Word::GivenUp)
            && let Some((repo, id, state)) = &found.proposal
            && state["status"] == "open"
        {
            left.step(format!("proposal {id}"), || {
                record.withdrawn = true;
                self.write_again(piece, record)?;
                self.withdraw(record, repo, id)
            });
        }
        let record = &*record;
        for branch in &found.branches {
            let what = format!(
                "the forge's branch {} of {}",
                branch.name,
                branch.repo.display()
            );
            left.step(what, || self.settle_forge(found, record, branch));
        }
        for folder in &found.folders {
            let what = format!("folder {}", folder.path.display());
            left.step(what, || self.remove_folder(folder));
        }
        for branch in &found.branches {
            let what = format!("branch {} of {}", branch.name, branch.repo.display());
            left.step(what, || self.remove_branch(piece, found, record, branch));
        }
        for (repo, name, at) in &found.parked {
            left.step(format!("parked attempt {name}"), || {
                if !self.gone(found, record, repo, at)? {
                    let why = format!("kept at {at}, which has not landed");
                    if record.word == Some(Word::SetDown) {
                        self.keep(format!("parked attempt {name}: {why}"));
                        return Ok(None);
                    }
                    return Ok(Some(why));
                }
                git(self.env, repo, &["update-ref", "-d", name, at], &[])?;
                self.say(&format!("removed: parked attempt {name} at {at}"));
                Ok(None)
            });
        }
        if let Some(dir) = self.scratch_of(piece) {
            let what = format!("scratch {}", dir.display());
            left.step(what, || self.remove_scratch(piece, &dir));
        }
        if piece.kind == Kind::Feature {
            left.step("the publish evidence".into(), || {
                let dir = state::evidence_root(&self.city).join(&piece.slug);
                if dir.exists() {
                    if let Some(who) = self.in_use(&[&dir], None)? {
                        return Err(Stop::Failed(who));
                    }
                    fs::remove_dir_all(&dir).map_err(failed)?;
                    self.say(&format!("removed: {}", dir.display()));
                }
                Ok(None)
            });
        }
        let rig = piece.rig.as_deref();
        for id in found.tasks.iter().filter(|_| piece.kind == Kind::Build) {
            left.step(format!("task {id}"), || {
                let reason = format!("Given up: {}", record.why);
                self.bd(rig, &["close", id, "--reason", &reason])?;
                self.say(&format!("closed: task {id}"));
                Ok(None)
            });
        }
        for id in &found.convoys {
            left.step(format!("convoy {id}"), || self.close_convoy(rig, id));
        }
        if let Some(alias) = &piece.alias {
            left.step("the record of the hand's kind".into(), || {
                if let Ok(table) = crate::capacity::table::load(&self.city) {
                    let dir = table.dir(&self.city);
                    crate::policy::hands::remove(&dir, alias).map_err(Stop::Failed)?;
                }
                Ok(None)
            });
        }
        left.things
    }

    /// Whether what stands at `commit` may go: it landed, or was given up.
    fn gone(
        &self,
        found: &Found,
        record: &Record,
        repo: &Path,
        commit: &str,
    ) -> Result<bool, Stop> {
        Ok(record.given.iter().any(|given| given == commit) || self.landed(found, repo, commit)?)
    }

    fn withdraw(&self, record: &Record, repo: &Path, id: &str) -> Result<Option<String>, Stop> {
        let state = forge(self.env, repo, &["state", id])?;
        if !text(&state, "head").is_some_and(|head| record.given.iter().any(|g| g == head)) {
            return Ok(Some("its head has moved".into()));
        }
        forge(self.env, repo, &["delete", id])?;
        self.say(&format!("withdrawn: proposal {id}"));
        Ok(None)
    }

    /// A branch that may go is deleted from the forge at its recorded head;
    /// one that has not landed is kept there as well as here.
    fn settle_forge(
        &self,
        found: &Found,
        record: &Record,
        b: &Branch,
    ) -> Result<Option<String>, Stop> {
        let name = format!("refs/heads/{}", b.name);
        let mut head = b.forge.as_ref();
        if let Some(at) = head
            && self.gone(found, record, &b.repo, at)?
        {
            forge(self.env, &b.repo, &["delete-ref", &name, "--lease", at])?;
            self.say(&format!("removed: forge branch {} at {at}", b.name));
            head = None;
        }
        if let Some(at) = &b.local
            && head != Some(at)
            && !self.gone(found, record, &b.repo, at)?
        {
            forge(self.env, &b.repo, &["push-ref", &name])?;
            if !forge_branches(self.env, &b.repo)?.contains(&(b.name.clone(), at.clone())) {
                return Err(Stop::Failed("the forge does not show the push".into()));
            }
            self.say(&format!("pushed: branch {} at {at}", b.name));
        }
        Ok(None)
    }

    /// Looked at once more, since the session could write until it closed.
    fn remove_folder(&self, folder: &Folder) -> Result<Option<String>, Stop> {
        let path = &folder.path;
        if let Some(who) = self.in_use(&[path], None)? {
            return Err(Stop::Failed(who));
        }
        if let Some(head) = &folder.head {
            if path.is_dir() {
                if let Some(change) = self.change(path, &[])? {
                    return Err(Stop::Failed(format!("a change no commit has: {change}")));
                }
                if commit_at(self.env, path, "HEAD")?.as_ref() != Some(head) {
                    return Err(Stop::Failed("its commit has moved".into()));
                }
            }
            let remove = argv!["worktree", "remove", "--force", "--force", path];
            git(self.env, &folder.repo, &remove, &[])?;
        } else if path.exists() {
            fs::remove_dir_all(path).map_err(failed)?;
        }
        self.say(&format!("removed: folder {}", path.display()));
        Ok(None)
    }

    /// The local branch, at its recorded commit and no other.
    fn remove_branch(
        &self,
        piece: &Piece,
        found: &Found,
        record: &Record,
        b: &Branch,
    ) -> Result<Option<String>, Stop> {
        for at in [&b.local, &b.forge].into_iter().flatten() {
            if self.gone(found, record, &b.repo, at)? {
                continue;
            }
            let why = format!("kept at {at}, which has not landed");
            if piece.feature_owned() || record.word == Some(Word::SetDown) {
                self.keep(format!("branch {}: {why}", b.name));
                return Ok(None);
            }
            return Ok(Some(why));
        }
        let Some(at) = &b.local else {
            return Ok(None);
        };
        let listed = list_worktrees(self.env, &b.repo)?;
        if listed.iter().any(|w| w.branch.as_deref() == Some(&b.name)) {
            return Ok(Some("another folder stands on it".into()));
        }
        let name = format!("refs/heads/{}", b.name);
        git(self.env, &b.repo, &["update-ref", "-d", &name, at], &[])?;
        self.say(&format!("removed: branch {} at {at}", b.name));
        Ok(None)
    }

    fn close_convoy(&self, rig: Option<&str>, id: &str) -> Result<Option<String>, Stop> {
        if self.gc(rig).show(id)?["status"] != "closed" {
            let mut args = vec!["convoy"];
            args.extend(rig.iter().flat_map(|rig| ["--rig", rig]));
            args.extend(["close", id]);
            self.gc(rig).call(&args)?;
            self.say(&format!("closed: convoy {id}"));
        }
        Ok(None)
    }

    /// Remove the piece's one scratch directory, unless it is another's too.
    fn remove_scratch(&self, piece: &Piece, dir: &Path) -> Result<Option<String>, Stop> {
        let suffix = format!("{HAND_PREFIX}{}", piece.slug);
        let mut keeper = piece.feature_owned().then(|| "the feature".to_string());
        for (rig, _, _) in &self.stores {
            let labelled = ["--label", &piece.slug, "--status", UNCLOSED];
            let beads = self.list(rig.as_deref(), &labelled)?;
            let mut others = beads.iter().filter_map(|bead| text(bead, "id"));
            keeper = keeper.or_else(|| others.find(|id| *id != piece.name).map(String::from));
        }
        keeper = keeper.or(self.sessions()?.iter().find_map(|session| {
            let alias = text(session, "alias")?;
            let other = alias.rsplit('/').next() == Some(&suffix);
            (other && Some(alias) != piece.alias.as_deref()).then(|| alias.to_string())
        }));
        // Another's scratch, and a feature's, is kept and is not left over.
        if let Some(keeper) = keeper {
            self.keep(format!("scratch {}: {keeper} uses it", dir.display()));
            return Ok(None);
        }
        let unsaved = || Ok::<_, Stop>(self.unsaved(dir)?.into_iter().next());
        if let Some(why) = self
            .in_use(&[dir], None)?
            .map_or_else(unsaved, |w| Ok(Some(w)))?
        {
            return Err(Stop::Failed(why));
        }
        fs::remove_dir_all(dir).map_err(failed)?;
        self.say(&format!("removed: scratch {}", dir.display()));
        Ok(None)
    }

    fn settle(
        &self,
        piece: &Piece,
        found: &Found,
        record: &Record,
        left: &[String],
    ) -> Result<(), Stop> {
        for thing in left {
            self.say(&format!("left: {thing}"));
        }
        if piece.bead.is_none() {
            return Ok(());
        }
        let rig = piece.rig.as_deref();
        let word = match record.word {
            Some(Word::Done) => " as done",
            Some(Word::SetDown) => " as set down",
            Some(Word::GivenUp) => " as given up",
            None => "",
        };
        let mut comment = format!("Cleared{word} by {}: {}", record.by, record.why);
        for b in &record.branches {
            let at = b.local.as_ref().or(b.forge.as_ref());
            let at = at.map_or("?", String::as_str);
            let repo = b.repo.display();
            comment += &format!("\nbranch {} of {repo} stood at {at}", b.name);
        }
        for kept in self.kept.borrow().iter() {
            comment += &format!("\nkept: {kept}");
        }
        for thing in left {
            comment += &format!("\nleft: {thing}");
        }
        self.bd(rig, &["comments", "add", &piece.name, &comment])?;
        // What is left has an open bead behind it, though it was closed.
        if piece.open_bead().is_none() && left.is_empty() {
            return Ok(());
        }
        if left.is_empty() && record.word != Some(Word::SetDown) {
            let mut reason = record.why.clone();
            if let Some(merge) = &found.merge {
                reason += &format!("\nMerged as {}", merge.commit);
            }
            self.bd(rig, &["close", &piece.name, "--reason", &reason])?;
            self.say(&format!("closed: {}", piece.name));
        } else {
            let rest = [
                "update",
                &piece.name,
                "--status",
                "open",
                "--assignee",
                "mayor",
            ];
            self.bd(rig, &rest)?;
            self.say(&format!("handed to the Mayor: {}", piece.name));
        }
        Ok(())
    }

    // The unit outlives the session the program closes.

    fn detach(&self, piece: &Piece) -> Result<(), Stop> {
        let program = std::env::current_exe().map_err(|e| Stop::Failed(e.to_string()))?;
        let program = program.display().to_string();
        let city = self.city.display().to_string();
        let name = if piece.bead.is_some() {
            &piece.name
        } else {
            piece.alias.as_ref().unwrap_or(&piece.name)
        };
        let path = self
            .env
            .get(OsStr::new("PATH"))
            .cloned()
            .unwrap_or_default();
        let mut args = argv![
            "--user",
            "--collect",
            "--expand-environment=no",
            format!("--unit=weforge-clear-{}", name.replace('/', "-")),
            format!("--working-directory={city}"),
            format!("--setenv=PATH={}", path.to_string_lossy()),
            format!("--setenv=GC_CITY={city}"),
            format!("--property=ExecStopPost={program} {name} --lost --city {city}"),
            "--",
            &program,
        ]
        .to_vec();
        args.extend(self.args.words.iter().cloned());
        // What the unit cannot know: it has no session, so no alias either.
        if self.args.piece.is_none() {
            args.push(name.into());
        }
        args.extend(argv!["--unit", "--city", &city]);
        if let Some(by) = self.caller() {
            args.extend(argv!["--by", by]);
        }
        if let Some(id) = piece.session.as_ref().and_then(|s| text(s, "id")) {
            args.extend(argv!["--session", id]);
        }
        if let Some(scratch) = &self.scratch {
            args.extend(argv!["--scratch", scratch]);
        }
        call(self.env, &self.city, "systemd-run", &args, &[])?;
        self.say(&format!(
            "handed on: unit weforge-clear-{name}; log {}",
            self.log.display()
        ));
        Ok(())
    }
}
