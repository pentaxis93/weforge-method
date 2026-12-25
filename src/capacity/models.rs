//! Read-only model currency checks. Child output and parse errors stay private.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::Env;
use super::readers::{Failure, claude_get_within};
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
    let mut newer_lines = Vec::new();
    let mut unknown = Vec::new();
    let mut stale = Vec::new();
    let mut unreadable = Vec::new();
    let mut readable = 0;
    for (provider, list) in newer(table, env, None) {
        match list {
            Ok(list) => {
                readable += 1;
                newer_lines.extend(list.newer.iter().map(|found| {
                    format!(
                        "newer: {provider} {} {} than {}",
                        found.family, found.newer_id, found.current_id
                    )
                }));
                if let Some(fetched) = list.fetched
                    && now.since(fetched) > 14 * 86_400
                {
                    stale.push(format!(
                        "stale: {provider}'s model list was fetched {fetched}"
                    ));
                }
            }
            Err(kind) => unreadable.push(format!("unreadable: {provider} {kind}")),
        }
    }
    match configuration(table, city, env) {
        Ok(lines) => {
            readable += 1;
            unknown.extend(lines);
        }
        Err(kind) => unreadable.push(format!("unreadable: config {kind}")),
    }
    newer_lines.sort();
    unknown.sort();
    println!(
        "{} newer, {} unknown, {} stale, {} unreadable",
        newer_lines.len(),
        unknown.len(),
        stale.len(),
        unreadable.len()
    );
    let warning = !newer_lines.is_empty()
        || !unknown.is_empty()
        || !stale.is_empty()
        || !unreadable.is_empty();
    for line in newer_lines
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

/// A newer release of a line the table names.
pub(crate) struct Newer {
    pub(crate) family: String,
    pub(crate) newer_id: String,
    pub(crate) current_id: String,
}

/// What one provider's model list holds against the table.
pub(crate) struct List {
    pub(crate) newer: Vec<Newer>,
    /// When the list was fetched, where it is a copy kept on disk.
    fetched: Option<Utc>,
}

/// Read the model list of each provider the table names, giving up at `until`
/// where there is one. It reads no configuration of the city's.
pub(crate) fn newer(
    table: &Table,
    env: &Env,
    until: Option<Instant>,
) -> Vec<(&'static str, Result<List, Failure>)> {
    let mut lists = Vec::new();
    if table.providers.contains_key("claude") {
        let list = claude_get_within("/v1/models?limit=100", env, until)
            .and_then(|(_, body)| claude_models(table, &body));
        lists.push(("claude", list));
    }
    if table.providers.contains_key("codex") {
        lists.push(("codex", codex_models(table, env)));
    }
    lists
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

fn claude_models(table: &Table, body: &str) -> Result<List, Failure> {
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
    let mut newer = Vec::new();
    for providers in table.classes.values() {
        if let Some(model) = providers.get("claude")
            && let Some(family) = claude_family(&model.id)
            && let Some((created, id)) = newest.get(family)
            && !same_model(id, &model.id)
            && created_by_id
                .get(base_id(&model.id))
                .is_none_or(|current| created > current)
        {
            newer.push(Newer {
                family: family.to_owned(),
                newer_id: (*id).to_owned(),
                current_id: model.id.clone(),
            });
        }
    }
    Ok(List {
        newer,
        fetched: None,
    })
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

fn codex_models(table: &Table, env: &Env) -> Result<List, Failure> {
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
    let mut newer = Vec::new();
    for providers in table.classes.values() {
        if let Some(model) = providers.get("codex")
            && let Some((family, version)) = codex_family(&model.id)
            && let Some((latest, id)) = newest.get(family)
            && latest > &version
        {
            newer.push(Newer {
                family: family.to_owned(),
                newer_id: (*id).to_owned(),
                current_id: model.id.clone(),
            });
        }
    }
    Ok(List {
        newer,
        fetched: Some(fetched),
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// No command shows the bound: the watch's runs end well inside theirs.
    #[test]
    fn no_list_is_asked_for_once_the_caller_s_deadline_has_passed() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("capacity.toml"),
            r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
meters = { "claude:Fable" = { within = "claude", use = "design" } }
brainstorm_cost = 2
[policy]
speed = "standard"
second = "none"
[providers.claude]
reader = "claude-oauth-usage"
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
"#,
        )
        .unwrap();
        fs::create_dir(dir.path().join(".claude")).unwrap();
        fs::write(
            dir.path().join(".claude/.credentials.json"),
            r#"{"claudeAiOauth": {"accessToken": "made-up-for-tests"}}"#,
        )
        .unwrap();
        let table = super::super::table::load(dir.path()).unwrap();
        // An empty `PATH`, so that a read that did start would find no program.
        let env = Env::from([
            ("HOME".into(), dir.path().into()),
            ("PATH".into(), "".into()),
        ]);
        let lists = newer(&table, &env, Some(Instant::now()));
        assert!(matches!(lists[..], [("claude", Err(Failure::Timeout))]));
    }
}
