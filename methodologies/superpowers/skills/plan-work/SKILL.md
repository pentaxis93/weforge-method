---
name: plan-work
description: Use when one implementation unit is selected and needs an actionable technical plan or a plan revised against new evidence.
---

# Plan work

**Required:** Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and the
authoritative record. Resolve the named or recorded selected unit and its
requirements, dependencies, exclusions and acceptance conditions. If selection
is missing, use [scope](../scope/SKILL.md) before detailed planning.

Preserve an active advance's context, assignment and return condition; checkpoint
planning through the policy's shared state contract. Standalone planning keeps
proportionate inline state without creating an objective run. Observe conflicts
before writing in either mode.

Compose `superpowers:writing-plans` for actionable implementation steps and
self-review, under the policy's proportionality rules. Preserve valid technical
decisions and existing plans. Do not reopen an approved design without evidence
that challenges it; clarify unresolved consequential choices now.

The plan must let an implementer understand the changed flow, files/interfaces,
ordering, consequential design decisions, failure behavior and acceptance checks.
Separate required outcomes and constraints from revisable choices by contract
role and rationale, regardless of author. Use code examples when an interface,
tricky behavior or ambiguity needs them; do not prewrite the whole
implementation or duplicate code across tasks. Keep future-unit detail in scope.

Select checks from changed behavior and concrete risks. Reuse coverage; add
regression tests where they establish behavior. A missing-module import failure
is not evidence that a regression test detects the intended defect. Justify any
new test harness, environment requirement or release matrix against the selected
outcome; suitable inspection or focused manual checks can cover reversible edits.
State unavailable checks and their consequence without claiming they passed.

Store the plan in the project's established location and link it under its stable
unit ID in the authoritative record. For a small change, a short inline plan in
that record is sufficient. Mark the planning checkpoint ready only when technical
decisions and acceptance checks are actionable; the implementation checkpoint
remains incomplete. Retain scope, decisions and authorization in the handoff.

Finish with the next action: implement the selected unit. For a standalone
handoff, name Claude `/orchestrate <unit-id>` or Codex `$orchestrate <unit-id>`;
in an advance, return to its assigned condition without invoking the coordinator
recursively. Execution can continue only within the supplied request and return
condition; do not add a choice menu or repeat an already supplied decision.
