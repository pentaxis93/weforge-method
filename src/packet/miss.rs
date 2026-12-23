//! The misses ledger: `misses.jsonl` in the state directory, one event per
//! line. A miss is a thing a packet lacked (recall) or carried without use
//! (precision); its state is the fold of its events. A miss closes as fixed
//! only on a checked rerun or a passing test, so a closed miss is a measured
//! one; every check that fails refuses and appends nothing.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use super::config::Config;
use super::git::git;
use super::ledger::{io_failure, read_manifest};
use super::{Env, PacketError};
use crate::capacity::readings::{append_lines, load_lines, locked};
use crate::pin::PROGRAM_PATHS;

/// The misses ledger's file in the state directory.
pub const LEDGER: &str = "misses.jsonl";

/// What a recall miss was found by.
pub const RECALL_SOURCES: [&str; 3] = ["designer-unverified", "review-missing", "recipe-diff"];
/// What a precision miss was found by.
pub const PRECISION_SOURCES: [&str; 1] = ["unused"];
/// The kinds of material a packet carries.
pub const MATERIALS: [&str; 7] = [
    "rules",
    "enforcing-code",
    "outside-readers",
    "decision-history",
    "domain-concept",
    "reading-list",
    "live-state",
];
/// The steps of the builder a miss can be put down to.
pub const CAUSES: [&str; 12] = [
    "scan:inventory",
    "scan:rule-enforcer",
    "scan:deps",
    "scan:beads",
    "scan:reading-list",
    "select:vocabulary",
    "select:judgment",
    "select:matrix",
    "assemble:privacy",
    "assemble:size",
    "config:packets",
    "caller:brief",
];

/// The item a miss names when the reader that was missed is out of reach.
const OUT_OF_REACH: &str = "out-of-reach-reader";
/// The name `--fix-repo` gives the city's own repository.
const CITY: &str = "city";
/// The pack's entry in `packets.toml` when `WEFORGE_PACK_DIR` names none.
const PACK_NAME: &str = "weforge-method";
/// How long a closing test may run.
const TEST_TIMEOUT: Duration = Duration::from_secs(1800);

/// A miss, as its events fold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Miss {
    pub id: String,
    pub packet: String,
    pub at: String,
    pub kind: String,
    pub source: String,
    pub material: String,
    pub item: String,
    pub causes: Vec<String>,
    pub note: Option<String>,
    /// How it closed, `fixed` or `wontfix`; `None` while it is open.
    pub closed: Option<String>,
}

impl Miss {
    pub fn is_open(&self) -> bool {
        self.closed.is_none()
    }

    pub fn is_recall(&self) -> bool {
        self.kind == "recall"
    }
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_string()
}

/// The misses the events give, in the order they were added. A `close` event
/// for a miss never added is ignored, and a second close of one is too.
pub fn fold(events: &[Value]) -> Vec<Miss> {
    let mut misses: Vec<Miss> = Vec::new();
    for event in events {
        match event["event"].as_str() {
            Some("add") => misses.push(Miss {
                id: text(event, "miss"),
                packet: text(event, "packet"),
                at: text(event, "at"),
                kind: text(event, "kind"),
                source: text(event, "source"),
                material: text(event, "material"),
                item: text(event, "item"),
                causes: event["causes"]
                    .as_array()
                    .map(|causes| {
                        causes
                            .iter()
                            .filter_map(|cause| cause.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default(),
                note: event["note"].as_str().map(str::to_string),
                closed: None,
            }),
            Some("close") => {
                let id = text(event, "miss");
                if let Some(miss) = misses.iter_mut().find(|miss| miss.id == id)
                    && miss.closed.is_none()
                {
                    miss.closed = Some(text(event, "disposition"));
                }
            }
            _ => {}
        }
    }
    misses
}

/// The events of the ledger in `dir`, in order; none when it is absent.
pub fn events(dir: &Path) -> Result<Vec<Value>, PacketError> {
    load_lines(&dir.join(LEDGER))
        .map_err(|error| io_failure("the misses ledger cannot be read", &error))
}

/// The misses of the ledger in `dir`.
pub fn misses(dir: &Path) -> Result<Vec<Miss>, PacketError> {
    Ok(fold(&events(dir)?))
}

/// The id the next miss added on `date` (`YYYYMMDD`) takes: one more than the
/// number of misses added that day, in three digits or more.
fn next_id(events: &[Value], date: &str) -> String {
    let prefix = format!("miss-{date}-");
    let taken = events
        .iter()
        .filter(|event| {
            event["event"] == "add"
                && event["miss"]
                    .as_str()
                    .is_some_and(|id| id.starts_with(&prefix))
        })
        .count();
    format!("{prefix}{:03}", taken + 1)
}

fn now(env: &Env) -> Result<String, PacketError> {
    crate::clock::now(env)
        .map(|now| now.to_string())
        .map_err(|error| PacketError::Failed(format!("the clock: {error}")))
}

/// What `miss add` is given.
pub struct Add<'a> {
    pub packet: &'a str,
    pub kind: &'a str,
    pub source: &'a str,
    pub material: &'a str,
    pub item: &'a str,
    pub causes: &'a [String],
    pub note: Option<&'a str>,
}

/// Record a miss and return its id. The kind, the source against the kind, the
/// material, every cause and the packet's manifest are checked first, each a
/// usage error.
pub fn add(env: &Env, config: &Config, add: &Add) -> Result<String, PacketError> {
    let sources: &[&str] = match add.kind {
        "recall" => &RECALL_SOURCES,
        "precision" => &PRECISION_SOURCES,
        other => {
            return Err(PacketError::Usage(format!(
                "{other:?} is not a miss kind: recall or precision"
            )));
        }
    };
    if !sources.contains(&add.source) {
        return Err(PacketError::Usage(format!(
            "a {} miss takes one of the sources {}, not {:?}",
            add.kind,
            sources.join(", "),
            add.source
        )));
    }
    if !MATERIALS.contains(&add.material) {
        return Err(PacketError::Usage(format!(
            "{:?} is not a kind of material: {}",
            add.material,
            MATERIALS.join(", ")
        )));
    }
    if add.item.trim().is_empty() {
        return Err(PacketError::Usage("the miss's item is empty".into()));
    }
    let mut causes: Vec<&str> = Vec::new();
    for cause in add.causes {
        if !CAUSES.contains(&cause.as_str()) {
            return Err(PacketError::Usage(format!(
                "{cause:?} is not a cause: {}",
                CAUSES.join(", ")
            )));
        }
        if !causes.contains(&cause.as_str()) {
            causes.push(cause);
        }
    }
    if causes.is_empty() {
        return Err(PacketError::Usage("a miss needs a cause".into()));
    }
    read_manifest(&config.dir, add.packet)?;

    let at = now(env)?;
    let date = at[..10].replace('-', "");
    locked(&config.dir, LEDGER, |path| {
        let lines: Vec<Value> = load_lines(path)?;
        let id = next_id(&lines, &date);
        let mut event = json!({
            "event": "add", "miss": id, "packet": add.packet, "at": at,
            "kind": add.kind, "source": add.source, "material": add.material,
            "item": add.item, "causes": causes,
        });
        if let Some(note) = add.note {
            event["note"] = json!(note);
        }
        append_lines(path, &[event])?;
        Ok(id)
    })
    .map_err(|error| io_failure("the misses ledger cannot be written", &error))
}

/// One line per miss: id, state, packet, kind, material and item, the item
/// last for it may hold spaces. `open` leaves out the closed ones; `packet`
/// keeps those of one packet.
pub fn list(config: &Config, open: bool, packet: Option<&str>) -> Result<Vec<String>, PacketError> {
    Ok(misses(&config.dir)?
        .into_iter()
        .filter(|miss| !open || miss.is_open())
        .filter(|miss| packet.is_none_or(|packet| miss.packet == packet))
        .map(|miss| {
            format!(
                "{} {} {} {} {} {}",
                miss.id,
                if miss.is_open() { "open" } else { "closed" },
                miss.packet,
                miss.kind,
                miss.material,
                miss.item
            )
        })
        .collect())
}

/// What `miss close` is given.
pub struct Close<'a> {
    pub miss: &'a str,
    pub disposition: &'a str,
    pub fix_commit: Option<&'a str>,
    pub fix_repo: Option<&'a str>,
    pub verified_rerun: Option<&'a str>,
    pub verified_test: Option<&'a str>,
    pub reason: Option<&'a str>,
}

/// A repository a fix can be in, and what its checks are.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    /// The pack's own repository: its commit, and the installed build's when
    /// the fix touches the program, are checked, and a test runs there.
    Pack,
    /// The city: its commit is checked, and `packets.toml` must be clean.
    City,
    /// A repository a cut reads: the commit the cut pinned is checked.
    Target,
}

#[derive(Debug, Clone)]
struct Repository {
    name: String,
    path: PathBuf,
    place: Place,
}

fn usage(message: impl Into<String>) -> PacketError {
    PacketError::Usage(message.into())
}

fn refuse(message: impl Into<String>) -> PacketError {
    PacketError::Refused(message.into())
}

fn is_hex_commit(text: &str) -> bool {
    (7..=40).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// A name `cargo test --exact` can take: a path of identifiers.
fn is_test_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b':'))
}

/// Close the miss `close.miss`, checking what its disposition needs, and
/// return the line to print.
pub fn close(
    env: &Env,
    city: &Path,
    config: &Config,
    close: &Close,
) -> Result<String, PacketError> {
    let mut event = match close.disposition {
        "wontfix" => {
            let reason = close.reason.map(str::trim).unwrap_or_default();
            if reason.is_empty() {
                return Err(usage("closing as wontfix needs --reason"));
            }
            json!({"disposition": "wontfix", "reason": reason})
        }
        "fixed" => {
            let fix = close
                .fix_commit
                .ok_or_else(|| usage("closing as fixed needs --fix-commit"))?;
            if !is_hex_commit(fix) {
                return Err(usage("--fix-commit is a commit's hexadecimal id"));
            }
            match (close.verified_rerun, close.verified_test) {
                (Some(_), None) | (None, Some(_)) => {}
                _ => {
                    return Err(usage(
                        "closing as fixed needs exactly one of --verified-rerun and --verified-test",
                    ));
                }
            }
            if let Some(name) = close.verified_test
                && !is_test_name(name)
            {
                return Err(usage(format!("{name:?} is not a test's name")));
            }
            json!({"disposition": "fixed", "fix_commit": fix})
        }
        other => return Err(usage(format!("{other:?} is not a disposition"))),
    };
    let found = misses(&config.dir)?
        .into_iter()
        .find(|miss| miss.id == close.miss)
        .ok_or_else(|| usage(format!("no miss is named {}", close.miss)))?;
    if !found.is_open() {
        return Err(refuse(format!("{} is already closed", found.id)));
    }

    if close.disposition == "fixed" {
        let fix = close.fix_commit.expect("a fix commit was checked above");
        let repos = Repositories::new(env, city, config);
        let repo = match (close.verified_rerun, close.verified_test) {
            (Some(rerun), None) => {
                let manifest = read_manifest(&config.dir, rerun)?;
                let repo = repos.fix_repository(env, close.fix_repo, fix, Some(&manifest))?;
                check_rerun(env, &found, fix, &repo, &manifest)?;
                event["verified_rerun"] = json!(rerun);
                repo
            }
            (None, Some(name)) => {
                let repo = repos.fix_repository(env, close.fix_repo, fix, None)?;
                check_test(env, &repo, fix, name)?;
                event["verified_test"] = json!(name);
                repo
            }
            _ => unreachable!("exactly one verification was checked above"),
        };
        event["fix_repo"] = json!(repo.name);
        if let Some(reason) = close
            .reason
            .map(str::trim)
            .filter(|reason| !reason.is_empty())
        {
            event["reason"] = json!(reason);
        }
    }

    let at = now(env)?;
    event["event"] = json!("close");
    event["miss"] = json!(found.id);
    event["at"] = json!(at);
    // The checks ran without the lock, for a test can take minutes; the state
    // is read again under it, so two closes of one miss never both append.
    locked(&config.dir, LEDGER, |path| {
        let lines: Vec<Value> = load_lines(path)?;
        let still_open = fold(&lines)
            .iter()
            .any(|miss| miss.id == found.id && miss.is_open());
        if !still_open {
            return Ok(false);
        }
        append_lines(path, &[event])?;
        Ok(true)
    })
    .map_err(|error| io_failure("the misses ledger cannot be written", &error))
    .and_then(|appended| {
        if appended {
            Ok(format!("closed: {} {}", found.id, close.disposition))
        } else {
            Err(refuse(format!("{} is already closed", found.id)))
        }
    })
}

/// The repositories a fix can be in.
struct Repositories<'a> {
    city: &'a Path,
    config: &'a Config,
    pack: Option<Repository>,
}

impl<'a> Repositories<'a> {
    fn new(env: &Env, city: &'a Path, config: &'a Config) -> Self {
        Repositories {
            city,
            config,
            pack: pack_repository(env, config),
        }
    }

    fn city(&self) -> Repository {
        Repository {
            name: CITY.to_string(),
            path: self.city.to_path_buf(),
            place: Place::City,
        }
    }

    /// The repository `name` names: `city`, a repository of `packets.toml`
    /// (the pack's entry is the pack), or nothing.
    fn named(&self, name: &str) -> Option<Repository> {
        if name == CITY {
            return Some(self.city());
        }
        if let Some(pack) = self.pack.as_ref().filter(|pack| pack.name == name) {
            return Some(pack.clone());
        }
        let path = self
            .config
            .repos
            .get(name)
            .map(|entry| entry.path.clone())
            .or_else(|| {
                self.config
                    .app_reachable
                    .get(name)
                    .map(|entry| entry.path.clone())
            })?;
        Some(Repository {
            name: name.to_string(),
            path,
            place: Place::Target,
        })
    }

    /// The repository the fix is in: `--fix-repo`, else the first of the
    /// pack's, the city and the rerun's own in which `fix` is a commit.
    fn fix_repository(
        &self,
        env: &Env,
        named: Option<&str>,
        fix: &str,
        rerun: Option<&Value>,
    ) -> Result<Repository, PacketError> {
        if let Some(name) = named {
            let repo = self
                .named(name)
                .ok_or_else(|| usage(format!("{name} is not a repository of packets.toml")))?;
            if !has_commit(env, &repo.path, fix)? {
                return Err(refuse(format!("{name} holds no commit {fix}")));
            }
            return Ok(repo);
        }
        let mut candidates: Vec<Repository> = self.pack.iter().cloned().collect();
        candidates.push(self.city());
        if let Some(repos) = rerun.and_then(|manifest| manifest["repos"].as_object()) {
            candidates.extend(
                repos
                    .keys()
                    .filter_map(|name| self.named(name).filter(|repo| repo.place == Place::Target)),
            );
        }
        for repo in candidates {
            if has_commit(env, &repo.path, fix)? {
                return Ok(repo);
            }
        }
        Err(refuse(format!(
            "no repository of the pack, the city or the rerun holds commit {fix}"
        )))
    }
}

/// The pack's repository: the entry of `packets.toml` whose path is the top
/// level of `WEFORGE_PACK_DIR`, else the entry named `weforge-method`.
fn pack_repository(env: &Env, config: &Config) -> Option<Repository> {
    let top = env
        .get(OsStr::new("WEFORGE_PACK_DIR"))
        .filter(|dir| !dir.is_empty())
        .and_then(|dir| {
            let output = git(
                env,
                Path::new(dir),
                &["rev-parse", "--show-toplevel"],
                None,
                &[128],
            )
            .ok()?;
            let top = String::from_utf8(output.stdout).ok()?;
            if output.code != 0 {
                return None;
            }
            std::fs::canonicalize(top.trim()).ok()
        });
    let entry = |name: &str| {
        config.repos.get(name).map(|entry| Repository {
            name: name.to_string(),
            path: entry.path.clone(),
            place: Place::Pack,
        })
    };
    let at_top = top.and_then(|top| {
        config
            .repos
            .iter()
            .find(|(_, entry)| std::fs::canonicalize(&entry.path).is_ok_and(|path| path == top))
            .map(|(name, _)| name.as_str())
    });
    entry(at_top.unwrap_or(PACK_NAME))
}

/// Whether `commit` names a commit in `repo`.
fn has_commit(env: &Env, repo: &Path, commit: &str) -> Result<bool, PacketError> {
    let spec = format!("{commit}^{{commit}}");
    Ok(git(env, repo, &["cat-file", "-e", &spec], None, &[1, 128])?.code == 0)
}

/// Whether `ancestor` is `descendant` or one of its ancestors in `repo`.
fn is_ancestor(
    env: &Env,
    repo: &Path,
    ancestor: &str,
    descendant: &str,
) -> Result<bool, PacketError> {
    Ok(git(
        env,
        repo,
        &["merge-base", "--is-ancestor", ancestor, descendant],
        None,
        &[1, 128],
    )?
    .code
        == 0)
}

/// Whether the commit changes a path of `PROGRAM_PATHS`. A merge commit lists
/// the paths its merged branch changed too.
fn touches_program(env: &Env, repo: &Path, commit: &str) -> Result<bool, PacketError> {
    let output = git(
        env,
        repo,
        &[
            "diff-tree",
            "--root",
            "-m",
            "--first-parent",
            "--no-commit-id",
            "--name-only",
            "-r",
            commit,
        ],
        None,
        &[],
    )?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .any(is_program_path))
}

fn is_program_path(path: &str) -> bool {
    PROGRAM_PATHS.iter().any(|program| {
        if program.ends_with('/') {
            path.starts_with(program)
        } else {
            path == *program
        }
    })
}

/// A commit a manifest records, or why it cannot be used.
fn recorded<'a>(value: &'a Value, what: &str) -> Result<&'a str, PacketError> {
    let commit = value.as_str().unwrap_or_default();
    if commit.len() == 40 && commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Ok(commit)
    } else {
        Err(refuse(format!(
            "the rerun records no commit for {what} (it is {commit:?})"
        )))
    }
}

/// The item of a miss as a file of a repository, or `None` for a neutral
/// description (and for the out-of-reach reader, which is no file).
fn file_item(item: &str) -> Option<(&str, &str)> {
    let (repo, path) = item.split_once(':')?;
    (!repo.is_empty()
        && !path.is_empty()
        && !item.contains(char::is_whitespace)
        && repo
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')))
    .then_some((repo, path))
}

/// Whether the rerun left the miss's item out for the packet's size.
fn left_for_size(item: &str, manifest: &Value) -> bool {
    file_item(item).is_some_and(|(repo, path)| {
        manifest["left_out"].as_array().is_some_and(|files| {
            files
                .iter()
                .any(|file| file["repo"] == repo && file["path"] == path)
        })
    })
}

/// Whether the rerun's manifest holds the miss's item.
fn holds(item: &str, manifest: &Value) -> Option<bool> {
    if item == OUT_OF_REACH {
        return Some(manifest["out_of_reach_readers_detected"] == true);
    }
    let (repo, path) = file_item(item)?;
    Some(manifest["files"].as_array().is_some_and(|files| {
        files
            .iter()
            .any(|file| file["repo"] == repo && file["path"] == path)
    }))
}

/// The checks of a closing by a rerun: the manifest holds the item (recall) or
/// does not (precision), and was cut at or after the fix.
fn check_rerun(
    env: &Env,
    miss: &Miss,
    fix: &str,
    repo: &Repository,
    manifest: &Value,
) -> Result<(), PacketError> {
    let holding = holds(&miss.item, manifest).ok_or_else(|| {
        refuse("a miss recorded under a neutral description closes by a test or as wontfix")
    })?;
    match (miss.is_recall(), holding) {
        (true, false) => {
            return Err(refuse("the rerun's manifest does not hold the miss's item"));
        }
        (false, true) => return Err(refuse("the rerun's manifest still holds the miss's item")),
        (false, false) if left_for_size(&miss.item, manifest) => {
            return Err(refuse(
                "the rerun left the miss's item out for its size only, so it was still selected",
            ));
        }
        _ => {}
    }
    let includes = |what: &str, value: &Value| -> Result<(), PacketError> {
        let commit = recorded(value, what)?;
        if is_ancestor(env, &repo.path, fix, commit)? {
            Ok(())
        } else {
            Err(refuse(format!(
                "the rerun was cut at a {what} that does not include the fix"
            )))
        }
    };
    match repo.place {
        Place::Pack => {
            includes("pack commit", &manifest["pack_commit"])?;
            if touches_program(env, &repo.path, fix)? {
                includes("installed build", &manifest["binary_commit"])?;
            }
        }
        Place::City => {
            if manifest["packets_toml_clean"] != true {
                return Err(refuse(
                    "the rerun was cut with a packets.toml that differs from the city's commit",
                ));
            }
            includes("city commit", &manifest["city_commit"])?;
        }
        Place::Target => {
            let pinned = &manifest["repos"][repo.name.as_str()]["commit"];
            if pinned.is_null() {
                return Err(refuse(format!("the rerun did not read {}", repo.name)));
            }
            includes(&format!("commit of {}", repo.name), pinned)?;
        }
    }
    Ok(())
}

/// The checks of a closing by a test: the fix is in the pack's repository,
/// whose checkout is clean with the fix at or before `HEAD`, and the test
/// passes there, at least once and with no failure.
fn check_test(env: &Env, repo: &Repository, fix: &str, name: &str) -> Result<(), PacketError> {
    if repo.place != Place::Pack {
        return Err(refuse(
            "a test closes a fix in the pack's repository only; use --verified-rerun for another",
        ));
    }
    let status = git(env, &repo.path, &["status", "--porcelain"], None, &[])?;
    if !status.stdout.iter().all(u8::is_ascii_whitespace) {
        return Err(refuse(format!(
            "the checkout of {} is not clean",
            repo.name
        )));
    }
    if !is_ancestor(env, &repo.path, fix, "HEAD")? {
        return Err(refuse(format!(
            "the fix is not in the history of the checkout of {}",
            repo.name
        )));
    }
    let args = ["test", "--test", "packet", "--", "--exact", name].map(Into::into);
    let any_exit: Vec<i32> = (1..=255).collect();
    let output = crate::process::run_bounded(
        OsStr::new("cargo"),
        &args,
        &repo.path,
        env,
        &any_exit,
        None,
        TEST_TIMEOUT,
    )
    .map_err(|error| PacketError::Failed(format!("cargo test did not run: {}", error.output)))?;
    if output.status == 0 && passed_once(&output.stdout) {
        Ok(())
    } else {
        Err(refuse(format!(
            "the test {name} did not pass in {}",
            repo.name
        )))
    }
}

/// Whether `output` holds a `test result: ok. <n> passed; 0 failed` line with
/// `n >= 1`.
fn passed_once(output: &str) -> bool {
    output.lines().any(|line| {
        let Some(rest) = line.trim().strip_prefix("test result: ok. ") else {
            return false;
        };
        let mut words = rest.split_whitespace();
        let passed = words.next().and_then(|n| n.parse::<u64>().ok());
        let (word, failed_n, failed) = (words.next(), words.next(), words.next());
        passed.is_some_and(|n| n >= 1)
            && word == Some("passed;")
            && failed_n == Some("0")
            && failed.is_some_and(|word| word.starts_with("failed"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_event(id: &str, packet: &str, kind: &str, causes: &[&str]) -> Value {
        json!({
            "event": "add", "miss": id, "packet": packet, "at": "2026-12-18T15:00:00Z",
            "kind": kind, "source": "review-missing", "material": "rules",
            "item": "site:a.toml", "causes": causes,
        })
    }

    #[test]
    fn a_miss_is_open_until_a_close_event_and_closes_once() {
        let events = vec![
            add_event("miss-20261218-001", "pkt-a", "recall", &["scan:deps"]),
            add_event(
                "miss-20261218-002",
                "pkt-a",
                "precision",
                &["select:matrix"],
            ),
            json!({"event": "close", "miss": "miss-20261218-001", "disposition": "fixed"}),
            json!({"event": "close", "miss": "miss-20261218-001", "disposition": "wontfix"}),
            json!({"event": "close", "miss": "miss-never", "disposition": "fixed"}),
        ];
        let folded = fold(&events);
        assert_eq!(folded.len(), 2);
        assert_eq!(folded[0].closed.as_deref(), Some("fixed"));
        assert!(folded[1].is_open());
        assert!(folded[0].is_recall() && !folded[1].is_recall());
    }

    #[test]
    fn ids_count_the_misses_added_on_the_day() {
        let events = vec![
            add_event("miss-20261218-001", "pkt-a", "recall", &["scan:deps"]),
            json!({"event": "close", "miss": "miss-20261218-001", "disposition": "fixed"}),
            add_event("miss-20261217-001", "pkt-a", "recall", &["scan:deps"]),
        ];
        assert_eq!(next_id(&events, "20261218"), "miss-20261218-002");
        assert_eq!(next_id(&events, "20261219"), "miss-20261219-001");
    }

    #[test]
    fn the_program_paths_are_those_pin_names() {
        assert!(is_program_path("src/packet/miss.rs"));
        assert!(is_program_path("Cargo.lock"));
        assert!(is_program_path("nix/pack.nix"));
        assert!(!is_program_path("docs/delivery.md"));
        assert!(!is_program_path("Cargo.toml.bak"));
        assert!(!is_program_path("srcs/a.rs"));
    }

    #[test]
    fn an_item_is_a_file_unless_it_is_a_description() {
        assert_eq!(
            file_item("site:site/glossary.toml"),
            Some(("site", "site/glossary.toml"))
        );
        assert_eq!(file_item("the glossary rule"), None);
        assert_eq!(file_item("note: a description with a colon"), None);
        assert_eq!(file_item(OUT_OF_REACH), None);
    }

    #[test]
    fn a_passing_line_needs_one_passed_and_no_failure() {
        let line = |text: &str| passed_once(&format!("running 1 test\n{text}\n"));
        assert!(line(
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out"
        ));
        assert!(!line(
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out"
        ));
        assert!(!line("test result: FAILED. 0 passed; 1 failed; 0 ignored"));
        assert!(!line("test result: ok. 1 passed; 1 failed; 0 ignored"));
        assert!(!line("nothing"));
    }

    #[test]
    fn a_commit_is_hexadecimal_and_a_test_name_a_path() {
        assert!(is_hex_commit("abcdef1"));
        assert!(!is_hex_commit("abc"));
        assert!(!is_hex_commit("--upload-pack=x1"));
        assert!(is_test_name("a_test"));
        assert!(is_test_name("module::a_test"));
        assert!(!is_test_name("a test"));
        assert!(!is_test_name("--nocapture"));
    }
}
