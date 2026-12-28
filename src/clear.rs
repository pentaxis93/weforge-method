//! `weforge-clear`: whoever finishes a piece of work, a hand's, a build or a
//! feature, clears it away, and no work is lost in doing so.
//!
//! The design is docs/superpowers/specs/2026-12-27-piece-end-clear-design.md.

mod find;
mod landed;
mod looks;
mod record;
mod remove;
mod session;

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
const UNCLOSED: &str = "open,in_progress,blocked,deferred";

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
    let piece = args.piece.as_deref().unwrap_or("?");
    let what = format!(
        "was cut off. `gc weforge-method clear {piece}` goes on from there; \
         a hand with no bead says its word again."
    );
    u8::from(!tell(args, env, &what))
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
    /// The proposal that was given up: repository, ID and the head it stood
    /// at then.
    offered: Option<(PathBuf, String, String)>,
    /// The proposal that was withdrawn.
    withdrawn: Option<String>,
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
    /// A build's open tasks, each with who holds it, and its convoys.
    tasks: Vec<(String, String)>,
    convoys: Vec<String>,
    /// Why the piece may not be cleared yet.
    early: Vec<String>,
    /// The repositories a feature's pieces were in.
    repos: Vec<PathBuf>,
    /// The branches the clearings of a feature's pieces recorded.
    recorded: Vec<Branch>,
    /// What cannot be looked at, and so is left.
    unseen: Vec<(Branch, &'static str)>,
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let read = fs::read_dir(dir).into_iter().flatten().flatten();
    read.map(|entry| entry.path())
}

fn failed(error: std::io::Error) -> Stop {
    Stop::Failed(error.to_string())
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
        run.log = run.log_of(piece);
        Ok(run)
    }

    fn log_of(&self, piece: &str) -> PathBuf {
        let log = format!("clear-{}.log", piece.replace('/', "-"));
        state::city_dir(&self.city).join(log)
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

impl Run<'_> {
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
        // The unit logs under the piece its words name.
        let log = self.log_of(self.args.piece.as_deref().unwrap_or(name));
        self.say(&format!(
            "handed on: unit weforge-clear-{name}; log {}",
            log.display()
        ));
        Ok(())
    }
}
