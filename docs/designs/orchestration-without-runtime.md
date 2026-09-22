# Orchestration in the invoking session

Status: coordinated architecture and release boundary approved by the caller,
2026-09-22; revised written design and selected scope recorded for planning.
The [work record](../roadmap.md) owns the cross-repository cutover. Gazette's
product-specific redesign is recorded as GAZ-6. WM-19 implements this design;
the [roadmap](../roadmap.md) records its implementation and delivery state.

## Purpose

WeForge Method contains exactly one methodology, Superpowers. The redesigned
methodology replaces WeForge Run completely, including its executable and runtime
layer. Method supplies the reference design for Gazette's corresponding redesign.
Method, Gazette and Babbie are planned together and delivered in one coordinated
cutover; no compatibility runtime remains available for Gazette afterward.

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
configuration source, with no project override hierarchy. *Amended 2026-09-22
during planning:* the committed file inside the skill is the configuration and
is placed with the skill; edits are Method commits, so there is no host-side
copy or seed step. The file also carries each harness's launch command prefix,
which always uses that harness's permission-bypass flag because delegated
agents are never restricted on this host.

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

The caller approved including Gazette's dependency removal in the same coordinated
cutover. Develop Method's design first, then use it as the reference for Gazette's
editorial coordination. Gazette owns its product behavior and editorial records;
Method owns the shared release record and links the participating changes.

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

Gazette directly coordinates editorial agents and validates saved editorial
results. Its replacement must preserve source evidence, independent challenge,
editorial disposition of the exact article and publication readback. Agent exit
alone cannot establish editorial acceptance. Plan the smallest sufficient direct
invocation and result validation against Gazette's actual source; do not recreate
Run's supervisor, control socket or receipt protocol inside Gazette. Its detailed
design must reconcile the existing GAZ-1 contract in Gazette's owning record,
linking back to this release without duplicating release state.

## One coordinated cutover

The selected unit spans Method, Gazette and Babbie because its useful delivered
result requires all three: development and editorial work operate successfully
after the installed executable and runtime payloads are removed. Source work may
be implemented, reviewed and integrated sequentially. Method's source/design can
land first as the reference. Hold delivery until the accepted revisions of all
three participants and their joint checks are ready.

The implementation plan must inventory the actual installation and unfinished
runtime work, identify exact retirement targets, and specify the cutover order
and recovery on partial failure. Include old pinned executable paths as well as
the PATH command; removing only a symlink would leave Gazette's dependency
available. Preserve historical evidence in Git and retained non-executable
artifacts. Preserve operator routing edits in the replacement configuration.
Do not retain an executable compatibility installation or add another shared
execution service. A coordinated procedure does not imply an atomic transaction
across repositories or host operations.

Babbie must install the redesigned skills and Gazette configuration and retire
the old runtime through the same release procedure. Verify both workflows and
the absence of the retired executable, payloads and active dependencies at the
target. If target inspection discovers other consumers, resolve their transition
within the release scope before cutover; do not silently leave them broken.
Planning authorizes no deployment or deletion by itself.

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

Exercise Gazette's finite editorial cycle through direct agent launches, including
an adverse result that is rejected or held, and publication of only the selected
article revision with target readback. Reconcile this coverage with GAZ-1's
existing acceptance conditions; retain any remaining first-story qualification
limits explicitly. Run Gazette's maintained checks and Babbie's placement checks
before the joint cutover, then repeat the affected installed demonstrations.

## Next step

Plan WM-19 across Method, Gazette and Babbie. Complete Gazette's product-specific
redesign using this reference, reconcile its existing contract, and detail the
implementation, verification and joint cutover in linked subordinate plans.
The caller has approved the coordinated boundary; routine planning does not
require asking for that decision again. Implementation remains a later stage.
