//! The privacy gate: the one place every refusal of a cut's reading is decided,
//! before any file's bytes are read.
//!
//! The rule is default-deny. A repository enters a cut only when `packets.toml`
//! classifies it `Public`, or `AppReachable` and `--allow-private` authorizes it
//! on a cut whose destination is private; nothing else is read, and an
//! unclassified name is denied. Inside an admitted repository a path must be in
//! the pinned inventory, and two kinds of path are refused whatever the
//! configuration says: those the built-in secret patterns name (`unconditional`)
//! and those inside a place the cut must never read, namely a `never_include`
//! path, the liaison's notebook and the liaison's store (`places`). A refusal's
//! message names the repository and the rule, never a private path.

use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::os::unix::ffi::OsStringExt;
use std::path::{Component, Path, PathBuf};

use regex::Regex;
use serde_json::Value;

use super::config::{ALLOW_LISTED_FILE, Classified, Config, Dest, Repo};
use super::git::git;
use super::inventory::{Pinned, Reach};
use super::selection::{Selection, Slice};
use super::{Env, PacketError};
use crate::packet::glob::Glob;

fn refuse(message: impl Into<String>) -> PacketError {
    PacketError::Refused(message.into())
}

/// What stands for the name of a repository not marked public.
pub const PRIVATE_NAME: &str = "[private repository]";

/// The names a cut to a public destination may not write: of every repository
/// `packets.toml` does not mark public, its configured name and its directory's.
/// Whoever brought one into a text the program writes, the selector, the caller
/// or a store, it is templated, and a text that still holds one is refused.
/// Public files are carried as they are: what they name is public already. A
/// cut to a private destination has no name to withhold.
#[derive(Debug, Clone)]
pub struct Veil {
    /// The names to withhold.
    private: Vec<Regex>,
    /// The public names, so that one holding a private name stays whole.
    public: Vec<Regex>,
}

/// A pattern for each of `names`, whatever its case.
fn patterns(mut names: Vec<String>) -> Vec<Regex> {
    names.sort();
    names.dedup();
    names
        .iter()
        .map(|name| {
            Regex::new(&format!("(?i){}", regex::escape(name)))
                .expect("an escaped name is a valid pattern")
        })
        .collect()
}

/// Where any of `names` stands in `text` as a word of its own, no letter or
/// digit running into either end. Each name is looked for by itself, so that a
/// longer one that does not end at a word hides no shorter one.
fn words(names: &[Regex], text: &str) -> Vec<(usize, usize)> {
    let joins = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let mut found = Vec::new();
    for name in names {
        let mut from = 0;
        while let Some(hit) = name.find_at(text, from) {
            let (start, end) = (hit.start(), hit.end());
            if !joins(text[..start].chars().next_back()) && !joins(text[end..].chars().next()) {
                found.push((start, end));
            }
            from = start + text[start..].chars().next().map_or(1, char::len_utf8);
        }
    }
    found.sort_unstable();
    found
}

impl Veil {
    pub fn new(config: &Config, dest: &Dest) -> Veil {
        let mut private = Vec::new();
        let mut public = Vec::new();
        let repos = config
            .repos
            .iter()
            .map(|(name, entry)| (name, &entry.path, entry.public));
        let reachable = config
            .app_reachable
            .iter()
            .map(|(name, entry)| (name, &entry.path, false));
        for (name, path, is_public) in repos.chain(reachable) {
            let directory = path.file_name().map(|name| name.to_string_lossy());
            let names = if is_public { &mut public } else { &mut private };
            names.push(name.clone());
            names.extend(directory.map(|name| name.into_owned()));
        }
        if !dest.public {
            private.clear();
        }
        private.retain(|name| !public.iter().any(|open| open.eq_ignore_ascii_case(name)));
        Veil {
            private: patterns(private),
            public: patterns(public),
        }
    }

    /// The names still to be withheld in `text`.
    fn found(&self, text: &str) -> Vec<(usize, usize)> {
        let whole = words(&self.public, text);
        let mut found: Vec<(usize, usize)> = Vec::new();
        for (start, end) in words(&self.private, text) {
            let shielded = whole
                .iter()
                .any(|&(from, to)| from <= start && end <= to && to - from > end - start);
            if shielded {
                continue;
            }
            // Two names that overlap are withheld as one run.
            match found.last_mut() {
                Some(last) if start < last.1 => last.1 = last.1.max(end),
                _ => found.push((start, end)),
            }
        }
        found
    }

    /// `check` for a slug, as written and as an id spells it.
    pub fn check_slug(&self, slug: &str) -> Result<(), PacketError> {
        self.check(slug)?;
        self.check(&super::ledger::id_name(slug))
    }

    /// `text` with every withheld name templated.
    pub fn template(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        for (start, end) in self.found(text) {
            out.push_str(&text[at..start]);
            out.push_str(PRIVATE_NAME);
            at = end;
        }
        out.push_str(&text[at..]);
        out
    }

    /// Refuse a text that holds a withheld name. The message does not repeat it.
    pub fn check(&self, text: &str) -> Result<(), PacketError> {
        if self.found(text).is_empty() {
            Ok(())
        } else {
            Err(refuse(
                "a text of a public cut would name a repository packets.toml does not mark public",
            ))
        }
    }

    /// `check` for every string of `value`, its keys aside.
    pub fn check_value(&self, value: &Value) -> Result<(), PacketError> {
        match value {
            Value::String(text) => self.check(text),
            Value::Array(items) => items.iter().try_for_each(|item| self.check_value(item)),
            Value::Object(fields) => fields.values().try_for_each(|item| self.check_value(item)),
            _ => Ok(()),
        }
    }
}

/// Whether `path`, relative to its repository, is one the built-in secret
/// patterns name: a segment `.env` or beginning `.env.`, a name ending `.key`,
/// `.pem` or `_rsa`, or a path holding `/run/secrets` or
/// `antigravity-oauth-token`. It holds whatever `packets.toml` says. The
/// places the cut must not read are `places`, which need the city and the
/// environment.
pub fn unconditional(path: &str) -> bool {
    let lower = path.to_lowercase();
    if lower
        .split('/')
        .any(|segment| segment == ".env" || segment.starts_with(".env."))
    {
        return true;
    }
    let name = lower.rsplit('/').next().unwrap_or("");
    if [".key", ".pem", "_rsa"]
        .iter()
        .any(|suffix| name.ends_with(suffix))
    {
        return true;
    }
    format!("/{lower}").contains("/run/secrets") || lower.contains("antigravity-oauth-token")
}

/// Whether `path` is written as the directory it names: absolute, with no `..`
/// and through no symbolic link. What is not on disk holds no link.
fn is_plain(path: &Path) -> bool {
    path.is_absolute()
        && !path.components().any(|part| part == Component::ParentDir)
        && path
            .ancestors()
            .all(|above| match above.symlink_metadata() {
                Ok(found) => !found.is_symlink(),
                Err(error) => {
                    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
                }
            })
}

/// The directories a cut never reads: every `never_include` path, the liaison's
/// notebook and the liaison's store. A cut reads committed files, so a place is
/// matched by its path alone, and one that is not plain is refused: following it
/// through the working tree could move it off the files the commit holds there.
///
/// The notebook is `WEFORGE_LIAISON_NOTEBOOK` when it is set, else
/// `${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/<city's basename>/liaison-notebook`;
/// the store is `<city>/.gc/weforge-liaison/`.
fn places(env: &Env, city: &Path, config: &Config) -> Result<Vec<PathBuf>, PacketError> {
    let set = |name: &str| {
        env.get(OsStr::new(name))
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let notebook = match set("WEFORGE_LIAISON_NOTEBOOK") {
        Some(notebook) => notebook,
        None => set("XDG_STATE_HOME")
            .or_else(|| set("HOME").map(|home| home.join(".local/state")))
            .ok_or_else(|| {
                PacketError::Usage("the liaison's notebook place is not known: set HOME".into())
            })?
            .join("weforge-method")
            .join(city.file_name().unwrap_or_default())
            .join("liaison-notebook"),
    };

    let mut written: Vec<(String, PathBuf)> = config
        .never_include
        .iter()
        .enumerate()
        .map(|(at, path)| {
            let what = format!("never_include entry {} of packets.toml", at + 1);
            (what, path.clone())
        })
        .collect();
    written.push((
        "the liaison's notebook (WEFORGE_LIAISON_NOTEBOOK, XDG_STATE_HOME or HOME)".into(),
        notebook,
    ));
    written.push((
        "the liaison's store, .gc/weforge-liaison under the city's path,".into(),
        city.join(".gc/weforge-liaison"),
    ));
    written
        .into_iter()
        .map(|(what, path)| {
            // Without a trailing slash, which would follow a last link.
            let path: PathBuf = path.components().collect();
            if is_plain(&path) {
                Ok(path)
            } else {
                Err(refuse(format!(
                    "{what} must be an absolute path with no `..` and no symbolic link in it"
                )))
            }
        })
        .collect()
}

/// The places that lie inside `member`'s repository, relative to it as its
/// commit spells its paths. A place under any checkout names committed files of
/// them all, so each is matched. Refused: a repository inside a place, and a
/// configured path that is no checkout's root, under which the commit's paths
/// would not lie.
fn withheld(env: &Env, member: &Member, places: &[PathBuf]) -> Result<Vec<PathBuf>, PacketError> {
    let list = git(
        env,
        &member.path,
        &["worktree", "list", "--porcelain", "-z"],
        None,
        &[],
    )?;
    let checkouts: Vec<PathBuf> = list
        .stdout
        .split(|&byte| byte == 0)
        .filter_map(|line| line.strip_prefix(b"worktree "))
        .map(|path| PathBuf::from(OsString::from_vec(path.to_vec())))
        .collect();
    let table = if member.private {
        "privacy.app_reachable"
    } else {
        "repos"
    };
    let line = format!("{table}.{}.path of packets.toml", member.name);
    // Git records a linked worktree's path as it was written, so it is held to
    // what a place is, on disk or not.
    if !checkouts.iter().all(|path| is_plain(path)) {
        return Err(refuse(format!(
            "{line}: git records a worktree of it through a link; \
             run `git worktree repair <its real path>` or `git worktree prune`"
        )));
    }
    // As written, without a trailing slash: a path through a link is no
    // checkout's.
    if !checkouts.contains(&member.path.components().collect()) {
        return Err(refuse(format!(
            "{line} is not the root of a checkout, written with no `..` or link"
        )));
    }
    let mut withheld = Vec::new();
    for checkout in &checkouts {
        for place in places {
            if checkout.starts_with(place) {
                return Err(refuse(format!(
                    "configured repository {} is inside a never-included place",
                    member.name
                )));
            }
            if let Ok(rest) = place.strip_prefix(checkout) {
                withheld.push(rest.to_path_buf());
            }
        }
    }
    Ok(withheld)
}

/// A repository the cut may read.
#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub path: PathBuf,
    /// An authorized app-reachable repository.
    pub private: bool,
    /// Named by `--repo` or `--allow-private`.
    pub target: bool,
    /// In the cut's target set: named, or `always`. Every other admitted
    /// repository may be searched for dependency hits but is not scanned.
    pub in_cut: bool,
}

/// What a cut may read, as `admit` decided it.
#[derive(Debug, Clone)]
pub struct Admitted {
    /// The cut's destination, or `None` for a call that gives none (`deps`),
    /// which counts as public.
    pub dest: Option<Dest>,
    /// Every admitted repository, in name order.
    pub members: Vec<Member>,
    places: Vec<PathBuf>,
}

impl Admitted {
    /// The repositories of the cut's target set.
    pub fn cut(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|member| member.in_cut)
    }

    pub fn member(&self, name: &str) -> Option<&Member> {
        self.members.iter().find(|member| member.name == name)
    }

    /// Pin every repository of the cut: its commit, and the inventory a cut
    /// may read, which holds nothing the gate refuses unconditionally.
    pub fn pin(
        &self,
        env: &Env,
        config: &Config,
        active_working: Option<&str>,
    ) -> Result<Vec<Pinned>, PacketError> {
        self.cut()
            .map(|member| self.pin_member(env, config, member, active_working))
            .collect()
    }

    /// Pin one admitted repository, as `pin` does for each of the cut's.
    pub fn pin_member(
        &self,
        env: &Env,
        config: &Config,
        member: &Member,
        active_working: Option<&str>,
    ) -> Result<Pinned, PacketError> {
        let reach = if member.private {
            Reach::AppReachable {
                entry: &config.app_reachable[&member.name],
                active_working,
            }
        } else {
            Reach::Public
        };
        // Before anything of the repository is read.
        let withheld = withheld(env, member, &self.places)?;
        let mut repo = Pinned::read(env, &member.name, &member.path, &reach)?;
        repo.drop_under(withheld);
        Ok(repo)
    }
}

/// The rule that refuses `path` of `repo`, if one does.
fn forbidden(repo: &Pinned, path: &str) -> Option<&'static str> {
    if unconditional(path) {
        return Some("a built-in secret pattern");
    }
    repo.withheld
        .iter()
        .any(|place| Path::new(path).starts_with(place))
        .then_some("a never-included place, the notebook or the liaison's store")
}

/// Decide what a cut may read, before anything is read. `targets` are the
/// `--repo` repositories, as `Config::target` resolved them; `dest` is the
/// cut's destination, or `None` where the call gives none.
///
/// Refused (exit `3`): `--allow-private` unless the destination is private,
/// `--allow-private` of a repository that is not app-reachable, a target that is
/// neither public nor authorized, and a place that is not plain.
pub fn admit(
    env: &Env,
    city: &Path,
    config: &Config,
    dest: Option<&Dest>,
    targets: &[Repo],
    allow_private: &[String],
) -> Result<Admitted, PacketError> {
    let places = places(env, city, config)?;
    if !allow_private.is_empty() && dest.is_none_or(|dest| dest.public) {
        return Err(refuse(
            "--allow-private is refused when --dest is public: the output lands in public text",
        ));
    }

    let mut members: std::collections::BTreeMap<String, Member> = Default::default();
    for target in targets {
        let private = match target.classified {
            Classified::Public => false,
            Classified::AppReachable if allow_private.contains(&target.name) => true,
            Classified::AppReachable => {
                return Err(refuse(format!(
                    "{} is app-reachable: name it with --allow-private on a private --dest",
                    target.name
                )));
            }
            Classified::Private | Classified::Unknown => {
                return Err(refuse(format!(
                    "{} is not a public repository",
                    target.name
                )));
            }
        };
        members.insert(
            target.name.clone(),
            Member {
                name: target.name.clone(),
                path: target.path.clone(),
                private,
                target: true,
                in_cut: true,
            },
        );
    }
    for name in allow_private {
        let Some(entry) = config.app_reachable.get(name) else {
            return Err(refuse(format!(
                "{name} is not an app-reachable repository in packets.toml"
            )));
        };
        members.insert(
            name.clone(),
            Member {
                name: name.clone(),
                path: entry.path.clone(),
                private: true,
                target: true,
                in_cut: true,
            },
        );
    }
    // Every public repository is admitted: a dependency hit may lie
    // outside the targets. Only the target set is scanned.
    for (name, entry) in &config.repos {
        if entry.public && !members.contains_key(name) {
            members.insert(
                name.clone(),
                Member {
                    name: name.clone(),
                    path: entry.path.clone(),
                    private: false,
                    target: false,
                    in_cut: entry.always,
                },
            );
        }
    }

    Ok(Admitted {
        dest: dest.cloned(),
        members: members.into_values().collect(),
        places,
    })
}

/// An item of the plan after its glob is expanded and its checks passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub repo: String,
    pub path: String,
    pub slice: Slice,
    pub rank: u8,
    /// The reason the packet gives, after `reason`.
    pub reason: String,
}

/// Whether `path` holds a character class, which a glob here does not have:
/// brackets beside a glob's own marks, or with a range or a negation in them. A
/// bracket in an ordinary path, as `[draft]`, is none.
fn holds_a_class(path: &str) -> bool {
    path.split('[').skip(1).any(|rest| {
        rest.split_once(']').is_some_and(|(class, _)| {
            !class.is_empty()
                && !class.contains('/')
                && (is_glob(path)
                    || class.starts_with(['!', '^'])
                    || class.as_bytes().windows(3).any(|three| three[1] == b'-'))
        })
    })
}

/// A pattern of the plan that the matcher cannot read, and so did not.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unread {
    pub repo: String,
    pub pattern: String,
}

/// What the plan resolves to.
#[derive(Debug, Default)]
pub struct Resolution {
    pub items: Vec<Resolved>,
    pub unread: Vec<Unread>,
}

fn is_glob(path: &str) -> bool {
    path.contains(['*', '?', '{'])
}

/// Expand the plan against the pinned inventories, refusing (exit `3`) whatever
/// the gate does not admit: the plan's `dest` unless it is the cut's, an item in
/// a repository that is not admitted or not read, a path the secret patterns or
/// the never-read places refuse, a path not in the inventory at the recorded
/// commit (which covers untracked, ignored, absent and symbolic-link files and
/// an app-reachable file outside its allow-list and boundary), and an item that
/// names no tracked file. A pattern the matcher cannot read, with a brace left
/// open or a character class it takes for the brackets themselves, reads
/// nothing: it is given back by name and the rest of the plan is resolved,
/// unless what it spells is itself refused.
pub fn resolve(
    config: &Config,
    admitted: &Admitted,
    pinned: &[Pinned],
    plan: &Selection,
) -> Result<Resolution, PacketError> {
    if admitted.dest.as_ref().map(|dest| dest.name.as_str()) != Some(plan.dest.as_str()) {
        return Err(refuse("the plan's dest is not this cut's --dest"));
    }
    let mut resolved = Vec::new();
    let mut unread = Vec::new();
    for item in &plan.items {
        let member = admitted
            .member(&item.repo)
            .ok_or_else(|| refuse(format!("{} is not admitted on this cut", item.repo)))?;
        let repo = pinned
            .iter()
            .find(|repo| repo.name == member.name)
            .ok_or_else(|| refuse(format!("{} was not read on this cut", member.name)))?;
        let glob = is_glob(&item.path);
        if !glob && let Some(rule) = forbidden(repo, &item.path) {
            return Err(refuse(format!(
                "an item of {} is refused by {rule}",
                member.name
            )));
        }
        let matcher = glob.then(|| Glob::new(&item.path));
        let paths: Vec<&str> = match &matcher {
            Some(Ok(matcher)) => repo
                .files
                .iter()
                .map(|file| file.path.as_str())
                .filter(|path| matcher.is_match(path))
                .collect(),
            Some(Err(_)) => Vec::new(),
            None => repo
                .has(&item.path)
                .then_some(item.path.as_str())
                .into_iter()
                .collect(),
        };
        // Named no tracked file: a pattern the matcher cannot read, with a
        // brace left open or a class, rather than a path that is not there.
        let open = matches!(matcher, Some(Err(_)));
        if paths.is_empty() && (open || holds_a_class(&item.path)) {
            // The secret patterns and the never-read places hold for what
            // the pattern spells, as for a path.
            if let Some(rule) = forbidden(repo, &item.path) {
                return Err(refuse(format!(
                    "an item of {} is refused by {rule}",
                    member.name
                )));
            }
            unread.push(Unread {
                repo: member.name.clone(),
                pattern: item.path.clone(),
            });
            continue;
        }
        if paths.is_empty() {
            return Err(refuse(format!(
                "an item of {} names no tracked file at the commit read",
                member.name
            )));
        }
        for path in paths {
            if let Some(rule) = forbidden(repo, path) {
                return Err(refuse(format!(
                    "an item of {} is refused by {rule}",
                    member.name
                )));
            }
            if member.private
                && !config.app_reachable[&member.name]
                    .allow
                    .iter()
                    .any(|allow| allow.glob.is_match(path))
            {
                return Err(refuse(format!(
                    "an item of {} is outside its allow-list",
                    member.name
                )));
            }
            resolved.push(Resolved {
                repo: member.name.clone(),
                path: path.to_string(),
                slice: item.slice,
                rank: item.rank,
                reason: reason(config, &member.name, item.slice.name(), path, &item.reason),
            });
        }
    }
    Ok(Resolution {
        items: resolved,
        unread,
    })
}

/// The reason the packet gives for an item: the selector's, for a public
/// repository; `<slice>: <kind>` for an app-reachable one, where `<kind>` is
/// the first allow-list entry that matches the path. The template uses nothing
/// the selector or the program wrote about the file.
pub fn reason(
    config: &Config,
    repo: &str,
    slice: &str,
    path: &str,
    selector_reason: &str,
) -> String {
    match config.app_reachable.get(repo) {
        Some(entry) => {
            let kind = entry
                .allow
                .iter()
                .find(|allow| allow.glob.is_match(path))
                .map_or(ALLOW_LISTED_FILE, |allow| allow.kind.as_str());
            format!("{slice}: {kind}")
        }
        None => selector_reason.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_secret_patterns_refuse_what_they_name() {
        for path in [
            ".env",
            "a/.env",
            ".env.local",
            "config/.env.production",
            "keys/id.key",
            "x.pem",
            "deploy_rsa",
            "run/secrets/token",
            "etc/run/secrets",
            "antigravity-oauth-token",
            "a/antigravity-oauth-token.json",
        ] {
            assert!(unconditional(path), "{path} is refused");
        }
    }

    #[test]
    fn ordinary_paths_pass_the_secret_patterns() {
        for path in [
            "AGENTS.md",
            "docs/environment.md",
            "src/env.rs",
            "a.environment",
            "keyboard.md",
            "key/readme.md",
            "pem/readme.md",
            "rsa.md",
            "docs/running/secrets.md",
        ] {
            assert!(!unconditional(path), "{path} passes");
        }
    }
}
