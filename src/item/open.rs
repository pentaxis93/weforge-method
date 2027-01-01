use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::Env;
use super::bead::{Item, Pointer, is_sha256};
use crate::{clock::Utc, process, rigs, workflow};

pub type BeadReads = BTreeMap<String, Result<Value, String>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Deadline {
    At(Utc),
    None,
    Unread,
}

impl fmt::Display for Deadline {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::At(at) => write!(out, "{at}"),
            Self::None => out.write_str("none"),
            Self::Unread => out.write_str("unread"),
        }
    }
}

pub fn deadline(item: &Item, opened: &BeadReads) -> Deadline {
    match due(item, opened) {
        Ok(Some(at)) => Deadline::At(at),
        Ok(None) => Deadline::None,
        Err(_) => Deadline::Unread,
    }
}

/// The item's earliest deadline, its own or a pointed bead's, or why that could
/// not be read.
pub(super) fn due<'a>(item: &Item, opened: &'a BeadReads) -> Result<Option<Utc>, &'a str> {
    if let Some(at) = item.due {
        return Ok(Some(at));
    }

    let mut earliest = None;
    for id in bead_ids(item) {
        let bead = match opened.get(id) {
            Some(Ok(bead)) => bead,
            Some(Err(why)) => return Err(why),
            None => return Err("its beads were not read in time"),
        };
        for time in [
            &bead["due_at"],
            &bead["metadata"]["weforge.escalation.deadline"],
        ] {
            if time.is_null() || time.as_str() == Some("") {
                continue;
            }
            let Some(at) = time.as_str().and_then(|text| Utc::parse(text).ok()) else {
                return Err("a pointed bead holds a time that is not one");
            };
            earliest = Some(earliest.map_or(at, |previous: Utc| previous.min(at)));
        }
    }
    Ok(earliest)
}

pub(super) fn bead_ids(item: &Item) -> impl Iterator<Item = &str> {
    item.points.iter().filter_map(move |point| match point {
        Pointer::Bead(id) if !item.private => Some(id.as_str()),
        _ => None,
    })
}

pub(super) struct Reader<'a> {
    city: &'a Path,
    env: Env,
    until: Instant,
    direct_only: bool,
    list_only: bool,
}

impl<'a> Reader<'a> {
    pub(super) fn new(city: &'a Path, env: &Env, until: Instant) -> Self {
        let mut env = env.clone();
        for key in ["BEADS_DIR", "BEADS_DB", "BD_DB"] {
            env.remove(OsStr::new(key));
        }
        Self {
            city,
            env,
            until,
            direct_only: false,
            list_only: false,
        }
    }

    pub(super) fn direct(city: &'a Path, env: &Env, until: Instant) -> Self {
        Self {
            direct_only: true,
            list_only: true,
            ..Self::new(city, env, until)
        }
    }

    pub(super) fn deadlines(city: &'a Path, env: &Env, until: Instant) -> Self {
        Self {
            list_only: true,
            ..Self::new(city, env, until)
        }
    }

    pub(super) fn append_pointers(&self, item: &Item, lines: &mut Vec<String>) -> Deadline {
        let (beads, stores) = self.beads(bead_ids(item));
        for point in &item.points {
            let opened = match point {
                Pointer::Bead(id) => self.append_bead(id, &beads, &stores, lines),
                Pointer::Mail(id) => self.gc(&["mail", "peek", id]).map(|text| {
                    lines.push(format!("mail: {id}"));
                    lines.extend(text.lines().map(|line| format!("mail content: {line}")));
                }),
                Pointer::File {
                    path,
                    digest: recorded,
                } => self.append_file(path, recorded.as_deref(), lines),
                _ => {
                    lines.push(format!("not opened: {point}"));
                    continue;
                }
            };
            if let Err(why) = opened {
                lines.push(format!("not read: {point}: {why}"));
            }
        }
        deadline(item, &beads)
    }

    pub(super) fn beads<'i>(
        &self,
        ids: impl IntoIterator<Item = &'i str>,
    ) -> (BeadReads, BTreeMap<&'i str, Option<String>>) {
        let mut reads = BTreeMap::new();
        let mut stores = BTreeMap::new();
        let mut ids = ids.into_iter().peekable();
        if ids.peek().is_none() {
            return (reads, stores);
        }

        let listing = rigs::listing_or(self.city, || {
            if self.direct_only {
                Err("the city files do not name the stores".into())
            } else {
                self.gc_json(&["rig", "list", "--json"])
            }
        });
        let mut groups = BTreeMap::<Option<&str>, Vec<&str>>::new();
        for id in ids {
            let rig = listing
                .as_ref()
                .map_err(String::as_str)
                .and_then(|listing| {
                    workflow::rig_of(id, listing)
                        .map_err(|_| "the bead's store could not be identified")
                });
            match rig {
                Ok((rig, _)) => groups.entry(rig).or_default().push(id),
                Err(why) => {
                    reads.insert(id.to_owned(), Err(why.to_owned()));
                }
            }
        }

        for (store, ids) in groups {
            let mut args = workflow::bd(store);
            let listed = ids.join(",");
            if self.list_only {
                // The prompt's hook has seconds, and `show` of a large store's
                // beads takes most of them. `list` answers the same keys the
                // deadlines are read from, with the kinds it hides asked for.
                args.extend(["list", "--all", "-n", "0"]);
                args.extend(["--include-infra", "--include-gates", "--include-templates"]);
                args.extend(["--id", &listed]);
            } else {
                args.push("show");
                args.extend(ids.iter().copied());
            }
            args.push("--json");
            let answer = self.bd(&args).and_then(|json| match json {
                Value::Array(rows) => Ok(rows),
                _ => Err("bd returned no bead array".into()),
            });
            for id in ids {
                stores.insert(id, store.map(str::to_owned));
                let bead = answer.as_ref().map_err(Clone::clone).and_then(|rows| {
                    rows.iter()
                        .find(|row| row["id"].as_str() == Some(id))
                        .cloned()
                        .ok_or_else(|| "bd did not return this exact id".into())
                });
                reads.insert(id.to_owned(), bead);
            }
        }
        (reads, stores)
    }

    fn append_bead(
        &self,
        id: &str,
        beads: &BeadReads,
        stores: &BTreeMap<&str, Option<String>>,
        lines: &mut Vec<String>,
    ) -> Result<(), String> {
        let bead = beads
            .get(id)
            .ok_or("no bead answer")?
            .as_ref()
            .map_err(Clone::clone)?;
        lines.push(format!("bead: {bead}"));
        let mut args = workflow::bd(stores.get(id).and_then(Option::as_deref));
        args.extend(["comments", id, "--json"]);
        let comments = self.bd(&args)?;
        let comments = comments
            .as_array()
            .ok_or("bd comments returned no comment array")?;
        lines.extend(
            comments
                .iter()
                .map(|comment| format!("bead comment: {id} {comment}")),
        );
        Ok(())
    }

    fn append_file(
        &self,
        path: &str,
        recorded: Option<&str>,
        lines: &mut Vec<String>,
    ) -> Result<(), String> {
        let recorded = recorded.ok_or("no recorded digest")?;
        let current = digest(
            self.city,
            &self.env,
            &["--zero", "--", path],
            None,
            self.remaining()?,
        )?;
        let result = if recorded == current {
            "unchanged"
        } else {
            "changed"
        };
        lines.push(format!(
            "file: {path} recorded {recorded} current {current} {result}"
        ));
        Ok(())
    }

    fn bd(&self, args: &[&str]) -> Result<Value, String> {
        match rigs::bd_direct(self.city, &self.env, args, self.remaining()?) {
            Some(result) => result,
            None if self.direct_only => Err("the city files do not name the store".into()),
            None => self.gc_json(args),
        }
    }

    fn gc_json(&self, args: &[&str]) -> Result<Value, String> {
        serde_json::from_str(&self.gc(args)?).map_err(|_| "gc returned no JSON answer".into())
    }

    fn gc(&self, args: &[&str]) -> Result<String, String> {
        let mut argv = vec![OsString::from("--city"), self.city.as_os_str().to_owned()];
        argv.extend(args.iter().map(OsString::from));
        process::run_bounded(
            OsStr::new("gc"),
            &argv,
            self.city,
            &self.env,
            &[],
            None,
            self.remaining()?,
        )
        .map(|output| output.stdout)
        .map_err(|error| {
            if error.status == -1 {
                format!("gc {}: {}", args[0], error.output)
            } else {
                format!("gc {} exited {}", args[0], error.status)
            }
        })
    }

    fn remaining(&self) -> Result<Duration, String> {
        self.until
            .checked_duration_since(Instant::now())
            .ok_or_else(|| "pointer read time expired".into())
    }
}

pub(super) fn digest(
    city: &Path,
    env: &Env,
    args: &[&str],
    input: Option<&[u8]>,
    bound: Duration,
) -> Result<String, String> {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let failed = || "could not compute a SHA-256 digest".to_owned();
    let output = process::run_bounded(OsStr::new("sha256sum"), &args, city, env, &[], input, bound)
        .map_err(|_| failed())?;
    let digest = output.stdout.split_whitespace().next().ok_or_else(failed)?;
    if !is_sha256(digest) {
        return Err(failed());
    }
    Ok(digest.to_ascii_lowercase())
}
