//! `close build`: remove what a merged build left, close its convoy and close
//! its part or record the merge on it, or on a recorded decision with
//! `--discard` do so for a build given up.
//!
//! The close proves before it removes. Without `--discard` the build's
//! proposal must read merged on its forge, whatever head it merged at and
//! whatever its checks did; a refusal changes nothing. A build whose publish
//! ended at `proposed` first leaves the wait's record on its part, and while
//! its proposal is open it stops there with `waits:` and removes nothing.
//! At a merge the close keeps by a ref the history the merge does not hold,
//! records how the merge differs from what was tested, and leaves what an open
//! session or an open task names. After that each step skips what is already
//! gone, and a step that fails is printed while the later steps still run.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::clock;
use crate::forge::project::{self, Forge};
use crate::hand::Stop;
use crate::merged;
use crate::stop::rig_for_root;
use crate::wait::{self, Record};

use super::{
    Busy, Env, Gc, Guard, Handled, Level, argv, bring_level_mode, call, call_json, delete_branch,
    find_city, forge, git, list_worktrees, meta, remove_linked_worktree, remove_parked_refs, say,
    short, text,
};

/// Run the command; the status is its exit code.
pub fn run(
    build_root: String,
    rig: Option<String>,
    discard: bool,
    city: Option<PathBuf>,
    env: &Env,
) -> i32 {
    let args = Args {
        build_root,
        rig,
        discard,
    };
    match close(&args, city, env) {
        Ok(false) => 0,
        Ok(true) => 1,
        Err(Stop::Refused(message)) => {
            eprintln!("close build: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("close build: {message}");
            1
        }
    }
}

struct Args {
    build_root: String,
    rig: Option<String>,
    discard: bool,
}

/// What the steps need to know.
struct Plan<'a> {
    /// `--discard`: the work is given up, so no proof stands and the part stays.
    discard: bool,
    /// A dry run says what it would do and changes nothing.
    dry: bool,
    /// What the sweep's earlier steps handled, when the sweep runs the steps.
    handled: Option<&'a Handled>,
    /// The sweep's guard on a worktree or a working directory it must not
    /// remove, when the sweep runs the steps.
    guard: Option<&'a Guard<'a>>,
    /// The helper root's ID, when the sweep runs the steps: the copies of the
    /// delivery that an older publish renamed and kept are named after it.
    copies_of: Option<String>,
    city: PathBuf,
    here: PathBuf,
    rig: String,
    repo: PathBuf,
    /// The delivery worktree, branch and working directory the helper records.
    worktree: Option<PathBuf>,
    branch: Option<String>,
    artifact_root: Option<PathBuf>,
    tested: Option<String>,
    convoy: Option<String>,
    part: Option<String>,
    /// The forge's default branch and the commit the checkout is brought to
    /// (the merged commit, or under `--discard` the forge's head), or why the
    /// forge would not say.
    checkout: Result<(String, String), String>,
    /// The commit the proposal merged as, when it was proved.
    merged: Option<String>,
    /// What `close build` read of the merge, when it proved one itself.
    proof: Option<Proof>,
    /// The part as `bd show` printed it, when `close build` has read it.
    part_bead: Option<Value>,
    /// Where the branch a merge leaves on the forge is read from.
    forge_branch: ForgeBranch,
    /// The convoy's status and members, when `close build` has read them.
    convoy_read: Option<Result<(bool, Vec<Member>), String>>,
    env: &'a Env,
}

/// What names the branch a merge left on the forge.
enum ForgeBranch {
    /// No merge, or nothing to ask.
    None,
    /// `state`'s answer, which the close has read.
    Read(Value),
    /// The proposal to read the state of.
    Ask(String),
}

/// What `close build` read of a merge the forge recorded.
struct Proof {
    merged: merged::Merged,
    /// The default branch's head, when the forge gave one.
    default_head: Option<String>,
    /// Whether the default branch holds the merged commit.
    held: bool,
    /// The factory's heads, the newest last.
    heads: Vec<String>,
    tested: String,
}

/// What the close made of the merge before it removed anything.
struct Settled {
    /// The part may close: the merged head holds the newest head, or none.
    closes: bool,
    /// The merge was recorded on the part by this run.
    recorded: bool,
}

fn close(args: &Args, city: Option<PathBuf>, env: &Env) -> Result<bool, Stop> {
    let here = std::env::current_dir().map_err(|error| Stop::Failed(error.to_string()))?;
    let city = find_city(city, env)?;
    let rig_list = |here: &Path| {
        crate::rigs::listing_or(&city, || {
            call_json(
                env,
                here,
                "gc",
                &argv!["--city", &city, "rig", "list", "--json"],
            )
        })
    };
    let mut listing = None;
    let rig = match &args.rig {
        Some(rig) => rig.clone(),
        None => {
            let found = rig_list(&here)?;
            let rig = rig_for_root(&found, &args.build_root)?;
            listing = Some(found);
            rig
        }
    };
    let gc = Gc {
        env,
        city: &city,
        here: &here,
        rig: Some(&rig),
    };

    let root = gc.show(&args.build_root)?;
    let helper = match meta(&root, "weforge.publish.helper_root") {
        Some(id) => Some(gc.show(id)?),
        None => None,
    };
    let record = |key: &str| -> Result<Option<String>, Stop> {
        match &helper {
            Some(helper) => match meta(helper, key) {
                Some(value) => Ok(Some(value.to_string())),
                None if args.discard => Ok(None),
                None => Err(Stop::Refused(format!("the helper root records no {key}"))),
            },
            None if args.discard => Ok(None),
            None => Err(Stop::Refused(format!(
                "{} records no weforge.publish.helper_root, so it was not published; \
                 give it up with --discard",
                args.build_root
            ))),
        }
    };
    let proposal = record("weforge.forge.propose.id")?;
    let tested = record("weforge.publish.tested_commit")?;
    let repository = record("weforge.publish.repository")?;
    let worktree = record("weforge.publish.worktree")?;
    let part = record("weforge.publish.part")?;
    let mut convoy = record("weforge.publish.convoy")?;
    let artifact_root = record("weforge.publish.artifact_root")?;
    let branch = helper
        .as_ref()
        .and_then(|helper| meta(helper, "weforge.publish.branch"))
        .map(String::from);

    // A build given up before publish has the root's convoy and the rig's
    // repository.
    if convoy.is_none() {
        convoy = meta(&root, "gc.input_convoy_id").map(String::from);
    }
    let repo = match repository {
        Some(repository) => PathBuf::from(repository),
        None => {
            let found = match listing {
                Some(found) => found,
                None => rig_list(&here)?,
            };
            found["rigs"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|entry| entry["name"].as_str() == Some(rig.as_str()))
                .and_then(|entry| entry["path"].as_str())
                .map(PathBuf::from)
                .ok_or_else(|| Stop::Refused(format!("the city has no rig {rig} with a path")))?
        }
    };

    // A build that ended at its proposal leaves the wait's record before it
    // reads the forge, so that a forge that will not answer, or an owner who
    // merged first, still finds the wait recorded. A discard writes none: a
    // record the Mayor removed must not return.
    let waits = !args.discard
        && helper
            .as_ref()
            .and_then(|helper| meta(helper, "gc.build.publish_reason"))
            == Some("proposed");

    // The proof, and the withdrawal of an open proposal under --discard.
    let mut merge = None;
    let mut forge_branch = ForgeBranch::None;
    let mut part_bead = None;
    let mut held_heads = None;
    if proposal.is_none() {
        say("gone: proposal (none recorded)");
    }
    if let Some(proposal) = &proposal {
        if waits {
            let part = part.as_deref().unwrap_or_default();
            let tested = tested.as_deref().unwrap_or_default();
            let (bead, heads) =
                leave_record(&gc, env, &repo, &args.build_root, proposal, part, tested)?;
            part_bead = Some(bead);
            held_heads = Some(heads);
        }
        // The proof reads the merged head, which an owner's own revision may
        // be: `--fetch` brings it into the repository before `holds`. A
        // discard proves nothing and reads the status alone.
        let mut read = vec![OsStr::new("state"), OsStr::new(proposal)];
        if !args.discard {
            read.push(OsStr::new("--fetch"));
        }
        let state = forge(env, &repo, &read)?;
        if waits && state["status"].as_str() == Some("open") {
            // The owner has not merged: the work waits and nothing is removed.
            say(&format!(
                "waits: part {}: proposal {proposal}",
                part.as_deref().unwrap_or_default()
            ));
            return Ok(false);
        }
        if args.discard {
            if state["status"].as_str() == Some("open") {
                forge(env, &repo, &[OsStr::new("delete"), OsStr::new(proposal)])?;
                say(&format!("removed: proposal {proposal}"));
            }
        } else {
            // The forge says whether the proposal merged: whatever head it
            // merged at, and whatever its checks did.
            let tested = tested.as_deref().unwrap_or_default();
            merge = Some(merged::merged(&state).ok_or_else(|| {
                Stop::Refused(format!(
                    "proposal {proposal} is not merged (the tested commit is {tested})"
                ))
            })?);
            forge_branch = ForgeBranch::Read(state);
        }
    }

    // The checkout's target is step 1's own read: a failure of it is that
    // step's failure, and the later steps still run.
    let merged_commit = merge.as_ref().map(|merge| merge.commit.clone());
    let target = checkout_target(env, &repo, merged_commit.as_deref());
    let default_head = target.as_ref().ok().and_then(|target| target.2.clone());
    let checkout = target
        .map(|(branch, level, _)| (branch, level))
        .map_err(|error| error.to_string());

    // What a merge needs read before any step changes anything: the part, for
    // the factory's heads; the convoy, for the build's own members; and who
    // works where, for the worktrees a session or a task still names.
    let mut proof = None;
    let mut convoy_read = None;
    let mut busy = Busy::default();
    if let Some(merge) = merge {
        let tested = tested.clone().unwrap_or_default();
        let part_id = part.as_deref().unwrap_or_default();
        let bead = match part_bead.take() {
            Some(bead) => bead,
            None => gc.show(part_id)?,
        };
        let heads = held_heads.unwrap_or_else(|| Record::read(&bead).heads);
        let heads = if heads.is_empty() {
            vec![tested.clone()]
        } else {
            heads
        };
        part_bead = Some(bead);
        convoy_read = convoy.as_deref().map(|convoy| read_members(&gc, convoy));
        let members = match &convoy_read {
            Some(Ok((_, members))) => members.iter().map(|member| member.id.clone()).collect(),
            _ => Vec::new(),
        };
        let helper_id = meta(&root, "weforge.publish.helper_root").unwrap_or_default();
        let own = Own {
            root: &args.build_root,
            helper: helper_id,
            members: &members,
        };
        busy = read_busy(env, &city, &here, &rig, &own)?;
        let held = default_head
            .as_deref()
            .is_some_and(|head| merged::holds(env, &repo, head, &merge.commit));
        proof = Some(Proof {
            merged: merge,
            default_head,
            held,
            heads,
            tested,
        });
    }
    let guard = |path: &Path| busy.why(path);

    let plan = Plan {
        discard: args.discard,
        dry: false,
        handled: None,
        guard: proof.as_ref().map(|_| &guard as &Guard),
        copies_of: None,
        city: city.clone(),
        here: here.clone(),
        rig: rig.clone(),
        repo,
        worktree: worktree.map(PathBuf::from),
        branch,
        artifact_root: artifact_root.map(PathBuf::from),
        tested,
        convoy,
        part,
        checkout,
        merged: merged_commit,
        proof,
        part_bead,
        forge_branch,
        convoy_read,
        env,
    };
    Ok(plan.steps())
}

/// A member of a build's convoy: its ID and the `work_dir` its record gives.
#[derive(Clone)]
struct Member {
    id: String,
    work_dir: Option<String>,
}

/// Whether the convoy is open, and its members, or why they could not be read.
/// `bd show` of a convoy gives each bead it tracks whole, records and all, so
/// one read of the store serves the convoy and every member: `gc convoy status`
/// gave the same status and IDs in seconds, with each member's record a read
/// of its own after it.
fn read_members(gc: &Gc, convoy: &str) -> Result<(bool, Vec<Member>), String> {
    let bead = gc.show(convoy).map_err(|error| error.to_string())?;
    if bead["id"].as_str() != Some(convoy) || bead["issue_type"].as_str() != Some("convoy") {
        return Err(format!("bead {convoy} is not a convoy"));
    }
    let open = bead["status"].as_str() != Some("closed");
    let members = bead["dependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|dependency| dependency["dependency_type"].as_str() == Some("tracks"))
        .filter_map(|member| {
            Some(Member {
                id: member["id"].as_str()?.to_string(),
                work_dir: meta(member, "work_dir").map(String::from),
            })
        })
        .collect();
    Ok((open, members))
}

/// The build's own beads, which guard nothing.
struct Own<'a> {
    root: &'a str,
    helper: &'a str,
    members: &'a [String],
}

impl Own<'_> {
    fn owns(&self, bead: &Value) -> bool {
        let id = bead["id"].as_str().unwrap_or_default();
        let under = meta(bead, "gc.root_bead_id").unwrap_or_default();
        id == self.root
            || (!self.helper.is_empty() && id == self.helper)
            || self.members.iter().any(|member| member == id)
            || under == self.root
            || (!self.helper.is_empty() && under == self.helper)
    }
}

/// Where open sessions and open tasks work, except the session this close runs
/// in and the build's own beads: the pointer's own close removes what it
/// removes today.
fn read_busy(env: &Env, city: &Path, here: &Path, rig: &str, own: &Own) -> Result<Busy, Stop> {
    let mut busy = Busy::default();
    let named = |name: &str, value: &str| {
        env.get(OsStr::new(name))
            .is_some_and(|have| !have.is_empty() && have == OsStr::new(value))
    };
    let city_store = Gc {
        env,
        city,
        here,
        rig: None,
    };
    let sessions = city_store.json(&["session", "list", "--json"])?;
    busy.add_sessions(&sessions, |session| {
        let alias = text(session, "alias").unwrap_or_default();
        let id = text(session, "id").unwrap_or_default();
        (!alias.is_empty() && named("GC_ALIAS", alias))
            || (!id.is_empty() && named("GC_SESSION_ID", id))
    });
    for scope in [Some(rig), None] {
        let store = Gc {
            env,
            city,
            here,
            rig: scope,
        };
        let beads = store.bd_json(&["list", "--json", "-n", "0", "--status", Busy::OPEN_TASKS])?;
        busy.add_tasks(&beads, |bead| own.owns(bead));
    }
    Ok(busy)
}

/// Write the wait's record on the build's part from the helper's values: the
/// proposal, the repository, the time, the build and the tested commit among
/// the heads, each only where the part holds none. A record already there, a
/// hand's among them, is kept as it is. Returns the part as it was read and the
/// heads the record now holds.
fn leave_record(
    gc: &Gc,
    env: &Env,
    repo: &Path,
    build: &str,
    proposal: &str,
    part: &str,
    tested: &str,
) -> Result<(Value, Vec<String>), Stop> {
    if !wait::is_commit(tested) {
        return Err(Stop::Refused(format!(
            "the tested commit {tested:?} is not a full commit"
        )));
    }
    let bead = gc.show(part)?;
    let record = Record::read(&bead);
    // A closed part with no record has had its wait ended. A build's root
    // closing late must not write it back, or the merge would be told again.
    if record.proposal.is_none() && bead["status"] == "closed" {
        return Ok((bead, vec![tested.to_string()]));
    }
    let since = clock::now(env).map_err(|error| Stop::Failed(error.to_string()))?;
    let mut writes = record.writes(proposal, repo, &since, tested)?;
    if record.build.is_none() {
        let at = writes
            .iter()
            .position(|(key, _)| *key == wait::HEADS)
            .unwrap_or(writes.len());
        writes.insert(at, (wait::BUILD, build.to_string()));
    }
    let mut heads = record.heads;
    if !heads.iter().any(|head| head == tested) {
        heads.push(tested.to_string());
    }
    if !writes.is_empty() {
        update_part(gc, part, &writes)?;
    }
    Ok((bead, heads))
}

/// `bd update <part> --set-metadata ...` in the rig's store, as every other call
/// of the close does.
fn update_part(gc: &Gc, part: &str, writes: &[(&str, String)]) -> Result<(), Stop> {
    let mut args: Vec<String> = wait::update_args(part, writes, &[])
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    args.splice(
        1..1,
        ["--rig".to_string(), gc.rig.unwrap_or_default().to_string()],
    );
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    gc.call(&args)?;
    Ok(())
}

/// What a sweep needs to close a build whose merge it has confirmed.
pub struct Confirmed<'a> {
    pub env: &'a Env,
    pub city: &'a Path,
    pub here: &'a Path,
    pub rig: &'a str,
    pub repo: &'a Path,
    /// The helper root as `bd show` printed it, and its ID.
    pub helper: &'a Value,
    pub helper_id: &'a str,
    /// The commit the proposal merged as.
    pub merged: &'a str,
    /// The repository's default branch, where the caller has read it from the
    /// forge already; the close asks the forge otherwise.
    pub default_branch: Option<&'a str>,
    pub dry: bool,
    pub handled: &'a Handled,
    /// What the sweep will not remove: a worktree or working directory an open
    /// session or an open task names. The confirmed merge is the proof of the
    /// work in them, not of nobody using them.
    pub guard: &'a Guard<'a>,
}

/// Take the steps of `close build` for a build whose helper root records a
/// confirmed merge. A record the helper lacks is a step that finds nothing to
/// do. The status is whether any step failed.
pub fn close_confirmed(build: &Confirmed) -> bool {
    let helper = |key: &str| meta(build.helper, key).map(String::from);
    // Only a forge that names a proposal's branch leaves one for the close.
    let names_branches = matches!(project::resolve(build.repo, None), Ok(Forge::GitHub));
    let forge_branch = helper("weforge.forge.propose.id")
        .filter(|_| names_branches)
        .map_or(ForgeBranch::None, ForgeBranch::Ask);
    let plan = Plan {
        discard: false,
        dry: build.dry,
        handled: Some(build.handled),
        guard: Some(build.guard),
        copies_of: Some(build.helper_id.to_string()),
        city: build.city.to_path_buf(),
        here: build.here.to_path_buf(),
        rig: build.rig.to_string(),
        repo: build.repo.to_path_buf(),
        worktree: helper("weforge.publish.worktree").map(PathBuf::from),
        branch: helper("weforge.publish.branch"),
        artifact_root: helper("weforge.publish.artifact_root").map(PathBuf::from),
        tested: helper("weforge.publish.tested_commit"),
        convoy: helper("weforge.publish.convoy"),
        part: helper("weforge.publish.part"),
        checkout: match build.default_branch {
            Some(branch) => Ok((branch.to_string(), build.merged.to_string())),
            None => checkout_target(build.env, build.repo, Some(build.merged))
                .map(|(branch, level, _)| (branch, level))
                .map_err(|error| error.to_string()),
        },
        merged: Some(build.merged.to_string()),
        proof: None,
        part_bead: None,
        forge_branch,
        convoy_read: None,
        env: build.env,
    };
    plan.steps()
}

/// The default branch to bring level, the commit to bring it to (the merged
/// commit, else the forge's head), and the forge's head when it gave a full one.
fn checkout_target(
    env: &Env,
    repo: &Path,
    merged: Option<&str>,
) -> Result<(String, String, Option<String>), Stop> {
    let answer = forge(env, repo, &[OsStr::new("default-branch")])?;
    let branch = answer["branch"]
        .as_str()
        .filter(|branch| !branch.is_empty())
        .map(String::from)
        .ok_or_else(|| Stop::Failed("weforge-forge default-branch gave no branch".into()))?;
    let head = answer["head"]
        .as_str()
        .filter(|head| head.len() == 40 && head.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(String::from);
    match (merged, head) {
        (Some(merged), head) => Ok((branch, merged.to_string(), head)),
        (None, Some(head)) => Ok((branch, head.clone(), Some(head))),
        (None, None) => Err(Stop::Failed(
            "weforge-forge default-branch gave no full head commit".into(),
        )),
    }
}

impl Plan<'_> {
    fn gc(&self) -> Gc<'_> {
        Gc {
            env: self.env,
            city: &self.city,
            here: &self.here,
            rig: Some(&self.rig),
        }
    }

    fn steps(&self) -> bool {
        let mut failed = false;
        let mut fail = |step: &str, error: Stop| {
            eprintln!("close build: {step}: {error}");
            failed = true;
        };

        // 1. The checkout, level with the merged commit, or under `--discard`
        // or with no proposal recorded, with the forge's head: a checkout past
        // a merged commit holds it, one past the head holds a commit the forge
        // lacks.
        let target = if self.merged.is_some() {
            Level::Merged
        } else {
            Level::Head
        };
        let unread = self.proof.as_ref().is_some_and(|proof| !proof.held);
        match &self.checkout {
            Ok(_) if unread => say(&format!(
                "left: checkout {}: the default branch does not hold the merge",
                self.repo.display()
            )),
            Ok((branch, level)) => bring_level_mode(
                self.env,
                &self.repo,
                branch,
                level,
                target,
                self.dry,
                self.handled,
            ),
            Err(reason) => fail("checkout", Stop::Failed(reason.clone())),
        }

        // What the merge does not hold is kept by a ref, and the merge is
        // recorded on the part, before anything is removed: a failure here
        // removes nothing.
        let settled = match self.settle() {
            Ok(settled) => settled,
            Err(error) => {
                fail("merge", error);
                return true;
            }
        };

        // 2. The delivery worktree and branch.
        let mut delivery_kept = false;
        match &self.worktree {
            Some(path) => {
                delivery_kept = self.kept(path);
                if !delivery_kept && let Err(error) = self.remove_listed_worktree(path) {
                    fail("worktree", error);
                }
            }
            None => say("gone: worktree (none recorded)"),
        }
        match &self.branch {
            Some(branch) if delivery_kept => {
                say(&format!("left: branch {branch}: its worktree is left"));
            }
            Some(branch) => {
                if let Err(error) = self.remove_branch(branch) {
                    fail("branch", error);
                }
            }
            None => say("gone: branch (none recorded)"),
        }
        let forge_branch = match &self.forge_branch {
            ForgeBranch::None => Ok(()),
            ForgeBranch::Read(state) => self.remove_forge_branch(state),
            ForgeBranch::Ask(proposal) => forge(
                self.env,
                &self.repo,
                &[OsStr::new("state"), OsStr::new(proposal)],
            )
            .and_then(|state| self.remove_forge_branch(&state)),
        };
        if let Err(error) = forge_branch {
            fail("forge-branch", error);
        }
        if let Some(helper) = &self.copies_of
            && let Err(error) = self.remove_copies(helper)
        {
            fail("copies", error);
        }

        // 3. The convoy's members: their worktrees and parked refs. A convoy
        // that cannot be read and whose bead the store does not hold is gone.
        let mut convoy_open = None;
        let mut first_member = None;
        if let Some(convoy) = &self.convoy {
            match self.members(convoy) {
                Ok((open, members)) => {
                    convoy_open = Some(open);
                    first_member = members.first().map(|member| member.id.clone());
                    for member in &members {
                        if let Err(error) = self.remove_member(member) {
                            fail(&format!("member {}", member.id), error);
                        }
                    }
                }
                Err(error) => match self.holds_bead(convoy) {
                    Ok(false) => say(&format!("gone: convoy {convoy}")),
                    Ok(true) | Err(_) => fail(&self.convoy_step(convoy), error),
                },
            }
        } else {
            say("gone: convoy (none recorded)");
        }

        // 4. The build's working directory or its untracked reports.
        match &self.artifact_root {
            Some(root) => {
                if let Err(error) = self.remove_artifact_root(root) {
                    fail("working-directory", error);
                }
            }
            None => say("gone: working-directory (none recorded)"),
        }

        // 5. The convoy, then the part.
        if let (Some(convoy), Some(open)) = (&self.convoy, convoy_open) {
            if open && self.dry {
                say(&format!("would-close: convoy {convoy}"));
            } else if open {
                let closed = self
                    .gc()
                    .call(&["convoy", "--rig", &self.rig, "close", convoy]);
                match closed {
                    Ok(_) => say(&format!("closed: convoy {convoy}")),
                    Err(error) => fail(&self.convoy_step(convoy), error),
                }
            } else {
                say(&format!("gone: convoy {convoy}"));
            }
        }
        match self.part_id(first_member.as_deref()) {
            Ok(Some(part)) => {
                if let Err(error) = self.finish_part(&part, settled.as_ref()) {
                    fail("part", error);
                }
            }
            Ok(None) => say("gone: part (none recorded)"),
            Err(error) => fail("part", error),
        }
        failed
    }

    /// The part: the helper's record, else under `--discard` the parent of the
    /// convoy's first member.
    fn part_id(&self, first_member: Option<&str>) -> Result<Option<String>, Stop> {
        if self.part.is_some() || !self.discard {
            return Ok(self.part.clone());
        }
        let Some(member) = first_member else {
            return Ok(None);
        };
        let bead = self.gc().show(member)?;
        Ok(bead["parent"]
            .as_str()
            .or_else(|| {
                bead["dependencies"].as_array()?.iter().find(|dependency| {
                    dependency["dependency_type"].as_str() == Some("parent-child")
                })?["id"]
                    .as_str()
            })
            .filter(|parent| !parent.is_empty())
            .map(String::from))
    }

    fn git_output(&self, rest: &[&str], allowed: &[i32]) -> Result<crate::process::Output, Stop> {
        let rest: Vec<&OsStr> = rest.iter().map(OsStr::new).collect();
        git(self.env, &self.repo, &rest, allowed)
    }

    fn remove_listed_worktree(&self, path: &Path) -> Result<(), Stop> {
        remove_linked_worktree(self.env, &self.repo, path, self.dry, self.handled)
    }

    /// The delivery branch, while its tip is the tested commit (any tip under
    /// `--discard`).
    fn remove_branch(&self, branch: &str) -> Result<(), Stop> {
        let name = format!("refs/heads/{branch}");
        let tip = self.git_output(&["rev-parse", "--verify", "--quiet", &name], &[1])?;
        let tip = tip.stdout.trim().to_string();
        if tip.is_empty() {
            say(&format!("gone: branch {branch}"));
            return Ok(());
        }
        if !(self.discard || self.tested.as_deref() == Some(tip.as_str())) {
            say(&format!(
                "left: branch {branch}: its tip {} is not the tested commit",
                short(&tip)
            ));
            return Ok(());
        }
        self.delete_branch(branch)
    }

    /// The branch the merge `state` reports left on the forge, deleted under a
    /// lease on the merged head, where `state` names one. A forge that names
    /// none, as Radicle does, has nothing here: a patch's branch is the patch's.
    fn remove_forge_branch(&self, state: &Value) -> Result<(), Stop> {
        let (Some(branch), Some(merge)) = (state["branch"].as_str(), merged::merged(state)) else {
            return Ok(());
        };
        if merge.head.is_empty() {
            return Ok(());
        }
        if let Some(handled) = self.handled {
            handled.forge_branch(&self.repo, branch);
        }
        let listing = forge(self.env, &self.repo, &[OsStr::new("branches")])?;
        let listed = listing["branches"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|entry| entry["name"].as_str() == Some(branch))
            .and_then(|entry| entry["head"].as_str());
        let Some(tip) = listed else {
            say(&format!("gone: forge-branch {branch}"));
            return Ok(());
        };
        if tip != merge.head {
            say(&format!(
                "left: forge-branch {branch}: its head {} is not merged",
                short(tip)
            ));
            return Ok(());
        }
        if self.dry {
            say(&format!("would-remove: forge-branch {branch}"));
            return Ok(());
        }
        let args = argv![
            "--repo",
            &self.repo,
            "delete-ref",
            format!("refs/heads/{branch}"),
            "--lease",
            tip
        ];
        // Exit 3 is a refusal, such as a lease the forge no longer holds.
        let output = call(self.env, &self.repo, "weforge-forge", &args, &[3])?;
        if output.status == 3 {
            let answer: Value = serde_json::from_str(&output.stdout)
                .map_err(|error| Stop::Failed(format!("weforge-forge: {error}")))?;
            let reason = answer["refused"].as_str().unwrap_or("refused");
            say(&format!("left: forge-branch {branch}: {reason}"));
            return Ok(());
        }
        say(&format!("removed: forge-branch {branch}"));
        Ok(())
    }

    fn delete_branch(&self, branch: &str) -> Result<(), Stop> {
        delete_branch(self.env, &self.repo, branch, self.dry, self.handled)
    }

    /// Say a worktree is left, and return true, when an open session or an open
    /// task names it.
    fn kept(&self, path: &Path) -> bool {
        if fs::symlink_metadata(path).is_err() {
            return false;
        }
        let Some(why) = self.guard.and_then(|guard| guard(path)) else {
            return false;
        };
        say(&format!("left: worktree {}: {why}", path.display()));
        if let Some(handled) = self.handled {
            handled.leave(path);
        }
        true
    }

    /// The copies of the delivery that an older publish moved aside when it
    /// assembled again: worktrees and branches named `publish-<helper root
    /// id>` and a suffix, set apart from it by `-`, `.` or `_`. The confirmed
    /// merge is the proof of the work in them, as it is of the item worktrees',
    /// so their tips need not be the tested commit.
    fn remove_copies(&self, helper: &str) -> Result<(), Stop> {
        let prefix = format!("publish-{helper}");
        let is_copy = |name: &str| {
            name.strip_prefix(prefix.as_str())
                .is_some_and(|suffix| suffix.len() > 1 && suffix.starts_with(['-', '.', '_']))
        };
        let mut first_error = None;
        let mut note = |result: Result<(), Stop>| {
            if let Err(error) = result {
                first_error.get_or_insert(error);
            }
        };
        // A branch held by a worktree that is left stays with it.
        let mut done: HashSet<String> = HashSet::new();
        for listed in list_worktrees(self.env, &self.repo)?.into_iter().skip(1) {
            let (path, branch) = (listed.path, listed.branch);
            if !path
                .file_name()
                .and_then(OsStr::to_str)
                .is_some_and(&is_copy)
            {
                continue;
            }
            if let Some(branch) = &branch {
                done.insert(branch.clone());
            }
            if self.kept(&path) {
                if let Some(branch) = &branch {
                    say(&format!("left: branch {branch}: its worktree is left"));
                }
                continue;
            }
            note(self.remove_listed_worktree(&path));
            if let Some(branch) = &branch {
                note(self.delete_branch(branch));
            }
        }
        let branches = self.git_output(
            &["for-each-ref", "--format=%(refname:short)", "refs/heads/"],
            &[],
        )?;
        for branch in branches.stdout.lines().filter(|name| is_copy(name)) {
            if done.insert(branch.to_string()) {
                note(self.delete_branch(branch));
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    /// The step that failed on the convoy, named with the part it serves, so
    /// that a failure among many builds says which.
    fn convoy_step(&self, convoy: &str) -> String {
        match &self.part {
            Some(part) => format!("convoy {convoy} of part {part}"),
            None => format!("convoy {convoy} of no recorded part"),
        }
    }

    /// Whether the rig's store holds a bead whose ID is `id` exactly. A record
    /// that is no single ID, such as a list of tasks, names no bead.
    fn holds_bead(&self, id: &str) -> Result<bool, Stop> {
        let listed = self
            .gc()
            .bd_json(&["list", "--id", id, "--all", "--json", "-n", "0"])?;
        Ok(listed
            .as_array()
            .into_iter()
            .flatten()
            .any(|bead| bead["id"].as_str() == Some(id)))
    }

    /// Whether the convoy is open, and its members.
    fn members(&self, convoy: &str) -> Result<(bool, Vec<Member>), Stop> {
        if let Some(read) = &self.convoy_read {
            return read.clone().map_err(Stop::Failed);
        }
        read_members(&self.gc(), convoy).map_err(Stop::Failed)
    }

    /// A member's worktree, from the `work_dir` its record gives, and its
    /// parked refs.
    fn remove_member(&self, member: &Member) -> Result<(), Stop> {
        let mut result = Ok(());
        match &member.work_dir {
            Some(dir) => {
                if !self.kept(Path::new(dir)) {
                    result = self.remove_listed_worktree(Path::new(dir));
                }
            }
            None => say(&format!("gone: worktree (none recorded for {})", member.id)),
        }
        remove_parked_refs(self.env, &self.repo, &member.id, self.dry)?;
        result
    }

    /// The build's working directory, whole when it is a build directory of
    /// the rig's worktrees directory, else only the untracked files it holds
    /// in the checkout.
    fn remove_artifact_root(&self, root: &Path) -> Result<(), Stop> {
        let metadata = match fs::symlink_metadata(root) {
            Ok(metadata) => metadata,
            Err(_) => {
                say(&format!("gone: working-directory {}", root.display()));
                return Ok(());
            }
        };
        let reason = |why: &str| {
            say(&format!(
                "left: working-directory {}: {why}",
                root.display()
            ));
            Ok(())
        };
        if metadata.file_type().is_symlink() {
            return reason("it is a link");
        }
        let real = fs::canonicalize(root).map_err(|error| Stop::Failed(error.to_string()))?;
        if let Some(why) = self.guard.and_then(|guard| guard(&real)) {
            if let Some(handled) = self.handled {
                handled.leave(&real);
            }
            return reason(why);
        }
        let repo = fs::canonicalize(&self.repo).unwrap_or_else(|_| self.repo.clone());
        let worktrees = fs::canonicalize(self.repo.join("worktrees")).ok();
        let is_build_directory = real
            .file_name()
            .and_then(OsStr::to_str)
            .is_some_and(build_directory_name);
        if is_build_directory && worktrees.as_deref() == real.parent() && metadata.is_dir() {
            if let Some(handled) = self.handled {
                handled.worktree(&real);
            }
            if self.dry {
                say(&format!(
                    "would-remove: working-directory {}",
                    root.display()
                ));
                return Ok(());
            }
            fs::remove_dir_all(&real)
                .map_err(|error| Stop::Failed(format!("{}: {error}", real.display())))?;
            say(&format!("removed: working-directory {}", root.display()));
            return Ok(());
        }
        if real != repo && real.starts_with(&repo) {
            let target = real.as_os_str();
            let run = |dry: bool| {
                let mut rest = vec![OsStr::new("clean")];
                if dry {
                    rest.push(OsStr::new("-n"));
                }
                rest.extend([
                    OsStr::new("-f"),
                    OsStr::new("-d"),
                    OsStr::new("-x"),
                    OsStr::new("--"),
                    target,
                ]);
                git(self.env, &self.repo, &rest, &[])
            };
            let would = run(true)?;
            let names: Vec<String> = would
                .stdout
                .lines()
                .filter_map(|line| line.strip_prefix("Would remove "))
                .map(|name| name.trim_end_matches('/').to_string())
                .collect();
            if names.is_empty() {
                return Ok(());
            }
            if let Some(handled) = self.handled {
                for name in &names {
                    handled.report(&self.repo.join(name));
                }
            }
            if !self.dry {
                run(false)?;
            }
            let verb = if self.dry { "would-remove" } else { "removed" };
            for name in names {
                say(&format!(
                    "{verb}: report {}",
                    self.repo.join(name).display()
                ));
            }
            return Ok(());
        }
        reason("it is neither a build directory of the rig's worktrees nor inside its checkout")
    }

    /// Keep by a ref the history the merge does not hold, then record the merge
    /// on the part. `None` where the close did not prove the merge itself.
    fn settle(&self) -> Result<Option<Settled>, Stop> {
        let (Some(proof), Some(part), Some(bead)) = (&self.proof, &self.part, &self.part_bead)
        else {
            return Ok(None);
        };
        let env = self.env;
        let merged = &proof.merged;
        let newest = proof.heads.last().map(String::as_str).unwrap_or_default();
        let head_holds = |commit: &str| merged::holds(env, &self.repo, &merged.head, commit);
        let default_holds = |commit: &str| {
            proof
                .default_head
                .as_deref()
                .is_some_and(|head| merged::holds(env, &self.repo, head, commit))
        };
        let proven = |commit: &str| head_holds(commit) || default_holds(commit);

        // The ref for history the merge replaced, written before anything is
        // removed.
        let mut writes: Vec<(&str, String)> = Vec::new();
        if !proven(&proof.tested) && !proven(newest) {
            let name = format!("refs/weforge/replaced/{part}");
            let present = self.git_output(&["rev-parse", "--verify", "--quiet", &name], &[1])?;
            if present.stdout.trim().is_empty() {
                self.git_output(&["update-ref", &name, newest], &[])?;
            }
            say(&format!("kept: ref {name}"));
            if meta(bead, "weforge.close.replaced") != Some(name.as_str()) {
                writes.push(("weforge.close.replaced", name));
            }
        }

        // The record of the merge.
        let held = proof.held;
        let as_tested = if merged.head.is_empty() {
            "unread"
        } else if !proof.heads.contains(&merged.head) {
            "pushed"
        } else if !held {
            "unread"
        } else if self.merge_tree(proof)? == self.tree_of(&merged.head)? {
            "yes"
        } else {
            "moved"
        };
        let same = meta(bead, "weforge.close.merged_commit") == Some(merged.commit.as_str());
        let merged_at = match meta(bead, "weforge.close.merged_at") {
            Some(at) if same => at.to_string(),
            _ => clock::now(env)
                .map_err(|error| Stop::Failed(error.to_string()))?
                .to_string(),
        };
        let facts = [
            ("weforge.close.merged_commit", merged.commit.clone()),
            ("weforge.close.merged_at", merged_at),
            ("weforge.close.merged_head", merged.head.clone()),
            ("weforge.close.as_tested", as_tested.to_string()),
        ];
        let mut recorded = false;
        for (key, value) in facts {
            if meta(bead, key) != Some(value.as_str()) {
                if key == "weforge.close.merged_commit" {
                    recorded = true;
                }
                writes.push((key, value));
            }
        }
        if !writes.is_empty() {
            update_part(&self.gc(), part, &writes)?;
        }
        // The part closes where the merged head holds the newest head, or none
        // of them (the ref keeps that work); a head held that is not the newest
        // is a round's work the merge does not hold.
        let closes = head_holds(newest) || !proof.heads.iter().any(|head| head_holds(head));
        Ok(Some(Settled { closes, recorded }))
    }

    /// The tree of `commit`.
    fn tree_of(&self, commit: &str) -> Result<String, Stop> {
        let spec = format!("{commit}^{{tree}}");
        Ok(self
            .git_output(&["rev-parse", "--verify", &spec], &[])?
            .stdout
            .trim()
            .to_string())
    }

    /// The tree of the merge's commit: the oldest commit on the default
    /// branch's first-parent line that holds the merged commit, which on GitHub
    /// is the merged commit itself and on Radicle the commit that brought the
    /// revision in.
    fn merge_tree(&self, proof: &Proof) -> Result<String, Stop> {
        let head = proof.default_head.as_deref().unwrap_or_default();
        let merged = &proof.merged.commit;
        let line = self.git_output(&["rev-list", "--first-parent", head], &[])?;
        let line: Vec<&str> = line.stdout.lines().collect();
        // The commits that hold the merged commit are a prefix of the line,
        // newest first: find where it ends.
        let (mut low, mut high) = (0, line.len());
        while low < high {
            let middle = (low + high) / 2;
            if merged::holds(self.env, &self.repo, line[middle], merged) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let oldest = low.checked_sub(1).map_or(head, |at| line[at]);
        self.tree_of(oldest)
    }

    /// Close the part when none of its tasks is open and the build is merged,
    /// else record the merge on it (or, under `--discard`, leave it).
    fn finish_part(&self, part: &str, settled: Option<&Settled>) -> Result<(), Stop> {
        if let Some(handled) = self.handled {
            handled.part(part);
        }
        let Some(commit) = &self.merged else {
            say(&format!(
                "left: part {part}: discarded work; the part is the Mayor's"
            ));
            return Ok(());
        };
        // A build that is not discarded was proved merged before any step ran.
        let gc = self.gc();
        let bead = match &self.part_bead {
            Some(bead) => bead.clone(),
            None => gc.show(part)?,
        };
        if bead["status"].as_str() == Some("closed") {
            say(&format!("gone: part {part}"));
            return Ok(());
        }
        let open = gc.has_open_child(part)?;
        if !open && settled.is_none_or(|settled| settled.closes) {
            if self.dry {
                say(&format!("would-close: part {part}"));
                return Ok(());
            }
            let reason = format!("Merged as {commit}");
            gc.call(&["bd", "--rig", &self.rig, "close", part, "--reason", &reason])?;
            say(&format!("closed: part {part}"));
            return Ok(());
        }
        if let Some(settled) = settled {
            // The merge is on the part already, written before the removals.
            let line = if settled.recorded { "recorded" } else { "gone" };
            say(&format!("{line}: part {part} weforge.close.merged_commit"));
            return Ok(());
        }
        if meta(&bead, "weforge.close.merged_commit") == Some(commit.as_str()) {
            say(&format!("gone: part {part} weforge.close.merged_commit"));
            return Ok(());
        }
        if self.dry {
            say(&format!(
                "would-record: part {part} weforge.close.merged_commit"
            ));
            return Ok(());
        }
        let now = clock::now(self.env).map_err(|error| Stop::Failed(error.to_string()))?;
        gc.call(&[
            "bd",
            "--rig",
            &self.rig,
            "update",
            part,
            "--set-metadata",
            &format!("weforge.close.merged_commit={commit}"),
            "--set-metadata",
            &format!("weforge.close.merged_at={now}"),
        ])?;
        say(&format!(
            "recorded: part {part} weforge.close.merged_commit"
        ));
        Ok(())
    }
}

/// `weforge-build.<slug>.<n>`: a build's working directory by name.
fn build_directory_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("weforge-build.") else {
        return false;
    };
    match rest.rsplit_once('.') {
        Some((slug, n)) => {
            !slug.is_empty() && !n.is_empty() && n.bytes().all(|byte| byte.is_ascii_digit())
        }
        None => false,
    }
}
