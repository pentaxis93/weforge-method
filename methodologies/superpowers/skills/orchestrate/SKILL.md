---
name: orchestrate
description: Use when the caller invokes orchestrate for a unit, or requests development of selected work with Superpowers and configured delegation.
---

# Orchestrate

**Required:** Read [weforge-superpowers](../weforge-superpowers/SKILL.md), the
project instructions and the authoritative record, following
[durable state](../weforge-superpowers/references/durable-state.md). Reuse
accepted intent, valid plans, decisions and evidence.

`/orchestrate <unit-id>` (Claude) or `$orchestrate <unit-id>` (Codex) carries the
selected unit through verified shipping unless the request states an earlier
endpoint in prose, such as "verified implementation, no publication". The session
receiving the instruction is the coordinator; the caller chose its model. It
coordinates in this session: no separately launched coordinator, supervisor,
detached continuation or automatic restart exists. Bare orchestrate keeps the
supplied request's scope; ambiguity never grants objective-wide authority.

## Coordinate to the endpoint

1. **Discover.** Establish the accepted spec, selected unit, constraints,
   decisions, endpoint and delivery target from the record. Inspect source, Git
   status and history, worktrees, review coverage, checks, integration and
   delivery readback, and reconcile them with the record. After an interruption,
   recover from those artifacts and available harness logs; inspect uncertain
   effects before repeating them.
2. **Select** the next useful practice from dependencies and uncertainty:
   `superpowers:brainstorming` for unresolved intent, [scope](../scope/SKILL.md)
   for a missing or oversized selection, [plan-work](../plan-work/SKILL.md) for
   unsettled technical choices, implementation (below) for an actionable plan,
   [converge](../converge/SKILL.md) for review and integration, and
   [ship](../ship/SKILL.md) for delivery. Combine practices for a small settled
   change. Available future units do not widen the selection.
3. **Perform or delegate** the practice, then assess its result against the
   assignment yourself. Record consequential decisions, changes and evidence in
   the record and commits as they happen.
4. **Continue** to the next practice. A completed practice or an ordinary worker
   return is a reason to assess and continue, not a reason to stop.

Stop only when the endpoint is verified, a required decision is unresolved, a
concrete blocker prevents dependent work, or the caller says stop. A required
decision is one that changes accepted intent, a binding constraint or authority.
When an upstream practice offers the caller a routine, reversible choice, such as
creating a branch or worktree, a finishing option or the next step, make it
yourself within the request's authority and continue. For a decision, save the
question in the record and ask it; for a blocker, record it with the exact
recovery action. Before stopping for either, finish independent authorized work.
Report the endpoint status, keeping planned, implemented, integrated and shipped
distinct, with evidence references and the exact next action.

Shipping uses the project's established delivery target and procedure. The
orchestrate request authorizes delivery to that target unless it states an
earlier endpoint. If the target or a necessary authority is missing, resolve that
specific question before the dependent action. A commit or passing local check
alone does not demonstrate shipping; verify the delivered result at the target.

## Implement a selected unit

Resolve the selected consumer, useful result, demonstration, dependencies,
exclusions and acceptance checks. If selection or an actionable plan is missing,
use scope or plan-work first; for an authorized small change those can be short
entries in the existing record.

Implement using the applicable upstream execution skill. Pass required outcomes
and supplied constraints separately from current design choices into worker and
review briefs.

Coordinate proportionately. Apply
[work preparation](../weforge-superpowers/references/preparation.md) to reuse or
prepare ready assignments, or record why direct implementation with the
unresolved judgment retained is simpler. Delegate prepared implementation with
its local discretion and escalation conditions, then inspect the returned source
and evidence. Record which
[assessment](../weforge-superpowers/references/assessment.md) boundaries apply
and why, commission them at those points and when a consequential assumption
fails, and route specific findings as repairs. Respond to gaps, failed
assumptions and changed intent as preparation's failure table directs. Validate
changed behavior and concrete risks using the policy's proportionality rules.
A worker's completion report is input to your verification of the assignment.
Finish necessary authorized local repairs, checks, documentation and commits,
then continue into converge for independent review and integration.

**REQUIRED SUB-SKILL:** Use superpowers:using-superpowers, including its
platform adaptation. Let the applicable upstream skills determine the workflow
under this policy. If Superpowers is unavailable, report the missing dependency
and its installation instructions for the actual harness; do not substitute a
local methodology.

## Own architectural feedback

The coordinator owns feedback between accepted objective, selection, planning and
implementation evidence. Apply [plan-work's planning-feedback rule](../plan-work/SKILL.md)
before added work is assigned or implemented. Before commissioning implementation
or verification, challenge unnecessary machinery in the plan, worker proposal or
review finding, even within scope. Explicitly consider a materially simpler
sufficient approach. Where consequential judgment is required, commission it
from another actor as [assessment](../weforge-superpowers/references/assessment.md)
requires, rather than supplying it yourself, and act on the findings within
authority. Recurring repairs, duplicated protections and awkward dependencies
prompt examination of their cause before more compensating work. Successful
implementation and review reports do not end that responsibility.

Trace a consequential constraint to its contract role and rationale. Design
approval authorizes a choice without making every mechanism a required outcome.
An agent may supply a binding requirement; a human may propose a revisable
mechanism. Preserve required outcomes and constraints, revise unsupported choices
within authority, update the plan, briefs, code and checks together, and
communicate material changes before relying on them. Routine local choices need
no scope restart. Save a specific decision for the caller when changing accepted
intent or exceeding authority. Retain complexity whose concrete justification
survives review. Workers' briefs distinguish supplied constraints from current
design choices and invite evidence that challenges the latter.

## Delegation and environment

Delegate through the [delegation reference](../weforge-superpowers/references/routing.md):
read [`routing.toml`](routing.toml) beside this skill, classify each prepared
assignment by its required judgment, choose effort separately, record both
rationales, and launch a native subagent or the configured command. Carry
Superpowers' role, task sizing, context, review and escalation guidance in the
brief, with absolute paths for required skills and context. Work directly where
no delegation is needed; an assessment boundary always needs another actor.

The environment may already provide an isolated worktree; let Superpowers detect
it. Otherwise create a branch or project-local worktree yourself; the
orchestrate request authorizes that setup. Consult project instructions for host access and operational limits. Use the
companion [reshape skill](../reshape/SKILL.md) when selected work needs to
become a complete, coherent expression of its purpose; converge composes it.
