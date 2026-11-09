# 4. Upstream methodologies are dependencies

Date: 2026-09-25

## Status

Proposed

Amended 2026-11-09 by [ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md): an upstream methodology is a dependency of its integration pack and of the city, not of the WeForge pack, and is held to upstream's build-methodology contract.

## Context

Integrating a methodology invites changing it. Policy text can tell agents to set
parts of it aside while its files stay untouched: from 2026-09-22 WeForge's
Superpowers integration did this for brainstorming's approval gates and written
spec, the spec and plan locations, execution workspaces, review rounds and
test-first rules. Agents then received two instructions for the same stage, and
designs spread across `docs/` rather than where Superpowers writes them.

Text that overrides a methodology is a fork carried in prose. WeForge would have
to maintain it against every upstream change and would lose the work it relies on
the methodology's maintainers to do.

## Decision

An upstream methodology is a dependency: installed through its own distribution
mechanism and used as its maintainers publish it. Each integration states, in a
contract, the upstream instructions its answers depend on, and the
`weforge:method` route checks the contract against the copy of the methodology
each harness has installed.

Integrations follow the methodology's conventions, including its artifact
locations. For Superpowers, specs are committed to `docs/superpowers/specs/` and
plans to `docs/superpowers/plans/`, and `.superpowers/` holds its scratch files
and is ignored by Git.

Where the methodology asks a question, the integration answers it through the
mechanism the methodology provides for that
([ADR 0009](0009-the-superpowers-integration-answers-upstream-through-project-instructions.md)).
Where the methodology falls short, the fix goes to its maintainers as a
contribution.

## Consequences

Upgrading a methodology is upgrading a dependency. An upstream release that
drops an instruction an integration's contract lists produces a notice in the
next session, and the answer that depends on it is checked against the new
version. WeForge projects write their specs and plans where the methodology
puts them.
