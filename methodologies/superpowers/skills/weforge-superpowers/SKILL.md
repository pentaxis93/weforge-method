---
name: weforge-superpowers
description: Use when a project selects the WeForge Superpowers integration, before methodology work including direct upstream brainstorming.
---

# WeForge Superpowers

Project instructions select this integration and require this policy before
upstream methodology skills. Compose the independently installed
`superpowers:using-superpowers`; apply these project-selected adaptations when
upstream prescriptions differ. Procedure stays in each stage's owning skill.

## 1. Stages and handoffs

Brainstorm directly with `superpowers:brainstorming`. Its broad design hands off
to [scope](../scope/SKILL.md) before detailed implementation planning. Then use
[plan-work](../plan-work/SKILL.md) → [orchestrate](../orchestrate/SKILL.md) →
[converge](../converge/SKILL.md). Repeat for subsequent useful units; use
[ship](../ship/SKILL.md) when an integrated release is ready for a delivery target.
Existing approved design, selection, plans and authorization satisfy their
stages; resume the first unfinished step instead of restarting the journey.
[Progress](../progress/SKILL.md) only reports. [Reshape](../reshape/SKILL.md) is
available independently and included in converge.

## 2. Selected scope

One unit is the implementation boundary. Carry its outcome, requirements,
dependencies, exclusions and acceptance checks into planning, worker briefs and
review. Include necessary coupled changes; keep deferred product work outside
implementation and finishing. A broad design is context, not permission to
implement every future outcome in the selected unit.

## 3. Proportionate upstream composition

Scope selects independently useful outcomes. Plan-work details only the selected
unit: consequential choices and actionable steps, with code examples where they
resolve ambiguity. This narrows upstream full-code and duplicated-code planning.
Validation targets changed behavior and concrete risks, reusing existing coverage;
new harnesses and release matrices need justification against this outcome.
Suitable inspection or focused manual checks can verify reversible changes;
there is no compulsory new-test or artificial-failure quota. Meaningful tests,
fresh evidence and substantive review remain required where behavior/risk needs
them. Orchestrate owns feedback on agent-derived architecture. Converge owns
finishing authorization and review timing. Ceremony scales; existing decisions
and authority carry forward.

## 4. Discover durable state

Each coordinated body of work has exactly one discoverable, Git-tracked source
of truth for decomposition and current state. First read project instructions,
then inspect their linked record and suitable project-native material. Reuse it.
When none exists, scope creates `docs/roadmap.md` as this integration's fallback
and identifies it in the project instructions used by both harnesses. If suitable
records conflict, reconcile their ownership rather than invent a competing one.
The record holds objective, stable unit IDs, outcomes, dependencies, stages,
blockers, supporting links and next action. Future units can need decomposition.
Cross-repository work has one owning record linking all participating changes.

## 5. Preserve state across stages

Every acting wrapper reads the authoritative record before acting and updates its
checkpoint there. Unit plans, scratch notes and worker ledgers are subordinate.
Keep the record and necessary supporting plans through upstream cleanup; they
are not disposable task workspaces. Reshape may improve their maintained form
without losing state or discovery. After interruption reconcile recorded claims
with actual source, Git, review, integration and delivery evidence before resuming.
Preserve prior decisions, authorization and valid evidence. Distinguish planned,
implemented, integrated and shipped; a passing branch test or local merge alone
does not establish the later milestones. Record blockers and the exact next action.
