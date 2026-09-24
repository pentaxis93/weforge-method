---
name: orchestrate
description: Use when the caller invokes orchestrate for selected work, or requests development with Superpowers and configured delegation.
---

# Orchestrate

Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and project instructions.
`/orchestrate <work>` (Claude) or `$orchestrate <work>` (Codex) accepts a description,
issue, patch or existing ID and carries that work through verified shipping unless
the request sets an earlier endpoint, such as "verified implementation, no
publication". The invoking session coordinates; the caller chose its model.
There is no detached continuation or automatic restart. Ambiguity does not grant
broader authority.

## Carry the work to its endpoint

Establish the requested result and how it serves the product in its own craft's
terms, then the constraints, settled decisions, endpoint and delivery target.
Put effort where the product's value lies. Inspect relevant source, Git,
discussion, results and target state; use existing plans where helpful, without
making their presence a prerequisite for implementation. After interruption,
resume from these facts and verify uncertain effects before repeating them.

Use the practice needed by the work: upstream brainstorming for unresolved
intent, [scope](../scope/SKILL.md) for broad or oversized work,
[plan-work](../plan-work/SKILL.md) for consequential technical choices or ordering,
implementation for understood work, [converge](../converge/SKILL.md) for review and
integration, and [ship](../ship/SKILL.md) for delivery. These are available tools,
not a required sequence. A small settled change can proceed directly to editing
and focused verification. A consequential interface change still needs design
and compatibility scrutiny.

Perform or delegate useful work, inspect the result and continue within the
endpoint. An ordinary worker return or completed practice does not end the
assignment. Stop dependent actions for an unresolved required decision, concrete
blocker or caller stop; finish independent authorized work. Make routine,
reversible branch/worktree and implementation choices within authority. Ask only
for decisions the request and evidence cannot settle, without a ledger entry or
new approval for settled choices. Report actual progress and consequential
uncertainty; keep implementation, integration and shipment distinct.

Shipping uses the project's established target and procedure. The orchestrate
request authorizes delivery there unless it states an earlier endpoint. Resolve
missing target or authority before its dependent action. A commit or local check
is insufficient: verify the delivered result at the target.

## Implement and assess

Keep required outcomes and binding constraints separate from revisable design
choices in implementation and review. Apply the relevant upstream execution
practice under the policy's adaptations. Use [preparation](../weforge-superpowers/references/preparation.md)
when assembling context helps delegation. Work directly when that is useful;
no written exemption is needed. Inspect returned source and evidence rather than
accepting a worker's completion claim alone.

Use the shared [assessment criteria](../weforge-superpowers/references/assessment.md)
to judge first whether the work makes the product better at its purpose, then
the engineering that supports it. Commission additional assessment for a concrete
question or material risk, not at automatic boundaries. Verify findings before
repairs and reassess material repairs. Use converge for independent acceptance
review and integration within the requested endpoint. Establish an earlier endpoint's result with the review
and verification it needs.

Apply the policy's [verification rules](../weforge-superpowers/SKILL.md#verification).
Finish necessary authorized repairs, checks, documentation and commits.

## Revisit mechanisms when evidence warrants it

An approved approach remains revisable within required outcomes and constraints.
When implementation reveals failed assumptions, recurring repairs, duplicated
protections or awkward dependencies, examine their cause before adding machinery.
Consider a materially simpler sufficient approach. If the outcome or dependency
boundary changes, apply [plan-work's guidance](../plan-work/SKILL.md) before adding
work. Keep independent product outcomes deferred.

Trace consequential constraints to their contract role and rationale, regardless
of author. Preserve binding interfaces, including their semantics. Revise
unsupported choices within authority, update affected explanation, briefs, source
and checks, and communicate material changes. Ask about changed intent or authority;
routine local choices need no restart. Keep complexity whose concrete justification
survives scrutiny. Workers should report evidence that challenges current choices.

## Delegation and environment

For every delegated assignment follow the [delegation reference](../weforge-superpowers/references/routing.md):
read [`routing.toml`](routing.toml), then the catalog it names. Use the catalog
descriptions and development selection guidance to classify required judgment.
Use fixed effort unchanged when configured and otherwise choose effort separately.
Missing or invalid configuration and unavailable settings stop the launch; report
them without substitution. Explain the choice in the brief. Use a native subagent
only if it honors the exact harness, model and effort;
otherwise use the configured command. Before launch, check that each brief's
proportions match what the product is for. Provide craft context, local discretion,
escalation conditions and absolute paths for required skills. Delegate for the
assignment's benefit.

Reuse an existing suitable worktree. Otherwise create a branch or worktree when
needed within the request's setup authority, respecting project preferences and
concurrent work. Consult project instructions for host access and operational
limits. [Reshape](../reshape/SKILL.md) prepares selected work into a coherent
contribution; converge composes it.
