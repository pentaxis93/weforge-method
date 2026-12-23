//! `assemble`: the third stage. It reads `scan.json` and a plan (`selection.json`,
//! or the scan's direct hits alone), admits and pins the cut again, checks every
//! file before reading a byte, renders the packet in memory and then, in the
//! ledger's one locked section, writes the packet's parts, its manifest and its
//! ledger line.
//!
//! Every refusal happens before anything is written.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Value, json};

use super::config::{Config, pack_commit, sha256_hex};
use super::inventory::Pinned;
use super::ledger;
use super::matrix::{Kind, Matrix, Method};
use super::privacy::{self, Admitted, Member, Resolution, Resolved, Unread};
use super::redact::{self, Redactor};
use super::scan::{pack_dir, read_question};
use super::selection::{Item, SCHEMA, Selection, Slice};
use super::selector::Readback;
use super::{Env, PacketError};

/// The text of the Scope Boundary Note's sentence on readers out of reach.
const OUT_OF_REACH_NOTE: &str = "Incoming readers of the changed names exist in repositories or paths outside this packet's reach; paths and contents are withheld, and the cross-family review against the live repositories covers them.";

/// The words the summary's `selector:` and `boundary:` lines use.
const NO_SELECTOR: &str = "none (--no-model)";
const BOUNDARY_FLAG: &str = "out-of-reach incoming readers detected (details withheld)";

/// What the part label `Part <k> of <n>` and its blank line may take, reserved
/// in every part's size.
const LABEL_RESERVE: usize = 24;

/// What the app that reads a packet takes: an estimated number of tokens for
/// the whole of it, well inside the reader's window, in at most so many files.
pub const PACKET_TOKENS: u64 = 200_000;
pub const PACKET_FILES: usize = 10;

/// Reserved in the size for what the estimate is made without: the part labels,
/// and the digits of the id and of the header's totals.
const TOKEN_RESERVE: u64 = 200;

/// Why a file that did not fit is left out.
const OVER_SIZE: &str = "over the packet's size";

/// How many of the largest files the summary of a cut held to its size names.
const LARGEST_NAMED: usize = 5;

/// An estimate of `text`'s tokens, with no tokenizer at hand: four bytes of
/// ASCII to a token, and every other character one of its own, since a script
/// such as Devanagari, or a letter with a diacritic, takes far more tokens for
/// its bytes than plain text does.
fn est_tokens(text: &str) -> u64 {
    let ascii = text.bytes().filter(u8::is_ascii).count() as u64;
    let other = text.chars().filter(|c| !c.is_ascii()).count() as u64;
    ascii.div_ceil(4) + other
}

/// The size a cut is held to: the app's, or a smaller one `--max-tokens` asks
/// for. A larger one is refused here, before anything is run for the cut.
pub fn size(max_tokens: Option<u64>) -> Result<u64, PacketError> {
    match max_tokens {
        Some(asked) if asked > PACKET_TOKENS => Err(PacketError::Usage(format!(
            "--max-tokens only lowers the size a packet is held to, {PACKET_TOKENS}"
        ))),
        asked => Ok(asked.unwrap_or(PACKET_TOKENS)),
    }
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
    pub strict_clean: bool,
    pub max_file_bytes: Option<u64>,
    /// A size under `PACKET_TOKENS` to hold the packet to.
    pub max_tokens: Option<u64>,
    pub out: Option<PathBuf>,
}

/// The cut, as the summary tells it.
#[derive(Debug)]
pub struct Summary {
    pub id: String,
    pub path: PathBuf,
    pub manifest: PathBuf,
    pub files: usize,
    pub est_tokens: u64,
    pub bytes: u64,
    /// `<name>@<short sha>` for each repository of the cut.
    pub repos: Vec<String>,
    pub selector: String,
    pub boundary: bool,
    pub warnings: Vec<String>,
}

impl Summary {
    /// The eight labeled lines `build` and `assemble` print.
    pub fn lines(&self) -> Vec<String> {
        vec![
            format!("packet: {}", self.id),
            format!("path: {}", self.path.display()),
            format!("manifest: {}", self.manifest.display()),
            format!(
                "files: {} (est. {} tokens, {} bytes)",
                self.files, self.est_tokens, self.bytes
            ),
            format!("repos: {}", self.repos.join(", ")),
            format!("selector: {}", self.selector),
            format!(
                "boundary: {}",
                if self.boundary { BOUNDARY_FLAG } else { "none" }
            ),
            format!(
                "warnings: {}",
                if self.warnings.is_empty() {
                    "none".to_string()
                } else {
                    self.warnings.join("; ")
                }
            ),
        ]
    }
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

/// The commits `scan` recorded of one repository's paths, when the kind's row
/// asks for the history.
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
    kind: String,
    #[serde(default)]
    slug: Option<String>,
    dest: String,
    city_commit: String,
    packets_toml_sha256: String,
    packets_toml_clean: bool,
    repos: Vec<ScanRepo>,
    direct: Vec<Hit>,
    decisions: String,
    #[serde(default)]
    history: Vec<ScanHistory>,
    #[serde(default)]
    out_of_reach_readers_detected: bool,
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
        lines: None,
    }
}

/// An item of the packet and what is read of it.
struct Taken {
    repo: String,
    path: String,
    slice: Slice,
    rank: u8,
    reason: String,
    lines: Option<String>,
    restored: bool,
    commit: String,
    dirty: bool,
    /// What the packet embeds.
    text: String,
    bytes: u64,
    sha256: String,
    /// Where the plan named it, the restored hits after the plan's items.
    position: usize,
}

impl Taken {
    fn est_tokens(&self) -> u64 {
        est_tokens(&self.text)
    }

    /// `<repo>:<path>`, with the lines taken when not the whole file.
    fn named(&self) -> String {
        let lines = self
            .lines
            .as_ref()
            .map_or_else(String::new, |lines| format!(" (lines {lines})"));
        format!("{}:{}{lines}", self.repo, one_line(&self.path))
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
        let mut path = one_line(&self.path);
        if let Some(lines) = &self.lines {
            path += &format!(" (lines {lines})");
        }
        if self.dirty {
            path += " [dirty working tree]";
        }
        format!(
            "| {number} | {} | {path} | {} | {} | {} | {} |\n",
            self.repo,
            short(&self.commit),
            self.slice.name(),
            self.est_tokens(),
            one_line(&self.reason)
        )
    }

    /// The file's line in the packet's list of what it leaves out.
    fn left_line(&self) -> String {
        format!(
            "- {} [{}] (est. {} tokens)\n",
            self.named(),
            self.slice.name(),
            self.est_tokens()
        )
    }
}

fn refuse(message: impl Into<String>) -> PacketError {
    PacketError::Refused(message.into())
}

/// The file of `member` at `path`, read from the working tree: a regular file,
/// never a link and under no linked directory, whose canonical path is the
/// repository's root joined with `path`.
fn read_checked(member: &Member, path: &str) -> Result<Vec<u8>, PacketError> {
    let file = member.path.join(path);
    let regular = fs::symlink_metadata(&file).is_ok_and(|meta| meta.is_file());
    if !regular {
        return Err(refuse(format!(
            "a tracked file of {} is not a regular file in the working tree",
            member.name
        )));
    }
    // A tracked path is normalized, so a file that is no link and has no
    // linked directory above it canonicalizes to the root joined with the path.
    // A link on the way, even one that stays inside the repository, changes it.
    let inside = match (fs::canonicalize(&file), fs::canonicalize(&member.path)) {
        (Ok(file), Ok(root)) => file == root.join(path),
        _ => false,
    };
    if !inside {
        return Err(refuse(format!(
            "a tracked file of {} is not at its own path in the repository",
            member.name
        )));
    }
    fs::read(&file).map_err(|_| {
        PacketError::Failed(format!(
            "a tracked file of {} cannot be read from the working tree",
            member.name
        ))
    })
}

/// `<from>-<to>`, one-based and inclusive.
fn parse_range(spec: &str, repo: &str) -> Result<(usize, usize), PacketError> {
    let invalid = || PacketError::Failed(format!("invalid line range for an item of {repo}"));
    let (from, to) = spec.split_once('-').ok_or_else(invalid)?;
    let number = |text: &str| -> Result<usize, PacketError> {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(invalid());
        }
        text.parse().map_err(|_| invalid())
    };
    let (from, to) = (number(from)?, number(to)?);
    if from < 1 || from > to {
        return Err(invalid());
    }
    Ok((from, to))
}

/// Lines `from` to `to` of `bytes`, `to` clipped to the last line.
fn lines_of(bytes: &[u8], from: usize, to: usize, repo: &str) -> Result<Vec<u8>, PacketError> {
    let lines: Vec<&[u8]> = bytes.split_inclusive(|byte| *byte == b'\n').collect();
    if from > lines.len() {
        return Err(PacketError::Failed(format!(
            "invalid line range for an item of {repo}"
        )));
    }
    Ok(lines[from - 1..to.min(lines.len())].concat())
}

/// Everything the packet needs of one resolved item, read after the gate.
fn take(
    resolved: &Resolved,
    restored: bool,
    members: &[(&Member, &Pinned)],
    strict_clean: bool,
) -> Result<Taken, PacketError> {
    let (member, pinned) = members
        .iter()
        .find(|(member, _)| member.name == resolved.repo)
        .ok_or_else(|| refuse(format!("{} was not read on this cut", resolved.repo)))?;
    let range = resolved
        .lines
        .as_deref()
        .map(|spec| parse_range(spec, &resolved.repo))
        .transpose()?;
    let dirty = pinned.dirty.iter().any(|path| path == &resolved.path);
    if dirty && strict_clean {
        return Err(refuse(format!(
            "a file of {} has uncommitted changes and --strict-clean is set",
            resolved.repo
        )));
    }
    let whole = read_checked(member, &resolved.path)?;
    let embedded = match range {
        Some((from, to)) => lines_of(&whole, from, to, &resolved.repo)?,
        None => whole,
    };
    Ok(Taken {
        repo: resolved.repo.clone(),
        path: resolved.path.clone(),
        slice: resolved.slice,
        rank: resolved.rank,
        reason: resolved.reason.clone(),
        lines: resolved.lines.clone(),
        restored,
        commit: pinned.commit.clone(),
        dirty,
        bytes: embedded.len() as u64,
        sha256: sha256_hex(&embedded),
        text: String::from_utf8_lossy(&embedded).into_owned(),
        position: 0,
    })
}

/// The derivation method's text, carried verbatim.
struct MethodText {
    repo: String,
    path: String,
    commit: String,
    sha256: String,
    text: String,
    dirty: bool,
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
    pack_commit: &'a str,
    binary_commit: &'a str,
    scan: &'a ScanFile,
    question: &'a str,
    decisions_given: Option<&'a str>,
    standing: &'a str,
    method: Option<&'a MethodText>,
    selector: Option<&'a Readback>,
    files: &'a [Taken],
    /// What the size left out, in the packet's order.
    left_out: &'a [Taken],
    /// The plan's patterns the matcher could not read.
    unread: &'a [Unread],
    max_tokens: u64,
    max_file_bytes: Option<u64>,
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
        text += &format!("- Pack commit: {}\n", self.pack_commit);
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
        let Some(method) = self.method else {
            return String::new();
        };
        let mut text = String::from("## 3. Method\n\n");
        text += &format!(
            "=== METHOD: {}:{} @ {}{} ===\n",
            method.repo,
            method.path,
            short(&method.commit),
            if method.dirty {
                " [dirty working tree]"
            } else {
                ""
            }
        );
        text += &with_newline(&method.text);
        text += &format!("=== END METHOD: {}:{} ===\n\n", method.repo, method.path);
        text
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
            "### Left out\n\nThe packet is held to an estimated {} tokens. These files did not fit and you have not seen them; ask for any the question needs.\n\n",
            self.max_tokens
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

    fn file_blocks(&self) -> Vec<String> {
        let mut blocks: Vec<String> = self.files.iter().map(Taken::block).collect();
        let heading = "## 6. Repository Files\n\n";
        match blocks.first_mut() {
            Some(first) => first.insert_str(0, heading),
            None => blocks.push(format!("{heading}(no files)\n\n")),
        }
        blocks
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
        if self.scan.out_of_reach_readers_detected {
            text += OUT_OF_REACH_NOTE;
            text.push('\n');
        }
        text += "Mark any claim the files of the manifest do not support `[unverified]`.\n";
        text += "List any material you ask for during the session, in the spec, under a heading \"Mid-session asks\".\n";
        text
    }

    /// The estimate of each section a packet with no file holds.
    fn front_tokens(&self) -> [(&'static str, u64); 5] {
        let id = "pkt-00000000";
        [
            (
                "header and question",
                est_tokens(&self.header(id)) + est_tokens(&self.question_section()),
            ),
            ("method", est_tokens(&self.method_section())),
            ("manifest headings", est_tokens(&self.manifest_section())),
            ("standing decisions", est_tokens(&self.standing_section())),
            (
                "scope note",
                est_tokens(&self.boundary_note()) + TOKEN_RESERVE,
            ),
        ]
    }

    /// The packet's text, in parts: part 1 holds the header and the manifest
    /// table, and every block goes whole into a part.
    fn parts(&self, id: &str) -> Vec<String> {
        let front = [
            self.header(id),
            self.question_section(),
            self.method_section(),
            self.manifest_section(),
            self.standing_section(),
        ]
        .concat();
        let mut blocks = self.file_blocks();
        blocks.push(self.boundary_note());
        let limit = self
            .max_file_bytes
            .map(|bytes| usize::try_from(bytes).unwrap_or(usize::MAX));

        let mut len = LABEL_RESERVE + front.len();
        let mut parts: Vec<Vec<String>> = vec![vec![front]];
        for block in blocks {
            let fits = limit.is_none_or(|limit| len + block.len() <= limit);
            if !fits {
                parts.push(Vec::new());
                len = LABEL_RESERVE;
            }
            len += block.len();
            parts.last_mut().expect("a part").push(block);
        }
        let count = parts.len();
        parts
            .into_iter()
            .enumerate()
            .map(|(index, blocks)| format!("Part {} of {count}\n\n{}", index + 1, blocks.concat()))
            .collect()
    }
}

/// Where a file stands in the taking: the rules, the enforcing code and the
/// direct hits first; in each group by the plan's rank, what the plan chose
/// before what was restored, and then in the plan's order. A cut without a
/// model has no order of its own, so the rules, what the question names, the
/// enforcing code, the reading lists and the readers follow one another.
fn priority(
    file: &Taken,
    direct: &BTreeSet<(&str, &str)>,
    plan_given: bool,
) -> (bool, u8, bool, u8, usize) {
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
    (later, file.rank, file.restored, class, file.position)
}

/// One entry to a file and the text taken of it, whatever slices named it and
/// however they named its lines: the one the taking order reaches first, in its
/// place in the packet.
fn once(files: Vec<Taken>, direct: &BTreeSet<(&str, &str)>, plan_given: bool) -> Vec<Taken> {
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by_key(|&at| priority(&files[at], direct, plan_given));
    let mut seen = BTreeSet::new();
    let mut keep = vec![false; files.len()];
    for at in order {
        let file = &files[at];
        keep[at] = seen.insert((file.repo.as_str(), file.path.as_str(), file.text.as_str()));
    }
    let mut keep = keep.into_iter();
    files
        .into_iter()
        .filter(|_| keep.next() == Some(true))
        .collect()
}

/// The files that fit the size, and those left out of it, each in the packet's
/// order. A file is taken when the packet still holds it, in the order
/// `priority` gives; one that does not fit is named as left out, and the next
/// is tried. A packet that is over its size with no file at all is refused.
fn fit(
    packet: &Packet,
    files: Vec<Taken>,
    plan_given: bool,
) -> Result<(Vec<Taken>, Vec<Taken>), PacketError> {
    let max = packet.max_tokens;
    let direct: BTreeSet<(&str, &str)> = packet
        .scan
        .direct
        .iter()
        .map(|hit| (hit.repo.as_str(), hit.path.as_str()))
        .collect();
    let front = packet.front_tokens();
    // What the packet costs with every one of these files carried.
    let whole = |files: &[Taken]| -> u64 {
        front.iter().map(|(_, tokens)| tokens).sum::<u64>()
            + files
                .iter()
                .enumerate()
                .map(|(number, file)| est_tokens(&file.block()) + est_tokens(&file.row(number + 1)))
                .sum::<u64>()
    };
    if whole(&files) <= max {
        return Ok((files, Vec::new()));
    }
    // Over the size, nothing is spent twice and nothing carried is named unseen.
    let files = once(files, &direct, plan_given);
    if whole(&files) <= max {
        return Ok((files, Vec::new()));
    }
    // What a file costs when it is left out.
    let left: Vec<u64> = files
        .iter()
        .map(|file| est_tokens(&file.left_line()))
        .collect();
    let listed = est_tokens(&packet.left_out_heading()) + left.iter().sum::<u64>();
    let mut total = front.iter().map(|(_, tokens)| tokens).sum::<u64>() + listed;
    if total > max {
        let sections = front
            .iter()
            .map(|(name, tokens)| format!("{name} {tokens}"))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(refuse(format!(
            "the packet is est. {total} tokens before any file, over the {max} it is held to: {sections}, the list of files left out {listed}"
        )));
    }
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by_key(|&at| priority(&files[at], &direct, plan_given));
    let mut carried = vec![false; files.len()];
    for at in order {
        let file = &files[at];
        let cost = est_tokens(&file.block()) + est_tokens(&file.row(files.len()));
        if total - left[at] + cost <= max {
            total = total - left[at] + cost;
            carried[at] = true;
        }
    }
    let mut taken = Vec::new();
    let mut left_out = Vec::new();
    for (file, carried) in files.into_iter().zip(carried) {
        if carried {
            taken.push(file);
        } else {
            left_out.push(file);
        }
    }
    Ok((taken, left_out))
}

/// What the summary says of a cut held to its size: how much is left out, and
/// the largest files the plan asked for. A file of a private repository is told
/// by its slice and repository, not its path.
fn size_warning(
    files: &[Taken],
    left_out: &[Taken],
    repos: &[ScanRepo],
    max: u64,
) -> Option<String> {
    if left_out.is_empty() {
        return None;
    }
    let mut largest: Vec<&Taken> = files.iter().chain(left_out).collect();
    largest.sort_by_key(|file| std::cmp::Reverse(file.est_tokens()));
    let largest: Vec<String> = largest
        .into_iter()
        .take(LARGEST_NAMED)
        .map(|file| {
            let public = repos
                .iter()
                .any(|repo| repo.name == file.repo && repo.public);
            let name = if public {
                file.named()
            } else {
                format!("a {} file of {}", file.slice.name(), file.repo)
            };
            format!("{name} (est. {})", file.est_tokens())
        })
        .collect();
    Some(format!(
        "held to {max} tokens: {} file(s) of est. {} tokens are left out and listed in the packet and its manifest; the largest sources are {}",
        left_out.len(),
        left_out.iter().map(Taken::est_tokens).sum::<u64>(),
        largest.join(", ")
    ))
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

/// The plan, through the gate, and every direct hit it lacks, restored. The
/// second resolution also holds the patterns of both that could not be read.
fn resolve_items(
    config: &Config,
    admitted: &Admitted,
    pinned: &[Pinned],
    scan: &ScanFile,
    plan: &Selection,
) -> Result<(Vec<Resolved>, Resolution), PacketError> {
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
    let mut restored = privacy::resolve(
        config,
        admitted,
        pinned,
        &Selection {
            items: lacking,
            ..plan.clone()
        },
    )?;
    let unread: BTreeSet<Unread> = resolved.unread.into_iter().chain(restored.unread).collect();
    restored.unread = unread.into_iter().collect();
    Ok((resolved.items, restored))
}

/// The method of a design kind, before any file is read. A formulation has no
/// method and does not look at the configured file.
fn load_method(
    env: &Env,
    config: &Config,
    admitted: &Admitted,
    pinned: &[Pinned],
    method: Method,
    active_working: Option<&str>,
    strict_clean: bool,
) -> Result<Option<MethodText>, PacketError> {
    let configured = match method {
        Method::Off => return Ok(None),
        Method::Required => privacy::method(config, admitted)?,
    };
    let Some(file) = configured else {
        return Err(refuse(
            "derivation method not configured: set derivation_method_file once derivation-method lands",
        ));
    };
    let member = admitted.member(&file.repo).ok_or_else(|| {
        refuse("derivation method not configured: its repository is not admitted on this cut")
    })?;
    let held = match pinned.iter().find(|repo| repo.name == file.repo) {
        Some(repo) => repo.clone(),
        None => admitted.pin_member(env, config, member, active_working)?,
    };
    if !held.has(&file.path) {
        return Err(refuse(format!(
            "derivation method not configured: its file is not tracked at the HEAD of {}",
            file.repo
        )));
    }
    let dirty = held.dirty.iter().any(|path| path == &file.path);
    if dirty && strict_clean {
        return Err(refuse(format!(
            "the derivation method file of {} has uncommitted changes and --strict-clean is set",
            file.repo
        )));
    }
    let bytes = read_checked(member, &file.path)?;
    Ok(Some(MethodText {
        dirty,
        repo: file.repo.clone(),
        path: file.path.clone(),
        commit: held.commit.clone(),
        sha256: sha256_hex(&bytes),
        text: String::from_utf8_lossy(&bytes).into_owned(),
    }))
}

/// One file to a `(repo, path, slice)`, the lowest rank and the selected before
/// the restored, then in the packet's order: by slice, then rank, then path.
fn order(files: &mut Vec<Taken>) {
    files.sort_by(|a, b| {
        (a.slice, &a.repo, &a.path, a.rank, a.restored)
            .cmp(&(b.slice, &b.repo, &b.path, b.rank, b.restored))
    });
    files.dedup_by(|b, a| a.repo == b.repo && a.path == b.path && a.slice == b.slice);
    files.sort_by(|a, b| {
        (a.slice, a.rank, &a.repo, &a.path).cmp(&(b.slice, b.rank, &b.repo, &b.path))
    });
}

/// The names of the packet's parts: one packet file, or a numbered file each.
fn part_names(id: &str, count: usize) -> Vec<String> {
    if count == 1 {
        vec![format!("{id}-packet.md")]
    } else {
        (1..=count)
            .map(|number| format!("{id}-part{number}.md"))
            .collect()
    }
}

/// Write the cut's parts and its manifest, and give the manifest's path.
fn write_cut(
    out_dir: &Path,
    manifests: &Path,
    id: &str,
    parts: &[String],
    names: &[String],
    manifest: &Value,
) -> Result<PathBuf, PacketError> {
    fs::create_dir_all(out_dir)
        .and_then(|()| fs::create_dir_all(manifests))
        .map_err(|error| {
            PacketError::Failed(format!(
                "the output directory cannot be made ({})",
                error.kind().to_string().to_lowercase()
            ))
        })?;
    for (text, part) in parts.iter().zip(names) {
        ledger::write_whole(&out_dir.join(part), text.as_bytes())?;
    }
    let path = manifests.join(format!("{id}.json"));
    let mut rendered = serde_json::to_string_pretty(manifest).expect("a manifest serializes");
    rendered.push('\n');
    ledger::write_whole(&path, rendered.as_bytes())?;
    Ok(path)
}

impl Packet<'_> {
    /// The cut's manifest, once its id and its parts' names are known.
    fn manifest(&self, id: &str, names: &[String], notes: Option<&str>) -> Value {
        let files: Vec<Value> = self
            .files
            .iter()
            .map(|file| {
                json!({
                    "repo": file.repo, "path": file.path, "commit": file.commit,
                    "sha256": file.sha256, "bytes": file.bytes,
                    "est_tokens": file.est_tokens(), "slice": file.slice.name(),
                    "rank": file.rank, "reason": file.reason, "lines": file.lines,
                    "dirty": file.dirty, "restored": file.restored,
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
        let method = self.method.map(|method| {
            json!({"repo": method.repo, "path": method.path,
                   "commit": method.commit, "sha256": method.sha256,
                   "dirty": method.dirty})
        });
        let left_out: Vec<Value> = self
            .left_out
            .iter()
            .map(|file| {
                json!({
                    "repo": file.repo, "path": file.path, "slice": file.slice.name(),
                    "rank": file.rank, "lines": file.lines,
                    "est_tokens": file.est_tokens(), "reason": OVER_SIZE,
                })
            })
            .collect();
        let unreadable: Vec<Value> = self
            .unread
            .iter()
            .map(|item| json!({"repo": item.repo, "pattern": item.pattern}))
            .collect();
        json!({
            "schema": 1, "packet": id, "cut_at": self.cut_at, "kind": self.kind.name(),
            "slug": self.scan.slug, "dest": self.dest, "dest_public": self.dest_public,
            "pack_commit": self.pack_commit, "binary_commit": self.binary_commit,
            "city_commit": self.scan.city_commit,
            "packets_toml_sha256": self.scan.packets_toml_sha256,
            "packets_toml_clean": self.scan.packets_toml_clean,
            "out_of_reach_readers_detected": self.scan.out_of_reach_readers_detected,
            "repos": repos, "method": method,
            "selector": self.selector.map_or(Value::Null, Readback::to_json),
            "files": files, "parts": names, "notes": notes,
            "max_tokens": self.max_tokens, "left_out": left_out,
            "unreadable": unreadable,
        })
    }

    /// The ledger's line: the manifest without its files, and the totals.
    fn ledger_line(&self, manifest: &Value, manifest_path: &Path, first: &Path) -> Value {
        let mut line = manifest.clone();
        let object = line.as_object_mut().expect("a manifest is an object");
        object.remove("files");
        object.remove("left_out");
        object.remove("unreadable");
        object.insert("unreadable_count".into(), json!(self.unread.len()));
        object.insert("left_out_count".into(), json!(self.left_out.len()));
        object.insert("files_count".into(), json!(self.files.len()));
        object.insert("bytes".into(), json!(self.bytes()));
        object.insert("est_tokens".into(), json!(self.est_tokens()));
        object.insert(
            "private_repos".into(),
            json!(
                self.scan
                    .repos
                    .iter()
                    .filter(|repo| !repo.public)
                    .map(|repo| repo.name.as_str())
                    .collect::<Vec<_>>()
            ),
        );
        object.insert("manifest".into(), json!(manifest_path.to_string_lossy()));
        object.insert("path".into(), json!(first.to_string_lossy()));
        object.insert("status".into(), json!("cut"));
        line
    }

    fn summary(
        &self,
        id: &str,
        path: PathBuf,
        manifest: PathBuf,
        selector: &str,
        warnings: Vec<String>,
    ) -> Summary {
        Summary {
            id: id.to_string(),
            path,
            manifest,
            files: self.files.len(),
            est_tokens: self.est_tokens(),
            bytes: self.bytes(),
            repos: self
                .scan
                .repos
                .iter()
                .map(|repo| format!("{}@{}", repo.name, short(&repo.commit)))
                .collect(),
            selector: selector.to_string(),
            boundary: self.scan.out_of_reach_readers_detected,
            warnings,
        }
    }
}

/// Run `assemble` and give the cut's summary.
pub fn run(env: &Env, city: &Path, config: &Config, args: &Args) -> Result<Summary, PacketError> {
    let mut scan = read_scan(&args.scan)?;
    let kind = Kind::ALL
        .into_iter()
        .find(|kind| kind.name() == scan.kind)
        .ok_or_else(|| {
            PacketError::Failed("scan.json is not valid: its kind is not one of the four".into())
        })?;
    let row = *Matrix::load(&pack_dir(env)?)?.row(kind);
    let max_tokens = size(args.max_tokens)?;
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
    let active = args.active_working.as_deref();
    let pinned = repin(env, config, &admitted, &scan, active)?;
    let (resolved, restored) = resolve_items(config, &admitted, &pinned, &scan, &plan)?;
    let method = load_method(
        env,
        config,
        &admitted,
        &pinned,
        row.method,
        active,
        args.strict_clean,
    )?;

    let members: Vec<(&Member, &Pinned)> = pinned
        .iter()
        .filter_map(|repo| admitted.member(&repo.name).map(|member| (member, repo)))
        .collect();
    let mut files = Vec::new();
    for (items, was_restored) in [(&resolved, false), (&restored.items, true)] {
        for item in items {
            let mut file = take(item, was_restored, &members, args.strict_clean)?;
            file.position = files.len();
            files.push(file);
        }
    }
    order(&mut files);
    for file in &mut files {
        file.reason = veil.template(&file.reason);
    }
    let notes = plan.notes.as_deref().map(|notes| veil.template(notes));
    let unread: Vec<Unread> = restored
        .unread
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
    let pack = pack_commit(city, env);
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
        pack_commit: &pack,
        binary_commit: crate::version::COMMIT,
        scan: &scan,
        question: &question,
        decisions_given: decisions_given.as_deref(),
        standing: &standing,
        method: method.as_ref(),
        selector: args.readback.as_ref(),
        files: &[],
        left_out: &[],
        unread: &unread,
        max_tokens,
        max_file_bytes: args.max_file_bytes,
    };
    let (files, left_out) = fit(&packet, files, plan_given)?;
    let packet = Packet {
        files: &files,
        left_out: &left_out,
        ..packet
    };
    let dirty = files.iter().filter(|file| file.dirty).count()
        + usize::from(method.as_ref().is_some_and(|method| method.dirty));
    let mut warnings: Vec<String> = match dirty {
        0 => Vec::new(),
        count => vec![format!("{count} file(s) marked [dirty working tree]")],
    };
    warnings.extend(args.readback.as_ref().and_then(Readback::warning));
    warnings.extend(unread_warning(&unread, &scan.repos));
    warnings.extend(size_warning(&files, &left_out, &scan.repos, max_tokens));
    let selector = match &args.readback {
        Some(readback) => readback.line(),
        None if plan_given => "a plan was given (its model is not checked here)".to_string(),
        None => NO_SELECTOR.to_string(),
    };
    let out_dir = args.out.clone().unwrap_or_else(|| config.out_dir.clone());
    let manifests = config.dir.join("manifests");

    // Told before the ledger is touched, so a refusal writes nothing.
    let count = packet.parts(&format!("pkt-{date}-{name}-000")).len();
    if count > PACKET_FILES {
        return Err(PacketError::Usage(format!(
            "--max-file-bytes would cut the packet into {count} files, over the {PACKET_FILES} the app takes: give a larger one"
        )));
    }

    // Templated above; refused here, before anything is written, should a
    // name be left in the brief or anywhere in the manifest but a public
    // file's own path.
    for text in [&question, &standing] {
        veil.check(text)?;
    }
    decisions_given
        .iter()
        .chain(scan.history.iter().flat_map(|entry| &entry.lines))
        .try_for_each(|text| veil.check(text))?;
    let mut told = packet.manifest("", &[], notes.as_deref());
    for key in ["files", "left_out"] {
        for file in told[key].as_array_mut().into_iter().flatten() {
            file.as_object_mut().map(|file| file.remove("path"));
        }
    }
    told.as_object_mut().map(|told| told.remove("method"));
    veil.check_value(&told)?;

    ledger::record(&config.dir, &date, &name, |id| {
        let parts = packet.parts(id);
        let names = part_names(id, parts.len());
        let manifest = packet.manifest(id, &names, notes.as_deref());
        let manifest_path = write_cut(&out_dir, &manifests, id, &parts, &names, &manifest)?;
        let first = out_dir.join(&names[0]);
        let line = packet.ledger_line(&manifest, &manifest_path, &first);
        let summary = packet.summary(id, first, manifest_path, &selector, warnings);
        Ok((summary, line))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken(repo: &str, path: &str, slice: Slice, rank: u8, restored: bool) -> Taken {
        Taken {
            repo: repo.into(),
            path: path.into(),
            slice,
            rank,
            reason: String::new(),
            lines: None,
            restored,
            commit: "c".into(),
            dirty: false,
            text: String::new(),
            bytes: 0,
            sha256: String::new(),
            position: 0,
        }
    }

    #[test]
    fn a_file_named_twice_in_a_slice_is_kept_once_at_its_lowest_rank() {
        let mut files = vec![
            taken("r", "a.md", Slice::Rules, 2, false),
            taken("r", "b.md", Slice::Rules, 2, false),
            taken("r", "c.md", Slice::Rules, 1, false),
            taken("r", "b.md", Slice::Rules, 1, true),
            taken("r", "a.md", Slice::ReadingList, 3, false),
            taken("r", "b.md", Slice::Rules, 1, false),
        ];
        order(&mut files);
        let got: Vec<(&str, Slice, u8, bool)> = files
            .iter()
            .map(|file| (file.path.as_str(), file.slice, file.rank, file.restored))
            .collect();
        assert_eq!(
            got,
            vec![
                ("a.md", Slice::ReadingList, 3, false),
                ("b.md", Slice::Rules, 1, false),
                ("c.md", Slice::Rules, 1, false),
                ("a.md", Slice::Rules, 2, false),
            ]
        );
    }

    #[test]
    fn a_range_is_one_based_and_inclusive() {
        assert_eq!(parse_range("2-3", "r").unwrap(), (2, 3));
        assert_eq!(parse_range("1-1", "r").unwrap(), (1, 1));
        for bad in ["0-2", "3-2", "x", "1-", "-2", "1-x", "1 -2", "1-2-3", ""] {
            assert_eq!(parse_range(bad, "r").unwrap_err().exit_code(), 1, "{bad}");
        }
    }

    #[test]
    fn lines_are_cut_whole_and_clipped_at_the_end() {
        let text = b"one\ntwo\nthree\nfour";
        assert_eq!(lines_of(text, 2, 3, "r").unwrap(), b"two\nthree\n");
        assert_eq!(lines_of(text, 3, 99, "r").unwrap(), b"three\nfour");
        assert_eq!(lines_of(text, 5, 6, "r").unwrap_err().exit_code(), 1);
    }

    #[test]
    fn the_summary_is_eight_labeled_lines() {
        let summary = Summary {
            id: "pkt-1".into(),
            path: "/p".into(),
            manifest: "/m".into(),
            files: 2,
            est_tokens: 5,
            bytes: 20,
            repos: vec!["a@1234567".into(), "b@7654321".into()],
            selector: NO_SELECTOR.into(),
            boundary: true,
            warnings: Vec::new(),
        };
        let lines = summary.lines();
        let labels: Vec<&str> = lines
            .iter()
            .map(|line| line.split(':').next().unwrap())
            .collect();
        assert_eq!(
            labels,
            [
                "packet", "path", "manifest", "files", "repos", "selector", "boundary", "warnings"
            ]
        );
        assert_eq!(lines[3], "files: 2 (est. 5 tokens, 20 bytes)");
        assert_eq!(lines[4], "repos: a@1234567, b@7654321");
        assert!(lines[6].contains("details withheld"));
        assert_eq!(lines[7], "warnings: none");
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
