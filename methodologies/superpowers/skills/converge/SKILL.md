---
name: converge
description: Use when the user invokes /converge, optionally naming a Radicle patch or selected local work, or asks to carry a contribution through to verified integration.
---

# Converge

Carry the selected contribution through preparation, substantive review,
publication and verified integration. Invocation authorizes this full workflow,
including merging and cleanup of safely integrated, owned work. That authority
persists across interruptions; do not ask again at publication or present a
finishing menu. Ask only for an unresolved decision the conversation and local
state cannot settle.

## Coordination

Use the project-selected Superpowers integration and the available harness. Read the companion
[orchestrate skill](../orchestrate/SKILL.md) and invoke its required Superpowers
entry point. Reuse its model preferences and runner selection for repairs and
independent review. The invoking model coordinates; check only the prerequisites
of the runner actually needed.

Compose `superpowers:requesting-code-review`,
`superpowers:receiving-code-review`,
`superpowers:verification-before-completion` and
`superpowers:finishing-a-development-branch` with the sequence below. Reuse
completed design, planning, tests and review evidence; do not restart
`/orchestrate` or its design/task-review cycle. This workflow supplies the
integration choice, review timing and cleanup boundaries for those practices.

## Establish and prepare

1. Inspect conversation, repository instructions, Git status/diffs/history,
   branch upstreams and `git worktree list --porcelain`. Establish the intended
   change, complete contribution range, target branch and its current commit,
   active session worktree, and ownership of any other branches/worktrees.
   Inspect local Radicle identity, repository and patches, including closed
   patches, before opening anything. Match an existing patch by identity and
   content, not just its title. Read [Radicle commands](references/radicle.md)
   before operating on patch state.
2. Resume from observed Git and local Radicle state. Keep a short record in the
   session's existing notes: scope, target SHA, patch/revision IDs, reviewed
   base/head, verdict and findings, checks, and owned worktrees. Reconcile it
   with actual state after interruption; missing evidence is unfinished work.
   No daemon, polling service or separate lifecycle framework is needed.
3. Invoke the companion [reshape skill](../reshape/SKILL.md), passing the
   established purpose, consumers, constraints, selected work, complete range,
   target SHA, ownership, uncommitted state, publication boundary and existing
   evidence. It owns the complete preparation of source, architecture, tests,
   documentation and coherent unpublished history; preserve published history
   by default. Complete its assessment and the repository's relevant checks
   before requesting review.

## Review the settled contribution

Give the independent reviewer the complete intended contribution and its
requirements: exact base/head and target SHA, full diff and commit series,
relevant context, and check results. Request substantive correctness and
requirement review, not merely formatting or the last commit. Existing review
is reusable when its coverage and evidence still apply.

Verify findings before acting. Apply justified repairs using the adapter, rerun
covering checks, and explain disagreements with evidence. If repairs materially
change the contribution, review the affected substance **and its interactions**
again. One well-placed review is the aim, never a cap that leaves substantive
changes unreviewed. Resolve acceptance-blocking findings before proceeding.
Architectural edits are substantive and require covering checks and review of
the changed behavior and its interactions before acceptance.

After justified repairs, use `/reshape` with the same established purpose,
constraints and selection to fold them into the appropriate unpublished commits,
repeat its complete assessment and recheck the settled contribution before
publication. Apply the equivalence and review-coverage rules below to the
resulting range; review any uncovered substance and interactions.

Metadata edits and demonstrably content-preserving history changes do not
trigger another review. For rewritten SHAs, compare old/new ranges and trees,
check that requirements and target context are unchanged, and record the
mapping and equivalence evidence. A new SHA alone is not a substantive change;
an identical final tree alone does not prove every intermediate commit or
interaction unchanged. Reuse review for proven equivalent history rewrites
under these coverage rules. If equivalence cannot be established, review what
is uncovered.

## Publish, integrate and finish

1. Only after preparation and acceptance, open a patch or update the existing
   patch for the same continuing change. Bind the review evidence to the exact
   reviewed range and resulting Radicle revision, recording reviewer provenance,
   verdict, checks and any equivalence mapping in the patch. Publishing unchanged
   reviewed content does not require another review. Read back revision and head;
   never attach acceptance to an assumed latest revision.
2. Recheck the target before integration. If it moved, assess the combined
   result and run relevant checks. Review any substantive consequences, even
   when Git reports no conflict; retain existing coverage for unchanged parts.
   Prefer fast-forward or merge integration that preserves reviewed commits
   and lets Radicle recognize the merge. Work in an owned, clean integration
   worktree or an established clean target checkout without disturbing another
   session. Do not force a target update or overwrite concurrent work.
3. Run fresh integration checks on the actual integrated target, publish that
   target to local Radicle storage, and confirm the local patch records the
   merge. If ancestry already shows integration on resumption, finish missing
   checks/publication/readback instead of merging again. A local Git merge or
   successful push alone is insufficient. Let Radicle manage background
   replication; seed availability is never a completion gate.
4. After checks and merge readback succeed, remove only owned branches and
   worktrees whose work is safely integrated. Verify ancestry and absence of
   uncommitted/untracked work before removal. Preserve the active session's
   worktree and its checked-out branch, unrelated work, and all unmerged work;
   directory naming alone does not establish ownership. Never force cleanup.

Stop on an actual unresolved decision, failed prerequisite or verification
failure. Report the concrete patch/revision, Git state, completed checks and
what is needed to resume; retain recoverable work. On success, report the patch,
integrated commit, checks and cleanup performed or intentionally preserved.
