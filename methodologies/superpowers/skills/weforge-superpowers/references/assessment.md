# Solution assessment

These criteria guide substantive judgment of an approach or result.
[Plan-work](../../plan-work/SKILL.md),
[orchestrate](../../orchestrate/SKILL.md), [reshape](../../reshape/SKILL.md) and
[converge](../../converge/SKILL.md) use these criteria; each keeps its own duties.
Assessment is not a finishing operation: commissioning it during implementation
does not start reshape, publication or integration, and it grants no authority.

## Question and criteria

Given the required outcome, the actual implementation or proposal and current
evidence, what is the simplest sufficient and most coherent solution now?
Specification compliance and passing checks alone cannot answer it.

Judge, in context:

- Correctness and robustness, including failure behavior and interactions.
- Clear responsibilities, interfaces and state ownership.
- Simplicity: whether a materially simpler approach meets the same outcomes.
- Consistency with project vocabulary, conventions and existing mechanisms.
- Understandability and maintainability for the next reader and change.
- Proportionality of abstractions, dependencies, tests and operational machinery.

Classify complexity as demanded by outcomes, justified by a concrete risk, or
introduced by a revisable mechanism. Retain the first two with their stated
justification; fewer lines are not automatically clearer. When assessment
identifies a materially simpler approach that preserves required outcomes and
addresses concrete risks, unnecessary complexity from a revisable mechanism blocks
acceptance until simplified or its retention is justified through assessment. The
finding names the concrete structural cost and the sufficient alternative;
stylistic preference alone does not block. Compensating machinery,
recurring repairs, growing prerequisites and abstractions built to support earlier
abstractions prompt examination of their cause; they do not prove a defect alone.

## Inputs

Give the assessor required outcomes and supplied constraints separately from
current choices and their rationale, the actual source or diff with base/head,
check evidence, relevant consumers and existing coverage. Another worker may
prepare this map, changed assumptions and candidate alternatives. The assessor
inspects critical source itself; a prepared summary, test result or worker
self-report is not its only view of reality. Give the assessor the absolute path
of this reference to read.

## When to commission assessment

Commission additional assessment to answer a concrete unresolved question or
examine a material risk. Do not schedule automatic assessment boundaries or
document which boundaries apply. Direct work needs no written exemption.
Acceptance before integration still requires review independent of authorship
and repairs, as [converge](../../converge/SKILL.md#review-the-settled-contribution)
describes. Earlier judgment can inform that review; it does not establish the
correctness of later changes.

For delegated assessment, follow the [delegation reference](routing.md).
Classify the actual assignment, honoring configured effort and the review ceiling;
a reviewer role supplies no privileged tier, model or effort.

## Findings

Return findings in the worker's ordinary response or review record, each with:

- The concrete behavioral or structural issue and the source evidence for it.
- The improvement, its rationale and the requirements it must preserve.
- Verification that would establish the repair.
- Whether it blocks acceptance, and limits of what was inspected.

Explain retained complexity when it bears on the finding. A finding can become
a prepared repair assignment; verify it against source before acting and reassess
material repairs and their interactions. Changes to accepted outcomes or binding
constraints return to the decision participant when authority cannot settle them.

Judge removed material by continuing purpose. Retiring one's own obsolete process
state needs no preservation proof, replacement document or archive. A citation
from another process record alone does not justify retaining either record.
Keep findings and supporting results in ordinary review discussion, without a
parallel coverage database or repeated summaries.
