//! Running external programs with a fixed environment and exit-status policy.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::Path;
use std::process::Command;

/// What a finished program wrote and how it exited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

/// A program that could not run, or exited with a status the caller did not allow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandError {
    pub program: String,
    pub status: i32,
    pub output: String,
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} exited {}: {}",
            self.program,
            self.status,
            self.output.trim()
        )
    }
}

impl std::error::Error for CommandError {}

/// Run `program` in `cwd` with exactly `env` (nothing is inherited) and return
/// its output when its status is 0 or one of `allowed`. A program that cannot
/// be started, or is killed by a signal, is an error with status -1.
pub fn run(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
    allowed: &[i32],
) -> Result<Output, CommandError> {
    let name = program.to_string_lossy().into_owned();
    let result = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .envs(env)
        .output()
        .map_err(|error| CommandError {
            program: name.clone(),
            status: -1,
            output: error.to_string(),
        })?;
    let output = Output {
        status: result.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&result.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&result.stderr).into_owned(),
    };
    if output.status == 0 || allowed.contains(&output.status) {
        Ok(output)
    } else {
        Err(CommandError {
            program: name,
            status: output.status,
            output: format!("{}{}", output.stdout, output.stderr),
        })
    }
}

/// Run `program` in `cwd` with exactly `env` and the terminal of this process,
/// nothing captured, and return its exit status. For a program that takes the
/// terminal over, such as a tmux client. A program that cannot be started, or
/// is killed by a signal, is an error with status -1.
pub fn run_attached(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
) -> Result<i32, CommandError> {
    let name = program.to_string_lossy().into_owned();
    let status = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .envs(env)
        .status()
        .map_err(|error| CommandError {
            program: name.clone(),
            status: -1,
            output: error.to_string(),
        })?;
    status.code().ok_or(CommandError {
        program: name,
        status: -1,
        output: "killed by a signal".into(),
    })
}
