# 16. The Superpowers integration plans in a Beads store when the environment provides one

Date: 2026-10-31

## Status

Proposed

Amended 2026-10-31 by [ADR 0017](0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md): the brief is on the epic alone, and the answers carry the change from a session's start to the epic's close.

Amended 2026-11-09 by [ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md): the answers this record gives retire with the integration's files, their living substance being the hand's skills, weforge-commons' CONTRIBUTING and the Mayor's fragment.

## Context

Superpowers hands a change from stage to stage through documents: the brief,
the spec and the plan. Between changes, and across the repositories one
change touches, nothing holds the graph of work in flight. What blocks what,
what is ready, what a session discovered and set aside, and who holds what
live in prose that each session rebuilds.

The WeForge ecosystem has decided to plan its work in Beads (`bd`), a
dependency-aware issue tracker built for agents that work across many short
sessions. weforge-commons ADR 0012, "WeForge's work is planned in its beads"
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md`), keeps one public
store for the ecosystem, makes each change an epic labelled with its slug,
decomposes an approved plan into beads before execution, and runs execution
from them: ready, claim, work, close. Sessions reach the store through their
machine's environment, which sets `BEADS_DIR`; no member repository carries a
store.

A rule stated only in weforge-commons goes unused, because a session in a
member reads that member's `AGENTS.md` and this repository's files, as
[ADR 0015](0015-a-change-s-slug-names-it-in-every-tool.md) found for the slug.
The integration is where the brainstorm, the plan and execution meet a
session, so the answers belong here.

[ADR 0014](0014-a-sub-issue-is-worked-from-its-home.md) keeps out of the
integration what is the WeForge ecosystem's own affair, because an
integration answer binds every project that selects it. Planning in a store
need not bind them all: like the library skill of
[ADR 0010](0010-the-superpowers-integration-consults-a-library-skill-when-one-is-installed.md),
the store is something an environment provides or does not, and the answers
apply only where it does.

## Decision

When the environment sets `BEADS_DIR`, the Superpowers integration plans the
session's work in that Beads store, through a Planning store answer at each
moment it applies:

- in `brainstorming.md`, the brainstorm records the brief on the change's
  epic, labelled with the slug, beside the home issue when one exists;
- in `planning.md`, once the plan is approved and before execution starts, its
  tasks become beads under the epic, with blocks dependencies where one task
  waits for another;
- in a new `executing.md`, routed for `superpowers:executing-plans` and
  `superpowers:subagent-driven-development`, the session running the plan
  claims each task's bead and closes it when the task is complete, the
  controller passing the bead's ID in the implementer's brief under
  subagent-driven development, files discovered work with a `discovered-from`
  dependency, and changes the beads when the plan proves wrong;
- in `working.md`, every session runs `bd sync` before and after claiming,
  after decomposing, after closing, and before it ends.

Public text names a change by its slug, never by a bead ID. The spec and the
plan stay documents.

## Consequences

A session in any project that selects the integration, on a machine whose
environment provides a store, carries its change through the store without
reading weforge-commons. A session without one is unaffected. The
integration's check asserts the new answers and routing, and the contract
lists `executing-plans`, whose answer depends on that skill existing.

The answers depend on Beads' command line (`bd list`, `bd create`,
`bd dep add`, `bd ready`, `bd update --claim`, `bd close`, `bd sync`). A
change to it is a change to these answers, as a change to Superpowers' skills
is a change to the answers the contract lists.

How the store is laid out and published is the WeForge ecosystem's decision,
made in weforge-commons first and then here, as with ADR 0014 and ADR 0015.
