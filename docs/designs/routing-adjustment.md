# Routing by the judgment the work requires

Brainstorming decisions accepted on 2026-09-21. This design replaces the
decision-latitude policy in [mission routing](mission-routing.md) for the next
routing revision. The [work record](../roadmap.md#routing-adjustment--2026-09-21)
owns its status and next action. The revision is designed, not implemented.

## Purpose

Give substantive work sufficient model capability by default, while using lower
tiers for mechanical execution and focused assessment. The caller reports that
delegated work is consistently underpowered. The existing policy provides a
plausible mechanism: settling an approach can route intellectually demanding
execution to the lowest model tier. This diagnosis motivates the revision;
it is not a measured comparison of model performance.

A precise brief does not make execution mechanical. Implementing a settled plan,
finding omissions in a fixed contract, or explaining established facts can still
require substantial judgment. Route by the thinking needed to produce a good
result, starting from a general capability level and justifying departures.

## Semantic tiers

The methodology selects a semantic tier. A separate operator-owned configuration
maps that tier to a harness and model, allowing assignments from different
providers without changing the methodology. The model column records the
assignments agreed for this revision; these are not hardcoded methodology rules
or a claim that the installed configuration has already changed.

| Tier | Selection requirement | Agreed initial assignment |
|---|---|---|
| `mechanical` | Explicit transformations, direct execution, or verification with little interpretation and directly checkable results. | Codex / `gpt-5.6-luna` |
| `focused` | Routine execution with contextual adaptation, or focused review against clear requirements with limited interactions. | Codex / `gpt-5.6-terra` |
| `general` | Default for substantive implementation, ordinary diagnosis, and review requiring broader understanding or reconciliation across interacting parts. | Codex / `gpt-5.6-sol` |
| `advanced` | Design, most planning, deeper reasoning, and substantive prose authoring or editing. Review is excluded. | Codex / `gpt-6-astra` |

Start at `general`. Moving below it requires identifying why the remaining work
is mechanical, routine, or a sufficiently focused review. A detailed plan, fixed
requirements, short diff, or small scope does not by itself justify a downgrade.
When the evidence for a downgrade is unclear, retain `general`.

Move to `advanced` for design and planning that choose approaches, sequencing,
dependencies, or verification; for deeper reasoning; and for substantive prose
authoring or editing. Prose includes product copy, documentation, skill
instructions, and practice definitions. Sensitivity to meaning, structure,
emphasis, and the reader's understanding can justify this tier even when the
reasoning is straightforward. Transcribing settled decisions into a template or
applying a supplied typo correction can remain mechanical.

## Review boundary

All review stays at `general` or below, including review of designs, plans, prose,
and work authored at `advanced`. This ceiling takes precedence over the advanced
conditions. Assessing quality is review; producing a substantive revision is
authoring or editing and can qualify for `advanced`.

Use `focused` review for localized changes assessed against a clear contract,
including defect detection and relevant edge cases with limited interactions.
Use `general` review when the mission must assess interactions across components,
reconcile conflicting evidence, or judge whether a whole contribution satisfies
its purpose. A direct mechanical check can use `mechanical`. Diff size and the
author's tier do not determine the reviewer's tier.

Keep independently commissioned review distinct from authoring and repair in a
composite assignment, so advanced authoring does not move review above its
ceiling. Where other components must remain together, select sufficient capability
for the substantive component required to complete the assignment. Independently
useful mechanical work can be delegated separately.

## Effort and dispatch

Choose `low`, `medium`, `high`, or `xhigh` effort independently of the model tier.
Advanced prose work can use low or medium effort; demanding general-tier review
can use high or xhigh. Increased effort is not a reason to downgrade capability.
The brief continues to determine coverage and required verification.

The caller supplies the semantic tier, effort, and a short rationale grounded in
the assignment. The existing shared dispatch boundary resolves the operator's
harness/model mapping. Stage and worker routing retain that common boundary,
permission profiles, restrictions, and execution ownership. Unsupported
selections continue to fail explicitly, with no silent model substitution.

Renaming tiers changes the routing contract. Planning must settle schema and
migration details and preserve the meaning of historical requests and evidence;
old categories must not be silently relabeled as equivalent new categories.
The current provider choices do not require a new provider adapter or a second
configuration layer.

## Handoff and validation

Next, scope the coherent routing revision for coordinators and workers in both
supported harnesses. Carry these decisions into method guidance, runtime tier
handling, operator configuration migration, and focused qualification together.
The brainstorming endpoint does not include implementation or installation.

Acceptance should distinguish general-tier implementation despite a detailed
plan, mechanical execution, focused versus general review, advanced design and
planning, advanced prose authoring/editing at lower effort, and the review ceiling
for designs and prose. Also verify provider-independent reassignment, historical
route interpretation, and unchanged permission and ownership behavior. Structural
checks establish contract consistency; behavioral trials must inspect actual
classifications. Neither alone establishes comparative model quality or savings.
