# Mission routing by decision latitude and reasoning effort

Design decisions accepted in brainstorming, 2026-09-17. Scope self-review checked
the written synthesis against those recorded decisions; no independent reader
review or model qualification is claimed. This supersedes the category design in
[model routing](model-routing.md), which is retained as historical evidence.
WM-15 implemented these decisions in source; the installed placement still runs
the superseded schema-2 contract until delivery migrates configuration and
runtime together. The [roadmap](../roadmap.md) owns implementation selection,
progress and delivery state.

## Purpose

Give a coordinator a useful semantic basis for choosing among the actual model
and reasoning-effort controls. Keep the operator responsible for model and harness
assignments as available models and subscription arrangements change.

The selection space has two independent axes: four model tiers and four effort
settings. Task kinds such as implementation, discovery, communication and review
do not define routes. No role defaults, role adjustment rules or sixteen-cell
configuration table are required.

## Model tier vocabulary

The tier names describe how much the assignment leaves for the agent to resolve:

| Tier | Assignment demand |
|---|---|
| `specified` | The approach is supplied; carry it out and check the result. |
| `established` | Choose and adapt known approaches to a concrete problem. |
| `open` | Resolve competing approaches or incomplete framing. |
| `foundational` | Establish the framing, abstractions or principles that subsequent work will use. |

The coordinator classifies the actual mission from its brief and available
context. Preparation can reduce the decisions left open and change the appropriate
tier. A settled contract does not remove the need for competent engineering.

These names replace light, medium, heavy and premium. Their rationale is semantic
usefulness to the selecting agent: ordinal numbers offer little classification
guidance, while flattering capability names invite escalation for almost any task.
Consequence is not a selection axis; predicting it is not required.

The hypothesis is that remaining decision latitude is a useful basis for choosing
model capability. This has not been qualified. The names and their boundaries may
need revision after trials; they are not measured capability guarantees.

## Reasoning effort

The caller independently selects `low`, `medium`, `high` or `xhigh`. There is no
additional depth vocabulary or operator-maintained effort mapping. The selected
harness adapter handles any necessary spelling translation and rejects unsupported
settings explicitly. The design does not assert that every model supports every
effort setting. Max and Ultra are outside the selected vocabulary.

An intricate assignment with a supplied approach can use `specified` with high
effort. A brief framing decision can use `foundational` with low effort. Effort
does not specify audit coverage; the mission brief still defines the required work.

## Operator configuration and dispatch

One operator-owned config file contains four tier-to-harness/model assignments.
The following fragment illustrates the structure with deliberately non-executable
model placeholders; it is not an exact versioned schema or a shipped default:

```json
{
  "models": {
    "specified": {"harness": "codex", "model": "operator-selected-model-1"},
    "established": {"harness": "codex", "model": "operator-selected-model-2"},
    "open": {"harness": "claude", "model": "operator-selected-model-3"},
    "foundational": {"harness": "claude", "model": "operator-selected-model-4"}
  }
}
```

Codex, Claude Code and similar execution environments are called **harnesses**.
A provider supplies a model; provider addressing follows the harness's requirements.
Naming OpenCode as another harness does not select implementation of its adapter.

The caller supplies a tier, effort, brief classification rationale and the existing
assignment context and restrictions. Dispatch resolves the harness/model from the
operator configuration and passes effort through its adapter. Methodology contains
no provider or model assignments. The operator can change any tier independently;
no cross-provider capability equivalence is asserted.

Stage and worker dispatch share this resolution. Invalid or unsupported selections
fail explicitly without automatic substitution. Retain requested tier/effort,
resolved harness/model and configuration identity with the existing dispatch
evidence, preserving historical meaning after configuration changes. Requested
and confirmed served models remain distinct observations.

Permission profiles, restriction matching, execution ownership, stop and recovery
semantics remain required. Renaming backend terminology must not broaden authority.
Exact field names, schema migration and compatibility handling belong in planning.
Existing historical category evidence must remain interpretable as recorded;
it cannot be silently reclassified into new tiers.

## Assessment and qualification

Review receives no privileged tier. Checking a supplied contract and questioning
the framing are different missions. The caller has observed automatic strongest-
model selection for review without convincing benefit; this is motivation to test,
not proof of an inverse capability ranking. Required assessment quality is distinct
from an assumed benefit of greater model weight.

This amends the [intelligence optimization design](intelligence-optimization.md):
its assessment quality criteria remain, but references to stronger assessment do
not prescribe the strongest model. Qualification must test assignment classification
and model suitability, including prepared implementation and different review
missions, without assuming that stronger models improve review.

Focused implementation acceptance should demonstrate independent tier/effort
selection, operator reassignment without methodology edits, adapter validation,
retained historical evidence and unchanged permission/ownership behavior. Live
trials should expose ambiguous tier boundaries and misleading classifications.
Passing structural checks cannot establish economic benefit or model suitability.

## Handoff

The [WM-15 selection](../roadmap.md#selected-unit-wm-15--mission-routing) selects
the coherent routing revision and reconciles WM-12 qualification and WM-13 reporting.
The [WM-15 plan](../plans/WM-15.md) settled interfaces and migration, and its
implementation is complete and independently accepted; see the
[implementation checkpoint](../roadmap.md#wm-15-implementation-checkpoint-2026-09-17).
Next: `/converge WM-15` (Codex `$converge WM-15`).
WM-12 Tasks 1 and 2 are present at `cb07d6d` and `78ec528`; its live trials and
final independent review remain outstanding. This brainstorm does not implement
the routing revision, change installed operator configuration or authorize delivery.
