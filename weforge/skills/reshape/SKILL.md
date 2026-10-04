---
name: reshape
description: Use when the caller invokes reshape, when ship prepares an open patch for merge, or when a contribution or explicitly selected repository needs to become a finished, coherent expression of its purpose.
---

# Reshape

Bring the selected work to its fullest coherent expression of the product's
purpose. Judge completeness first in its craft's terms, then the correctness,
clarity, architecture and economy that support it. The finished source, tests,
documentation and history should explain and support the work for a reader who
knows nothing of the session that produced it.

`/weforge:reshape [selected work]` (Claude) or
`$weforge:reshape [selected work]` (Codex) prepares selected work that is not
yet integrated: local edits, commits, and rewriting its history. A whole
repository is selected only when the request says so. An open patch's commits
can be rewritten, because a new patch revision replaces them; integrated or
shared history is rewritten only when the request explicitly covers it. Reshape
ends with prepared work. Under ship it returns that work to ship, which reviews,
merges and delivers it; invoked on its own it stops there.

Read the relevant project instructions and the
[editing guidance and examples](references/editing.md). Take the selected
requirements and exclusions from the request, source, Git and the material
already at hand, building on design and planning already done. Complete coupled
omissions the selected outcome needs, keep deferred product outcomes out of it,
and retire material within the selection that no longer serves a purpose.

## Understand the purpose and selection

Establish the intended outcome, its audience and consumers, the actual
requirements and constraints, and the selected work, from the conversation,
repository instructions, maintained product material and behavior. Tell binding
requirements apart from inherited implementation choices and revisable plans by
the role each plays and the reason behind it. Keep the binding requirements; an
earlier mechanism sets no ceiling on the finished result.

Establish the complete range, the target and its current SHA, ownership,
uncommitted changes and the publication boundary from the conversation and the
actual Git and forge state. A repository without configured remotes may still be
published elsewhere, so settle the boundary before rewriting history that it
affects, and continue other preparation meanwhile. Stage only the selected work,
leaving unrelated staged, unstaged and untracked changes as they are.

Some operations need temporary copies, such as a backup ref or a bundle. Delete
them once the operation is verified, or once the original state is restored
after a failure, and in any case before reshape returns. Git's own history and
reflogs record the rewrite, and ordinary comparisons in review explain it. Keep
an archive only when the caller asks for one.

## Assess the complete work

Read the implementation, architecture, tests, documentation and relevant history
together, with the deployment and lifecycle around them. Trace behavior through
its consumers and operational paths. Look beyond the files already touched: when
the selected work needs a repair in another maintained file to be complete, make
it.

Judge the result first by its completeness against its purpose, then by the
correctness, clarity, architecture and economy that support it. Add, remove,
rewrite or restructure source and documentation where that improves the selected
work, and resolve routine in-scope improvements, checks, documentation and
commits before returning. A change to the intended outcome, or an expansion of
scope, is reported rather than made, while independent preparation continues.

Inspect responsibility boundaries, state ownership, dependencies and failure
recovery across the whole selected work. A timer that keeps repairing
permissions, cleanup that compensates for incorrect ownership, polling around
native lifecycle support, duplicated protections, extra identities or stores, and
operations that cannot change independently can each reveal a mistaken
constraint. Trace each consequential mechanism to the invariant it preserves and
the source of that requirement. Keep mechanisms an actual constraint justifies;
improve or remove those that only compensate for a weaker design. Passing tests
and conformance to an earlier plan leave this judgment open.

Resolve justified architectural omissions and improvements before constructing
history, updating source, rationale and checks together. Findings that would
change the intended outcome, and any left unresolved, return with the prepared
work.

## Complete the maintained explanation

Where the selected work includes consequential documentation, invoke
[weforge:documentation](../documentation/SKILL.md) with the selected material,
the reader or maintainer tasks, the changes allowed, the technical sources and
what you need back, in ordinary language. `/weforge:documentation` (Claude) or
`$weforge:documentation` (Codex) improves the selection, and `improve` says so
explicitly; `assess`, or a request for findings only, returns findings without
edits. Always give it a target, so its default target never widens reshape's
selection. Judge whether the explanation helps readers see why the work matters,
reason about the system and accomplish their tasks; accuracy is necessary but
not enough. Reshape remains responsible for resolving or reporting each
consequential finding it returns. When the documentation skill is unavailable,
say so and apply reshape's own judgment to the explanation.

Write for the users and maintainers of the finished system. Regenerate each
affected prose section as a whole, stating the current design directly and
positively for a reader who knows nothing of its history, with each detail given
the weight the subject deserves. Supply explanations, usage, operating
instructions and qualification limits where readers need them.

Examples, fixtures, test data and documentation carry the product's culture and
standard of work; judge their substance in its craft's terms. Tests protect
useful behavior and real risks and accept equivalent wording and
implementations.

Carry lasting explanations, supported rationale and consequential evidence into
their maintained homes, with limits beside the claims they qualify. Delete the
selected work's temporary notes and check output. A methodology's ignored
working directories, such as `.superpowers/`, stay out of history. Keep
maintained operational material whose current use depends on exact evidence,
and remove obsolete material and its references within scope.

A methodology's change-specific working files, such as Superpowers' specs and
plans under `docs/superpowers/`, design or execute one change and never reach
the target branch; the project's instructions name them. A maintained
specification, such as a protocol specification, an API contract or a schema,
is reference documentation and stays. Inspect each working file the selected
work adds, whether or not anything links to it, and carry what lasts before
removing it:

- a decision that meets the project's test for an architecture decision record
  goes into a new or revised ADR, with its reasoning;
- a contract or exact behavior in effect goes into reference documentation;
- a procedure someone will follow goes into a guide;
- rationale a reader of the finished work needs goes into the documentation, or
  into the ADR whose decision it supports.

Work the files describe that the selected work does not contain is a scope
question; preserve the decisions already made and make none. A requirement
within the agreed scope that is unmet blocks completion: report it, since it
holds until it is implemented or the caller removes it from scope. Work the
files defer, or that the caller has agreed to defer, becomes an issue, opened or
reused as [weforge:radicle](../radicle/SKILL.md) describes. Work rejected or
superseded during the change needs nothing.

Rewrite only once a published revision holds the working files exactly as you
assessed them. Under ship, the patch description's `Working files:` record
names it. Invoked on your own, compare each file's blob ID at the head of the
patch's latest revision with its blob ID at the head you start from, and report
the revision that matches; when none does, report that and leave the files in
history. Once a revision holds them, remove the files from every commit that
holds them, merge commits included. Working files already on the target branch
lie outside the selection.

Keep genuine authorship, required attribution and valid trailers. Reassess review
attestations against what they actually covered, and keep a passing check, a
check not run and a check that could not run distinct.

## Construct coherent commits

Choose commit boundaries by independently understandable changes and their
dependencies. Fold corrections, tests and documentation into the changes whose
purpose they complete, and split independent work where that helps a reader.
Write each message from the resulting patch, following the repository's
conventions.

Inspect subjects, bodies, trailers, diffs and intermediate trees across the whole
outgoing history, including relevant merge ancestry and a parentless root.
Cleanup and explanation reach the commits where material was introduced; a clean
head or a final deletion commit leaves that material in history. Keep references
to rewritten commits meaningful and valid. Leave excluded or published ancestry
as it is, and report residue that lies outside the selection.

## Verify the settled result

Account for deliberate content edits and identify the polished final tree before
reconstructing history, then verify that the reconstruction preserves it. Compare
the old and new ranges and inspect every resulting commit, its parsed trailers
and its intermediate tree. Run the project's checks on the final tree, and on
intermediate commits where their behavior matters. `git range-diff` supplies
comparison evidence.

The work is finished when it fulfills its purpose with no known material
omission, incoherence or unjustified residue. Support that judgment with the
scope inspected, the concrete findings and what became of them, the trade-offs
kept, qualification limits and the relevant verification. Report the resulting
range and its meaningful boundaries, any unresolved findings or assessment
limits, that unrelated work is intact and that temporary copies are gone. When
reshape removed working files, report each one's path and disposition (where
its lasting content went, already covered and where, or obsolete), any unmet
requirement and any issue opened or reused, and the revision that holds them.
When run again on settled work with the same purpose, constraints and evidence,
reshape makes no further edits.

Report whether the patch's change differs from the change before reshape, with
the changed substance, its interactions, relevant comparisons and limits. The
change is its exact added and removed lines from base to head: reordering,
rewording and a clean rebase leave it the same, and conflict resolution is new
content. Ship uses this to decide whether the change needs review.
