---
name: orchestrate
description: Use when the caller invokes orchestrate for selected-unit implementation or explicitly requests a bounded objective advance with --once, or requests development with Superpowers and configured worker routing.
---

# Orchestrate

**Required:** Read [weforge-superpowers](../weforge-superpowers/SKILL.md), the
authoritative record and, for an objective advance, its shared
[advance state contract](../weforge-superpowers/references/advance-state.md).
Reuse accepted intent, valid plans, decisions and evidence within the supplied
request and applicable restrictions. The invoking model remains the controller.

## Select the mode

- `/orchestrate --once [unit-id]` (Claude) or `$orchestrate --once [unit-id]`
  (Codex) explicitly requests one bounded objective advance. The optional stable
  unit ID constrains selection; otherwise use the owning record. These are skill
  arguments, not an executable or CLI parser.
- `/orchestrate <unit-id>` or `$orchestrate <unit-id>` requests selected-unit
  implementation. Bare orchestrate retains the supplied development request's
  scope; ambiguity never grants objective-wide authority.

Direct implementation uses the path below. Composed practices inherit the active
assignment, context and authority, then return to its condition. A handoff names
the next action; it does not recursively invoke this coordinator.

Ordinary direct implementation and explicit `--once` do not auto-start Run
merely because its executable is installed. Observe the
[runtime ownership rules](../weforge-superpowers/references/runtime.md): active
or unresolved owners cannot be bypassed. Under a supplied managed stage, adopt
its identities, assignment and return condition. A Run implementation stage may
invoke `orchestrate UNIT`; it must not use generic `--once` to reselect workflow.
Without runtime participation, `--once` remains one manual sequential invocation
with method-generated IDs and a prose return.

## Advance once

1. Discover accepted spec, supplied scope/constraints, decisions and rationale,
   requested endpoint and known target through the owning record. Apply the
   [objective context rule](../weforge-superpowers/references/advance-state.md#objective-context)
   for carry-forward, endpoint changes and the shipping default. Carry these
   inputs into the initial checkpoint with maintained links, without a separate
   approval certificate. Save a question for unsettled intent or target before
   dependent work; independent authorized development may proceed.
2. Apply the shared contract's bounded conflict observations and reconcile actual
   source, Git, review, checks, integration and target readback. Inspect uncertain
   effects before retrying. A stale checkpoint or unavailable global status alone
   does not prove a conflict. Use recovery when an interrupted attempt or result
   cannot yet be interpreted reliably.
3. Select one useful advance from dependencies, priorities and uncertainty:
   scope for missing or oversized outcomes; plan-work for unsettled technical
   choices; implementation for an actionable plan; reshape or review/converge
   for contribution readiness and integration; ship for an authorized ready
   release; recovery for uncertain effects. Keep selected-unit exclusions.
   Combine practices for a small settled change when useful; available future
   work does not justify traversing the whole objective.
4. Prepare the selected practice's inputs under the shared
   [assignment bounds](../weforge-superpowers/references/advance-state.md#assignments).
   Record a fresh invocation ID, selected unit, intended advance, scope/exclusions
   and return condition using the shared checkpoint phase rules. Under a supplied
   runtime, adopt the runner-issued run and invocation IDs from the prepared
   invocation instead of generating one. Planning and
   recovery need no fictitious implementation plan. If discovery needs a new record,
   use the policy's fallback for this initial checkpoint.
5. Coordinate the selected practices within that assignment. Use the implementation
   path below when needed; retain converge's review/repair lifecycle. Checkpoint
   consequential decisions, changes and evidence using the shared write sequence.
   Investigate challenged mechanisms under architectural feedback. Save questions
   and stop dependent work when a required decision or prerequisite is unresolved.
6. Return at the recorded condition, decision or blocker. Interpret evidence against
   the requested endpoint, keeping planned, implemented, integrated and shipped
   distinct. Read back a complete returned checkpoint before emitting its IDs,
   owning-record path, evidence and one disposition: `continue`, `await-decision`,
   `blocked` or `fulfilled`, as defined in the shared contract. A write failure
   reports the failure and last known checkpoint instead of a successful result.
   `continue` returns to the caller for explicit reinvocation; no automatic loop.
   Under a supplied runtime, submit that read-back return through the
   [runtime bridge](../weforge-superpowers/references/runtime.md#the-bridge) and
   return control to the invoking coordinator. A refused submission is
   uncertainty to reconcile, never a successful return. The runner executes
   exactly one supplied stage and never relaunches `continue` or recovery.
   Under a Run contract, `fulfilled` verifies the run endpoint; completing this
   stage alone can yield `continue` when useful authorized work remains.

## Implement a selected unit

Resolve the selected consumer, useful result, demonstration, dependencies,
exclusions and acceptance checks.
Reconcile existing source, Git and review evidence after interruption. If selection
or an actionable plan is missing, use scope or plan-work respectively. For an
authorized small change those checkpoints can be short entries in the existing
record and continue within the request or active assignment's return condition.
Honor a planning-only or earlier endpoint before implementation, applying
[plan-work's validation boundary](../plan-work/SKILL.md) to planning checks.

Implement or resume one selected unit using the applicable upstream execution
skill. Pass required outcomes and supplied constraints separately from current
design choices into worker and review briefs.

Coordinate proportionately. Apply [work preparation](../weforge-superpowers/references/preparation.md)
to reuse or prepare ready assignments, or record why direct implementation with
the unresolved judgment retained is simpler. Dispatch prepared implementation
with its local discretion and escalation conditions, then inspect the returned
source and evidence. Record which
[assessment](../weforge-superpowers/references/assessment.md) boundaries apply
and why, commission them at those points and when a consequential assumption
fails, and route specific findings as repairs. Respond to gaps, failed assumptions
and changed intent as preparation's failure table directs. Validate changed behavior and
concrete risks using the policy's proportionality rules. Preserve the authoritative
record and linked plans when upstream removes a disposable task workspace.
A worker's completion report is input to the controller's verification of the
assignment's return condition. Finish necessary authorized local repairs, checks,
documentation and commits; apply
[converge's coverage rules](../converge/SKILL.md#review-the-settled-contribution)
to independent review of changed substance and interactions, reusing valid
coverage instead of imposing fixed rounds or automatic re-review. Reconcile the
checkpoint and affected plan with commits, findings, check evidence and remaining
blockers. Name the first unfinished stage as the next action (integration uses
`/converge <unit-id>` in Claude, `$converge <unit-id>` in Codex). Continue into
converge only within existing authority and the return condition. Implementation
does not establish integration or grant delivery authority.

**REQUIRED SUB-SKILL:** Use superpowers:using-superpowers, including its
platform adaptation. Let the applicable upstream skills determine the workflow
from the supplied request and existing work under this policy. This adapter
supplies mode selection, bounded coordination and configured delegation.

If Superpowers is unavailable, report the missing dependency and use its
installation instructions for the actual harness. Do not substitute a local
methodology. Existing request instructions and authorization take precedence as
specified by Superpowers.

## Own architectural feedback

The controller owns feedback between accepted objective, selection, planning and
implementation evidence. Apply [plan-work's planning-feedback rule](../plan-work/SKILL.md)
before added work is assigned or implemented. Before commissioning implementation
or verification, challenge unnecessary machinery in the plan, worker proposal or
review finding, even within scope. Explicitly consider a materially simpler
sufficient approach. Where consequential judgment is required, the controller
commissions it from another actor as [assessment](../weforge-superpowers/references/assessment.md)
requires, rather than supplying it itself, and remains responsible for acting on
the findings within authority. Use existing briefs and findings to record
consequential choices, without a new stage or artifact. Keep the assignment and
return condition bounded. Recurring repairs, duplicated platform protections and
awkward dependencies prompt examination of their cause before more compensating
work. Successful implementation and review reports do not end that responsibility.

Trace a consequential constraint to its contract role and rationale. Design
approval authorizes a choice without making every mechanism a required outcome.
An agent may supply a binding requirement; a human may propose a revisable
mechanism. Preserve required outcomes and constraints, revise unsupported choices
within authority, update selection and affected plans, briefs, code and checks
together, and communicate material changes before relying on them. Routine local
choices need no scope restart. Save a specific decision for the decision participant
when changing accepted intent or exceeding authority. Retain complexity whose
concrete justification survives review.

This responsibility governs downstream instructions that treat specs as final
authority or successful task review as sufficient completion. Workers' briefs
must distinguish supplied constraints from current design choices and provide a
route in the existing report for evidence that challenges the latter. Use the
existing report and decision record; add no standing committee, new approval
gate or mandatory per-task architecture document.

## Delegation, runners and environment

When an upstream practice or the caller requires a delegated worker, use the
shared [configured routing interface](../weforge-superpowers/references/routing.md).
Run `weforge-run menu --json`, classify the prepared task by its remaining
decision latitude, choose effort independently, record the boundary and depth
rationale, then
run `weforge-run dispatch --request REQUEST.json`. If this practice already runs
under a prepared runtime invocation, pass that invocation with `--invocation` so
the runner retains worker ownership, stop handling and process observation. Do not
select a model separately or bypass this interface with a native or vendor
launcher for ordinary delegation in this integration.

Carry Superpowers' role, task sizing, context, review and escalation guidance in
the brief. Supply absolute context and required-skill paths plus the execution
restrictions already supplied for either possible backend. Configured harness
profiles provide permissions; each supplied restriction key and value must match
exactly or fail, without broadening or translation. For an installed Codex plugin skill, use the
`codex-worker` compatibility resolver to obtain the absolute `SKILL.md` path for
the dispatch request. The lifecycle adapters own backend-specific process and
event handling. The controller can work directly where the selected practice
permits and no delegation is needed; an assessment boundary always needs another actor.

The environment may already provide an isolated worktree; let Superpowers
detect it. Consult project instructions for host access and operational limits.
`/converge` / `$converge` supplies entry-point authority and Radicle details for
requested integration.

Use the companion [reshape skill](../reshape/SKILL.md) when selected work needs
to become a complete, coherent expression of its purpose. It assesses source,
architecture, tests, documentation and unpublished history together. It can
prepare work standalone; converge composes it under its preparation and
review-coverage rules.
