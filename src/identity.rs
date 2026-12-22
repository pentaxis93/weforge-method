//! The name the factory's commits carry in a project on GitHub.
//!
//! In a project whose own file names GitHub, the factory's commits are the
//! App's bot's: `user.name` and `user.email` are written into the
//! repository's own git configuration, which its worktrees share. A project on
//! Radicle is left as it is.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::forge::project::{self, Forge};
use crate::github_settings::{self, Settings};
use crate::process;

/// Write the factory's identity into `repo`'s configuration where its project
/// is on GitHub, under `env`. Returns the name and address written, or `None`
/// for a project on Radicle.
pub fn write(
    repo: &Path,
    env: &HashMap<OsString, OsString>,
) -> Result<Option<(String, String)>, String> {
    // A path that is not there would read as a project that names no forge.
    if !repo.is_dir() {
        return Err(format!("{}: no such directory", repo.display()));
    }
    let forge = project::resolve(repo, None).map_err(|error| error.to_string())?;
    if forge != Forge::GitHub {
        return Ok(None);
    }
    let variable = env
        .get(OsStr::new(github_settings::VARIABLE))
        .filter(|value| !value.is_empty())
        .map(Path::new);
    let file = github_settings::settings_file(crate::forge::passwd(), variable)
        .map_err(|error| error.0)?;
    let (name, email) = Settings::active(&file).map_err(|error| error.0)?.identity();
    // Git's own variables, as a hook's environment holds them, would name
    // another configuration than `repo`'s.
    let mut env = env.clone();
    for variable in ["GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR", "GIT_CONFIG"] {
        env.remove(OsStr::new(variable));
    }
    for (key, value) in [("user.name", &name), ("user.email", &email)] {
        let args: Vec<OsString> = [
            "-C".into(),
            repo.into(),
            "config".into(),
            "--local".into(),
            key.into(),
            value.into(),
        ]
        .into_iter()
        .collect::<Vec<OsString>>();
        process::run(OsStr::new("git"), &args, repo, &env, &[])
            .map_err(|error| error.to_string())?;
    }
    Ok(Some((name, email)))
}
