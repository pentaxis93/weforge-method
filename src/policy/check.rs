//! The pack's `policy` check: what the table, the live configuration and the
//! routes fragment disagree on.
//!
//! Warnings are things to put right when convenient; failures are a city that
//! will not load or a configuration that runs against the table. The check
//! reads the city and changes nothing.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::capacity::Env;
use crate::capacity::routes;
use crate::capacity::table::{Class, Shape, Table};

use super::fragment::{self, Providers};
use super::program::{
    LACKS, orphaned_patches, parse_listing, read_city, rig_removed, unlisted, unlisted_runs,
};
use super::resolve::{self, city_provider};
use super::{TIERS, ambiguous_roles, matches_role};

/// The keys that name a model a session brings in beside its own: an advisor,
/// a fallback, a review model. A key is compared with its case and its
/// separators removed.
const SECOND_KEYS: [&str; 3] = ["advisormodel", "fallbackmodel", "reviewmodel"];

/// The variable that would make the subagent floor outrank the hook's choice.
const FORCE: &str = "CLAUDE_CODE_SUBAGENT_MODEL_FORCE";

/// What the check found, one line each, each beginning with its kind.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Findings {
    pub warnings: Vec<String>,
    pub failures: Vec<String>,
}

impl Findings {
    /// The exit code: 0 level, 1 a warning, 2 a failure.
    pub fn code(&self) -> i32 {
        if !self.failures.is_empty() {
            2
        } else if !self.warnings.is_empty() {
            1
        } else {
            0
        }
    }

    /// The report: a line counting each, then the findings, failures first,
    /// or `level` where there are none.
    pub fn report(&self) -> String {
        let mut text = format!(
            "warnings: {}, failures: {}\n",
            self.warnings.len(),
            self.failures.len()
        );
        if self.code() == 0 {
            text.push_str("level\n");
        }
        for line in self.failures.iter().chain(&self.warnings) {
            text.push_str(line);
            text.push('\n');
        }
        text
    }
}

/// Check the city against its table.
pub fn check(table: &Table, city: &Path, env: &Env) -> Findings {
    let mut found = Findings::default();
    if table.shape() == Shape::Groups {
        found.warnings.push(
            "no-policy: the city has no policy yet: capacity.toml is in today's shape".into(),
        );
        return found;
    }
    let dir = table.dir(city);
    let path = routes::fragment_path(city, &dir);
    match read_city(city, env) {
        Ok((config, listed)) => {
            listing_findings(table, city, &config, &listed, &path, &mut found);
            floor_findings(city, &config, &path, &mut found);
            for mismatch in fragment::mismatches(table, &config) {
                found.failures.push(format!("mismatch: {mismatch}"));
            }
            configuration_findings(table, &config, &mut found);
        }
        Err(error) if error.contains(LACKS) => found.failures.push(format!(
            "fragment-agent: gc cannot load the city, for the fragment names an agent \
             the configuration lacks, and so cannot find the pack's commands; mend it \
             with weforge-policy apply --city {}: {}",
            city.display(),
            first_line(&error)
        )),
        Err(error) => found.warnings.push(format!(
            "unchecked: gc cannot read the city, so the agents, the fragment's entries \
             and the configuration are not checked: {}",
            first_line(&error)
        )),
    }
    patch_findings(table, city, &path, &mut found);
    age_finding(city, &path, &mut found);
    found
}

/// A provider patch of the city's own files that the fragment would leave
/// with no provider, so that `apply` refuses to write it.
fn patch_findings(table: &Table, city: &Path, path: &Path, found: &mut Findings) {
    let Ok(declares) = resolve::city_declares(city, path) else {
        return;
    };
    for name in orphaned_patches(table, city, path, &declares).unwrap_or_default() {
        found.failures.push(format!(
            "provider-patch: the city's files patch provider {name}, which the fragment declares \
             only while capacity.toml names its models; apply refuses to write the fragment \
             until the table names them or the patch is removed"
        ));
    }
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or(text)
}

/// The agents of the listing and the fragment: those no kind lists, roles that
/// match no agent, entries naming an agent the listing lacks, and a fragment
/// that is not what `policy apply` would write.
fn listing_findings(
    table: &Table,
    city: &Path,
    config: &str,
    listed: &str,
    path: &Path,
    found: &mut Findings,
) {
    let listing = match parse_listing(listed) {
        Ok(listing) => listing,
        Err(error) => {
            found.warnings.push(format!("unchecked: {error}"));
            return;
        }
    };
    let names: BTreeSet<&str> = listing.iter().map(|name| rig_removed(name)).collect();
    let providers = city_provider(city)
        .ok()
        .and_then(|workspace| Providers::from_config(&workspace, config).ok());
    for name in names.iter().filter(|name| unlisted(table, name)) {
        found.warnings.push(format!(
            "unlisted: {name} {}",
            unlisted_runs(table, providers.as_ref(), name)
        ));
    }
    for (kind, entry) in &table.kinds {
        for role in &entry.roles {
            if !names.iter().any(|name| matches_role(role, name)) {
                found.warnings.push(format!(
                    "role: kind {kind} lists role {role}, which matches no listed agent"
                ));
            }
        }
    }
    let fragment = fs::read_to_string(path);
    if let Ok(text) = &fragment {
        for entry in fragment_agents(text) {
            if !names.iter().any(|name| matches_role(&entry, name)) {
                found.failures.push(format!(
                    "fragment-agent: {} names {entry}, which the agents' listing lacks",
                    path.display()
                ));
            }
        }
    }
    let ambiguous = ambiguous_roles(table, &listing);
    if !ambiguous.is_empty() {
        for ambiguity in &ambiguous {
            found.warnings.push(format!("ambiguous: {ambiguity}"));
        }
        return;
    }
    let rendered = rendered(table, city, config, &listing);
    match (fragment, rendered) {
        (Err(_), _) => found.warnings.push(format!(
            "fragment: {} does not exist; run weforge-policy apply",
            path.display()
        )),
        (Ok(_), Err(error)) => found.warnings.push(format!(
            "unchecked: the fragment cannot be compared with what policy apply would write: {error}"
        )),
        (Ok(text), Ok(rendered)) if text != rendered => found.warnings.push(format!(
            "fragment: {} is not what weforge-policy apply would write; run it",
            path.display()
        )),
        (Ok(_), Ok(_)) => {}
    }
}

/// What `policy apply` would write for this table, listing and configuration.
fn rendered(
    table: &Table,
    city: &Path,
    config: &str,
    listing: &[String],
) -> Result<String, String> {
    let state = routes::load(&table.dir(city))?;
    let workspace = city_provider(city)?;
    let providers = Providers::from_config(&workspace, config)?;
    fragment::render(table, &state, listing, &providers)
}

/// The names the fragment's `[[patches.agent]]` entries give.
fn fragment_agents(text: &str) -> Vec<String> {
    let Ok(parsed) = toml::from_str::<toml::Table>(text) else {
        return Vec::new();
    };
    parsed
        .get("patches")
        .and_then(|patches| patches.get("agent"))
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.get("name")?.as_str().map(str::to_owned))
        .collect()
}

/// Each provider the fragment declares whose floor the configuration does not
/// give: Gas City keeps a declaration of the same provider in `city.toml`, or
/// in a file merged before the fragment, and drops the fragment's
/// `option_defaults`, so an agent the fragment does not name starts on the
/// harness's defaults.
fn floor_findings(city: &Path, config: &str, path: &Path, found: &mut Findings) {
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    let declares = resolve::city_declares(city, path).unwrap_or_default();
    for gap in fragment::floor_gaps(&text, config) {
        let (name, (model, effort)) = (&gap.provider, &gap.given);
        found.failures.push(format!(
            "floor: {} gives provider {name} model {} and effort {}, and the configuration \
             gives it model {model} and effort {effort}, on which an agent the fragment does \
             not name starts: {}",
            path.display(),
            gap.floor.0,
            gap.floor.1,
            super::program::floor_cause(name, &declares),
        ));
    }
}

/// A fragment older than the table it was written from.
fn age_finding(city: &Path, path: &Path, found: &mut Findings) {
    let modified = |path: &Path| fs::metadata(path).and_then(|meta| meta.modified()).ok();
    if let (Some(fragment), Some(table)) = (modified(path), modified(&city.join("capacity.toml")))
        && fragment < table
    {
        found.warnings.push(format!(
            "fragment-old: {} is older than capacity.toml; run weforge-policy apply",
            path.display()
        ));
    }
}

/// The configuration: a second model above `second`'s tier, and the force
/// variable, wherever either is set.
fn configuration_findings(table: &Table, config: &str, found: &mut Findings) {
    let Ok(value) = serde_json::from_str::<Value>(config) else {
        return;
    };
    let Some(config) = value.get("config") else {
        return;
    };
    let second = table
        .policy
        .as_ref()
        .map_or("none", |policy| policy.second.as_str());
    let ceiling = TIERS
        .iter()
        .find_map(|&(class, name)| (name == second).then_some(class));
    let mut seen = Vec::new();
    walk(config, &mut String::new(), &mut seen);
    for (path, key, text) in seen {
        if key == FORCE {
            found
                .failures
                .push(format!("force: {FORCE} is set at {path}"));
        } else if let Some(id) = text {
            second_finding(table, second, ceiling, &path, &id, found);
        }
    }
}

fn second_finding(
    table: &Table,
    second: &str,
    ceiling: Option<Class>,
    path: &str,
    id: &str,
    found: &mut Findings,
) {
    let class = table.model_named(id).map(|model| model.class);
    let above = match (class, ceiling) {
        (_, None) => true,
        (None, Some(_)) => true,
        (Some(class), Some(ceiling)) => class > ceiling,
    };
    if above {
        let held = match class {
            Some(_) => "above".to_owned(),
            None => "which the table does not name, so not within".to_owned(),
        };
        found.failures.push(format!(
            "second-model: {path} names {id}, {held} second's tier ({second})"
        ));
    }
}

/// Every key with the force variable's name, and every second-model setting,
/// as `(path, key, model)`, where a setting is a key that names a second model
/// with a string value, a `key=value` argument, or a flag followed by its
/// model as the next argument.
fn walk(value: &Value, path: &mut String, seen: &mut Vec<(String, String, Option<String>)>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let length = path.len();
                if !path.is_empty() {
                    path.push('.');
                }
                path.push_str(key);
                if key == FORCE {
                    seen.push((path.clone(), key.clone(), None));
                } else if is_second_key(key)
                    && let Some(text) = child.as_str().filter(|text| !text.is_empty())
                {
                    seen.push((path.clone(), key.clone(), Some(text.to_owned())));
                } else {
                    walk(child, path, seen);
                }
                path.truncate(length);
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                let length = path.len();
                path.push_str(&format!("[{index}]"));
                let word = item.as_str();
                if let Some((key, text)) = word.and_then(|item| item.split_once('='))
                    && is_second_key(key)
                    && !unquoted(text).is_empty()
                {
                    seen.push((
                        path.clone(),
                        key.to_owned(),
                        Some(unquoted(text).to_owned()),
                    ));
                } else if let Some(key) = word.filter(|word| is_second_key(word))
                    && let Some(text) = items
                        .get(index + 1)
                        .and_then(Value::as_str)
                        .map(unquoted)
                        .filter(|text| !text.is_empty())
                {
                    // The two-word form: `--fallback-model <model>`.
                    seen.push((path.clone(), key.to_owned(), Some(text.to_owned())));
                } else {
                    walk(item, path, seen);
                }
                path.truncate(length);
            }
        }
        _ => {}
    }
}

/// A value without one pair of surrounding quotes, as `-c key="value"` gives it.
fn unquoted(text: &str) -> &str {
    ["\"", "'"]
        .iter()
        .find_map(|quote| text.strip_prefix(quote)?.strip_suffix(quote))
        .unwrap_or(text)
}

fn is_second_key(key: &str) -> bool {
    let plain: String = key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    SECOND_KEYS.contains(&plain.as_str())
}
