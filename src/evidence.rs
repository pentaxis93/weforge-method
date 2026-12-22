//! Read-only evidence gate: no word naming an ID of any city scope may remain,
//! and, given the delivery tree, no relative link that the tree cannot resolve.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::Value;

use crate::{process, state};

type Env = HashMap<OsString, OsString>;

/// Exactly one input is selected by the CLI.
pub enum Input {
    /// Check this file directly.
    File(PathBuf),
    /// Read this iteration's helper root and its recorded evidence path.
    Bead(String),
}

/// Check the input using an explicit city, or GC_CITY; return the CLI status.
/// With a delivery tree, each relative link must resolve from its
/// `docs/evidence/`, where publish commits the evidence.
pub fn run(input: Input, city: Option<PathBuf>, tree: Option<PathBuf>, env: &Env) -> i32 {
    match check(input, city, tree.as_deref(), env) {
        Ok(matches) => {
            for (line, found) in &matches {
                println!("{line}: {found}");
            }
            i32::from(!matches.is_empty())
        }
        Err(message) => {
            eprintln!("evidence-check: {message}");
            2
        }
    }
}

fn check(
    input: Input,
    city: Option<PathBuf>,
    tree: Option<&Path>,
    env: &Env,
) -> Result<Vec<(usize, String)>, String> {
    let city = city
        .filter(|city| !city.as_os_str().is_empty())
        .or_else(|| {
            env.get(OsStr::new("GC_CITY"))
                .filter(|city| !city.is_empty())
                .map(PathBuf::from)
        })
        .ok_or("the city is unknown: set GC_CITY or pass --city")?;
    let gc = Gc { city, env };
    let listing = crate::rigs::listing_or(&gc.city, || gc.json(&["rig", "list", "--json"]))?;
    let rigs = listing
        .get("rigs")
        .and_then(Value::as_array)
        .filter(|rigs| !rigs.is_empty())
        .ok_or("rig list has no scopes")?;
    let mut scopes = Vec::new();
    for rig in rigs {
        let prefix = required(rig, "prefix")?;
        let name = required(rig, "name")?;
        scopes.push((prefix, name));
    }
    let file = match input {
        Input::File(file) => file,
        Input::Bead(step) => {
            let step = gc.show(&step, &scopes)?;
            let root_id = required(&step["metadata"], "gc.root_bead_id")?;
            let root = gc.show(root_id, &scopes)?;
            let file = PathBuf::from(required(
                &root["metadata"],
                "weforge.publish.evidence_path",
            )?);
            in_evidence_root(&gc.city, &file)?;
            file
        }
    };
    let text = fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;
    let prefixes: Vec<_> = scopes
        .iter()
        .map(|(prefix, _)| regex::escape(prefix))
        .collect();
    let ids = Regex::new(&format!(
        r"\b(?:{})-[a-z0-9]+(?:\.[0-9]+)*\b",
        prefixes.join("|")
    ))
    .map_err(|error| error.to_string())?;
    let mut found: Vec<_> = text
        .lines()
        .enumerate()
        .flat_map(|(index, line)| {
            ids.find_iter(line)
                .map(move |id| (index + 1, id.as_str().to_string()))
        })
        .collect();
    if let Some(tree) = tree {
        if !tree.is_dir() {
            return Err(format!(
                "the delivery tree is not a directory: {}",
                tree.display()
            ));
        }
        found.extend(
            links(&text)
                .into_iter()
                .filter(|(_, target)| !resolves(tree, target))
                .map(|(line, target)| (line, format!("missing {target}"))),
        );
    }
    Ok(found)
}

/// Each Markdown link's line and target, leaving out fences and code spans,
/// as weforge-commons' own link check reads them.
fn links(text: &str) -> Vec<(usize, String)> {
    let fence = Regex::new(r"(?ms)^```.*?^```|^~~~.*?^~~~").expect("fence pattern");
    let code = Regex::new(r"`[^`\n]*`").expect("code pattern");
    let link = Regex::new(r"\[([^\]\n]+)\]\(([^)\s]+)\)").expect("link pattern");
    // A fence keeps its line breaks, so every later link keeps its line.
    let unfenced = fence.replace_all(text, |fenced: &regex::Captures| {
        "\n".repeat(fenced[0].matches('\n').count())
    });
    unfenced
        .lines()
        .enumerate()
        .flat_map(|(index, line)| {
            let uncoded = code.replace_all(line, "code");
            link.captures_iter(&uncoded)
                .map(|found| (index + 1, found[2].to_string()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A URL, an anchor or a mail address needs no file; any other target must
/// name a file of the tree, read from its `docs/evidence/`, which need not
/// exist yet, and never climbing out of the tree.
fn resolves(tree: &Path, target: &str) -> bool {
    if target.contains("://") || target.starts_with('#') || target.starts_with("mailto:") {
        return true;
    }
    let file = target.split_once('#').map_or(target, |(file, _)| file);
    let mut parts = vec!["docs", "evidence"];
    for part in file.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return false;
                }
            }
            part => parts.push(part),
        }
    }
    parts
        .iter()
        .fold(tree.to_path_buf(), |path, part| path.join(part))
        .exists()
}

/// The recorded evidence must lie under the city's evidence directory, where
/// publish writes it, so that no build's own tree holds it or takes it into a
/// commit. The city itself may be a checkout, so the place is what is judged.
fn in_evidence_root(city: &Path, file: &Path) -> Result<(), String> {
    let place = state::evidence_root(city);
    let refusal = || {
        format!(
            "weforge.publish.evidence_path must be an absolute path under {}/: {}",
            place.display(),
            file.display()
        )
    };
    if !file.is_absolute() {
        return Err(refusal());
    }
    // Resolve links on both sides, so that a path is judged where its file
    // actually lands.
    let resolved =
        fs::canonicalize(file).map_err(|error| format!("{}: {error}", file.display()))?;
    match fs::canonicalize(&place) {
        Ok(root) if resolved.starts_with(&root) => Ok(()),
        _ => Err(refusal()),
    }
}

/// Require a nonempty string, keeping the missing key in the diagnostic.
fn required<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("missing or invalid {key}"))
}

struct Gc<'a> {
    city: PathBuf,
    env: &'a Env,
}

impl Gc<'_> {
    fn json(&self, rest: &[&str]) -> Result<Value, String> {
        let mut args = vec![OsString::from("--city"), self.city.clone().into_os_string()];
        args.extend(rest.iter().map(OsString::from));
        let here = std::env::current_dir().map_err(|error| error.to_string())?;
        let result = process::run(OsStr::new("gc"), &args, &here, self.env, &[])
            .map_err(|error| error.to_string())?;
        serde_json::from_str(&result.stdout)
            .map_err(|error| format!("gc returned invalid JSON: {error}"))
    }

    fn show(&self, id: &str, scopes: &[(&str, &str)]) -> Result<Value, String> {
        let prefix = id.split('-').next().unwrap_or(id);
        let rigs: Vec<_> = scopes
            .iter()
            .filter(|(p, _)| *p == prefix)
            .map(|(_, rig)| *rig)
            .collect();
        let rig = match rigs[..] {
            [rig] => rig,
            [] => return Err(format!("no rig has the prefix {prefix}")),
            _ => return Err(format!("several rigs have the prefix {prefix}")),
        };
        match self.json(&["bd", "--rig", rig, "show", id, "--json"])? {
            Value::Array(mut beads) if beads.len() == 1 => Ok(beads.remove(0)),
            bead @ Value::Object(_) => Ok(bead),
            _ => Err("bead response must hold exactly one bead".into()),
        }
    }
}
