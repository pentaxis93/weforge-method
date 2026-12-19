//! Rule documents and the code that enforces them. A repository's governing
//! documents name its rule documents, which name more; a source file that names
//! a rule document enforces it (hop 1), and the files beside it that carry the
//! rule's name enforce it too (hop 2). Everything here works on the filtered
//! inventory, so nothing outside an allow-list is read or named.

use std::collections::{BTreeMap, BTreeSet};

use super::git::git;
use super::inventory::{Entry, Pinned};
use super::{Env, PacketError};

/// How far an enforcer is from the rule it enforces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hop {
    /// The file names the rule document's path.
    One,
    /// The file sits beside a hop 1 file and carries the rule document's name.
    Two,
}

impl Hop {
    /// The text a direct hit gives for why the file is in the cut.
    pub fn why(self) -> &'static str {
        match self {
            Hop::One => "enforcer (hop 1)",
            Hop::Two => "enforcer (hop 2)",
        }
    }
}

/// A rule document and the files that enforce it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulePair {
    pub rule: String,
    pub enforcers: Vec<(String, Hop)>,
}

/// A repository's rule documents and the pairs that have an enforcer.
#[derive(Debug, Default)]
pub struct Rules {
    pub documents: Vec<String>,
    pub pairs: Vec<RulePair>,
}

const DOCUMENT_EXTENSIONS: [&str; 4] = ["md", "toml", "json", "yaml"];
const SOURCE_EXTENSIONS: [&str; 8] = ["rs", "sh", "py", "nix", "js", "mjs", "ts", "go"];

/// Records of what was and is: neither followed nor taken as rules.
fn historical(path: &str) -> bool {
    path.starts_with("docs/superpowers/") || path.starts_with("docs/evidence/")
}

fn extension(path: &str) -> Option<&str> {
    path.rsplit_once('.').map(|(_, extension)| extension)
}

fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

fn directory(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

fn governing(path: &str) -> bool {
    if historical(path) {
        return false;
    }
    let name = file_name(path);
    matches!(name, "AGENTS.md" | "CONTRIBUTING.md" | "SKILL.md")
        || path
            .strip_prefix("docs/adr/")
            .is_some_and(|rest| !rest.contains('/') && rest.ends_with(".md"))
}

/// Whether `text` names `path`: the path appears and is not the tail or the
/// head of a longer path or name.
pub fn names(text: &str, path: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    text.match_indices(path).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + path.len()..].chars().next();
        before.is_none_or(|c| !(word(c) || c == '/' || c == '.')) && after.is_none_or(|c| !word(c))
    })
}

/// The stem of a file as a rule's companions spell it: lowercase, with `-`
/// read as `_`.
fn stem(name: &str) -> String {
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    stem.to_lowercase().replace('-', "_")
}

/// The files of `pinned` that `text`, the contents of the file at `at`, names:
/// by repository-relative path, or by path relative to its own directory.
fn named_by<'a>(pinned: &'a Pinned, at: &str, text: &str) -> Vec<&'a Entry> {
    let base = directory(at);
    pinned
        .files
        .iter()
        .filter(|file| file.path != at && !historical(&file.path))
        .filter(|file| {
            extension(&file.path).is_some_and(|extension| DOCUMENT_EXTENSIONS.contains(&extension))
        })
        .filter(|file| {
            names(text, &file.path)
                || (!base.is_empty()
                    && file
                        .path
                        .strip_prefix(base)
                        .and_then(|rest| rest.strip_prefix('/'))
                        .is_some_and(|relative| names(text, relative)))
        })
        .collect()
}

/// Find the rule documents of `pinned` and pair them with their enforcers.
pub fn find(env: &Env, pinned: &Pinned) -> Result<Rules, PacketError> {
    let by_path: BTreeMap<&str, &Entry> = pinned
        .files
        .iter()
        .map(|file| (file.path.as_str(), file))
        .collect();

    // Governing documents, then what they name, then what that names.
    let mut documents: BTreeSet<String> = pinned
        .files
        .iter()
        .filter(|file| governing(&file.path))
        .map(|file| file.path.clone())
        .collect();
    let mut frontier: Vec<String> = documents.iter().cloned().collect();
    for _ in 0..2 {
        let entries: Vec<&Entry> = frontier.iter().map(|path| by_path[path.as_str()]).collect();
        let texts = pinned.read_blobs(env, &entries)?;
        let mut found = BTreeSet::new();
        for (entry, bytes) in entries.iter().zip(&texts) {
            let text = String::from_utf8_lossy(bytes);
            for named in named_by(pinned, &entry.path, &text) {
                if !documents.contains(&named.path) {
                    found.insert(named.path.clone());
                }
            }
        }
        documents.extend(found.iter().cloned());
        frontier = found.into_iter().collect();
    }

    let documents: Vec<String> = documents.into_iter().collect();
    let hop_one = hop_one(env, pinned, &documents)?;

    let mut pairs = Vec::new();
    for rule in &documents {
        let mut enforcers: BTreeMap<String, Hop> = BTreeMap::new();
        let first = hop_one.get(rule).cloned().unwrap_or_default();
        for path in &first {
            enforcers.insert(path.clone(), Hop::One);
        }
        let wanted = stem(file_name(rule));
        let beside: BTreeSet<&str> = first.iter().map(|path| directory(path)).collect();
        for file in &pinned.files {
            let path = file.path.as_str();
            if enforcers.contains_key(path) || documents.iter().any(|document| document == path) {
                continue;
            }
            let (parent, name) = (directory(path), file_name(path));
            let companion = beside.contains(parent) && stem(name) == wanted;
            let module = name == "mod.rs"
                && beside.contains(directory(parent))
                && stem(file_name(parent)) == wanted;
            if companion || module {
                enforcers.insert(path.to_string(), Hop::Two);
            }
        }
        if !enforcers.is_empty() {
            pairs.push(RulePair {
                rule: rule.clone(),
                enforcers: enforcers.into_iter().collect(),
            });
        }
    }
    Ok(Rules { documents, pairs })
}

/// For each rule document, the source files that name its path. One `git grep`
/// finds the candidates; each candidate's blob is read once and searched for
/// every rule path, so that each enforcer is attributed to the documents it names.
fn hop_one(
    env: &Env,
    pinned: &Pinned,
    documents: &[String],
) -> Result<BTreeMap<String, Vec<String>>, PacketError> {
    let mut candidates = BTreeSet::new();
    for chunk in documents.chunks(100) {
        let mut args = vec!["grep", "-z", "-l", "-F"];
        for document in chunk {
            args.push("-e");
            args.push(document);
        }
        args.extend([pinned.commit.as_str(), "--"]);
        let pathspecs: Vec<String> = SOURCE_EXTENSIONS
            .iter()
            .map(|extension| format!("*.{extension}"))
            .collect();
        args.extend(pathspecs.iter().map(String::as_str));
        let found = git(env, &pinned.path, &args, None, &[1])?;
        for record in found.stdout.split(|&byte| byte == 0) {
            let Ok(record) = std::str::from_utf8(record) else {
                continue;
            };
            if let Some(path) = record
                .strip_prefix(pinned.commit.as_str())
                .and_then(|rest| rest.strip_prefix(':'))
            {
                candidates.insert(path.to_string());
            }
        }
    }
    let files: Vec<&Entry> = pinned
        .files
        .iter()
        .filter(|file| candidates.contains(&file.path) && !historical(&file.path))
        .filter(|file| {
            extension(&file.path).is_some_and(|extension| SOURCE_EXTENSIONS.contains(&extension))
        })
        .collect();
    let texts = pinned.read_blobs(env, &files)?;
    let mut by_rule: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (file, bytes) in files.iter().zip(&texts) {
        let text = String::from_utf8_lossy(bytes);
        for document in documents {
            if names(&text, document) {
                by_rule
                    .entry(document.clone())
                    .or_default()
                    .push(file.path.clone());
            }
        }
    }
    Ok(by_rule)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_named_only_as_a_whole() {
        assert!(names("see `docs/site.md`.", "docs/site.md"));
        assert!(names("docs/site.md", "docs/site.md"));
        assert!(names("(docs/site.md)", "docs/site.md"));
        assert!(!names("old/docs/site.md", "docs/site.md"));
        assert!(!names("docs/site.md5", "docs/site.md"));
        assert!(!names("xdocs/site.md", "docs/site.md"));
        assert!(names("no. docs/site.md and docs/site.mdx", "docs/site.md"));
    }

    #[test]
    fn governing_documents_are_the_named_files_and_the_adrs() {
        for path in [
            "AGENTS.md",
            "a/b/CONTRIBUTING.md",
            "x/SKILL.md",
            "docs/adr/0001-a.md",
            "docs/adr/README.md",
        ] {
            assert!(governing(path), "{path}");
        }
        for path in [
            "docs/adr/sub/0001.md",
            "docs/adr/0001.txt",
            "docs/site.md",
            "docs/superpowers/AGENTS.md",
            "docs/evidence/SKILL.md",
        ] {
            assert!(!governing(path), "{path}");
        }
    }

    #[test]
    fn a_stem_is_lowercase_with_underscores() {
        assert_eq!(stem("Voice-Passages.md"), "voice_passages");
        assert_eq!(stem("glossary.toml"), "glossary");
        assert_eq!(stem("noext"), "noext");
    }
}
