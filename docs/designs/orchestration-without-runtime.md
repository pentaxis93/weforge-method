# Orchestration in the invoking session

Status: written design for review, 2026-09-21. The caller agreed the direction
below during brainstorming; this document has not yet received written-design
approval. The [work record](../roadmap.md) owns the checkpoint. Current installed
behavior remains unchanged.

## Purpose

`orchestrate UNIT` carries a selected unit through verified shipping unless the
caller specifies an earlier endpoint. The session receiving the instruction is
the coordinator. The caller chooses that session's model when starting it.
Orchestration selects useful work, delegates it, assesses results and continues.
It needs no separately launched coordinator or WeForge Run execution platform.

The useful retained capability is control over which subagents receive which
assignments. Routing belongs in an editable configuration file read by the agent.
Worktrees, source, commits, project documentation and existing harness logs supply
the working environment and continuity already used by the project.

## Orchestration behavior

The coordinator reads the project instructions and owning record, inspects actual
work and reuses accepted requirements, plans and completed results. It selects
the next useful practice: clarification, scope, planning, implementation,
convergence or shipping. Existing skills supply those practices, including
independent review and verification where appropriate. Implementation is one
activity within orchestration; it does not require recursively launching another
`orchestrate` coordinator.

After performing or delegating an assignment, the coordinator assesses the
result and continues toward the endpoint. It stops for an unresolved user
decision, a concrete blocker, an explicit stop or completion of the endpoint.
An ordinary worker return is a reason to assess and continue, not a requirement
for the user to invoke the next stage. A narrower endpoint can be expressed in
the request; the current implementation-only and `--once` modes need not survive
as separate orchestration modes.

Shipping uses the project's established delivery target and supplied authority.
If a target or necessary authority is missing, the coordinator resolves that
specific question before the dependent action. It verifies the delivery result;
a commit or passing local check alone does not demonstrate shipping.

Consequential decisions, remaining work and useful verification evidence belong
in the existing project record and commits. On interruption, a later session
inspects those artifacts, source and available logs before continuing. There is
no promised detached continuation or automatic restart. Concurrent contributions
use worktrees, with conflicting changes resolved through normal integration.

## Configurable delegation

Use `routing.toml` alongside the orchestrate `SKILL.md`. Other delegating practices
read the same file rather than keeping their own model tables. This is one
configuration source, with no project override hierarchy. Delivery must preserve
operator edits; initial placement can supply the initial configuration.

The file contains an extensible set of named tiers. Each has a description,
harness and model, with an optional fixed effort. Without a fixed effort, the
coordinator selects effort independently according to the shared guidance.
Descriptions guide selection; table order and names imply no numeric ranking.
The coordinator reads the TOML directly using ordinary tools. The design requires
no new configuration service, custom parser, dispatcher or executable validator.

The initial five entries carry forward the existing preferences. The long-running
entry is an ordinary choice for suitable delegated work; it does not replace or
reconfigure the invoking session. Shared selection guidance preserves the current
default and review policy, and can be edited along with the entries.

```toml
default_tier = "general"
selection_guidance = """
Start substantive work at general. Use a lower tier only when the assignment
needs mechanical execution or routine, focused judgment; a detailed plan alone
does not justify a downgrade. Use advanced for design, most planning, deeper
reasoning and substantive prose authoring. Reviews use mechanical, focused or
general according to their demands, never advanced or long_running.
Choose low, medium, high or xhigh effort independently for entries without a
fixed effort, using settings supported by the selected harness and model.
"""

[tiers.mechanical]
description = "Direct transformations and execution with directly checkable results."
harness = "codex"
model = "gpt-5.6-luna"

[tiers.focused]
description = "Routine contextual work and localized review with limited interactions."
harness = "codex"
model = "gpt-5.6-terra"

[tiers.general]
description = "Substantive implementation, ordinary diagnosis and review across interacting parts."
harness = "codex"
model = "gpt-5.6-sol"

[tiers.advanced]
description = "Design, planning, deeper reasoning and substantive prose authoring or editing."
harness = "codex"
model = "gpt-6-astra"

[tiers.long_running]
description = "Delegated assignments needing sustained work with a large context window; excludes review."
harness = "claude"
model = "claude-opus-5[1m]"
effort = "high"
```

This is the proposed initial file content, not a claim about installed model
availability. Adding, removing or changing a tier is a configuration edit; update
any shared guidance that refers to the changed name. No routing schema version,
configuration digest or historical route reconstruction is required.

The coordinator selects a tier based on the prepared assignment and invokes a
native subagent when it supports the requested selection, or the appropriate
agent CLI otherwise. It supplies the assignment, worktree, necessary context and
applicable instructions, waits for the result, and inspects the work. Existing
harness permissions and caller restrictions continue to apply. An unavailable
model or unsupported setting is reported rather than silently substituted.
Ordinary harness output and logs suffice; a separate routing receipt is unnecessary.

## Remove the duplicate machinery

The intended end state retires the `weforge-run` skill and executable, custom supervisor, ownership
registry, runtime state and recovery protocols, bridge and receipt machinery.
Remove their requirements from the remaining skills and references as well.
Keeping those obligations as agent-authored Markdown would retain the burden.
Preserve normal project plans, progress notes, review findings and commits without
mandating invocation IDs, checkpoint phases or receipt associations.

Before this change takes effect, identify any actual unfinished runtime work and
settle it without launching competing work or destroying its evidence. Completed
history remains available in Git and retained artifacts; it does not require a
compatibility runtime in the new design. This is a transition task, not a permanent
ownership or migration subsystem.

Update package declarations, checks, delivery guidance and Babbie consumption so
the installed skills work without the retired executable. Keep only harness
guidance or helpers that address an observed need in ordinary delegation. Do not
replace the runtime with systemd, a database or a workflow engine.

## Gazette and other consumers

The caller identified Gazette's boundary as requiring reconsideration, with other
boundaries to examine later. The orchestration decisions above settle the desired
development workflow; they do not settle Gazette's product execution model.

Read-only inspection of the rebuilt Gazette repository
`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW` at `bfa9a36` found a direct dependency, not
just shared development instructions. Its `config/gazette.example.toml` pins a
Run executable and routing configuration. `gazette/run.py` requires accepted
post-exit receipts before using stage output, and `gazette/return_bridge.py`
communicates over Run's control socket. Its accepted design assigns editorial
policy and ongoing coordination to Gazette while delegating execution to Run.
The inspected checkout is `/var/home/core/src/.gazette-fresh`; this observation
does not establish its current deployed state.

Revisit that boundary from Gazette's actual editorial needs. Determine what
Gazette should coordinate itself, how it invokes agents, which editorial records
it needs and whether any shared launch guidance is useful. An existing dependency
does not establish that its current machinery is necessary. Nor does replacing
development orchestration imply that Gazette should call a software-development
skill whose default endpoint is shipping a unit.

Record the Gazette replacement and transition in its owning work record before
retiring an installed dependency it still needs. Sequence the changes so the
development simplification can proceed without silently breaking the newspaper
or keeping a generic runtime solely to satisfy its existing interface. Gazette
implementation changes remain a separate assignment. Assess additional consumers
when identified; unspecified future needs do not justify a new shared framework.

## Demonstrate the useful behavior

Qualify a representative unit from each supported caller harness: one orchestrate
instruction should remain in that session and reach verified fixture shipping.
Also demonstrate that an explicit earlier endpoint is honored and a real decision
is surfaced without treating routine stage completion as a stop.

Inspect actual delegated launches for the configured model and effort. Demonstrate
adding or changing a tier through TOML alone, ordinary and long-running selections,
and a reported unavailable selection without substitution. Confirm that operator
edits survive repeated placement and that the new workflow has no runtime-command
dependency. Distinguish requested settings from telemetry the harness exposes.

Use the maintained Method checks and focused behavioral trials; consumer changes
also require Babbie's `tests/run` and the established delivery checks. Retire tests
whose sole purpose is preserving removed machinery instead of rebuilding that
machinery to keep those tests passing.

## Next step

Review this written design with the Gazette boundary explicitly unresolved.
Scope must account for that consumer dependency when selecting the replacement
unit and sequencing retirement; plan-work then prepares implementation. This
brainstorming assignment does not implement, install or publish the replacement.
