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

/// A meter that is part of another meter's capacity, not capacity beside it,
/// with the one use the city puts it to.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Within {
    pub within: String,
    #[serde(rename = "use")]
    pub purpose: Option<String>,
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
    pub brainstorm_cost: u32,
    /// The retired `gated` key, read only to carry an older table.
    #[serde(default)]
    gated: Option<String>,
    /// Meters declared part of another, by meter name.
    #[serde(default)]
    pub meters: BTreeMap<String, Within>,
    /// What the table's reading asks the city to change; nothing is refused.
    #[serde(skip)]
    pub warnings: Vec<String>,
    pub providers: BTreeMap<String, Provider>,
    pub classes: BTreeMap<Class, BTreeMap<String, ModelName>>,
    pub groups: BTreeMap<String, Group>,
}

/// Read the table at the city's root.
pub fn load(city: &Path) -> Result<Table, String> {
    let path = city.join("capacity.toml");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut table: Table = toml::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
    // A table written before meters could be declared within another names
    // its one such meter `gated`. A scoped meter of a provider in the table is
    // read as within that provider's meter, with no use, so that the meter and
    // card keep working until the city rewrites it; any other is dropped.
    if let Some(meter) = table.gated.take() {
        let provider = provider_of(&meter).to_owned();
        if meter.contains(':') && table.providers.contains_key(&provider) {
            table.warnings.push(format!(
                "{} names `gated`, which is retired: replace it with a \
                 [meters.\"{meter}\"] table holding within = \"{provider}\" \
                 and use = \"<its use>\"",
                path.display()
            ));
            table.meters.entry(meter).or_insert(Within {
                within: provider,
                purpose: None,
            });
        } else {
            table.warnings.push(format!(
                "{} names `gated`, which is retired and is not read: remove it",
                path.display()
            ));
        }
    }
    for (meter, part) in &table.meters {
        if !table.providers.contains_key(provider_of(&part.within)) {
            return Err(format!(
                "meter {meter} is within {}, a meter of no provider in the table",
                part.within
            ));
        }
        if provider_of(meter) != provider_of(&part.within) {
            return Err(format!(
                "meter {meter} is within {}, another provider's meter",
                part.within
            ));
        }
        if table.meters.contains_key(&part.within) {
            return Err(format!(
                "meter {meter} is within {}, which is itself declared within a meter",
                part.within
            ));
        }
    }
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

/// A meter's provider: its name before the first `:`, or the whole name.
pub fn provider_of(meter: &str) -> &str {
    meter
        .split_once(':')
        .map_or(meter, |(provider, _)| provider)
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
