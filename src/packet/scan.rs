//! `scan`: pin every repository a cut reads, inventory its tracked files, find
//! its rule documents, enforcers and decision records, attach the reading-list
//! entry points and the paths the question names, and write `scan.json`.
//!
//! Which repositories a cut may read is decided here by `admit`, a small gate
//! of the plan's rules: a public repository, or an app-reachable one named by
//! `--allow-private` on a private destination; anything else is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::{Value, json};

use super::adr::{self, Adr};
use super::beads;
use super::config::{ALLOW_LISTED_FILE, Config, Dest, city_commit};
use super::git::git;
use super::glob::Glob;
use super::inventory::{Pinned, Reach};
use super::matrix::{Kind, Matrix, ReadingLists, Rules as RulesStep};
use super::redact::{self, Redactor};
use super::rules::{self, RulePair};
use super::{Env, PacketError};
use crate::clock::Utc;

/// What a cut asks `scan` for.
pub struct Args {
    pub kind: Kind,
    pub dest: String,
    pub slug: Option<String>,
    pub repos: Vec<String>,
    pub allow_private: Vec<String>,
    pub active_working: Option<String>,
    /// The question brief's file, or `-` for standard input.
    pub question: PathBuf,
    pub out: Option<PathBuf>,
}

/// A repository the cut reads.
struct Member {
    name: String,
    path: PathBuf,
    private: bool,
    /// Named by `--repo` or `--allow-private`, not only carried by `always`.
    target: bool,
}

/// The repositories a cut may read, in name order.
fn admit(
    config: &Config,
    dest: &Dest,
    repos: &[String],
    allow_private: &[String],
) -> Result<Vec<Member>, PacketError> {
    use super::config::Classified;

    if !allow_private.is_empty() && dest.public {
        return Err(PacketError::Refused(
            "--allow-private is refused when --dest is public: the output lands in public text"
                .into(),
        ));
    }
    let mut members: BTreeMap<String, Member> = BTreeMap::new();
    for arg in repos {
        let repo = config.target(arg)?;
        let private = match repo.classified {
            Classified::Public => false,
            Classified::AppReachable if allow_private.contains(&repo.name) => true,
            Classified::AppReachable => {
                return Err(PacketError::Refused(format!(
                    "{} is app-reachable: name it with --allow-private on a private --dest",
                    repo.name
                )));
            }
            Classified::Private | Classified::Unknown => {
                return Err(PacketError::Refused(format!(
                    "{} is not a public repository",
                    repo.name
                )));
            }
        };
        members.insert(
            repo.name.clone(),
            Member {
                name: repo.name,
                path: repo.path,
                private,
                target: true,
            },
        );
    }
    for name in allow_private {
        match config.app_reachable.get(name) {
            Some(entry) => {
                members.insert(
                    name.clone(),
                    Member {
                        name: name.clone(),
                        path: entry.path.clone(),
                        private: true,
                        target: true,
                    },
                );
            }
            None => {
                return Err(PacketError::Refused(format!(
                    "{name} is not an app-reachable repository in packets.toml"
                )));
            }
        }
    }
    for (name, entry) in &config.repos {
        if entry.always && entry.public && !members.contains_key(name) {
            members.insert(
                name.clone(),
                Member {
                    name: name.clone(),
                    path: entry.path.clone(),
                    private: false,
                    target: false,
                },
            );
        }
    }
    Ok(members.into_values().collect())
}

fn pack_dir(env: &Env) -> Result<PathBuf, PacketError> {
    env.get(OsStr::new("WEFORGE_PACK_DIR"))
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| {
            PacketError::Usage("the pack's directory is not known: set WEFORGE_PACK_DIR".into())
        })
}

fn read_question(question: &Path) -> Result<String, PacketError> {
    let cannot = |error: std::io::Error| {
        PacketError::Usage(format!(
            "the question brief cannot be read ({})",
            error.kind().to_string().to_lowercase()
        ))
    };
    if question == Path::new("-") {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).map_err(cannot)?;
        Ok(text)
    } else {
        fs::read(question)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .map_err(cannot)
    }
}

/// The repository-relative paths and globs a question brief names: every
/// backticked token, and every bare token holding a `/`.
fn question_tokens(question: &str) -> BTreeSet<String> {
    let bare = Regex::new(r"[A-Za-z0-9_.*{}-]+(?:/[A-Za-z0-9_.*{}-]+)+").expect("a valid pattern");
    let backticked = question.split('`').skip(1).step_by(2).map(str::to_string);
    let bare = bare
        .find_iter(question)
        .map(|found| found.as_str().to_string());
    backticked
        .chain(bare)
        .map(|token| {
            let token = token.trim();
            let token = token.strip_prefix("./").unwrap_or(token);
            token.trim_end_matches('.').to_string()
        })
        .filter(|token| !token.is_empty())
        .collect()
}

/// The inventory paths of `pinned` that `tokens` name, literally or as globs.
fn named_paths(pinned: &Pinned, tokens: &BTreeSet<String>) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for token in tokens {
        if token.contains(['*', '?', '{']) {
            if let Ok(glob) = Glob::new(token) {
                found.extend(
                    pinned
                        .files
                        .iter()
                        .filter(|file| glob.is_match(&file.path))
                        .map(|file| file.path.clone()),
                );
            }
        } else if pinned.has(token) {
            found.insert(token.clone());
        }
    }
    found
}

/// The direct hits of a cut, once each: the first and smallest reason stays.
#[derive(Default)]
struct Direct(BTreeMap<(String, String, &'static str), String>);

impl Direct {
    fn add(&mut self, repo: &str, path: &str, slice: &'static str, why: &str) {
        self.0
            .entry((repo.to_string(), path.to_string(), slice))
            .and_modify(|old| {
                if why < old.as_str() {
                    *old = why.to_string();
                }
            })
            .or_insert_with(|| why.to_string());
    }

    /// Record a hit of the cut. A hit in an app-reachable repository carries
    /// the templated reason, `<slice>: <kind>`, never the program's own text.
    fn hit(&mut self, config: &Config, repo: &str, path: &str, slice: &'static str, why: &str) {
        match config.app_reachable.get(repo) {
            Some(entry) => {
                let kind = entry
                    .allow
                    .iter()
                    .find(|allow| allow.glob.is_match(path))
                    .map_or(ALLOW_LISTED_FILE, |allow| allow.kind.as_str());
                self.add(repo, path, slice, &format!("{slice}: {kind}"));
            }
            None => self.add(repo, path, slice, why),
        }
    }

    fn to_json(&self) -> Vec<Value> {
        self.0
            .iter()
            .map(|((repo, path, slice), why)| {
                json!({"repo": repo, "path": path, "slice": slice, "why": why})
            })
            .collect()
    }
}

/// Run `scan` and give the path of the `scan.json` it wrote.
pub fn run(env: &Env, city: &Path, config: &Config, args: &Args) -> Result<PathBuf, PacketError> {
    let matrix = Matrix::load(&pack_dir(env)?)?;
    let row = *matrix.row(args.kind);
    let question = read_question(&args.question)?;
    let dest = config.dest(&args.dest);
    let members = admit(config, &dest, &args.repos, &args.allow_private)?;

    let mut pinned = Vec::new();
    for member in &members {
        let reach = if member.private {
            Reach::AppReachable {
                entry: &config.app_reachable[&member.name],
                active_working: args.active_working.as_deref(),
            }
        } else {
            Reach::Public
        };
        pinned.push(Pinned::read(env, &member.name, &member.path, &reach)?);
    }

    let mut direct = Direct::default();
    let mut rule_pairs: Vec<(String, RulePair)> = Vec::new();
    let mut adrs: Vec<(String, Adr)> = Vec::new();
    for repo in &pinned {
        if row.rules == RulesStep::Required {
            let found = rules::find(env, repo)?;
            for document in &found.documents {
                direct.hit(config, &repo.name, document, "rules", "rule document");
            }
            for pair in found.pairs {
                for (path, hop) in &pair.enforcers {
                    direct.hit(config, &repo.name, path, "enforcing-code", hop.why());
                }
                rule_pairs.push((repo.name.clone(), pair));
            }
        }
        for adr in adr::index(env, repo)? {
            adrs.push((repo.name.clone(), adr));
        }
    }

    let mut reading_lists = Vec::new();
    if row.reading_lists != ReadingLists::Off {
        for repo in &pinned {
            let Some(paths) = config
                .repos
                .get(&repo.name)
                .and_then(|entry| entry.reading_lists.get(args.kind.name()))
            else {
                continue;
            };
            for path in paths {
                if !repo.has(path) {
                    return Err(PacketError::Refused(format!(
                        "reading-list entry point not tracked in {}: {path}",
                        repo.name
                    )));
                }
                direct.hit(
                    config,
                    &repo.name,
                    path,
                    "reading-list",
                    "reading-list entry point",
                );
                reading_lists.push(json!({"repo": repo.name, "path": path}));
            }
        }
        if row.reading_lists == ReadingLists::Required && reading_lists.is_empty() {
            return Err(PacketError::Refused(format!(
                "no reading list is configured for {} in the repositories of this cut",
                args.kind.name()
            )));
        }
    }

    let tokens = question_tokens(&question);
    let mut history = Vec::new();
    for repo in &pinned {
        let named = named_paths(repo, &tokens);
        for path in &named {
            direct.hit(
                config,
                &repo.name,
                path,
                "changed-target",
                "named by the question",
            );
        }
        if row.git_log && !named.is_empty() {
            let specs: Vec<String> = named
                .iter()
                .map(|path| format!(":(literal){path}"))
                .collect();
            let mut log = vec!["log", "--format=%h %aI %s", "-n", "200", "HEAD", "--"];
            log.extend(specs.iter().map(String::as_str));
            let output = git(env, &repo.path, &log, None, &[])?;
            let lines: Vec<String> = String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(str::to_string)
                .collect();
            history.push(json!({"repo": repo.name, "lines": lines}));
        }
    }

    // The standing decisions and the beads context, redacted, and checked.
    // Every read is done before anything is written.
    let listing = redact::listing(env, city)?;
    let redactor = Redactor::from_listing(&listing)?;
    let targets: Vec<&Path> = members
        .iter()
        .filter(|member| member.target && !member.private)
        .map(|member| member.path.as_path())
        .collect();
    let context = beads::render(env, city, &listing, args.slug.as_deref(), &targets)?;
    let context = redactor.redact(&context);
    redactor.check(&context)?;

    let out = match &args.out {
        Some(out) => out.clone(),
        None => {
            let now = Utc::now(env)
                .map_err(|error| PacketError::Failed(format!("the clock: {error}")))?
                .to_string()
                .replace(['-', ':'], "");
            city.join(".gc/tmp/weforge-packet")
                .join(format!("scan-{now}.json"))
        }
    };
    let stem = out
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or("scan")
        .to_string();
    let decisions_name = format!("{stem}.standing-decisions.md");

    let clean = config.source == city.join("packets.toml")
        && git(
            env,
            city,
            &["status", "--porcelain", "--", "packets.toml"],
            None,
            &[128],
        )
        .is_ok_and(|status| status.code == 0 && status.stdout.is_empty());
    let scan = json!({
        "schema": 1,
        "kind": args.kind.name(),
        "slug": args.slug,
        "dest": dest.name,
        "dest_public": dest.public,
        "city_commit": city_commit(city, env),
        "packets_toml_sha256": config.sha256,
        "packets_toml_clean": clean,
        "repos": pinned
            .iter()
            .zip(&members)
            .map(|(repo, member)| json!({
                "name": repo.name,
                "commit": repo.commit,
                "branch": repo.branch,
                "public": !member.private,
                "target": member.target,
                "dirty": repo.dirty,
                "files": repo.files.len(),
            }))
            .collect::<Vec<_>>(),
        "direct": direct.to_json(),
        "rule_pairs": rule_pairs
            .iter()
            .map(|(repo, pair)| json!({
                "repo": repo,
                "rule": pair.rule,
                "enforcers": pair.enforcers.iter().map(|(path, _)| path).collect::<Vec<_>>(),
            }))
            .collect::<Vec<_>>(),
        "reading_lists": reading_lists,
        "adrs": adrs
            .iter()
            .map(|(repo, adr)| json!({
                "repo": repo,
                "number": adr.number,
                "path": adr.path,
                "title": adr.title,
                "status": adr.status,
                "links": adr.links,
            }))
            .collect::<Vec<_>>(),
        "history": history,
        "decisions": decisions_name,
        "out_of_reach_readers_detected": false,
    });

    let cannot = |error: std::io::Error| {
        PacketError::Failed(format!(
            "scan.json cannot be written ({})",
            error.kind().to_string().to_lowercase()
        ))
    };
    if let Some(parent) = out.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(cannot)?;
    }
    fs::write(out.with_file_name(&decisions_name), context).map_err(cannot)?;
    let mut text = serde_json::to_string_pretty(&scan).expect("scan.json is serializable");
    text.push('\n');
    fs::write(&out, text).map_err(cannot)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_names_backticked_tokens_and_bare_paths() {
        let tokens = question_tokens(
            "Change `a/b.rs` and `Cargo.toml`, see docs/x.md. Also site/*.toml, and/or `./c/d`.",
        );
        for expected in [
            "a/b.rs",
            "Cargo.toml",
            "docs/x.md",
            "site/*.toml",
            "and/or",
            "c/d",
        ] {
            assert!(tokens.contains(expected), "{expected}: {tokens:?}");
        }
    }

    #[test]
    fn a_direct_hit_is_kept_once_with_its_smallest_reason() {
        let mut direct = Direct::default();
        direct.add("r", "a.rs", "enforcing-code", "enforcer (hop 2)");
        direct.add("r", "a.rs", "enforcing-code", "enforcer (hop 1)");
        direct.add("r", "a.rs", "enforcing-code", "enforcer (hop 2)");
        direct.add("r", "a.rs", "changed-target", "named by the question");
        let hits = direct.to_json();
        assert_eq!(hits.len(), 2);
        let why: Vec<&str> = hits
            .iter()
            .map(|hit| hit["why"].as_str().unwrap())
            .collect();
        assert!(why.contains(&"enforcer (hop 1)"));
        assert!(!why.contains(&"enforcer (hop 2)"));
    }
}
