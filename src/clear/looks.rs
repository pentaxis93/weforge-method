//! The looks before anything changes: every reason that would lose work or
//! stop someone.

use super::*;

/// The process table, `/proc` unless a test names another.
const PROC: &str = "WEFORGE_CLOSE_PROC";

/// The first path of `paths` that is `dir` or lies below it.
fn inside<'p>(paths: &'p [PathBuf], dir: &Path) -> Option<&'p PathBuf> {
    paths.iter().find(|path| path.starts_with(dir))
}

/// Each Git checkout under `dir`.
fn checkouts(dir: &Path, found: &mut Vec<PathBuf>) {
    for path in entries(dir) {
        if path.ends_with(".git") {
            found.push(dir.into());
        } else if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir()) {
            checkouts(&path, found);
        }
    }
}

impl Run<'_> {
    /// The change `folder` holds that no commit has. Where a tracked settings
    /// file is all that differs, which is where Gas City writes its hooks, the
    /// difference is logged and passed over.
    pub(super) fn change(&self, folder: &Path, inner: &[Folder]) -> Result<Option<String>, Stop> {
        const SETTINGS: &str = ".claude/settings.json";
        let status = git(
            self.env,
            folder,
            &["status", "--porcelain", "-z", "--untracked-files=normal"],
            &[],
        )?;
        let changes: Vec<&str> = status
            .stdout
            .split('\0')
            .filter(|entry| !entry.is_empty())
            .filter(|entry| match entry.strip_prefix("?? ") {
                Some(path) => {
                    let top = path.split('/').next().unwrap_or(path);
                    let path = folder.join(path.trim_end_matches('/'));
                    !LITTER.contains(&top) && !inner.iter().any(|other| other.path == path)
                }
                None => true,
            })
            .collect();
        if let [only] = changes[..]
            && only.get(3..) == Some(SETTINGS)
        {
            // Staged and not: either may be all there is of a change. In full,
            // whatever the repository says of showing it.
            let mut diff = String::new();
            for staged in [&["--cached"][..], &[]] {
                let mut args = vec!["diff", "--binary", "--no-ext-diff", "--no-textconv"];
                args.extend(staged);
                args.extend(["--", SETTINGS]);
                diff += &git(self.env, folder, &args, &[])?.stdout;
            }
            // Read as text, a byte that is none would be lost from the copy.
            if diff.contains(char::REPLACEMENT_CHARACTER) {
                return Ok(Some(only.to_string()));
            }
            let at = folder.display();
            let copy = format!("kept: the change of {SETTINGS} in {at}:\n{diff}");
            self.log(&copy).map_err(failed)?;
            say(&copy);
            return Ok(None);
        }
        Ok(changes.first().map(|change| change.to_string()))
    }

    /// Who works in one of `dirs`: a session but `ending`'s, or a process but
    /// this one and those of `ending`.
    pub(super) fn in_use(
        &self,
        dirs: &[&Path],
        ending: Option<&str>,
    ) -> Result<Option<String>, Stop> {
        for session in self.sessions()? {
            let works: Vec<PathBuf> = ["work_dir", "worker_dir"]
                .iter()
                .filter_map(|key| text(&session, key))
                .map(|dir| real(Path::new(dir)))
                .collect();
            if text(&session, "id") == ending {
                continue;
            }
            if let Some(dir) = dirs.iter().find(|dir| inside(&works, dir).is_some()) {
                let id = text(&session, "id").unwrap_or_default();
                return Ok(Some(format!("session {id} works in {}", dir.display())));
            }
        }
        let table = self.env.get(OsStr::new(PROC)).map(PathBuf::from);
        let table = table.unwrap_or_else(|| "/proc".into());
        for process in entries(&table) {
            let Some(pid) = process
                .file_name()
                .and_then(|name| name.to_str()?.parse::<u32>().ok())
                .filter(|pid| *pid != std::process::id())
            else {
                continue;
            };
            let read = |name: &str| fs::read(process.join(name)).unwrap_or_default();
            let named = ending.map(|id| format!("GC_SESSION_ID={id}"));
            if named.is_some_and(|named| {
                read("environ")
                    .split(|byte| *byte == 0)
                    .any(|variable| variable == named.as_bytes())
            }) {
                continue;
            }
            let words = read("cmdline");
            let words = String::from_utf8_lossy(&words);
            let cwd = fs::read_link(process.join("cwd")).unwrap_or_default();
            let mut uses: Vec<PathBuf> = words
                .split('\0')
                .flat_map(|word| [Some(word), word.split_once('=').map(|(_, value)| value)])
                .flatten()
                .map(|word| real(&cwd.join(word)))
                .collect();
            uses.push(cwd);
            uses.extend(entries(&process.join("fd")).filter_map(|fd| fs::read_link(fd).ok()));
            if let Some(dir) = dirs.iter().find(|dir| inside(&uses, dir).is_some()) {
                return Ok(Some(format!("process {pid} works in {}", dir.display())));
            }
        }
        Ok(None)
    }

    /// What the remotes of `dir` hold now, fetched without moving a ref of the
    /// checkout, whatever they are set to fetch: what a remote had at the last
    /// fetch is not what it has.
    fn remote_heads(&self, dir: &Path, remotes: &str) -> Result<Vec<String>, Stop> {
        let mut heads = Vec::new();
        for remote in remotes.lines() {
            let list = ["ls-remote", "--heads", "--tags", "--refs", remote];
            let listed = git(self.env, dir, &list, &[])?.stdout;
            let refs: Vec<(&str, &str)> =
                listed.lines().filter_map(|l| l.split_once('\t')).collect();
            if refs.is_empty() {
                continue;
            }
            let fetch = "fetch --quiet --no-tags --no-prune --no-write-fetch-head --refmap=";
            let mut fetch: Vec<&str> = fetch.split(' ').collect();
            fetch.push(remote);
            fetch.extend(refs.iter().map(|r| r.1));
            git(self.env, dir, &fetch, &[])?;
            // Taken by name, so one that moved meanwhile was not looked at.
            if git(self.env, dir, &list, &[])?.stdout != listed {
                return Err(Stop::Failed("a ref moved during the look".into()));
            }
            heads.extend(refs.iter().map(|r| r.0.to_string()));
        }
        Ok(heads)
    }

    /// What a Git checkout under the scratch holds that only it has. One with
    /// no remote is a trial, and goes with the scratch.
    pub(super) fn unsaved(&self, scratch: &Path) -> Result<Vec<String>, Stop> {
        let mut found = Vec::new();
        checkouts(scratch, &mut found);
        let mut unsaved = Vec::new();
        for dir in found {
            let read = |args: &[&str]| git(self.env, &dir, args, &[]).map(|out| out.stdout);
            let remotes = read(&["remote"])?;
            if remotes.is_empty() {
                continue;
            }
            let Ok(heads) = self.remote_heads(&dir, &remotes) else {
                unsaved.push(format!(
                    "{} has a remote that cannot be read",
                    dir.display()
                ));
                continue;
            };
            let mut only = vec!["rev-list", "--max-count=1", "--all", "--not"];
            only.extend(heads.iter().map(String::as_str));
            if !read(&["status", "--porcelain", "--untracked-files=normal"])?.is_empty() {
                unsaved.push(format!("{} has a change no commit has", dir.display()));
            } else if !read(&only)?.is_empty() {
                unsaved.push(format!(
                    "{} has a commit no remote of it has",
                    dir.display()
                ));
            }
        }
        Ok(unsaved)
    }

    pub(super) fn scratch_of(&self, piece: &Piece) -> Option<PathBuf> {
        let dir = real(self.scratch.as_ref()?).join(&piece.slug);
        // A link there would name what is not the piece's.
        let folder = fs::symlink_metadata(&dir).is_ok_and(|meta| meta.is_dir());
        (piece.kind != Kind::Build && folder).then_some(dir)
    }

    /// Find the piece's things, settle what the record will say, and refuse
    /// with every reason that stands against clearing it.
    pub(super) fn prepare(&self, piece: &Piece) -> Result<(Found, Record), Stop> {
        let found = self.find(piece)?;
        let mut record = self.record(piece, &found)?;
        let mut against = found.early.clone();
        let id = piece.session.as_ref().and_then(|s| text(s, "id"));
        for folder in &found.folders {
            let Some(head) = &folder.head else {
                continue;
            };
            if folder.path.is_dir()
                && let Some(change) = self.change(&folder.path, &found.folders)?
            {
                let path = folder.path.display();
                against.push(format!("{path} has a change no commit has: {change}"));
            }
            if folder.branch.is_none()
                && !record.given.contains(head)
                && !self.landed(&found, &folder.repo, head)?
                && git(
                    self.env,
                    &folder.repo,
                    &["for-each-ref", "--contains", head, "refs/heads"],
                    &[],
                )?
                .stdout
                .is_empty()
            {
                against.push(format!(
                    "{} is at {head}, which has not landed and is on no branch",
                    folder.path.display()
                ));
            }
        }
        if piece.kind == Kind::Build && record.word == Some(Word::SetDown) {
            against.push("a build is not set down: it is resumed, or given up".into());
        }
        let another = |who| who != "mayor" && Some(who) != piece.alias.as_deref();
        let giving_up = matches!(self.args.ending, Some((Word::GivenUp, _)));
        if giving_up && self.caller().is_some_and(another) {
            against.push("another's piece is given up by the Mayor or a person alone".into());
        }
        // What is withdrawn must be the piece's work, at the tip of it: a
        // Radicle patch names no branch to tell it by.
        if giving_up
            && let Some((_, id, state)) = &found.proposal
            && state["status"] == "open"
            && let Some(head) = text(state, "head")
        {
            let folders = found.folders.iter().filter_map(|f| f.head.as_ref());
            let branches = found.branches.iter();
            let branches = branches.flat_map(|b| [b.local.as_ref(), b.forge.as_ref()]);
            let delivered = found.deliveries.iter().map(|delivery| &delivery.tested);
            let mut commits = folders.chain(branches.flatten()).chain(delivered);
            if !commits.any(|commit| commit == head) {
                against.push(format!(
                    "proposal {id} is at {head}, where nothing of the piece stands"
                ));
            }
        }
        if let Some((_, id, state)) = &found.proposal
            && let Some(branch) = text(state, "branch")
            && branch != piece.slug
            && !found
                .folders
                .iter()
                .any(|f| f.branch.as_deref() == Some(branch))
            && !piece
                .record
                .iter()
                .flat_map(|r| &r.branches)
                .any(|b| b.name == branch)
        {
            against.push(format!(
                "proposal {id} is of branch {branch}, which is not the piece's"
            ));
        }
        if record.word != Some(Word::GivenUp) && !found.tasks.is_empty() {
            let open: Vec<&str> = found.tasks.iter().map(|task| &*task.0).collect();
            against.push(format!("its tasks {} are open", open.join(", ")));
        }
        if let Some(alias) = &piece.alias {
            let rig = alias.split_once('/').map(|(rig, _)| rig);
            for scope in rig.map(Some).into_iter().chain([None]) {
                for holder in [Some(alias.as_str()), id].into_iter().flatten() {
                    for bead in self.list(scope, &["--assignee", holder, "--status", UNCLOSED])? {
                        let other = text(&bead, "id").unwrap_or_default();
                        if other != piece.name {
                            against.push(format!("the hand also holds {other}"));
                        }
                    }
                }
            }
        }
        let scratch = self.scratch_of(piece);
        let mut dirs: Vec<&Path> = found.folders.iter().map(|f| f.path.as_path()).collect();
        dirs.extend(scratch.as_deref());
        against.extend(self.in_use(&dirs, id)?);
        if let Some(scratch) = &scratch {
            against.extend(self.unsaved(scratch)?);
        }
        if let Some(session) = &piece.session {
            let time = |value: &Value, key| text(value, key).and_then(|t| Utc::parse(t).ok());
            let closed = piece.bead.as_ref().and_then(|b| time(b, "closed_at"));
            if closed.is_some_and(|closed| time(session, "created_at") > Some(closed)) {
                against.push("the session under the alias is newer than the closed bead".into());
            }
            if !self.is_caller(piece) && self.args.session.as_deref() != id {
                let id = id.unwrap_or_default();
                against.push(format!(
                    "session {id} runs under the alias: pass --session {id}"
                ));
            }
        }
        if against.is_empty() {
            record.session = id.map(String::from).or(record.session);
            Ok((found, record))
        } else {
            Err(Stop::Refused(against.join("\n")))
        }
    }
}
