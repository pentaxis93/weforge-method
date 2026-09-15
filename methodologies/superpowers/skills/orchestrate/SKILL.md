---
name: orchestrate
description: Use when the user invokes /orchestrate or requests development with Superpowers and the operator's model preferences.
---

# Orchestrate

**Required:** Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and the
authoritative record before acting. Resolve the named or recorded selected unit,
its outcome, dependencies, exclusions and acceptance checks. Reconcile existing
source, Git and review evidence after interruption; do not rerun completed work.
If selection or an actionable plan is missing, use scope or plan-work respectively.
For an already authorized small change, those checkpoints can be short entries
in the existing record and continue within this invocation.

Implement or resume one selected unit using the applicable upstream execution
skill. Pass selected requirements and user constraints separately from current
design choices into worker and review briefs. Validate changed behavior and
concrete risks using the policy's proportionality rules. Preserve the authoritative
record and linked plans when upstream removes a disposable task workspace.
Record implementation commits, check evidence, remaining blockers and the next
command (`/converge <unit-id>` in Claude, `$converge <unit-id>` in Codex).
Implementation completion does not mean integration or delivery. Continue into
converge only when already authorized; do not infer ship authorization.

**REQUIRED SUB-SKILL:** Use superpowers:using-superpowers, including its
platform adaptation. Let the applicable upstream skills determine the workflow
from the user's request and existing work. This adapter supplies model
preferences, runners and the selected-unit implementation checkpoint. The invoking model remains the controller.

If Superpowers is unavailable, report the missing dependency and use its
installation instructions for the actual harness. Do not substitute a local
methodology. Existing user instructions and authorization take precedence as
specified by Superpowers.

## Own architectural feedback

The controller owns the feedback between user objective, requirements, design,
and implementation evidence. Disproportionate workarounds, recurring repair,
duplicated platform protections, and awkward dependencies prompt examination
of the requirement causing them before more compensating work is commissioned.
Successful implementation and review reports do not end that responsibility.

Trace a consequential constraint to its source. Approval of an agent-proposed
design authorizes the current choice; it does not turn that choice into a user
requirement unless the user states it as an outcome or constraint. Preserve
actual user requirements, revise agent-derived choices within authorized scope,
update affected plans, briefs, code, and checks together, and communicate
material changes before relying on them. Ask when changing the user's intent
requires a decision. Retain a requirement when its concrete justification
survives review.

This responsibility governs downstream instructions that treat specs as final
authority or successful task review as sufficient completion. Workers' briefs
must distinguish user constraints from current design choices and provide a
route in the existing report for evidence that challenges the latter. Use the
existing report and decision record; add no standing committee, new approval
gate or mandatory per-task architecture document.

## Model preferences

Apply these preferences when an upstream skill or the user calls for delegation;
they do not require additional dispatches. Use Superpowers' role selection,
task sizing, context templates, review and escalation guidance.

| Work delegated | Preferred model | Effort |
|---|---|---|
| Demanding creative work, architecture, broad final review | Astra (`gpt-6-astra`) | high |
| Ordinary creative implementation, integration, scoped judgment and review | Sol (`gpt-5.6-sol`) | high |
| Fully specified mechanical transformations with no unresolved creative decisions | Terra (`gpt-5.6-terra`) | medium |

These are documented defaults, overridable by user or project instructions, not claims about the controller's identity or
benchmark rankings. Creative delegation uses Astra or Sol; judgment and review
use Astra or Sol. Check the runner's current model allowlist before dispatch;
report an unavailable preferred model rather than silently substituting another.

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
`/converge` supplies the entry-point authorization and Radicle details for
requested integration.

Use the companion [reshape skill](../reshape/SKILL.md) when selected work needs
to become a complete, coherent expression of its purpose. It assesses source,
architecture, tests, documentation and unpublished history together. It can
prepare work standalone; `/converge` invokes it with established context before
review and after repairs.
