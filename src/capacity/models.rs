//! Read-only model currency checks. Child output and parse errors stay private.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use super::Env;
use super::readers::{Failure, claude_get};
use super::table::{Table, base_id, same_model};
use crate::clock::Utc;
use crate::process::run_bounded;

/// Check each input independently and print safe findings after all reads.
/// A readable configuration alone still permits a partial warning report.
pub fn run(table: &Table, city: &Path, env: &Env) -> i32 {
    let now = match Utc::now(env) {
        Ok(now) => now,
        Err(_) => {
            println!("0 newer, 0 unknown, 0 stale, 1 unreadable\nunreadable: clock shape");
            return 2;
        }
    };
    let mut newer = Vec::new();
    let mut unknown = Vec::new();
    let mut stale = Vec::new();
    let mut unreadable = Vec::new();
    let mut readable = 0;
    if table.providers.contains_key("claude") {
        match claude_get("/v1/models?limit=100", env)
            .and_then(|(_, body)| claude_models(table, &body))
        {
            Ok(lines) => {
                readable += 1;
                newer.extend(lines);
            }
            Err(kind) => unreadable.push(format!("unreadable: claude {kind}")),
        }
    }
    if table.providers.contains_key("codex") {
        match codex_models(table, env) {
            Ok((lines, fetched)) => {
                readable += 1;
                newer.extend(lines);
                if now.since(fetched) > 14 * 86_400 {
                    stale.push(format!("stale: codex's model list was fetched {fetched}"));
                }
            }
            Err(kind) => unreadable.push(format!("unreadable: codex {kind}")),
        }
    }
    match configuration(table, city, env) {
        Ok(lines) => {
            readable += 1;
            unknown.extend(lines);
        }
        Err(kind) => unreadable.push(format!("unreadable: config {kind}")),
    }
    newer.sort();
    unknown.sort();
    println!(
        "{} newer, {} unknown, {} stale, {} unreadable",
        newer.len(),
        unknown.len(),
        stale.len(),
        unreadable.len()
    );
    let warning =
        !newer.is_empty() || !unknown.is_empty() || !stale.is_empty() || !unreadable.is_empty();
    for line in newer
        .iter()
        .chain(&unknown)
        .chain(&stale)
        .chain(&unreadable)
    {
        println!("{line}");
    }
    if !warning {
        println!("level");
    }
    if readable == 0 { 2 } else { i32::from(warning) }
}

fn timestamp(text: &str) -> Result<Utc, Failure> {
    let normalized = text.strip_suffix("+00:00").map(|s| format!("{s}Z"));
    Utc::parse(normalized.as_deref().unwrap_or(text)).map_err(|_| Failure::Shape)
}

/// The model line an id belongs to, which every release of the line shares:
/// its provider and the family the id names. An id no family is read from is
/// a line of its own, in either long-window form.
pub(crate) fn line_key(provider: &str, id: &str) -> String {
    let family = match provider {
        "claude" => claude_family(id),
        "codex" => codex_family(id).map(|(family, _)| family),
        _ => None,
    };
    format!("{provider}:{}", family.unwrap_or_else(|| base_id(id)))
}

pub(crate) fn claude_family(id: &str) -> Option<&str> {
    let (family, suffix) = id.strip_prefix("claude-")?.split_once('-')?;
    (!family.is_empty()
        && family.bytes().all(|c| c.is_ascii_lowercase())
        && !suffix.is_empty()
        && !suffix.chars().any(|c| c.is_control() || c.is_whitespace()))
    .then_some(family)
}

fn claude_models(table: &Table, body: &str) -> Result<Vec<String>, Failure> {
    let data: Value = serde_json::from_str(body).map_err(|_| Failure::Shape)?;
    let rows = data["data"].as_array().ok_or(Failure::Shape)?;
    let mut newest: BTreeMap<&str, (Utc, &str)> = BTreeMap::new();
    let mut created_by_id = BTreeMap::new();
    for row in rows {
        let id = row["id"].as_str().ok_or(Failure::Shape)?;
        let Some(family) = claude_family(id) else {
            continue;
        };
        let created = timestamp(row["created_at"].as_str().ok_or(Failure::Shape)?)?;
        created_by_id.insert(id, created);
        let candidate = (created, id);
        if newest.get(family).is_none_or(|old| candidate > *old) {
            newest.insert(family, candidate);
        }
    }
    let mut lines = Vec::new();
    for providers in table.classes.values() {
        if let Some(model) = providers.get("claude")
            && let Some(family) = claude_family(&model.id)
            && let Some((created, id)) = newest.get(family)
            && !same_model(id, &model.id)
            && created_by_id
                .get(base_id(&model.id))
                .is_none_or(|current| created > current)
        {
            lines.push(format!("newer: claude {family} {id} than {}", model.id));
        }
    }
    Ok(lines)
}

/// A version's trailing zero components do not make it newer (6 == 6.0).
pub(crate) fn codex_family(id: &str) -> Option<(&str, Vec<u64>)> {
    let (version, family) = id.strip_prefix("gpt-")?.split_once('-')?;
    if family.is_empty() || !family.bytes().all(|c| c.is_ascii_lowercase() || c == b'-') {
        return None;
    }
    let mut version: Vec<u64> = version
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    while version.last() == Some(&0) {
        version.pop();
    }
    Some((family, version))
}

fn codex_models(table: &Table, env: &Env) -> Result<(Vec<String>, Utc), Failure> {
    let root = env
        .get(OsStr::new("CODEX_HOME"))
        .map(PathBuf::from)
        .or_else(|| {
            env.get(OsStr::new("HOME"))
                .map(|p| PathBuf::from(p).join(".codex"))
        })
        .ok_or(Failure::Unreachable)?;
    let text =
        fs::read_to_string(root.join("models_cache.json")).map_err(|_| Failure::Unreachable)?;
    let data: Value = serde_json::from_str(&text).map_err(|_| Failure::Shape)?;
    let fetched = timestamp(data["fetched_at"].as_str().ok_or(Failure::Shape)?)?;
    let mut newest: BTreeMap<&str, (Vec<u64>, &str)> = BTreeMap::new();
    for row in data["models"].as_array().ok_or(Failure::Shape)? {
        let visibility = row["visibility"].as_str().ok_or(Failure::Shape)?;
        if visibility != "list" {
            continue;
        }
        let id = row["slug"].as_str().ok_or(Failure::Shape)?;
        let Some((family, version)) = codex_family(id) else {
            continue;
        };
        let candidate = (version, id);
        if newest.get(family).is_none_or(|old| candidate > *old) {
            newest.insert(family, candidate);
        }
    }
    let mut lines = Vec::new();
    for providers in table.classes.values() {
        if let Some(model) = providers.get("codex")
            && let Some((family, version)) = codex_family(&model.id)
            && let Some((latest, id)) = newest.get(family)
            && latest > &version
        {
            lines.push(format!("newer: codex {family} {id} than {}", model.id));
        }
    }
    Ok((lines, fetched))
}

fn configuration(table: &Table, city: &Path, env: &Env) -> Result<Vec<String>, Failure> {
    let args: Vec<OsString> = vec![
        "--city".into(),
        city.as_os_str().into(),
        "config".into(),
        "show".into(),
    ];
    let output = run_bounded(
        OsStr::new("gc"),
        &args,
        city,
        env,
        &[],
        None,
        Duration::from_secs(35),
    )
    .map_err(|_| Failure::Unreachable)?;
    let config: toml::Value = toml::from_str(&output.stdout).map_err(|_| Failure::Shape)?;
    let root = config.as_table().ok_or(Failure::Shape)?;
    if !["agent", "providers", "rigs"]
        .iter()
        .any(|key| root.contains_key(*key))
    {
        return Err(Failure::Shape);
    }
    let mut lines = Vec::new();
    inspect_defaults(&config, "config", table, &mut lines)?;
    Ok(lines)
}

/// Resolved config nests agents in rigs and provider defaults under providers.
/// Walk those tables without depending on the set of roles in the pack.
fn inspect_defaults(
    value: &toml::Value,
    label: &str,
    table: &Table,
    lines: &mut Vec<String>,
) -> Result<(), Failure> {
    match value {
        toml::Value::Table(fields) => {
            let label = fields
                .get("name")
                .and_then(toml::Value::as_str)
                .unwrap_or(label);
            if let Some(defaults) = fields.get("option_defaults") {
                let defaults = defaults.as_table().ok_or(Failure::Shape)?;
                if let Some(model) = defaults.get("model") {
                    let model = model.as_str().ok_or(Failure::Shape)?;
                    if label.chars().any(char::is_control) || model.chars().any(char::is_control) {
                        return Err(Failure::Shape);
                    }
                    if table.model_named(model).is_none() {
                        lines.push(format!(
                            "unknown: {label} runs {model}, which the table does not hold"
                        ));
                    }
                }
            }
            for (key, child) in fields {
                if key != "option_defaults" {
                    inspect_defaults(child, key, table, lines)?;
                }
            }
        }
        toml::Value::Array(items) => {
            for item in items {
                inspect_defaults(item, label, table, lines)?;
            }
        }
        _ => {}
    }
    Ok(())
}
