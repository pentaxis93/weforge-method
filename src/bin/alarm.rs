//! The alarm: what acts when the Mayor, the liaison or the watcher has stopped.
//! It stands apart, one file that imports nothing from the crate and asks no
//! store, so that one fault cannot blind it and the watcher together. Without
//! `--live` it writes what it would do to `alarm-silent.log` and does none of
//! it: its outside check then hears only of its own health.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::LazyLock;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use clap::Parser;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const NAMES: [&str; 2] = ["mayor", "liaison"];
const UNTAKEN: &str = "it does not take its mail";
const GONE: &str = "it is gone";

/// The build commit and version, as every program here prints them.
static VERSION: LazyLock<String> = LazyLock::new(|| {
    let commit = option_env!("WEFORGE_BUILD_COMMIT").unwrap_or("unknown");
    format!("{commit} {}", env!("CARGO_PKG_VERSION"))
});

#[derive(Parser)]
#[command(name = "weforge-alarm", version = VERSION.as_str())]
struct Args {
    /// The city, whose directory's name is also its tmux socket and its name
    /// in the supervisor's API.
    #[arg(long)]
    city: PathBuf,
    /// The file that holds the outside check's ping URL.
    #[arg(long)]
    ping: PathBuf,
    #[arg(long)]
    live: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct Memory {
    sessions: BTreeMap<String, Session>,
    /// The last event read: a letter is taken in once, when it is sent.
    seq: u64,
    /// Silent mode's: what the last run would have rung for.
    rung: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
struct Session {
    /// Its unread mail from others, by ID.
    letters: BTreeMap<String, Letter>,
    /// When it last acted: the time of the log's last event by it.
    act: u64,
    gone_since: Option<u64>,
    case: Option<Case>,
}

#[derive(Default, Serialize, Deserialize)]
struct Letter {
    at: u64,
    /// The nudge for it: when, to the process that started when, and whether
    /// that process then had a command in the background.
    nudge: Option<(u64, u64, bool)>,
    /// When the case was told for which it cost a restart: one costs no more.
    /// It is here and not in the case, since a turn that the new process takes
    /// before its first nudge closes the case and leaves the letter.
    restarted: Option<u64>,
}

impl Letter {
    /// When it was nudged, if that still counts. A new process has had no
    /// nudge; and the end of a background command turns `shell` into `idle`,
    /// which is no turn: the letter stays and is nudged for again.
    fn nudged(&self, process: u64, shell: bool) -> Option<u64> {
        let counts = |&(_, to, was): &(u64, u64, bool)| to == process && (shell || !was);
        self.nudge.filter(counts).map(|(at, ..)| at)
    }
}

/// A session found stuck, until it is found well.
#[derive(Serialize, Deserialize)]
struct Case {
    told: u64,
    why: String,
    restarted: bool,
    /// A mail or a restart failed, so the phone does not wait.
    failed: bool,
}

#[derive(Clone, Copy)]
enum Look {
    Gone,
    Unknown,
    /// In a turn since then.
    Busy {
        process: u64,
        since: u64,
    },
    /// In no turn since then, with a command in the background when `shell`.
    Resting {
        process: u64,
        since: u64,
        shell: bool,
    },
}

/// Why a session is stuck now, with the letter it leaves untaken.
type Due = Option<(&'static str, Option<String>)>;

/// Why the session is stuck now, if it is. An open case may stand on without
/// that, as while a restarted process has its own 13 minutes after its nudge;
/// where it does not, it is closed here. A turn since its nudge is all a letter
/// waits for: it is forgotten, read or not, so that one whose reading the log
/// never shows does not stay.
fn judge(session: &mut Session, look: Look, now: u64) -> Due {
    let gone = matches!(look, Look::Gone);
    session.gone_since = gone.then(|| session.gone_since.unwrap_or(now));
    let old = |at: u64, minutes: u64| now.saturating_sub(at) >= minutes * 60;
    // It has not acted since its case was told.
    let quiet = session.case.as_ref().is_some_and(|c| session.act <= c.told);
    let (stands, due) = match look {
        Look::Gone => {
            let long = session.gone_since.is_some_and(|at| old(at, 15));
            (long || quiet, long.then_some((GONE, None)))
        }
        Look::Unknown => {
            let unread = session.letters.values().any(|letter| old(letter.at, 45));
            let stuck = unread && old(session.act, 45);
            let why = "its state cannot be read and its mail lies unread";
            (quiet, stuck.then_some((why, None)))
        }
        Look::Busy { process, since } => {
            // A turn begun since a letter's nudge: it has had what it waits for.
            let waits = |l: &Letter| {
                l.nudge
                    .is_none_or(|(at, to, _)| to != process || since <= at)
            };
            session.letters.retain(|_, letter| waits(letter));
            let hung = old(session.act.max(since), 45);
            let why = "it has done nothing for 45 minutes in one turn";
            (hung, hung.then_some((why, None)))
        }
        Look::Resting {
            process,
            since,
            shell,
        } => {
            let waits = |l: &Letter| l.nudged(process, shell).is_none_or(|at| since <= at);
            session.letters.retain(|_, letter| waits(letter));
            let untaken = || session.letters.iter().filter(|(_, l)| old(l.at, 15));
            let stands = untaken().next().is_some();
            let nudged = |l: &Letter| l.nudged(process, shell).is_some_and(|at| old(at, 13));
            // One that has cost a restart before one that has not, so that the
            // two cost one.
            let due = untaken().filter(|(_, l)| nudged(l));
            let due = due.max_by_key(|(_, l)| l.restarted);
            (stands, due.map(|(id, _)| (UNTAKEN, Some(id.clone()))))
        }
    };
    if !stands && due.is_none() {
        session.case = None;
    }
    due
}

struct Run {
    args: Args,
    start: Instant,
    now: u64,
    /// False once a nudge or a silent line failed, or a restart had no time
    /// left: with nothing to ring for, such a run pings nothing.
    done: bool,
}

impl Run {
    fn file(&self, name: &str) -> PathBuf {
        let state = self.args.city.join(".gc/runtime/packs/weforge-method");
        state.join(name)
    }

    fn city_name(&self) -> String {
        let name = self.args.city.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    /// A file of the state directory: none where there is none, and an error
    /// where it cannot be read.
    fn kept<T: DeserializeOwned>(&self, name: &str) -> Result<Option<T>, ()> {
        match fs::read(self.file(name)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(drop),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(()),
        }
    }

    fn save(&self, memory: &Memory) -> Result<(), &'static str> {
        let next = self.file("alarm.json.new");
        let text = serde_json::to_vec(memory).expect("memory is plain data");
        fs::write(&next, text)
            .and_then(|()| fs::rename(&next, self.file(self.state())))
            .map_err(|_| "it cannot save its state")
    }

    /// Take in the end of the event log: the letters sent to the two and taken
    /// by them, and when each last acted. Gives the time of its last event.
    fn read_log(&self, memory: &mut Memory) -> Result<u64, &'static str> {
        // Hours of a city's events, many times what passes between two runs.
        const TAIL: u64 = 8 << 20;
        let unread = |_| "it cannot read the event log";
        let mut file = fs::File::open(self.args.city.join(".gc/events.jsonl")).map_err(unread)?;
        let start = file.metadata().map_err(unread)?.len().saturating_sub(TAIL);
        file.seek(SeekFrom::Start(start)).map_err(unread)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(unread)?;
        let (mut last, mut seq) = (0, 0);
        // A read from the middle begins within a line, and a last line with no
        // end is still being written.
        let lines = bytes.split_inclusive(|b| *b == b'\n');
        let whole = lines.skip(usize::from(start > 0));
        for line in whole.take_while(|line| line.ends_with(b"\n")) {
            let event: Value = serde_json::from_slice(line).unwrap_or_default();
            let text = |key: &str| event[key].as_str().unwrap_or("");
            let Some((at, number)) = epoch(text("ts")).zip(event["seq"].as_u64()) else {
                return Err("it cannot read a line of the event log");
            };
            (last, seq) = (at, number);
            if let Some(session) = memory.sessions.get_mut(text("actor")) {
                session.act = session.act.max(at);
            }
            // In the log, unlike in `gc mail send`, a mail event's `subject` is
            // the letter's ID, and a sent one's `message` the session it is for.
            let (id, to) = (text("subject"), text("message"));
            match text("type") {
                "mail.sent" | "mail.replied" if seq > memory.seq => {
                    // A note to oneself waits for no turn.
                    if text("actor") != to
                        && let Some(session) = memory.sessions.get_mut(to)
                    {
                        let letter = Letter {
                            at,
                            ..Letter::default()
                        };
                        session.letters.entry(id.into()).or_insert(letter);
                    }
                }
                "mail.read" | "mail.marked_read" | "mail.archived" | "mail.deleted" => {
                    for session in memory.sessions.values_mut() {
                        session.letters.remove(id);
                    }
                }
                _ => {}
            }
        }
        if seq == 0 {
            return Err("it finds no event in the event log");
        }
        memory.seq = seq;
        Ok(last)
    }

    /// The harness's word on the session `name`, from the youngest living
    /// process in its terminal; with none, what tmux shows of the terminal.
    fn look(&self, name: &str) -> Result<Look, &'static str> {
        let home = std::env::home_dir().ok_or("it cannot find its home directory")?;
        let files = fs::read_dir(home.join(".claude/sessions"))
            .map_err(|_| "it cannot read the harness's state files")?;
        let terminal = format!("{name}:");
        let mut states = Vec::new();
        for path in files.flatten().map(|file| file.path()) {
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let state = fs::read(&path).ok();
            match state.and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) {
                Some(state) => states.push(state),
                // Named by its process: a living one's may be the youngest.
                None if path.file_stem().is_some_and(living) => return Ok(Look::Unknown),
                None => {}
            }
        }
        let state = states
            .into_iter()
            .filter(|s| s["tmux"].as_str().is_some_and(|t| t.starts_with(&terminal)))
            .filter(alive)
            .max_by_key(|s| s["startedAt"].as_u64());
        if let Some(state) = state {
            // It only tells one process from another, in its milliseconds.
            let started = state["startedAt"].as_u64();
            let since = state["statusUpdatedAt"].as_u64().map(|at| at / 1000);
            let status = state["status"].as_str();
            return Ok(match (status, started.zip(since)) {
                (Some("busy"), Some((process, since))) => Look::Busy { process, since },
                (Some("idle" | "shell"), Some((process, since))) => Look::Resting {
                    process,
                    since,
                    shell: status == Some("shell"),
                },
                _ => Look::Unknown,
            });
        }
        // Only a listing that was made says a terminal is gone: tmux answers an
        // error of its own as it does an absent session.
        let (Some(0), panes) =
            self.tmux(&["list-panes", "-a", "-F", "#{session_name} #{pane_pid}"])
        else {
            return Ok(Look::Unknown);
        };
        let panes: Vec<&str> = values_of(&panes, name).collect();
        if panes.is_empty() {
            return Ok(Look::Gone);
        }
        Ok(
            match call("pgrep", 5, &["-s", &panes.join(","), "claude"]).0 {
                Some(1) => Look::Gone,
                _ => Look::Unknown,
            },
        )
    }

    fn tmux(&self, args: &[&str]) -> (Option<i32>, String) {
        call("tmux", 5, &[&["-L", &self.city_name()], args].concat())
    }

    /// Whether a restart would end what a person or a prompt holds open: a key
    /// pressed at the terminal in the last 15 minutes, or in a living session a
    /// prompt that waits or cannot be asked about.
    fn held(&self, name: &str, look: Look) -> bool {
        if !matches!(look, Look::Gone) {
            let city = self.city_name();
            let url = format!("http://127.0.0.1:8372/v0/city/{city}/session/{name}/pending");
            let (code, body) = call("curl", 5, &["--disable", "--silent", "--fail", &url]);
            let answer: Value = serde_json::from_str(&body).unwrap_or_default();
            if code != Some(0) || answer["supported"] != true || !answer["pending"].is_null() {
                return true;
            }
        }
        let recent = |input: &str| {
            input
                .parse()
                .map_or(true, |at: u64| self.now < at + 15 * 60)
        };
        let (code, clients) =
            self.tmux(&["list-clients", "-F", "#{client_session} #{client_activity}"]);
        code != Some(0) || values_of(&clients, name).any(recent)
    }

    /// Whether the run has `seconds` left for an act: the last 15 of its 100 are
    /// for the state and the ping.
    fn room(&self, seconds: u64) -> bool {
        self.start.elapsed().as_secs() + seconds <= 85
    }

    /// One act on the city, made when live and written down when silent. It is
    /// given `seconds`, and left undone when the run has not that long left. A
    /// nudge that gc typed and saw no turn follow is made, though gc calls it
    /// failed: a stuck session answers so.
    fn act(&mut self, seconds: u64, words: &str, gc: &[&str]) -> bool {
        if !self.args.live {
            return self.note(words);
        }
        let city = self.args.city.to_string_lossy().into_owned();
        let done = self.room(seconds) && {
            let (code, said) = call("gc", seconds, &[&["--city", &city], gc].concat());
            let typed = said.contains("delivered to tmux but not confirmed");
            code == Some(0) || gc[1] == "nudge" && typed
        };
        self.done &= done;
        done
    }

    /// Nudge for the letters no nudge covers. A state that cannot be saved
    /// stops the run before it acts.
    fn nudge(&mut self, name: &str, look: Look, memory: &mut Memory) -> Result<(), &'static str> {
        let Look::Resting { process, shell, .. } = look else {
            return Ok(());
        };
        let now = self.now;
        let due = |l: &Letter| now >= l.at + 2 * 60 && l.nudged(process, shell).is_none();
        if !session(memory, name).letters.values().any(due) {
            return Ok(());
        }
        self.save(memory)?;
        let words = "You have unread mail. Read it with gc mail inbox.";
        let gc = ["session", "nudge", name, words];
        // When it is sent, which other acts may have put off: a turn that ended
        // before this is no answer to it.
        let sent = now + self.start.elapsed().as_secs();
        // gc watches 17 seconds for the turn to begin.
        if self.act(40, &format!("nudge the {name}"), &gc) {
            let letters = session(memory, name).letters.values_mut();
            for letter in letters.filter(|l| due(l)) {
                letter.nudge = Some((sent, process, shell));
            }
        }
        Ok(())
    }

    /// Open or close the session's case, and act on it: mail the other of the
    /// two, and restart a Mayor that takes no mail or is gone.
    fn attend(&mut self, name: &str, memory: &mut Memory) -> Result<(), &'static str> {
        let look = self.look(name)?;
        let now = self.now;
        let found = session(memory, name);
        let due = judge(found, look, now);
        let Some((why, letter)) = due else {
            return self.nudge(name, look, memory);
        };
        if found.case.is_none() {
            // A letter that has cost a restart takes up the case it cost it in.
            let cost = letter.as_ref().and_then(|id| found.letters[id].restarted);
            found.case = Some(Case {
                told: cost.unwrap_or(now),
                why: why.into(),
                restarted: cost.is_some(),
                failed: false,
            });
            if cost.is_none() {
                self.save(memory)?;
                let other = NAMES[usize::from(name == NAMES[0])];
                let subject = format!("alarm: the {name} is stuck");
                let body = format!("The {name} is stuck: {why}. Look at its pane.");
                // gc takes no sender but a session, a person and the controller.
                // It goes without gc's nudge, which can outlast these seconds:
                // the alarm nudges for this letter as for any other.
                let gc = [
                    "mail",
                    "send",
                    other,
                    "--from",
                    "controller",
                    "-s",
                    &subject,
                    "-m",
                    &body,
                ];
                if !self.act(20, &format!("mail the {other}: {body}"), &gc) {
                    case(memory, name).failed = true;
                }
            }
        }
        case(memory, name).why = why.into();
        if name != NAMES[0] || ![UNTAKEN, GONE].contains(&why) || case(memory, name).restarted {
            return Ok(());
        }
        self.read_log(memory)?;
        if self.held(name, look) {
            return Ok(());
        }
        // Looked at again, straight before the restart.
        let look = self.look(name)?;
        let due = judge(session(memory, name), look, now);
        if due != Some((why, letter.clone())) {
            return Ok(());
        }
        // The restart's 60 seconds, and a little for saving its mark.
        if !self.room(65) {
            // Left for the next run, which has no mail to send first.
            self.done = false;
            return Ok(());
        }
        let open = case(memory, name);
        open.restarted = true;
        let told = open.told;
        if let Some(id) = letter {
            let letters = &mut session(memory, name).letters;
            letters.get_mut(&id).expect("still untaken").restarted = Some(told);
        }
        self.save(memory)?;
        let words = format!("restart the {name}: {why}");
        if !self.act(60, &words, &["session", "reset", name]) {
            case(memory, name).failed = true;
        }
        Ok(())
    }

    fn watcher(&self, last: u64) -> Vec<String> {
        let record = match self.kept::<Value>("watch-record.json") {
            Ok(record) => record.unwrap_or_default(),
            Err(()) => return vec!["The watcher's record cannot be read.".into()],
        };
        let time = |key: &str| record[key].as_str().and_then(epoch);
        let mut reasons = Vec::new();
        if time("useful_at").is_none_or(|at| self.now >= at + 20 * 60) {
            let cases = record["unjudged"].as_array().into_iter().flatten();
            let why: Vec<&str> = cases.filter_map(|case| case["why"].as_str()).collect();
            let why = why.join("; ");
            reasons.push(format!(
                "The watcher has had no useful run for 20 minutes. {why}"
            ));
        }
        match record.get("event_at").map(|_| time("event_at")) {
            Some(None) => reasons.push("The watcher's record cannot be read.".into()),
            Some(Some(at)) if last >= at + 20 * 60 => {
                reasons.push("The watcher is 20 minutes behind the event log.".into());
            }
            _ => {}
        }
        reasons
    }

    fn run(&mut self) -> Result<Vec<String>, &'static str> {
        fs::create_dir_all(self.file("")).map_err(|_| "it cannot make its directory")?;
        let memory = self.kept(self.state());
        let memory: Option<Memory> = memory.map_err(|()| "it cannot read its state")?;
        let mut memory = memory.unwrap_or_default();
        for name in NAMES {
            memory.sessions.entry(name.into()).or_default();
        }
        let last = self.read_log(&mut memory)?;
        // The Mayor last: only its restart takes long, and after it comes little
        // but the ping.
        for name in NAMES.iter().rev() {
            self.attend(name, &mut memory)?;
        }
        let both = memory.sessions.values().all(|s| s.case.is_some());
        let mut reasons = Vec::new();
        for name in NAMES {
            if let Some(case) = &session(&mut memory, name).case
                && (case.failed || both || self.now >= case.told + 30 * 60)
            {
                reasons.push(format!("The {name} is stuck: {}.", case.why));
            }
        }
        reasons.extend(self.watcher(last));
        let reasons = self.hush(reasons, &mut memory);
        self.save(&memory)?;
        Ok(reasons)
    }
}

/// Silent mode, for the days before the change-over, and gone with them: these
/// three, `--live`, `Memory::rung` and their calls.
impl Run {
    fn state(&self) -> &'static str {
        if self.args.live {
            "alarm.json"
        } else {
            "alarm-silent.json"
        }
    }

    /// Write what would ring, once for each change, and ring nothing.
    fn hush(&mut self, reasons: Vec<String>, memory: &mut Memory) -> Vec<String> {
        if self.args.live {
            return reasons;
        }
        let new = !reasons.is_empty() && reasons != memory.rung;
        if !new || self.note(&format!("ring: {}", reasons.join(" "))) {
            memory.rung = reasons;
        }
        Vec::new()
    }

    fn note(&mut self, words: &str) -> bool {
        let log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.file("alarm-silent.log"));
        let noted = log.and_then(|mut log| writeln!(log, "{} would {words}", self.now));
        self.done &= noted.is_ok();
        noted.is_ok()
    }
}

fn session<'a>(memory: &'a mut Memory, name: &str) -> &'a mut Session {
    memory.sessions.get_mut(name).expect("the two are there")
}

fn case<'a>(memory: &'a mut Memory, name: &str) -> &'a mut Case {
    let case = &mut session(memory, name).case;
    case.as_mut().expect("the case is open")
}

/// Whether the process that wrote a state file still runs: its ID and its
/// start time, since an ID is used again.
fn alive(state: &Value) -> bool {
    let stat = fs::read_to_string(format!("/proc/{}/stat", state["pid"]));
    stat.is_ok_and(|stat| {
        let after = stat.rsplit(')').next().unwrap_or_default();
        after.split_whitespace().nth(19) == state["procStart"].as_str()
    })
}

fn living(pid: &OsStr) -> bool {
    Path::new("/proc").join(pid).exists()
}

/// What stands against the session `name` in lines of `session value`.
fn values_of<'a>(lines: &'a str, name: &str) -> impl Iterator<Item = &'a str> {
    let pairs = lines.lines().filter_map(|line| line.split_once(' '));
    pairs.filter_map(move |(session, value)| (session == name).then_some(value))
}

/// Run `program` for at most `seconds`: its exit status, and what it printed or,
/// where it failed, its error.
fn call(program: &str, seconds: u64, args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new("timeout")
        .args(["--kill-after=2", &seconds.to_string(), program])
        .args(args)
        .output();
    output.map_or((None, String::new()), |output| {
        let said = match output.status.success() {
            true => output.stdout,
            false => output.stderr,
        };
        let said = String::from_utf8_lossy(&said).into_owned();
        (output.status.code(), said)
    })
}

/// The seconds since 1970 of a `YYYY-MM-DDTHH:MM:SS[.f]Z` time.
fn epoch(time: &str) -> Option<u64> {
    let time = time.strip_suffix('Z')?;
    let part = |from, to| time.get(from..to)?.parse::<u64>().ok();
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    // Days from the civil date, with the year counted from March.
    let year = year - u64::from(month < 3);
    let days = 365 * year + year / 4 - year / 100 + year / 400;
    let days = days + (153 * ((month + 9) % 12) + 2) / 5 + day;
    // None before 1970, as Go's zero time is.
    let days = days.checked_sub(719_469)?;
    Some(days * 86_400 + part(11, 13)? * 3600 + part(14, 16)? * 60 + part(17, 19)?)
}

/// Ping the outside check: its success, or its failure with the reasons. The
/// URL is a secret, and goes to `curl` on standard input.
fn ping(file: &PathBuf, reasons: &[String]) -> bool {
    let Ok(url) = fs::read_to_string(file) else {
        return false;
    };
    let fail = if reasons.is_empty() { "" } else { "/fail" };
    let child = Command::new("curl")
        .args(["--disable", "--silent", "--fail", "--max-time", "12"])
        .args(["--config", "-"])
        .args(["--data-raw", &reasons.join("\n")])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn();
    child.is_ok_and(|mut child| {
        let config = format!("url = \"{}{fail}\"\n", url.trim());
        let stdin = child.stdin.take();
        let sent = stdin.is_some_and(|mut stdin| stdin.write_all(config.as_bytes()).is_ok());
        child.wait().is_ok_and(|status| status.success()) && sent
    })
}

fn main() -> ExitCode {
    // `WEFORGE_NOW` fixes the time for tests.
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = std::env::var("WEFORGE_NOW")
        .ok()
        .and_then(|t| epoch(&t))
        .unwrap_or_else(|| since.unwrap_or_default().as_secs());
    let mut run = Run {
        args: Args::parse(),
        start: Instant::now(),
        now,
        done: true,
    };
    let reasons = run
        .run()
        .unwrap_or_else(|why| vec![format!("The alarm could not do its run: {why}.")]);
    // A run that failed to nudge, or had no time left for a restart, pings no
    // success: once wakes nobody, and one that goes on failing is paged by the
    // outside check's grace. A mail or a restart that fails marks its case, which
    // is then a reason to ring at once.
    if (reasons.is_empty() && !run.done) || !ping(&run.args.ping, &reasons) {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
