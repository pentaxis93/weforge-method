//! The selector's staged workspace: a directory of the cut's own, under
//! `<city>/.gc/tmp/weforge-packet/`, holding what the selector may read and
//! nothing else. It is made from the repositories' committed blobs at the
//! commits `scan.json` pinned, so a working tree's dirt, an untracked file, an
//! ignored file or a link never enters it, and the program writes regular files
//! and directories only.
//!
//! The directory goes with its guard: `assemble::Workdir` removes it when it is
//! dropped, whether the cut ended or failed.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use super::assemble::Workdir;
use super::config::Config;
use super::inventory::Entry;
use super::matrix::{Kind, Matrix};
use super::privacy::{self, Admitted};
use super::scan::pack_dir;
use super::{Env, PacketError};

/// The directory of the program's own inputs inside the workspace.
pub const INPUTS: &str = "_packet";

/// What a cut gives the workspace, besides `scan.json`'s repositories.
pub struct Inputs<'a> {
    pub scan: &'a Path,
    pub question: &'a str,
    pub decisions: Option<&'a str>,
    pub dest: &'a str,
    pub allow_private: &'a [String],
    pub active_working: Option<&'a str>,
}

/// The workspace, and the admission its files were read under.
pub struct Staged {
    pub dir: Workdir,
    pub admitted: Admitted,
}

#[derive(Deserialize)]
struct ScanRepo {
    name: String,
    commit: String,
    #[serde(default)]
    target: bool,
}

#[derive(Deserialize)]
struct ScanHit {
    repo: String,
    path: String,
}

/// The parts of `scan.json` the workspace is made from.
#[derive(Deserialize)]
struct ScanLite {
    kind: String,
    repos: Vec<ScanRepo>,
    direct: Vec<ScanHit>,
}

fn refuse(message: impl Into<String>) -> PacketError {
    PacketError::Refused(message.into())
}

fn cannot(what: &str, error: std::io::Error) -> PacketError {
    PacketError::Failed(format!(
        "the selector's workspace cannot be made ({what}: {})",
        error.kind().to_string().to_lowercase()
    ))
}

/// Where `path` of `repo` goes in the workspace: relative, without `..` or a
/// root, and never inside the program's own directory.
fn placed(repo: &str, path: &str) -> Result<PathBuf, PacketError> {
    let inside = |text: &str| {
        let path = Path::new(text);
        !text.is_empty()
            && path
                .components()
                .all(|component| matches!(component, Component::Normal(_)))
            && path.components().next() != Some(Component::Normal(OsStr::new(INPUTS)))
    };
    if !inside(repo) || Path::new(repo).components().count() != 1 || !inside(path) {
        return Err(refuse(format!(
            "a path of {repo} cannot be placed in the selector's workspace"
        )));
    }
    Ok(Path::new(repo).join(path))
}

fn write_file(root: &Path, relative: &Path, bytes: &[u8]) -> Result<(), PacketError> {
    let file = root.join(relative);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| cannot("a directory", error))?;
    }
    // A file that is already there is never written through.
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .and_then(|mut open| open.write_all(bytes))
        .map_err(|error| cannot("a file", error))
}

/// What the workspace's `_packet/README.md` says.
fn readme(kind: Kind, dest: &str, repos: &[String]) -> String {
    format!(
        "# The cut's inputs\n\n\
         You are choosing the files a packet carries for a design question. Read \
         `{INPUTS}/question.md`, then follow `{INPUTS}/selection-rules.md`, and answer \
         with the selection as one JSON object in a fenced `json` block.\n\n\
         - `{INPUTS}/question.md`: the question.\n\
         - `{INPUTS}/operator-decisions.md`: what the operator has decided, when the \
         cut was given any.\n\
         - `{INPUTS}/scan.json`: the program's scan: the repositories and the commits \
         they were read at, the `direct` hits the program keeps whatever you choose, \
         the rule pairs, the reading lists, the ADRs and their links, and the history.\n\
         - `{INPUTS}/selection-rules.md`: the rules you follow, and the shape of the \
         selection.\n\
         - `{INPUTS}/matrix-row.toml`: the steps the question's kind takes.\n\n\
         The cut's kind is `{}`; its destination is `{dest}`. Every other directory is \
         a repository, `<repository>/<path>`, with its tracked files at the pinned \
         commit: {}.\n\
         Name a file by its repository and its path in that repository, never by a \
         path in this workspace. Nothing outside this directory is readable.\n",
        kind.name(),
        repos.join(", "),
    )
}

/// Make the workspace of the cut `inputs` describes, from `scan.json`.
pub fn make(
    env: &Env,
    city: &Path,
    config: &Config,
    inputs: &Inputs,
) -> Result<Staged, PacketError> {
    let bad = |why: String| PacketError::Failed(format!("scan.json is not valid: {why}"));
    let text = fs::read(inputs.scan).map_err(|error| {
        PacketError::Failed(format!(
            "scan.json cannot be read ({})",
            error.kind().to_string().to_lowercase()
        ))
    })?;
    let scan: ScanLite = serde_json::from_slice(&text).map_err(|error| bad(error.to_string()))?;
    let kind = Kind::ALL
        .into_iter()
        .find(|kind| kind.name() == scan.kind)
        .ok_or_else(|| bad("its kind is not one of the four".into()))?;
    let matrix = Matrix::load(&pack_dir(env)?)?;
    let rules = fs::read(pack_dir(env)?.join("skills/packet/selection-rules.md")).map_err(
        |error| {
            PacketError::Usage(format!(
                "the selection rules, skills/packet/selection-rules.md in the pack, cannot be read ({})",
                error.kind().to_string().to_lowercase()
            ))
        },
    )?;
    let row = toml::to_string(matrix.row(kind)).expect("a row serializes");

    // What the cut may read, admitted again, and each repository read at the
    // commit the scan pinned.
    let dest = config.dest(inputs.dest);
    let named = scan
        .repos
        .iter()
        .filter(|repo| repo.target)
        .map(|repo| config.target(&repo.name))
        .collect::<Result<Vec<_>, _>>()?;
    let admitted = privacy::admit(env, city, config, Some(&dest), &named, inputs.allow_private)?;
    let mut files: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    for repo in &scan.repos {
        let member = admitted
            .member(&repo.name)
            .ok_or_else(|| refuse(format!("{} is not admitted on this cut", repo.name)))?;
        let pinned = admitted.pin_member(env, config, member, inputs.active_working)?;
        if pinned.commit != repo.commit {
            return Err(refuse(format!("{} moved since the scan", repo.name)));
        }
        // A repository of the cut gives its whole inventory; one that holds a
        // dependency hit and nothing else gives those files alone.
        let hits: BTreeSet<&str> = scan
            .direct
            .iter()
            .filter(|hit| hit.repo == repo.name)
            .map(|hit| hit.path.as_str())
            .collect();
        let taken: Vec<&Entry> = pinned
            .files
            .iter()
            .filter(|entry| member.in_cut || hits.contains(entry.path.as_str()))
            .collect();
        let bytes = pinned.read_blobs(env, &taken)?;
        for (entry, bytes) in taken.into_iter().zip(bytes) {
            files.push((placed(&repo.name, &entry.path)?, bytes));
        }
    }

    // Everything is checked; now the directory is made.
    let dir = Workdir::new(city, "stage")?;
    let root = dir.path();
    for (relative, bytes) in &files {
        write_file(root, relative, bytes)?;
    }
    let names: Vec<String> = scan.repos.iter().map(|repo| repo.name.clone()).collect();
    let own = |name: &str| Path::new(INPUTS).join(name);
    write_file(root, &own("question.md"), inputs.question.as_bytes())?;
    if let Some(decisions) = inputs.decisions {
        write_file(root, &own("operator-decisions.md"), decisions.as_bytes())?;
    }
    write_file(root, &own("scan.json"), &text)?;
    write_file(root, &own("selection-rules.md"), &rules)?;
    write_file(
        root,
        &own("matrix-row.toml"),
        format!("kind = \"{}\"\n{row}", kind.name()).as_bytes(),
    )?;
    write_file(
        root,
        &own("README.md"),
        readme(kind, inputs.dest, &names).as_bytes(),
    )?;
    Ok(Staged { dir, admitted })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_placed_under_its_repository() {
        assert_eq!(
            placed("site", "docs/a.md").unwrap(),
            Path::new("site/docs/a.md")
        );
    }

    #[test]
    fn an_unplaceable_path_is_refused_with_exit_3() {
        for (repo, path) in [
            ("site", "/etc/passwd"),
            ("site", "../infra/deploy.nix"),
            ("site", "a/../../b"),
            ("site", "_packet/scan.json"),
            ("site", ""),
            ("_packet", "a.md"),
            ("a/b", "c.md"),
            ("..", "c.md"),
        ] {
            let error = placed(repo, path).unwrap_err();
            assert_eq!(error.exit_code(), 3, "{repo}:{path}");
        }
    }

    #[test]
    fn a_file_is_never_written_through_an_existing_one() {
        let dir = tempfile::tempdir().unwrap();
        write_file(dir.path(), Path::new("a/b.md"), b"one").unwrap();
        assert!(write_file(dir.path(), Path::new("a/b.md"), b"two").is_err());
        assert_eq!(fs::read(dir.path().join("a/b.md")).unwrap(), b"one");
    }
}
