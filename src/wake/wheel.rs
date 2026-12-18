//! Join a sealing to the pushed working record and charge the entry hand.

use super::*;

pub(super) const CASE: &str = "wheel-entries";

const ENTRY: &str = "wheel-entry";
const WORKINGS: &str = "WEFORGE_WAKE_WORKINGS_REPO";
const WHEEL: &str = "WEFORGE_WAKE_WHEEL_REPO";
const INBOX: &str = "WEFORGE_WAKE_SEALING_INBOX";
const DEFAULT_INBOX: &str = "/var/lib/device-tasks/sealing/in";

pub(super) fn configured(env: &Env) -> bool {
    env.contains_key(OsStr::new(WHEEL)) || env.contains_key(OsStr::new(WORKINGS))
}

pub(super) fn sweep(
    wake: &Wake<'_>,
    sweep: &Sweep,
    state: &mut State,
    path: &Path,
) -> Result<bool, String> {
    let (wheel, workings) = match (
        wake.env.get(OsStr::new(WHEEL)),
        wake.env.get(OsStr::new(WORKINGS)),
    ) {
        (None, None) => return Ok(false),
        (Some(wheel), Some(workings)) => (wheel, workings),
        _ => return Err("configure both the Wheel and circle checkouts".into()),
    };
    let wheel = absolute(wheel)?;
    let workings = absolute(workings)?;
    let inbox = absolute(
        wake.env
            .get(OsStr::new(INBOX))
            .map_or(OsStr::new(DEFAULT_INBOX), OsString::as_os_str),
    )?;
    let archives = archives(inbox)?;
    if archives.is_empty() {
        return Ok(false);
    }

    let record = Record::read(wake, workings)?;
    let mut matched = HashSet::new();
    let mut mailed = false;
    let mut failed = None;
    for archive in archives {
        let name = archive
            .file_name()
            .and_then(OsStr::to_str)
            .expect("filtered archive name");
        let result = (|| {
            let listing = wake.call(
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
                record
                    .workings
                    .iter()
                    .filter(move |working| working.face == face)
            });
            let working = match (candidates.next(), candidates.next()) {
                (Some(working), None) => working,
                (None, _) => {
                    return sealing_mail(
                        wake,
                        sweep,
                        state,
                        path,
                        name,
                        "The sealing does not identify a package and matching Wheel working.",
                    );
                }
                (_, Some(_)) => {
                    return sealing_mail(
                        wake,
                        sweep,
                        state,
                        path,
                        name,
                        "More than one working matches the sealing.",
                    );
                }
            };
            if !matched.insert(&working.casting) {
                return Ok(false);
            }
            if working.published {
                return sealing_mail(
                    wake,
                    sweep,
                    state,
                    path,
                    name,
                    "The matching working is already recorded as published.",
                );
            }
            let closed = record.notes_closed(working)?;
            if closed && working.wear_closed {
                return match commission(wake, sweep, wheel, working, &archive)? {
                    Some(reason) => sealing_mail(wake, sweep, state, path, name, reason),
                    None => Ok(false),
                };
            }
            let reason = match (closed, working.wear_closed) {
                (false, false) => "The 24-hour wear and Field Notes closes are both due.",
                (false, true) => "The operator’s Field Notes close is due.",
                (true, false) => "The 24-hour wear close is due.",
                (true, true) => unreachable!(),
            };
            let body = format!(
                "A sealing is waiting for workings/{}. {reason}",
                working.casting
            );
            let run = sweep.run_for(LIAISON)?;
            wake.mail_to(
                LIAISON,
                run.open,
                &run,
                state,
                path,
                &Mail {
                    case: "wheel-entry-close",
                    identity: &working.casting,
                    subject: "Wheel entry is waiting",
                    body: &body,
                    label: "Wheel entry is waiting",
                    every: None,
                },
            )
        })();
        match result {
            Ok(sent) => mailed |= sent,
            Err(reason) => {
                let _ = sealing_mail(
                    wake,
                    sweep,
                    state,
                    path,
                    name,
                    "The sweep could not handle this sealing. Read the wheel-entries case in the sweep log.",
                );
                failed.get_or_insert(reason);
            }
        }
    }
    failed.map_or(Ok(mailed), Err)
}

fn sealing_mail(
    wake: &Wake<'_>,
    sweep: &Sweep,
    state: &mut State,
    path: &Path,
    name: &str,
    problem: &str,
) -> Result<bool, String> {
    let body = format!("{problem} Check inward archive {name}.");
    wake.sweep_mail(
        &sweep.run()?,
        state,
        path,
        &Mail {
            case: "wheel-sealing",
            identity: name,
            subject: "Wheel sealing needs attention",
            body: &body,
            label: "Wheel sealing needs attention",
            every: None,
        },
    )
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
            && entry.file_type().is_ok_and(|kind| kind.is_file())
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

fn archive_face(listing: &str) -> Option<&str> {
    let mut packages = listing.lines().filter_map(|line| {
        let (sitting, package) = line.split_once("/packages/")?;
        let stamp = sitting.strip_prefix("sitting-")?;
        timestamp(stamp).then_some(package.strip_suffix(".apk")?)
    });
    let package = packages.next()?;
    (packages.next().is_none() && kebab(package)).then_some(package)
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
    ascii
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

struct Working {
    casting: String,
    face: String,
    wear_closed: bool,
    published: bool,
}

struct Record<'a, 'env> {
    wake: &'a Wake<'env>,
    repo: &'a Path,
    commit: String,
    workings: Vec<Working>,
}

impl<'a, 'env> Record<'a, 'env> {
    fn read(wake: &'a Wake<'env>, repo: &'a Path) -> Result<Self, String> {
        let commit = git(
            wake,
            repo,
            &["rev-parse", "--verify", "refs/remotes/origin/main^{commit}"],
            &[],
        )?;
        let mut record = Self {
            wake,
            repo,
            commit: commit.trim().to_owned(),
            workings: Vec::new(),
        };
        let files = record.git(
            &[
                "grep",
                "-l",
                "-E",
                "^face[[:space:]]*=",
                &record.commit,
                "--",
                ":(glob)workings/*/working.toml",
            ],
            &[1],
        )?;
        for file in files.lines() {
            let Some(casting) = file
                .split_once(':')
                .and_then(|(_, path)| {
                    path.strip_prefix("workings/")?
                        .strip_suffix("/working.toml")
                })
                .filter(|name| {
                    kebab(name)
                        && name
                            .split_once('-')
                            .is_some_and(|(n, _)| n.bytes().all(|byte| byte.is_ascii_digit()))
                })
            else {
                continue;
            };
            let metadata = record.git(&["show", file], &[])?;
            let Ok(metadata) = metadata.parse::<toml::Table>() else {
                continue;
            };
            let Some(face) = metadata.get("face").and_then(toml::Value::as_str) else {
                continue;
            };
            let wear_closed = metadata
                .get("wear_closed")
                .and_then(toml::Value::as_datetime)
                .is_some_and(|value| value.date.is_some() && value.time.is_none());
            let published =
                metadata.get("stage").and_then(toml::Value::as_str) == Some("published");
            record.workings.push(Working {
                casting: casting.to_owned(),
                face: face_slug(face),
                wear_closed,
                published,
            });
        }
        Ok(record)
    }

    fn git(&self, args: &[&str], allowed: &[i32]) -> Result<String, String> {
        git(self.wake, self.repo, args, allowed)
    }

    fn notes_closed(&self, working: &Working) -> Result<bool, String> {
        let root = format!("workings/{}", working.casting);
        let marker = format!("{root}/field-notes.closed");
        let notes = format!("{root}/entry/field-notes.md");
        let files = self.git(&["ls-tree", &self.commit, "--", &marker, &notes], &[])?;
        let mut close = None;
        let mut blob = None;
        for line in files.lines() {
            let Some((info, file)) = line.split_once('\t') else {
                return Err("invalid Field Notes tree entry".into());
            };
            let Some(oid) = info
                .strip_prefix("100644 blob ")
                .or_else(|| info.strip_prefix("100755 blob "))
            else {
                return Ok(false);
            };
            if file == marker {
                close = Some(self.git(&["cat-file", "blob", oid], &[])?);
            } else if file == notes {
                blob = Some(oid);
            }
        }
        Ok(notes_closed(close.as_deref(), blob))
    }
}

fn git(wake: &Wake<'_>, repo: &Path, args: &[&str], allowed: &[i32]) -> Result<String, String> {
    let mut command = vec!["-C".into(), repo.as_os_str().to_owned()];
    command.extend(args.iter().map(OsString::from));
    wake.call_allowing("git", &command, None, allowed, CALL_BOUND)
        .map_err(|_| "cannot read the pushed working record".to_owned())
}

fn notes_closed(marker: Option<&str>, blob: Option<&str>) -> bool {
    marker.and_then(|marker| marker.strip_suffix('\n')) == Some(blob.unwrap_or("none"))
}

fn commission(
    wake: &Wake<'_>,
    sweep: &Sweep,
    wheel: &Path,
    working: &Working,
    archive: &Path,
) -> Result<Option<&'static str>, String> {
    let slug = format!("{ENTRY}-{}", working.casting);
    let alias = format!("weforge-method.{slug}");
    let rows = wake.json(&[
        "bd", "list", "--label", ENTRY, "--label", &slug, "--all", "--limit", "2", "--json",
    ])?;
    let rows = rows
        .as_array()
        .ok_or("Wheel entry list did not return beads")?;
    let new_id;
    let (id, assignee) = match rows.as_slice() {
        [] => {
            let number = working
                .casting
                .split_once('-')
                .expect("validated casting")
                .0;
            let entry = format!("entries/{number}-{}/entry.toml", working.face);
            let kept = git(
                wake,
                wheel,
                &["ls-tree", "refs/remotes/rad/main", "--", &entry],
                &[],
            )
            .map_err(|_| "cannot read the Wheel checkout's rad/main")?;
            if !kept.is_empty() {
                return Ok(Some("The Wheel already has an entry for this face."));
            }
            let title = format!("Carry the Wheel entry for {}", working.casting);
            new_id = wake.gc(&[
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
        [row] if row["status"] == "closed" => {
            return Ok(Some("The entry charge for this working is already closed."));
        }
        [row] => (
            text(row, "id").ok_or("Wheel entry bead has no ID")?,
            text(row, "assignee").unwrap_or(""),
        ),
        _ => return Err(format!("more than one bead holds {slug}")),
    };
    if !assignee.is_empty() && assignee != alias {
        return Err(format!("{slug} is assigned outside its entry hand"));
    }
    let comments = wake.json(&["bd", "comments", id, "--json"])?;
    let comments = comments
        .as_array()
        .ok_or("Wheel entry comments did not return a list")?;
    let requested = format!("Archive: {}", archive.display());
    let replacement = if let Some(record) = charge::record(comments, &alias) {
        let opening = format!("Charge for {alias}");
        let charge = comments
            .iter()
            .rev()
            .find_map(|comment| {
                let text = text(comment, "text")?;
                let at = Utc::parse(comment["created_at"].as_str()?).ok()?;
                (at == record.at && text.lines().next() == Some(opening.as_str())).then_some(text)
            })
            .ok_or("cannot read the governing entry charge")?;
        !charge.lines().any(|line| line == requested)
    } else {
        if charge::aliases(comments).contains(&alias) {
            return Err(format!("{slug} has an unreadable charge"));
        }
        let comment = format!(
            "Charge for {alias}\nWorks: alone\nCharge: below\n\n\
             Carry one Wheel entry by docs/new-entry.md in this worktree.\n\
             Casting: {}\n{requested}\n\
             Verify the fresh intake and both closes by the routine. Follow its \
             checks, live notice to the liaison, and circle clearance for retirement. \
             Mail the Mayor once with the outcome, then close the bead and the hand. \
             The hand's repository is {}.",
            working.casting,
            wheel.display(),
        );
        wake.gc(&["bd", "comments", "add", id, &comment])?;
        false
    };
    if assignee.is_empty() {
        wake.gc(&["bd", "update", id, "--assignee", &alias])?;
    }
    if hand_session(sweep.sessions()?, &alias).is_none() {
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
        if crate::hand::takes_kind(wake.city)? {
            hand.extend(["--kind", "implement"]);
        }
        hand.push("--no-attach");
        wake.gc_within(&hand, MAIL_BOUND)?;
    }
    Ok(replacement.then_some("A different sealing is on the existing entry charge."))
}

#[cfg(test)]
mod tests;
