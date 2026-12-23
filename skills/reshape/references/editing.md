# Editing selected work into its finished form

## Find the maintained explanation

Start from purpose and readers rather than file categories. A future user or
maintainer should be able to understand the behavior, operate it, verify its
claims and change it safely from the maintained source.

| Material found during reshape | Finished form |
|---|---|
| “Review round three added the authorization recheck.” | “Recheck authorization after lookup because access may be revoked during lookup.” |
| “The worker repaired its test after the handoff.” | A regression test that exercises revocation during lookup, with the invariant named in maintained code or documentation. |
| “This sandbox session could not reach the production backend.” | “Production-backend integration remains unverified; the fixture checks cover local behavior.” |
| A prototype note contains the only explanation of a compatibility constraint. | Put the supported compatibility contract in user documentation and the implementation reason next to the code that enforces it. |

For example, a runbook for a retired prototype has no operational use left, even
if an architecture note still links to it. A runbook that still supplies the
exact revision, recovery action and conditions needed to recover a deployed
system keeps its place, and that exact evidence, until the procedure or the
deployed dependency changes.

Being cited is no reason by itself to keep material: remove obsolete process
material within scope together with the references to it. Keep an exact
historical source when a consequential current claim depends on it.

Keep trailers together in one final block, without blank lines between them.
Verify with `git show -s --format='%(trailers)' COMMIT`: a credit line still
visible in the body may no longer be a [parsed Git trailer](https://git-scm.com/docs/pretty-formats).

## Commit boundaries and reach

For an authorization change, its later race fix, a repaired regression test and
an independent label helper, a useful series is a working authorization change
with its regression coverage, followed by the label helper with its own tests.
Each message explains that patch's reason and resulting behavior. A separate
“address review” commit leaves the explanation unfinished. An add-then-undo
experiment with no lasting contribution can disappear entirely.

Walk the selected graph, not just first-parent history or the net diff. For a
known base, `git rev-list --reverse --topo-order BASE..HEAD` enumerates outgoing
commits, including merged side ancestry. Inspect full messages and trees as well
as patches, and inspect merge results relative to their parents, including
conflict resolutions. For a wholly selected parentless repository, enumerate from
HEAD without excluding the root and inspect its initial additions explicitly.

## Reconstruction evidence

Choose Git mechanics to suit the graph and ownership. An interactive rebase, or a
reconstruction in an isolated worktree or index, can work; a blanket reset and
stage of a dirty checkout can silently include unrelated work.

`git range-diff OLD_BASE..OLD_HEAD NEW_BASE..NEW_HEAD` helps inspect
correspondence. It normally ignores merges, so inspect merges explicitly (or use
its merge-diff options) and inspect parentless history directly. Its heuristic
matching and human-readable output are comparison evidence, not proof of
semantic equivalence.
