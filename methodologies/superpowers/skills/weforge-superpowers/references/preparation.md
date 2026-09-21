# Work preparation

Shared practice for turning a settled outcome into assignments a delegated
worker can execute with the judgment the remaining choices require.
[Plan-work](../../plan-work/SKILL.md) and
[orchestrate](../../orchestrate/SKILL.md) compose it; it is not a command,
stage or mandatory per-task launch. Preparation reduces uncertainty; it does not
settle consequential design or prewrite the implementation.

## Decide whether to prepare

Prepare when discovery and context assembly usefully settle decisions before
dispatch, and the remaining work is mainly ordinary local choices.

- **Already ready:** a small, directly checkable mechanical change or focused
  localized task whose brief and source references already meet the conditions
  below. Reuse them and dispatch directly; a settled substantive plan remains
  `general` unless its remaining judgment truly fits a lower tier.
- **Direct implementation with unresolved judgment:** novel or tightly coupled
  work where preparation would cost more than implementation, or where the
  approach is still being discovered. Record the reason; independent acceptance
  still applies.
- **Unsettled consequential choice:** obtain judgment through
  [assessment](assessment.md) or planning first. Preparation exposes the question;
  it never invents an answer to produce a complete-looking brief.

Resolve shared uncertainty once. A settled interface or verified representative
implementation can make several later assignments routine. Detail an assignment
against current source when its dependencies exist, not all downstream work in
advance. Batch closely related work that shares context; do not fragment a
coherent change only to shrink assignments.

## Ready assignment

An assignment is ready when its brief carries:

- **Outcome and acceptance:** intended behavior and the observation that proves it.
- **Supplied constraints:** binding requirements, authority and execution
  restrictions, kept separate from current design choices.
- **Consequential decisions:** settled interfaces, failure behavior and their
  rationale, so their meaning survives local choices.
- **Context guide:** relevant files and symbols with why they matter, consumers,
  representative conventions, dependencies and verification commands, tied to the
  observed revision or working-tree state. Mark facts, inferences and unknowns.
- **Discretion and escalation:** which choices are the worker's, and which
  discoveries invalidate the assignment and must be reported instead of absorbed.

These are information requirements, not a schema or new file. Keep them in the
existing plan, record or dispatch brief; link maintained detail rather than
copying it. Pass this reference and applicable skill paths through the dispatch
request's `context_files` and `required_skills`. The guide directs exploration
without restricting repository access beyond supplied permissions.

A coordinator checks that the information is present and current. A completed
brief establishes neither the soundness of its approach nor readiness of work
whose consequential choices were never assessed.

## Discovery assignments

Delegate high-volume reading as questions to answer: where a behavior lives, its
consumers, conventions, checks and conflicting patterns. Discovery returns
observations with source locations, labeled inferences and unresolved contracts.
It does not settle conflicts silently or edit source. Whoever consumes the
resulting map must inspect the critical evidence its decision needs; discovery
does not prescribe that mission's tier, effort or model.

## Results and failures

A preparer or discovery worker returns, in its ordinary dispatch response, either
a ready brief or the precise gaps, failed assumptions and dependent work. The
coordinator responds by the kind of result:

| Observation | Response |
|---|---|
| Missing or stale context | Targeted discovery; refresh affected references and brief. Do not replace the implementer over a gap in what it was given. |
| Failed consequential assumption or recurring structural repairs | Pause dependent work, commission [assessment](assessment.md), revise affected plans and briefs, invalidate affected evidence; continue independent work. |
| Changed outcome or binding constraint | Save the specific decision for the decision participant; stop dependent work. |
| Route unavailable, launch failure or served model/effort mismatch | Inspect retained evidence and possible effects under [routing failure and ownership behavior](routing.md#failure-and-ownership-behavior); do not claim substantive progress or silently pick another model or effort. |

Distinguish missing context, a flawed approach and insufficient worker capability.
Avoid blind retry and wholesale takeover of settled work.

Preparation changes routing evidence when it changes the work that needs judgment.
Classify the resulting brief afresh by required judgment and choose effort
separately. Do not carry an implementer, discoverer or preparer default tier into
the new mission; retain the rationale when a boundary remains ambiguous.

Record durable decisions, rationale and conditions for reconsideration in the
owning record or plan so later assignments and fresh contexts reuse them without
the whole conversation.
