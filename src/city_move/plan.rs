//! Pure move planning and step rendering from observed city facts.

use super::journal::HarnessKind;
use std::fmt;
use std::path::{Path, PathBuf};

/// Ownership of an inventoried rewrite; harness preparation skips only the
/// explicitly separate city-record and notebook operations.
#[derive(Debug, Clone, Copy)]
pub enum RewriteKind {
    Harness(HarnessKind),
    CityRecord,
    Hook,
    Notebook,
}

/// Observed city paths and checkout identity. Constructing these facts performs
/// no inspection; callers must supply the actual branch names.
#[derive(Debug, Default)]
pub struct CityFacts {
    pub city: PathBuf,
    /// A physical alias when the supplied parent contains a symlink.
    pub resolved_city: Option<PathBuf>,
    /// The resolved target of the city's worktrees link, if present.
    pub worktrees: Option<PathBuf>,
    pub current_branch: String,
    pub default_branch: String,
    /// The exact commit whose ancestry was checked, and whether HEAD precedes it.
    pub commit_ancestry: Option<(String, bool)>,
    pub city_target: TargetState,
    pub worktrees_target: TargetState,
    pub tracked_dirty: bool,
    pub occupied_keys: Vec<PathBuf>,
    pub ambiguous_siblings: Vec<PathBuf>,
    pub processes: Vec<ProcessFact>,
    /// A collector binds destination-dependent observations to this name.
    pub observed_name: Option<String>,
    /// The city could not be resolved or lacks its required structure, so no
    /// checkout, destination or process facts could be collected.
    pub city_unavailable: bool,
    pub observation_errors: Vec<String>,
    pub state: Option<PathBuf>,
    pub harness_moves: Vec<(PathBuf, PathBuf)>,
    pub rewrites: Vec<(PathBuf, RewriteKind, String)>,
    pub worktree_repositories: Vec<(PathBuf, PathBuf)>,
    /// Scope paths and database prefixes, without database contents.
    pub backups: Vec<(PathBuf, String)>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum TargetState {
    #[default]
    Absent,
    Empty,
    Skeleton,
    Occupied,
}

#[derive(Debug)]
pub struct ProcessFact {
    pub pid: u32,
    pub owned: bool,
}

/// A proposed move, metadata rewrite or command. Rendering never executes it.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Move { from: PathBuf, to: PathBuf },
    Rewrite { file: PathBuf, what: String },
    Run { command: String },
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Move { from, to } => {
                write!(f, "move: {} -> {}", from.display(), to.display())
            }
            Self::Rewrite { file, what } => write!(f, "rewrite: {} {what}", file.display()),
            Self::Run { command } => write!(f, "run: {command}"),
        }
    }
}

/// Proposed steps and the reasons that prevent executing them.
#[derive(Debug, Default)]
pub struct Plan {
    pub steps: Vec<Step>,
    pub refusals: Vec<String>,
}

/// Plan all move operations in execution order without touching either root.
pub fn build_plan(facts: &CityFacts, name: &str, commit: Option<&str>) -> Plan {
    let mut plan = Plan::default();
    let valid_name = valid_name(name);
    plan.refusals
        .extend(facts.observation_errors.iter().cloned());
    if !valid_name {
        plan.refusals.push("name must start with an alphanumeric and contain only ASCII alphanumerics, dot, underscore or hyphen".into());
    }
    if facts.city_unavailable {
        return plan;
    }
    if facts
        .observed_name
        .as_deref()
        .is_some_and(|observed| observed != name)
    {
        plan.refusals
            .push("observed destination does not match the requested name".into());
    }
    if matches!(
        facts.city_target,
        TargetState::Empty | TargetState::Occupied
    ) {
        plan.refusals
            .push("city target exists and is not the exact tmpfiles skeleton".into());
    }
    if matches!(
        facts.worktrees_target,
        TargetState::Occupied | TargetState::Skeleton
    ) {
        plan.refusals
            .push("worktrees target exists and is not empty".into());
    }
    if facts.tracked_dirty {
        plan.refusals
            .push("checkout holds changes to tracked files".into());
    }
    for key in &facts.occupied_keys {
        plan.refusals.push(format!(
            "replacement state or harness key occupied: {}",
            key.display()
        ));
    }
    for sibling in &facts.ambiguous_siblings {
        plan.refusals
            .push(format!("ambiguous old-name sibling: {}", sibling.display()));
    }
    for process in &facts.processes {
        if !process.owned {
            plan.refusals.push(format!(
                "unrelated process {} works beneath a moved root",
                process.pid
            ));
        }
    }
    if facts.city.file_name().and_then(|s| s.to_str()) == Some(name) {
        plan.refusals
            .push("name equals the present city name".into());
    }
    if facts.current_branch.is_empty()
        || facts.default_branch.is_empty()
        || facts.current_branch != facts.default_branch
    {
        plan.refusals
            .push("checkout is not on its default branch".into());
    }
    if let Some(commit) = commit {
        if facts
            .commit_ancestry
            .as_ref()
            .is_none_or(|(checked, ancestor)| checked != commit || !ancestor)
        {
            plan.refusals
                .push("requested commit is not a verified descendant of HEAD".into());
        }
    }
    if !valid_name || facts.city.file_name().and_then(|s| s.to_str()) == Some(name) {
        return plan;
    }
    let city_destination = destination(&facts.city, name);
    let run = |command| Step::Run { command };
    plan.steps
        .push(run(format!("gc stop {}", quote(&facts.city))));
    plan.steps.push(run(format!(
        "gc --city {} status --json # verify city-owned providers and processes stopped",
        quote(&facts.city)
    )));
    plan.steps.push(run(format!(
        "gc unregister {} # only if still registered after stop",
        quote(&facts.city)
    )));
    if facts.city_target == TargetState::Skeleton {
        plan.steps.push(run(format!(
            "rm -- {} # remove tmpfiles skeleton link",
            quote(&city_destination.join(".gc/worktrees"))
        )));
        plan.steps.push(run(format!(
            "rmdir -- {} {} # remove tmpfiles skeleton",
            quote(&city_destination.join(".gc")),
            quote(&city_destination)
        )));
    }
    plan.steps.push(Step::Move {
        from: facts.city.clone(),
        to: destination(&facts.city, name),
    });
    if let Some(worktrees) = &facts.worktrees {
        plan.steps.push(Step::Move {
            from: worktrees.clone(),
            to: destination(worktrees, name),
        });
    }
    if let Some(worktrees) = &facts.worktrees {
        plan.steps.push(Step::Rewrite {
            file: city_destination.join(".gc/worktrees"),
            what: format!(
                "link {} -> {}",
                worktrees.display(),
                destination(worktrees, name).display()
            ),
        });
    }
    if let Some(state) = &facts.state {
        plan.steps.push(Step::Move {
            from: state.clone(),
            to: destination(state, name),
        });
    }
    plan.steps.push(Step::Rewrite {
        file: city_destination.join(".gc/site.toml"),
        what: format!(
            "workspace_name {} -> {name}",
            facts.city.file_name().unwrap_or_default().to_string_lossy()
        ),
    });
    plan.steps.push(Step::Rewrite {
        file: city_destination.join(".gc/scope-ownership.json"),
        what: format!(
            "affected scope_path and path: keys {} -> {}",
            facts.city.display(),
            city_destination.display()
        ),
    });
    for (repository, worktree) in &facts.worktree_repositories {
        plan.steps.push(run(format!(
            "git -C {} worktree repair {}",
            quote(&rebase(repository, facts, name)),
            quote(&rebase(worktree, facts, name))
        )));
    }
    for (from, to) in &facts.harness_moves {
        plan.steps.push(Step::Move {
            from: from.clone(),
            to: to.clone(),
        });
    }
    for (file, kind, what) in &facts.rewrites {
        if matches!(kind, RewriteKind::Hook) {
            continue;
        }
        plan.steps.push(Step::Rewrite {
            file: rebase(file, facts, name),
            what: what.clone(),
        });
    }
    if let Some(commit) = commit {
        plan.steps.push(run(format!(
            "git -C {} merge --ff-only {}",
            quote(&city_destination),
            quote(Path::new(commit))
        )));
    }
    plan.steps.push(Step::Rewrite { file: city_destination.join(".beads"), what: format!("routed live session/work work_dir, gc.work_dir, worker_dir and launch selectors: {} -> {}; preserve IDs and historical text", facts.city.display(), city_destination.display()) });
    plan.steps.push(run(format!(
        "gc --city {} config show --validate",
        quote(&city_destination)
    )));
    plan.steps.push(run(format!(
        "gc register {} --name {}",
        quote(&city_destination),
        quote(Path::new(name))
    )));
    plan.steps.push(run(format!(
        "gc start {} # wait for ready",
        quote(&city_destination)
    )));
    for (scope, prefix) in &facts.backups {
        let scope = rebase(scope, facts, name);
        plan.steps.push(run(format!(
            "bd -C {} backup init {}",
            quote(&scope),
            quote(&city_destination.join(".dolt-backup").join(prefix))
        )));
        plan.steps
            .push(run(format!("bd -C {} backup status", quote(&scope))));
    }
    for (file, kind, what) in &facts.rewrites {
        if matches!(kind, RewriteKind::Hook) {
            plan.steps.push(Step::Rewrite {
                file: rebase(file, facts, name),
                what: what.clone(),
            });
        }
    }
    plan.steps.push(run(format!(
        "gc --city {} status --json # read back readiness and managed hooks after start",
        quote(&city_destination)
    )));
    plan.steps.push(run(
        "gc cities --json # read back the new name and path exactly once".into(),
    ));
    plan.steps.push(run(format!(
        "gc --city {} rig list --json # verify rig default_city associations",
        quote(&city_destination)
    )));
    plan.steps.push(run(format!(
        "gc --city {} bd list -n 1",
        quote(&city_destination)
    )));
    for (scope, _) in &facts.backups {
        if scope != &facts.city {
            plan.steps.push(run(format!(
                "gc --city {} --rig {} bd list -n 1",
                quote(&city_destination),
                quote(&rebase(scope, facts, name))
            )));
        }
    }
    plan
}

pub(crate) fn source_roots(facts: &CityFacts) -> impl Iterator<Item = &PathBuf> {
    [&facts.city]
        .into_iter()
        .chain(facts.worktrees.iter())
        .chain(facts.resolved_city.iter())
}

pub(crate) fn rebase(path: &Path, facts: &CityFacts, name: &str) -> PathBuf {
    for root in source_roots(facts) {
        if let Ok(rest) = path.strip_prefix(root) {
            return if rest.as_os_str().is_empty() {
                destination(root, name)
            } else {
                destination(root, name).join(rest)
            };
        }
    }
    if let Some(state) = &facts.state {
        if let Ok(rest) = path.strip_prefix(state) {
            return if rest.as_os_str().is_empty() {
                destination(state, name)
            } else {
                destination(state, name).join(rest)
            };
        }
    }
    path.to_owned()
}

pub(crate) fn quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\"'\"'"))
}

/// Gas City's registry accepts ASCII names, with an alphanumeric first byte.
pub fn valid_name(name: &str) -> bool {
    name.as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// Replace a moved root's final component while preserving its parent.
pub(crate) fn destination(root: &Path, name: &str) -> PathBuf {
    root.with_file_name(name)
}
