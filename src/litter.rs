//! A session's litter: the directories Gas City and its providers write into a
//! session's directory.
//!
//! A directory holding nothing else is no change's work, so `hand` takes it as
//! absent.

use std::path::Path;

/// The names at a worktree's top level that a session leaves behind.
pub const LITTER: [&str; 5] = [".gc", ".claude", ".agents", ".codex", ".gemini"];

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
