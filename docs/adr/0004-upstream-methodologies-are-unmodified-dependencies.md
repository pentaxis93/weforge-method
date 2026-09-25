# 4. Upstream methodologies are unmodified dependencies

Date: 2026-09-25

## Status

Accepted

## Context

Since its founding on 2026-09-15 the repository has stated that upstream
Superpowers is canonical, independently installed and unmodified. WM-20
(2026-09-22) left upstream's files unchanged but told agents to set aside its
prescriptions: brainstorming's approval gates and written spec, the spec and plan
locations, execution workspaces, review rounds and test-first rules. Agents
received two instructions for the same stage, and designs spread across `docs/`
in place of `docs/superpowers/`.

An override in policy text is a fork carried in prose. WeForge would have to
maintain it against every upstream change, losing the work it relies on upstream
to do. The [design](../superpowers/specs/2026-09-25-foundational-adrs-design.md) gives the reasoning in full.

## Decision

An upstream methodology is a dependency. It is canonical, installed through its
own distribution mechanism at a compatible major version, and never vendored,
forked or overridden. Each integration states the upstream major versions it
supports.

Integrations follow upstream's conventions, including its artifact locations. For
Superpowers, designs are committed to `docs/superpowers/specs/` and plans to
`docs/superpowers/plans/`, and both are kept; `.superpowers/` holds upstream's
disposable working files and is ignored by Git.

Where an integration's text contradicts upstream, upstream governs. When upstream
is wrong, the remedy is an upstream contribution; until it lands, integrations do
not work around it with an override.

## Consequences

Work follows from this decision: retire the Superpowers integration's overrides,
including selection rules that contradict upstream's model guidance, and state
its supported Superpowers major version; move this repository's `docs/designs/`
to `docs/superpowers/specs/`, and consumer repositories' designs the same way.
Until that work lands, upstream governs wherever the integration's text
contradicts it.
