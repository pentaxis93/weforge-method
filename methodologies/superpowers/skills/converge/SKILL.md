---
name: converge
description: Use when the caller invokes converge, optionally naming a Radicle patch or selected local work, or asks to carry a contribution through to verified integration.
---

# Converge

Carry the selected contribution through preparation, substantive review,
publication and verified integration unless the request sets an earlier endpoint.
A direct invocation authorizes integration and cleanup of safely integrated,
owned work. When composed under orchestrate, return the result to its coordinator.
Keep any narrower request's endpoint; practice selection does not widen authority. Authority persists across
interruptions; do not ask again at publication or present a finishing menu.
Ask a specific question only when the supplied context and local state cannot
settle a required decision. Claude uses `/converge`; Codex uses `$converge`.

## Selected work

Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and relevant project
instructions. Establish the contribution from its description, issue, patch or
existing ID and actual source and Git state; no planning document or tracking
record is required. Carry the product's purpose, craft standard, required outcome
and exclusions into preparation and independent review.
Keep deferred product outcomes outside the selection. Apply the policy's
[verification rules](../weforge-superpowers/SKILL.md#verification) throughout;
existing authorization and applicable evidence carry forward.

Report integration from the actual target, commit, publication readback and checks.
Keep implementation, integration and delivery distinct: merge is not shipment.
Converge itself grants no deployment authority, though the orchestrate request it
serves may. On failure, explain the blocker and preserve recoverable work. Under
orchestrate, return the result and remaining work to the coordinator without
expanding the assignment. Use ordinary review discussion and existing tool results;
do not maintain a separate work or review-coverage record.

## Coordination

Use the policy's Superpowers entry point. Delegate repairs and independent review
through the [delegation reference](../weforge-superpowers/references/routing.md): select a
tier by each prepared assignment's required judgment, use fixed effort where
configured and choose effort independently otherwise. Repair and reviewer roles
imply no tier or model; independent acceptance remains mandatory. Composed upstream
practices use the same path. The invoking model coordinates and may work directly
when delegation is unnecessary; supplied authority and permissions remain
controlling.

Compose `superpowers:requesting-code-review`,
`superpowers:receiving-code-review`,
`superpowers:verification-before-completion` and
`superpowers:finishing-a-development-branch` with the sequence below. Reuse
completed design, planning, tests and review evidence; do not restart settled
design or duplicate applicable review. This workflow supplies the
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
2. Resume from observed Git and publication state, relevant discussion and
   available results. Verify uncertain effects before repeating them. Establish
   missing facts needed for the next action without reconstructing an execution
   ledger.
3. Invoke the companion [reshape skill](../reshape/SKILL.md), passing the
   established purpose, consumers, constraints, selected work, complete range,
   target SHA, ownership, uncommitted state, publication boundary and existing
   evidence. It owns the complete preparation of source, architecture, tests,
   documentation and coherent unpublished history; preserve published history
   by default. Establish its purpose verdict and applicable verification before
   requesting review.

## Review the settled contribution

Obtain independent substantive review of the actual contribution and its
interactions, using the shared [assessment criteria and findings](../weforge-superpowers/references/assessment.md).
Give the reviewer the product's purpose and craft standard, intended outcome,
requirements, exact base/head and target, full change and relevant context, plus
existing results and earlier review. The reviewer judges the substance in its
craft first, then examines correctness, compatibility and unnecessary machinery.
Acceptance evidence states the purpose verdict and its reasons beside the check
results in ordinary review discussion.

Reuse applicable review. Metadata edits or changed commit IDs alone do not call
for another round. When history changes, inspect the resulting series and target
context enough to establish whether substance or interactions changed; a matching
final tree alone does not settle intermediate behavior. Explain consequential
differences in ordinary review discussion without mandatory per-commit mappings
or a coverage ledger.

Verify findings before acting. Apply justified repairs and the policy's
verification rules; explain disagreements with evidence. Reassess material repairs
and their interactions through independent review; unchanged parts need no
duplicate round. Review ends when the product outcome is supported and all
acceptance-blocking findings are resolved, without a fixed round cap or an
automatic extra round.

If repairs leave source, explanation or unpublished commits unfinished, use
[reshape](../reshape/SKILL.md) within the same selection and constraints. Establish
acceptance of the settled contribution before publication.

## Publish, integrate and finish

1. Only after preparation and acceptance, open a patch or update the existing
   patch for the same continuing change. Bind the review evidence to the exact
   reviewed range and resulting Radicle revision, recording reviewer provenance,
   purpose and verification verdicts in the patch. Explain any changed range
   needed to connect review to published content. Publishing unchanged reviewed
   content does not require another review. Read back revision and head;
   never attach acceptance to an assumed latest revision.
2. Recheck the target before integration. If it moved, assess the combined
   result under the policy's verification rules. Review substantive consequences,
   including interactions in a conflict-free combination.
   Prefer fast-forward or merge integration that preserves reviewed commits
   and lets Radicle recognize the merge. Work in an owned, clean integration
   worktree or an established clean target checkout without disturbing another
   session. Do not force a target update or overwrite concurrent work.
3. Establish verification of the actual integrated target under the policy's
   rules, publish that target to local Radicle storage, and confirm the local
   patch records the merge. If ancestry already shows integration on resumption,
   finish outstanding verification, publication or readback. Confirm the result
   through target and merge readback. Let Radicle manage background replication.
4. After verification and merge readback succeed, remove only owned branches and
   worktrees whose work is safely integrated. Verify ancestry and absence of
   uncommitted/untracked work before removal. Preserve the active session's
   worktree and its checked-out branch, unrelated work, and all unmerged work;
   directory naming alone does not establish ownership. Never force cleanup.

Complete necessary authorized local preparation, repairs, checks, documentation,
and commits within the endpoint. Missing publication or integration authority,
unresolved decisions, concrete conflicts and failed prerequisites (including
verification) stop their dependent actions; finish independent authorized work.
Report the concrete patch/revision, Git state, completed checks and
what is needed to resume; retain recoverable work. On success, report the patch,
integrated commit, checks and cleanup performed or intentionally preserved.
