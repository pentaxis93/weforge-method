//! Carry a notebook by location, editing only its city header. No notebook
//! contents are captured in the move journal or returned in errors.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use super::apply::StepOutcome;
use super::journal::{Journal, JournalStep, Operation, SavedFile, StepState};
use super::plan::{CityFacts, rebase};

fn error(path: &Path) -> io::Error {
    io::Error::other(format!("cannot carry notebook at {}", path.display()))
}

fn git(path: &Path, args: &[&str]) -> io::Result<Vec<u8>> {
    let output = Command::new("git").current_dir(path).args(args).output()?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(error(path))
    }
}

/// Locate a single city header before the closing front-matter delimiter. Read
/// one byte at a time so buffering cannot pull private body text into memory.
fn header(path: &Path, city: &Path) -> io::Result<Option<(u64, u64)>> {
    let mut input = File::open(path)?;
    let mut offset = 0;
    let mut first = true;
    let expected = format!("city: {}", city.display());
    let mut found = None;
    while offset < 65536 {
        let start = offset;
        let mut line = Vec::new();
        loop {
            let mut byte = [0];
            if input.read(&mut byte)? == 0 {
                return Err(error(path));
            }
            offset += 1;
            if byte[0] == b'\n' {
                break;
            }
            line.push(byte[0]);
            if offset >= 65536 {
                return Err(error(path));
            }
        }
        // Match the startup reader's `sed '1d;/^---$/,$d'` boundary.
        if first {
            first = false;
            continue;
        }
        if line == b"---" {
            return Ok(found);
        } else if line == expected.as_bytes() {
            if found.is_some() {
                return Err(error(path));
            }
            found = Some((start, offset));
        }
    }
    Err(error(path))
}

pub(super) fn append_steps(j: &mut Journal, facts: &CityFacts, name: &str) -> io::Result<()> {
    let mut notebooks = BTreeSet::new();
    if let Some(state) = &facts.state {
        let notebook = state.join("liaison-notebook");
        if notebook.is_dir() {
            notebooks.insert(notebook);
        }
    }
    let agents = facts.city.join(".gc/agents");
    let mut pointers = Vec::new();
    if agents.is_dir() {
        for entry in fs::read_dir(agents)? {
            let pointer = entry?.path().join(".liaison-notebook");
            if !pointer.is_file() {
                continue;
            }
            let bytes = fs::read(&pointer)?;
            let text = std::str::from_utf8(&bytes).map_err(|_| error(&pointer))?;
            let place = PathBuf::from(text.trim_end_matches('\n'));
            if !place.is_absolute() || text.lines().count() != 1 {
                return Err(error(&pointer));
            }
            if !place.is_dir() {
                return Err(error(&place));
            }
            notebooks.insert(place.clone());
            pointers.push((pointer, place, bytes));
        }
    }
    for notebook in notebooks {
        if header(&notebook.join("index.md"), &facts.city)?.is_none() {
            // A pointer to another city's notebook is never permission to edit it.
            return Err(error(&notebook));
        }
        let prefix = git(&notebook, &["rev-parse", "--show-prefix"])?;
        if prefix != b"\n" && !prefix.is_empty() {
            return Err(error(&notebook));
        }
        git(&notebook, &["rev-parse", "--verify", "HEAD"])?;
        if !git(
            &notebook,
            &["status", "--porcelain", "--untracked-files=no"],
        )?
        .is_empty()
        {
            return Err(error(&notebook));
        }
        j.steps.push(JournalStep {
            name: format!(
                "carry-notebook {}",
                rebase(&notebook, facts, name).display()
            ),
            state: StepState::Pending,
            operation: Some(Operation::Notebook {
                path: rebase(&notebook, facts, name),
                before: facts.city.clone(),
                after: j.new_path.clone(),
            }),
        });
        for (pointer, place, bytes) in &pointers {
            if place != &notebook {
                continue;
            }
            let next = rebase(place, facts, name);
            if next == *place {
                continue;
            }
            j.steps.push(JournalStep {
                name: "carry-notebook-pointer".into(),
                state: StepState::Pending,
                operation: Some(Operation::File {
                    saved: SavedFile {
                        path: rebase(pointer, facts, name),
                        bytes: bytes.clone(),
                        mode: fs::metadata(pointer)?.permissions().mode() & 0o7777,
                    },
                    after: format!("{}\n", next.display()).into_bytes(),
                }),
            });
        }
    }
    Ok(())
}

// copy_file_range keeps all bytes outside the selected header in the kernel.
// They are never decoded, logged, or saved as notebook-content snapshots.
fn copy_range(input: &File, output: &File, start: u64, length: u64) -> io::Result<()> {
    let mut offset = start as libc::off64_t;
    let mut left = length;
    while left > 0 {
        // SAFETY: both descriptors stay open for the call, offset points to a
        // live off64_t, and the bounded count needs no userspace buffer.
        let count = unsafe {
            libc::copy_file_range(
                input.as_raw_fd(),
                &mut offset,
                output.as_raw_fd(),
                std::ptr::null_mut(),
                left.min(1024 * 1024) as usize,
                0,
            )
        };
        if count < 0 {
            return Err(io::Error::last_os_error());
        }
        if count == 0 {
            return Err(io::Error::other("short notebook copy"));
        }
        left -= count as u64;
    }
    Ok(())
}

pub(super) fn execute(
    path: &Path,
    before: &Path,
    after: &Path,
    inverse: bool,
) -> io::Result<StepOutcome> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let (before, after) = if inverse {
        (after, before)
    } else {
        (before, after)
    };
    // A crash before publication may leave a private copy. Remove only regular
    // files with this operation's numeric temporary-name format, without reading.
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        let stale = name
            .to_str()
            .and_then(|name| name.strip_prefix(".city-move-"))
            .and_then(|name| name.split_once('-'))
            .is_some_and(|(pid, serial)| {
                pid.parse::<u32>().is_ok() && serial.parse::<u64>().is_ok()
            });
        if stale && entry.file_type()?.is_file() {
            fs::remove_file(entry.path())?;
        }
    }
    let index = path.join("index.md");
    let mut outcome = StepOutcome::AlreadyDone;
    if let Some((start, end)) = header(&index, before)? {
        let input = File::open(&index)?;
        let metadata = input.metadata()?;
        let remaining = metadata.len().checked_sub(end).ok_or_else(|| error(path))?;
        let temporary = path.join(format!(
            ".city-move-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let result = (|| {
            let mut output = OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(&temporary)?;
            copy_range(&input, &output, 0, start)?;
            writeln!(output, "city: {}", after.display())?;
            copy_range(&input, &output, end, remaining)?;
            output.set_permissions(metadata.permissions())?;
            output.sync_all()?;
            fs::rename(&temporary, &index)?;
            File::open(path)?.sync_all()
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result?;
        outcome = StepOutcome::Done;
    } else if header(&index, after)?.is_none() {
        return Err(error(path));
    }
    let subject = format!("move: the city is at {}", after.display());
    let diff = Command::new("git")
        .current_dir(path)
        .args(["diff", "HEAD", "--quiet", "--", "index.md"])
        .status()?;
    if diff.code() == Some(1) {
        git(
            path,
            &[
                "commit", "--quiet", "--only", "-m", &subject, "--", "index.md",
            ],
        )?;
        outcome = StepOutcome::Done;
    } else if !diff.success() {
        return Err(error(path));
    }
    // Read back only the same header; Git, using the repository's configured
    // identity, owns the commit. Replaying a committed step adds no new commit.
    if header(&index, after)?.is_none() {
        return Err(error(path));
    }
    Ok(outcome)
}

/// The lifecycle readback uses the same bounded header reader as migration.
pub(super) fn verify(path: &Path, city: &Path) -> io::Result<()> {
    if header(path, city)?.is_none() {
        return Err(error(path));
    }
    Ok(())
}
