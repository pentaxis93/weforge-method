//! The IDs of a city's stores, which no public text names: a scope's prefix, a
//! dash and an issue's own part, for every scope of the city.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use regex::Regex;
use serde_json::Value;

use crate::process;

/// The scopes of a city, the city's own among them.
pub struct Scopes {
    /// Each scope's prefix and rig name.
    pub rigs: Vec<(String, String)>,
    ids: Regex,
}

impl Scopes {
    /// Every scope of `city`. An error means that no text can be judged.
    pub fn of(city: &Path, env: &HashMap<OsString, OsString>) -> Result<Scopes, String> {
        let listing = crate::rigs::listing_or(city, || {
            let args = ["--city".as_ref(), city.as_os_str()]
                .into_iter()
                .chain(["rig", "list", "--json"].map(OsStr::new))
                .map(OsString::from)
                .collect::<Vec<_>>();
            let here = std::env::current_dir().map_err(|error| error.to_string())?;
            let result = process::run(OsStr::new("gc"), &args, &here, env, &[])
                .map_err(|error| error.to_string())?;
            serde_json::from_str::<Value>(&result.stdout)
                .map_err(|error| format!("gc returned invalid JSON: {error}"))
        })?;
        let listed = listing["rigs"]
            .as_array()
            .filter(|rigs| !rigs.is_empty())
            .ok_or("rig list has no scopes")?;
        let mut rigs = Vec::new();
        for rig in listed {
            let field = |key: &str| {
                rig[key]
                    .as_str()
                    .filter(|value| !value.trim().is_empty())
                    .map(str::to_string)
                    .ok_or_else(|| format!("missing or invalid {key}"))
            };
            rigs.push((field("prefix")?, field("name")?));
        }
        let prefixes: Vec<_> = rigs
            .iter()
            .map(|(prefix, _)| regex::escape(prefix))
            .collect();
        // A typographic dash reads as the hyphen, and Radicle is sent one as
        // the hyphen.
        let ids = Regex::new(&format!(
            r"\b(?:{})[-\u{{2010}}-\u{{2013}}\u{{2212}}][a-z0-9]+(?:\.[0-9]+)*\b",
            prefixes.join("|")
        ))
        .map_err(|error| error.to_string())?;
        Ok(Scopes { rigs, ids })
    }

    /// Each ID `text` names, with its line.
    pub fn named_in(&self, text: &str) -> Vec<(usize, String)> {
        text.lines()
            .enumerate()
            .flat_map(|(index, line)| {
                self.ids
                    .find_iter(line)
                    .map(move |id| (index + 1, id.as_str().to_string()))
            })
            .collect()
    }
}
