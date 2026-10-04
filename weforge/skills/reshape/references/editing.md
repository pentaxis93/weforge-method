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

Plans, reviews, runbooks and design records can each mix temporary narration with
information that still serves the finished work. Determine the continuing use of
the information, then put it where its readers maintain it. A file's name does
not determine its fate.

For example, a runbook for a retired prototype has no operational use left, even
if an architecture note still links to it. Reassess the architecture note, carry
forward any useful rationale, and remove the stale link. A runbook that still
supplies the exact revision, recovery action and conditions needed to recover a
deployed system keeps its operational use: keep that exact evidence in an
operational home until the procedure or the deployed dependency changes.
Consolidating the general rationale elsewhere does not replace it.

Being cited is no reason by itself to keep material: remove obsolete process
material within scope together with the references to it. Keep an exact
historical source when a consequential current claim depends on it.

When consolidating a compatibility record, assess the original information while
it is still available. A test can prove that old input still works and leave
maintainers unable to tell which consumers need it or when it can be retired.
Write and verify the supported rationale in the final documentation, code or
tests before removing its old home; material with no continuing use can go
directly. An unsupported story about how a behavior was introduced can go, while
a separately supported reason the behavior still matters stays.

Documentation is part of the implementation. Regenerate each affected section as
a whole for a reader who knows nothing of its history. State the current design
directly and positively, with each detail weighted by its importance to the
subject, and give working prose the same care. Supply setup, examples, operating
procedures, rationale and qualification alongside the source whose use depends
on them. Examples and test material express the product's culture and craft.
Keep consequential limitations where readers need them. Temporary working notes
are deleted before merge, and so are a methodology's change-specific working
files once what lasts in them has a maintained home.

Authorship and valid `Signed-off-by`, `Co-authored-by` and other required trailers
are lasting information; carry them with the changes they describe. Reassess
review attestations against what the review actually covered: add none it did
not earn, and keep valid attribution. Keep a passing check, a check not run and a
check that could not run distinct.

Keep trailers together in one final block, without blank lines between them.
Verify with `git show -s --format='%(trailers)' COMMIT`: a credit line still
visible in the body may no longer be a [parsed Git trailer](https://git-scm.com/docs/pretty-formats).

## Complete source, checks and architecture together

Keep binding requirements while treating implementation plans as revisable
choices; neither excuses omissions within the selected outcome. Inspect
consumers, adjacent configuration, deployment and recovery paths, including
maintained files the original change did not touch, and repair omissions that
belong to the selected outcome. Report, rather than make, a change that alters
the intended outcome or expands the selected work.

A workaround can be appropriate, or it can reveal a mistaken constraint. Trace
the invariant before deciding. For example, keep a renewal timer whose external
credential contract requires periodic renewal; replace a permissions repair
timer when correct ownership removes the need for recurring repair. Update the
implementation, tests, operating instructions and rationale as one change.

Tests should protect meaningful behavior, consumer contracts and consequential
constraints. Verify judgment through representative behavior and evidence from
actual use. Assertions that freeze wording or mirror one implementation are weak
evidence where equivalent expressions or designs can fulfill the same purpose.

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

A record introduced on a merged side branch and deleted before the merge still
exists in outgoing ancestry, and a final cleanup commit only adds an account of
the cleanup to it. Edit the unpublished commits that introduced the record.
Leave excluded or published ancestry as it is, and report residue outside the
selection.

Keep commit references accurate when commits move, split or disappear. Point
links and trailers at the corresponding resulting change when that relationship
still holds; otherwise state the lasting technical relationship directly. A
reference to an abandoned backup commit, or a commit hash that refers to itself,
misleads the reader.

## Reconstruction evidence

Choose Git mechanics to suit the graph and ownership. An interactive rebase, or a
reconstruction in an isolated worktree or index, can work; a blanket reset and
stage of a dirty checkout can silently include unrelated work. Leave unrelated
staged, unstaged and untracked work intact. Delete any temporary copies an
operation needs as soon as it is verified, or once the original state is restored
after a failure.

Distinguish deliberate polish from history-only reconstruction: identify the
content delta and the polished tree, then compare the reconstructed tree with it.
Explain consequential differences in ordinary review discussion. Inspect the old
and new series, including intermediate behavior and dependency order, and run the
project's checks where that behavior matters.

`git range-diff OLD_BASE..OLD_HEAD NEW_BASE..NEW_HEAD` helps inspect
correspondence. It normally ignores merges, so inspect merges explicitly (or use
its merge-diff options) and inspect parentless history directly. Its heuristic
matching and human-readable output are comparison evidence, not proof of
semantic equivalence. Ship decides on review from the patch's exact added and
removed lines: reordering, rewording and a clean rebase leave the change the
same, while edited content and conflict resolution make it new.

## Source basis

These projects' contribution practices inform the editing judgment; rewriting
another repository's history follows that repository's own rules.

- [Git's contribution guide](https://git-scm.com/docs/SubmittingPatches) expects
  early review corrections to be incorporated into replacement patches by
  editing history, with incremental corrections appropriate at later stages.
- [Linux's patch guide](https://docs.kernel.org/process/submitting-patches.html#separate-your-changes)
  recommends understandable logical changes, justified independently, with each
  intermediate patch building and running properly.
- [LLVM's commit-message policy](https://llvm.org/docs/DeveloperPolicy.html#commit-messages)
  calls for complete rationale and a final editing pass on the eventual squashed
  description as the contribution evolves during review.
- [Git's range-diff documentation](https://git-scm.com/docs/git-range-diff)
  describes patch-series comparison, default omission of merges and heuristic
  matching; it supplies comparison evidence rather than a correctness check.
