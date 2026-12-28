//! How work is seen to have landed: the default branch holds it, the proposal
//! merged with it, or its commits are there under other numbers.

use super::*;

impl Run<'_> {
    pub(super) fn head(&self, repo: &Path) -> Result<(String, String), Stop> {
        if let Some(head) = self.heads.borrow().get(repo) {
            return Ok(head.clone());
        }
        let head = default_branch(self.env, repo)?;
        self.heads.borrow_mut().insert(repo.into(), head.clone());
        Ok(head)
    }

    fn holds(&self, repo: &Path, holder: &str, commit: &str) -> bool {
        merged::holds(self.env, repo, holder, commit)
    }

    fn on_main(&self, found: &Found, repo: &Path, commit: &str) -> Result<bool, Stop> {
        let main = self.head(repo)?.1;
        let merge = found.merge.as_ref();
        Ok(self.holds(repo, &main, commit)
            || merge.is_some_and(|merge| self.holds(repo, &merge.head, commit))
            || self.replayed(repo, &main, commit)?)
    }

    /// Whether each of `commit`'s commits is on `main` under another number:
    /// the same change to the byte, by the same author at the same second.
    fn replayed(&self, repo: &Path, main: &str, commit: &str) -> Result<bool, Stop> {
        let read = |args: &[&str]| git(self.env, repo, args, &[]).map(|out| out.stdout);
        let mine = format!("{main}..{commit}");
        // A merge holds what was settled in it, and a change to a binary file
        // has no text to compare.
        let numbers = read(&["log", "--numstat", "--format=", &mine])?;
        if !read(&["rev-list", "--merges", &mine])?.is_empty()
            || numbers.lines().any(|line| line.starts_with("-\t-\t"))
        {
            return Ok(false);
        }
        let changes = |range: &str| -> Result<Vec<String>, Stop> {
            let authors = read(&["log", "--format=%H %an %ae %at", range])?;
            let authors: HashMap<&str, &str> = authors
                .lines()
                .filter_map(|line| line.split_once(' '))
                .collect();
            // Through a pipe, so that no byte is read as text on the way.
            let script = "git log -p --no-merges --no-renames --format=medium \"$1\" \
                          | git patch-id --verbatim";
            let ids = call(self.env, repo, "sh", &argv!["-c", script, "sh", range], &[])?;
            Ok(ids
                .stdout
                .lines()
                .filter_map(|line| line.split_once(' '))
                .filter_map(|(id, commit)| Some(format!("{id} {}", authors.get(commit)?)))
                .collect())
        };
        let count = read(&["rev-list", "--count", &mine])?;
        let own = changes(&mine)?;
        let mut there = changes(&format!("{commit}..{main}"))?;
        // Each change there answers for one commit.
        let mut taken = |change| {
            let at = there.iter().position(|other| other == change);
            at.map(|at| there.swap_remove(at)).is_some()
        };
        Ok(!own.is_empty() && count.trim() == own.len().to_string() && own.iter().all(&mut taken))
    }

    /// Landed by itself, or through a delivery that landed: its source holds
    /// the commit, with no merge whose resolution a rebase would have dropped.
    pub(super) fn landed(&self, found: &Found, repo: &Path, commit: &str) -> Result<bool, Stop> {
        if self.on_main(found, repo, commit)? {
            return Ok(true);
        }
        for delivery in &found.deliveries {
            let range = format!("{}..{}", delivery.base, delivery.source);
            if self.holds(repo, &delivery.source, commit)
                && self.on_main(found, repo, &delivery.tested)?
                && git(self.env, repo, &["rev-list", "--merges", &range], &[])?
                    .stdout
                    .is_empty()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
