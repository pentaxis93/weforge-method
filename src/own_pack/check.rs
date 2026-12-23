//! Diagnose prompt failures without printing a person's template text.

use super::Env;
use crate::{capacity, process};
use regex::Regex;
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

const SLOTS: [&str; 4] = [
    "mayor-charter",
    "strategy-tool",
    "city-facts",
    "weforge-methodology",
];

/// A value only a start sets, read inside a template's action.
static START_VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{[^}]*?\.(WorkDir|Branch)\b").unwrap());

struct Pack {
    binding: String,
    path: PathBuf,
    factory: bool,
}

struct Fragment {
    path: PathBuf,
    pack: usize,
    names: BTreeSet<String>,
    /// The values it reads that only a start sets.
    start_values: BTreeSet<String>,
}

pub(super) fn run(city: Option<&Path>, env: &Env) -> i32 {
    match check(city, env) {
        Ok((code, lines)) => {
            for line in lines {
                println!("{line}");
            }
            code
        }
        Err(message) => {
            println!("mayor-prompt: {message}");
            2
        }
    }
}

fn check(city: Option<&Path>, env: &Env) -> Result<(i32, Vec<String>), String> {
    let city = capacity::city(city, env)?;
    let city = if city.is_absolute() {
        normalize(&city)
    } else {
        normalize(
            &std::env::current_dir()
                .map_err(|_| "cannot read current directory")?
                .join(city),
        )
    };
    let allowed: Vec<i32> = (1..=255).collect();
    let output = process::run_bounded(
        "gc".as_ref(),
        &[
            "--city".into(),
            city.as_os_str().to_owned(),
            "prime".into(),
            "--strict".into(),
            "mayor".into(),
        ],
        &city,
        env,
        &allowed,
        None,
        Duration::from_secs(20),
    )
    .map_err(|_| "gc prime could not run or finish".to_owned())?;
    // stdout can be the complete private prompt, including on a failed render.
    // Keep stderr separate even for nonzero exits.
    if output.status != 0 {
        let first = output.stderr.lines().next().unwrap_or("no diagnostic");
        // A template diagnostic can contain source after its quoted file name.
        // Preserve the first line's location, withholding that diagnostic tail.
        let first = if first.starts_with("gc: shared template \"")
            || first.starts_with("gc: prompt template \"")
            || first.starts_with("gc: inject_fragment \"")
        {
            first
                .split_once("\":")
                .map(|(head, _)| &first[..head.len() + 1])
                .unwrap_or("template diagnostic")
        } else {
            first
        };
        return Ok((2, vec![format!("gc prime failed: {first}")]));
    }
    // A suspended city or Mayor renders nothing and exits 0.
    if output.stdout.trim().is_empty() {
        return Ok((
            2,
            vec!["gc prime rendered no prompt, as for a suspended city or Mayor: the check is incomplete".into()],
        ));
    }

    let mut packs = Vec::new();
    let mut remote = BTreeSet::new();
    imports(
        &city,
        "city",
        &city,
        &mut BTreeSet::new(),
        &mut packs,
        &mut remote,
    )?;
    let mut fragments = Vec::new();
    let definitions = Regex::new(r#"\{\{-?\s*(?:define|block)\s+"([^"]+)""#).unwrap();
    let comments = Regex::new(r"(?s)\{\{-?\s*/\*.*?\*/\s*-?\}\}").unwrap();
    for (index, pack) in packs.iter().enumerate() {
        for dir in ["prompts/shared", "template-fragments"] {
            scan(
                &pack.path.join(dir),
                index,
                &definitions,
                &comments,
                &mut fragments,
            )?;
        }
        let source = mayor_prompt(pack, &city)?;
        let source_pack = pack_for(&source, &packs);
        if let Some(parent) = source.parent() {
            for dir in ["shared", "template-fragments"] {
                scan(
                    &parent.join(dir),
                    source_pack,
                    &definitions,
                    &comments,
                    &mut fragments,
                )?;
            }
        }
    }
    let shared = Regex::new(r#"^gc: shared template "([^"]+)""#).unwrap();
    let prompt = Regex::new(r#"^gc: prompt template "([^"]+)""#).unwrap();
    let executing = Regex::new(r#"executing "([^"]+)""#).unwrap();
    let appended =
        Regex::new(r#"^gc: inject_fragment "((?:[^"\\]|\\.)*)": (template not found$)?"#).unwrap();
    // A configured prompt can live outside agents/mayor/. Its diagnostic gives
    // the actual path; scan those siblings too before resolving file names.
    for line in output.stderr.lines() {
        if let Some(captures) = prompt.captures(line) {
            let path = normalize(&city.join(&captures[1]));
            let index = pack_for(&path, &packs);
            if let Some(parent) = path.parent() {
                for dir in ["shared", "template-fragments"] {
                    scan(
                        &parent.join(dir),
                        index,
                        &definitions,
                        &comments,
                        &mut fragments,
                    )?;
                }
            }
        }
    }

    let defining = |name: &str| {
        let bindings: BTreeSet<_> = fragments
            .iter()
            .filter(|fragment| fragment.names.contains(name))
            .map(|fragment| packs[fragment.pack].binding.as_str())
            .collect();
        bindings.into_iter().collect::<Vec<_>>().join(", ")
    };
    let mut errors = Vec::new();
    for line in output.stderr.lines() {
        if let Some(captures) = appended.captures(line) {
            // Gas City leaves such a fragment out and renders the rest.
            let name = &captures[1];
            errors.push(if captures.get(2).is_some() {
                format!("appended fragment not found: {name}")
            } else {
                format!("appended fragment failed: {name} ({})", defining(name))
            });
        } else if let Some(captures) = shared.captures(line) {
            let file = &captures[1];
            let bindings: BTreeSet<_> = fragments
                .iter()
                .filter(|fragment| fragment.path.file_name().is_some_and(|name| name == file))
                .map(|fragment| packs[fragment.pack].binding.as_str())
                .collect();
            let bindings = if bindings.is_empty() {
                "in a pack this check does not open".to_owned()
            } else {
                bindings.into_iter().collect::<Vec<_>>().join(", ")
            };
            errors.push(format!("template does not parse: {file} ({bindings})"));
        } else if let Some(captures) = prompt.captures(line) {
            errors.push(format!("prompt render failed: {}", &captures[1]));
            let names: BTreeSet<_> = executing
                .captures_iter(line)
                .map(|c| c[1].to_owned())
                .collect();
            for name in names {
                errors.push(format!("executing {name} ({})", defining(&name)));
            }
        }
    }
    if !errors.is_empty() {
        return Ok((2, errors));
    }

    let mut warnings = BTreeSet::new();
    for owner in fragments.iter().filter(|f| !packs[f.pack].factory) {
        for factory in fragments.iter().filter(|f| packs[f.pack].factory) {
            for name in owner.names.intersection(&factory.names) {
                if !SLOTS.contains(&name.as_str()) {
                    warnings.insert(format!(
                        "{} defines {name}, which {} defines; the binding that sorts last replaces the other",
                        packs[owner.pack].binding, packs[factory.pack].binding,
                    ));
                }
            }
        }
    }
    // This render is no start's: what only a start sets is empty in it.
    for owner in fragments.iter().filter(|f| !packs[f.pack].factory) {
        for value in &owner.start_values {
            let file = owner.path.file_name().unwrap_or_default().to_string_lossy();
            warnings.insert(format!(
                "{}'s {file} reads .{value}, which only a start sets: what depends on it is not checked",
                packs[owner.pack].binding,
            ));
        }
    }
    if warnings.is_empty() {
        let mut lines = vec![format!(
            "the Mayor's prompt renders whole ({} packs)",
            packs.len() - 1
        )];
        // A pack is the factory's by its source under <city>/factory/. With
        // none there, or a pack fetched from a remote source, no shared name
        // can be found, and the line says so rather than imply it looked.
        if !packs.iter().any(|pack| pack.factory) {
            lines.push(
                "shared names not compared: no pack is imported from the city's factory directory"
                    .into(),
            );
        }
        if !remote.is_empty() {
            lines.push(format!(
                "shared names not compared with remote imports: {}",
                remote.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        Ok((0, lines))
    } else {
        Ok((1, warnings.into_iter().collect()))
    }
}

/// Classify lexical import paths before following any factory store links.
fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            component => result.push(component.as_os_str()),
        }
    }
    result
}

fn mayor_prompt(pack: &Pack, city: &Path) -> Result<PathBuf, String> {
    let agent = pack.path.join("agents/mayor");
    let declaration = agent.join("agent.toml");
    let text = match fs::read_to_string(&declaration) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(agent.join("prompt.template.md"));
        }
        Err(_) => return Err(format!("cannot read agent file: {}", declaration.display())),
    };
    let config: toml::Value = toml::from_str(&text)
        .map_err(|_| format!("invalid agent file: {}", declaration.display()))?;
    let Some(path) = config.get("prompt_template").and_then(toml::Value::as_str) else {
        return Ok(agent.join("prompt.template.md"));
    };
    // Gas City resolves a directory agent's explicit paths against its pack,
    // with // as a city-root anchor, rather than against agents/mayor/.
    Ok(normalize(&match path.strip_prefix("//") {
        Some(relative) => city.join(relative),
        None => pack.path.join(path),
    }))
}

fn imports(
    path: &Path,
    binding: &str,
    city: &Path,
    ancestors: &mut BTreeSet<PathBuf>,
    packs: &mut Vec<Pack>,
    remote: &mut BTreeSet<String>,
) -> Result<(), String> {
    // Canonical identity is only a recursion guard. Factory ownership above and
    // below always uses the lexical path, even when packs/ links into a store.
    let identity = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    if !ancestors.insert(identity.clone()) {
        return Ok(());
    }
    let file = path.join("pack.toml");
    let text = fs::read_to_string(&file)
        .map_err(|_| format!("cannot read {binding}: {}", file.display()))?;
    let config: toml::Value = toml::from_str(&text)
        .map_err(|_| format!("invalid pack file for {binding}: {}", file.display()))?;
    packs.push(Pack {
        binding: binding.to_owned(),
        path: path.to_owned(),
        factory: path.starts_with(city.join("factory")),
    });
    if let Some(entries) = config.get("imports").and_then(toml::Value::as_table) {
        for (name, import) in entries {
            let Some(source) = import.get("source").and_then(toml::Value::as_str) else {
                continue;
            };
            if source.contains("://") || source.starts_with("git@") {
                remote.insert(name.to_owned());
                continue;
            }
            let child = normalize(&path.join(source));
            imports(&child, name, city, ancestors, packs, remote)?;
        }
    }
    ancestors.remove(&identity);
    Ok(())
}

fn scan(
    dir: &Path,
    pack: usize,
    definitions: &Regex,
    comments: &Regex,
    fragments: &mut Vec<Fragment>,
) -> Result<(), String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(format!("cannot read template directory: {}", dir.display())),
    };
    for entry in entries {
        let entry =
            entry.map_err(|_| format!("cannot list template directory: {}", dir.display()))?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !(name.ends_with(".template.md") || name.ends_with(".md.tmpl")) || path.is_dir() {
            continue;
        }
        if fragments.iter().any(|f| f.pack == pack && f.path == path) {
            continue;
        }
        let text = fs::read_to_string(&path)
            .map_err(|_| format!("cannot read template file: {}", path.display()))?;
        let text = comments.replace_all(&text, "");
        let names = definitions
            .captures_iter(&text)
            .map(|c| c[1].to_owned())
            .collect();
        let start_values = START_VALUE
            .captures_iter(&text)
            .map(|c| c[1].to_owned())
            .collect();
        fragments.push(Fragment {
            path,
            pack,
            names,
            start_values,
        });
    }
    Ok(())
}

fn pack_for(path: &Path, packs: &[Pack]) -> usize {
    let canonical = path.canonicalize().ok();
    packs
        .iter()
        .enumerate()
        .filter(|(_, pack)| {
            path.starts_with(&pack.path)
                || canonical.as_ref().is_some_and(|path| {
                    pack.path
                        .canonicalize()
                        .is_ok_and(|root| path.starts_with(root))
                })
        })
        .max_by_key(|(_, pack)| pack.path.components().count())
        .map(|(index, _)| index)
        .unwrap_or(0)
}
