//! Journal operations for external harness selectors inventoried by `check`.

use std::{fs, io};

use super::{
    apply,
    journal::{Journal, JournalStep, Operation, StepState},
    plan::{CityFacts, destination, source_roots},
};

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
    let mappings: Vec<_> = source_roots(facts)
        .map(|p| (p.clone(), destination(p, &journal.new_name)))
        .collect();
    for (path, _) in &facts.rewrites {
        let kind = if path.ends_with(".claude.json") {
            "claude"
        } else if path.ends_with(".codex/config.toml") {
            "codex-config"
        } else if path.ends_with(".gemini/antigravity-cli/settings.json") {
            "antigravity-trust"
        } else if path.ends_with(".gemini/antigravity-cli/cache/last_conversations.json") {
            "antigravity-cache"
        } else if path.ends_with(".gemini/antigravity-cli/history.jsonl") {
            "antigravity-history"
        } else if path.ends_with(".codex/state_5.sqlite") {
            "codex-db"
        } else if path.ends_with(".gemini/antigravity-cli/conversation_summaries.db") {
            "antigravity-db"
        } else if path
            .file_name()
            .is_some_and(|p| p.to_string_lossy().starts_with("rollout-"))
            && path.extension().is_some_and(|p| p == "jsonl")
        {
            "codex-rollout"
        } else if path.ends_with("events-export-cursor.json") {
            "export-cursor"
        } else if path.ends_with("supervisor.toml") {
            "export-config"
        } else {
            continue;
        };
        let mappings = if matches!(kind, "export-cursor" | "export-config") {
            vec![(
                std::path::PathBuf::from(&journal.old_name),
                std::path::PathBuf::from(&journal.new_name),
            )]
        } else {
            mappings.clone()
        };
        run(path, kind, &mappings, "preview")?;
        journal.steps.push(JournalStep {
            name: format!("carry-{kind}"),
            state: StepState::Pending,
            operation: Some(Operation::HarnessState {
                path: path.clone(),
                kind: kind.into(),
                mappings: mappings.clone(),
            }),
        });
    }
    Ok(())
}

fn run(
    path: &std::path::Path,
    kind: &str,
    mappings: &[(std::path::PathBuf, std::path::PathBuf)],
    mode: &str,
) -> io::Result<bool> {
    let python = std::env::var_os("WEFORGE_PYTHON").unwrap_or_else(|| "python3".into());
    let database_preview = mode == "preview" && matches!(kind, "codex-db" | "antigravity-db");
    let mut command = std::process::Command::new(python);
    command.args([
        "-I",
        "-c",
        if database_preview {
            include_str!("sqlite_selectors.py")
        } else {
            include_str!("harness_state.py")
        },
    ]);
    command
        .arg(path)
        .arg(if database_preview {
            if kind == "codex-db" {
                "codex"
            } else {
                "antigravity"
            }
        } else {
            kind
        })
        .arg(serde_json::to_string(mappings)?);
    if !database_preview {
        command.arg(mode);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "cannot {mode} {kind} selectors: {}",
            path.display()
        )));
    }
    if database_preview {
        let (_, collision): (bool, bool) = serde_json::from_slice(&output.stdout)?;
        if collision {
            return Err(io::Error::other(format!(
                "replacement directory selector is occupied: {}",
                path.display()
            )));
        }
    }
    if mode == "preview" {
        Ok(false)
    } else {
        Ok(serde_json::from_slice(&output.stdout)?)
    }
}

pub(super) fn execute(
    path: &std::path::Path,
    kind: &str,
    mappings: &[(std::path::PathBuf, std::path::PathBuf)],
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
    Ok(if run(path, kind, mappings, "apply")? {
        apply::StepOutcome::Done
    } else {
        apply::StepOutcome::AlreadyDone
    })
}
