# Subagent model routing

Status: design carried into WM-10 selection by the subsequent `$scope` request
on 2026-09-17. This extends the [unified design](weforge-method.md); the
[roadmap](../roadmap.md#current-selection-wm-10--configured-subagent-routing-2026-09-17)
owns selection, acceptance conditions and current stage. The subsequent
`$plan-work WM-10` request produced the [implementation plan](../plans/WM-10.md);
implementation and delivery remain incomplete.

## Purpose

Make delegated model choices consistent with the operator's preferences while
allowing autonomous agents to judge the kind of work they are assigning. Keep
methodology, routing policy and harness mechanics separate. The implementation
should be small: reuse existing execution machinery, avoid duplicated policy,
and add mechanisms only for the required behavior.

The invoking session is supplied externally, whether started by a human, another
agent or a runner. Its model selection is outside this layer. Routing governs
the subagents that session dispatches.

## Configuration and classification

One operator-owned configuration file applies across projects. It defines both
the task taxonomy and routing assignments; there is no project override hierarchy.
Each category has a stable label, selection guidance, an explicit backend, an
exact model and its effort setting where applicable. The operator can change
category definitions and assignments without editing methodology skills.

The initial taxonomy is:

| Category | Main demand |
|---|---|
| Mechanical execution | Applying fully specified changes with little judgment |
| Implementation and investigation | Solving concrete problems within an established direction |
| Conceptual design | Developing abstractions, resolving ambiguity or making architectural choices |
| Review | Independently assessing work and identifying defects or weaknesses |
| Communication | Producing clear, natural explanations for a reader |

These are capabilities, not a ranking of models or a single difficulty scale.
Review has its own assignment even when the reviewed work required a powerful
authoring model. Communication can use a model chosen for natural writing rather
than conceptual invention. Exact model assignments remain operator choices;
the current orchestrate preference table is not an approved routing configuration.

The caller reads the configured menu and selects exactly one category per task.
Methodology progression supplies useful context: a review stage identifies the
purpose of the assignment, for example. Skills describe work and purpose without
hard-coding category labels or model names. The caller chooses the closest
category using the task's principal demand and records a brief reason. There is
no abstention category, approval step or automatic taxonomy modification.
Classification mistakes are tolerable; experience informs operator revisions.

Skill authoring generally belongs to conceptual design because it defines agent
behavior. Polishing an established skill's wording belongs to communication;
fixing a concrete behavioral defect can be implementation and investigation;
assessment is review; a prescribed rename is mechanical. File extensions do not
determine routing. Mixed work does not require artificial subdivision into
additional dispatches.

## Dispatch boundary

The shared interface exposes the category menu and dispatches a task using a
selected label. A dispatch carries the brief, workspace, execution constraints
and necessary context, including required skills when applicable. The caller
does not supply an independent model choice alongside the label.

The dispatcher reads the operator configuration, validates the selected category,
resolves backend/model/effort and invokes the appropriate harness adapter. It
returns a consistent result with the worker response, execution status and
routing information. The caller remains responsible for judging the substantive
result and deciding subsequent workflow steps.

The backend is explicitly configured, never guessed from the model name. It
supplies an agent execution environment capable of carrying out the task,
including tool use and file edits where permitted. A bare model API response is
not equivalent to a coding agent. Backend-specific launch flags, output parsing
and compatibility behavior stay in adapters, invisible to methodology skills.

Codex and Claude are the initial backends, using existing CLI machinery. A future
backend, such as one capable of running GLM, can implement this boundary without
changing skills. An SDK integration, plugin framework and additional providers
are not required for the first version.

## Execution and failure behavior

Dispatch works from ordinary sessions and WeForge Run coordinators. Managed
dispatch uses the existing worker lifecycle: run limits and stop apply to its
workers. Standalone dispatch does not require an outer coordinator, body record
or objective invocation. Reuse common launch and result handling rather than
building a second supervisor as part of routing.

Existing Codex and Claude lifecycle adapters prepare coordinating sessions, so
they are reuse candidates, not already-complete worker adapters. Planning must
identify the smallest extraction needed to share mechanics without giving
workers coordinator ownership or return requirements.

Invalid configuration or an unknown label is an input error, not a semantic
"none fits" choice. Authentication, unavailable models, unsupported settings and
execution failures are returned explicitly. Routing introduces no automatic
model substitution or independent retry policy. The selected backend must honor
the supplied execution constraints; routing does not grant additional authority.

Each dispatch records its category and brief classification reason, the resolved
backend/model/effort and enough of the configuration used to explain the choice
after that file changes. Retain exposed execution observations without claiming
unavailable telemetry. A requested model and a confirmed served model are
different facts.

The dispatcher enforces the configured assignment for calls through it.
Methodology integration directs delegation through that interface and replaces
the embedded model preference table. Preventing all alternative launch tools
from being used would require harness controls and is outside this design.

## Acceptance demonstrations

Use focused checks and small live trials appropriate to the selected unit:

- A caller obtains its menu from configuration and dispatches by label without
  naming a model or constructing a vendor-specific command.
- Changing an assignment or adding a category changes the menu and resolved
  route without editing skills. Exercise representative authoring, writing and
  review tasks to assess classification guidance, without claiming perfect
  classification or a model quality benchmark.
- Codex and Claude workers perform a bounded task and return a response through
  the same interface. Check passed settings and preserve telemetry limits.
- Standalone dispatch works without runtime participation; managed dispatch
  respects the existing run's worker ownership, stop and limits.
- Invalid configuration, unknown labels and failed launches are visible and
  cause no silent model substitution. A changed configuration does not erase
  the evidence explaining a completed dispatch.

## Implementation handoff

After written review, scope selects the smallest useful implementation unit
covering classification, configured dispatch and both execution contexts.
Planning settles file syntax and discovery, command names, result representation,
configuration read consistency, adapter reuse and standalone process cleanup.
These are implementation choices within the contract, not reasons to add a
general policy engine, service, scheduler, dashboard or configuration hierarchy.

The source basis for reuse is `harnesses/codex/lifecycle.py`,
`harnesses/claude/lifecycle.py`, their READMEs and `runtime/README.md` at
`74961be`. Inspection establishes existing launch and managed-worker surfaces;
it does not establish that the proposed dispatcher is implemented or qualified.
