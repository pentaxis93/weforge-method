//! `deps`: find the readers of a renamed name. Each pattern is searched as a
//! fixed string at the pinned commit of every repository the cut may read, and
//! every public reader is recorded. A repository the cut may not read is
//! searched only for whether any reader exists, and the answer is one boolean:
//! the search's output is reduced to it in memory and dropped, so no name, path,
//! line or count of a private repository leaves this module.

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
    /// Whether some repository the cut may not read has a reader. Nothing else
    /// of it is kept.
    pub out_of_reach: bool,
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

/// Whether the whole tracked tree of `repo` holds `pattern`. Nothing but the
/// exit code is read, and a failure names nothing of the repository.
fn grep_any(env: &Env, repo: &Path, pattern: &str) -> Result<bool, PacketError> {
    git(
        env,
        repo,
        &["grep", "-q", "-F", "-e", pattern, "HEAD", "--"],
        None,
        &[1],
    )
    .map(|output| output.code == 0)
    .map_err(|_| PacketError::Failed("a local dependency scan could not run".into()))
}

/// Search `patterns` through what `admitted` allows: the public readers of every
/// admitted repository (in its inventory, so what the gate drops stays out), and
/// the existence of readers beyond reach.
///
/// The beyond-reach search runs in a repository only when its `local_dep_scan`
/// is set. It covers the whole tracked tree of a private repository and of an
/// app-reachable one the cut does not authorize, and the paths outside the
/// allow-list and the boundary of one it does.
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

    // Every repository the search would read beyond reach, before any is read.
    let mut beyond: Vec<&Path> = Vec::new();
    for entry in config.repos.values() {
        if !entry.public && entry.local_dep_scan {
            beyond.push(&entry.path);
        }
    }
    for (name, entry) in &config.app_reachable {
        let authorized = admitted.member(name).is_some_and(|member| member.private);
        if entry.local_dep_scan && !authorized {
            beyond.push(&entry.path);
        }
    }
    // One inside a place the cut must never read is refused, as `admit` refuses
    // an admitted one. The message names neither the repository nor its path.
    if beyond.iter().any(|path| admitted.covers(path)) {
        return Err(PacketError::Refused(
            "a configured repository is inside a never-included place".into(),
        ));
    }

    for member in &admitted.members {
        let pinned = admitted.pin_member(env, config, member, active_working)?;
        // An authorized repository whose `local_dep_scan` is unset is read for
        // its inventory alone.
        let beyond_allow_list = member.private && config.app_reachable[&member.name].local_dep_scan;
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
                } else if beyond_allow_list && admitted.forbidden(member, &path).is_none() {
                    // Outside the allow-list or the boundary of a repository
                    // the cut may read in part. A path the gate refuses
                    // whatever the configuration says counts for nothing, as
                    // it does in a public repository.
                    readers.out_of_reach = true;
                }
            }
        }
        // A repository outside the cut that holds a reader is pinned all the
        // same, so that the gate and `assemble` check the hit against its commit.
        if found && !member.in_cut {
            readers.pinned.push((member.clone(), pinned));
        }
    }

    for path in beyond {
        if readers.out_of_reach {
            break;
        }
        for pattern in patterns {
            if grep_any(env, path, pattern)? {
                readers.out_of_reach = true;
                break;
            }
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
