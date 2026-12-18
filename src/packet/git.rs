//! `git` calls on raw bytes. The program runs `git` itself, with the caller's
//! environment, and reads standard output as bytes: `crate::process::run` reads
//! text, which would corrupt a blob's bytes in `git cat-file --batch`.

use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

use super::{Env, PacketError};

/// What a `git` call returned: its exit code and its standard output.
#[derive(Debug)]
pub struct Output {
    pub code: i32,
    pub stdout: Vec<u8>,
}

/// Run `git -C <repo> <args>` with `stdin` as its standard input, if given.
/// Exit `0` is always accepted; any other exit code must be in `allowed`
/// (`git grep` exits `1` when nothing matches, so its callers allow `1`).
/// Standard error is dropped. A failure is `PacketError::Failed`, naming the
/// repository by its directory's name and the git verb, never a path.
pub fn git(
    env: &Env,
    repo: &Path,
    args: &[&str],
    stdin: Option<&[u8]>,
    allowed: &[i32],
) -> Result<Output, PacketError> {
    let verb = args
        .iter()
        .find(|argument| !argument.starts_with('-'))
        .copied()
        .unwrap_or("git");
    let name = repo
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("the repository");
    let failed = |why: &str| PacketError::Failed(format!("git {verb} in {name}: {why}"));

    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(repo)
        .args(args)
        .env_clear()
        .envs(env)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(|_| failed("git did not start"))?;
    let writer = stdin.map(|bytes| {
        let mut pipe = child.stdin.take().expect("a piped standard input");
        let bytes = bytes.to_vec();
        thread::spawn(move || {
            // A git that stops reading early closes the pipe; its exit code
            // says what happened.
            let _ = pipe.write_all(&bytes);
        })
    });
    let output = child
        .wait_with_output()
        .map_err(|_| failed("git did not finish"))?;
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    let code = output
        .status
        .code()
        .ok_or_else(|| failed("git was stopped by a signal"))?;
    if code != 0 && !allowed.contains(&code) {
        return Err(failed(&format!("exit {code}")));
    }
    Ok(Output {
        code,
        stdout: output.stdout,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Env {
        std::env::vars_os().collect()
    }

    fn repository() -> tempfile::TempDir {
        let dir = tempfile::Builder::new()
            .prefix("weforge-packet-git-")
            .tempdir()
            .unwrap();
        git(&env(), dir.path(), &["init", "--quiet"], None, &[]).unwrap();
        std::fs::write(dir.path().join("a.txt"), [0xff, 0x00, b'x', b'\n']).unwrap();
        git(&env(), dir.path(), &["add", "a.txt"], None, &[]).unwrap();
        dir
    }

    #[test]
    fn standard_output_comes_back_as_raw_bytes() {
        let dir = repository();
        let hashed = git(
            &env(),
            dir.path(),
            &["hash-object", "-w", "--stdin"],
            Some(&[0xff, 0x00, b'x', b'\n']),
            &[],
        )
        .unwrap();
        let id = String::from_utf8(hashed.stdout).unwrap().trim().to_string();
        let blob = git(&env(), dir.path(), &["cat-file", "blob", &id], None, &[]).unwrap();
        assert_eq!(blob.code, 0);
        assert_eq!(blob.stdout, [0xff, 0x00, b'x', b'\n']);
    }

    #[test]
    fn an_allowed_exit_code_is_returned_and_any_other_is_a_failure() {
        let dir = repository();
        let none = git(&env(), dir.path(), &["grep", "-q", "absent"], None, &[1]).unwrap();
        assert_eq!(none.code, 1);
        assert!(none.stdout.is_empty());
        let error = git(&env(), dir.path(), &["grep", "-q", "absent"], None, &[]).unwrap_err();
        assert_eq!(error.exit_code(), 1);
    }

    #[test]
    fn a_failure_names_the_verb_and_the_repository_but_no_path() {
        let dir = repository();
        let name = dir
            .path()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let error = git(&env(), dir.path(), &["cat-file", "blob", "0000"], None, &[]).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("cat-file"), "{message}");
        assert!(message.contains(&name), "{message}");
        let parent = dir.path().parent().unwrap().to_str().unwrap();
        assert!(!message.contains(&format!("{parent}/")), "{message}");
    }
}
