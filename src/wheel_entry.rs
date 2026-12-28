//! Start the hand of a Wheel entry when an entry is sealed or a close allows it.
//! A sealing is joined to the pushed working record and its entry hand is
//! charged. A working that answers a face has no sealing: its two closes in the
//! record start its hand.
//!
//! The order `wheel-entry` runs it ([`run`]) and is silent until
//! `WEFORGE_WHEEL_ENTRY_LIVE` is `true`: it reads the record and says what it
//! would do, and starts no hand and mails nobody. Until then the wake's sweep
//! runs it too, and is the one that acts.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::charge::{self, hand_session};
use crate::city::{self, CALL_BOUND, City, text};
use crate::clock::Utc;
use crate::ledger::{Ledger, MAIL_BOUND, Notice, Says, post};
use crate::standing::{LIAISON, MAYOR};
use crate::state::{self, kept, lock};
use crate::supervisor_api::{Readiness, city_ready, skip_for_start};
use crate::workflow::StoreRead;

const ENTRY: &str = "wheel-entry";
const WORKINGS: &str = "WEFORGE_WAKE_WORKINGS_REPO";
const WHEEL: &str = "WEFORGE_WAKE_WHEEL_REPO";
const INBOX: &str = "WEFORGE_WAKE_SEALING_INBOX";
const DEFAULT_INBOX: &str = "/var/lib/device-tasks/sealing/in";
const LIVE: &str = "WEFORGE_WHEEL_ENTRY_LIVE";
/// The order gives a run four minutes, which leaves this budget 30 seconds for
/// saving and exit.
const BUDGET: Duration = Duration::from_secs(210);
/// What the order has told, in the pack's directory for the city.
const STATE: &str = "wheel-entry.json";
/// Where the sweep keeps what it told, of the Wheel among other things.
const SWEEP_STATE: &str = "wake-sweep.json";

type Env = HashMap<OsString, OsString>;

/// Run the order: 0 done or busy, 1 a failure, 2 no city named.
pub fn run(city: Option<PathBuf>, env: &Env) -> i32 {
    let Some(city) = city::named(city, env) else {
        eprintln!("wheel-entry: set GC_CITY or pass --city");
        return 2;
    };
    match order(&city, env) {
        Ok(()) => 0,
        Err(reason) => {
            eprintln!("wheel-entry: {reason}");
            1
        }
    }
}

/// One run: look, and where live, tell what is new.
fn order(city: &Path, env: &Env) -> Result<(), String> {
    if city_ready(city, env) == Readiness::NotYet {
        return match skip_for_start("wheel-entry", env) {
            0 => Ok(()),
            _ => Err("cannot declare the skipped run".into()),
        };
    }
    let live = match env.get(OsStr::new(LIVE)).map(|live| live.to_str()) {
        None | Some(Some("false")) => false,
        Some(Some("true")) => true,
        _ => return Err(format!("{LIVE} must be true or false")),
    };
    let dir = state::city_dir(city);
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let Some(_lock) = lock(&dir.join("wheel-entry.lock"), Duration::ZERO)? else {
        println!("busy: another run holds the lock");
        return Ok(());
    };
    let deadline = Instant::now() + BUDGET;
    let send = City {
        city,
        env,
        deadline,
    };
    // The look leaves the letters their time.
    let judge = City {
        deadline: deadline - MAIL_BOUND,
        ..send
    };
    let now = send.now()?;
    let mut found = Vec::new();
    let sessions = || judge.sessions();
    let start = Start {
        live,
        sessions: &sessions,
    };
    let looked = look(&judge, &start, &mut found);
    if !live {
        for says in found.iter().filter_map(|notice| notice.says.as_ref()) {
            println!("silent: to {}: {}", says.to, says.line);
        }
        return looked;
    }
    let path = dir.join(STATE);
    // Before it has a ledger of its own the order takes up what the sweep told
    // of the Wheel, so that none of it is told as new.
    let mut ledger = match path.try_exists() {
        Ok(true) => kept(&path)?,
        Ok(false) => kept::<Ledger>(&dir.join(SWEEP_STATE))?.only("wheel"),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    ledger.take("wheel-entry", "Wheel entry", now, found, |_| looked.is_ok());
    let posted = post(&send, &mut ledger, &path);
    looked.and(posted)
}

/// What a look may do to start a hand.
pub(crate) struct Start<'a> {
    pub(crate) live: bool,
    /// Read the sessions, which is asked only when a hand is due.
    pub(crate) sessions: &'a dyn Fn() -> Result<Vec<Value>, String>,
}

/// Look through the Wheel's record and the sealing inbox, starting each hand
/// that is due and adding to `found` what a person should know. A city that
/// names neither checkout has none.
pub(crate) fn look(
    city: &City<'_>,
    start: &Start<'_>,
    found: &mut Vec<Notice>,
) -> Result<(), String> {
    let (wheel, workings) = match (
        city.env.get(OsStr::new(WHEEL)),
        city.env.get(OsStr::new(WORKINGS)),
    ) {
        (None, None) => {
            println!("wheel: this city names no checkout, so nothing was looked at");
            return Ok(());
        }
        (Some(wheel), Some(workings)) => (wheel, workings),
        _ => return Err("configure both the Wheel and circle checkouts".into()),
    };
    let wheel = absolute(wheel)?;
    let workings = absolute(workings)?;
    let inbox = absolute(
        city.env
            .get(OsStr::new(INBOX))
            .map_or(OsStr::new(DEFAULT_INBOX), OsString::as_os_str),
    )?;
    // Neither scan waits on the other: an exchange that cannot be read holds
    // no answering working back.
    let answered = Record::read(city, workings, "answers", found).and_then(|record| {
        println!(
            "wheel: looked through the record: {} answering workings",
            record.workings.len()
        );
        answers(city, start, found, wheel, &record).and(record.unread)
    });
    let sealed = archives(inbox).and_then(|archives| {
        if archives.is_empty() {
            return Ok(());
        }
        let record = Record::read(city, workings, "face", found)?;
        sealings(city, start, found, wheel, &record, archives).and(record.unread)
    });
    answered.and(sealed)
}

/// Start the entry hand of each working whose face a sealing in the inbox
/// names and whose Field Notes are closed. The sealing itself ends the wear.
fn sealings(
    city: &City<'_>,
    start: &Start<'_>,
    found: &mut Vec<Notice>,
    wheel: &Path,
    record: &Record<'_, '_>,
    archives: Vec<PathBuf>,
) -> Result<(), String> {
    let mut matched = HashSet::new();
    let mut failed = None;
    for archive in archives {
        let name = archive
            .file_name()
            .and_then(OsStr::to_str)
            .expect("filtered archive name");
        let result = (|| {
            let listing = city.call(
                "tar",
                &[
                    "--list".into(),
                    "--quoting-style=escape".into(),
                    "--file".into(),
                    archive.as_os_str().into(),
                ],
                None,
                CALL_BOUND,
            )?;
            let mut candidates = archive_face(&listing).into_iter().flat_map(|face| {
                record.workings.iter().filter_map(move |working| {
                    (working.name.as_deref() == Some(face)).then_some((working, face))
                })
            });
            let (working, face) = match (candidates.next(), candidates.next()) {
                (Some(candidate), None) => candidate,
                (None, _) => {
                    let problem =
                        "The sealing does not identify a package and matching Wheel working.";
                    sealing(found, name, problem);
                    return Ok(());
                }
                (_, Some(_)) => {
                    sealing(found, name, "More than one working matches the sealing.");
                    return Ok(());
                }
            };
            if !matched.insert(&working.casting) {
                return Ok(());
            }
            if working.published {
                let problem = "The matching working is already recorded as published.";
                sealing(found, name, problem);
                return Ok(());
            }
            let notes = record.notes(working)?;
            if notes == Notes::Closed {
                if let Some(stop) = commission(city, start, wheel, working, face, Some(&archive))? {
                    let problem = match stop {
                        Stop::Kept => "The Wheel already has an entry for this face.",
                        Stop::Closed => "The entry charge for this working is already closed.",
                        Stop::OtherSealing => {
                            "A different sealing is on the existing entry charge."
                        }
                    };
                    sealing(found, name, problem);
                }
                return Ok(());
            }
            // The case is in the key, so that a draft is told when it lands.
            let (case, state) = if notes == Notes::Draft {
                (
                    "draft",
                    "a draft of its Field Notes waits for the operator’s yes",
                )
            } else {
                ("absent", "no Field Notes text is on record")
            };
            let line = format!(
                "workings/{} was sealed on {} and {state}.",
                working.folder,
                sealing_day(name),
            );
            waiting(found, format!("wheel:{case}:{}", working.casting), line);
            Ok::<(), String>(())
        })();
        if let Err(reason) = result {
            sealing(
                found,
                name,
                "The run could not handle this sealing. Read the skipped: wheel line of its run.",
            );
            failed.get_or_insert(reason);
        }
    }
    failed.map_or(Ok(()), Err)
}

/// Start the entry hand of each working that answers a face and has both
/// closes. No sealing stands for such a working, so the record alone says it
/// is due, and the close of its Field Notes is the word to publish.
fn answers(
    city: &City<'_>,
    start: &Start<'_>,
    found: &mut Vec<Notice>,
    wheel: &Path,
    record: &Record<'_, '_>,
) -> Result<(), String> {
    let mut failed = Ok(());
    for working in record.workings.iter().filter(|working| !working.published) {
        let folder = &working.folder;
        let result = (|| {
            if record.notes(working)? != Notes::Closed {
                return Ok(());
            }
            if !working.wear_closed {
                let line = format!(
                    "workings/{folder} answers a face and its Field Notes are closed. The 24-hour wear close is due."
                );
                waiting(found, format!("wheel:close:{}", working.casting), line);
                return Ok(());
            }
            let Some(directory) = &working.name else {
                let problem = "The answering working has no song title to name its entry by.";
                unanswered(found, working, problem);
                return Ok(());
            };
            // A closed charge ends the matter: no archive is left over.
            if let Some(Stop::Kept) = commission(city, start, wheel, working, directory, None)? {
                unanswered(
                    found,
                    working,
                    "The Wheel already has an entry for this working.",
                );
            }
            Ok::<(), String>(())
        })();
        if let Err(reason) = result {
            let problem =
                "The sweep could not handle this working. Read the skipped: wheel line of its run.";
            unanswered(found, working, problem);
            failed = failed.and(Err(reason));
        }
    }
    failed
}

/// Tell the liaison of a close that an entry waits on.
fn waiting(found: &mut Vec<Notice>, key: String, line: String) {
    tell(found, key, LIAISON, "Wheel entry is waiting", line);
}

/// Tell the Mayor what is wrong with an answering working.
fn unanswered(found: &mut Vec<Notice>, working: &Working, problem: &str) {
    let key = format!("wheel:answer:{}", working.casting);
    let line = format!("{problem} Check workings/{}.", working.folder);
    tell(found, key, MAYOR, "Wheel entry needs attention", line);
}

/// Tell the Mayor what is wrong with the sealing `name`.
fn sealing(found: &mut Vec<Notice>, name: &str, problem: &str) {
    let key = format!("wheel:sealing:{name}");
    let line = format!("{problem} Check inward archive {name}.");
    tell(found, key, MAYOR, "Wheel sealing needs attention", line);
}

fn tell(found: &mut Vec<Notice>, key: String, to: &str, subject: &str, line: String) {
    found.push(Notice {
        key,
        says: Some(Says {
            to: to.into(),
            subject: subject.into(),
            line,
            next: String::new(),
        }),
    });
}

fn absolute(path: &OsStr) -> Result<&Path, String> {
    let path = Path::new(path);
    if !path.is_absolute() || path.to_str().is_none_or(|path| path.contains(['\n', '\r'])) {
        return Err("Wheel entry paths must be absolute, single-line UTF-8 paths".into());
    }
    Ok(path)
}

fn archives(inbox: &Path) -> Result<Vec<PathBuf>, String> {
    let read =
        fs::read_dir(inbox).map_err(|error| format!("cannot read the sealing inbox: {error}"))?;
    let mut found = Vec::new();
    for entry in read {
        let entry = entry.map_err(|error| format!("cannot list the sealing inbox: {error}"))?;
        if entry.file_name().to_str().is_some_and(archive_name)
            && entry
                .file_type()
                .map_err(|error| format!("cannot list the sealing inbox: {error}"))?
                .is_file()
        {
            found.push(entry.path());
        }
    }
    // A repeat taken before a hand starts is the later sealing of this face.
    found.sort_unstable_by(|a, b| b.cmp(a));
    Ok(found)
}

fn archive_name(name: &str) -> bool {
    name.strip_prefix("sealing-")
        .and_then(|name| name.strip_suffix(".tar"))
        .and_then(|name| name.split_once('-'))
        .is_some_and(|(stamp, digest)| {
            timestamp(stamp)
                && digest.len() == 12
                && digest
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
}

fn timestamp(stamp: &str) -> bool {
    let stamp = stamp.as_bytes();
    stamp.len() == 16
        && stamp[8] == b'T'
        && stamp[15] == b'Z'
        && stamp[..8]
            .iter()
            .chain(&stamp[9..15])
            .all(u8::is_ascii_digit)
}

/// The day of a sealing as YYYY-MM-DD, from the name [`archive_name`] passed.
fn sealing_day(name: &str) -> String {
    let stamp = &name["sealing-".len()..];
    format!("{}-{}-{}", &stamp[..4], &stamp[4..6], &stamp[6..8])
}

fn archive_face(listing: &str) -> Option<&str> {
    let mut packages = listing.lines().filter_map(|line| {
        let (sitting, package) = line.split_once("/packages/")?;
        let stamp = sitting.strip_prefix("sitting-")?;
        timestamp(stamp).then_some(package.strip_suffix(".apk")?)
    });
    let package = packages.next()?;
    (packages.next().is_none() && kebab(package)).then_some(package)
}

/// A name without the number that leads the Wheel's folders in their old form,
/// so that a working, its entry and its charge are each found in that form and
/// the new.
fn unnumbered(name: &str) -> &str {
    match name.split_once('-') {
        Some((number, rest)) if number.bytes().all(|byte| byte.is_ascii_digit()) => rest,
        _ => name,
    }
}

fn kebab(word: &str) -> bool {
    word.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

fn face_slug(face: &str) -> String {
    // The sealing's kit applies the same ASCII conversion before naming the APK.
    let ascii = face.to_ascii_lowercase().replace('&', "and");
    hyphenated(&ascii, |c| c.is_ascii_alphanumeric())
}

/// A song's title as its entry's directory names it, by the rule the Wheel's
/// craft gives for a face's name: lowercase, diacritics dropped, "&" written
/// "and", and each other run of characters that are not letters or digits made
/// one hyphen.
fn title_directory(title: &str) -> String {
    let lower = title.to_lowercase();
    let plain: String = lower
        .nfd()
        .filter(|&c| !is_combining_mark(c))
        .nfc()
        .collect();
    // `is_numeric` would keep a fraction such as ½, which is no digit.
    hyphenated(&plain.replace('&', "and"), |c| {
        c.is_alphabetic() || c.is_ascii_digit()
    })
}

/// The runs of `name` that `part` keeps, joined by hyphens.
fn hyphenated(name: &str, part: fn(char) -> bool) -> String {
    name.split(|c| !part(c))
        .filter(|run| !run.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

struct Working {
    /// Its folder under `workings/`.
    folder: String,
    /// The folder's name [`unnumbered`], by which it is known across the
    /// Wheel's move.
    casting: String,
    /// The name its entry's directory takes: the slug of its face, or for a
    /// song that answers one, its title's, where it has one.
    name: Option<String>,
    /// A face's directory by the Wheel's own rule, which drops a diacritic
    /// where the sealing kit's slug drops the letter that carries it.
    titled: Option<String>,
    wear_closed: bool,
    published: bool,
}

struct Record<'a, 'env> {
    city: &'a City<'env>,
    repo: &'a Path,
    commit: String,
    workings: Vec<Working>,
    /// Why the first record that could not be read was not.
    unread: Result<(), String>,
}

impl<'a, 'env> Record<'a, 'env> {
    /// The workings whose metadata holds `key`: `face`, or `answers`. One whose
    /// record cannot be read holds no other back: the Mayor is told of it.
    fn read(
        city: &'a City<'env>,
        repo: &'a Path,
        key: &str,
        found: &mut Vec<Notice>,
    ) -> Result<Self, String> {
        let commit = git(
            city,
            repo,
            &["rev-parse", "--verify", "refs/remotes/origin/main^{commit}"],
            &[],
        )?;
        let mut record = Self {
            city,
            repo,
            commit: commit.trim().to_owned(),
            workings: Vec::new(),
            unread: Ok(()),
        };
        let files = record.git(
            &[
                "grep",
                "-l",
                "-E",
                &format!("^{key}[[:space:]]*="),
                &record.commit,
                "--",
                ":(glob)workings/*/working.toml",
            ],
            &[1],
        )?;
        for file in files.lines() {
            let Some(folder) = file
                .split_once(':')
                .and_then(|(_, path)| {
                    path.strip_prefix("workings/")?
                        .strip_suffix("/working.toml")
                })
                .filter(|name| kebab(name))
            else {
                continue;
            };
            let metadata = record.git(&["show", file], &[])?;
            // A parse error quotes the line it stumbled on: its first line says
            // where, and holds nothing of the file.
            let metadata = metadata.parse::<toml::Table>().map_err(|error| {
                error
                    .to_string()
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            });
            let held = metadata.and_then(|metadata| match metadata.get(key) {
                None => Ok(None),
                Some(value) => match value.as_str() {
                    Some(held) => Ok(Some((held.to_owned(), metadata))),
                    None => Err(format!("its {key} is not text")),
                },
            });
            let (held, metadata) = match held {
                Ok(Some(held)) => held,
                Ok(None) => continue,
                Err(why) => {
                    let path = format!("workings/{folder}/working.toml");
                    let line =
                        format!("The record of one working could not be read. Check {path}.");
                    let key = format!("wheel:record:{}", unnumbered(folder));
                    tell(found, key, MAYOR, "Wheel entry needs attention", line);
                    let reason = format!("cannot read {path}: {why}");
                    record.unread = record.unread.and(Err(reason));
                    continue;
                }
            };
            let name = if key == "face" {
                Some(face_slug(&held))
            } else {
                let title = metadata.get("song").and_then(|song| song.get("title"));
                title
                    .and_then(toml::Value::as_str)
                    .map(title_directory)
                    .filter(|directory| !directory.is_empty())
            };
            let titled = (key == "face").then(|| title_directory(&held));
            let wear_closed = metadata
                .get("wear_closed")
                .and_then(toml::Value::as_datetime)
                .is_some_and(|value| value.date.is_some() && value.time.is_none());
            let published =
                metadata.get("stage").and_then(toml::Value::as_str) == Some("published");
            record.workings.push(Working {
                folder: folder.to_owned(),
                casting: unnumbered(folder).to_owned(),
                name,
                titled,
                wear_closed,
                published,
            });
        }
        Ok(record)
    }

    fn git(&self, args: &[&str], allowed: &[i32]) -> Result<String, String> {
        git(self.city, self.repo, args, allowed)
    }

    fn notes(&self, working: &Working) -> Result<Notes, String> {
        let root = format!("workings/{}", working.folder);
        let marker = format!("{root}/field-notes.closed");
        let notes = format!("{root}/entry/field-notes.md");
        let files = self.git(&["ls-tree", &self.commit, "--", &marker, &notes], &[])?;
        let mut close = None;
        let mut blob = None;
        let mut draft = false;
        // Anything but a file at either path closes nothing.
        let mut irregular = false;
        for line in files.lines() {
            let Some((info, file)) = line.split_once('\t') else {
                return Err("invalid Field Notes tree entry".into());
            };
            draft |= file == notes;
            let Some(oid) = info
                .strip_prefix("100644 blob ")
                .or_else(|| info.strip_prefix("100755 blob "))
            else {
                irregular = true;
                continue;
            };
            if file == marker {
                close = Some(self.git(&["cat-file", "blob", oid], &[])?);
            } else if file == notes {
                blob = Some(oid);
            }
        }
        Ok(if !irregular && notes_closed(close.as_deref(), blob) {
            Notes::Closed
        } else if draft {
            Notes::Draft
        } else {
            Notes::Absent
        })
    }
}

/// Where a working's public Field Notes stand in the pushed record.
#[derive(PartialEq)]
enum Notes {
    /// Their text, or that there is none, is closed.
    Closed,
    /// A text stands without its close.
    Draft,
    /// No text stands, and none is closed as absent.
    Absent,
}

fn git(city: &City<'_>, repo: &Path, args: &[&str], allowed: &[i32]) -> Result<String, String> {
    let mut command = vec!["-C".into(), repo.as_os_str().to_owned()];
    command.extend(args.iter().map(OsString::from));
    city.output("git", &command, None, allowed, CALL_BOUND)
        .map(|output| output.stdout)
        .map_err(|_| "cannot read the pushed working record".to_owned())
}

fn notes_closed(marker: Option<&str>, blob: Option<&str>) -> bool {
    marker.and_then(|marker| marker.strip_suffix('\n')) == Some(blob.unwrap_or("none"))
}

/// Why a casting's entry is not being carried as asked.
enum Stop {
    /// The Wheel already has the entry, and no bead was made.
    Kept,
    /// Its bead is closed.
    Closed,
    /// Its bead holds a charge that names another sealing.
    OtherSealing,
}

/// Charge the entry hand of `casting`, whose entry's directory is named
/// `directory`, with the sealing's `archive` where it has one.
fn commission(
    city: &City<'_>,
    start: &Start<'_>,
    wheel: &Path,
    working: &Working,
    directory: &str,
    archive: Option<&Path>,
) -> Result<Option<Stop>, String> {
    let casting = &working.casting;
    if !start.live {
        println!("silent: would see to the entry hand of {casting}");
        return Ok(None);
    }
    let rows = city.json(&[
        "bd", "list", "--label", ENTRY, "--all", "--limit", "0", "--json",
    ])?;
    // The bead labelled for the casting, under the name its folder had then.
    let held: Vec<(&Value, &str)> = rows
        .as_array()
        .ok_or("Wheel entry list did not return beads")?
        .iter()
        .filter_map(|row| {
            let slug = row["labels"].as_array()?.iter().find_map(|label| {
                let name = label.as_str()?.strip_prefix(ENTRY)?.strip_prefix('-')?;
                (unnumbered(name) == casting).then(|| label.as_str())?
            })?;
            Some((row, slug))
        })
        .collect();
    let slug = match held.first() {
        Some((_, slug)) => (*slug).to_owned(),
        None => format!("{ENTRY}-{casting}"),
    };
    let alias = format!("weforge-method.{slug}");
    let new_id;
    let (id, assignee) = match held.as_slice() {
        [] => {
            let entries = git(
                city,
                wheel,
                &[
                    "ls-tree",
                    "-z",
                    "--name-only",
                    "refs/remotes/rad/main",
                    "entries/",
                ],
                &[],
            )
            .map_err(|_| "cannot read the Wheel checkout's rad/main")?;
            if entries
                .split_terminator('\0')
                .filter_map(|path| path.strip_prefix("entries/"))
                .any(|entry| {
                    let named = [Some(directory), working.titled.as_deref()];
                    named
                        .into_iter()
                        .flatten()
                        .any(|name| entry == name || unnumbered(entry) == name)
                })
            {
                return Ok(Some(Stop::Kept));
            }
            let title = format!("Carry the Wheel entry for {casting}");
            new_id = city.gc(&[
                "bd",
                "create",
                &title,
                "--labels",
                &format!("{ENTRY},{slug}"),
                "--priority",
                "1",
                "--silent",
            ])?;
            let id = new_id.trim();
            if id.is_empty()
                || !id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.'))
            {
                return Err("creating the Wheel entry did not return a bead ID".into());
            }
            (id, "")
        }
        [(row, _)] if row["status"] == "closed" => {
            return Ok(Some(Stop::Closed));
        }
        [(row, _)] => (
            text(row, "id").ok_or("Wheel entry bead has no ID")?,
            text(row, "assignee").unwrap_or(""),
        ),
        _ => return Err(format!("more than one bead holds {slug}")),
    };
    if !assignee.is_empty() && assignee != alias {
        return Err(format!("{slug} is assigned outside its entry hand"));
    }
    let comments = city.json(&["bd", "comments", id, "--json"])?;
    let comments = comments
        .as_array()
        .ok_or("Wheel entry comments did not return a list")?;
    let requested = archive.map(|archive| format!("Archive: {}", archive.display()));
    let replacement = if let Some(record) = charge::record(comments, &alias) {
        match &requested {
            None => false,
            Some(requested) => {
                let opening = format!("Charge for {alias}");
                let charge = comments
                    .iter()
                    .rev()
                    .find_map(|comment| {
                        let text = text(comment, "text")?;
                        let at = Utc::parse(comment["created_at"].as_str()?).ok()?;
                        (at == record.at && text.lines().next() == Some(opening.as_str()))
                            .then_some(text)
                    })
                    .ok_or("cannot read the governing entry charge")?;
                !charge.lines().any(|line| line == requested)
            }
        }
    } else {
        if charge::aliases(comments).contains(&alias) {
            return Err(format!("{slug} has an unreadable charge"));
        }
        let source = requested
            .as_deref()
            .unwrap_or("It answers a face and has no sealing, so no archive comes with it.");
        let comment = format!(
            "Charge for {alias}\nWorks: alone\nCharge: below\n\n\
             Carry one Wheel entry by docs/new-entry.md in this worktree.\n\
             Casting: {}\n{source}\n\
             Verify the fresh intake by the routine. Follow its \
             checks, live notice to the liaison, and circle clearance for retirement. \
             Mail the Mayor once with the outcome, then close the bead and the hand. \
             The hand's repository is {}.",
            working.folder,
            wheel.display(),
        );
        city.gc(&["bd", "comments", "add", id, &comment])?;
        false
    };
    if assignee.is_empty() {
        city.gc(&["bd", "update", id, "--assignee", &alias])?;
    }
    if hand_session(&(start.sessions)()?, &alias).is_none() {
        let mut hand = vec![
            "weforge-method",
            "hand",
            "city",
            &slug,
            "--repo",
            wheel.to_str().expect("checked path"),
        ];
        // The entry bead carries no phase, so a city with a model policy needs
        // the kind named; a city without one refuses it and starts the hand as
        // it always did.
        if crate::hand::takes_kind(city.city)? {
            hand.extend(["--kind", "implement"]);
        }
        hand.push("--no-attach");
        city.gc_within(&hand, MAIL_BOUND)?;
    }
    Ok(replacement.then_some(Stop::OtherSealing))
}

#[cfg(test)]
mod tests;
