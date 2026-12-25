//! `deps`: find the readers of a renamed name. Each pattern is searched as a
//! fixed string at the pinned commit of every repository the cut may read. A
//! repository the cut may not read is not searched.

use std::collections::BTreeSet;
use std::path::Path;

use super::config::Config;
use super::git::git;
use super::inventory::Pinned;
use super::privacy::{Admitted, Member};
use super::{Env, PacketError};

/// A reader of a pattern, in a repository the cut may read.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reader {
    pub repo: String,
    pub path: String,
    pub pattern: String,
}

/// What the search found.
#[derive(Debug, Default)]
pub struct Readers {
    /// Readers in the repositories the cut may read, once each.
    pub hits: BTreeSet<Reader>,
    /// The pin of each admitted repository outside the cut that holds a reader,
    /// in name order.
    pub pinned: Vec<(Member, Pinned)>,
}

impl Readers {
    /// The recorded readers as `<repo>:<path>`, sorted and without repeats.
    pub fn lines(&self) -> Vec<String> {
        self.hits
            .iter()
            .map(|hit| format!("{}:{}", hit.repo, hit.path))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

/// Refuse a pattern that would match everything or that `git grep` would read
/// as several (exit `2`).
pub fn check(patterns: &[String]) -> Result<(), PacketError> {
    for pattern in patterns {
        if pattern.trim().is_empty() {
            return Err(PacketError::Usage("a search pattern is empty".into()));
        }
        if pattern.contains(['\n', '\0']) {
            return Err(PacketError::Usage(
                "a search pattern holds a line break".into(),
            ));
        }
    }
    Ok(())
}

/// The paths of `repo` at `commit` that hold `pattern`.
fn grep_paths(
    env: &Env,
    repo: &Path,
    commit: &str,
    pattern: &str,
) -> Result<Vec<String>, PacketError> {
    let output = git(
        env,
        repo,
        &["grep", "-z", "-l", "-F", "-e", pattern, commit, "--"],
        None,
        &[1],
    )?;
    // With a revision, git prefixes each name with `<revision>:`.
    let prefix = format!("{commit}:");
    Ok(output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .filter_map(|name| {
            String::from_utf8_lossy(name)
                .strip_prefix(&prefix)
                .map(str::to_string)
        })
        .collect())
}

/// Search `patterns` through what `admitted` allows: the readers in the
/// inventory of every admitted repository, so that what the gate drops stays
/// out.
pub fn search(
    env: &Env,
    config: &Config,
    admitted: &Admitted,
    active_working: Option<&str>,
    patterns: &[String],
) -> Result<Readers, PacketError> {
    check(patterns)?;
    let mut readers = Readers::default();
    if patterns.is_empty() {
        return Ok(readers);
    }
    for member in &admitted.members {
        let pinned = admitted.pin_member(env, config, member, active_working)?;
        let mut found = false;
        for pattern in patterns {
            for path in grep_paths(env, &pinned.path, &pinned.commit, pattern)? {
                if pinned.has(&path) {
                    found = true;
                    readers.hits.insert(Reader {
                        repo: member.name.clone(),
                        path,
                        pattern: pattern.clone(),
                    });
                }
            }
        }
        // A repository outside the cut that holds a reader is pinned all the
        // same, so that the gate and `assemble` check the hit against its commit.
        if found && !member.in_cut {
            readers.pinned.push((member.clone(), pinned));
        }
    }
    Ok(readers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_that_matches_everything_or_several_things_is_refused() {
        assert!(check(&["name".into()]).is_ok());
        for bad in ["", "  ", "a\nb"] {
            let error = check(&[bad.to_string()]).unwrap_err();
            assert_eq!(error.exit_code(), 2, "{bad:?}");
        }
    }

    #[test]
    fn readers_are_listed_once_per_path_in_order() {
        let mut readers = Readers::default();
        for (repo, path, pattern) in [("b", "x", "p"), ("a", "y", "p"), ("a", "y", "q")] {
            readers.hits.insert(Reader {
                repo: repo.into(),
                path: path.into(),
                pattern: pattern.into(),
            });
        }
        assert_eq!(readers.lines(), ["a:y", "b:x"]);
    }
}
