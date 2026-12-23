//! Running external programs with a fixed environment and exit-status policy.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io::{BufRead, BufReader, Read, Write};
use std::ops::ControlFlow;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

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

/// The command that runs `program` with exactly `env`. `bd` sends usage
/// metrics unless it is told not to, and keeps their marks in the home of
/// whoever ran it, so a program that runs it itself hands it the default the
/// factory's `gc` hands on, where the environment says nothing.
fn command(program: &OsStr, env: &HashMap<OsString, OsString>) -> Command {
    let mut command = Command::new(program);
    command.env_clear().envs(env);
    if Path::new(program).file_name() == Some(OsStr::new("bd"))
        && !env.contains_key(OsStr::new("DO_NOT_TRACK"))
    {
        command.env("DO_NOT_TRACK", "1");
    }
    command
}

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
    let result = command(program, env)
        .args(args)
        .current_dir(cwd)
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

/// [`run`], also forwarding both output streams to the supplied writers as bytes
/// arrive. Each writer is flushed after every chunk, including partial lines.
/// Capturing continues even if this process's output cannot be written.
pub fn run_streaming(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
    allowed: &[i32],
    stdout_sink: impl Write + Send,
    stderr_sink: impl Write + Send,
) -> Result<Output, CommandError> {
    let name = program.to_string_lossy().into_owned();
    let failed = |error: std::io::Error| CommandError {
        program: name.clone(),
        status: -1,
        output: error.to_string(),
    };
    let mut child = command(program, env)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(&failed)?;
    let stdout = child.stdout.take().expect("piped standard output");
    let stderr = child.stderr.take().expect("piped standard error");
    let (status, stdout, stderr) = thread::scope(|scope| {
        let stdout = scope.spawn(|| forward(stdout, stdout_sink));
        let stderr = scope.spawn(|| forward(stderr, stderr_sink));
        (
            child.wait(),
            stdout.join().expect("stdout reader panicked"),
            stderr.join().expect("stderr reader panicked"),
        )
    });
    let output = Output {
        status: status.map_err(&failed)?.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&stdout.map_err(&failed)?).into_owned(),
        stderr: String::from_utf8_lossy(&stderr.map_err(&failed)?).into_owned(),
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

/// Drain a pipe while forwarding its bytes and retaining an exact copy.
fn forward(mut pipe: impl Read, mut sink: impl Write) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut chunk = [0; 8192];
    loop {
        let size = match pipe.read(&mut chunk) {
            Ok(0) => return Ok(bytes),
            Ok(size) => size,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        bytes.extend_from_slice(&chunk[..size]);
        let _ = sink.write_all(&chunk[..size]);
        let _ = sink.flush();
    }
}

/// The time by which every bounded program this process starts must end,
/// where a caller that bounds its own run has set one ([`end_by`]).
static DEADLINE: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Bound every later [`run_bounded`] of this process by `at` as well as by its
/// own timeout, so that a program cut short by its own time leaves no read
/// running past it. The first deadline set holds.
pub fn end_by(at: Instant) {
    let _ = DEADLINE.set(at);
}

/// How often a bounded program is asked whether it has finished.
const POLL: Duration = Duration::from_millis(10);

/// How long a program that has exited is given to close its output after the
/// deadline: a descendant that kept the pipes open is not waited for.
const GRACE: Duration = Duration::from_secs(1);

/// [`run`], within `timeout` and any deadline [`end_by`] set, with `stdin`
/// (none: an empty, closed input) written to the program's standard input.
/// The program runs in a process group of its own, and at the timeout the
/// whole group is killed; the result
/// is then an error with status -1 and the output `timed out after <n>s`. A
/// program killed by a signal is an error with status -1 and the output
/// `killed by a signal`, without what it wrote.
pub fn run_bounded(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
    allowed: &[i32],
    stdin: Option<&[u8]>,
    timeout: Duration,
) -> Result<Output, CommandError> {
    let name = program.to_string_lossy().into_owned();
    let failed = |output: String| CommandError {
        program: name.clone(),
        status: -1,
        output,
    };
    let timeout = DEADLINE.get().map_or(timeout, |at| {
        timeout.min(at.saturating_duration_since(Instant::now()))
    });
    let timed_out = || failed(format!("timed out after {}s", timeout.as_secs_f64()));
    let deadline = Instant::now() + timeout;

    let mut child = command(program, env)
        .args(args)
        .current_dir(cwd)
        .process_group(0)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| failed(error.to_string()))?;

    if let (Some(bytes), Some(mut pipe)) = (stdin, child.stdin.take()) {
        let bytes = bytes.to_vec();
        // A program that exits without reading its input is not an error here.
        thread::spawn(move || {
            let _ = pipe.write_all(&bytes);
        });
    }
    let stdout = collect(child.stdout.take().expect("piped standard output"));
    let stderr = collect(child.stderr.take().expect("piped standard error"));

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= deadline => {
                kill_group(&mut child);
                return Err(timed_out());
            }
            Ok(None) => thread::sleep(POLL),
            Err(error) => {
                kill_group(&mut child);
                return Err(failed(error.to_string()));
            }
        }
    };
    // Both pipes are waited for until one end, never a wait for each.
    let end = Instant::now()
        + deadline
            .saturating_duration_since(Instant::now())
            .max(GRACE);
    let left = || end.saturating_duration_since(Instant::now());
    let (stdout, stderr) = match (stdout.recv_timeout(left()), stderr.recv_timeout(left())) {
        (Ok(stdout), Ok(stderr)) => (stdout, stderr),
        _ => {
            kill_group(&mut child);
            return Err(timed_out());
        }
    };

    let Some(code) = status.code() else {
        // Its output is the program's own words, which the caller may not want.
        return Err(failed("killed by a signal".into()));
    };
    let output = Output {
        status: code,
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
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

/// Run `program` in `cwd` with exactly `env`, `input` on its standard input and
/// both its outputs discarded unread, and give its exit status, or why there is
/// none. It runs in a process group of its own, which is killed at `timeout`,
/// and what it left running is killed when it ends. Input it leaves unread is
/// no failure; input that cannot be written for another reason is one.
pub fn run_silent(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
    input: &[u8],
    timeout: Duration,
) -> Result<i32, &'static str> {
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or("its time is out of range")?;
    let mut child = command(program, env)
        .args(args)
        .current_dir(cwd)
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "it could not be started")?;
    let mut pipe = child.stdin.take().expect("piped standard input");
    let bytes = input.to_vec();
    let (sender, written) = mpsc::channel();
    thread::spawn(move || {
        let wrote = pipe.write_all(&bytes);
        drop(pipe);
        let _ = sender.send(wrote);
    });
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= deadline => {
                kill_group(&mut child);
                return Err("it outlived its time");
            }
            Ok(None) => thread::sleep(POLL),
            Err(_) => {
                kill_group(&mut child);
                return Err("it could not be waited for");
            }
        }
    };
    kill_group(&mut child);
    // One that ended late, or was asked too late to say it did not, has
    // given no word in time.
    if Instant::now() >= deadline {
        return Err("it outlived its time");
    }
    match written.recv_timeout(GRACE) {
        Ok(Ok(())) => {}
        Ok(Err(error)) if error.kind() == std::io::ErrorKind::BrokenPipe => {}
        _ => return Err("its input could not be written"),
    }
    status.code().ok_or("a signal ended it")
}

/// Run `program` in `cwd` with exactly `env`, what is left of `input` streamed
/// to its standard input and both its outputs discarded unread, and give
/// whether it exited 0. A program that closes its input early is judged by its
/// status; an input that cannot be read is an error.
pub fn run_fed(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
    input: &mut dyn Read,
) -> Result<bool, &'static str> {
    let mut child = command(program, env)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "it could not be started")?;
    let mut pipe = child.stdin.take().expect("piped standard input");
    let copied = std::io::copy(input, &mut pipe);
    drop(pipe);
    let status = child.wait().map_err(|_| "it could not be waited for")?;
    match copied {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {}
        Err(_) => return Err("its input could not be copied"),
    }
    Ok(status.success())
}

/// Run `program` in `cwd` with exactly `env` and `input` on its standard input,
/// copying its standard output into `out` as it arrives. Where `out` takes no
/// more, the program is killed, which is no error: whoever reads `out` has
/// its own word. Otherwise a status but 0 is an error with what it wrote to
/// standard error.
pub fn run_into(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
    input: &[u8],
    out: &mut dyn Write,
) -> Result<(), CommandError> {
    let name = program.to_string_lossy().into_owned();
    let failed = |status: i32, output: String| CommandError {
        program: name.clone(),
        status,
        output,
    };
    let mut child = command(program, env)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| failed(-1, error.to_string()))?;
    let mut pipe = child.stdin.take().expect("piped standard input");
    let bytes = input.to_vec();
    // A program that exits without reading its input is not an error here.
    thread::spawn(move || {
        let _ = pipe.write_all(&bytes);
    });
    let stderr = collect(child.stderr.take().expect("piped standard error"));
    let mut stdout = child.stdout.take().expect("piped standard output");
    if std::io::copy(&mut stdout, out).is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return Ok(());
    }
    let status = child
        .wait()
        .map_err(|error| failed(-1, error.to_string()))?;
    match status.code() {
        Some(0) => Ok(()),
        code => Err(failed(
            code.unwrap_or(-1),
            String::from_utf8_lossy(&stderr.recv().unwrap_or_default()).into_owned(),
        )),
    }
}

/// How a program read by [`run_lines`] came to an end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// The caller had read enough, and the program was killed.
    Stopped,
    /// The timeout passed first, and the program was killed.
    TimedOut,
    /// The program exited by itself, with this status (-1 for a signal).
    Exited(i32),
}

/// How a program read line by line ended, and what it wrote to standard error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lines {
    pub ended: Ended,
    pub stderr: String,
}

/// Run `program` as [`run_bounded`] does, with no input, and hand each line of
/// its standard output to `line` as it arrives, until `line` breaks, the
/// program exits or the timeout passes. A program that has not exited is then
/// killed with its whole process group. A last line without its newline is not
/// handed on, for the program may have been cut off inside it. For a program
/// that streams without end, of which the caller reads what it can in the time.
pub fn run_lines(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
    timeout: Duration,
    mut line: impl FnMut(&str) -> ControlFlow<()>,
) -> Result<Lines, CommandError> {
    let deadline = Instant::now() + timeout;
    let mut child = command(program, env)
        .args(args)
        .current_dir(cwd)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| CommandError {
            program: program.to_string_lossy().into_owned(),
            status: -1,
            output: error.to_string(),
        })?;
    let lines = split(child.stdout.take().expect("piped standard output"));
    let stderr = collect(child.stderr.take().expect("piped standard error"));
    let ended = loop {
        // Asked before each line, for lines already waiting are received
        // at once whatever the time left.
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break Ended::TimedOut;
        }
        match lines.recv_timeout(left) {
            Ok(text) => {
                if line(&text).is_break() {
                    break Ended::Stopped;
                }
            }
            Err(RecvTimeoutError::Timeout) => break Ended::TimedOut,
            // Its output is closed: wait, within the time, for it to exit.
            Err(RecvTimeoutError::Disconnected) => {
                break loop {
                    match child.try_wait() {
                        Ok(Some(status)) => break Ended::Exited(status.code().unwrap_or(-1)),
                        Ok(None) if Instant::now() < deadline => thread::sleep(POLL),
                        _ => break Ended::TimedOut,
                    }
                };
            }
        }
    };
    if !matches!(ended, Ended::Exited(_)) {
        kill_group(&mut child);
    }
    let stderr = stderr.recv_timeout(GRACE).unwrap_or_default();
    Ok(Lines {
        ended,
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

/// How many lines a program may write ahead of its reader, which then holds
/// it back.
const AHEAD: usize = 1024;

/// Read `pipe` on a thread of its own; each whole line, without its newline,
/// arrives on the returned channel, which closes at the pipe's end. The thread
/// ends when the receiver is dropped.
fn split(pipe: impl Read + Send + 'static) -> Receiver<String> {
    let (sender, receiver) = mpsc::sync_channel(AHEAD);
    thread::spawn(move || {
        let mut pipe = BufReader::new(pipe);
        let mut bytes = Vec::new();
        loop {
            bytes.clear();
            match pipe.read_until(b'\n', &mut bytes) {
                Ok(_) if bytes.last() == Some(&b'\n') => {
                    bytes.pop();
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    if sender.send(text).is_err() {
                        return;
                    }
                }
                _ => return,
            }
        }
    });
    receiver
}

/// A program started and not waited for: the caller polls it with [`Started::finished`].
pub struct Started {
    child: Child,
    stderr: Receiver<Vec<u8>>,
}

impl Started {
    /// The program's process ID.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Its exit status once it has exited (-1 when a signal ended it), and
    /// `None` while it runs.
    pub fn finished(&mut self) -> std::io::Result<Option<i32>> {
        Ok(self
            .child
            .try_wait()?
            .map(|status| status.code().unwrap_or(-1)))
    }

    /// Kill it and everything it started.
    pub fn kill(&mut self) {
        kill_group(&mut self.child);
    }

    /// What it wrote to standard error, after it has exited.
    pub fn stderr(self) -> String {
        let bytes = self.stderr.recv_timeout(GRACE).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// Start `program` in `cwd` with exactly `env`, in a process group of its own,
/// with no input and its standard output discarded, and return at once. Its
/// standard error is kept for [`Started::stderr`]. For a program whose
/// processes another is watching while it runs.
pub fn start(
    program: &OsStr,
    args: &[OsString],
    cwd: &Path,
    env: &HashMap<OsString, OsString>,
) -> Result<Started, CommandError> {
    let mut child = command(program, env)
        .args(args)
        .current_dir(cwd)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| CommandError {
            program: program.to_string_lossy().into_owned(),
            status: -1,
            output: error.to_string(),
        })?;
    let stderr = collect(child.stderr.take().expect("piped standard error"));
    Ok(Started { child, stderr })
}

/// Read `pipe` to its end on a thread of its own; the bytes arrive on the
/// returned channel.
fn collect(mut pipe: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        let _ = sender.send(bytes);
    });
    receiver
}

/// Kill the child's process group, which [`run_bounded`] made, and reap it.
fn kill_group(child: &mut Child) {
    if let Ok(group) = i32::try_from(child.id()) {
        // SAFETY: kill(2) takes plain integers; a negative pid names the group.
        unsafe {
            libc::kill(-group, libc::SIGKILL);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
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
    let status = command(program, env)
        .args(args)
        .current_dir(cwd)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn silent(script: &str, input: &[u8], timeout: Duration) -> Result<i32, &'static str> {
        let env = std::env::vars_os().collect();
        run_silent(
            OsStr::new("/bin/sh"),
            &["-c".into(), script.into()],
            Path::new("/"),
            &env,
            input,
            timeout,
        )
    }

    const LONG: Duration = Duration::from_secs(30);

    #[test]
    fn a_silent_program_gives_its_status_and_reads_its_input_whole() {
        assert_eq!(silent("echo said; echo said >&2; exit 3", b"", LONG), Ok(3));
        let input = vec![7; 1 << 20];
        assert_eq!(silent("test \"$(wc -c)\" -eq 1048576", &input, LONG), Ok(0));
        // Input it leaves unread is no failure.
        assert_eq!(silent("exit 0", &input, LONG), Ok(0));
    }

    #[test]
    fn a_silent_program_with_no_status_is_a_failure() {
        assert!(silent("kill -KILL $$", b"", LONG).is_err());
        let started = Instant::now();
        assert!(silent("sleep 30", b"", Duration::from_millis(200)).is_err());
        assert!(started.elapsed() < Duration::from_secs(10));
        let env = HashMap::new();
        assert!(
            run_silent(
                OsStr::new("/nonexistent/check"),
                &[],
                Path::new("/"),
                &env,
                b"",
                LONG
            )
            .is_err()
        );
    }

    /// What it started is ended with it, and keeps the run waiting for nothing.
    #[test]
    fn what_a_silent_program_leaves_running_is_ended() {
        let started = Instant::now();
        let input = vec![7; 1 << 20];
        assert_eq!(silent("sleep 30 & exit 5", &input, LONG), Ok(5));
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}
