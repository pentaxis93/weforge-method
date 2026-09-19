---
name: reshape
description: Use when the caller invokes reshape, when converge prepares selected work, or when a contribution or explicitly selected repository needs to become a finished, coherent expression of its purpose.
---

# Reshape

Bring the selected work to its fullest coherent expression of purpose. Judge
correctness, completeness, clarity, architecture and economy against the accepted
intent, its consumers and its real constraints. The finished source, tests,
documentation and history should explain and support the work without depending
on knowledge of the session that produced it.

`/reshape [selected work]` (Claude) or `$reshape [selected work]` (Codex)
authorizes local preparation, commits and rewriting of selected owned, unpublished
work. A whole repository is selected only when the supplied request says so.
Preserve published or shared history unless rewriting is explicitly authorized.
Standalone invocation ends with prepared work;
publication and integration belong to `/converge`.

Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and the authoritative
project record before acting. Preserve selected-unit requirements and exclusions;
complete necessary coupled omissions without bringing deferred product outcomes
into finishing. Preserve the record's decomposition, current state and discovery
when consolidating material. Detailed plans may be reshaped into a maintained
form, but upstream task-workspace cleanup must not erase durable project state.
Reconcile current summary, unit table and plan through the shared state contract,
retaining dated evidence and limits without claiming integration or shipment.
An independently selected contribution may establish these facts
through the policy's existing-record-first discovery before preparation.

When composed in an advance, preserve its context, assignment and return condition
and checkpoint preparation through the policy's shared state contract. Standalone
reshape retains its preparation boundary and proportionate state. Observe
conflicts before writing in either mode.

Reuse the caller's established scope, state and evidence. Read the companion
[orchestrate skill](../orchestrate/SKILL.md) for Superpowers composition and its
[configured routing process](../weforge-superpowers/references/routing.md); do
not restart completed design or planning. Delegate composed upstream practices
through the common menu and dispatch interface, selecting each prepared
assignment's remaining decision latitude and effort independently without a
separate model choice. Reshape, repair and review roles imply no tier. Work
directly when delegation is unnecessary, and preserve
the caller's permission authority. For substantive edits, use Superpowers testing,
debugging and review practices. Read
[editing guidance and examples](references/editing.md) when deciding where
information belongs or reconstructing history.

## Understand the purpose and selection

Establish the intended outcome, audience and consumers, actual requirements,
constraints and selected work from the conversation, repository instructions,
maintained product material and behavior. Distinguish these from inherited
implementation choices and revisable plans by contract role and rationale,
regardless of author. Preserve binding acceptance criteria; an earlier mechanism
does not set a ceiling on the finished result.

Establish the complete range, target and current target SHA, ownership,
uncommitted changes and publication boundary from the conversation and actual
Git/publication state. No configured remotes is insufficient evidence that
history is unpublished. Resolve uncertainty before rewriting affected history;
continue safe preparation where the boundary is known. Preserve unrelated
staged, unstaged and untracked work; stage only the selected work.

Ordinary editing and history reshaping do not require an archived original.
Create permanent bundles, backup refs or snapshot directories only when the
caller explicitly requests an archive. If an operation needs temporary copies,
delete them immediately after verifying success, or after restoring the original
state on failure. Standalone reshape completes this cleanup before returning;
do not defer it until integration. Preserve unrelated work throughout recovery.
Keep necessary comparison notes and rewrite mappings in existing session or
review records, without creating a separate recovery archive for each rewrite.
Leave ordinary Git history, reflogs and garbage collection unchanged; add no
retention service, expiry registry or routine aggressive pruning. Removing
accumulated backups or published patch records is a separate task.

## Assess the complete work

Read the implementation, architecture, tests, documentation and relevant history
together, including surrounding deployment and lifecycle context. Trace behavior
through its consumers and operational paths. Look beyond files already touched:
repair an in-scope omission in another maintained file when the selected work
needs that repair to be complete.

Judge the result with the shared [assessment criteria](../weforge-superpowers/references/assessment.md),
including completeness against its purpose. Reshape acts on that judgment as a
finishing practice: its repairs are authorship and still need independent
acceptance. An assessment commissioned during implementation does not start this
lifecycle. Add, remove, rewrite or restructure source and
documentation when that improves the selected work. Resolve routine in-scope
improvements, checks, documentation and authorized commits before handoff. A
planning-only assignment ends with its plan, before those implementation effects.
Save the specific decision for changed intent or expanded scope; complete
independent authorized preparation while dependent work remains unsettled.

Inspect responsibility boundaries, state ownership, dependencies and failure
recovery across the whole selected work. For example, a timer repeatedly repairing
permissions, cleanup compensating for incorrect ownership, polling around native
lifecycle support, duplicated protections, extra identities or stores, and
operations that cannot change independently can reveal a mistaken constraint. Trace each consequential
mechanism to the invariant it preserves and the source of that requirement.
Retain mechanisms justified by an actual constraint; improve or remove those
that exist only to compensate for a weaker design. Passing tests and conformance
to an earlier plan do not settle this judgment.

Resolve justified architectural omissions and improvements before history
construction, updating source, rationale and checks together. Surface decisions
that change accepted intent through orchestrate's feedback rule. Standalone reshape
reports unresolved findings; it does not grant patch acceptance.

## Complete the maintained explanation

Where selected work includes consequential documentation, invoke
[documentation](../documentation/SKILL.md)
with the selected material, reader or maintainer tasks, allowed changes, technical
sources and return condition in ordinary language. Bare `$documentation` (Codex)
or `/documentation` (Claude) improves the selection; `improve` makes that explicit.
Pass `assess` or explicit read-only prose, including “assessment mode”, when only
findings are authorized. Its omitted-target fallback must not expand reshape's
selection. Judge whether the explanation helps readers understand relevance,
reason about the system and accomplish their task; technical accuracy alone is
insufficient. Consume its editorial findings, changed explanation and
verification; reshape remains responsible for resolving or disclosing each
consequential finding and its effect on completion. If the skill is unavailable,
report that and proceed with reshape's own judgment; unavailability is never
evidence that documentation is complete. Reuse valid assessment rather than repeating
it; reshape retains its own continuing-use, consolidation and history judgments.

Write documentation for users and maintainers of the finished system. Supply
missing explanations, examples, usage, operating instructions and qualification
limits in the maintained homes where their readers will look. Improve tests so
they verify useful behavior and risks; remove scaffolding and assertions that
merely freeze prose or an abandoned implementation choice.

For every explanation, record or reference, identify its continuing use. What a
reader needs to understand, use, verify or safely change the work belongs in an
appropriate maintained home. This includes exact historical evidence when a
current claim, recovery procedure or operation still depends on the exact event
or revision. Keep material qualification limits in maintained contribution
documentation even when a final report also records them.

A citation creates a dependency to resolve. Confirm that the cited material is
still needed and that its container is the right maintained home. Before keeping
an archive solely because another record cites it, reassess the citing record and
express the lasting relationship directly where that is clearer.

Before removing or consolidating material, assess its continuing use while the
information is available. For knowledge still needed to understand, use, verify
or safely change the work, author and verify its maintained explanation,
including why a behavior, constraint or operating procedure matters; then remove
obsolete containers and references. Material with no continuing use can be
removed directly. A surviving behavior or check does not by itself preserve its
reason. Separate unsupported accounts of past events from supported current
rationale so weakness in the former does not erase the latter.

Preserve genuine authorship, required attribution and valid trailers. Reassess
review attestations against their actual coverage, and preserve the distinction
between a passing check, an unperformed check and an unavailable check.

## Construct coherent commits

Choose boundaries by independently understandable changes and their dependencies.
Fold corrections, tests and documentation into the changes whose purpose they
complete; split independent work where useful. Write each message from the
resulting patch, following repository conventions. Commit count, author count
and a linear graph are not quality targets.

Inspect subjects, bodies, trailers, diffs and intermediate trees across the
whole outgoing history, including relevant merge ancestry and a parentless root.
Cleanup and explanation must reach where material was introduced: a clean HEAD
or final deletion commit is insufficient. Keep references to rewritten commits
meaningful and valid. Preserve excluded or published ancestry, publication and
history ownership, and report residue that cannot be changed within authority.

## Verify the settled result

Account for deliberate content edits and record the polished final tree's Git ID
before history reconstruction; verify that reconstruction preserves that tree. Compare
old and new ranges, inspect every resulting commit and its parsed trailers and
intermediate tree, and run checks at changed boundaries and the final head.
`git range-diff` aids comparison; it does not establish correctness by itself.

Finish when the selected work fulfills its purpose without a known material
omission, incoherence or unjustified residue. Support that judgment with the
inspected scope, concrete findings and their disposition, retained tradeoffs,
qualification limits and relevant verification. Report the resulting range and
meaningful boundaries, and identify unresolved findings or assessment limits.
Confirm unrelated work is intact and operation temporaries are removed. With
unchanged purpose, constraints and evidence, a repeat invocation on settled work
makes no further edits.

Use [converge's review-coverage rules](../converge/SKILL.md#review-the-settled-contribution)
to assess the settled work, reusing valid coverage for metadata edits and proven
equivalent reconstruction. Standalone reshape identifies the changed substance
and interactions independent review must cover and reports them with the range,
coverage and equivalence evidence. When composed in converge, return that evidence
to its existing review lifecycle. Standalone reshape grants neither patch
acceptance nor publication.
