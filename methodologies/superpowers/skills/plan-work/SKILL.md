---
name: plan-work
description: Use when one implementation unit is selected and needs an actionable technical plan or a plan revised against new evidence.
---

# Plan work

**Required:** Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and the
authoritative record. Resolve the selected unit's consumer, useful result,
demonstration, requirements, dependencies, exclusions and acceptance conditions.
If selection is missing, use [scope](../scope/SKILL.md) before detailed planning.

Preserve an active advance's context, assignment and return condition; checkpoint
planning through the policy's shared state contract. Standalone planning keeps
proportionate inline state without creating an objective run. Observe conflicts
before writing in either mode.

Compose `superpowers:writing-plans` for actionable implementation steps and
self-review, under the policy's proportionality rules. Preserve valid technical
decisions and existing plans. Do not reopen an approved design without evidence
that challenges it; clarify unresolved consequential choices now.

If planning exposes an additional independently useful outcome, an invalidated
prerequisite or disproportionate expansion, apply [scope's boundary rules](../scope/SKILL.md)
within this planning step. Revise the selected boundary, dependencies and affected
plan together before implementing added work; preserve accepted intent, stable
IDs, rationale and valid evidence.
Keep independent outcomes deferred and necessary coupled changes together. Routine
local design choices proceed in the plan. Save a specific decision for the decision
participant only when a revision would change accepted intent, a binding constraint's
contract role or rationale, or exceed authority. For a binding interface, preserving
its signature while changing semantics or adding hidden channels changes the
contract and requires that decision; stop dependent work until resolved. Rescoping
does not widen the return condition.

The plan must let an implementer understand the changed flow, files/interfaces,
ordering, consequential design decisions, failure behavior and acceptance checks.
Separate required outcomes and constraints from revisable choices by contract
role and rationale, regardless of author. Examples resolve specific ambiguities;
upstream full implementation code, duplicated code and mandatory code blocks are
overridden. Do not prewrite the implementation. Keep future-unit detail in scope.
Consider a materially simpler sufficient approach before settling the plan.
Remove unnecessary abstractions, machinery and verification even when they fit
the selected scope; retain complexity only for a concrete requirement or risk.

Commission [assessment](../weforge-superpowers/references/assessment.md) of a
consequential approach before settling it; do not rely on the planner's own
favorable judgment. Record in the plan which assessment boundaries apply and why.
Use [work preparation](../weforge-superpowers/references/preparation.md) for
delegated discovery and to detail assignments whose dependencies already exist;
leave later assignments to be prepared against current source during
implementation. When delegation is used, classify the actual prepared mission's
remaining decision latitude and reasoning effort independently; planning or
implementation roles do not supply a route default.

Validate planning claims by inspecting source and running existing checks. A minimal
throwaway experiment is justified only to settle a specific unresolved technical
question the plan cannot otherwise answer. Drafting or running the planned
implementation or its new tests, including in a scratch copy, is implementation
and waits for the implementation stage within the supplied endpoint. Preparation
during planning gathers context and exposes decisions under the same boundary.

Select checks from changed behavior and concrete risks. Reuse
coverage; add regression tests where they establish behavior. A missing-module import
failure is not evidence that a regression test detects the intended defect. Justify any
new test harness, environment requirement or release matrix against the selected
outcome; suitable inspection or focused manual checks can cover reversible edits.
State unavailable checks and their consequence without claiming they passed.

Store the plan in the project's established location and link it under its stable
unit ID in the authoritative record. For a small change, a short inline plan in
that record is sufficient. Mark planning ready only when selection and plan agree,
prerequisites are supported, decisions and acceptance checks are actionable, and
implementation and verification contain no unjustified complexity;
implementation remains incomplete. Retain scope, decisions and authority in handoff.

Finish with the next action: resolve a blocker or implement the ready unit. For
a ready standalone handoff, name Claude `/orchestrate <unit-id>` or Codex
`$orchestrate <unit-id>`; in an advance, return to its assigned condition without
invoking the coordinator recursively. Execution can continue only within the
supplied request and return condition; do not add a choice menu or repeat an
already supplied decision.
