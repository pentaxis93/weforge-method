//! `close build`: remove what a merged build left, close its convoy and close
//! its part or record the merge on it, or on a recorded decision with
//! `--discard` do so for a build given up.
//!
//! The close proves before it removes. Without `--discard` the build's
//! proposal must read merged on its forge, whatever head it merged at and
//! whatever its checks did; a refusal changes nothing.
//! At a merge the close keeps by a ref the history the merge does not hold,
//! records the merged commit on the part, and leaves what an open session or an
//! open task names. After that each step skips what is already
//! gone, and a step that fails is printed while the later steps still run.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::forge::project::{self, Forge};
use crate::hand::Stop;
use crate::merged;
use crate::stop::rig_for_root;
use crate::wait::MERGED_COMMIT;

use super::{
    Busy, Env, Gc, Guard, Handled, Level, argv, bring_level_mode, call, commit_at, default_branch,
    find_city, forge, forge_branches, git, lasting_path, meta, parent_of, remove_linked_worktree,
    say, short, text, text_or_number,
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
    city: PathBuf,
    store: Option<String>,
    repo: PathBuf,
    /// The delivery worktree and working directory the helper records.
    worktree: Option<PathBuf>,
    artifact_root: Option<PathBuf>,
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
    convoy_read: Option<Result<Convoy, String>>,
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
    tested: String,
}

fn close(args: &Args, city: Option<PathBuf>, env: &Env) -> Result<bool, Stop> {
    let city = lasting_path(find_city(city, env)?)?;
    let rig_list = || {
        crate::rigs::listing_or(&city, || {
            let city_store = Gc {
                env,
                city: &city,
                rig: None,
            };
            city_store.json(&["rig", "list", "--json"])
        })
    };
    let mut listing = None;
    let (rig, store) = match &args.rig {
        Some(rig) => (rig.clone(), Some(rig.clone())),
        None => {
            let found = rig_list()?;
            let rig = rig_for_root(&found, &args.build_root)?;
            let store = crate::workflow::rig_of(&args.build_root, &found)
                .map_err(Stop::Refused)?
                .0
                .map(str::to_owned);
            listing = Some(found);
            (rig, store)
        }
    };
    let gc = Gc {
        env,
        city: &city,
        rig: store.as_deref(),
    };

    let root = gc.show(&args.build_root)?;
    let helper = match meta(&root, "weforge.publish.helper_root") {
        Some(id) => Some(gc.show(id)?),
        None => None,
    };
    let record = |key: &str| -> Result<Option<String>, Stop> {
        match &helper {
            Some(helper) => {
                // Of these records, only the proposal's id is ever a number.
                let value = match key {
                    "weforge.forge.propose.id" => text_or_number(&helper["metadata"][key]),
                    _ => meta(helper, key).map(String::from),
                };
                match value {
                    Some(value) => Ok(Some(value)),
                    None if args.discard => Ok(None),
                    None => Err(Stop::Refused(format!("the helper root records no {key}"))),
                }
            }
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
                None => rig_list()?,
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

    // The proof, and the withdrawal of an open proposal under --discard.
    let mut merge = None;
    let mut forge_branch = ForgeBranch::None;
    let mut part_bead = None;
    if proposal.is_none() {
        say("gone: proposal (none recorded)");
    }
    if let Some(proposal) = &proposal {
        // The proof reads the merged head, which an owner's own revision may
        // be: `--fetch` brings it into the repository before `holds`. A
        // discard proves nothing and reads the status alone.
        let mut read = vec!["state", proposal];
        if !args.discard {
            read.push("--fetch");
        }
        let state = forge(env, &repo, &read)?;
        if args.discard {
            if state["status"].as_str() == Some("open") {
                forge(env, &repo, &["delete", proposal])?;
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
    let default = default_branch(env, &repo).map_err(|error| error.to_string());
    let default_head = default.as_ref().ok().map(|(_, head)| head.clone());
    let checkout = default.map(|(branch, head)| (branch, merged_commit.clone().unwrap_or(head)));

    // What a merge needs read before any step changes anything: the part, for
    // the merge it may record already; the convoy, for the build's own members; and who
    // works where, for the worktrees a session or a task still names.
    let mut proof = None;
    let mut convoy_read = None;
    let mut busy = Busy::default();
    if let Some(merge) = merge {
        let tested = tested.clone().unwrap_or_default();
        let part_id = part.as_deref().unwrap_or_default();
        part_bead = Some(gc.show(part_id)?);
        convoy_read = convoy.as_deref().map(|convoy| read_members(&gc, convoy));
        let members = match &convoy_read {
            Some(Ok(Convoy::Found { members, .. })) => {
                members.iter().map(|member| member.id.clone()).collect()
            }
            _ => Vec::new(),
        };
        let helper_id = meta(&root, "weforge.publish.helper_root").unwrap_or_default();
        let own = Own {
            root: &args.build_root,
            helper: helper_id,
            members: &members,
        };
        busy = read_busy(env, &city, store.as_deref(), &own)?;
        let held = default_head
            .as_deref()
            .is_some_and(|head| merged::holds(env, &repo, head, &merge.commit));
        proof = Some(Proof {
            merged: merge,
            default_head,
            held,
            tested,
        });
    }
    let guard = |path: &Path| busy.why(path);

    let plan = Plan {
        discard: args.discard,
        dry: false,
        handled: None,
        guard: proof.as_ref().map(|_| &guard as &Guard),
        city: city.clone(),
        store,
        repo,
        worktree: worktree.map(PathBuf::from),
        artifact_root: artifact_root.map(PathBuf::from),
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

/// What `bd show` read of the bead a build recorded as its convoy.
#[derive(Clone)]
enum Convoy {
    Found {
        open: bool,
        members: Vec<Member>,
    },
    /// An older build recorded a non-convoy bead, such as a task.
    NotAConvoy(Option<String>),
}

/// Whether the convoy is open, and its members, or why they could not be read.
/// `bd show` of a convoy gives each bead it tracks whole, records and all, so
/// one read of the store serves the convoy and every member.
fn read_members(gc: &Gc, convoy: &str) -> Result<Convoy, String> {
    let bead = gc.show(convoy).map_err(|error| error.to_string())?;
    if bead["id"].as_str() != Some(convoy) {
        return Err(format!("bd show {convoy} returned another bead"));
    }
    if bead["issue_type"].as_str() != Some("convoy") {
        return Ok(Convoy::NotAConvoy(
            text(&bead, "issue_type").map(String::from),
        ));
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
    Ok(Convoy::Found { open, members })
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
/// in and the build's own beads, so that the pointer's own close can remove
/// the build it runs from.
fn read_busy(env: &Env, city: &Path, rig: Option<&str>, own: &Own) -> Result<Busy, Stop> {
    let mut busy = Busy::default();
    let named = |name: &str, value: &str| {
        env.get(OsStr::new(name))
            .is_some_and(|have| !have.is_empty() && have == OsStr::new(value))
    };
    let city_store = Gc {
        env,
        city,
        rig: None,
    };
    let sessions = city_store.json(&["session", "list", "--json"])?;
    busy.add_sessions(&sessions, |session| {
        let alias = text(session, "alias").unwrap_or_default();
        let id = text(session, "id").unwrap_or_default();
        (!alias.is_empty() && named("GC_ALIAS", alias))
            || (!id.is_empty() && named("GC_SESSION_ID", id))
    });
    for scope in rig.into_iter().map(Some).chain(std::iter::once(None)) {
        let store = Gc {
            env,
            city,
            rig: scope,
        };
        let beads = store.bd_json(&["list", "--json", "-n", "0", "--status", Busy::OPEN_TASKS])?;
        busy.add_tasks(&beads, |bead| own.owns(bead));
    }
    Ok(busy)
}

/// `bd update <part> --set-metadata ...` in the rig's store, as every other call
/// of the close does.
fn update_part(gc: &Gc, part: &str, writes: &[(&str, String)]) -> Result<(), Stop> {
    let writes: Vec<String> = writes
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    let mut args = crate::workflow::bd(gc.rig);
    args.extend(["update", part]);
    for write in &writes {
        args.extend(["--set-metadata", write]);
    }
    gc.call(&args)?;
    Ok(())
}

/// What a sweep needs to close a build whose merge it has confirmed.
pub struct Confirmed<'a> {
    pub env: &'a Env,
    pub city: &'a Path,
    pub rig: &'a str,
    pub repo: &'a Path,
    /// The helper root as `bd show` printed it.
    pub helper: &'a Value,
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
    let forge_branch = text_or_number(&build.helper["metadata"]["weforge.forge.propose.id"])
        .filter(|_| names_branches)
        .map_or(ForgeBranch::None, ForgeBranch::Ask);
    let plan = Plan {
        discard: false,
        dry: build.dry,
        handled: Some(build.handled),
        guard: Some(build.guard),
        city: build.city.to_path_buf(),
        store: Some(build.rig.to_string()),
        repo: build.repo.to_path_buf(),
        worktree: helper("weforge.publish.worktree").map(PathBuf::from),
        artifact_root: helper("weforge.publish.artifact_root").map(PathBuf::from),
        convoy: helper("weforge.publish.convoy"),
        part: helper("weforge.publish.part"),
        checkout: match build.default_branch {
            Some(branch) => Ok((branch.to_string(), build.merged.to_string())),
            None => default_branch(build.env, build.repo)
                .map(|(branch, _)| (branch, build.merged.to_string()))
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

impl Plan<'_> {
    fn gc(&self) -> Gc<'_> {
        Gc {
            env: self.env,
            city: &self.city,
            rig: self.store.as_deref(),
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
        let recorded = match self.settle() {
            Ok(recorded) => recorded,
            Err(error) => {
                fail("merge", error);
                return true;
            }
        };

        // 2. The delivery worktree, and the branch a merge left on the forge.
        match &self.worktree {
            Some(path) => {
                if !self.kept(path)
                    && let Err(error) = self.remove_listed_worktree(path)
                {
                    fail("worktree", error);
                }
            }
            None => say("gone: worktree (none recorded)"),
        }
        let forge_branch = match &self.forge_branch {
            ForgeBranch::None => Ok(()),
            ForgeBranch::Read(state) => self.remove_forge_branch(state),
            ForgeBranch::Ask(proposal) => forge(self.env, &self.repo, &["state", proposal])
                .and_then(|state| self.remove_forge_branch(&state)),
        };
        if let Err(error) = forge_branch {
            fail("forge-branch", error);
        }

        // 3. The convoy's members: their worktrees. A convoy
        // whose bead is gone or is no convoy (an older shape) is passed over.
        let mut convoy_open = None;
        let mut first_member = None;
        if let Some(convoy) = &self.convoy {
            match self.members(convoy) {
                Ok(Convoy::Found { open, members }) => {
                    convoy_open = Some(open);
                    first_member = members.first().map(|member| member.id.clone());
                    for member in &members {
                        if let Err(error) = self.remove_member(member) {
                            fail(&format!("member {}", member.id), error);
                        }
                    }
                }
                Ok(Convoy::NotAConvoy(kind)) => {
                    let note = match kind.as_deref() {
                        Some(kind) => format!("not a convoy, {kind}"),
                        None => "not a convoy".to_string(),
                    };
                    say(&format!("gone: convoy {convoy} ({note})"));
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
                let mut args = vec!["convoy"];
                args.extend(
                    self.store
                        .as_deref()
                        .into_iter()
                        .flat_map(|rig| ["--rig", rig]),
                );
                args.extend(["close", convoy]);
                let closed = self.gc().call(&args);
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
                if let Err(error) = self.finish_part(&part, recorded) {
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
        Ok(parent_of(&self.gc().show(member)?))
    }

    fn remove_listed_worktree(&self, path: &Path) -> Result<(), Stop> {
        remove_linked_worktree(self.env, &self.repo, path, self.dry, self.handled)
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
        let listed = forge_branches(self.env, &self.repo)?
            .into_iter()
            .find(|(name, _)| name == branch);
        let Some((_, tip)) = listed else {
            say(&format!("gone: forge-branch {branch}"));
            return Ok(());
        };
        if tip != merge.head {
            say(&format!(
                "left: forge-branch {branch}: its head {} is not merged",
                short(&tip)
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
    fn members(&self, convoy: &str) -> Result<Convoy, Stop> {
        if let Some(read) = &self.convoy_read {
            return read.clone().map_err(Stop::Failed);
        }
        read_members(&self.gc(), convoy).map_err(Stop::Failed)
    }

    /// A member's worktree, from the `work_dir` its record gives. Its parked
    /// refs stay: nothing here asks whether what they hold landed.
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
            let run = |flags: &str| {
                let rest = ["clean".as_ref(), flags.as_ref(), "--".as_ref(), target];
                git::<&OsStr>(self.env, &self.repo, &rest, &[])
            };
            let would = run("-nfdx")?;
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
                run("-fdx")?;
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
    /// on the part. Whether this run recorded it, or `None` where the close did
    /// not prove the merge itself.
    fn settle(&self) -> Result<Option<bool>, Stop> {
        let (Some(proof), Some(part), Some(bead)) = (&self.proof, &self.part, &self.part_bead)
        else {
            return Ok(None);
        };
        let env = self.env;
        let merged = &proof.merged;
        let default_head = proof.default_head.as_deref().unwrap_or_default();
        let proven = merged::proven(env, &self.repo, merged, default_head, &proof.tested);

        // The ref for history the merge replaced, written before anything is
        // removed.
        let mut writes: Vec<(&str, String)> = Vec::new();
        if !proven {
            let name = format!("refs/weforge/replaced/{part}");
            if commit_at(env, &self.repo, &name)?.is_none() {
                git(env, &self.repo, &["update-ref", &name, &proof.tested], &[])?;
            }
            say(&format!("kept: ref {name}"));
            if meta(bead, "weforge.close.replaced") != Some(name.as_str()) {
                writes.push(("weforge.close.replaced", name));
            }
        }

        let recorded = meta(bead, MERGED_COMMIT) != Some(merged.commit.as_str());
        if recorded {
            writes.push((MERGED_COMMIT, merged.commit.clone()));
        }
        if !writes.is_empty() {
            update_part(&self.gc(), part, &writes)?;
        }
        Ok(Some(recorded))
    }

    /// Close the part when none of its tasks is open and the build is merged,
    /// else record the merge on it (or, under `--discard`, leave it).
    fn finish_part(&self, part: &str, recorded: Option<bool>) -> Result<(), Stop> {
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
            None => match gc.show(part) {
                Ok(bead) => bead,
                Err(error) => match self.holds_bead(part) {
                    Ok(false) => {
                        say(&format!("gone: part {part}"));
                        return Ok(());
                    }
                    Ok(true) | Err(_) => return Err(error),
                },
            },
        };
        if bead["status"].as_str() == Some("closed") {
            say(&format!("gone: part {part}"));
            return Ok(());
        }
        let open = gc.has_open_child(part)?;
        if !open {
            if self.dry {
                say(&format!("would-close: part {part}"));
                return Ok(());
            }
            let reason = format!("Merged as {commit}");
            let mut args = crate::workflow::bd(self.store.as_deref());
            args.extend(["close", part, "--reason", &reason]);
            gc.call(&args)?;
            say(&format!("closed: part {part}"));
            return Ok(());
        }
        if let Some(recorded) = recorded {
            // The merge is on the part already, written before the removals.
            let line = if recorded { "recorded" } else { "gone" };
            say(&format!("{line}: part {part} weforge.close.merged_commit"));
            return Ok(());
        }
        if meta(&bead, MERGED_COMMIT) == Some(commit.as_str()) {
            say(&format!("gone: part {part} weforge.close.merged_commit"));
            return Ok(());
        }
        if self.dry {
            say(&format!(
                "would-record: part {part} weforge.close.merged_commit"
            ));
            return Ok(());
        }
        update_part(&gc, part, &[(MERGED_COMMIT, commit.clone())])?;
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
