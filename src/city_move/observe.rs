//! Read-only collection of city, process and harness observations.

use std::path::{Path, PathBuf};

use super::journal::HarnessKind;
use super::plan::{
    CityFacts, ProcessFact, RewriteKind, TargetState, destination, rebase, source_roots, valid_name,
};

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
                .filter(|path| path.is_absolute())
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
            facts.city_unavailable = true;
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
        facts.city_unavailable = true;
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
            &destination(&city, name),
            true,
            &mut facts.observation_errors,
        );
        if let Some(root) = facts.worktrees.clone() {
            facts.worktrees_target = target_state(
                &destination(&root, name),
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
        if present(&destination(&state, name)) {
            facts.occupied_keys.push(destination(&state, name));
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
    let entries: Vec<_> = entries.flatten().collect();
    // The supervisor can hold the city's lock while working outside both roots.
    // Find it before limiting the processes that can refuse a move by cwd.
    let controllers: std::collections::BTreeSet<u32> = entries
        .iter()
        .filter(|entry| is_city_controller(&entry.path(), facts))
        .filter_map(|entry| entry.file_name().to_string_lossy().parse().ok())
        .collect();
    for entry in entries {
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
            // Protected processes and processes that have exited establish no
            // working directory beneath either root. Only observed cwd paths
            // can trigger the process refusal.
            Err(_) => continue,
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
        let store = (executable == "dolt" && args.iter().any(|a| *a == b"sql-server"))
            || (executable == "bd" && args.iter().any(|a| *a == b"db-proxy-child"));
        facts.processes.push(ProcessFact {
            pid,
            owned: controllers.contains(&pid)
                || (city_bound
                    && (session || store || descends_from_controller(pid, proc, &controllers))),
        });
    }
}

fn is_city_controller(process: &Path, facts: &CityFacts) -> bool {
    let cmd = std::fs::read(process.join("cmdline")).unwrap_or_default();
    let executable = cmd.split(|b| *b == 0).next().unwrap_or_default();
    std::str::from_utf8(executable)
        .ok()
        .and_then(|s| Path::new(s).file_name())
        .is_some_and(|name| name == "gc")
        && std::fs::read_dir(process.join("fd")).is_ok_and(|fds| {
            fds.flatten().any(|fd| {
                std::fs::read_link(fd.path()).is_ok_and(|path| {
                    path == facts.city.join(".gc/controller.lock")
                        || facts
                            .resolved_city
                            .as_ref()
                            .is_some_and(|root| path == root.join(".gc/controller.lock"))
                })
            })
        })
}

fn descends_from_controller(
    mut pid: u32,
    proc: &Path,
    controllers: &std::collections::BTreeSet<u32>,
) -> bool {
    let mut visited = std::collections::BTreeSet::new();
    while pid != 0 && visited.insert(pid) {
        if controllers.contains(&pid) {
            return true;
        }
        let Ok(stat) = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")) else {
            return false;
        };
        // Field 2 is parenthesized and can itself contain spaces or ')'.
        // The state and parent PID (fields 3 and 4) follow the final ')'.
        let Some(parent) = stat
            .rsplit_once(')')
            .and_then(|(_, fields)| fields.split_whitespace().nth(1))
            .and_then(|value| value.parse().ok())
        else {
            return false;
        };
        pid = parent;
    }
    false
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

fn rewrite_paths(facts: &mut CityFacts, file: &Path, name: &str, kind: RewriteKind, what: &str) {
    // Only fixed field names and root addresses enter output, never setting
    // values, conversation text, trust contents or notebook contents.
    let mut changes = format!(
        "{what}: {} -> {}",
        facts.city.display(),
        destination(&facts.city, name).display()
    );
    if let Some(root) = &facts.worktrees {
        changes.push_str(&format!(
            "; {} -> {}",
            root.display(),
            destination(root, name).display()
        ));
    }
    facts.rewrites.push((file.to_owned(), kind, changes));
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
                        let destination_key = claude_key(&destination(root, name));
                        if root.file_name().and_then(|part| part.to_str()) != Some(name)
                            && (key == destination_key
                                || key.starts_with(&format!("{destination_key}-")))
                        {
                            facts.occupied_keys.push(entry.path());
                        }
                        let old = claude_key(root);
                        if key == old || key.starts_with(&format!("{old}-")) {
                            let next = claude_key(&destination(root, name));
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
    for (relative, kind, what) in [
        (".claude.json", HarnessKind::Claude, "projects path keys"),
        (
            ".gemini/antigravity-cli/settings.json",
            HarnessKind::AntigravityTrust,
            "trustedWorkspaces selectors",
        ),
        (
            ".gemini/antigravity-cli/cache/last_conversations.json",
            HarnessKind::AntigravityCache,
            "workspace lookup keys",
        ),
    ] {
        let file = locations.home.join(relative);
        if let Some(v) = json_file(&file, facts) {
            if json_paths(&v, facts, name, &file, false) {
                rewrite_paths(facts, &file, name, RewriteKind::Harness(kind), what);
            }
        }
    }
    let codex = locations.home.join(".codex/config.toml");
    if let Some(v) = toml_file(&codex, facts) {
        if toml_paths(&v, facts, name, &codex) {
            rewrite_paths(
                facts,
                &codex,
                name,
                RewriteKind::Harness(HarnessKind::CodexConfig),
                "projects and hooks.state path keys",
            );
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
                    facts.rewrites.push((
                        supervisor,
                        RewriteKind::Harness(HarnessKind::ExportConfig),
                        format!("events.export.cities {old} -> {name}"),
                    ));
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
                            RewriteKind::Harness(HarnessKind::ExportCursor),
                            format!("city cursor key {old} -> {name}; preserve sequence"),
                        ));
                    }
                }
            }
        }
    }
    let city = facts.city.clone();
    let mut scopes = vec![city.clone()];
    let mut backup_scopes = std::collections::BTreeSet::from([city.clone()]);
    if let Some(v) = toml_file(&city.join("city.toml"), facts) {
        if let Some(rigs) = v.get("rigs").and_then(|r| r.as_array()) {
            for rig in rigs {
                if let Some(path) = rig.get("path").and_then(|p| p.as_str()) {
                    scopes.push(city.join(path));
                    backup_scopes.insert(city.join(path));
                }
            }
        }
    }
    // The durable journal also names scopes supplied by includes/packs, which
    // do not have a rig row in the root city.toml. Reading it avoids invoking
    // GC's composing loader, whose builtin-pack refresh can write files.
    if let Some(journal) = json_file(&city.join(".gc/scope-ownership.json"), facts) {
        if let Some(entries) = journal.get("scopes").and_then(|v| v.as_object()) {
            for (key, entry) in entries {
                if let Some(path) = entry.get("scope_path").and_then(|v| v.as_str()) {
                    scopes.push(city.join(path));
                    if key.starts_with("rig:") {
                        backup_scopes.insert(city.join(path));
                    }
                }
            }
        }
    }
    scopes.sort();
    scopes.dedup();
    match hook_directories(facts, scopes.iter().cloned()) {
        Ok(dirs) => {
            for dir in dirs {
                for relative in [
                    ".gc/settings.json",
                    ".codex/hooks.json",
                    ".agents/hooks.json",
                ] {
                    let file = dir.join(relative);
                    match std::fs::symlink_metadata(&file) {
                        Ok(meta) if meta.is_file() => rewrite_paths(
                            facts,
                            &file,
                            name,
                            RewriteKind::Hook,
                            "retained custom hook launch addresses; managed hooks regenerate at start",
                        ),
                        Ok(_) => facts
                            .observation_errors
                            .push(format!("hook must be a regular file: {}", file.display())),
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                        Err(e) => facts
                            .observation_errors
                            .push(format!("cannot inspect hook {}: {e}", file.display())),
                    }
                }
            }
        }
        Err(e) => facts
            .observation_errors
            .push(format!("cannot enumerate hook directories: {e}")),
    }
    for scope in scopes {
        let mut prefix = None;
        for leaf in ["proxied_server_client_info.json", "metadata.json"] {
            let file = scope.join(".beads").join(leaf);
            if let Some(v) = json_file(&file, facts) {
                if leaf == "metadata.json" {
                    prefix = v
                        .get("dolt_database")
                        .and_then(|v| v.as_str())
                        .filter(|s| valid_prefix(s))
                        .map(str::to_owned);
                }
                if json_paths(&v, facts, name, &file, false) {
                    rewrite_paths(
                        facts,
                        &file,
                        name,
                        RewriteKind::CityRecord,
                        "provider address fields",
                    );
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
        let config = scope.join(".beads/config.yaml");
        observe_address_file(&config, facts, name, "provider configuration addresses");
        if backup_scopes.contains(&scope) {
            if prefix.is_none() {
                prefix = json_file(&scope.join(".beads/dolt-backup.json"), facts).and_then(|v| {
                    let address = v.get("backup_url")?.as_str()?.strip_prefix("file://")?;
                    Path::new(address)
                        .file_name()?
                        .to_str()
                        .filter(|s| valid_prefix(s))
                        .map(str::to_owned)
                });
            }
            match prefix {
                Some(prefix) => facts.backups.push((scope.clone(), prefix)),
                None => facts
                    .observation_errors
                    .push(format!("cannot read store prefix for {}", scope.display())),
            }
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
                                    RewriteKind::Notebook,
                                    format!("pointer {} -> {}", path.display(), new.display()),
                                ));
                                // The notebook is deliberately not opened at all during check.
                                facts.rewrites.push((
                                    new.join("index.md"),
                                    RewriteKind::Notebook,
                                    format!(
                                        "city header only: {} -> {}",
                                        city.display(),
                                        destination(&city, name).display()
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

fn valid_prefix(prefix: &str) -> bool {
    !prefix.is_empty()
        && prefix
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Enumerate hook locations in scopes and moved roots without following links
/// or entering Git's private object/admin directories. Sharing this inventory
/// keeps preview and lifecycle preparation aligned, including session cwd's
/// nested below a scope or a worktree.
pub(super) fn hook_directories(
    facts: &CityFacts,
    scopes: impl IntoIterator<Item = PathBuf>,
) -> std::io::Result<std::collections::BTreeSet<PathBuf>> {
    fn visit(root: PathBuf, dirs: &mut std::collections::BTreeSet<PathBuf>) -> std::io::Result<()> {
        if !root.is_dir() || !dirs.insert(root.clone()) {
            return Ok(());
        }
        for entry in std::fs::read_dir(&root)? {
            let entry = entry?;
            if entry.file_name() != ".git" && entry.file_type()?.is_dir() {
                visit(entry.path(), dirs)?;
            }
        }
        Ok(())
    }
    let mut dirs = std::collections::BTreeSet::new();
    for root in scopes
        .into_iter()
        .chain(super::plan::source_roots(facts).cloned())
    {
        visit(root, &mut dirs)?;
    }
    Ok(dirs)
}

fn observe_address_file(file: &Path, facts: &mut CityFacts, name: &str, what: &str) {
    if let Some(data) = optional_file(file, facts) {
        let data = String::from_utf8_lossy(&data);
        if [&facts.city]
            .into_iter()
            .chain(facts.worktrees.iter())
            .any(|root| data.contains(root.to_string_lossy().as_ref()))
        {
            rewrite_paths(facts, file, name, RewriteKind::CityRecord, what);
        }
    }
}

fn observe_directory_indices(facts: &mut CityFacts, locations: &Inspection, name: &str) {
    use std::io::BufRead;
    let mut selectors = Vec::<(PathBuf, HarnessKind, String)>::new();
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
                                    selectors.push((file, HarnessKind::CodexRollout, cwd.into()));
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
                                selectors.push((
                                    history.clone(),
                                    HarnessKind::AntigravityHistory,
                                    workspace.into(),
                                ));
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
        selectors.iter().map(|(_, _, key)| key.as_str()).collect();
    let mut affected = Vec::new();
    for (file, kind, key) in &selectors {
        if let Some(next) = changed_key(key, facts, name) {
            if current.contains(next.as_str()) {
                facts.occupied_keys.push(file.clone());
            }
            affected.push((file.clone(), *kind));
        }
    }
    affected.sort_by(|a, b| a.0.cmp(&b.0));
    affected.dedup();
    for (file, kind) in affected {
        rewrite_paths(
            facts,
            &file,
            name,
            RewriteKind::Harness(kind),
            "directory metadata selector only; preserve conversation IDs and bodies",
        );
    }
    for (relative, kind) in [
        (".codex/state_5.sqlite", HarnessKind::CodexDb),
        (
            ".gemini/antigravity-cli/conversation_summaries.db",
            HarnessKind::AntigravityDb,
        ),
    ] {
        let file = locations.home.join(relative);
        if !present(&file) {
            continue;
        }
        let mappings: Vec<_> = source_roots(facts)
            .map(|root| (root, destination(root, name)))
            .collect();
        let python = std::env::var_os("WEFORGE_PYTHON").unwrap_or_else(|| "python3".into());
        let output = std::process::Command::new(python)
            .args(["-I", "-c", super::harness::SELECTORS])
            .arg(&file)
            .arg(kind.as_str())
            .arg(serde_json::to_string(&mappings).expect("path mappings are JSON serializable"))
            .arg("inspect")
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .output();
        match output
            .as_ref()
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
                        RewriteKind::Harness(kind),
                        "directory index selectors only; preserve IDs and opaque payloads",
                    );
                }
                if collision {
                    facts.occupied_keys.push(file);
                }
            }
            None => {
                let reason = output
                    .as_ref()
                    .ok()
                    .and_then(|output| super::harness::refusal(&output.stderr))
                    .map(|code| format!(" ({code})"))
                    .unwrap_or_default();
                facts.observation_errors.push(format!(
                    "cannot inspect SQLite directory selectors read-only: {}{reason}",
                    file.display()
                ));
            }
        }
    }
}

/// Claude's project-directory key replaces path separators and dots with dashes.
pub(crate) fn claude_key(path: &Path) -> String {
    path.to_string_lossy().replace(['/', '.'], "-")
}
