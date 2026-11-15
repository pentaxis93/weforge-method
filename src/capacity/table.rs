//! The city's models, roles and persistence settings.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Model classes in ascending capacity order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Lightweight,
    Middleweight,
    Heavyweight,
    Premium,
}

#[derive(Debug, Deserialize)]
pub struct Provider {
    pub reader: String,
}

#[derive(Debug, Deserialize)]
pub struct ModelName {
    pub id: String,
    pub name: String,
}

/// A model resolved to its provider and class in the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub class: Class,
}

#[derive(Debug, Deserialize)]
pub struct Group {
    pub roles: Vec<String>,
    pub min: Class,
    pub max: Class,
    pub formula: String,
    pub default: String,
    pub standing: Vec<String>,
    pub effort: BTreeMap<String, String>,
}

/// The city's table. A key the program does not read, such as the `builds`
/// count a table kept before the card read the machine, is ignored.
#[derive(Debug, Deserialize)]
pub struct Table {
    pub dir: PathBuf,
    pub target: u32,
    pub ahead: u32,
    pub behind: u32,
    pub stale_hours: u64,
    pub mayor_provider: String,
    pub gated: String,
    pub brainstorm_cost: u32,
    pub providers: BTreeMap<String, Provider>,
    pub classes: BTreeMap<Class, BTreeMap<String, ModelName>>,
    pub groups: BTreeMap<String, Group>,
}

/// Read the table at the city's root.
pub fn load(city: &Path) -> Result<Table, String> {
    let path = city.join("capacity.toml");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let table: Table = toml::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
    for (name, provider) in &table.providers {
        if !matches!(
            provider.reader.as_str(),
            "claude-oauth-usage" | "codex-session-files" | "none"
        ) {
            return Err(format!(
                "unknown reader for provider {name}: {}",
                provider.reader
            ));
        }
    }
    for (name, group) in &table.groups {
        if group.min > group.max {
            return Err(format!("group {name} has a reversed class range"));
        }
        for id in std::iter::once(&group.default).chain(&group.standing) {
            let model = table
                .model(id)
                .ok_or_else(|| format!("group {name} names unknown model {id}"))?;
            if model.class < group.min || model.class > group.max {
                return Err(format!(
                    "group {name} model {id} is outside its class range"
                ));
            }
        }
    }
    Ok(table)
}

impl Table {
    /// Resolve persistence against the city, preserving absolute paths.
    pub fn dir(&self, city: &Path) -> PathBuf {
        city.join(&self.dir)
    }

    pub fn model(&self, id: &str) -> Option<Model> {
        self.classes.iter().find_map(|(&class, providers)| {
            providers.iter().find_map(|(provider, model)| {
                (model.id == id).then(|| Model {
                    id: model.id.clone(),
                    name: model.name.clone(),
                    provider: provider.clone(),
                    class,
                })
            })
        })
    }

    pub fn group_of_role(&self, role: &str) -> Option<&str> {
        self.groups.iter().find_map(|(name, group)| {
            group
                .roles
                .iter()
                .any(|value| value == role)
                .then_some(name.as_str())
        })
    }
}
