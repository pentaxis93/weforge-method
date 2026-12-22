//! Which forge a project is on, as its own committed file says.
//!
//! The file is `.weforge/config.toml` at the top of the working tree `--repo`
//! names, as that tree holds it, and it is read without running git. A project
//! with no file, no `[forge]` table or no `name` is on Radicle. A file that is
//! there and cannot be understood is an error, never a default.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{Result, failed};

/// A forge an adapter serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forge {
    Radicle,
    GitHub,
}

impl Forge {
    fn named(name: &str) -> Option<Forge> {
        match name {
            "radicle" => Some(Forge::Radicle),
            "github" => Some(Forge::GitHub),
            _ => None,
        }
    }
}

/// The forge `explicit` names, or without it the one `repo`'s project names.
/// With `explicit` the file is not read.
pub fn resolve(repo: &Path, explicit: Option<&str>) -> Result<Forge> {
    if let Some(name) = explicit {
        return match Forge::named(name) {
            Some(forge) => Ok(forge),
            None => failed(format!("no adapter for forge {name}")),
        };
    }
    let Some(top) = top_of(repo) else {
        return Ok(Forge::Radicle);
    };
    let file = top.join(".weforge/config.toml");
    let shown = file.display();
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Forge::Radicle),
        Err(error) => return failed(format!("{shown}: {error}")),
    };
    let config: toml::Table = match text.parse() {
        Ok(config) => config,
        Err(error) => {
            let error: toml::de::Error = error;
            return failed(format!("{shown}: {}", error.message()));
        }
    };
    let Some(forge) = config.get("forge") else {
        return Ok(Forge::Radicle);
    };
    let Some(table) = forge.as_table() else {
        return failed(format!("{shown}: forge is a table, [forge], not {forge}"));
    };
    let Some(name) = table.get("name") else {
        return Ok(Forge::Radicle);
    };
    match name.as_str().and_then(Forge::named) {
        Some(forge) => Ok(forge),
        None => {
            let value = name
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| name.to_string());
            failed(format!(
                "{shown}: the forge is github or radicle, not {value}"
            ))
        }
    }
}

/// The top of the working tree that holds `repo`: the first directory, from
/// `repo` upward, holding a `.git`, which in a worktree is a file.
fn top_of(repo: &Path) -> Option<PathBuf> {
    let repo = repo.canonicalize().ok()?;
    repo.ancestors()
        .find(|dir| dir.join(".git").exists())
        .map(Path::to_path_buf)
}
