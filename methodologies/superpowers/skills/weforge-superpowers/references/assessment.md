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

## Boundaries

| Boundary | Judgment |
|---|---|
| Before commitment to a consequential approach | Challenge assumptions; separate required behavior from proposed machinery. |
| After a representative path works, before repeating it widely | Inspect actual implementation and cost while changing direction is affordable. |
| Before accepting the coherent result | Assess the whole, its interactions and accumulated design quality. |

Also commission judgment when a consequential assumption fails. These are
obligations scaled to the work, not three launches per change: combine applicable
boundaries for small focused or mechanical work and add assessment when evidence
changes. The coordinator records which boundaries apply and why, and commissions
them; their occurrence must not depend on a particular worker noticing a defect.
Commissioning means another actor makes the judgment, delegated through the
[delegation reference](routing.md). The coordinator's own inspection does not
discharge these obligations, including judgment after a consequential assumption
fails, even when it did not author or repair the result; it prepares the brief
and acts on the findings.

Classify each assessment assignment from its own prepared brief under the
delegation reference, honoring fixed effort where configured. Checking a
supplied contract and examining whether the framing itself is sound are
different assignments and can have different tiers within the review ceiling.
Assessment or reviewer status never supplies a privileged tier, model or effort,
and no stronger-model review benefit is assumed. Acceptance of a result requires
an assessor independent of
its authorship and repairs;
[converge's coverage rules](../../converge/SKILL.md#review-the-settled-contribution)
govern reuse and renewal. Approach assessment during planning or implementation
may inform that review but does not replace it for later changes.

## Findings

Return findings in the worker's ordinary response or review record, each with:

- The concrete behavioral or structural issue and the source evidence for it.
- The improvement, its rationale and the requirements it must preserve.
- Verification that would establish the repair.
- Whether it blocks acceptance, and limits of what was inspected.

State retained complexity and its justification explicitly. A finding can become
a prepared repair assignment; if the better structure remains uncertain, retain
that judgment in a commissioned assessment. Changes to accepted
outcomes or binding constraints return to the decision participant.
