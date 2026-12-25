//! `assemble`: the third stage. It reads `scan.json` and a plan (`selection.json`,
//! or the scan's direct hits alone), admits and pins the cut again, checks every
//! item before reading its bytes from the pinned commit, renders the packet in
//! memory and then, in the ledger's one locked section, writes the packet, its
//! manifest and its ledger line.
//!
//! Every refusal happens before anything is written.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Value, json};

use super::config::{Config, sha256_hex};
use super::inventory::{Entry, Pinned};
use super::ledger;
use super::privacy::{self, Admitted, Resolution, Resolved, Unread};
use super::redact::{self, Redactor};
use super::scan::read_question;
use super::selection::{Item, SCHEMA, Selection, Slice};
use super::selector::Readback;
use super::{Env, Kind, PacketError};

/// The derivation method a design's packet carries whole.
const METHOD: &str = include_str!("../../skills/derivation/SKILL.md");
const METHOD_NAME: &str = "weforge-method.derivation";

/// What the app that reads a packet takes: an estimated number of tokens for
/// the whole of it, well inside the reader's window.
const PACKET_TOKENS: u64 = 200_000;

/// Reserved in the size for what the estimate is made without: the digits of
/// the id and of the header's totals.
const TOKEN_RESERVE: u64 = 200;

/// An estimate of `text`'s tokens, with no tokenizer at hand: four bytes of
/// ASCII to a token, and every other character one of its own, since a script
/// such as Devanagari, or a letter with a diacritic, takes far more tokens for
/// its bytes than plain text does.
fn est_tokens(text: &str) -> u64 {
    let ascii = text.bytes().filter(u8::is_ascii).count() as u64;
    let other = text.chars().filter(|c| !c.is_ascii()).count() as u64;
    ascii.div_ceil(4) + other
}

/// What a cut asks `assemble` for.
pub struct Args {
    pub scan: PathBuf,
    /// The selection plan, or `None` for the scan's direct hits alone.
    pub plan: Option<PathBuf>,
    /// The selector's model and what ran, when the plan is its selection.
    pub readback: Option<Readback>,
    pub question: PathBuf,
    pub dest: String,
    pub decisions: Option<PathBuf>,
    pub allow_private: Vec<String>,
    pub active_working: Option<String>,
    pub out: Option<PathBuf>,
}

/// A directory of the cut's own under `<city>/.gc/tmp/weforge-packet/`, removed
/// when it is dropped, whether the cut ended or failed.
pub struct Workdir(PathBuf);

impl Workdir {
    pub fn new(city: &Path, prefix: &str) -> Result<Workdir, PacketError> {
        use std::os::unix::fs::DirBuilderExt;
        let cannot = |error: std::io::Error| {
            PacketError::Failed(format!(
                "the cut's directory cannot be made ({})",
                error.kind().to_string().to_lowercase()
            ))
        };
        let parent = city.join(".gc/tmp/weforge-packet");
        fs::create_dir_all(&parent).map_err(cannot)?;
        loop {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_nanos());
            let path = parent.join(format!("{prefix}-{}-{nanos}", std::process::id()));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Workdir(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(cannot(error)),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The file the cut's later stages read the question brief from. A brief
    /// given as `-` is standard input, which can be read once: it is read here
    /// into the directory and the file's path is given in its place.
    pub fn question(&self, question: &Path) -> Result<PathBuf, PacketError> {
        if question != Path::new("-") {
            return Ok(question.to_path_buf());
        }
        let text = read_question(question)?;
        let staged = self.0.join("question.md");
        fs::write(&staged, text).map_err(|error| {
            PacketError::Failed(format!(
                "the question brief cannot be staged ({})",
                error.kind().to_string().to_lowercase()
            ))
        })?;
        Ok(staged)
    }
}

impl Drop for Workdir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Deserialize)]
struct ScanRepo {
    name: String,
    commit: String,
    public: bool,
    #[serde(default)]
    target: bool,
}

#[derive(Deserialize)]
struct Hit {
    repo: String,
    path: String,
    slice: Slice,
    #[serde(default)]
    why: String,
}

/// The commits `scan` recorded of one repository's paths, when the kind
/// reads history.
#[derive(Deserialize)]
struct ScanHistory {
    repo: String,
    #[serde(default)]
    lines: Vec<String>,
}

/// The parts of `scan.json` that `assemble` reads.
#[derive(Deserialize)]
struct ScanFile {
    schema: u32,
    kind: Kind,
    #[serde(default)]
    slug: Option<String>,
    dest: String,
    city_commit: String,
    packets_toml_sha256: String,
    repos: Vec<ScanRepo>,
    direct: Vec<Hit>,
    decisions: String,
    #[serde(default)]
    history: Vec<ScanHistory>,
}

fn read_scan(path: &Path) -> Result<ScanFile, PacketError> {
    let bad = |why: String| PacketError::Failed(format!("scan.json is not valid: {why}"));
    let bytes = fs::read(path).map_err(|error| {
        PacketError::Failed(format!(
            "scan.json cannot be read ({})",
            error.kind().to_string().to_lowercase()
        ))
    })?;
    let scan: ScanFile = serde_json::from_slice(&bytes).map_err(|error| bad(error.to_string()))?;
    if scan.schema != 1 {
        return Err(bad(format!("schema {} is not the schema 1", scan.schema)));
    }
    Ok(scan)
}

/// The plan of a cut without a model: the scan's direct hits, each at rank `1`.
fn direct_plan(scan: &ScanFile, dest: &str) -> Selection {
    Selection {
        schema: SCHEMA,
        dest: dest.to_string(),
        items: scan.direct.iter().map(hit_item).collect(),
        extra_dep_patterns: Vec::new(),
        notes: None,
    }
}

fn hit_item(hit: &Hit) -> Item {
    Item {
        repo: hit.repo.clone(),
        path: hit.path.clone(),
        slice: hit.slice,
        rank: 1,
        reason: hit.why.clone(),
    }
}

/// A file of the packet.
struct Taken {
    repo: String,
    path: String,
    slice: Slice,
    rank: u8,
    reason: String,
    restored: bool,
    commit: String,
    /// What the packet embeds.
    text: String,
    bytes: u64,
    sha256: String,
}

impl Taken {
    fn est_tokens(&self) -> u64 {
        est_tokens(&self.text)
    }

    /// The file between its delimiters.
    fn block(&self) -> String {
        format!(
            "=== FILE: {repo}:{path} @ {sha} [{slice}] ===\n{text}=== END FILE: {repo}:{path} ===\n\n",
            repo = self.repo,
            path = self.path,
            sha = short(&self.commit),
            slice = self.slice.name(),
            text = with_newline(&self.text),
        )
    }

    /// The file's row of the manifest table.
    fn row(&self, number: usize) -> String {
        format!(
            "| {number} | {} | {} | {} | {} | {} | {} |\n",
            self.repo,
            one_line(&self.path),
            short(&self.commit),
            self.slice.name(),
            self.est_tokens(),
            one_line(&self.reason)
        )
    }

    /// The file's line in the packet's list of what it leaves out.
    fn left_line(&self) -> String {
        format!(
            "- {}:{} [{}] (est. {} tokens)\n",
            self.repo,
            one_line(&self.path),
            self.slice.name(),
            self.est_tokens()
        )
    }
}

fn refuse(message: impl Into<String>) -> PacketError {
    PacketError::Refused(message.into())
}

/// The resolved items as the packet carries them, in their order, each file's
/// bytes read from the commit pinned, never from the working tree. Each item
/// says whether it was restored.
fn take(
    env: &Env,
    items: Vec<(Resolved, bool)>,
    pinned: &[Pinned],
) -> Result<Vec<Taken>, PacketError> {
    let mut read = BTreeMap::new();
    for repo in pinned {
        let wanted: BTreeSet<&str> = items
            .iter()
            .filter(|(item, _)| item.repo == repo.name)
            .map(|(item, _)| item.path.as_str())
            .collect();
        let entries: Vec<&Entry> = repo
            .files
            .iter()
            .filter(|file| wanted.contains(file.path.as_str()))
            .collect();
        for (entry, bytes) in entries.iter().zip(repo.read_blobs(env, &entries)?) {
            read.insert(
                (repo.name.clone(), entry.path.clone()),
                (&repo.commit, bytes),
            );
        }
    }
    items
        .into_iter()
        .map(|(item, restored)| {
            let (commit, bytes) = read
                .get(&(item.repo.clone(), item.path.clone()))
                .ok_or_else(|| refuse(format!("{} was not read on this cut", item.repo)))?;
            Ok(Taken {
                repo: item.repo,
                path: item.path,
                slice: item.slice,
                rank: item.rank,
                reason: item.reason,
                restored,
                commit: (*commit).clone(),
                text: String::from_utf8_lossy(bytes).into_owned(),
                bytes: bytes.len() as u64,
                sha256: sha256_hex(bytes),
            })
        })
        .collect()
}

fn short(commit: &str) -> &str {
    &commit[..commit.len().min(7)]
}

fn one_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ").replace('|', "\\|")
}

fn with_newline(text: &str) -> String {
    if text.ends_with('\n') || text.is_empty() {
        text.to_string()
    } else {
        format!("{text}\n")
    }
}

/// What the render needs to give the packet its text once the id is known.
struct Packet<'a> {
    cut_at: &'a str,
    kind: Kind,
    dest: &'a str,
    dest_public: bool,
    binary_commit: &'a str,
    scan: &'a ScanFile,
    question: &'a str,
    decisions_given: Option<&'a str>,
    standing: &'a str,
    selector: Option<&'a Readback>,
    files: &'a [Taken],
    /// What the size left out, in the packet's order.
    left_out: &'a [Taken],
}

impl Packet<'_> {
    fn bytes(&self) -> u64 {
        self.files.iter().map(|file| file.bytes).sum()
    }

    fn est_tokens(&self) -> u64 {
        self.files.iter().map(Taken::est_tokens).sum()
    }

    fn header(&self, id: &str) -> String {
        let mut text = String::from("## 1. Packet Header\n\n");
        text += &format!("- Packet: {id}\n");
        text += &format!("- Cut at: {}\n", self.cut_at);
        text += &format!("- Kind: {}\n", self.kind.name());
        text += &format!(
            "- Destination: {} ({})\n",
            self.dest,
            if self.dest_public {
                "public"
            } else {
                "private"
            }
        );
        text += &format!("- Binary commit: {}\n", self.binary_commit);
        text += &format!("- City commit: {}\n", self.scan.city_commit);
        text += &format!(
            "- packets.toml SHA-256: {}\n",
            self.scan.packets_toml_sha256
        );
        text += "- Repositories:\n";
        for repo in &self.scan.repos {
            text += &format!("  - {} @ {}\n", repo.name, repo.commit);
        }
        text += &format!(
            "- Files: {} ({} bytes, est. {} tokens)\n",
            self.files.len(),
            self.bytes(),
            self.est_tokens()
        );
        text += &format!(
            "- Selector: {}\n\n",
            self.selector
                .map_or_else(|| "none".to_string(), Readback::line)
        );
        text
    }

    fn question_section(&self) -> String {
        let mut text = String::from("## 2. Question and Operator Decisions\n\n");
        text += "=== QUESTION ===\n";
        text += &with_newline(self.question);
        text += "=== END QUESTION ===\n\n";
        if let Some(decisions) = self.decisions_given {
            text += "=== OPERATOR DECISIONS ===\n";
            text += &with_newline(decisions);
            text += "=== END OPERATOR DECISIONS ===\n\n";
        }
        text
    }

    fn method_section(&self) -> String {
        if !self.kind.carries_method() {
            return String::new();
        }
        format!(
            "## 3. Method\n\n=== METHOD: {METHOD_NAME} ===\n{}=== END METHOD: {METHOD_NAME} ===\n\n",
            with_newline(METHOD)
        )
    }

    fn manifest_section(&self) -> String {
        let mut text = String::from("## 4. Manifest\n\n");
        text += "| # | Repo | Path | Commit | Slice | Est. tokens | Why it is here |\n";
        text += "|---|------|------|--------|-------|-------------|----------------|\n";
        for (number, file) in self.files.iter().enumerate() {
            text += &file.row(number + 1);
        }
        text.push('\n');
        if !self.left_out.is_empty() {
            text += &self.left_out_heading();
            for file in self.left_out {
                text += &file.left_line();
            }
            text.push('\n');
        }
        text
    }

    fn left_out_heading(&self) -> String {
        format!(
            "### Left out\n\nThe packet is held to an estimated {PACKET_TOKENS} tokens. These files did not fit and you have not seen them; ask for any the question needs.\n\n"
        )
    }

    fn standing_section(&self) -> String {
        let mut text = String::from("## 5. Standing Decisions and Beads Context\n\n");
        text += &with_newline(self.standing);
        text.push('\n');
        if self
            .scan
            .history
            .iter()
            .any(|entry| !entry.lines.is_empty())
        {
            text += "### Commit chronology\n\n";
            for entry in self.scan.history.iter().filter(|e| !e.lines.is_empty()) {
                text += &format!("#### {}\n\n", entry.repo);
                for line in &entry.lines {
                    text += &format!("- {}\n", one_line(line));
                }
                text.push('\n');
            }
        }
        text
    }

    fn boundary_note(&self) -> String {
        let public: Vec<&str> = self
            .scan
            .repos
            .iter()
            .filter(|repo| repo.public)
            .map(|repo| repo.name.as_str())
            .collect();
        let private = self.scan.repos.iter().filter(|repo| !repo.public).count();
        let mut text = String::from("## 7. Scope Boundary Note\n\n");
        text += &format!("Public repositories included: {}.\n", public.join(", "));
        if private > 0 {
            text += &format!(
                "Allow-listed files of {private} authorized private repositories are included; the manifest lists them.\n"
            );
        }
        text +=
            "Private repositories not authorized for this cut were excluded and are not named.\n";
        text += "Mark any claim the files of the manifest do not support `[unverified]`.\n";
        text += "List any material you ask for during the session, in the spec, under a heading \"Mid-session asks\".\n";
        text
    }

    /// The packet's text.
    fn text(&self, id: &str) -> String {
        let mut text = [
            self.header(id),
            self.question_section(),
            self.method_section(),
            self.manifest_section(),
            self.standing_section(),
        ]
        .concat();
        text += "## 6. Repository Files\n\n";
        if self.files.is_empty() {
            text += "(no files)\n\n";
        }
        for file in self.files {
            text += &file.block();
        }
        text + &self.boundary_note()
    }
}

/// Where a file stands in the taking: the rules, the enforcing code and the
/// direct hits first; in each group by the plan's rank, and what the plan chose
/// before what was restored. A cut without a model has no order of its own, so
/// the rules, what the question names, the enforcing code, the reading lists and
/// the readers follow one another.
fn priority(
    file: &Taken,
    direct: &BTreeSet<(&str, &str)>,
    plan_given: bool,
) -> (bool, u8, bool, u8) {
    let later = !(matches!(file.slice, Slice::Rules | Slice::EnforcingCode)
        || direct.contains(&(file.repo.as_str(), file.path.as_str())));
    let class = match file.slice {
        _ if plan_given => 0,
        Slice::Rules => 0,
        Slice::ChangedTarget => 1,
        Slice::EnforcingCode => 2,
        Slice::ReadingList => 3,
        Slice::OutsideReaders => 4,
        Slice::DecisionHistory => 5,
        Slice::DomainConcept => 6,
        Slice::LiveState => 7,
    };
    (later, file.rank, file.restored, class)
}

/// Put `files` in the order they are taken, one entry to a file: the one the
/// order reaches first.
fn take_once(files: &mut Vec<Taken>, direct: &BTreeSet<(&str, &str)>, plan_given: bool) {
    // The sort is stable, so the plan's order breaks a tie.
    files.sort_by_key(|file| priority(file, direct, plan_given));
    let mut held = BTreeSet::new();
    files.retain(|file| held.insert((file.repo.clone(), file.path.clone())));
}

/// The packet's order: by slice, then rank, then path.
fn in_packet_order(files: &mut [Taken]) {
    files.sort_by(|a, b| {
        (a.slice, a.rank, &a.repo, &a.path).cmp(&(b.slice, b.rank, &b.repo, &b.path))
    });
}

/// The files that fit the size, and those left out of it, each in the packet's
/// order. A file is taken when the packet still holds it, in the order
/// `priority` gives; one that does not fit is named as left out, and the next
/// is tried. A packet that is over its size with no file at all is refused.
fn fit(
    packet: &Packet,
    mut files: Vec<Taken>,
    plan_given: bool,
) -> Result<(Vec<Taken>, Vec<Taken>), PacketError> {
    let direct: BTreeSet<(&str, &str)> = packet
        .scan
        .direct
        .iter()
        .map(|hit| (hit.repo.as_str(), hit.path.as_str()))
        .collect();
    take_once(&mut files, &direct, plan_given);
    // The packet rendered with no file, under a stand-in id.
    let front = est_tokens(&packet.text("pkt-00000000")) + TOKEN_RESERVE;
    // What each file costs carried.
    let costs: Vec<u64> = files
        .iter()
        .map(|file| est_tokens(&file.block()) + est_tokens(&file.row(files.len())))
        .collect();
    let mut left_out = Vec::new();
    if front + costs.iter().sum::<u64>() > PACKET_TOKENS {
        // And what it costs named as left out.
        let lines: Vec<u64> = files
            .iter()
            .map(|file| est_tokens(&file.left_line()))
            .collect();
        let mut total = front + est_tokens(&packet.left_out_heading()) + lines.iter().sum::<u64>();
        if total > PACKET_TOKENS {
            return Err(refuse(format!(
                "the packet is est. {total} tokens before any file, over the {PACKET_TOKENS} it is held to"
            )));
        }
        let mut taken = Vec::new();
        for ((file, cost), line) in files.into_iter().zip(costs).zip(lines) {
            if total - line + cost <= PACKET_TOKENS {
                total = total - line + cost;
                taken.push(file);
            } else {
                left_out.push(file);
            }
        }
        files = taken;
    }
    in_packet_order(&mut files);
    in_packet_order(&mut left_out);
    Ok((files, left_out))
}

/// What the summary says of a cut held to its size.
fn size_warning(left_out: &[Taken]) -> Option<String> {
    (!left_out.is_empty()).then(|| {
        format!(
            "held to {PACKET_TOKENS} tokens: {} file(s) of est. {} tokens are left out and listed in the packet and its manifest",
            left_out.len(),
            left_out.iter().map(Taken::est_tokens).sum::<u64>()
        )
    })
}

/// What the summary says of the patterns the matcher could not read: each by
/// name, one of a private repository by its repository alone.
fn unread_warning(unread: &[Unread], repos: &[ScanRepo]) -> Option<String> {
    if unread.is_empty() {
        return None;
    }
    let named: Vec<String> = unread
        .iter()
        .map(|item| {
            if repos
                .iter()
                .any(|repo| repo.name == item.repo && repo.public)
            {
                format!("{}:{}", item.repo, one_line(&item.pattern))
            } else {
                format!("a pattern of {}", item.repo)
            }
        })
        .collect();
    Some(format!(
        "left aside, as patterns the matcher cannot read: {}",
        named.join(", ")
    ))
}

/// The `scan`'s decisions file, beside `scan.json`, by its name alone.
fn read_standing(scan_path: &Path, name: &str) -> Result<String, PacketError> {
    if name.is_empty() || name.contains(['/', '\\']) || name == ".." || name == "." {
        return Err(PacketError::Failed(
            "scan.json is not valid: its decisions field is not a file name".into(),
        ));
    }
    fs::read(scan_path.with_file_name(name))
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|error| {
            PacketError::Failed(format!(
                "the standing decisions beside scan.json cannot be read ({})",
                error.kind().to_string().to_lowercase()
            ))
        })
}

fn read_text(path: &Path, what: &str) -> Result<String, PacketError> {
    fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|error| {
            PacketError::Usage(format!(
                "{what} cannot be read ({})",
                error.kind().to_string().to_lowercase()
            ))
        })
}

/// Each repository of the scan, admitted again and pinned at the commit the
/// scan pinned.
fn repin(
    env: &Env,
    config: &Config,
    admitted: &Admitted,
    scan: &ScanFile,
    active_working: Option<&str>,
) -> Result<Vec<Pinned>, PacketError> {
    let mut pinned = Vec::new();
    for repo in &scan.repos {
        let member = admitted
            .member(&repo.name)
            .ok_or_else(|| refuse(format!("{} is not admitted on this cut", repo.name)))?;
        // The gate's classification decides what the packet says of a
        // repository, so a scan that differs from it is stale.
        if repo.public == member.private {
            return Err(refuse(format!(
                "the scan's classification of {} no longer holds",
                repo.name
            )));
        }
        let read = admitted.pin_member(env, config, member, active_working)?;
        if read.commit != repo.commit {
            return Err(refuse(format!("{} moved since the scan", repo.name)));
        }
        pinned.push(read);
    }
    Ok(pinned)
}

/// The plan, through the gate, and every direct hit it lacks, restored.
fn resolve_items(
    config: &Config,
    admitted: &Admitted,
    pinned: &[Pinned],
    scan: &ScanFile,
    plan: &Selection,
) -> Result<(Resolution, Resolution), PacketError> {
    let resolved = privacy::resolve(config, admitted, pinned, plan)?;
    let have: BTreeSet<(&str, &str, Slice)> = resolved
        .items
        .iter()
        .map(|item| (item.repo.as_str(), item.path.as_str(), item.slice))
        .collect();
    let lacking: Vec<Item> = scan
        .direct
        .iter()
        .filter(|hit| !have.contains(&(hit.repo.as_str(), hit.path.as_str(), hit.slice)))
        .map(hit_item)
        .collect();
    let restored = privacy::resolve(
        config,
        admitted,
        pinned,
        &Selection {
            items: lacking,
            ..plan.clone()
        },
    )?;
    Ok((resolved, restored))
}

impl Packet<'_> {
    /// The cut's manifest, once its id is known.
    fn manifest(&self, id: &str, notes: Option<&str>) -> Value {
        let files: Vec<Value> = self
            .files
            .iter()
            .map(|file| {
                json!({
                    "repo": file.repo, "path": file.path, "commit": file.commit,
                    "sha256": file.sha256, "bytes": file.bytes,
                    "est_tokens": file.est_tokens(), "slice": file.slice.name(),
                    "rank": file.rank, "reason": file.reason, "restored": file.restored,
                })
            })
            .collect();
        let repos: serde_json::Map<String, Value> = self
            .scan
            .repos
            .iter()
            .map(|repo| {
                (
                    repo.name.clone(),
                    json!({"commit": repo.commit, "public": repo.public}),
                )
            })
            .collect();
        let left_out: Vec<Value> = self
            .left_out
            .iter()
            .map(|file| {
                json!({
                    "repo": file.repo, "path": file.path, "slice": file.slice.name(),
                    "rank": file.rank, "est_tokens": file.est_tokens(),
                })
            })
            .collect();
        json!({
            "schema": 1, "packet": id, "cut_at": self.cut_at, "kind": self.kind.name(),
            "slug": self.scan.slug, "dest": self.dest, "dest_public": self.dest_public,
            "binary_commit": self.binary_commit, "city_commit": self.scan.city_commit,
            "packets_toml_sha256": self.scan.packets_toml_sha256, "repos": repos,
            "selector": self.selector.map_or(Value::Null, Readback::to_json),
            "files": files, "notes": notes, "left_out": left_out,
        })
    }
}

/// Run `assemble` and give the lines of the cut's summary.
pub fn run(
    env: &Env,
    city: &Path,
    config: &Config,
    args: &Args,
) -> Result<Vec<String>, PacketError> {
    let mut scan = read_scan(&args.scan)?;
    let kind = scan.kind;
    if scan.dest != args.dest {
        return Err(refuse("the scan's dest is not this cut's --dest"));
    }
    let plan_given = args.plan.is_some();
    let plan = match &args.plan {
        Some(path) => Selection::read(path)?,
        None => direct_plan(&scan, &args.dest),
    };
    let question = read_question(&args.question)?;
    let decisions_given = args
        .decisions
        .as_deref()
        .map(|path| read_text(path, "the operator's decisions"))
        .transpose()?;
    let standing = read_standing(&args.scan, &scan.decisions)?;
    // The standing decisions are read from a file, which may not be the one
    // `scan` wrote: no store ID may reach the packet through it.
    let listing = redact::listing(env, city)?;
    let redactor = Redactor::from_listing(&listing)?;
    redactor.check(&standing)?;
    // The commit chronology is read from `scan.json`, which no more has to be
    // the one `scan` wrote.
    for entry in &scan.history {
        for line in &entry.lines {
            redactor.check(line)?;
        }
    }

    // What the cut may read, admitted again.
    let dest = config.dest(&args.dest);
    // What the program writes of a public cut names no private repository,
    // whoever brought the name in: the caller, a store or the selector. The
    // scan and the plan may be made by hand, so every text is templated here.
    let veil = privacy::Veil::new(config, &dest);
    scan.slug
        .iter()
        .try_for_each(|slug| veil.check_slug(slug))?;
    let question = veil.template(&question);
    let decisions_given = decisions_given.map(|text| veil.template(&text));
    let standing = veil.template(&standing);
    for entry in &mut scan.history {
        for line in &mut entry.lines {
            *line = veil.template(line);
        }
    }
    // A history's heading is written into the packet: it names a repository
    // of the cut or nothing.
    if scan
        .history
        .iter()
        .any(|entry| !scan.repos.iter().any(|repo| repo.name == entry.repo))
    {
        return Err(PacketError::Failed(
            "scan.json is not valid: a history is of a repository that is not of the cut".into(),
        ));
    }
    let named = scan
        .repos
        .iter()
        .filter(|repo| repo.target)
        .map(|repo| config.target(&repo.name))
        .collect::<Result<Vec<_>, _>>()?;
    let admitted = privacy::admit(env, city, config, Some(&dest), &named, &args.allow_private)?;
    let pinned = repin(
        env,
        config,
        &admitted,
        &scan,
        args.active_working.as_deref(),
    )?;
    let (resolved, restored) = resolve_items(config, &admitted, &pinned, &scan, &plan)?;
    let items = resolved
        .items
        .into_iter()
        .map(|item| (item, false))
        .chain(restored.items.into_iter().map(|item| (item, true)))
        .collect();
    let mut files = take(env, items, &pinned)?;
    for file in &mut files {
        file.reason = veil.template(&file.reason);
    }
    let notes = plan.notes.as_deref().map(|notes| veil.template(notes));
    let unread: BTreeSet<Unread> = resolved.unread.into_iter().chain(restored.unread).collect();
    let unread: Vec<Unread> = unread
        .into_iter()
        .map(|item| Unread {
            pattern: veil.template(&item.pattern),
            repo: item.repo,
        })
        .collect();

    let now = crate::clock::now(env)
        .map_err(|error| PacketError::Failed(format!("the clock: {error}")))?;
    let cut_at = now.to_string();
    let date = cut_at[..10].replace('-', "");
    let name = scan
        .slug
        .as_deref()
        .filter(|slug| !slug.is_empty())
        .map_or_else(|| kind.name().to_string(), ledger::id_name);
    let packet = Packet {
        cut_at: &cut_at,
        kind,
        dest: &args.dest,
        dest_public: dest.public,
        binary_commit: crate::version::COMMIT,
        scan: &scan,
        question: &question,
        decisions_given: decisions_given.as_deref(),
        standing: &standing,
        selector: args.readback.as_ref(),
        files: &[],
        left_out: &[],
    };
    let (files, left_out) = fit(&packet, files, plan_given)?;
    let packet = Packet {
        files: &files,
        left_out: &left_out,
        ..packet
    };
    let mut warnings = Vec::new();
    warnings.extend(args.readback.as_ref().and_then(Readback::warning));
    warnings.extend(unread_warning(&unread, &scan.repos));
    warnings.extend(size_warning(&left_out));
    let selector = match &args.readback {
        Some(readback) => readback.line(),
        None if plan_given => "a plan was given (its model is not checked here)".to_string(),
        None => "none (--no-model)".to_string(),
    };

    // Templated above; refused here, before anything is written, should a
    // name be left in the brief or anywhere in the manifest but a public
    // file's own path.
    for text in [&question, &standing] {
        veil.check(text)?;
    }
    decisions_given
        .iter()
        .chain(scan.history.iter().flat_map(|entry| &entry.lines))
        .chain(unread.iter().map(|item| &item.pattern))
        .try_for_each(|text| veil.check(text))?;
    let mut told = packet.manifest("", notes.as_deref());
    for key in ["files", "left_out"] {
        for file in told[key].as_array_mut().into_iter().flatten() {
            file.as_object_mut().map(|file| file.remove("path"));
        }
    }
    veil.check_value(&told)?;

    let out_dir = args.out.clone().unwrap_or_else(|| config.out_dir.clone());
    let manifests = config.dir.join("manifests");
    ledger::record(&config.dir, &date, &name, |id| {
        fs::create_dir_all(&out_dir)
            .and_then(|()| fs::create_dir_all(&manifests))
            .map_err(|error| ledger::io_failure("the output directory cannot be made", &error))?;
        let path = out_dir.join(format!("{id}-packet.md"));
        ledger::write_whole(&path, packet.text(id).as_bytes())?;
        let manifest = manifests.join(format!("{id}.json"));
        let mut rendered = serde_json::to_string_pretty(&packet.manifest(id, notes.as_deref()))
            .expect("a manifest serializes");
        rendered.push('\n');
        ledger::write_whole(&manifest, rendered.as_bytes())?;
        let line = json!({"packet": id, "manifest": manifest, "path": path});
        let repos: Vec<String> = scan
            .repos
            .iter()
            .map(|repo| format!("{}@{}", repo.name, short(&repo.commit)))
            .collect();
        let summary = vec![
            format!("packet: {id}"),
            format!("path: {}", path.display()),
            format!("manifest: {}", manifest.display()),
            format!(
                "files: {} (est. {} tokens, {} bytes)",
                packet.files.len(),
                packet.est_tokens(),
                packet.bytes()
            ),
            format!("repos: {}", repos.join(", ")),
            format!("selector: {selector}"),
            format!(
                "warnings: {}",
                if warnings.is_empty() {
                    "none".to_string()
                } else {
                    warnings.join("; ")
                }
            ),
        ];
        Ok((summary, line))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken(path: &str, slice: Slice, rank: u8, restored: bool) -> Taken {
        Taken {
            repo: "r".into(),
            path: path.into(),
            slice,
            rank,
            reason: String::new(),
            restored,
            commit: "c".into(),
            text: String::new(),
            bytes: 0,
            sha256: String::new(),
        }
    }

    #[test]
    fn a_file_named_twice_is_kept_once_at_its_lowest_rank() {
        let mut files = vec![
            taken("b.md", Slice::Rules, 2, false),
            taken("c.md", Slice::Rules, 1, false),
            taken("b.md", Slice::Rules, 1, true),
            taken("a.md", Slice::ReadingList, 3, false),
            taken("c.md", Slice::ReadingList, 3, false),
        ];
        take_once(&mut files, &BTreeSet::new(), true);
        in_packet_order(&mut files);
        let got: Vec<(&str, Slice, u8, bool)> = files
            .iter()
            .map(|file| (file.path.as_str(), file.slice, file.rank, file.restored))
            .collect();
        assert_eq!(
            got,
            vec![
                ("a.md", Slice::ReadingList, 3, false),
                ("b.md", Slice::Rules, 1, true),
                ("c.md", Slice::Rules, 1, false),
            ]
        );
    }

    #[test]
    fn a_work_directory_removes_itself() {
        let city = tempfile::tempdir().unwrap();
        let path = {
            let work = Workdir::new(city.path(), "build").unwrap();
            assert!(work.path().is_dir());
            work.path().to_path_buf()
        };
        assert!(!path.exists());
    }
}
