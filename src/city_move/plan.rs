//! Observe a city and build a read-only move plan.

use std::fmt;
use std::path::{Path, PathBuf};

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
    pub observation_errors: Vec<String>,
    pub state: Option<PathBuf>,
    pub harness_moves: Vec<(PathBuf, PathBuf)>,
    pub rewrites: Vec<(PathBuf, String)>,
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
    if !valid_name {
        plan.refusals.push("name must start with an alphanumeric and contain only ASCII alphanumerics, dot, underscore or hyphen".into());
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
    let destination = facts.city.with_file_name(name);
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
            quote(&destination.join(".gc/worktrees"))
        )));
        plan.steps.push(run(format!(
            "rmdir -- {} {} # remove tmpfiles skeleton",
            quote(&destination.join(".gc")),
            quote(&destination)
        )));
    }
    plan.steps.push(Step::Move {
        from: facts.city.clone(),
        to: facts.city.with_file_name(name),
    });
    if let Some(worktrees) = &facts.worktrees {
        plan.steps.push(Step::Move {
            from: worktrees.clone(),
            to: worktrees.with_file_name(name),
        });
    }
    if let Some(worktrees) = &facts.worktrees {
        plan.steps.push(Step::Rewrite {
            file: destination.join(".gc/worktrees"),
            what: format!(
                "link {} -> {}",
                worktrees.display(),
                worktrees.with_file_name(name).display()
            ),
        });
    }
    if let Some(state) = &facts.state {
        plan.steps.push(Step::Move {
            from: state.clone(),
            to: state.with_file_name(name),
        });
    }
    plan.steps.push(Step::Rewrite {
        file: destination.join(".gc/site.toml"),
        what: format!(
            "workspace_name {} -> {name}",
            facts.city.file_name().unwrap_or_default().to_string_lossy()
        ),
    });
    plan.steps.push(Step::Rewrite {
        file: destination.join(".gc/scope-ownership.json"),
        what: format!(
            "affected scope_path and path: keys {} -> {}",
            facts.city.display(),
            destination.display()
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
    for (file, what) in &facts.rewrites {
        plan.steps.push(Step::Rewrite {
            file: rebase(file, facts, name),
            what: what.clone(),
        });
    }
    plan.steps.push(Step::Rewrite { file: destination.join(".beads"), what: format!("routed live session/work work_dir, gc.work_dir, worker_dir and launch selectors: {} -> {}; preserve IDs and historical text", facts.city.display(), destination.display()) });
    if let Some(commit) = commit {
        plan.steps.push(run(format!(
            "git -C {} merge --ff-only {}",
            quote(&destination),
            quote(Path::new(commit))
        )));
    }
    plan.steps.push(run(format!(
        "gc --city {} config show --validate",
        quote(&destination)
    )));
    plan.steps.push(run(format!(
        "gc register {} --name {}",
        quote(&destination),
        quote(Path::new(name))
    )));
    plan.steps.push(run(format!(
        "gc start {} # wait for ready",
        quote(&destination)
    )));
    for (scope, prefix) in &facts.backups {
        let scope = rebase(scope, facts, name);
        plan.steps.push(run(format!(
            "bd -C {} backup init {}",
            quote(&scope),
            quote(&destination.join(".dolt-backup").join(prefix))
        )));
        plan.steps
            .push(run(format!("bd -C {} backup status", quote(&scope))));
    }
    plan.steps.push(run(format!(
        "gc --city {} status --json # read back readiness and managed hooks after start",
        quote(&destination)
    )));
    plan.steps.push(run(
        "gc cities --json # read back the new name and path exactly once".into(),
    ));
    plan.steps.push(run(format!(
        "gc --city {} rig list --json # verify rig default_city associations",
        quote(&destination)
    )));
    plan.steps.push(run(format!(
        "gc --city {} bd list -n 1",
        quote(&destination)
    )));
    for (scope, _) in &facts.backups {
        if scope != &facts.city {
            plan.steps.push(run(format!(
                "gc --city {} --rig {} bd list -n 1",
                quote(&destination),
                quote(&rebase(scope, facts, name))
            )));
        }
    }
    plan
}

fn source_roots(facts: &CityFacts) -> impl Iterator<Item = &PathBuf> {
    [&facts.city]
        .into_iter()
        .chain(facts.worktrees.iter())
        .chain(facts.resolved_city.iter())
}

pub(crate) fn rebase(path: &Path, facts: &CityFacts, name: &str) -> PathBuf {
    for root in source_roots(facts) {
        if let Ok(rest) = path.strip_prefix(root) {
            return if rest.as_os_str().is_empty() {
                root.with_file_name(name)
            } else {
                root.with_file_name(name).join(rest)
            };
        }
    }
    if let Some(state) = &facts.state {
        if let Ok(rest) = path.strip_prefix(state) {
            return if rest.as_os_str().is_empty() {
                state.with_file_name(name)
            } else {
                state.with_file_name(name).join(rest)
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

/// Locations resolved once by the caller; tests use an entirely invented home.
#[derive(Debug)]
pub struct Inspection {
    pub home: PathBuf,
    pub state_home: PathBuf,
    pub gc_home: PathBuf,
    pub proc: PathBuf,
}

impl Inspection {
    pub fn from_environment() -> Result<Self, String> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or("HOME is not set")?;
        Ok(Self {
            state_home: std::env::var_os("XDG_STATE_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local/state")),
            gc_home: std::env::var_os("GC_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".gc")),
            home,
            proc: PathBuf::from("/proc"),
        })
    }
}

/// Observe a checkout without refreshing its index, contacting a remote, or
/// executing any proposed step. Observation failures become explicit refusals.
pub fn collect_facts(
    city: &Path,
    name: &str,
    commit: Option<&str>,
    locations: &Inspection,
) -> CityFacts {
    let mut facts = CityFacts {
        observed_name: Some(name.into()),
        ..Default::default()
    };
    let resolved = match city.canonicalize() {
        Ok(path) => path,
        Err(_) => {
            facts
                .observation_errors
                .push("cannot resolve the city directory".into());
            return facts;
        }
    };
    facts.city = if std::fs::symlink_metadata(city).is_ok_and(|m| m.file_type().is_symlink()) {
        resolved.clone()
    } else {
        std::path::absolute(city).unwrap_or_else(|_| resolved.clone())
    };
    if facts.city != resolved {
        facts.resolved_city = Some(resolved);
    }
    let city = facts.city.clone();
    if !city.join("city.toml").is_file() || !city.join(".gc").is_dir() {
        facts
            .observation_errors
            .push("city needs city.toml and a .gc directory".into());
        return facts;
    }
    facts.current_branch =
        git(&city, &["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default();
    facts.default_branch = git(
        &city,
        &[
            "symbolic-ref",
            "--quiet",
            "--short",
            "refs/remotes/origin/HEAD",
        ],
    )
    .and_then(|b| b.strip_prefix("origin/").map(str::to_owned))
    .unwrap_or_else(|| {
        std::process::Command::new("rad")
            .args(["inspect", "--identity"])
            .current_dir(&city)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
            .and_then(|v| {
                v.pointer("/payload/xyz.radicle.project/defaultBranch")
                    .and_then(|b| b.as_str())
                    .map(str::to_owned)
            })
            .unwrap_or_default()
    });
    match git(&city, &["status", "--porcelain=v1", "--untracked-files=no"]) {
        Some(status) => facts.tracked_dirty = !status.is_empty(),
        None => facts
            .observation_errors
            .push("cannot inspect tracked checkout changes".into()),
    }
    if let Some(commit) = commit {
        // Resolve first so an option-looking argument cannot become a Git flag.
        let resolved = git(
            &city,
            &[
                "rev-parse",
                "--verify",
                "--end-of-options",
                &format!("{commit}^{{commit}}"),
            ],
        );
        let ancestor = resolved.is_some_and(|sha| {
            std::process::Command::new("git")
                .args(["merge-base", "--is-ancestor", "HEAD", &sha])
                .current_dir(&city)
                .env("GIT_OPTIONAL_LOCKS", "0")
                .output()
                .is_ok_and(|o| o.status.success())
        });
        facts.commit_ancestry = Some((commit.into(), ancestor));
    }
    let link = city.join(".gc/worktrees");
    match std::fs::symlink_metadata(&link) {
        Ok(m) if m.file_type().is_symlink() => match link.canonicalize() {
            Ok(target) if target.is_dir() => facts.worktrees = Some(target),
            _ => facts
                .observation_errors
                .push("worktrees link does not resolve to a directory".into()),
        },
        Ok(_) => facts
            .observation_errors
            .push(".gc/worktrees must be a symlink when present".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => facts
            .observation_errors
            .push("cannot inspect worktrees link".into()),
    }
    if valid_name(name) && city.file_name().and_then(|s| s.to_str()) != Some(name) {
        facts.city_target = target_state(
            &city.with_file_name(name),
            true,
            &mut facts.observation_errors,
        );
        if let Some(root) = facts.worktrees.clone() {
            facts.worktrees_target = target_state(
                &root.with_file_name(name),
                false,
                &mut facts.observation_errors,
            );
        }
        let state = locations
            .state_home
            .join("weforge-method")
            .join(city.file_name().unwrap());
        if present(&state) {
            facts.state = Some(state.clone());
        }
        if present(&state.with_file_name(name)) {
            facts.occupied_keys.push(state.with_file_name(name));
        }
    }
    for root in [&city].into_iter().chain(facts.worktrees.clone().as_ref()) {
        if let (Some(parent), Some(old)) =
            (root.parent(), root.file_name().and_then(|s| s.to_str()))
        {
            match std::fs::read_dir(parent) {
                Ok(entries) => {
                    for entry in entries {
                        match entry {
                            Ok(e) => {
                                let n = e.file_name();
                                let n = n.to_string_lossy();
                                if n.starts_with(&format!("{old}-"))
                                    || n.starts_with(&format!("{old}."))
                                {
                                    facts.ambiguous_siblings.push(e.path());
                                }
                            }
                            Err(_) => facts
                                .observation_errors
                                .push("cannot enumerate a moved root's siblings".into()),
                        }
                    }
                }
                Err(_) => facts
                    .observation_errors
                    .push("cannot enumerate a moved root's siblings".into()),
            }
        }
    }
    if let Some(worktrees) = &facts.worktrees {
        if let Ok(entries) = std::fs::read_dir(worktrees) {
            for entry in entries.flatten() {
                if entry.path().join(".git").is_file() {
                    if let Some(common) = git(
                        &entry.path(),
                        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
                    ) {
                        let common = PathBuf::from(common);
                        if let Some(repo) = common.parent() {
                            facts
                                .worktree_repositories
                                .push((repo.to_owned(), entry.path()));
                        }
                    } else {
                        facts
                            .observation_errors
                            .push("cannot resolve a linked worktree's owning repository".into());
                    }
                }
            }
        } else {
            facts
                .observation_errors
                .push("cannot enumerate linked worktrees".into());
        }
    }
    facts.worktree_repositories.sort();
    facts.worktree_repositories.dedup();
    observe_surfaces(&mut facts, locations, name);
    observe_processes(&mut facts, &locations.proc);
    facts.processes.sort_by_key(|p| p.pid);
    facts.ambiguous_siblings.sort();
    facts
}

fn git(city: &Path, args: &[&str]) -> Option<String> {
    std::process::Command::new("git")
        .args(args)
        .current_dir(city)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().into())
}

fn present(path: &Path) -> bool {
    !matches!(std::fs::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

fn target_state(path: &Path, skeleton: bool, errors: &mut Vec<String>) -> TargetState {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => TargetState::Absent,
        Err(_) => {
            errors.push(format!("cannot inspect destination {}", path.display()));
            TargetState::Occupied
        }
        Ok(m) if !m.is_dir() => TargetState::Occupied,
        Ok(_) => {
            let entries = |p: &Path| -> std::io::Result<Vec<std::ffi::OsString>> {
                std::fs::read_dir(p)?
                    .map(|e| e.map(|e| e.file_name()))
                    .collect()
            };
            match entries(path) {
                Ok(e) if e.is_empty() => TargetState::Empty,
                Ok(e)
                    if skeleton
                        && e == [std::ffi::OsString::from(".gc")]
                        && std::fs::symlink_metadata(path.join(".gc"))
                            .is_ok_and(|m| m.is_dir())
                        && entries(&path.join(".gc"))
                            .is_ok_and(|v| v == [std::ffi::OsString::from("worktrees")])
                        && std::fs::symlink_metadata(path.join(".gc/worktrees"))
                            .is_ok_and(|m| m.file_type().is_symlink()) =>
                {
                    TargetState::Skeleton
                }
                Ok(_) => TargetState::Occupied,
                Err(_) => {
                    errors.push(format!("cannot enumerate destination {}", path.display()));
                    TargetState::Occupied
                }
            }
        }
    }
}

fn observe_processes(facts: &mut CityFacts, proc: &Path) {
    use std::os::unix::fs::MetadataExt;
    let entries = match std::fs::read_dir(proc) {
        Ok(e) => e,
        Err(_) => {
            facts
                .observation_errors
                .push("cannot enumerate processes".into());
            return;
        }
    };
    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if pid == std::process::id() {
            continue;
        }
        if entry
            .metadata()
            .is_ok_and(|m| m.uid() != unsafe { libc::geteuid() })
        {
            continue;
        }
        let cwd = match std::fs::read_link(entry.path().join("cwd")) {
            Ok(cwd) => cwd,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => {
                facts
                    .observation_errors
                    .push(format!("cannot inspect process {pid} working directory"));
                continue;
            }
        };
        if !source_roots(facts).any(|root| cwd.starts_with(root)) {
            continue;
        }
        let env = std::fs::read(entry.path().join("environ")).unwrap_or_default();
        let fields: Vec<_> = env.split(|b| *b == 0).collect();
        let city_bound = ["GC_CITY_PATH=", "GC_CITY="].iter().any(|key| {
            let mut field = key.as_bytes().to_vec();
            field.extend_from_slice(facts.city.as_os_str().as_encoded_bytes());
            fields.iter().any(|v| *v == field)
                || facts.resolved_city.as_ref().is_some_and(|resolved| {
                    let mut field = key.as_bytes().to_vec();
                    field.extend_from_slice(resolved.as_os_str().as_encoded_bytes());
                    fields.iter().any(|v| *v == field)
                })
        });
        let session = fields
            .iter()
            .any(|v| v.starts_with(b"GC_SESSION_ID=") || v.starts_with(b"GC_SESSION="));
        let cmd = std::fs::read(entry.path().join("cmdline")).unwrap_or_default();
        let args: Vec<_> = cmd.split(|b| *b == 0).filter(|s| !s.is_empty()).collect();
        let executable = args
            .first()
            .and_then(|b| std::str::from_utf8(b).ok())
            .and_then(|s| Path::new(s).file_name())
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let controller = executable == "gc"
            && std::fs::read_dir(entry.path().join("fd")).is_ok_and(|fds| {
                fds.flatten().any(|fd| {
                    std::fs::read_link(fd.path()).is_ok_and(|path| {
                        path == facts.city.join(".gc/controller.lock")
                            || facts
                                .resolved_city
                                .as_ref()
                                .is_some_and(|root| path == root.join(".gc/controller.lock"))
                    })
                })
            });
        let store = (executable == "dolt" && args.iter().any(|a| *a == b"sql-server"))
            || (executable == "bd" && args.iter().any(|a| *a == b"db-proxy-child"));
        facts.processes.push(ProcessFact {
            pid,
            owned: controller || (city_bound && (session || store)),
        });
    }
}

/// The command's read-only boundary, with observed locations supplied by the
/// caller so fixtures never inspect a person's processes or harness state.
pub fn check(
    city: &Path,
    name: &str,
    commit: Option<&str>,
    locations: &Inspection,
    stdout: &mut impl std::io::Write,
    stderr: &mut impl std::io::Write,
) -> u8 {
    let facts = collect_facts(city, name, commit, locations);
    let plan = build_plan(&facts, name, commit);
    for step in &plan.steps {
        if writeln!(stdout, "{step}").is_err() {
            return 2;
        }
    }
    for reason in &plan.refusals {
        if writeln!(stderr, "{reason}").is_err() {
            return 2;
        }
    }
    if plan.refusals.is_empty() { 0 } else { 2 }
}

fn optional_file(path: &Path, facts: &mut CityFacts) -> Option<Vec<u8>> {
    match std::fs::read(path) {
        Ok(data) => Some(data),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !present(path) => None,
        Err(_) => {
            facts
                .observation_errors
                .push(format!("cannot read metadata {}", path.display()));
            None
        }
    }
}

fn json_file(path: &Path, facts: &mut CityFacts) -> Option<serde_json::Value> {
    let data = optional_file(path, facts)?;
    match serde_json::from_slice(&data) {
        Ok(v) => Some(v),
        Err(_) => {
            facts
                .observation_errors
                .push(format!("cannot parse metadata {}", path.display()));
            None
        }
    }
}

fn toml_file(path: &Path, facts: &mut CityFacts) -> Option<toml::Value> {
    let data = optional_file(path, facts)?;
    match std::str::from_utf8(&data).ok().and_then(|s| s.parse().ok()) {
        Some(v) => Some(v),
        None => {
            facts
                .observation_errors
                .push(format!("cannot parse metadata {}", path.display()));
            None
        }
    }
}

fn rewrite_paths(facts: &mut CityFacts, file: &Path, name: &str, what: &str) {
    // Only fixed field names and root addresses enter output, never setting
    // values, conversation text, trust contents or notebook contents.
    let mut changes = format!(
        "{what}: {} -> {}",
        facts.city.display(),
        facts.city.with_file_name(name).display()
    );
    if let Some(root) = &facts.worktrees {
        changes.push_str(&format!(
            "; {} -> {}",
            root.display(),
            root.with_file_name(name).display()
        ));
    }
    facts.rewrites.push((file.to_owned(), changes));
}

fn changed_key(key: &str, facts: &CityFacts, name: &str) -> Option<String> {
    let (prefix, path) = if let Some(path) = key.strip_prefix("file://") {
        ("file://", path)
    } else if let Some(path) = key.strip_prefix("path:") {
        ("path:", path)
    } else {
        ("", key)
    };
    let path = Path::new(path);
    if !path.is_absolute() {
        return None;
    }
    let next = rebase(path, facts, name);
    (next != path).then(|| format!("{prefix}{}", next.display()))
}

fn json_paths(
    value: &serde_json::Value,
    facts: &mut CityFacts,
    name: &str,
    file: &Path,
    values: bool,
) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            let mut changed = false;
            for (key, value) in map {
                if let Some(next) = changed_key(key, facts, name) {
                    changed = true;
                    if map.contains_key(&next) {
                        facts.occupied_keys.push(file.to_owned());
                    }
                }
                let selected = values
                    || matches!(
                        key.as_str(),
                        "root_path"
                            | "config_path"
                            | "log_path"
                            | "dolt_data_dir"
                            | "dolt_server_socket"
                            | "trustedWorkspaces"
                            | "workspace"
                            | "scope_path"
                    );
                // Credential fields are never address selectors.
                if !matches!(key.as_str(), "token" | "password" | "secret" | "api_key") {
                    changed |= json_paths(value, facts, name, file, selected);
                }
            }
            changed
        }
        serde_json::Value::Array(items) => {
            let strings: Vec<_> = items.iter().filter_map(|v| v.as_str()).collect();
            if values {
                for key in &strings {
                    if changed_key(key, facts, name)
                        .is_some_and(|next| strings.contains(&next.as_str()))
                    {
                        facts.occupied_keys.push(file.to_owned());
                    }
                }
            }
            items.iter().fold(false, |changed, item| {
                json_paths(item, facts, name, file, values) || changed
            })
        }
        serde_json::Value::String(s) => values && changed_key(s, facts, name).is_some(),
        _ => false,
    }
}

fn toml_paths(value: &toml::Value, facts: &mut CityFacts, name: &str, file: &Path) -> bool {
    match value {
        toml::Value::Table(map) => {
            let mut changed = false;
            for (key, value) in map {
                if let Some(next) = changed_key(key, facts, name) {
                    changed = true;
                    if map.contains_key(&next) {
                        facts.occupied_keys.push(file.to_owned());
                    }
                }
                if !matches!(key.as_str(), "token" | "password" | "secret" | "api_key") {
                    changed |= toml_paths(value, facts, name, file);
                }
            }
            changed
        }
        toml::Value::Array(items) => items.iter().fold(false, |changed, v| {
            toml_paths(v, facts, name, file) || changed
        }),
        toml::Value::String(s) => changed_key(s, facts, name).is_some(),
        _ => false,
    }
}

fn observe_surfaces(facts: &mut CityFacts, locations: &Inspection, name: &str) {
    if !valid_name(name) {
        return;
    }
    let roots: Vec<_> = source_roots(facts).cloned().collect();
    let claude = locations.home.join(".claude/projects");
    if present(&claude) {
        match std::fs::read_dir(&claude) {
            Ok(entries) => {
                for entry in entries {
                    let Ok(entry) = entry else {
                        facts
                            .observation_errors
                            .push("cannot enumerate Claude project keys".into());
                        continue;
                    };
                    let key = entry.file_name().to_string_lossy().to_string();
                    for root in &roots {
                        let destination_key = root
                            .with_file_name(name)
                            .to_string_lossy()
                            .replace(['/', '.'], "-");
                        if root.file_name().and_then(|part| part.to_str()) != Some(name)
                            && (key == destination_key
                                || key.starts_with(&format!("{destination_key}-")))
                        {
                            facts.occupied_keys.push(entry.path());
                        }
                        let old = root.to_string_lossy().replace(['/', '.'], "-");
                        if key == old || key.starts_with(&format!("{old}-")) {
                            let next = root
                                .with_file_name(name)
                                .to_string_lossy()
                                .replace(['/', '.'], "-");
                            let to = claude.join(format!("{next}{}", &key[old.len()..]));
                            if to != entry.path() {
                                if present(&to) {
                                    facts.occupied_keys.push(to.clone());
                                }
                                facts.harness_moves.push((entry.path(), to));
                            }
                        }
                    }
                }
            }
            Err(_) => facts
                .observation_errors
                .push("cannot enumerate Claude project keys".into()),
        }
    }
    for (relative, what) in [
        (".claude.json", "projects path keys"),
        (
            ".gemini/antigravity-cli/settings.json",
            "trustedWorkspaces selectors",
        ),
        (
            ".gemini/antigravity-cli/cache/last_conversations.json",
            "workspace lookup keys",
        ),
    ] {
        let file = locations.home.join(relative);
        if let Some(v) = json_file(&file, facts) {
            if json_paths(&v, facts, name, &file, false) {
                rewrite_paths(facts, &file, name, what);
            }
        }
    }
    let codex = locations.home.join(".codex/config.toml");
    if let Some(v) = toml_file(&codex, facts) {
        if toml_paths(&v, facts, name, &codex) {
            rewrite_paths(facts, &codex, name, "projects and hooks.state path keys");
        }
    }
    let supervisor = locations.gc_home.join("supervisor.toml");
    if let Some(v) = toml_file(&supervisor, facts) {
        if let Some(export) = v.get("events").and_then(|e| e.get("export")) {
            let enabled = export
                .get("endpoint")
                .and_then(|e| e.as_str())
                .is_some_and(|s| !s.trim().is_empty());
            let old = facts
                .city
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if enabled {
                if export
                    .get("cities")
                    .and_then(|v| v.as_array())
                    .is_some_and(|items| items.iter().any(|v| v.as_str() == Some(&old)))
                {
                    facts
                        .rewrites
                        .push((supervisor, format!("events.export.cities {old} -> {name}")));
                }
                let cursor = locations.gc_home.join("events-export-cursor.json");
                if let Some(v) = json_file(&cursor, facts) {
                    if !v.is_object()
                        || v.as_object()
                            .unwrap()
                            .values()
                            .any(|v| v.as_u64().is_none())
                    {
                        facts
                            .observation_errors
                            .push("export cursor must map city names to sequence numbers".into());
                    } else if v.get(&old).is_some() && old != name {
                        if v.get(name).is_some() {
                            facts.occupied_keys.push(cursor.clone());
                        }
                        facts.rewrites.push((
                            cursor,
                            format!("city cursor key {old} -> {name}; preserve sequence"),
                        ));
                    }
                }
            }
        }
    }
    let city = facts.city.clone();
    let mut scopes = vec![city.clone()];
    if let Some(v) = toml_file(&city.join("city.toml"), facts) {
        if let Some(rigs) = v.get("rigs").and_then(|r| r.as_array()) {
            for rig in rigs {
                if let Some(path) = rig.get("path").and_then(|p| p.as_str()) {
                    scopes.push(city.join(path));
                }
            }
        }
    }
    // The durable journal also names scopes supplied by includes/packs, which
    // do not have a rig row in the root city.toml. Reading it avoids invoking
    // GC's composing loader, whose builtin-pack refresh can write files.
    if let Some(journal) = json_file(&city.join(".gc/scope-ownership.json"), facts) {
        if let Some(entries) = journal.get("scopes").and_then(|v| v.as_object()) {
            for entry in entries.values() {
                if let Some(path) = entry.get("scope_path").and_then(|v| v.as_str()) {
                    scopes.push(city.join(path));
                }
            }
        }
    }
    scopes.sort();
    scopes.dedup();
    for scope in scopes {
        for leaf in ["proxied_server_client_info.json", "metadata.json"] {
            let file = scope.join(".beads").join(leaf);
            if let Some(v) = json_file(&file, facts) {
                if json_paths(&v, facts, name, &file, false) {
                    rewrite_paths(facts, &file, name, "provider address fields");
                }
                if let Some(config) = v.get("config_path").and_then(|p| p.as_str()) {
                    let path = scope.join(config);
                    observe_address_file(
                        &path,
                        facts,
                        name,
                        "retained provider configuration addresses",
                    );
                }
            }
        }
        for relative in [
            ".gc/settings.json",
            ".codex/hooks.json",
            ".agents/hooks.json",
        ] {
            observe_address_file(
                &scope.join(relative),
                facts,
                name,
                "retained custom hook launch addresses; managed hooks regenerate at start",
            );
        }
        let config = scope.join(".beads/config.yaml");
        if let Some(bytes) = optional_file(&config, facts) {
            if let Ok(text) = std::str::from_utf8(&bytes) {
                if let Some(prefix) = text.lines().find_map(|line| {
                    line.trim()
                        .strip_prefix("issue-prefix:")
                        .map(|s| s.trim().trim_matches(['\'', '"']))
                }) {
                    if !prefix.is_empty()
                        && prefix
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                    {
                        facts.backups.push((scope.clone(), prefix.into()));
                    }
                }
            }
            observe_address_file(&config, facts, name, "provider configuration addresses");
        }
    }
    let agents = city.join(".gc/agents");
    if present(&agents) {
        match std::fs::read_dir(&agents) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    let pointer = entry.path().join(".liaison-notebook");
                    if let Some(bytes) = optional_file(&pointer, facts) {
                        let first = bytes.split(|b| *b == b'\n').next().unwrap_or_default();
                        if let Ok(path) = std::str::from_utf8(first) {
                            let path = Path::new(path.trim());
                            let new = rebase(path, facts, name);
                            if new != path {
                                facts.rewrites.push((
                                    pointer,
                                    format!("pointer {} -> {}", path.display(), new.display()),
                                ));
                                // The notebook is deliberately not opened at all during check.
                                facts.rewrites.push((
                                    new.join("index.md"),
                                    format!(
                                        "city header only: {} -> {}",
                                        city.display(),
                                        city.with_file_name(name).display()
                                    ),
                                ));
                            }
                        }
                    }
                }
            }
            Err(_) => facts
                .observation_errors
                .push("cannot enumerate notebook pointer locations".into()),
        }
    }
    observe_directory_indices(facts, locations, name);
    facts.harness_moves.sort();
    facts.harness_moves.dedup();
    facts.occupied_keys.sort();
    facts.occupied_keys.dedup();
}

fn observe_address_file(file: &Path, facts: &mut CityFacts, name: &str, what: &str) {
    if let Some(data) = optional_file(file, facts) {
        let data = String::from_utf8_lossy(&data);
        if [&facts.city]
            .into_iter()
            .chain(facts.worktrees.iter())
            .any(|root| data.contains(root.to_string_lossy().as_ref()))
        {
            rewrite_paths(facts, file, name, what);
        }
    }
}

fn observe_directory_indices(facts: &mut CityFacts, locations: &Inspection, name: &str) {
    use std::io::BufRead;
    let mut selectors = Vec::<(PathBuf, String)>::new();
    let sessions = locations.home.join(".codex/sessions");
    let mut dirs = if present(&sessions) {
        vec![sessions]
    } else {
        Vec::new()
    };
    while let Some(dir) = dirs.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => {
                facts
                    .observation_errors
                    .push("cannot enumerate Codex rollout metadata".into());
                continue;
            }
        };
        for entry in entries {
            let Ok(entry) = entry else {
                facts
                    .observation_errors
                    .push("cannot enumerate Codex rollout metadata".into());
                continue;
            };
            let Ok(kind) = entry.file_type() else {
                facts
                    .observation_errors
                    .push("cannot inspect Codex rollout metadata".into());
                continue;
            };
            if kind.is_dir() {
                dirs.push(entry.path());
            } else if kind.is_file()
                && entry.file_name().to_string_lossy().starts_with("rollout-")
                && entry.path().extension().is_some_and(|s| s == "jsonl")
            {
                let file = entry.path();
                // Only the session metadata header is read; the conversation
                // body is neither parsed nor sent to a subprocess or output.
                match std::fs::File::open(&file) {
                    Ok(input) => {
                        let mut line = Vec::new();
                        let read = std::io::BufReader::new(std::io::Read::take(input, 1024 * 1024))
                            .read_until(b'\n', &mut line);
                        let metadata = read
                            .ok()
                            .and_then(|_| serde_json::from_slice::<serde_json::Value>(&line).ok());
                        match metadata {
                            Some(v)
                                if v.get("type").and_then(|v| v.as_str())
                                    == Some("session_meta") =>
                            {
                                if let Some(cwd) =
                                    v.pointer("/payload/cwd").and_then(|v| v.as_str())
                                {
                                    selectors.push((file, cwd.into()));
                                } else {
                                    facts
                                        .observation_errors
                                        .push("Codex session header has no cwd selector".into());
                                }
                            }
                            _ => facts
                                .observation_errors
                                .push("cannot inspect a Codex session metadata header".into()),
                        }
                    }
                    Err(_) => facts
                        .observation_errors
                        .push("cannot open Codex session metadata".into()),
                }
            }
        }
    }
    let history = locations.home.join(".gemini/antigravity-cli/history.jsonl");
    if present(&history) {
        match std::fs::File::open(&history) {
            Ok(input) => {
                for line in std::io::BufReader::new(input).lines() {
                    match line
                        .ok()
                        .and_then(|line| serde_json::from_str::<serde_json::Value>(&line).ok())
                    {
                        Some(v) => {
                            if let Some(workspace) = v.get("workspace").and_then(|v| v.as_str()) {
                                selectors.push((history.clone(), workspace.into()));
                            }
                        }
                        None => facts
                            .observation_errors
                            .push("cannot inspect Antigravity history workspace metadata".into()),
                    }
                }
            }
            Err(_) => facts
                .observation_errors
                .push("cannot open Antigravity history workspace metadata".into()),
        }
    }
    let current: std::collections::HashSet<_> =
        selectors.iter().map(|(_, key)| key.as_str()).collect();
    let mut affected = Vec::new();
    for (file, key) in &selectors {
        if let Some(next) = changed_key(key, facts, name) {
            if current.contains(next.as_str()) {
                facts.occupied_keys.push(file.clone());
            }
            affected.push(file.clone());
        }
    }
    affected.sort();
    affected.dedup();
    for file in affected {
        rewrite_paths(
            facts,
            &file,
            name,
            "directory metadata selector only; preserve conversation IDs and bodies",
        );
    }
    for (relative, kind) in [
        (".codex/state_5.sqlite", "codex"),
        (
            ".gemini/antigravity-cli/conversation_summaries.db",
            "antigravity",
        ),
    ] {
        let file = locations.home.join(relative);
        if !present(&file) {
            continue;
        }
        let mappings: Vec<_> = source_roots(facts)
            .map(|root| (root, root.with_file_name(name)))
            .collect();
        let python = std::env::var_os("WEFORGE_PYTHON").unwrap_or_else(|| "python3".into());
        let output = std::process::Command::new(python)
            .args(["-I", "-c", SQLITE_SELECTORS])
            .arg(&file)
            .arg(kind)
            .arg(serde_json::to_string(&mappings).expect("path mappings are JSON serializable"))
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .output();
        match output
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| serde_json::from_slice::<(bool, bool)>(&o.stdout).ok())
        {
            Some((affected, collision)) => {
                if affected {
                    rewrite_paths(
                        facts,
                        &file,
                        name,
                        "directory index selectors only; preserve IDs and opaque payloads",
                    );
                }
                if collision {
                    facts.occupied_keys.push(file);
                }
            }
            None => facts.observation_errors.push(format!(
                "cannot inspect SQLite directory selectors read-only: {}",
                file.display()
            )),
        }
    }
}

// Python is already a pack runtime, resolved through WEFORGE_PYTHON like
// derive. Queries select address columns only. No database rows, errors or
// conversation payloads cross the subprocess boundary: just two booleans.
const SQLITE_SELECTORS: &str = r#"
import json, os, pathlib, shutil, sqlite3, sys, tempfile
from urllib.parse import unquote
path, kind, mappings = sys.argv[1:]
mappings = json.loads(mappings)
try:
    # SQLite's ordinary read-only mode can update the original shared-memory
    # sidecar; immutable mode misses committed WAL frames. Query a private
    # temporary snapshot of main/WAL/journal instead, leaving every original
    # file untouched. Reject a snapshot if any source changed during copying.
    def stamp():
        result = []
        for suffix in ('', '-wal', '-journal'):
            try:
                st = os.stat(path + suffix)
                result.append((st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns))
            except FileNotFoundError:
                result.append(None)
        return result
    snapshot = tempfile.TemporaryDirectory(prefix='weforge-city-move-index-')
    target = pathlib.Path(snapshot.name) / 'index.db'
    for attempt in range(3):
        before = stamp()
        for suffix, state in zip(('', '-wal', '-journal'), before):
            dest = str(target) + suffix
            if state is not None:
                with open(path + suffix, 'rb') as source, open(dest, 'wb', opener=lambda p, flags: os.open(p, flags, 0o600)) as output:
                    shutil.copyfileobj(source, output)
            elif os.path.exists(dest):
                os.unlink(dest)
        if before == stamp():
            break
    else:
        raise ValueError('directory index changed during observation')
    db = sqlite3.connect(str(target))
    keys = set()
    if kind == 'codex':
        keys.update(row[0] for row in db.execute('SELECT DISTINCT cwd FROM threads') if row[0])
    else:
        found = False
        for (table,) in db.execute("SELECT name FROM sqlite_master WHERE type='table'"):
            quoted = '"' + table.replace('"','""') + '"'
            if 'workspace_uris' not in {row[1] for row in db.execute('PRAGMA table_info(' + quoted + ')')}:
                continue
            found = True
            for (value,) in db.execute('SELECT workspace_uris FROM ' + quoted):
                if not value:
                    continue
                if value.startswith('['):
                    keys.update(json.loads(value))
                else:
                    keys.add(value)
        if not found:
            raise ValueError('missing workspace associations')
    db.close()
    snapshot.cleanup()
    keys = {unquote(k[7:] if k.startswith('file://') else k) for k in keys}
    affected, collision = False, False
    for key in keys:
        for old, new in mappings:
            if key == old or key.startswith(old + '/'):
                affected = True
                collision |= new + key[len(old):] in keys
    print(json.dumps([affected, collision]))
except Exception:
    sys.exit(2)
"#;
