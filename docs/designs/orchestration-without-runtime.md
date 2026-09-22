# Orchestration in the invoking session

## Purpose

WeForge Method supplies development practices through its Superpowers integration.
Coordination runs in the invoking agent session, using ordinary harness tools
and project artifacts for continuity.

`orchestrate <work>` carries a selected unit through verified shipping unless the
caller specifies an earlier endpoint. The session receiving the instruction is
the coordinator. The caller chooses that session's model when starting it.
Orchestration selects useful work, delegates it, assesses results and continues.
It needs no separately launched coordinator or WeForge Run execution platform.

The useful retained capability is control over which subagents receive which
assignments. Routing belongs in an editable configuration file read by the agent.
Worktrees, source, commits, project documentation and existing harness logs supply
the working environment and continuity already used by the project.

## Orchestration behavior

The coordinator reads project instructions and relevant discussion, inspects
actual work and reuses accepted requirements, plans and completed results. It selects
the next useful practice: clarification, scope, planning, implementation,
convergence or shipping. Existing skills supply those practices, including
independent review and verification where appropriate. Implementation is one
activity within orchestration; it does not require recursively launching another
`orchestrate` coordinator.

After performing or delegating an assignment, the coordinator assesses the
result and continues toward the endpoint. It stops for an unresolved user
decision, a concrete blocker, an explicit stop or completion of the endpoint.
An ordinary worker return is a reason to assess and continue, not a requirement
for the user to invoke the next stage. A narrower endpoint is expressed in the
request.

Shipping uses the project's established delivery target and supplied authority.
If a target or necessary authority is missing, the coordinator resolves that
specific question before the dependent action. It verifies the delivery result;
a commit or passing local check alone does not demonstrate shipping.

On interruption, a later session inspects source, commits, relevant discussion
and available results before continuing. It checks uncertain external effects
before repeating them. There is no promised detached continuation or automatic
restart. Concurrent contributions use worktrees, with conflicting changes
resolved through normal integration.

## Configurable delegation

Use `routing.toml` alongside the orchestrate `SKILL.md`. Other delegating practices
read the same file rather than keeping their own model tables. This is one
configuration source, with no project override hierarchy. The committed file
inside the skill is the configuration and is placed with the skill; edits are Method commits, so there is no host-side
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

The committed [routing configuration](../../methodologies/superpowers/skills/orchestrate/routing.toml)
holds the assignments. Adding, removing or changing a tier is a configuration
edit; update shared guidance that refers to the changed name. The configuration
does not guarantee installed model availability.

The coordinator selects a tier based on the prepared assignment and invokes a
native subagent when it supports the requested selection, or the appropriate
agent CLI otherwise. It supplies the assignment, worktree, necessary context and
applicable instructions, waits for the result, and inspects the work. Existing
harness permissions and caller restrictions continue to apply. An unavailable
model or unsupported setting is reported rather than silently substituted.
Ordinary harness output and logs suffice; a separate routing receipt is unnecessary.

## Boundaries and consumers

No custom supervisor, ownership registry, runtime state, control socket or
execution service is required. Skills do not recreate those mechanisms as
mandatory Markdown records. Normal source, Git and harness tools supply the
working environment.

Consumers own their product workflows and delivery procedures. Gazette directly
coordinates editorial agents and validates saved editorial results; its source
evidence, independent challenge, editorial disposition and publication readback
belong to that product. An agent exit alone does not establish acceptance.
Development orchestration does not make Gazette a caller of a software shipping
skill.

Babbie places the declared skills and routing configuration without installing
a separate runtime. Its [delivery procedure](../delivery.md) checks placement,
preservation and fresh-session behavior.

## Demonstrate the useful behavior

Qualify a representative contribution from each supported caller harness: one
orchestrate instruction should remain in that session and reach verified fixture
shipping. Demonstrate an explicit earlier endpoint and a real decision that
stops dependent actions without treating routine practice completion as a stop.

Inspect delegated launches for the configured model and effort. Demonstrate a
tier edit, ordinary and long-running selections, and an unavailable selection
reported without substitution. Distinguish requested settings from exposed
telemetry. Use the maintained Method checks and focused behavioral trials;
consumer changes also require consumer checks and delivery verification.
