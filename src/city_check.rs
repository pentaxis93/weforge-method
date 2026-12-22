//! What the doctor asks of a city that Gas City cannot layer: the lines the
//! city copied from the installed template, the templates it and its own packs
//! define, and the beads typed `feature` in its stores. Each is read and
//! reported; nothing here writes.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use serde_json::Value as Json;
use toml::{Table, Value};

use crate::{process, rigs};

/// The link at a city's root that names the installed factory.
const LINK: &str = "factory";

/// How many of the `include` list's first entries are WeForge's.
const INCLUDES: usize = 2;

/// The installed factory, when the city's link names one.
fn factory(city: &Path) -> Option<PathBuf> {
    fs::canonicalize(city.join(LINK))
        .ok()
        .filter(|path| path.is_dir())
}

fn read_toml(path: &Path) -> Result<Table, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    text.parse().map_err(|error: toml::de::Error| {
        format!("{}: {}", path.display(), error.message().replace('\n', " "))
    })
}

fn at<'a>(table: &'a Table, keys: &[&str]) -> Option<&'a Value> {
    let (first, rest) = keys.split_first()?;
    rest.iter()
        .try_fold(table.get(*first)?, |value, key| value.get(*key))
}

/// The city's lines that are WeForge's and differ from the copy of the
/// installed template for the city's workspace provider, one `differs:` line
/// each, or `None` when the city has no factory link. Only those lines are
/// read: whatever else the city holds is its owner's.
pub fn remainder(city: &Path) -> Result<Option<Vec<String>>, String> {
    if factory(city).is_none() {
        return Ok(None);
    }
    let own = read_toml(&city.join("city.toml"))?;
    let own_pack = read_toml(&city.join("pack.toml"))?;
    let templates = city.join(LINK).join("template");
    let mut providers: Vec<String> = fs::read_dir(&templates)
        .map_err(|error| format!("{}: {error}", templates.display()))?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().join("city.toml").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    providers.sort();

    let mut lines = Vec::new();
    let mut compare = |file: &str, key: String, own: Option<&Value>, template: Option<&Value>| {
        if let Some(template) = template
            && own != Some(template)
        {
            let own = own.map_or("(absent)".to_string(), Value::to_string);
            lines.push(format!("differs: {file} {key}: {own} is not {template}"));
        }
    };

    let provider = at(&own, &["workspace", "provider"]);
    let Some(provider) = provider
        .and_then(Value::as_str)
        .filter(|name| providers.iter().any(|known| known == name))
    else {
        let shown = provider.map_or("(absent)".to_string(), Value::to_string);
        let known: Vec<String> = providers
            .iter()
            .map(|name| Value::from(name.as_str()).to_string())
            .collect();
        return Ok(Some(vec![format!(
            "differs: city.toml workspace.provider: {shown} is not {}",
            known.join(" or ")
        )]));
    };
    let copy = templates.join(provider);
    let template = read_toml(&copy.join("city.toml"))?;
    let template_pack = read_toml(&copy.join("pack.toml"))?;

    for index in 0..INCLUDES {
        let entry = |table| {
            at(table, &["include"])
                .and_then(Value::as_array)
                .and_then(|list: &Vec<Value>| list.get(index))
        };
        compare(
            "city.toml",
            format!("include[{index}]"),
            entry(&own),
            entry(&template),
        );
    }
    for (file, own, template, table) in [
        (
            "city.toml",
            &own,
            &template,
            &["defaults", "rig", "imports"][..],
        ),
        ("pack.toml", &own_pack, &template_pack, &["imports"][..]),
    ] {
        let names = at(template, table).and_then(Value::as_table);
        for name in names.into_iter().flat_map(Table::keys) {
            let mut keys = table.to_vec();
            keys.extend([name.as_str(), "source"]);
            compare(file, keys.join("."), at(own, &keys), at(template, &keys));
        }
    }
    Ok(Some(lines))
}

/// What the city and the packs it imports beside the factory's define that
/// nothing calls.
#[derive(Debug, Default)]
pub struct Names {
    /// One `uncalled:` line each.
    pub uncalled: Vec<String>,
    /// One `not read:` line for each import whose pack was not looked into.
    pub unread: Vec<String>,
}

/// The templates defined in the city's `template-fragments/` and in those of
/// every pack it imports beside the factory's that nothing calls, or `None`
/// when the city has no factory link, and so no installed prompt to call one.
///
/// A name is called by a prompt or fragment of the installed factory, by a
/// prompt of the city or of one of its own packs, by a list of fragments in
/// their configuration, or by a definition that is itself called.
pub fn template_names(city: &Path) -> Result<Option<Names>, String> {
    let Some(installed) = factory(city) else {
        return Ok(None);
    };
    let city = fs::canonicalize(city).map_err(|error| format!("{}: {error}", city.display()))?;
    let mut called = BTreeSet::new();
    let mut names = Names::default();

    // The installed factory's: every call, and every list of fragments.
    let mut files = Vec::new();
    walk(&installed.join("packs"), 0, &mut files);
    // The city's own prompts and agents.
    walk(&city.join("agents"), 0, &mut files);
    walk(&city.join("prompts"), 0, &mut files);

    let own = own_packs(&city, &installed, &mut called, &mut names.unread)?;
    for pack in &own {
        for directory in ["agents", "prompts", "assets"] {
            walk(&pack.join(directory), 0, &mut files);
        }
        let manifest = pack.join("pack.toml");
        if manifest.is_file() {
            files.push(manifest);
        }
    }
    for path in &files {
        if is_template(path) {
            called.extend(parse(&read(path)?).calls.into_iter().map(|call| call.name));
        } else if path
            .file_name()
            .is_some_and(|name| name == "pack.toml" || name == "agent.toml")
        {
            listed(&Value::Table(read_toml(path)?), &mut called);
        }
    }

    // The definitions of the city and its packs, and what each calls.
    let mut defined = BTreeSet::new();
    let mut calls: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for directory in std::iter::once(&city).chain(&own) {
        let mut fragments = Vec::new();
        walk(&directory.join("template-fragments"), 0, &mut fragments);
        for path in fragments.iter().filter(|path| is_template(path)) {
            let template = parse(&read(path)?);
            let shown = path.strip_prefix(&city).unwrap_or(path);
            for name in template.definitions {
                defined.insert((shown.display().to_string(), name));
            }
            // A call outside every definition is in text Gas City never
            // renders: the prompt takes its place.
            for call in template.calls {
                if let Some(within) = call.within {
                    calls.entry(within).or_default().push(call.name);
                }
            }
        }
    }
    // A name a prompt builds with `printf`, such as one for each provider,
    // calls every definition it can name.
    let built: Vec<String> = defined
        .iter()
        .map(|(_, name)| name)
        .filter(|name| {
            called
                .iter()
                .filter_map(|format| format.split_once("%s"))
                .any(|(head, tail)| {
                    name.strip_prefix(head)
                        .is_some_and(|rest| rest.ends_with(tail))
                })
        })
        .cloned()
        .collect();
    called.extend(built);
    let mut waiting: Vec<String> = called.iter().cloned().collect();
    while let Some(name) = waiting.pop() {
        for next in calls.get(&name).into_iter().flatten() {
            if called.insert(next.clone()) {
                waiting.push(next.clone());
            }
        }
    }
    names.uncalled = defined
        .into_iter()
        .filter(|(_, name)| !called.contains(name))
        .map(|(file, name)| format!("uncalled: {name} defined in {file}"))
        .collect();
    Ok(Some(names))
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// The templates Gas City renders, by their names' endings.
fn is_template(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        let name = name.to_string_lossy();
        name.ends_with(".template.md") || name.ends_with(".md.tmpl")
    })
}

/// Every file under `directory`, links followed, in a fixed order. A directory
/// that is not there holds none.
fn walk(directory: &Path, depth: usize, files: &mut Vec<PathBuf>) {
    // Deeper than any pack goes: a link that leads back up ends here.
    if depth > 12 {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        match fs::metadata(&path) {
            Ok(found) if found.is_dir() => walk(&path, depth + 1, files),
            Ok(_) => files.push(path),
            Err(_) => {}
        }
    }
}

/// The names a configuration's lists of fragments call, at any depth.
fn listed(value: &Value, called: &mut BTreeSet<String>) {
    match value {
        Value::Table(table) => {
            for (key, value) in table {
                if matches!(
                    key.as_str(),
                    "append_fragments"
                        | "inject_fragments"
                        | "inject_fragments_append"
                        | "global_fragments"
                ) {
                    let names = value.as_array().into_iter().flatten();
                    called.extend(names.filter_map(Value::as_str).map(str::to_string));
                } else {
                    listed(value, called);
                }
            }
        }
        Value::Array(list) => list.iter().for_each(|value| listed(value, called)),
        _ => {}
    }
}

/// The imports a `city.toml`, a fragment of it or a `pack.toml` declares, as
/// each import's name and source.
fn imports(table: &Table) -> Vec<(String, String)> {
    let rigs = table
        .get("rigs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|rig| rig.get("imports"));
    [
        at(table, &["imports"]),
        at(table, &["defaults", "rig", "imports"]),
    ]
    .into_iter()
    .flatten()
    .chain(rigs)
    .filter_map(Value::as_table)
    .flatten()
    .filter_map(|(name, import)| {
        let source = import.get("source")?.as_str()?;
        Some((name.clone(), source.to_string()))
    })
    .collect()
}

/// `path` with its `.` and `..` taken out by name alone, no link followed.
fn plain(path: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                plain.pop();
            }
            other => plain.push(other),
        }
    }
    plain
}

/// The directories of the packs the city imports by path beside the factory's,
/// and theirs in turn. The fragment lists of the city's own configuration go
/// into `called`, and each import not looked into into `unread`.
fn own_packs(
    city: &Path,
    installed: &Path,
    called: &mut BTreeSet<String>,
    unread: &mut Vec<String>,
) -> Result<Vec<PathBuf>, String> {
    let config = read_toml(&city.join("city.toml"))?;
    let mut files = vec![city.join("pack.toml")];
    let includes = config.get("include").and_then(Value::as_array);
    files.extend(
        includes
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|include| city.join(include)),
    );

    let mut tables = vec![(city.to_path_buf(), config)];
    for file in files {
        match fs::metadata(&file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            _ => {}
        }
        let base = file.parent().unwrap_or(city).to_path_buf();
        tables.push((base, read_toml(&file)?));
    }

    let installed_packs = fs::canonicalize(installed.join("packs")).ok();
    let mut waiting = Vec::new();
    for (base, table) in tables {
        waiting.extend(imports(&table).into_iter().map(|i| (base.clone(), i)));
        listed(&Value::Table(table), called);
    }
    let mut packs = BTreeSet::new();
    let mut notes = BTreeSet::new();
    while let Some((base, (name, source))) = waiting.pop() {
        let note = |why: &str| format!("not read: the import {name} is from {source}, {why}");
        let remote = [
            "git@",
            "ssh://",
            "https://",
            "http://",
            "file://",
            "github.com/",
        ];
        if remote.iter().any(|prefix| source.starts_with(prefix)) {
            notes.insert(note("not a path"));
            continue;
        }
        let path = plain(&base.join(&source));
        if path.starts_with(city.join(LINK)) {
            continue;
        }
        let Ok(path) = fs::canonicalize(&path) else {
            notes.insert(note("where there is no pack"));
            continue;
        };
        let factory_s = path.starts_with(installed)
            || installed_packs
                .as_ref()
                .is_some_and(|packs| path.starts_with(packs));
        if factory_s || path == city || !packs.insert(path.clone()) {
            continue;
        }
        let manifest = path.join("pack.toml");
        if manifest.is_file() {
            let table = read_toml(&manifest)?;
            waiting.extend(imports(&table).into_iter().map(|i| (path.clone(), i)));
        }
    }
    unread.extend(notes);
    Ok(packs.into_iter().collect())
}

/// What one template file defines and calls.
#[derive(Default)]
struct Template {
    definitions: Vec<String>,
    calls: Vec<Call>,
}

struct Call {
    name: String,
    /// The innermost definition the call stands in, if any.
    within: Option<String>,
}

#[derive(PartialEq)]
enum Token {
    Word(String),
    /// A string literal.
    Text(String),
}

/// The definitions and calls of a Go template: `define` and `block` define,
/// `template`, `block` and every name handed to `templateFirst` call.
fn parse(source: &str) -> Template {
    let mut template = Template::default();
    // The open blocks, each a definition's name or none for a branch or loop.
    let mut open: Vec<Option<String>> = Vec::new();
    for action in actions(source) {
        let word = match action.first() {
            Some(Token::Word(word)) => word.as_str(),
            _ => "",
        };
        let named = action.iter().skip(1).find_map(|token| match token {
            Token::Text(name) => Some(name.clone()),
            Token::Word(_) => None,
        });
        let within = open.iter().rev().find_map(Clone::clone);
        let mut call = |name: String| {
            template.calls.push(Call {
                name,
                within: within.clone(),
            });
        };
        if matches!(word, "template" | "block") {
            named.clone().into_iter().for_each(&mut call);
        }
        let first = action
            .iter()
            .position(|token| matches!(token, Token::Word(word) if word == "templateFirst"));
        if let Some(first) = first {
            for token in &action[first..] {
                if let Token::Text(name) = token {
                    call(name.clone());
                }
            }
        }
        match word {
            "define" | "block" => {
                template.definitions.extend(named.clone());
                open.push(named);
            }
            "if" | "with" | "range" => open.push(None),
            "end" => {
                open.pop();
            }
            _ => {}
        }
    }
    template
}

/// Each `{{ ... }}` of a template as its words and strings; a comment is none.
fn actions(source: &str) -> Vec<Vec<Token>> {
    let mut actions = Vec::new();
    let mut rest = source;
    while let Some(start) = rest.find("{{") {
        rest = &rest[start + 2..];
        // `{{- ` trims the text before it and is no word of the action.
        if let Some(body) = rest.strip_prefix('-')
            && body.starts_with(char::is_whitespace)
        {
            rest = body;
        }
        if let Some(comment) = rest.trim_start().strip_prefix("/*") {
            let Some(end) = comment.find("*/") else {
                break;
            };
            rest = &comment[end + 2..];
            continue;
        }
        let mut tokens = Vec::new();
        let mut word = String::new();
        let mut chars = rest.char_indices();
        let mut end = rest.len();
        while let Some((index, c)) = chars.next() {
            let closes = c == '}' && rest[index + 1..].starts_with('}');
            let quote = matches!(c, '"' | '`' | '\'');
            if closes || quote || c.is_whitespace() || matches!(c, '(' | ')' | '|') {
                if !word.is_empty() {
                    tokens.push(Token::Word(std::mem::take(&mut word)));
                }
            } else {
                word.push(c);
            }
            if closes {
                end = index + 2;
                break;
            }
            if quote {
                let mut text = String::new();
                while let Some((_, next)) = chars.next() {
                    if next == c {
                        break;
                    }
                    if next == '\\' && c != '`' {
                        text.extend(chars.next().map(|(_, escaped)| escaped));
                    } else {
                        text.push(next);
                    }
                }
                if c != '\'' {
                    tokens.push(Token::Text(text));
                }
            }
        }
        actions.push(tokens);
        rest = &rest[end..];
    }
    actions
}

/// The beads typed `feature` in the city's scope and each rig's.
#[derive(Debug, Default)]
pub struct Features {
    /// One `feature: <scope> <bead id>` line each.
    pub found: Vec<String>,
    /// One `unread:` line for each scope that could not be listed.
    pub unread: Vec<String>,
}

/// How long one `gc` call has.
const CALL: Duration = Duration::from_secs(30);

/// List the beads typed `feature`, open or closed, in every scope of `city`.
pub fn features(city: &Path, env: &HashMap<OsString, OsString>) -> Result<Features, String> {
    let gc = |args: &[&str]| -> Result<Json, String> {
        let mut full: Vec<OsString> = vec!["--city".into(), city.into()];
        full.extend(args.iter().map(Into::into));
        let output = process::run_bounded(OsStr::new("gc"), &full, city, env, &[], None, CALL)
            .map_err(|error| error.to_string().replace('\n', " "))?;
        serde_json::from_str(&output.stdout).map_err(|_| "gc gave no JSON answer".to_string())
    };
    let listing = rigs::listing_or(city, || gc(&["rig", "list", "--json"]))?;
    let scopes = listing["rigs"]
        .as_array()
        .filter(|scopes| !scopes.is_empty())
        .ok_or("gc rig list named no scope")?;
    let mut features = Features::default();
    for scope in scopes {
        let name = scope["name"]
            .as_str()
            .ok_or("gc rig list named a scope with no name")?;
        let mut args = vec!["bd"];
        if scope["hq"].as_bool() != Some(true) {
            args.extend(["--rig", name]);
        }
        args.extend(["list", "--type", "feature", "--all", "--json", "-n", "0"]);
        let rows = gc(&args).and_then(|answer| match answer {
            Json::Array(rows) => Ok(rows),
            _ => Err("gc bd list gave no list".to_string()),
        });
        match rows {
            Ok(rows) => {
                let typed = rows.iter().filter(|row| row["issue_type"] == "feature");
                features.found.extend(
                    typed
                        .filter_map(|row| row["id"].as_str())
                        .map(|id| format!("feature: {name} {id}")),
                );
            }
            Err(why) => features.unread.push(format!("unread: {name}: {why}")),
        }
    }
    Ok(features)
}
