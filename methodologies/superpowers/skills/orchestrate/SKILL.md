---
name: orchestrate
description: Use when the caller invokes orchestrate for selected-unit implementation or explicitly requests a bounded objective advance with --once, or requests development with Superpowers and the operator's model preferences.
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

If the checkout supplies the `weforge-run` runtime for this body, enter through
its documented
[runtime coordination](../weforge-superpowers/references/runtime.md) and adopt
the runner's identities, allowance and bounded recovery. Explicit `--once`
without runtime participation stays one manual sequential invocation with
method-generated IDs and a prose return.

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
   let the runner apply the disposition and its single bounded recovery. A
   refused submission is uncertainty to reconcile, never a successful return.
   The runner relaunches `continue` from the same request. Under a reusable
   objective request, reselect from the reconciled record each time. A fixed
   assignment already met is `fulfilled`
   ([request patterns](../weforge-superpowers/references/runtime.md#request-patterns)).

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
design choices into worker and review briefs. Validate changed behavior and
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
supplies mode selection, bounded coordination, model preferences and runners.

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
sufficient approach; use existing briefs and findings to record consequential
choices, without a new stage or artifact. Keep the assignment and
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

## Model preferences

Apply these preferences when an upstream skill or the caller calls for delegation;
they do not require additional dispatches. Use Superpowers' role selection,
task sizing, context templates, review and escalation guidance.

| Work delegated | Preferred model | Effort |
|---|---|---|
| Demanding creative work, architecture, broad final review | Astra (`gpt-6-astra`) | high |
| Ordinary creative implementation, integration, scoped judgment and review | Sol (`gpt-5.6-sol`) | high |
| Fully specified mechanical transformations with no unresolved creative decisions | Terra (`gpt-5.6-terra`) | medium |

These defaults are overridable by caller or project instructions; they are not
claims about the controller's identity or benchmark rankings. Creative delegation
uses Astra or Sol; judgment and review use Astra or Sol. Check the runner's
current model allowlist before dispatch; report an unavailable preferred model
rather than silently substituting another.

## Runners and environment

Prefer native subagent tools when they can select the requested model. Follow
the actual tool schema and upstream platform guidance; tool availability and
permissions in this session are authoritative. Native dispatch does not require
an external CLI login.

For a Claude controller needing OpenAI workers, or another harness without a
suitable native runner, **REQUIRED SUB-SKILL:** Use codex-worker. Supply the
selected model and effort, worker worktree, role/task brief, fresh output
directory and every required plugin skill. The controller can do work directly
where the selected Superpowers skill permits.

The environment may already provide an isolated worktree; let Superpowers
detect it. Consult project instructions for host access and operational limits.
`/converge` / `$converge` supplies entry-point authority and Radicle details for
requested integration.

Use the companion [reshape skill](../reshape/SKILL.md) when selected work needs
to become a complete, coherent expression of its purpose. It assesses source,
architecture, tests, documentation and unpublished history together. It can
prepare work standalone; converge composes it under its preparation and
review-coverage rules.
