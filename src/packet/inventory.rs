//! A repository's pinned state and its inventory: the tracked files a cut may
//! read, from `git ls-tree` at the recorded `HEAD`, never from the live
//! checkout. Untracked and ignored files cannot enter, because only the tree
//! names files. An app-reachable repository keeps only what its allow-list
//! names, inside the circle-opening boundary.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::config::AppReachable;
use super::git::{blobs, git};
use super::privacy::unconditional;
use super::{Env, PacketError};

/// How much of a repository a cut may take.
pub enum Reach<'a> {
    /// A public repository: every tracked file.
    Public,
    /// An app-reachable repository the cut is authorized to read: the
    /// allow-listed tracked files, inside the boundary it declares.
    AppReachable {
        entry: &'a AppReachable,
        active_working: Option<&'a str>,
    },
}

/// One tracked file at the pinned commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub mode: String,
    pub blob: String,
}

/// A repository at its pinned commit, with the inventory a cut may read.
#[derive(Debug, Clone)]
pub struct Pinned {
    pub name: String,
    pub path: PathBuf,
    pub commit: String,
    pub branch: String,
    /// The tracked paths with uncommitted changes that are in the inventory.
    pub dirty: Vec<String>,
    pub files: Vec<Entry>,
}

impl Pinned {
    /// Pin `path` and inventory it under `reach`.
    pub fn read(env: &Env, name: &str, path: &Path, reach: &Reach) -> Result<Pinned, PacketError> {
        let text =
            |output: super::git::Output| String::from_utf8_lossy(&output.stdout).trim().to_string();
        let commit = text(git(env, path, &["rev-parse", "HEAD"], None, &[])?);
        let branch = text(git(
            env,
            path,
            &["symbolic-ref", "--short", "-q", "HEAD"],
            None,
            &[1],
        )?);
        let branch = if branch.is_empty() {
            "detached".to_string()
        } else {
            branch
        };

        let tree = git(
            env,
            path,
            &["ls-tree", "-r", "-z", "--full-tree", "HEAD"],
            None,
            &[],
        )?;
        // What the secret patterns name never enters an inventory, so it never
        // reaches `scan.json` or a staged workspace.
        let mut tracked = parse_tree(&tree.stdout);
        tracked.retain(|entry| !unconditional(&entry.path));
        let files = match reach {
            Reach::Public => tracked,
            Reach::AppReachable {
                entry,
                active_working,
            } => within_boundary(env, path, entry, *active_working, tracked)?,
        };

        let status = git(
            env,
            path,
            &["status", "--porcelain=v1", "-z", "--untracked-files=no"],
            None,
            &[],
        )?;
        let held: BTreeSet<&str> = files.iter().map(|entry| entry.path.as_str()).collect();
        let dirty = changed_paths(&status.stdout)
            .into_iter()
            .filter(|changed| held.contains(changed.as_str()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        Ok(Pinned {
            name: name.to_string(),
            path: path.to_path_buf(),
            commit,
            branch,
            dirty,
            files,
        })
    }

    /// Drop the files under any of `places`, given relative to the repository:
    /// the notebook, the store and the never-included paths that lie inside it.
    pub fn drop_under(&mut self, places: &[String]) {
        let inside = |path: &str| {
            places
                .iter()
                .any(|place| Path::new(path).starts_with(place))
        };
        self.files.retain(|entry| !inside(&entry.path));
        self.dirty.retain(|path| !inside(path));
    }

    pub fn has(&self, path: &str) -> bool {
        self.files
            .binary_search_by(|entry| entry.path.as_str().cmp(path))
            .is_ok()
    }

    /// The bytes of each of `entries`, from one `git cat-file --batch`.
    pub fn read_blobs(&self, env: &Env, entries: &[&Entry]) -> Result<Vec<Vec<u8>>, PacketError> {
        let ids: Vec<&str> = entries.iter().map(|entry| entry.blob.as_str()).collect();
        blobs(env, &self.path, &ids)
    }
}

/// The entries of `git ls-tree -r -z`, without symbolic links (`120000`) and
/// submodules (`160000`), in path order.
fn parse_tree(raw: &[u8]) -> Vec<Entry> {
    let mut entries: Vec<Entry> = raw
        .split(|&byte| byte == 0)
        .filter_map(|record| {
            let record = std::str::from_utf8(record).ok()?;
            let (meta, path) = record.split_once('\t')?;
            let mut words = meta.split(' ');
            let (mode, kind, blob) = (words.next()?, words.next()?, words.next()?);
            if kind != "blob" || mode == "120000" || mode == "160000" {
                return None;
            }
            Some(Entry {
                path: path.to_string(),
                mode: mode.to_string(),
                blob: blob.to_string(),
            })
        })
        .collect();
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    entries
}

/// The paths `git status --porcelain=v1 -z` reports. A rename or a copy is
/// followed by a record holding its origin. A rename removes its origin from the
/// working tree, so the origin is a changed path too; a copy leaves it as it
/// was, so the origin is skipped.
fn changed_paths(raw: &[u8]) -> Vec<String> {
    let mut paths = Vec::new();
    let mut records = raw.split(|&byte| byte == 0);
    while let Some(record) = records.next() {
        let Ok(record) = std::str::from_utf8(record) else {
            continue;
        };
        let Some((code, path)) = record.split_at_checked(3) else {
            continue;
        };
        paths.push(path.to_string());
        if code.contains('R') || code.contains('C') {
            let origin = records.next();
            if code.contains('R')
                && let Some(origin) = origin.and_then(|origin| std::str::from_utf8(origin).ok())
            {
                paths.push(origin.to_string());
            }
        }
    }
    paths
}

/// What an app-reachable repository's allow-list and boundary keep.
fn within_boundary(
    env: &Env,
    path: &Path,
    entry: &AppReachable,
    active_working: Option<&str>,
    tracked: Vec<Entry>,
) -> Result<Vec<Entry>, PacketError> {
    let circle_opening = entry.stage_boundary.as_deref() == Some("circle-opening");
    let mut stages = std::collections::BTreeMap::new();
    if circle_opening {
        let files: Vec<&Entry> = tracked
            .iter()
            .filter(|file| working_of(&file.path).is_some_and(|(_, rest)| rest == "working.toml"))
            .collect();
        let ids: Vec<&str> = files.iter().map(|file| file.blob.as_str()).collect();
        for (file, bytes) in files.iter().zip(blobs(env, path, &ids)?) {
            let (working, _) = working_of(&file.path).expect("a working's file");
            stages.insert(working.to_string(), published(&bytes));
        }
    }
    let with_entry: BTreeSet<&str> = tracked
        .iter()
        .filter_map(|file| working_of(&file.path))
        .filter(|(_, rest)| rest.starts_with("entry/"))
        .map(|(working, _)| working)
        .collect();

    let keep = |file: &Entry| {
        if !entry
            .allow
            .iter()
            .any(|allow| allow.glob.is_match(&file.path))
        {
            return false;
        }
        let Some((working, rest)) = working_of(&file.path).filter(|_| circle_opening) else {
            return true;
        };
        let active = active_working == Some(working);
        let unpublished = !stages.get(working).copied().unwrap_or(false);
        if rest.starts_with("entry/") {
            unpublished
        } else if rest == "intent.md" {
            (unpublished && !with_entry.contains(working)) || active
        } else if rest == "placement-notes.md" {
            active
        } else {
            true
        }
    };
    Ok(tracked.iter().filter(|file| keep(file)).cloned().collect())
}

/// `workings/<w>/<rest>` as `(<w>, <rest>)`.
fn working_of(path: &str) -> Option<(&str, &str)> {
    let rest = path.strip_prefix("workings/")?;
    rest.split_once('/')
}

/// Whether a `working.toml` says its working is published. A working whose
/// file has no `stage` string is unpublished; one whose file cannot be read as
/// TOML counts as published, so that a damaged file keeps files out.
fn published(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return true;
    };
    match toml::from_str::<toml::Table>(text) {
        Ok(table) => table.get("stage").and_then(toml::Value::as_str) == Some("published"),
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tree_drops_links_and_submodules_and_sorts_by_path() {
        let raw = b"100644 blob aaaa\tb.txt\x00120000 blob bbbb\tlink\x00\
                    160000 commit cccc\tmodule\x00100755 blob dddd\ta/run.sh\0";
        let entries = parse_tree(raw);
        let paths: Vec<&str> = entries.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, ["a/run.sh", "b.txt"]);
        assert_eq!(entries[0].mode, "100755");
        assert_eq!(entries[1].blob, "aaaa");
    }

    #[test]
    fn a_rename_names_both_paths_and_a_copy_names_only_its_new_one() {
        let raw = b" M a.txt\0R  new.txt\0old.txt\0A  c.txt\0";
        assert_eq!(changed_paths(raw), ["a.txt", "new.txt", "old.txt", "c.txt"]);
        let raw = b"C  copy.txt\0kept.txt\0 M a.txt\0";
        assert_eq!(changed_paths(raw), ["copy.txt", "a.txt"]);
    }

    #[test]
    fn a_working_is_published_only_when_its_stage_says_so() {
        assert!(published(b"stage = \"published\"\n"));
        assert!(!published(b"stage = \"built\"\n"));
        assert!(!published(b"name = \"x\"\n"));
        assert!(published(b"stage = = \n"));
        assert!(published(&[0xff, 0xfe]));
    }

    #[test]
    fn a_working_file_is_one_under_workings_and_a_working() {
        assert_eq!(working_of("workings/a/intent.md"), Some(("a", "intent.md")));
        assert_eq!(
            working_of("workings/a/entry/b.md"),
            Some(("a", "entry/b.md"))
        );
        assert_eq!(working_of("workings/loose.md"), None);
        assert_eq!(working_of("research/r.md"), None);
    }
}
