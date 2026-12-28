//! Finding a piece's folders and branches: by name, by git's lock and inside
//! them.

use super::*;

/// The directory a repository's `.git` file or folder belongs to.
fn repository(dir: &Path) -> Option<PathBuf> {
    let link = dir.join(".git");
    if link.is_dir() {
        return Some(real(dir));
    }
    // `gitdir: <repository>/.git/worktrees/<name>`
    let text = fs::read_to_string(link).ok()?;
    let gitdir = Path::new(text.strip_prefix("gitdir: ")?.trim_end());
    Some(real(gitdir.parent()?.parent()?.parent()?))
}

impl Run<'_> {
    /// Where the worktrees of the store at `path` go.
    fn worktrees(&self, path: &Path) -> PathBuf {
        let city = real(path) == real(&self.city);
        real(&path.join(if city { ".gc/worktrees" } else { "worktrees" }))
    }

    /// Every repository that may hold a folder: the stores', and those that
    /// only have worktrees where the city keeps them.
    fn repositories(&self) -> Vec<PathBuf> {
        let mut repos: Vec<PathBuf> = Vec::new();
        for (_, _, path) in &self.stores {
            let kept = self.worktrees(path);
            let held = entries(&kept).filter_map(|dir| repository(&dir));
            for repo in repository(path).into_iter().chain(held) {
                if !repos.contains(&repo) {
                    repos.push(repo);
                }
            }
        }
        repos
    }

    pub(super) fn find(&self, piece: &Piece) -> Result<Found, Stop> {
        let mut found = Found::default();
        let slug = &piece.slug;
        // The lock reasons that are this piece's, and the paths its folders
        // have by name.
        let mut owners = vec![piece.name.clone()];
        let mut names: Vec<PathBuf> = Vec::new();
        let mut proposal = None;
        let worktrees = self.worktrees(&piece.repo);
        match piece.kind {
            Kind::Hand => {
                owners.extend(piece.alias.clone());
                names.push(worktrees.join(format!("{HAND_PREFIX}{slug}")));
            }
            Kind::Build => {
                proposal = self.find_build(piece, &mut found, &mut owners, &mut names)?;
            }
            Kind::Feature => {
                for child in self.list(None, &["--parent", &piece.name, "--status", UNCLOSED])? {
                    let id = text(&child, "id").unwrap_or_default();
                    found.early.push(format!("{id} is not closed"));
                }
                for (rig, _, path) in &self.stores {
                    let beads = self.list(rig.as_deref(), &["--all", "--label", slug])?;
                    if rig.is_some() && !beads.is_empty() {
                        found.repos.push(real(path));
                    }
                    for bead in beads {
                        let Some(id) = text(&bead, "id") else {
                            continue;
                        };
                        if bead["status"] != "closed" && id != piece.name {
                            found.early.push(format!("{id} is not closed"));
                        }
                        owners.push(id.to_string());
                        // A repository with no rig and no folder is named there alone.
                        let record = record_of(&bead).into_iter();
                        found
                            .recorded
                            .extend(record.flat_map(|record| record.branches));
                    }
                    let prefix = rig.as_ref().map(|rig| format!("{rig}/"));
                    let prefix = prefix.unwrap_or_default();
                    owners.push(format!("{prefix}{HAND_PREFIX}{slug}"));
                    let worktrees = self.worktrees(path);
                    names.push(worktrees.join(format!("{HAND_PREFIX}{slug}")));
                    let build = format!("weforge-build.{slug}.");
                    let part = |dir: &PathBuf| {
                        let name = dir.file_name().and_then(|name| name.to_str());
                        let part = name.and_then(|name| name.strip_prefix(&build));
                        part.is_some_and(|part| part.parse::<u32>().is_ok())
                    };
                    let files = entries(&worktrees).filter(part);
                    found
                        .folders
                        .extend(files.map(|dir| Folder::files(path, dir)));
                }
            }
        }

        let repos = self.repositories();
        let mut listed: Vec<(PathBuf, ListedWorktree)> = Vec::new();
        for repo in &repos {
            let worktrees = list_worktrees(self.env, repo)?;
            listed.extend(worktrees.into_iter().skip(1).map(|w| (repo.clone(), w)));
        }
        let mine = |worktree: &ListedWorktree| match &worktree.locked {
            Some(reason) => reason
                .strip_prefix("piece ")
                .is_some_and(|owner| owners.iter().any(|own| own == owner)),
            None => names.contains(&real(&worktree.path)),
        };
        let chosen: Vec<PathBuf> = listed
            .iter()
            .filter(|(_, worktree)| mine(worktree))
            .map(|(_, worktree)| real(&worktree.path))
            .collect();
        for (repo, worktree) in &listed {
            let path = real(&worktree.path);
            if chosen.iter().any(|folder| path.starts_with(folder)) {
                found.folders.push(Folder {
                    repo: repo.clone(),
                    path,
                    head: Some(worktree.head.clone()),
                    branch: worktree.branch.clone(),
                });
            }
        }
        // An inner folder goes before the one around it.
        found
            .folders
            .sort_by_key(|folder| std::cmp::Reverse(folder.path.components().count()));
        self.find_branches(piece, &repos, proposal, &mut found)?;
        Ok(found)
    }

    /// A build's tasks, files, convoys, deliveries and open steps; the answer
    /// is the proposal its publish recorded.
    fn find_build(
        &self,
        piece: &Piece,
        found: &mut Found,
        owners: &mut Vec<String>,
        names: &mut Vec<PathBuf>,
    ) -> Result<Option<String>, Stop> {
        let rig = piece.rig.as_deref();
        let worktrees = self.worktrees(&piece.repo);
        let part = format!("weforge.publish.part={}", piece.name);
        let mut helpers = self.list(rig, &["--all", "--metadata-field", &part])?;
        for bead in &helpers {
            if bead["issue_type"] == "convoy" {
                found.convoys.extend(text(bead, "id").map(String::from));
            } else {
                found
                    .convoys
                    .extend(meta(bead, "weforge.publish.convoy").map(String::from));
            }
        }
        helpers.retain(|bead| bead["issue_type"] != "convoy");
        found.convoys.sort();
        found.convoys.dedup();

        for task in self.list(rig, &["--all", "--parent", &piece.name])? {
            let Some(id) = text(&task, "id") else {
                continue;
            };
            if task["issue_type"] == "convoy" {
                continue;
            }
            if task["status"] != "closed" {
                // Its close is forced, past a holder and an open dependency,
                // so its own open work, which that passes too, is asked for.
                for child in self.list(rig, &["--parent", id, "--status", UNCLOSED])? {
                    let child = text(&child, "id").unwrap_or_default();
                    found
                        .early
                        .push(format!("{child} under its task {id} is not closed"));
                }
                found.tasks.push(id.to_string());
            }
            owners.push(id.to_string());
            names.push(worktrees.join(id));
            let prefix = format!("refs/weforge/parked/{id}/");
            let refs = git(
                self.env,
                &piece.repo,
                &["for-each-ref", "--format=%(objectname) %(refname)", &prefix],
                &[],
            )?;
            for (commit, name) in refs.stdout.lines().filter_map(|l| l.split_once(' ')) {
                found
                    .parked
                    .push((piece.repo.clone(), name.into(), commit.into()));
            }
        }

        let mut roots = Vec::new();
        for convoy in &found.convoys {
            let input = format!("gc.input_convoy_id={convoy}");
            roots.extend(self.list(rig, &["--all", "--metadata-field", &input])?);
        }
        let part = piece.bead.as_ref();
        if let Some(n) = part.and_then(|b| text_or_number(&b["metadata"]["weforge.plan.part"])) {
            let files = worktrees.join(format!("weforge-build.{}.{n}", piece.slug));
            if files.is_dir() {
                found.folders.push(Folder::files(&piece.repo, files));
            }
        }
        for root in roots.iter().chain(&helpers) {
            if meta(root, "gc.kind") != Some("workflow") {
                continue;
            }
            let under = format!("gc.root_bead_id={}", text(root, "id").unwrap_or_default());
            for step in self.list(rig, &["--status", UNCLOSED, "--metadata-field", &under])? {
                let kind = meta(&step, "gc.kind").unwrap_or_default();
                let at = meta(&step, "gc.step_id").unwrap_or_default();
                let machinery = ["spec", "workflow", "workflow-finalize"].contains(&kind);
                if !machinery && at != "publish" && !at.ends_with(".publish") {
                    let id = text(&step, "id").unwrap_or_default();
                    found.early.push(format!("its step {id} ({at}) is open"));
                }
            }
        }
        for helper in &helpers {
            names.extend(meta(helper, "weforge.publish.worktree").map(|p| real(Path::new(p))));
            if let (Some(source), Some(tested)) = (
                meta(helper, "weforge.publish.source_head"),
                meta(helper, "weforge.publish.tested_commit"),
            ) {
                found.deliveries.push(Delivery {
                    source: source.into(),
                    tested: tested.into(),
                });
            }
        }
        let mut proposals = helpers.iter();
        Ok(proposals.find_map(|h| text_or_number(&h["metadata"]["weforge.forge.propose.id"])))
    }

    /// The proposal, and the branches the folders are on, the slug's, the
    /// proposal's and the record's, each as it stands here and on its forge.
    fn find_branches(
        &self,
        piece: &Piece,
        repos: &[PathBuf],
        proposal: Option<String>,
        found: &mut Found,
    ) -> Result<(), Stop> {
        let record = piece.record.as_ref();
        let asked = self.args.proposal.clone().or(proposal);
        if let Some(id) = asked.or_else(|| record.and_then(|r| r.proposal.clone())) {
            let mut folders = found.folders.iter();
            let own =
                |f: &&Folder| piece.kind == Kind::Hand && f.branch.as_deref() == Some(&piece.slug);
            let held = folders.find(own);
            let repo = held.map_or(&piece.repo, |folder| &folder.repo).clone();
            match forge(self.env, &repo, &["state", &id, "--fetch"]) {
                Ok(state) => {
                    found.merge = merged::merged(&state);
                    found.proposal = Some((repo, id, state));
                }
                // The forge may no longer know one that was withdrawn.
                Err(error) if record.is_some_and(|r| r.withdrawn.as_ref() == Some(&id)) => {
                    self.say(&format!("proposal {id}: {error}"));
                }
                Err(error) => return Err(error),
            }
        }
        // Each branch with its commit here; one that is only perhaps the
        // piece's is wanted where the repository has it.
        let mut wanted: BTreeMap<(PathBuf, String), Option<String>> = BTreeMap::new();
        let mut want = |repo: &Path, name: &str, sure: bool| -> Result<(), Stop> {
            if let Entry::Vacant(slot) = wanted.entry((repo.into(), name.into())) {
                let local = commit_at(self.env, repo, &format!("refs/heads/{name}"))?;
                if sure || local.is_some() {
                    slot.insert(local);
                }
            }
            Ok(())
        };
        for folder in &found.folders {
            if let Some(branch) = &folder.branch {
                want(&folder.repo, branch, true)?;
            }
        }
        for repo in repos.iter().filter(|_| piece.kind != Kind::Build) {
            let own = piece.kind == Kind::Hand && *repo == piece.repo;
            let sure = own || found.repos.contains(repo);
            // Where a hand had nothing, the slug may be another hand's.
            if sure || piece.kind == Kind::Feature {
                want(repo, &piece.slug, sure)?;
            }
        }
        if let Some((repo, _, state)) = &found.proposal
            && let Some(branch) = text(state, "branch")
        {
            want(repo, branch, true)?;
        }
        let earlier = record.into_iter().flat_map(|record| &record.branches);
        for branch in earlier.chain(&found.recorded) {
            if branch.repo.is_dir() {
                want(&branch.repo, &branch.name, true)?;
            } else if !found
                .unseen
                .iter()
                .any(|(seen, _)| seen.repo == branch.repo && seen.name == branch.name)
            {
                found
                    .unseen
                    .push((branch.clone(), "the repository is gone"));
            }
        }
        let mut forges: HashMap<PathBuf, Vec<(String, String)>> = HashMap::new();
        for ((repo, name), local) in wanted {
            if self.head(&repo)?.0 == name {
                continue;
            }
            if !forges.contains_key(&repo) {
                forges.insert(repo.clone(), forge_branches(self.env, &repo)?);
            }
            let held = forges[&repo].iter().find(|(held, _)| *held == name);
            let forge = held.map(|(_, head)| head.clone());
            // A name that is not the slug's may have been taken for other work
            // since a piece recorded it.
            let mut was = found.recorded.iter();
            let was = was.find(|b| b.repo == repo && b.name == name && name != piece.slug);
            // A clearing's own push puts its commit where neither side had it.
            if let Some(was) = was
                && [&local, &forge]
                    .into_iter()
                    .any(|now| now.is_some() && *now != was.local && *now != was.forge)
            {
                found
                    .unseen
                    .push((was.clone(), "has moved since it was recorded"));
            } else if local.is_some() || forge.is_some() {
                found.branches.push(Branch {
                    repo,
                    name,
                    local,
                    forge,
                });
            }
        }
        Ok(())
    }
}
