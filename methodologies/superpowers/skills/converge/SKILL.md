---
name: converge
description: Use when the caller invokes converge, optionally naming a Radicle patch or selected local work, or asks to carry a contribution through to verified integration.
---

# Converge

Carry the selected contribution through preparation, substantive review,
publication and verified integration unless the current supplied request sets an
earlier endpoint. A bare direct caller invocation is itself a supplied request
setting this contribution's endpoint to verified integration, including merging
and cleanup of safely integrated, owned work; record that endpoint change and its
source. Composed or loaded under a narrower request, Converge keeps the carried
endpoint and return condition; practice selection does not widen authority. Authority
persists across interruptions; do not ask again at publication or present a
finishing menu. Save a question for the decision participant only when the supplied
context and local state cannot settle a required decision. Claude uses `/converge`;
Codex uses `$converge`.

## Selected work and durable checkpoint

Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and the authoritative
record before acting. Carry the selected unit's requirements, exclusions and
acceptance checks into preparation and independent review. A direct invocation
may select an existing contribution; reconcile it with the record, creating only
the policy's fallback if no suitable record exists. Do not pull deferred product
units into preparation. Existing authorization and valid evidence carry forward.

When composed in an advance, preserve its context, assignment and return condition;
checkpoint consequential preparation, review, repair and integration through the
policy's shared state contract. Keep this practice's review/repair lifecycle.
Standalone converge retains its integration boundary and proportionate state.
Observe conflicts before writing in either mode. Reconcile current summary,
unit table and subordinate plan at checkpoints, preserving dated review coverage,
findings, checks and limits through the shared state contract.

After verified integration, update the unit's integration checkpoint with target,
commit, patch/revision or project-equivalent publication evidence and checks.
Keep implementation and delivery checkpoints distinct: merge is not shipment.
Record blockers on failure, preserving recoverable work. Next command is scope
for a subsequent unit or ship with a known target for an authorized ready release;
converge itself grants no deployment authority. Preserve the record and supporting
plans across finishing and cleanup; session review notes supplement this record.

In an advance, return the integration evidence and next action to its assigned
condition; do not restart the outer coordinator or expand the assignment.

## Coordination

Use the project-selected Superpowers integration and available harness. Read the
companion [orchestrate skill](../orchestrate/SKILL.md) for its required Superpowers
entry point. Reuse its
[configured routing process](../weforge-superpowers/references/routing.md) for
delegated repairs and independent review: select from the current menu by each
prepared assignment's remaining decision latitude, choose effort independently,
and dispatch through the common interface. Repair and reviewer roles imply no
tier or model; independent acceptance remains mandatory. Composed upstream
practices use the same path. The invoking model coordinates and may work directly
when delegation is unnecessary; supplied authority and permissions remain
controlling.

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
   For Radicle projects, inspect local identity, repository and patches, including
   closed patches, before opening anything. Match an existing patch by identity and
   content, not just its title. Read [Radicle commands](references/radicle.md)
   before operating on Radicle patch state. For another project forge, use its
   established publication and merge-readback procedure with the same reviewed
   range, authorization, target verification and ownership boundaries; the
   Radicle-specific commands below apply only to Radicle projects.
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

Before requesting any independent review, classify the delta against existing
review coverage. Reuse applicable coverage for metadata-only changes and
demonstrably content-preserving history; these do not trigger another review.
For rewritten SHAs, compare old/new ranges and per-commit trees, assess interactions,
check that requirements and target context are unchanged, and record old/new
base/head and per-commit mapping with equivalence evidence. A new SHA alone is not
a substantive change; an identical final tree alone does not prove every intermediate
commit or interaction unchanged. If equivalence cannot be established, treat that
substance or interaction as uncovered.

Request independent review only for uncovered substance and interactions, giving
the reviewer the complete intended contribution and its requirements as context:
exact base/head and target SHA, full diff and commit series, relevant context,
existing coverage and check results. Request substantive review of what is
uncovered against its requirements and the shared
[assessment criteria and findings](../weforge-superpowers/references/assessment.md),
including challenges to unnecessary implementation machinery and verification.
Assessments commissioned earlier inform this review but do not cover later
changes or replace independent acceptance. Explicitly consider a materially simpler sufficient approach before
commissioning further implementation or checks, even when proposed work fits scope.
Use the existing review brief and findings to justify retained complexity; add no
stage or artifact for this judgment.

Verify findings before acting. Apply justified repairs using the adapter, rerun
covering checks, and explain disagreements with evidence. If repairs materially
change the contribution, classify the delta again and review uncovered substance
**and its interactions**, retaining applicable coverage for unchanged parts. Review
ends when the settled contribution has covering evidence and no acceptance-blocking
finding; neither a fixed round cap nor an automatic extra round determines readiness.
Architectural edits are substantive and require covering checks and review of
the changed behavior and its interactions before acceptance.

When repairs leave preparation unfinished, use `/reshape` with the same purpose,
constraints and selection to finish source, explanation and appropriate unpublished
commits. Assess the settled contribution and run covering checks before publication.
Apply the equivalence and review-coverage rules above to the resulting range;
review any uncovered substance and interactions.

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

Complete necessary authorized local preparation, repairs, checks, documentation,
checkpoints and commits within the return condition. Missing publication or
integration authority, unresolved decisions, concrete conflicts and failed
prerequisites (including verification) stop their dependent actions; finish
independent authorized work.
Report the concrete patch/revision, Git state, completed checks and
what is needed to resume; retain recoverable work. On success, report the patch,
integrated commit, checks and cleanup performed or intentionally preserved.
