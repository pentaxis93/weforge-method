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

For example, a stale runbook that describes a retired prototype should not remain
an operational dependency merely because an architecture note links to it.
Reassess the architecture note, carry forward any useful rationale, and remove
obsolete citations. A runbook that still supplies the exact revision, recovery
action and conditions needed to recover a deployed system has continuing
operational use. Keep that exact evidence in an operational home until the
procedure or deployed dependency changes. Consolidating the general rationale
does not replace the actionable evidence.

Treat citation chains the same way. Follow each link far enough to learn what
claim depends on it. Preserve the exact historical source when the claim requires
that evidence; otherwise state the durable fact in its maintained home and update
or remove references that only keep an archive alive circularly.

When consolidating a compatibility record, first assess the original information
while it remains available. A test can prove that old input still works while
leaving maintainers unable to tell which consumers need it or when it can be
retired. Write and verify that supported rationale in the final documentation,
code or tests before removing its old home; material with no continuing use can
go directly. An unsupported story about how the behavior was introduced can be
removed without discarding a separately supported reason the behavior still
matters.

Documentation is part of the implementation. Add missing setup, examples,
operating procedures, design rationale and qualification alongside the source
whose use depends on them. Documentation should describe the resulting system,
not the sequence of agents, tasks and review rounds that happened to produce it.
Reconcile the current summary, unit table, plan and handoffs under the
[durable state](../../weforge-superpowers/references/durable-state.md) reference.
Keep dated review ranges, provenance, findings, checks and qualification limits
where later decisions depend on them; general rationale does not replace that
evidence. Identify later uncovered repairs separately from retained coverage.

Authorship and valid `Signed-off-by`, `Co-authored-by` and other required trailers
are lasting information. Carry them with the changes they describe. Reassess
review attestations against actual coverage; neither invent approval nor discard
valid attribution. Preserve the distinction between a passing check, an
unperformed check and an unavailable check.

Keep trailers together in one final block, without blank lines between them.
Verify with `git show -s --format='%(trailers)' COMMIT`: a credit line still
visible in the body may no longer be a [parsed Git trailer](https://git-scm.com/docs/pretty-formats).

## Complete source, checks and architecture together

Preserve binding acceptance criteria while treating implementation plans as
revisable choices. Neither excuses omissions within the selected outcome.
Inspect consumers, adjacent configuration, deployment and recovery paths,
including maintained files the original change did not touch. Repair omissions
that belong to the selected outcome. Ask the user
when the needed change alters their intent or expands the selected work.

A workaround can be appropriate, or it can reveal a mistaken constraint. Trace
the invariant before deciding. For example, preserve a renewal timer whose
external credential contract requires periodic renewal; replace a permissions
repair timer when correct ownership removes the need for recurring repair. Update
the implementation, tests, operating instructions and rationale as one change.

Tests should protect meaningful behavior, consumer contracts and consequential
constraints. Verify judgment through representative behavior and evidence from
actual use. Assertions that freeze wording or mirror one implementation provide
weak evidence when equivalent expressions or designs can fulfill the same
purpose.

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
as patches; inspect merge results relative to their parents, including conflict
resolutions. For a wholly selected parentless repository, enumerate from HEAD
without excluding the root and inspect its initial additions explicitly.

A record introduced on a merged side branch and deleted before the merge still
exists in outgoing ancestry. A final cleanup commit retains both the record's
introduction and a new account of cleanup. Edit the relevant unpublished commits
themselves. Preserve excluded or published ancestry and report any residue that
cannot be removed within authority.

Keep commit references accurate when commits move, split or disappear. Update
links and trailers to the corresponding resulting change when that relationship
still holds; otherwise express the lasting technical relationship directly. Do
not leave a reference pointing only to an abandoned backup commit or invent a
self-referential commit hash.

## Reconstruction evidence

Choose Git mechanics to suit the graph and ownership. An interactive rebase or
reconstruction in an isolated worktree or index can work; a blanket reset and
stage of a dirty checkout can silently include unrelated work. Leave unrelated
staged, unstaged and untracked work intact. An operation may need temporary
copies, but an archived original is not a prerequisite. Delete those temporaries
immediately after verifying the operation or restoring the original state after
failure, including in standalone reshape before returning.

Distinguish deliberate polish from history-only reconstruction: record the
content delta and polished tree's Git ID, then compare the reconstructed tree to
that ID. Keep necessary comparison notes in existing session or review records;
do not create a separate recovery archive. Inspect the old and new series and
run checks at boundaries whose content or dependency order changed, plus the
final head. A matching final tree cannot prove that an intermediate commit works
or contains no obsolete record.

`git range-diff OLD_BASE..OLD_HEAD NEW_BASE..NEW_HEAD` helps inspect
correspondence. It normally ignores merges; inspect them explicitly (or use
supported merge-diff options) and inspect parentless history directly. Its
heuristic matching and human-readable output are comparison evidence rather than
proof of semantic equivalence. Record old/new base/head correspondence and the
evidence supporting reuse under
[converge's coverage rules](../../converge/SKILL.md#review-the-settled-contribution).
Review uncovered substance and its interactions; changed SHAs alone do not call
for another review.

## Source basis

These projects' contribution practices inform the editing judgment; their
publication policies do not grant permission to rewrite another repository.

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
