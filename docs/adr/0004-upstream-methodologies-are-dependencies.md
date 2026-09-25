# 4. Upstream methodologies are dependencies

Date: 2026-09-25

## Status

Proposed

## Context

Integrating a methodology invites changing it. Policy text can tell agents to set
parts of it aside while its files stay untouched: from 2026-09-22 WeForge's
Superpowers integration did this for brainstorming's approval gates and written
spec, the spec and plan locations, execution workspaces, review rounds and
test-first rules. Agents then received two instructions for the same stage, and
designs spread across `docs/` rather than `docs/superpowers/`.

Text that overrides a methodology is a fork carried in prose. WeForge would have
to maintain it against every upstream change and would lose the work it relies on
the methodology's maintainers to do. The
[design](../superpowers/specs/2026-09-25-foundational-adrs-design.md) gives the
reasoning in full.

## Decision

An upstream methodology is a dependency: installed through its own distribution
mechanism at a compatible major version, and used as its maintainers publish it.
Each integration states the major versions it supports.

Integrations follow the methodology's conventions, including its artifact
locations. For Superpowers, designs are committed to `docs/superpowers/specs/`
and plans to `docs/superpowers/plans/`, and both are kept; `.superpowers/` holds
its working files and is ignored by Git.

Where the methodology asks a question, the integration answers it through the
mechanism the methodology provides for that
([ADR 0009](0009-the-superpowers-integration-answers-upstream-through-project-instructions.md)).
Where the methodology falls short, the fix goes to its maintainers as a
contribution.

## Consequences

Upgrading a methodology is upgrading a dependency: the integration checks its
answers against the new version's choice points. WeForge projects keep their
designs and plans where the methodology puts them.
