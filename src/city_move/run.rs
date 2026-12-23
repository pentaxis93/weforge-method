//! Durable city lifecycle around the reversible filesystem move.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::apply;
use super::journal::{Journal, Operation, SavedFile, StepState, atomic_write};
use super::observe::{Inspection, collect_facts};
use super::plan::{CityFacts, build_plan, rebase};

#[derive(Debug, Serialize, Deserialize)]
pub struct RunState {
    commit: String,
    requested_commit: String,
    requested_city: PathBuf,
    ready_until: Option<u64>,
    pub status: String,
    stages: Vec<Stage>,
    backups: Vec<Backup>,
    scopes: Vec<Scope>,
    addresses: Vec<AddressChange>,
    hooks: Vec<Hook>,
    mappings: Vec<(PathBuf, PathBuf)>,
    #[serde(default)]
    discovery: Vec<(usize, super::harness::Discovery)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Stage {
    kind: Kind,
    state: StepState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    Stop,
    Unregister,
    Apply,
    Merge,
    Metadata,
    Validate,
    Register,
    Start,
    Backups,
    Hooks,
    Readback,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Unregister => "unregister",
            Self::Apply => "apply",
            Self::Metadata => "metadata",
            Self::Hooks => "hooks",
            Self::Merge => "merge",
            Self::Validate => "validate",
            Self::Register => "register",
            Self::Start => "start",
            Self::Backups => "backups",
            Self::Readback => "readback",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Scope {
    name: String,
    old: PathBuf,
    new: PathBuf,
    prefix: String,
    hq: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Backup {
    scope: PathBuf,
    before: Option<String>,
    after: String,
    state: StepState,
    saved: Vec<SavedFile>,
}

fn error(s: impl Into<String>) -> io::Error {
    io::Error::other(s.into())
}
fn path(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}
fn journal_path(locations: &Inspection) -> PathBuf {
    locations.state_home.join("weforge-method/city-move.json")
}

/// The lock is a stable sibling of the atomically replaced journal. The OS
/// releases it on process death, so PID reuse cannot authorize a second runner.
fn lock(path: &Path) -> io::Result<File> {
    fs::create_dir_all(
        path.parent()
            .ok_or_else(|| error("journal needs a parent"))?,
    )?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path.with_extension("lock"))?;
    file.try_lock().map_err(|e| match e {
        std::fs::TryLockError::WouldBlock => {
            io::Error::new(io::ErrorKind::WouldBlock, "a city move runner is alive")
        }
        std::fs::TryLockError::Error(e) => e,
    })?;
    Ok(file)
}

fn command(tool: &str, args: &[String], cwd: &Path) -> io::Result<String> {
    command_timeout(tool, args, cwd, Duration::from_secs(120))
}

/// Regular temporary files keep inherited output handles from extending a
/// command's timeout after its child has been killed. They contain no live
/// city state, are mode 0600, and are unlinked immediately after opening so
/// abrupt runner death leaves no files behind.
fn command_timeout(
    tool: &str,
    args: &[String],
    cwd: &Path,
    budget: Duration,
) -> io::Result<String> {
    use std::process::Stdio;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    use std::io::{Read, Seek, SeekFrom};
    let make = || -> io::Result<File> {
        loop {
            let path = std::env::temp_dir().join(format!(
                "weforge-city-move-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let file = match OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)
            {
                Ok(file) => file,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            };
            fs::remove_file(&path)?;
            return Ok(file);
        }
    };
    let mut output = make()?;
    let diagnostic = make()?;
    let deadline = Instant::now() + budget;
    let mut command = Command::new(tool);
    // `bd` run here, and not by `gc`, keeps its metrics off as `gc` hands it.
    if tool == "bd" && std::env::var_os("DO_NOT_TRACK").is_none() {
        command.env("DO_NOT_TRACK", "1");
    }
    for (key, _) in std::env::vars_os() {
        let text = key.to_string_lossy();
        if ["GC_", "BEADS_", "GIT_"]
            .iter()
            .any(|prefix| text.starts_with(prefix))
            && text != "GC_HOME"
            && text != "GIT_CONFIG_NOSYSTEM"
            && text != "GIT_CONFIG_GLOBAL"
        {
            command.env_remove(key);
        }
    }
    use std::os::unix::process::CommandExt;
    let parent = std::process::id() as libc::pid_t;
    // These are async-signal-safe syscalls between fork and exec. Checking
    // getppid after prctl closes the race where the runner died before the
    // death signal was installed. Native supervisor transactions remain
    // journaled as Started and are settled by their inverse front doors.
    unsafe {
        command.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                return Err(io::Error::last_os_error());
            }
            if libc::getppid() != parent {
                libc::_exit(125);
            }
            Ok(())
        });
    }
    let mut child = command
        .args(args)
        .current_dir(cwd)
        .stdout(Stdio::from(output.try_clone()?))
        .stderr(Stdio::from(diagnostic))
        .spawn()?;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error(format!("{tool} command timeout")));
        }
        std::thread::sleep(
            Duration::from_millis(5).min(deadline.saturating_duration_since(Instant::now())),
        );
    };
    if !status.success() {
        return Err(error(format!("{tool} exited with {status}")));
    }
    output.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    output.read_to_end(&mut bytes)?;
    String::from_utf8(bytes).map_err(|_| error(format!("{tool} returned invalid UTF-8")))
}

fn poll_until(
    deadline: Instant,
    mut condition: impl FnMut() -> io::Result<bool>,
) -> io::Result<()> {
    loop {
        let reason = match condition() {
            Ok(true) => return Ok(()),
            Ok(false) => None,
            Err(e) => Some(e),
        };
        if Instant::now() >= deadline {
            return Err(error(format!(
                "timeout waiting for city: {}",
                reason
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "condition not met".into())
            )));
        }
        std::thread::sleep(
            Duration::from_millis(100).min(deadline.saturating_duration_since(Instant::now())),
        );
    }
}

fn readiness_deadline(j: &Journal) -> Instant {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let remaining = j
        .run
        .as_ref()
        .and_then(|r| r.ready_until)
        .unwrap_or(now)
        .saturating_sub(now)
        .min(600);
    Instant::now() + Duration::from_secs(remaining)
}

fn gc(args: Vec<String>, locations: &Inspection) -> io::Result<String> {
    command("gc", &args, &locations.home)
}
fn json(text: &str) -> io::Result<Value> {
    serde_json::from_str(text).map_err(|_| error("command returned invalid JSON"))
}
fn scoped(city: &Path, rig: Option<&str>, words: &[&str]) -> Vec<String> {
    let mut args = vec!["--city".into(), path(city)];
    if let Some(rig) = rig {
        args.extend(["--rig".into(), rig.into()]);
    }
    args.extend(words.iter().map(|s| s.to_string()));
    args
}
fn cities(locations: &Inspection) -> io::Result<Vec<Value>> {
    json(&gc(vec!["cities".into(), "--json".into()], locations)?)?["cities"]
        .as_array()
        .cloned()
        .ok_or_else(|| error("registry response has no cities"))
}
fn registered(city: &Path, locations: &Inspection) -> io::Result<bool> {
    Ok(cities(locations)?
        .iter()
        .any(|entry| entry["path"].as_str() == city.to_str()))
}

fn scopes(
    city: &Path,
    name: &str,
    facts: &CityFacts,
    locations: &Inspection,
) -> io::Result<Vec<Scope>> {
    let value = json(&gc(
        scoped(city, None, &["rig", "list", "--json"]),
        locations,
    )?)?;
    let rigs = value["rigs"]
        .as_array()
        .ok_or_else(|| error("rig list response has no rigs"))?;
    let mut result = Vec::new();
    for rig in rigs {
        let old = PathBuf::from(
            rig["path"]
                .as_str()
                .ok_or_else(|| error("rig has no path"))?,
        );
        let prefix = rig["prefix"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| error("rig has no store prefix"))?;
        if Path::new(prefix).components().count() != 1 || prefix == "." || prefix == ".." {
            return Err(error("invalid store prefix"));
        }
        result.push(Scope {
            name: rig["name"]
                .as_str()
                .ok_or_else(|| error("rig has no name"))?
                .into(),
            new: rebase(&old, facts, name),
            old,
            prefix: prefix.into(),
            hq: rig["hq"].as_bool() == Some(true),
        });
    }
    if !result.iter().any(|s| s.hq && s.old == city) {
        return Err(error("rig list has no city scope"));
    }
    Ok(result)
}

/// Check every remaining cwd, filesystem root and open descriptor, including
/// owned stores that can survive a nominally successful gc stop.
fn quiescent(roots: &[PathBuf], proc: &Path) -> io::Result<bool> {
    for entry in fs::read_dir(proc)? {
        let entry = entry?;
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if pid == std::process::id() {
            continue;
        }
        let under = |p: &Path| roots.iter().any(|root| p.starts_with(root));
        for selector in ["cwd", "root"] {
            if fs::read_link(entry.path().join(selector)).is_ok_and(|target| under(&target)) {
                return Ok(false);
            }
        }
        if let Ok(files) = fs::read_dir(entry.path().join("fd")) {
            for fd in files.flatten() {
                if fs::read_link(fd.path()).is_ok_and(|target| under(&target)) {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}
fn wait_quiet(j: &Journal, _moved: bool, locations: &Inspection) -> io::Result<()> {
    poll_until(Instant::now() + Duration::from_secs(120), || {
        quiescent(&j.moved_roots, &locations.proc)
    })
    .map_err(|e| error(format!("processes still hold city or worktree paths: {e}")))
}
fn wait_ready_until(
    city: &Path,
    name: &str,
    locations: &Inspection,
    deadline: Instant,
) -> io::Result<()> {
    poll_until(deadline, || {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let status = json(&command_timeout(
            "gc",
            &scoped(city, None, &["status", "--json"]),
            &locations.home,
            remaining,
        )?)?;
        Ok(status["controller"]["running"] == true
            && status["controller"]["mode"] == "supervisor"
            && status["health"]["usable"] == true
            && status["partial"] != true
            && status["city_path"].as_str() == city.to_str()
            && status["city_name"] == name)
    })
}
fn start(city: &Path, name: &str, locations: &Inspection, deadline: Instant) -> io::Result<()> {
    command_timeout(
        "gc",
        &["start".into(), path(city)],
        &locations.home,
        deadline.saturating_duration_since(Instant::now()),
    )?;
    wait_ready_until(city, name, locations, deadline)
}

fn prepare(
    facts: &CityFacts,
    name: &str,
    commit: &str,
    locations: &Inspection,
) -> io::Result<Journal> {
    let head = command("git", &["rev-parse".into(), "HEAD".into()], &facts.city)?
        .trim()
        .to_owned();
    let commit = command(
        "git",
        &[
            "rev-parse".into(),
            "--verify".into(),
            "--end-of-options".into(),
            format!("{commit}^{{commit}}"),
        ],
        &facts.city,
    )?
    .trim()
    .to_owned();
    let mut j = apply::prepare(facts, name, &head)?;
    let entries = cities(locations)?;
    if entries
        .iter()
        .filter(|e| e["path"].as_str() == facts.city.to_str())
        .count()
        != 1
    {
        return Err(error("city must be registered exactly once"));
    }
    if entries
        .iter()
        .any(|e| e["path"].as_str() == j.new_path.to_str() || e["name"] == name)
    {
        return Err(error("destination registration is occupied"));
    }
    let scopes = scopes(&facts.city, name, facts, locations)?;
    let mut backups = Vec::new();
    for scope in &scopes {
        use std::os::unix::fs::PermissionsExt;
        let mut saved = Vec::new();
        for file in [".beads/dolt-backup.json", ".beads/dolt-backup-state.json"] {
            match fs::symlink_metadata(scope.old.join(file)) {
                Ok(meta) if meta.is_file() => saved.push(SavedFile {
                    path: scope.new.join(file),
                    bytes: fs::read(scope.old.join(file))?,
                    mode: meta.permissions().mode() & 0o7777,
                }),
                Ok(_) => return Err(error("backup configuration must be a regular file")),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        let before =
            if let Some(config) = saved.iter().find(|f| f.path.ends_with("dolt-backup.json")) {
                let value: Value = serde_json::from_slice(&config.bytes)?;
                Some(
                    value["backup_url"]
                        .as_str()
                        .ok_or_else(|| error("store has no backup address"))?
                        .to_owned(),
                )
            } else {
                None
            };
        backups.push(Backup {
            scope: scope.new.clone(),
            before,
            after: path(&j.new_path.join(".dolt-backup").join(&scope.prefix)),
            state: StepState::Pending,
            saved,
        });
    }
    let mappings: Vec<_> = super::plan::source_roots(facts)
        .map(|p| (p.clone(), rebase(p, facts, name)))
        .collect();
    let addresses = prepare_addresses(&facts.city, &scopes, &mappings, locations)?;
    let hooks = prepare_hooks(facts, &scopes, &mappings, &addresses)?;
    let discovery = j
        .steps
        .iter()
        .enumerate()
        .filter_map(|(index, step)| {
            if let Some(Operation::HarnessState {
                path,
                kind,
                mappings,
            }) = &step.operation
            {
                Some(
                    super::harness::discovery(path, *kind, mappings)
                        .map(|signature| (index, signature)),
                )
            } else {
                None
            }
        })
        .collect::<io::Result<Vec<_>>>()?;
    j.run = Some(RunState {
        requested_commit: commit.clone(),
        requested_city: facts.city.clone(),
        ready_until: None,
        commit,
        status: "running".into(),
        stages: [
            Kind::Stop,
            Kind::Unregister,
            Kind::Apply,
            Kind::Merge,
            Kind::Metadata,
            Kind::Validate,
            Kind::Register,
            Kind::Start,
            Kind::Backups,
            Kind::Hooks,
            Kind::Readback,
        ]
        .into_iter()
        .map(|kind| Stage {
            kind,
            state: StepState::Pending,
        })
        .collect(),
        backups,
        scopes,
        addresses,
        hooks,
        mappings,
        discovery,
    });
    Ok(j)
}

fn backup(
    j: &mut Journal,
    journal: &Path,
    inverse: bool,
    locations: &Inspection,
) -> io::Result<()> {
    let len = j.run.as_ref().unwrap().backups.len();
    let indices: Vec<_> = if inverse {
        (0..len).rev().collect()
    } else {
        (0..len).collect()
    };
    for index in indices {
        let b = &j.run.as_ref().unwrap().backups[index];
        if inverse && matches!(b.state, StepState::Pending | StepState::Undone) {
            continue;
        }
        let scope = b.scope.clone();
        let address = if inverse {
            b.before.clone()
        } else {
            Some(b.after.clone())
        };
        let saved = b.saved.clone();
        j.run.as_mut().unwrap().backups[index].state = if inverse {
            StepState::UndoStarted
        } else {
            StepState::Started
        };
        j.save(journal)?;
        let mut args = vec!["-C".into(), path(&scope), "backup".into()];
        if let Some(address) = &address {
            args.extend(["init".into(), address.clone()]);
        } else {
            args.push("remove".into());
        }
        command("bd", &args, &locations.home)?;
        let status = json(&command(
            "bd",
            &[
                "-C".into(),
                path(&scope),
                "backup".into(),
                "status".into(),
                "--json".into(),
            ],
            &locations.home,
        )?)?;
        let equal = |a: &str, b: &str| {
            a.strip_prefix("file://").unwrap_or(a) == b.strip_prefix("file://").unwrap_or(b)
        };
        if let Some(address) = &address {
            if !status["dolt"]["backup_url"]
                .as_str()
                .is_some_and(|s| equal(s, address))
            {
                return Err(error("backup address readback differs"));
            }
        } else if status["dolt"]["configured"] != false {
            return Err(error("backup removal readback differs"));
        }
        if inverse {
            for file in saved {
                atomic_write(&file.path, &file.bytes, file.mode)?;
            }
        }
        j.run.as_mut().unwrap().backups[index].state = if inverse {
            StepState::Undone
        } else {
            StepState::Complete
        };
        j.save(journal)?;
    }
    Ok(())
}

fn forward_stage(
    kind: Kind,
    j: &mut Journal,
    journal: &Path,
    locations: &Inspection,
    stdout: &mut impl Write,
) -> io::Result<()> {
    match kind {
        Kind::Stop => {
            gc(vec!["stop".into(), path(&j.old_path)], locations)?;
            wait_quiet(j, false, locations)?;
        }
        Kind::Unregister => {
            if registered(&j.old_path, locations)? {
                gc(vec!["unregister".into(), path(&j.old_path)], locations)?;
            }
        }
        Kind::Apply => {
            for index in 0..j.steps.len() {
                apply::forward_step(j, journal, index)?;
                writeln!(stdout, "{}: done", j.steps[index].name)?;
            }
        }
        Kind::Merge => {
            command(
                "git",
                &[
                    "merge".into(),
                    "--ff-only".into(),
                    j.run.as_ref().unwrap().commit.clone(),
                ],
                &j.new_path,
            )?;
        }
        Kind::Validate => {
            gc(
                scoped(&j.new_path, None, &["config", "show", "--validate"]),
                locations,
            )?;
        }
        Kind::Register => {
            j.run.as_mut().unwrap().ready_until = Some(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| error("clock precedes epoch"))?
                    .as_secs()
                    + 600,
            );
            j.save(journal)?;
            command_timeout(
                "gc",
                &[
                    "register".into(),
                    path(&j.new_path),
                    "--name".into(),
                    j.new_name.clone(),
                ],
                &locations.home,
                readiness_deadline(j).saturating_duration_since(Instant::now()),
            )?;
        }
        Kind::Start => start(&j.new_path, &j.new_name, locations, readiness_deadline(j))?,
        Kind::Metadata => addresses(j, journal, false, locations)?,
        Kind::Backups => backup(j, journal, false, locations)?,
        Kind::Hooks => hooks(j, journal, false)?,
        Kind::Readback => {
            let entries = cities(locations)?;
            if entries
                .iter()
                .filter(|e| e["path"].as_str() == j.new_path.to_str() && e["name"] == j.new_name)
                .count()
                != 1
                || entries
                    .iter()
                    .any(|e| e["path"].as_str() == j.old_path.to_str() || e["name"] == j.old_name)
            {
                return Err(error("registry readback differs"));
            }
            let list = json(&gc(
                scoped(&j.new_path, None, &["rig", "list", "--json"]),
                locations,
            )?)?;
            if list["city_name"] != j.new_name {
                return Err(error("HQ identity readback differs"));
            }
            let rigs = list["rigs"]
                .as_array()
                .ok_or_else(|| error("rig readback has no rigs"))?;
            let registry = if j.run.as_ref().unwrap().scopes.iter().any(|s| !s.hq) {
                let text = fs::read_to_string(locations.gc_home.join("cities.toml"))?;
                Some(
                    text.parse::<toml::Value>()
                        .map_err(|_| error("invalid rig registry TOML"))?,
                )
            } else {
                None
            };
            for scope in &j.run.as_ref().unwrap().scopes {
                if !scope.hq {
                    let registrations = registry
                        .as_ref()
                        .and_then(|v| v.get("rigs"))
                        .and_then(toml::Value::as_array)
                        .ok_or_else(|| error("registry has no rig associations"))?;
                    if registrations
                        .iter()
                        .filter(|v| {
                            v.get("path").and_then(toml::Value::as_str) == scope.new.to_str()
                                && v.get("name").and_then(toml::Value::as_str)
                                    == Some(scope.name.as_str())
                                && v.get("default_city").and_then(toml::Value::as_str)
                                    == j.new_path.to_str()
                        })
                        .count()
                        != 1
                    {
                        return Err(error("registry rig default_city readback differs"));
                    }
                }
                if !rigs.iter().any(|v| {
                    v["path"].as_str() == scope.new.to_str()
                        && v["name"].as_str()
                            == Some(if scope.hq { &j.new_name } else { &scope.name })
                }) {
                    return Err(error("rig association readback differs"));
                }
                gc(
                    scoped(
                        &j.new_path,
                        (!scope.hq).then_some(scope.name.as_str()),
                        &["bd", "list", "-n", "1"],
                    ),
                    locations,
                )?;
            }
            readback_files(j, false)?;
            for edit in &j.run.as_ref().unwrap().addresses {
                let read = one_bead(json(&gc(
                    scoped(
                        &j.new_path,
                        edit.rig.as_deref(),
                        &["bd", "show", &edit.id, "--json"],
                    ),
                    locations,
                )?)?)?;
                let value = read["metadata"][&edit.key]
                    .as_str()
                    .ok_or_else(|| error("operational address readback is missing"))?;
                if value != edit.after || has_earlier_root(value.as_bytes(), j) {
                    return Err(error(
                        "operational address readback differs or retains an earlier root",
                    ));
                }
            }
        }
    }
    Ok(())
}

// Read only the fields we own in private stores; conversation bodies and the
// notebook body may legitimately refer to historical addresses.
fn readback_files(j: &Journal, inverse: bool) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let current = |p: &Path| {
        if inverse {
            for step in &j.steps {
                if let Some(Operation::Rename { from, to, .. }) = &step.operation
                    && let Ok(rest) = p.strip_prefix(to)
                {
                    return from.join(rest);
                }
            }
        }
        p.to_owned()
    };
    let file = |p: &Path| -> io::Result<()> {
        let bytes = fs::read(p)
            .map_err(|e| error(format!("rewritten file readback {}: {e}", p.display())))?;
        if !inverse
            && (has_earlier_root(&bytes, j)
                || serde_json::from_slice::<Value>(&bytes)
                    .is_ok_and(|value| json_has_earlier_root(&value, j)))
        {
            return Err(error(format!(
                "rewritten file retains an earlier root: {}",
                p.display()
            )));
        }
        Ok(())
    };
    for (index, step) in j.steps.iter().enumerate() {
        (|| -> io::Result<()> {
            match &step.operation {
                Some(Operation::Rename {
                    from,
                    to,
                    device,
                    inode,
                }) => {
                    let (absent, present) = if inverse { (to, from) } else { (from, to) };
                    let meta = fs::symlink_metadata(present)
                        .map_err(|_| error("directory/keyed harness discovery is missing"))?;
                    let restored_destination = inverse && j.steps.iter().any(|other| {
                        matches!(&other.operation, Some(Operation::Directory { path, before: Some(_), .. }) if path == absent)
                    });
                    if (fs::symlink_metadata(absent).is_ok() && !restored_destination)
                        || meta.dev() != *device
                        || meta.ino() != *inode
                    {
                        return Err(error("directory/keyed harness discovery readback differs"));
                    }
                }
                Some(Operation::File { saved, .. }) => file(&current(&saved.path))?,
                Some(Operation::RepairWorktree { saved, .. }) => {
                    let current_saved: Vec<_> = saved.iter().map(|s| SavedFile { path: current(&s.path), ..s.clone() }).collect();
                    if inverse && apply::worktree_gone(&current_saved)? { return Ok(()); }
                    for saved in saved {
                        file(&current(&saved.path))?;
                    }
                }
                Some(Operation::HarnessState {
                    path,
                    kind,
                    mappings,
                }) => {
                    super::harness::verify(path, *kind, mappings, inverse)?;
                    if let Some((_, expected)) = j
                        .run
                        .as_ref()
                        .unwrap()
                        .discovery
                        .iter()
                        .find(|(step, _)| *step == index)
                        && !super::harness::discovery(path, *kind, mappings)?.retains(expected)
                    {
                        return Err(error("harness discovery selectors differ"));
                    }
                }
                Some(Operation::Notebook { path, .. }) => {
                    super::notebook::verify(
                        &current(path).join("index.md"),
                        if inverse { &j.old_path } else { &j.new_path },
                    )?;
                }
                Some(Operation::Link {
                    path,
                    before,
                    after,
                }) if if inverse { before } else { after }.is_some() => {
                    let at = if inverse && after.is_none() { path.to_owned() } else { current(path) };
                    let target = fs::read_link(at)?;
                    if Some(&target) != if inverse { before.as_ref() } else { after.as_ref() } {
                        return Err(error("link discovery readback differs"));
                    }
                    if !inverse && has_earlier_root(target.as_os_str().as_encoded_bytes(), j) {
                        return Err(error("rewritten link retains an earlier root"));
                    }
                }
                _ => {}
            }
            Ok(())
        })()
        .map_err(|e| error(format!("discovery readback {}: {e}", step.name)))?;
    }
    for hook in &j.run.as_ref().unwrap().hooks {
        if inverse {
            let at = current(&hook.path);
            if hook.unchanged() || hook_directory_gone(&at)? {
                continue;
            }
            match &hook.before {
                Some(saved) if fs::read(&at)? == saved.bytes => {}
                None if fs::symlink_metadata(&at)
                    .is_err_and(|e| e.kind() == io::ErrorKind::NotFound) => {}
                _ => return Err(error("hook inverse readback differs")),
            }
        } else if hook.after.is_some() {
            file(&hook.path)?;
        }
    }
    Ok(())
}

// Only ASCII name characters continue a sibling name. Treat other suffixes as
// boundaries so unfamiliar command syntax cannot silently keep an earlier root.
// Readback also checks roots in unsupported leading command contexts so an
// address the rewriter could not handle still causes the move to return.
fn root_suffix_boundary(suffix: &[u8]) -> bool {
    suffix
        .first()
        .is_none_or(|c| !(c.is_ascii_alphanumeric() || b"-._".contains(c)))
}

fn has_earlier_root(bytes: &[u8], j: &Journal) -> bool {
    let renamed = j.steps.iter().filter_map(|step| match &step.operation {
        Some(Operation::Rename { from, .. }) => Some(from),
        _ => None,
    });
    renamed
        .chain(j.run.as_ref().unwrap().mappings.iter().map(|(old, _)| old))
        .any(|old| {
            let old = old.as_os_str().as_encoded_bytes();
            bytes.windows(old.len()).enumerate().any(|(start, part)| {
                part == old && root_suffix_boundary(&bytes[start + old.len()..])
            })
        })
}

fn json_has_earlier_root(value: &Value, j: &Journal) -> bool {
    match value {
        Value::String(s) => has_earlier_root(s.as_bytes(), j),
        Value::Array(values) => values.iter().any(|value| json_has_earlier_root(value, j)),
        Value::Object(object) => object.iter().any(|(key, value)| {
            has_earlier_root(key.as_bytes(), j) || json_has_earlier_root(value, j)
        }),
        _ => false,
    }
}

fn return_move(
    j: &mut Journal,
    journal: &Path,
    locations: &Inspection,
    stdout: &mut impl Write,
) -> io::Result<()> {
    j.run
        .as_mut()
        .ok_or_else(|| error("journal has no lifecycle progress"))?
        .status = "returning".into();
    j.save(journal)?;
    for index in (0..j.run.as_ref().unwrap().stages.len()).rev() {
        let stage = &j.run.as_ref().unwrap().stages[index];
        if matches!(stage.state, StepState::Pending | StepState::Undone) {
            continue;
        }
        let kind = stage.kind;
        j.run.as_mut().unwrap().stages[index].state = StepState::UndoStarted;
        j.save(journal)?;
        let outcome = (|| {
            match kind {
                Kind::Readback | Kind::Validate => {}
                Kind::Hooks => hooks(j, journal, true)?,
                Kind::Metadata => {
                    addresses(j, journal, true, locations)?;
                    if !j.run.as_ref().unwrap().addresses.is_empty() {
                        gc(vec!["stop".into(), path(&j.new_path)], locations)?;
                        wait_quiet(j, true, locations)?;
                    }
                }
                Kind::Backups => backup(j, journal, true, locations)?,
                Kind::Start => {
                    gc(vec!["stop".into(), path(&j.new_path)], locations)?;
                    wait_quiet(j, true, locations)?;
                }
                Kind::Register => {
                    if registered(&j.new_path, locations)? {
                        gc(vec!["unregister".into(), path(&j.new_path)], locations)?;
                        wait_quiet(j, true, locations)?;
                    }
                }
                Kind::Merge => {
                    wait_quiet(j, true, locations)?;
                    command(
                        "git",
                        &["reset".into(), "--keep".into(), j.head_before.clone()],
                        &j.new_path,
                    )?;
                }
                Kind::Apply => {
                    wait_quiet(j, true, locations)?;
                    apply::backward(j, journal)?;
                }
                Kind::Unregister => {}
                Kind::Stop => {
                    if !registered(&j.old_path, locations)? {
                        gc(
                            vec![
                                "register".into(),
                                path(&j.old_path),
                                "--name".into(),
                                j.old_name.clone(),
                            ],
                            locations,
                        )?;
                    }
                    start(
                        &j.old_path,
                        &j.old_name,
                        locations,
                        Instant::now() + Duration::from_secs(600),
                    )?;
                }
            }
            Ok::<(), io::Error>(())
        })();
        if let Err(reason) = outcome {
            let remaining: Vec<_> = j.run.as_ref().unwrap().stages[..=index]
                .iter()
                .filter(|s| !matches!(s.state, StepState::Pending | StepState::Undone))
                .map(|s| s.kind.name())
                .collect();
            return Err(error(format!(
                "return {} failed: {reason}; still to return: {}",
                kind.name(),
                remaining.join(", ")
            )));
        }
        j.run.as_mut().unwrap().stages[index].state = StepState::Undone;
        j.save(journal)?;
        writeln!(stdout, "return {}: done", kind.name())?;
    }
    readback_files(j, true).map_err(|e| {
        error(format!(
            "return readback failed: {e}; still to return: discovery readback"
        ))
    })?;
    j.run.as_mut().unwrap().status = "returned".into();
    j.save(journal)
}

/// Run a checked move, preserving inverse data before every side effect.
pub fn run(
    city: &Path,
    name: &str,
    commit: &str,
    locations: &Inspection,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    let journal = journal_path(locations);
    if let Ok(j) = Journal::load(&journal) {
        if let Some(run) = &j.run {
            if run.status == "finished"
                && run.requested_city
                    == std::path::absolute(city).unwrap_or_else(|_| city.to_owned())
                && j.new_name == name
                && run.requested_commit == commit
            {
                let _ = writeln!(stdout, "move already finished");
                return 0;
            }
            if !matches!(run.status.as_str(), "finished" | "returned") {
                let _ = writeln!(stderr, "unfinished move exists; run recover first");
                return 1;
            }
        } else {
            let _ = writeln!(
                stderr,
                "existing journal has no lifecycle progress; refusing to overwrite it"
            );
            return 1;
        }
    } else if journal.exists() {
        let _ = writeln!(stderr, "cannot read existing move journal");
        return 1;
    }
    let facts = collect_facts(city, name, Some(commit), locations);
    let plan = build_plan(&facts, name, Some(commit));
    if !plan.refusals.is_empty() {
        for reason in plan.refusals {
            let _ = writeln!(stderr, "{reason}");
        }
        return 2;
    }
    let _guard = match lock(&journal) {
        Ok(guard) => guard,
        Err(e) => {
            let _ = writeln!(stderr, "{e}");
            return 1;
        }
    };
    let mut j = match prepare(&facts, name, commit, locations) {
        Ok(j) => j,
        Err(e) => {
            let _ = writeln!(stderr, "preparation: {e}");
            return 2;
        }
    };
    let _ = writeln!(stdout, "preflight: done");
    j.run.as_mut().unwrap().requested_city =
        std::path::absolute(city).unwrap_or_else(|_| city.to_owned());
    j.run.as_mut().unwrap().requested_commit = commit.into();
    if let Err(e) = j.save(&journal) {
        let _ = writeln!(stderr, "journal: {e}");
        return 1;
    }
    for index in 0..j.run.as_ref().unwrap().stages.len() {
        let kind = j.run.as_ref().unwrap().stages[index].kind;
        let result = (|| {
            j.run.as_mut().unwrap().stages[index].state = StepState::Started;
            j.save(&journal)?;
            forward_stage(kind, &mut j, &journal, locations, stdout)?;
            j.run.as_mut().unwrap().stages[index].state = StepState::Complete;
            j.save(&journal)?;
            writeln!(stdout, "{}: done", kind.name())
        })();
        if let Err(e) = result {
            let _ = writeln!(stderr, "{} failed: {e}", kind.name());
            if let Err(e) = return_move(&mut j, &journal, locations, stdout) {
                let _ = writeln!(stderr, "{e}");
            }
            return 1;
        }
    }
    j.run.as_mut().unwrap().status = "finished".into();
    if let Err(e) = j.save(&journal) {
        let _ = writeln!(stderr, "finish journal: {e}");
        return 1;
    }
    0
}

fn restore(
    locations: &Inspection,
    finished: bool,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    let journal = journal_path(locations);
    if !journal.exists() {
        let _ = writeln!(stdout, "no move to return");
        return 0;
    }
    let _guard = match lock(&journal) {
        Ok(guard) => guard,
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
            let _ = writeln!(stdout, "a city move runner is alive; nothing to do");
            return 0;
        }
        Err(e) => {
            let _ = writeln!(stderr, "move lock: {e}");
            return 1;
        }
    };
    let mut j = match Journal::load(&journal) {
        Ok(j) => j,
        Err(e) => {
            let _ = writeln!(stderr, "journal: {e}");
            return 1;
        }
    };
    let Some(run) = &j.run else {
        let _ = writeln!(stderr, "journal has no lifecycle progress");
        return 1;
    };
    if run.status == "returned" || (!finished && run.status == "finished") {
        let _ = writeln!(stdout, "move is {}; nothing to do", run.status);
        return 0;
    }
    if run.status == "finished" {
        let preflight = (|| {
            let head = command("git", &["rev-parse".into(), "HEAD".into()], &j.new_path)?;
            if head.trim() != run.commit {
                return Err(error(format!(
                    "rollback HEAD drift: {}",
                    j.new_path.display()
                )));
            }
            let changes = command(
                "git",
                &[
                    "--no-optional-locks".into(),
                    "status".into(),
                    "--porcelain=v1".into(),
                    "--untracked-files=no".into(),
                ],
                &j.new_path,
            )?;
            if !changes.trim().is_empty() {
                return Err(error(format!(
                    "rollback tracked checkout drift: {}",
                    j.new_path.display()
                )));
            }
            for hook in &run.hooks {
                if hook.state == StepState::Complete
                    && !hook.unchanged()
                    && let Some(after) = &hook.after
                {
                    if hook_directory_gone(&hook.path)? {
                        continue;
                    }
                    let bytes = fs::read(&hook.path).map_err(|e| {
                        error(format!("rollback hook drift: {}: {e}", hook.path.display()))
                    })?;
                    let current: Value = serde_json::from_slice(&bytes).map_err(|_| {
                        error(format!(
                            "rollback hook drift: {}: invalid hook JSON",
                            hook.path.display()
                        ))
                    })?;
                    let expected: Value = serde_json::from_slice(after)?;
                    if current != expected {
                        return Err(error(format!(
                            "rollback hook drift: {}",
                            hook.path.display()
                        )));
                    }
                }
            }
            apply::preflight_backward(&j)
        })();
        if let Err(e) = preflight {
            let _ = writeln!(stderr, "rollback preflight: {e}");
            return 1;
        }
    }
    match return_move(&mut j, &journal, locations, stdout) {
        Ok(()) => 0,
        Err(e) => {
            let _ = writeln!(stderr, "{e}");
            1
        }
    }
}

/// Return a completed move, or resume its interrupted return.
pub fn back(locations: &Inspection, stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    restore(locations, true, stdout, stderr)
}
/// Return an abandoned unfinished move; a live runner is protected by its lock.
pub fn recover(locations: &Inspection, stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    restore(locations, false, stdout, stderr)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AddressChange {
    rig: Option<String>,
    id: String,
    key: String,
    before: String,
    after: String,
    state: StepState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Hook {
    path: PathBuf,
    before: Option<SavedFile>,
    after: Option<Vec<u8>>,
    state: StepState,
}

impl Hook {
    // Compare the journaled bytes, including for journals from older versions.
    // A hook created during the move has no before image and still needs undo.
    fn unchanged(&self) -> bool {
        matches!((&self.before, &self.after), (Some(before), Some(after)) if before.bytes == *after)
    }
}

// A pruned worktree or reaped session takes its hook directory with it. Never
// recreate that directory on return; a missing file in an existing directory
// instead remains drift that the finished-move preflight must refuse.
fn hook_directory_gone(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            match fs::symlink_metadata(path.parent().unwrap()) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(true),
                Err(e) => Err(e),
                Ok(_) => Ok(false),
            }
        }
        Err(e) => Err(e),
        Ok(_) => Ok(false),
    }
}

/// Replace complete address roots in operational command fields. Sibling names
/// that merely share the old prefix and unrelated historical text are retained.
fn rewrite_address(value: &str, mappings: &[(PathBuf, PathBuf)]) -> String {
    let mut result = value.to_owned();
    let mut mappings = mappings.to_vec();
    mappings.sort_by_key(|(from, _)| std::cmp::Reverse(from.as_os_str().len()));
    for (from, to) in mappings {
        let old = path(&from);
        let mut next = String::new();
        let mut cursor = 0;
        for (start, _) in result.match_indices(&old) {
            let end = start + old.len();
            let before = result[..start].chars().next_back();
            if before.is_none_or(|c| c.is_whitespace() || "\"'=:[,(".contains(c))
                && root_suffix_boundary(&result.as_bytes()[end..])
            {
                next.push_str(&result[cursor..start]);
                next.push_str(&path(&to));
                cursor = end;
            }
        }
        next.push_str(&result[cursor..]);
        result = next;
    }
    result
}

fn one_bead(value: Value) -> io::Result<Value> {
    if let Some(array) = value.as_array() {
        array
            .first()
            .cloned()
            .ok_or_else(|| error("empty bead readback"))
    } else if value.is_object() {
        Ok(value)
    } else {
        Err(error("invalid bead readback"))
    }
}

fn prepare_addresses(
    city: &Path,
    scopes: &[Scope],
    mappings: &[(PathBuf, PathBuf)],
    locations: &Inspection,
) -> io::Result<Vec<AddressChange>> {
    let mut records = Vec::new();
    let sessions = json(&gc(
        scoped(city, None, &["session", "list", "--json"]),
        locations,
    )?)?;
    for session in sessions["sessions"]
        .as_array()
        .ok_or_else(|| error("session list has no sessions"))?
    {
        if session["closed"] == true || session["state"] == "closed" {
            continue;
        }
        let id = session["id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| error("session has no id"))?;
        records.push((
            None,
            one_bead(json(&gc(
                scoped(city, None, &["bd", "show", id, "--json"]),
                locations,
            )?)?)?,
        ));
    }
    for scope in scopes {
        let rig = (!scope.hq).then_some(scope.name.clone());
        let list = json(&gc(
            scoped(
                city,
                rig.as_deref(),
                &[
                    "bd",
                    "list",
                    "--all",
                    "--include-infra",
                    "--limit",
                    "0",
                    "--json",
                ],
            ),
            locations,
        )?)?;
        for bead in list
            .as_array()
            .ok_or_else(|| error("work list is not an array"))?
        {
            records.push((rig.clone(), bead.clone()));
        }
    }
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for (rig, bead) in records {
        if matches!(bead["status"].as_str(), Some("closed" | "tombstone")) {
            continue;
        }
        let Some(metadata) = bead["metadata"].as_object() else {
            continue;
        };
        let id = bead["id"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| error("work record has no id"))?;
        for (key, value) in metadata {
            if !matches!(
                key.as_str(),
                "work_dir"
                    | "gc.work_dir"
                    | "worker_dir"
                    | "gc.worker_dir"
                    | "command"
                    | "resume_command"
                    | "gc.command"
                    | "gc.resume_command"
                    | "gc.cwd"
            ) {
                continue;
            }
            let Some(before) = value.as_str() else {
                return Err(error("operational metadata must be a string"));
            };
            let after = rewrite_address(before, mappings);
            if after == before || !seen.insert((rig.clone(), id.to_owned(), key.clone())) {
                continue;
            }
            result.push(AddressChange {
                rig: rig.clone(),
                id: id.into(),
                key: key.clone(),
                before: before.into(),
                after,
                state: StepState::Pending,
            });
        }
    }
    Ok(result)
}

fn addresses(
    j: &mut Journal,
    journal: &Path,
    inverse: bool,
    locations: &Inspection,
) -> io::Result<()> {
    let len = j.run.as_ref().unwrap().addresses.len();
    let indices: Vec<_> = if inverse {
        (0..len).rev().collect()
    } else {
        (0..len).collect()
    };
    for index in indices {
        let edit = j.run.as_ref().unwrap().addresses[index].clone();
        if inverse && matches!(edit.state, StepState::Pending | StepState::Undone) {
            continue;
        }
        let value = if inverse { &edit.before } else { &edit.after };
        j.run.as_mut().unwrap().addresses[index].state = if inverse {
            StepState::UndoStarted
        } else {
            StepState::Started
        };
        j.save(journal)?;
        gc(
            scoped(
                &j.new_path,
                edit.rig.as_deref(),
                &[
                    "bd",
                    "update",
                    &edit.id,
                    "--set-metadata",
                    &format!("{}={value}", edit.key),
                ],
            ),
            locations,
        )?;
        let read = one_bead(json(&gc(
            scoped(
                &j.new_path,
                edit.rig.as_deref(),
                &["bd", "show", &edit.id, "--json"],
            ),
            locations,
        )?)?)?;
        if read["metadata"][&edit.key].as_str() != Some(value) {
            return Err(error("live address readback differs"));
        }
        j.run.as_mut().unwrap().addresses[index].state = if inverse {
            StepState::Undone
        } else {
            StepState::Complete
        };
        j.save(journal)?;
    }
    Ok(())
}

fn prepare_hooks(
    facts: &CityFacts,
    scopes: &[Scope],
    mappings: &[(PathBuf, PathBuf)],
    addresses: &[AddressChange],
) -> io::Result<Vec<Hook>> {
    use std::os::unix::fs::PermissionsExt;
    let mut dirs = super::observe::hook_directories(facts, scopes.iter().map(|s| s.old.clone()))?;
    for edit in addresses {
        if matches!(
            edit.key.as_str(),
            "work_dir" | "gc.work_dir" | "worker_dir" | "gc.worker_dir" | "gc.cwd"
        ) {
            let directory = PathBuf::from(&edit.before);
            if directory.is_absolute() && directory.is_dir() {
                dirs.insert(directory);
            }
        }
    }
    let mut hooks = Vec::new();
    for dir in dirs {
        for file in [
            ".gc/settings.json",
            ".codex/hooks.json",
            ".agents/hooks.json",
        ] {
            let old = dir.join(file);
            let new = PathBuf::from(rewrite_address(&path(&old), mappings));
            let before = match fs::symlink_metadata(&old) {
                Ok(meta) if meta.is_file() => Some(SavedFile {
                    path: new.clone(),
                    bytes: fs::read(&old)?,
                    mode: meta.permissions().mode() & 0o7777,
                }),
                Ok(_) => return Err(error("hook must be a regular file")),
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(e) => return Err(e),
            };
            hooks.push(Hook {
                path: new,
                before,
                after: None,
                state: StepState::Pending,
            });
        }
    }
    Ok(hooks)
}

fn hook_value(value: &mut Value, mappings: &[(PathBuf, PathBuf)]) -> io::Result<()> {
    match value {
        Value::Array(values) => {
            for value in values {
                hook_value(value, mappings)?;
            }
        }
        Value::Object(object) => {
            let before = std::mem::take(object);
            for (key, mut value) in before {
                hook_value(&mut value, mappings)?;
                if object
                    .insert(rewrite_address(&key, mappings), value)
                    .is_some()
                {
                    return Err(error("hook key collision"));
                }
            }
        }
        Value::String(s) => *s = rewrite_address(s, mappings),
        _ => {}
    }
    Ok(())
}

fn hooks(j: &mut Journal, journal: &Path, inverse: bool) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let len = j.run.as_ref().unwrap().hooks.len();
    for index in 0..len {
        let hook = j.run.as_ref().unwrap().hooks[index].clone();
        if inverse {
            if matches!(hook.state, StepState::Pending | StepState::Undone) || hook.unchanged() {
                continue;
            }
            j.run.as_mut().unwrap().hooks[index].state = StepState::UndoStarted;
            j.save(journal)?;
            if !hook_directory_gone(&hook.path)? {
                match hook.before {
                    Some(saved) => atomic_write(&saved.path, &saved.bytes, saved.mode)?,
                    None => match fs::remove_file(&hook.path) {
                        Ok(()) => {}
                        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                        Err(e) => return Err(e),
                    },
                }
            }
            j.run.as_mut().unwrap().hooks[index].state = StepState::Undone;
        } else {
            let bytes = match fs::read(&hook.path) {
                Ok(bytes) => bytes,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            let mut value: Value =
                serde_json::from_slice(&bytes).map_err(|_| error("invalid hook JSON"))?;
            let original = value.clone();
            hook_value(&mut value, &j.run.as_ref().unwrap().mappings)?;
            let after = if value == original {
                bytes
            } else {
                serde_json::to_vec_pretty(&value)?
            };
            j.run.as_mut().unwrap().hooks[index].after = Some(after.clone());
            j.run.as_mut().unwrap().hooks[index].state = StepState::Started;
            j.save(journal)?;
            let mode = fs::metadata(&hook.path)?.permissions().mode() & 0o7777;
            atomic_write(&hook.path, &after, mode)?;
            if fs::read(&hook.path)? != after {
                return Err(error("hook readback differs"));
            }
            j.run.as_mut().unwrap().hooks[index].state = StepState::Complete;
        }
        j.save(journal)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn open_descriptors_and_cwd_beneath_either_root_prevent_quiescence() {
        let root = tempfile::tempdir().unwrap();
        let proc = root.path().join("proc");
        let process = proc.join("4000000000");
        fs::create_dir_all(process.join("fd")).unwrap();
        let roots = vec![root.path().join("city"), root.path().join("worktrees")];
        assert!(quiescent(&roots, &proc).unwrap());
        symlink(roots[1].join("file"), process.join("fd/4")).unwrap();
        assert!(!quiescent(&roots, &proc).unwrap());
        fs::remove_file(process.join("fd/4")).unwrap();
        symlink(&roots[0], process.join("cwd")).unwrap();
        assert!(!quiescent(&roots, &proc).unwrap());
    }

    #[test]
    fn command_deadlines_return_promptly_without_waiting_for_inherited_output_pipes() {
        let root = tempfile::tempdir().unwrap();
        let started = Instant::now();
        let result = command_timeout(
            "sh",
            &["-c".into(), "sleep 2".into()],
            root.path(),
            Duration::from_millis(20),
        );
        assert!(result.unwrap_err().to_string().contains("timeout"));
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn expired_poll_deadlines_report_timeout_and_success_does_not_wait() {
        assert!(
            poll_until(Instant::now(), || Ok(false))
                .unwrap_err()
                .to_string()
                .contains("timeout")
        );
        assert!(poll_until(Instant::now(), || Ok(true)).is_ok());
    }
}
