//! The removal, step by step: the forge, the folders, the branches, the
//! scratch and the convoy.

use super::*;

/// What is left, and whether a step has failed, which stops the rest.
#[derive(Default)]
struct Left {
    things: Vec<String>,
    stopped: bool,
}

impl Left {
    fn step(&mut self, what: String, act: impl FnOnce() -> Result<Option<String>, Stop>) {
        let why = match act {
            _ if self.stopped => "not reached".into(),
            act => match act() {
                Ok(None) => return,
                Ok(Some(why)) => why,
                Err(error) => {
                    self.stopped = true;
                    error.to_string()
                }
            },
        };
        self.things.push(format!("{what}: {why}"));
    }
}

impl Run<'_> {
    /// Do each step in order; what is left, with why.
    pub(super) fn carry_out(
        &self,
        piece: &Piece,
        found: &Found,
        record: &mut Record,
    ) -> Vec<String> {
        let mut left = Left::default();
        left.step("the session".into(), || {
            if let Some(id) = piece.session.as_ref().and_then(|s| text(s, "id")) {
                self.close_session(piece, record, id)?;
            }
            self.wait(piece, record)?;
            Ok(None)
        });
        if record.word == Some(Word::GivenUp)
            && let Some((repo, id, state)) = &found.proposal
            && state["status"] == "open"
        {
            left.step(format!("proposal {id}"), || {
                let why = self.withdraw(record, repo, id)?;
                // Said only once it is gone: a half done one is looked at again.
                if why.is_none() {
                    record.withdrawn = Some(id.clone());
                    self.write_again(piece, record)?;
                }
                Ok(why)
            });
        }
        let record = &*record;
        for (b, why) in &found.unseen {
            // Named, and no step that failed: the rest goes on.
            let repo = b.repo.display();
            left.things
                .push(format!("branch {} of {repo}: {why}", b.name));
        }
        for branch in &found.branches {
            let what = format!(
                "the forge's branch {} of {}",
                branch.name,
                branch.repo.display()
            );
            left.step(what, || self.settle_forge(found, record, branch));
        }
        for folder in &found.folders {
            let what = format!("folder {}", folder.path.display());
            left.step(what, || self.remove_folder(folder));
        }
        for branch in &found.branches {
            let what = format!("branch {} of {}", branch.name, branch.repo.display());
            left.step(what, || self.remove_branch(piece, found, record, branch));
        }
        for (repo, name, at) in &found.parked {
            left.step(format!("parked attempt {name}"), || {
                if !self.gone(found, record, repo, at)? {
                    let why = format!("kept at {at}, which has not landed");
                    if record.word == Some(Word::SetDown) {
                        self.keep(format!("parked attempt {name}: {why}"));
                        return Ok(None);
                    }
                    return Ok(Some(why));
                }
                git(self.env, repo, &["update-ref", "-d", name, at], &[])?;
                self.say(&format!("removed: parked attempt {name} at {at}"));
                Ok(None)
            });
        }
        if let Some(dir) = self.scratch_of(piece) {
            let what = format!("scratch {}", dir.display());
            left.step(what, || self.remove_scratch(piece, &dir));
        }
        if piece.kind == Kind::Feature {
            left.step("the publish evidence".into(), || {
                let dir = state::evidence_root(&self.city).join(&piece.slug);
                if dir.exists() {
                    if let Some(who) = self.in_use(&[&dir], None)? {
                        return Err(Stop::Failed(who));
                    }
                    fs::remove_dir_all(&dir).map_err(failed)?;
                    self.say(&format!("removed: {}", dir.display()));
                }
                Ok(None)
            });
        }
        let rig = piece.rig.as_deref();
        let open = found.tasks.iter().filter(|_| piece.kind == Kind::Build);
        for (id, holder) in open {
            left.step(format!("task {id}"), || {
                let reason = format!("Given up: {}", record.why);
                // As its holder, a worker perhaps, whom the word overrides.
                self.bd(rig, &["close", id, "--reason", &reason, "--actor", holder])?;
                self.say(&format!("closed: task {id}"));
                Ok(None)
            });
        }
        for id in &found.convoys {
            left.step(format!("convoy {id}"), || self.close_convoy(rig, id));
        }
        if let Some(alias) = &piece.alias {
            left.step("the record of the hand's kind".into(), || {
                if let Ok(table) = crate::capacity::table::load(&self.city) {
                    let dir = table.dir(&self.city);
                    crate::policy::hands::remove(&dir, alias).map_err(Stop::Failed)?;
                }
                Ok(None)
            });
        }
        left.things
    }

    /// Whether what stands at `commit` may go: it landed, or was given up.
    fn gone(
        &self,
        found: &Found,
        record: &Record,
        repo: &Path,
        commit: &str,
    ) -> Result<bool, Stop> {
        Ok(record.given.iter().any(|given| given == commit) || self.landed(found, repo, commit)?)
    }

    fn withdraw(&self, record: &Record, repo: &Path, id: &str) -> Result<Option<String>, Stop> {
        let state = forge(self.env, repo, &["state", id])?;
        let offered = record.offered.as_ref();
        let offered = offered.map(|(in_repo, of, at)| (&**in_repo, &**of, &**at));
        if offered != text(&state, "head").map(|head| (repo, id, head)) {
            return Ok(Some(
                "its head has moved, or the word was of another".into(),
            ));
        }
        forge(self.env, repo, &["delete", id])?;
        self.say(&format!("withdrawn: proposal {id}"));
        Ok(None)
    }

    /// A branch that may go is deleted from the forge at its recorded head;
    /// one that has not landed is kept there as well as here.
    fn settle_forge(
        &self,
        found: &Found,
        record: &Record,
        b: &Branch,
    ) -> Result<Option<String>, Stop> {
        let name = format!("refs/heads/{}", b.name);
        let mut head = b.forge.as_ref();
        if let Some(at) = head
            && self.gone(found, record, &b.repo, at)?
        {
            forge(self.env, &b.repo, &["delete-ref", &name, "--lease", at])?;
            self.say(&format!("removed: forge branch {} at {at}", b.name));
            head = None;
        }
        if let Some(at) = &b.local
            && head != Some(at)
            && !self.gone(found, record, &b.repo, at)?
        {
            forge(self.env, &b.repo, &["push-ref", &name])?;
            if !forge_branches(self.env, &b.repo)?.contains(&(b.name.clone(), at.clone())) {
                return Err(Stop::Failed("the forge does not show the push".into()));
            }
            self.say(&format!("pushed: branch {} at {at}", b.name));
        }
        Ok(None)
    }

    /// Looked at once more, since the session could write until it closed.
    fn remove_folder(&self, folder: &Folder) -> Result<Option<String>, Stop> {
        let path = &folder.path;
        if let Some(who) = self.in_use(&[path], None)? {
            return Err(Stop::Failed(who));
        }
        if let Some(head) = &folder.head {
            if path.is_dir() {
                if let Some(change) = self.change(path, &[])? {
                    return Err(Stop::Failed(format!("a change no commit has: {change}")));
                }
                if commit_at(self.env, path, "HEAD")?.as_ref() != Some(head) {
                    return Err(Stop::Failed("its commit has moved".into()));
                }
            }
            let remove = argv!["worktree", "remove", "--force", "--force", path];
            git(self.env, &folder.repo, &remove, &[])?;
        } else if path.exists() {
            fs::remove_dir_all(path).map_err(failed)?;
        }
        self.say(&format!("removed: folder {}", path.display()));
        Ok(None)
    }

    /// The local branch, at its recorded commit and no other.
    fn remove_branch(
        &self,
        piece: &Piece,
        found: &Found,
        record: &Record,
        b: &Branch,
    ) -> Result<Option<String>, Stop> {
        for at in [&b.local, &b.forge].into_iter().flatten() {
            if self.gone(found, record, &b.repo, at)? {
                continue;
            }
            let why = format!("kept at {at}, which has not landed");
            if piece.feature_owned() || record.word == Some(Word::SetDown) {
                self.keep(format!("branch {}: {why}", b.name));
                return Ok(None);
            }
            return Ok(Some(why));
        }
        let Some(at) = &b.local else {
            return Ok(None);
        };
        let listed = list_worktrees(self.env, &b.repo)?;
        if listed.iter().any(|w| w.branch.as_deref() == Some(&b.name)) {
            return Ok(Some("another folder stands on it".into()));
        }
        let name = format!("refs/heads/{}", b.name);
        git(self.env, &b.repo, &["update-ref", "-d", &name, at], &[])?;
        self.say(&format!("removed: branch {} at {at}", b.name));
        Ok(None)
    }

    fn close_convoy(&self, rig: Option<&str>, id: &str) -> Result<Option<String>, Stop> {
        if self.gc(rig).show(id)?["status"] != "closed" {
            let mut args = vec!["convoy"];
            args.extend(rig.iter().flat_map(|rig| ["--rig", rig]));
            args.extend(["close", id]);
            self.gc(rig).call(&args)?;
            self.say(&format!("closed: convoy {id}"));
        }
        Ok(None)
    }

    /// Remove the piece's one scratch directory, unless it is another's too.
    fn remove_scratch(&self, piece: &Piece, dir: &Path) -> Result<Option<String>, Stop> {
        let suffix = format!("{HAND_PREFIX}{}", piece.slug);
        let mut keeper = piece.feature_owned().then(|| "the feature".to_string());
        for (rig, _, _) in &self.stores {
            let labelled = ["--label", &piece.slug, "--status", UNCLOSED];
            let beads = self.list(rig.as_deref(), &labelled)?;
            let mut others = beads.iter().filter_map(|bead| text(bead, "id"));
            keeper = keeper.or_else(|| others.find(|id| *id != piece.name).map(String::from));
        }
        keeper = keeper.or(self.sessions()?.iter().find_map(|session| {
            let alias = text(session, "alias")?;
            let other = alias.rsplit('/').next() == Some(&suffix);
            (other && Some(alias) != piece.alias.as_deref()).then(|| alias.to_string())
        }));
        // Another's scratch, and a feature's, is kept and is not left over.
        if let Some(keeper) = keeper {
            self.keep(format!("scratch {}: {keeper} uses it", dir.display()));
            return Ok(None);
        }
        let unsaved = || Ok::<_, Stop>(self.unsaved(dir)?.into_iter().next());
        if let Some(why) = self
            .in_use(&[dir], None)?
            .map_or_else(unsaved, |w| Ok(Some(w)))?
        {
            return Err(Stop::Failed(why));
        }
        fs::remove_dir_all(dir).map_err(failed)?;
        self.say(&format!("removed: scratch {}", dir.display()));
        Ok(None)
    }
}
