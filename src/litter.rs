//! A session's litter: the directories Gas City and its providers write into a
//! session's directory.
//!
//! A directory holding nothing else is no change's work, so `hand` takes it as
//! absent, and a repository is told to ignore them.

use std::fs;
use std::path::{Path, PathBuf};

use crate::calls::{Env, git};
use crate::hand::Stop;

/// The names at a worktree's top level that a session leaves behind.
pub const LITTER: [&str; 5] = [".gc", ".claude", ".agents", ".codex", ".gemini"];

/// The line that heads the names in a repository's ignore file.
const MARKER: &str = "# weforge-close: a session's files";

/// Name the litter in `repo`'s own ignore file, adding the marker and any name
/// that is missing; the file, where it was written.
pub fn exclude(env: &Env, repo: &Path) -> Result<Option<PathBuf>, Stop> {
    let common = git(env, repo, &["rev-parse", "--git-common-dir"], &[])?;
    // Git answers relative to the repository; an absolute path stands.
    let file = repo.join(common.stdout.trim()).join("info/exclude");
    let current = fs::read_to_string(&file).unwrap_or_default();
    let has = |wanted: &str| current.lines().any(|line| line == wanted);
    let missing: Vec<String> = LITTER
        .iter()
        .map(|name| format!("/{name}/"))
        .filter(|entry| !has(entry))
        .collect();
    if has(MARKER) && missing.is_empty() {
        return Ok(None);
    }
    let mut block = String::new();
    if !current.is_empty() && !current.ends_with('\n') {
        block.push('\n');
    }
    for line in [MARKER]
        .into_iter()
        .filter(|marker| !has(marker))
        .chain(missing.iter().map(String::as_str))
    {
        block.push_str(line);
        block.push('\n');
    }
    let failed = |error: std::io::Error| Stop::Failed(format!("{}: {error}", file.display()));
    fs::create_dir_all(file.parent().unwrap_or(repo)).map_err(failed)?;
    fs::write(&file, format!("{current}{block}")).map_err(failed)?;
    Ok(Some(file))
}

/// Whether every entry at the top of `dir` is a name in `LITTER`; an empty
/// directory is.
pub fn only_litter(dir: &Path) -> std::io::Result<bool> {
    for entry in std::fs::read_dir(dir)? {
        let name = entry?.file_name();
        if !LITTER.iter().any(|litter| name == *litter) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn only_litter_reads_the_top_level_alone() {
        let root = tempfile::tempdir().unwrap();

        // Nothing at all is nothing but litter.
        let empty = root.path().join("empty");
        fs::create_dir(&empty).unwrap();
        assert!(only_litter(&empty).unwrap());

        // Each of the five names, with anything below it, is litter.
        let litter = root.path().join("litter");
        for name in LITTER {
            fs::create_dir_all(litter.join(name).join("tmp")).unwrap();
            fs::write(litter.join(name).join("tmp/notes.md"), "x").unwrap();
        }
        assert!(only_litter(&litter).unwrap());

        // A file at the top that is not a name in the list is not, whatever
        // else is there; a litter name below the top does not count.
        let other = root.path().join("other");
        fs::create_dir_all(other.join(".gc")).unwrap();
        fs::write(other.join("notes.md"), "x").unwrap();
        assert!(!only_litter(&other).unwrap());
        let nested = root.path().join("nested");
        fs::create_dir_all(nested.join("src/.gc")).unwrap();
        assert!(!only_litter(&nested).unwrap());

        // A name of the list that is a file, or a near miss, is read by its
        // name alone.
        let near = root.path().join("near");
        fs::create_dir(&near).unwrap();
        fs::write(near.join(".gc"), "x").unwrap();
        assert!(only_litter(&near).unwrap());
        fs::write(near.join(".gc2"), "x").unwrap();
        assert!(!only_litter(&near).unwrap());

        // A directory that is not there is an error, not an answer.
        assert!(only_litter(&root.path().join("absent")).is_err());
    }
}
