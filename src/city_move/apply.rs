//! Reversible filesystem operations for an already stopped city.
//!
//! Preparation reads and captures inverse data. Execution journals intent and
//! completion around each operation; callers own provider and city lifecycle.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::journal::{Journal, JournalStep, Operation, SavedFile, StepState, atomic_write};
use super::plan::{CityFacts, build_plan, destination, rebase};

fn error(message: impl Into<String>) -> io::Error {
    io::Error::other(message.into())
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn entries(path: &Path) -> io::Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(path)?
        .map(|e| e.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}

fn saved_file(path: &Path, address: PathBuf) -> io::Result<SavedFile> {
    let context = |e: io::Error| io::Error::new(e.kind(), format!("{}: {e}", path.display()));
    let meta = fs::symlink_metadata(path).map_err(context)?;
    if !meta.is_file() {
        return Err(error(format!(
            "expected a regular file: {}",
            path.display()
        )));
    }
    Ok(SavedFile {
        path: address,
        bytes: fs::read(path).map_err(context)?,
        mode: meta.mode() & 0o7777,
    })
}

fn push(j: &mut Journal, name: &str, operation: Operation) {
    j.steps.push(JournalStep {
        name: name.into(),
        state: StepState::Pending,
        operation: Some(operation),
    });
}

fn remove_directory(j: &mut Journal, path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        return Err(error(format!("expected directory: {}", path.display())));
    }
    push(
        j,
        "remove-empty-directory",
        Operation::Directory {
            path: path.into(),
            before: Some(meta.mode() & 0o7777),
            after: None,
        },
    );
    Ok(())
}

pub(super) fn rename(j: &mut Journal, from: &Path, to: PathBuf) -> io::Result<()> {
    let meta = fs::symlink_metadata(from)?;
    if !meta.is_dir() {
        return Err(error(format!("expected directory: {}", from.display())));
    }
    push(
        j,
        "rename-directory",
        Operation::Rename {
            from: from.into(),
            to,
            device: meta.dev(),
            inode: meta.ino(),
        },
    );
    Ok(())
}

/// Prepare directory, city-record, harness-state and notebook operations. The supplied
/// facts come from `check`; fresh filesystem checks protect their destinations.
pub fn prepare(facts: &CityFacts, name: &str, head: &str) -> io::Result<Journal> {
    let plan = build_plan(facts, name, None);
    if !plan.refusals.is_empty() {
        return Err(error(plan.refusals.join("; ")));
    }
    if !facts.city.is_absolute()
        || facts.worktrees.as_ref().is_some_and(|p| !p.is_absolute())
        || facts.state.as_ref().is_some_and(|p| !p.is_absolute())
    {
        return Err(error("move roots must be absolute"));
    }
    let target = destination(&facts.city, name);
    let mut j = Journal::new(&facts.city, &target, head, &[])?;
    let roots: Vec<_> = [&facts.city]
        .into_iter()
        .chain(facts.worktrees.iter())
        .chain(facts.state.iter())
        .collect();
    for (index, root) in roots.iter().enumerate() {
        for other in roots.iter().skip(index + 1) {
            if root.starts_with(other) || other.starts_with(root) {
                return Err(error("moved roots must not overlap"));
            }
        }
        j.moved_roots
            .extend([(*root).clone(), destination(root, name)]);
    }
    if metadata(&target)?.is_some() {
        if entries(&target)? != [target.join(".gc")]
            || !fs::symlink_metadata(target.join(".gc"))?.is_dir()
            || entries(&target.join(".gc"))? != [target.join(".gc/worktrees")]
            || !fs::symlink_metadata(target.join(".gc/worktrees"))?
                .file_type()
                .is_symlink()
        {
            return Err(error("city destination is not the tmpfiles skeleton"));
        }
        push(
            &mut j,
            "remove-skeleton-link",
            Operation::Link {
                path: target.join(".gc/worktrees"),
                before: Some(fs::read_link(target.join(".gc/worktrees"))?),
                after: None,
            },
        );
        remove_directory(&mut j, &target.join(".gc"))?;
        remove_directory(&mut j, &target)?;
    }
    rename(&mut j, &facts.city, target.clone())?;
    if let Some(worktrees) = &facts.worktrees {
        let next = destination(worktrees, name);
        if metadata(&next)?.is_some() {
            if !fs::symlink_metadata(&next)?.is_dir() || !entries(&next)?.is_empty() {
                return Err(error("worktrees destination is not empty"));
            }
            remove_directory(&mut j, &next)?;
        }
        rename(&mut j, worktrees, next.clone())?;
        push(
            &mut j,
            "point-worktrees-link",
            Operation::Link {
                path: target.join(".gc/worktrees"),
                before: Some(fs::read_link(facts.city.join(".gc/worktrees"))?),
                after: Some(next),
            },
        );
    }
    if let Some(state) = &facts.state {
        if metadata(&destination(state, name))?.is_some() {
            return Err(error("state destination is occupied"));
        }
        if metadata(state)?.is_some() {
            rename(&mut j, state, destination(state, name))?;
        }
    }

    let site_path = facts.city.join(".gc/site.toml");
    let site_saved = saved_file(&site_path, target.join(".gc/site.toml"))?;
    let mut site: toml_edit::DocumentMut = std::str::from_utf8(&site_saved.bytes)
        .map_err(|e| error(e.to_string()))?
        .parse()
        .map_err(|_: toml_edit::TomlError| error("cannot parse site binding"))?;
    if let Some(value) = site.get_mut("workspace_name") {
        let value = value
            .as_value_mut()
            .ok_or_else(|| error("workspace_name must be a value"))?;
        replace_toml_string(value, name);
    } else {
        site["workspace_name"] = toml_edit::value(name);
    }
    push(
        &mut j,
        "rewrite-site",
        Operation::File {
            saved: site_saved,
            after: site.to_string().into_bytes(),
        },
    );

    let ownership_path = facts.city.join(".gc/scope-ownership.json");
    let mut scopes = BTreeSet::from([facts.city.clone()]);
    if metadata(&ownership_path)?.is_some() {
        let saved = saved_file(&ownership_path, target.join(".gc/scope-ownership.json"))?;
        let mut ownership: serde_json::Value = serde_json::from_slice(&saved.bytes)?;
        if let Some(map) = ownership.get("scopes").and_then(|v| v.as_object()) {
            for entry in map.values() {
                if let Some(path) = entry.get("scope_path").and_then(|v| v.as_str()) {
                    scopes.insert(facts.city.join(path));
                }
            }
        }
        rewrite_json(&mut ownership, facts, name, false)?;
        push(
            &mut j,
            "rewrite-ownership",
            Operation::File {
                saved,
                after: serde_json::to_vec_pretty(&ownership)?,
            },
        );
    }
    let config = facts.city.join("city.toml");
    if metadata(&config)?.is_some() {
        let config: toml::Value = fs::read_to_string(config)?
            .parse()
            .map_err(|_: toml::de::Error| error("cannot parse city configuration"))?;
        if let Some(rigs) = config.get("rigs").and_then(|v| v.as_array()) {
            for rig in rigs {
                if let Some(path) = rig.get("path").and_then(|v| v.as_str()) {
                    scopes.insert(facts.city.join(path));
                }
            }
        }
    }
    let mut records = BTreeMap::new();
    let mut provider_records = Vec::new();
    for scope in scopes {
        for leaf in ["metadata.json", "proxied_server_client_info.json"] {
            let path = scope.join(".beads").join(leaf);
            if metadata(&path)?.is_none() {
                continue;
            }
            let saved = saved_file(&path, rebase(&path, facts, name))?;
            let mut value: serde_json::Value = serde_json::from_slice(&saved.bytes)?;
            if let Some(path) = value.get("config_path").and_then(|v| v.as_str()) {
                let config = scope.join(path);
                if metadata(&config)?.is_none() {
                    return Err(error(format!(
                        "missing provider configuration: {}",
                        config.display()
                    )));
                }
                records.insert(config, true);
            }
            rewrite_json(&mut value, facts, name, false)?;
            let after = serde_json::to_vec_pretty(&value)?;
            // Preserve files with no changed address byte for byte.
            if serde_json::from_slice::<serde_json::Value>(&saved.bytes)? != value {
                provider_records.push(Operation::File { saved, after });
            }
        }
        let config = scope.join(".beads/config.yaml");
        if metadata(&config)?.is_some() {
            records.insert(config, true);
        }
    }
    // The task orders the inventory's additional address edits after Git repair.
    if let Some(worktrees) = &facts.worktrees {
        for worktree in entries(worktrees)? {
            if !worktree.join(".git").is_file() {
                continue;
            }
            let common = PathBuf::from(git(
                &worktree,
                &["rev-parse", "--path-format=absolute", "--git-common-dir"],
            )?);
            let admin = PathBuf::from(git(
                &worktree,
                &["rev-parse", "--path-format=absolute", "--git-dir"],
            )?);
            let owner = common
                .parent()
                .ok_or_else(|| error("Git common directory needs an owning repository"))?;
            let snapshots = vec![
                saved_file(
                    &worktree.join(".git"),
                    rebase(&worktree.join(".git"), facts, name),
                )?,
                saved_file(
                    &admin.join("gitdir"),
                    rebase(&admin.join("gitdir"), facts, name),
                )?,
            ];
            push(
                &mut j,
                "repair-worktree",
                Operation::RepairWorktree {
                    repository: rebase(owner, facts, name),
                    worktree: rebase(&worktree, facts, name),
                    saved: snapshots,
                },
            );
        }
    }
    for operation in provider_records {
        push(&mut j, "rewrite-provider-record", operation);
    }
    for (path, _) in records {
        let saved = saved_file(&path, rebase(&path, facts, name))?;
        let after = rewrite_config(&saved.bytes, &path, facts, name)?;
        if saved.bytes != after {
            push(
                &mut j,
                "rewrite-provider-config",
                Operation::File { saved, after },
            );
        }
    }
    super::harness::append_steps(&mut j, facts)?;
    super::notebook::append_steps(&mut j, facts, name)?;
    Ok(j)
}

fn secret(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    [
        "password",
        "token",
        "secret",
        "credential",
        "api_key",
        "api-key",
    ]
    .iter()
    .any(|part| key.contains(part))
}

fn address(value: &str, facts: &CityFacts, name: &str) -> String {
    let (prefix, path) = if let Some(path) = value.strip_prefix("path:") {
        ("path:", path)
    } else if let Some(path) = value.strip_prefix("file://") {
        ("file://", path)
    } else {
        ("", value)
    };
    let path = Path::new(path);
    if !path.is_absolute() {
        return value.into();
    }
    format!("{prefix}{}", rebase(path, facts, name).display())
}

fn rewrite_json(
    value: &mut serde_json::Value,
    facts: &CityFacts,
    name: &str,
    all: bool,
) -> io::Result<()> {
    match value {
        serde_json::Value::Object(map) => {
            let mut next = serde_json::Map::new();
            for (key, mut value) in std::mem::take(map) {
                if !secret(&key) {
                    let selected = all
                        || matches!(
                            key.as_str(),
                            "root_path"
                                | "config_path"
                                | "log_path"
                                | "scope_path"
                                | "dolt_data_dir"
                                | "dolt_server_socket"
                        );
                    rewrite_json(&mut value, facts, name, selected)?;
                }
                let new_key = if key.starts_with("path:") {
                    address(&key, facts, name)
                } else {
                    key
                };
                if next.insert(new_key, value).is_some() {
                    return Err(error("replacement ownership key already exists"));
                }
            }
            *map = next;
        }
        serde_json::Value::Array(items) => {
            for value in items {
                rewrite_json(value, facts, name, all)?;
            }
        }
        serde_json::Value::String(value) if all => *value = address(value, facts, name),
        _ => {}
    }
    Ok(())
}

fn replace_toml_string(value: &mut toml_edit::Value, next: &str) {
    let decor = value.decor().clone();
    *value = toml_edit::Value::from(next);
    *value.decor_mut() = decor;
}

fn rewrite_toml(item: &mut toml_edit::Item, facts: &CityFacts, name: &str) {
    match item {
        toml_edit::Item::Table(table) => {
            for (key, item) in table.iter_mut() {
                if !secret(key.get()) {
                    rewrite_toml(item, facts, name);
                }
            }
        }
        toml_edit::Item::ArrayOfTables(tables) => {
            for table in tables.iter_mut() {
                for (key, item) in table.iter_mut() {
                    if !secret(key.get()) {
                        rewrite_toml(item, facts, name);
                    }
                }
            }
        }
        toml_edit::Item::Value(value) => rewrite_toml_value(value, facts, name),
        toml_edit::Item::None => {}
    }
}

fn rewrite_toml_value(value: &mut toml_edit::Value, facts: &CityFacts, name: &str) {
    match value {
        toml_edit::Value::InlineTable(table) => {
            for (key, value) in table.iter_mut() {
                if !secret(key.get()) {
                    rewrite_toml_value(value, facts, name);
                }
            }
        }
        toml_edit::Value::Array(items) => {
            for value in items.iter_mut() {
                rewrite_toml_value(value, facts, name);
            }
        }
        toml_edit::Value::String(current) => {
            let next = address(current.value(), facts, name);
            if next != *current.value() {
                replace_toml_string(value, &next);
            }
        }
        _ => {}
    }
}

fn rewrite_config(bytes: &[u8], path: &Path, facts: &CityFacts, name: &str) -> io::Result<Vec<u8>> {
    let text = std::str::from_utf8(bytes).map_err(|e| error(e.to_string()))?;
    match path.extension().and_then(|p| p.to_str()) {
        Some("json") => {
            let mut value: serde_json::Value = serde_json::from_str(text)?;
            let before = value.clone();
            rewrite_json(&mut value, facts, name, true)?;
            if before == value {
                Ok(bytes.into())
            } else {
                Ok(serde_json::to_vec_pretty(&value)?)
            }
        }
        Some("toml") => {
            let mut value: toml_edit::DocumentMut =
                text.parse().map_err(|_: toml_edit::TomlError| {
                    error(format!(
                        "cannot parse provider configuration: {}",
                        path.display()
                    ))
                })?;
            rewrite_toml(value.as_item_mut(), facts, name);
            Ok(value.to_string().into_bytes())
        }
        Some("yaml" | "yml") => rewrite_yaml(text, facts, name),
        _ => Err(error(format!(
            "unsupported provider configuration: {}",
            path.display()
        ))),
    }
}

// Provider YAML stores addresses in scalar values. Keep every other byte and
// reject unsupported flow/address constructs rather than replacing raw text.
fn rewrite_yaml(text: &str, facts: &CityFacts, name: &str) -> io::Result<Vec<u8>> {
    let mut out = String::new();
    let mut private_indent = None;
    for line in text.split_inclusive('\n') {
        let indent = line.len() - line.trim_start().len();
        if private_indent.is_some_and(|i| indent > i) {
            out.push_str(line);
            continue;
        }
        if !line.trim().is_empty() {
            private_indent = None;
        }
        let Some((key, rest)) = line.split_once(':') else {
            if !line.trim_start().starts_with('#') && mentions_root(line, facts) {
                return Err(error(
                    "unsupported provider YAML address outside a scalar mapping",
                ));
            }
            out.push_str(line);
            continue;
        };
        if secret(key.trim()) {
            private_indent = Some(indent);
            out.push_str(line);
            continue;
        }
        let value = rest.trim();
        let (scalar, suffix) = if value.starts_with('\'') || value.starts_with('"') {
            let quote = value.as_bytes()[0];
            let mut end = None;
            let mut i = 1;
            while i < value.len() {
                if value.as_bytes()[i] == quote {
                    if quote == b'\'' && value.as_bytes().get(i + 1) == Some(&quote) {
                        i += 2;
                        continue;
                    }
                    end = Some(i + 1);
                    break;
                }
                if quote == b'"' && value.as_bytes()[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            let end = end.ok_or_else(|| error("unterminated provider YAML string"))?;
            (&value[..end], &value[end..])
        } else {
            value.split_once(" #").map_or((value, ""), |(s, c)| {
                (s, &value[s.len()..s.len() + 2 + c.len()])
            })
        };
        let decoded = if scalar.starts_with('"') {
            serde_json::from_str::<String>(scalar)?
        } else if scalar.starts_with('\'') {
            scalar[1..scalar.len() - 1].replace("''", "'")
        } else {
            scalar.to_owned()
        };
        if scalar.starts_with(['{', '[', '&', '!', '*']) && mentions_root(&decoded, facts) {
            return Err(error("unsupported provider YAML flow or tagged address"));
        }
        let next = address(&decoded, facts, name);
        if next == decoded {
            out.push_str(line);
            continue;
        }
        let offset = line.len() - rest.len() + rest.len() - rest.trim_start().len();
        out.push_str(&line[..offset]);
        if scalar.starts_with('"') {
            out.push_str(&serde_json::to_string(&next)?);
        } else if scalar.starts_with('\'') {
            out.push('\'');
            out.push_str(&next.replace('\'', "''"));
            out.push('\'');
        } else {
            out.push_str(&next);
        }
        out.push_str(suffix);
        if line.ends_with('\n') {
            out.push('\n');
        }
    }
    Ok(out.into_bytes())
}

fn mentions_root(text: &str, facts: &CityFacts) -> bool {
    super::plan::source_roots(facts)
        .chain(facts.state.iter())
        .any(|root| {
            let root = root.to_string_lossy();
            text.match_indices(root.as_ref()).any(|(index, _)| {
                text[index + root.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| "/'\" ,}]\n\r".contains(c))
            })
        })
}

fn git(repository: &Path, args: &[&str]) -> io::Result<String> {
    let result = Command::new("git")
        .current_dir(repository)
        .args(args)
        .output()?;
    if !result.status.success() {
        return Err(error(format!(
            "git {} failed in {}: {}",
            args.join(" "),
            repository.display(),
            String::from_utf8_lossy(&result.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&result.stdout).trim().into())
}

/// Whether a step mutated its inputs or found its desired state already present.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Done,
    AlreadyDone,
}

/// Resume forward execution, including a step whose completion was not saved.
/// Outcomes follow journal order; callers can report each through `forward_step`.
pub fn forward(j: &mut Journal, path: &Path) -> io::Result<Vec<StepOutcome>> {
    (0..j.steps.len())
        .map(|index| forward_step(j, path, index))
        .collect()
}

pub fn forward_step(j: &mut Journal, path: &Path, index: usize) -> io::Result<StepOutcome> {
    let step = j
        .steps
        .get_mut(index)
        .ok_or_else(|| error("step index out of bounds"))?;
    if step.state == StepState::Complete {
        return Ok(StepOutcome::AlreadyDone);
    }
    if step.state == StepState::UndoStarted {
        return Err(error(
            "finish the interrupted inverse before moving forward",
        ));
    }
    let operation = step
        .operation
        .clone()
        .ok_or_else(|| error("step has no operation"))?;
    step.state = StepState::Started;
    j.save(path)?;
    let outcome = execute(&operation, false)?;
    j.steps[index].state = StepState::Complete;
    j.save(path)?;
    Ok(outcome)
}

/// Reverse completed or started operations in reverse order. Pending steps did
/// not mutate anything. Undo intent is durable before restoring their inputs.
/// Outcomes follow reverse journal order.
pub fn backward(j: &mut Journal, path: &Path) -> io::Result<Vec<StepOutcome>> {
    (0..j.steps.len())
        .rev()
        .map(|index| backward_step(j, path, index))
        .collect()
}

pub fn backward_step(j: &mut Journal, path: &Path, index: usize) -> io::Result<StepOutcome> {
    let step = j
        .steps
        .get_mut(index)
        .ok_or_else(|| error("step index out of bounds"))?;
    if matches!(step.state, StepState::Pending | StepState::Undone) {
        return Ok(StepOutcome::AlreadyDone);
    }
    let operation = step
        .operation
        .clone()
        .ok_or_else(|| error("step has no operation"))?;
    step.state = StepState::UndoStarted;
    j.save(path)?;
    let outcome = execute(&operation, true)?;
    j.steps[index].state = StepState::Undone;
    j.save(path)?;
    Ok(outcome)
}

/// A pruned worktree has neither side of its Git backlink pair. One missing
/// side is corruption and must retain the path in its diagnostic.
pub(super) fn worktree_gone(saved: &[SavedFile]) -> io::Result<bool> {
    let present = saved
        .iter()
        .map(|file| metadata(&file.path).map(|m| m.is_some()))
        .collect::<io::Result<Vec<_>>>()?;
    Ok(present.iter().all(|exists| !exists))
}

/// Check durable inverse inputs before a later rollback stops a healthy city.
pub(super) fn preflight_backward(j: &Journal) -> io::Result<()> {
    let mut known = BTreeSet::new();
    for step in &j.steps {
        if step.state != StepState::Complete {
            continue;
        }
        match &step.operation {
            Some(Operation::File { saved, after }) => {
                let current = saved_file(&saved.path, saved.path.clone())?;
                if current.bytes != *after || current.mode != saved.mode {
                    return Err(error(format!(
                        "rollback file drift: {}",
                        saved.path.display()
                    )));
                }
            }
            Some(Operation::RepairWorktree {
                worktree, saved, ..
            }) => {
                known.insert(worktree.clone());
                if !worktree_gone(saved)? {
                    for file in saved {
                        let current = saved_file(&file.path, file.path.clone())?;
                        let mut expected = String::from_utf8(file.bytes.clone()).map_err(|_| {
                            error(format!("invalid Git pointer: {}", file.path.display()))
                        })?;
                        for step in &j.steps {
                            if let Some(Operation::Rename { from, to, .. }) = &step.operation {
                                expected = expected.replace(
                                    from.to_string_lossy().as_ref(),
                                    to.to_string_lossy().as_ref(),
                                );
                            }
                        }
                        if current.bytes != expected.as_bytes() || current.mode != file.mode {
                            return Err(error(format!(
                                "rollback worktree pointer drift: {}",
                                file.path.display()
                            )));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    // New linked worktrees were not journaled. List them before any lifecycle
    // changes instead of moving them with dangling Git pointers.
    let root = j.new_path.join(".gc/worktrees");
    if root.is_dir() {
        for worktree in entries(&root)? {
            if worktree.join(".git").is_file() {
                let worktree = fs::canonicalize(worktree)?;
                let recorded = known
                    .iter()
                    .any(|p| fs::canonicalize(p).is_ok_and(|p| p == worktree));
                if !recorded {
                    return Err(error(format!(
                        "rollback has an unjournaled worktree; remove or relocate it before retrying: {}",
                        worktree.display()
                    )));
                }
            }
        }
    }
    Ok(())
}

fn execute(operation: &Operation, inverse: bool) -> io::Result<StepOutcome> {
    match operation {
        Operation::Notebook {
            path,
            before,
            after,
        } => super::notebook::execute(path, before, after, inverse),
        Operation::HarnessState {
            path,
            kind,
            mappings,
        } => super::harness::execute(path, kind, mappings, inverse),
        Operation::Rename {
            from,
            to,
            device,
            inode,
        } => {
            let (from, to) = if inverse { (to, from) } else { (from, to) };
            match (metadata(from)?, metadata(to)?) {
                (Some(meta), None) if meta.dev() == *device && meta.ino() == *inode => {
                    fs::rename(from, to).map(|()| StepOutcome::Done)
                }
                (None, Some(meta)) if meta.dev() == *device && meta.ino() == *inode => {
                    Ok(StepOutcome::AlreadyDone)
                }
                _ => Err(error(format!(
                    "rename state conflicts: {} -> {}",
                    from.display(),
                    to.display()
                ))),
            }
        }
        Operation::Directory {
            path,
            before,
            after,
        } => {
            let desired = if inverse { before } else { after };
            match (metadata(path)?, desired) {
                (None, None) => Ok(StepOutcome::AlreadyDone),
                (Some(meta), None) if meta.is_dir() => {
                    fs::remove_dir(path).map(|()| StepOutcome::Done)
                }
                (None, Some(mode)) => {
                    fs::create_dir(path)?;
                    fs::set_permissions(path, fs::Permissions::from_mode(*mode))
                        .map(|()| StepOutcome::Done)
                }
                (Some(meta), Some(mode)) if meta.is_dir() && entries(path)?.is_empty() => {
                    if meta.mode() & 0o7777 == *mode {
                        return Ok(StepOutcome::AlreadyDone);
                    }
                    fs::set_permissions(path, fs::Permissions::from_mode(*mode))
                        .map(|()| StepOutcome::Done)
                }
                _ => Err(error(format!(
                    "directory state conflicts: {}",
                    path.display()
                ))),
            }
        }
        Operation::Link {
            path,
            before,
            after,
        } => {
            let (expected, desired) = if inverse {
                (after, before)
            } else {
                (before, after)
            };
            let current = match metadata(path)? {
                None => None,
                Some(meta) if meta.file_type().is_symlink() => Some(fs::read_link(path)?),
                _ => return Err(error(format!("link is occupied: {}", path.display()))),
            };
            if &current == desired {
                return Ok(StepOutcome::AlreadyDone);
            }
            if current.is_some() && &current != expected {
                return Err(error(format!("link target changed: {}", path.display())));
            }
            if let Some(target) = desired {
                // Intent is durable before unlinking. An absent link is the
                // recoverable interval between unlink and creation, in either
                // direction; no unjournaled temporary link is left behind.
                if current.is_some() {
                    fs::remove_file(path)?;
                }
                symlink(target, path).map(|()| StepOutcome::Done)
            } else {
                fs::remove_file(path).map(|()| StepOutcome::Done)
            }
        }
        Operation::File { saved, after } => {
            let (expected, desired) = if inverse {
                (after, &saved.bytes)
            } else {
                (&saved.bytes, after)
            };
            let current = saved_file(&saved.path, saved.path.clone())?;
            if current.bytes == *desired && current.mode == saved.mode {
                return Ok(StepOutcome::AlreadyDone);
            }
            if current.bytes != *expected && current.bytes != *desired {
                return Err(error(format!(
                    "file changed since preparation: {}",
                    saved.path.display()
                )));
            }
            atomic_write(&saved.path, desired, saved.mode).map(|()| StepOutcome::Done)
        }
        Operation::RepairWorktree {
            repository,
            worktree,
            saved,
        } => {
            if inverse && worktree_gone(saved)? {
                return Ok(StepOutcome::AlreadyDone);
            }
            let before = saved
                .iter()
                .map(|file| saved_file(&file.path, file.path.clone()))
                .collect::<io::Result<Vec<_>>>()?;
            if inverse {
                let mut outcome = StepOutcome::AlreadyDone;
                for (file, current) in saved.iter().zip(&before) {
                    if current.bytes != file.bytes || current.mode != file.mode {
                        atomic_write(&file.path, &file.bytes, file.mode)?;
                        outcome = StepOutcome::Done;
                    }
                }
                Ok(outcome)
            } else {
                let output = Command::new("git")
                    .current_dir(repository)
                    .arg("worktree")
                    .arg("repair")
                    .arg(worktree)
                    .output()?;
                if output.status.success() {
                    for file in &before {
                        let current = saved_file(&file.path, file.path.clone())?;
                        if current.bytes != file.bytes || current.mode != file.mode {
                            return Ok(StepOutcome::Done);
                        }
                    }
                    Ok(StepOutcome::AlreadyDone)
                } else {
                    Err(error(format!(
                        "git worktree repair failed: {}",
                        String::from_utf8_lossy(&output.stderr).trim()
                    )))
                }
            }
        }
    }
}
