//! Journal operations for external harness selectors inventoried by `check`.

use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Output,
};

use super::{
    apply,
    journal::{HarnessKind, Journal, JournalStep, Operation, StepState},
    plan::{CityFacts, RewriteKind, destination, source_roots},
};

// Observation, preflight and application use the same address/collision rules.
// Concatenation keeps isolated Python execution independent of import paths.
pub(super) const SELECTORS: &str = concat!(
    include_str!("selector_addresses.py"),
    "\n",
    include_str!("sqlite_selectors.py"),
    "\n",
    include_str!("harness_state.py"),
);

/// Append directory renames and typed selector edits after city operations.
/// Preview validates destinations without changing the inventoried stores.
pub(super) fn append_steps(journal: &mut Journal, facts: &CityFacts) -> io::Result<()> {
    for (from, to) in &facts.harness_moves {
        match fs::symlink_metadata(to) {
            Ok(_) => {
                return Err(io::Error::other(format!(
                    "harness destination is occupied: {}",
                    to.display()
                )));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        apply::rename(journal, from, to.clone())?;
    }
    let roots: Vec<_> = source_roots(facts)
        .map(|p| (p.clone(), destination(p, &journal.new_name)))
        .collect();
    for (path, kind, _) in &facts.rewrites {
        let kind = match kind {
            RewriteKind::Harness(kind) => *kind,
            RewriteKind::CityRecord | RewriteKind::Hook | RewriteKind::Notebook => continue,
        };
        let mappings = match kind {
            HarnessKind::ExportCursor | HarnessKind::ExportConfig => vec![(
                PathBuf::from(&journal.old_name),
                PathBuf::from(&journal.new_name),
            )],
            HarnessKind::Claude
            | HarnessKind::CodexConfig
            | HarnessKind::CodexRollout
            | HarnessKind::CodexDb
            | HarnessKind::AntigravityTrust
            | HarnessKind::AntigravityCache
            | HarnessKind::AntigravityHistory
            | HarnessKind::AntigravityDb => roots.clone(),
        };
        preview(path, kind, &mappings)?;
        journal.steps.push(JournalStep {
            name: format!("carry-{}", kind.as_str()),
            state: StepState::Pending,
            operation: Some(Operation::HarnessState {
                path: path.clone(),
                kind,
                mappings,
            }),
        });
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Mode {
    Preview,
    Readback,
    Discovery,
    Apply,
}
impl Mode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Preview => "preview",
            Self::Readback => "readback",
            Self::Discovery => "discovery",
            Self::Apply => "apply",
        }
    }
}

// Only fixed refusal codes cross the subprocess boundary. Unexpected parser or
// database errors may contain private values and must never be forwarded.
pub(super) fn refusal(stderr: &[u8]) -> Option<&str> {
    match std::str::from_utf8(stderr).ok()?.trim() {
        code @ ("selector-map-not-object"
        | "replacement-selector-occupied"
        | "unsupported-toml-path-key"
        | "invalid-json-object"
        | "invalid-json-separator"
        | "invalid-json-array"
        | "unsupported-export-section"
        | "missing-export-city-list"
        | "unsupported-export-cities"
        | "missing-codex-session-metadata"
        | "unsupported-selector-kind"
        | "replacement-directory-selector-occupied"
        | "missing-directory-selector-column"
        | "selector-file-changing"
        | "directory-index-changing"
        | "python-tomllib-unavailable") => Some(code),
        _ => None,
    }
}

fn run(
    path: &Path,
    kind: HarnessKind,
    mappings: &[(PathBuf, PathBuf)],
    mode: Mode,
) -> io::Result<Output> {
    let python = std::env::var_os("WEFORGE_PYTHON").unwrap_or_else(|| "python3".into());
    let output = std::process::Command::new(python)
        .args(["-I", "-c", SELECTORS])
        .arg(path)
        .arg(kind.as_str())
        .arg(serde_json::to_string(mappings)?)
        .arg(mode.as_str())
        .output()?;
    if !output.status.success() {
        let reason = refusal(&output.stderr)
            .map(|code| format!(" ({code})"))
            .unwrap_or_default();
        return Err(io::Error::other(format!(
            "cannot {} {} selectors: {}{reason}",
            mode.as_str(),
            kind.as_str(),
            path.display()
        )));
    }
    Ok(output)
}

fn preview(path: &Path, kind: HarnessKind, mappings: &[(PathBuf, PathBuf)]) -> io::Result<()> {
    run(path, kind, mappings, Mode::Preview)?;
    Ok(())
}

pub(super) fn execute(
    path: &Path,
    kind: &HarnessKind,
    mappings: &[(PathBuf, PathBuf)],
    inverse: bool,
) -> io::Result<apply::StepOutcome> {
    let reversed;
    let mappings = if inverse {
        reversed = mappings
            .iter()
            .map(|(old, new)| (new.clone(), old.clone()))
            .collect::<Vec<_>>();
        &reversed
    } else {
        mappings
    };
    let output = run(path, *kind, mappings, Mode::Apply)?;
    Ok(if serde_json::from_slice::<bool>(&output.stdout)? {
        apply::StepOutcome::Done
    } else {
        apply::StepOutcome::AlreadyDone
    })
}

/// Check for stale directory selectors. The lifecycle separately checks that
/// every previously owned selector is still discoverable.
pub(super) fn verify(
    path: &Path,
    kind: HarnessKind,
    mappings: &[(PathBuf, PathBuf)],
    inverse: bool,
) -> io::Result<()> {
    let reversed: Vec<_> = mappings
        .iter()
        .map(|(a, b)| (b.clone(), a.clone()))
        .collect();
    let stale = if inverse { &reversed[..] } else { mappings };
    let changed: bool = serde_json::from_slice(&run(path, kind, stale, Mode::Readback)?.stdout)?;
    if changed {
        return Err(io::Error::other(format!(
            "harness discovery readback differs: {}",
            path.display()
        )));
    }
    Ok(())
}

/// Fingerprint selectors individually so unrelated additions cannot mask loss.
/// Legacy journal digests remain readable and keep their original comparison.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub(super) enum Discovery {
    Legacy(String),
    Selectors {
        digest: String,
        selectors: std::collections::BTreeSet<String>,
    },
}

impl Discovery {
    pub(super) fn retains(&self, before: &Self) -> bool {
        match (self, before) {
            (
                Self::Selectors { selectors, .. },
                Self::Selectors {
                    selectors: expected,
                    ..
                },
            ) => expected.is_subset(selectors),
            (Self::Selectors { digest, .. }, Self::Legacy(expected)) => digest == expected,
            _ => false,
        }
    }
}

/// Only hashes of selectors cross the helper boundary; no stored payload does.
pub(super) fn discovery(
    path: &Path,
    kind: HarnessKind,
    mappings: &[(PathBuf, PathBuf)],
) -> io::Result<Discovery> {
    let signature: Discovery =
        serde_json::from_slice(&run(path, kind, mappings, Mode::Discovery)?.stdout)?;
    let valid = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
    if !matches!(&signature, Discovery::Selectors { digest, selectors } if valid(digest) && selectors.iter().all(|s| valid(s)))
    {
        return Err(io::Error::other("invalid harness discovery fingerprint"));
    }
    Ok(signature)
}
