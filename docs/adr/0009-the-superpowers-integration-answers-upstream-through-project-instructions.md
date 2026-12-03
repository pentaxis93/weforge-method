# 9. The Superpowers integration answers upstream through project instructions

Date: 2026-09-25

## Status

Proposed

Amended 2026-11-09 by [ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md): the answers this record gives retire with the integration's files, their living substance being the hand's skills, weforge-commons' CONTRIBUTING and the Mayor's fragment.

## Context

Superpowers carries work from brainstorming to a merged branch or an open pull
request. At several points its skills ask a partner to decide: whether a design,
spec or plan is right, how to execute a plan and on which models, whether to
create a worktree, and how to integrate the finished branch. Its
`using-superpowers` gives project instructions precedence over skills;
writing-plans keeps an execution method already supplied, and
using-git-worktrees honors a declared preference.

WeForge projects carry work from a request to delivery, delegating across
Claude Code and Codex, and publishing through Radicle patches.

WeForge skills that wrap or restate Superpowers' stages could supply these
answers too, but they give agents a second set of instructions for the same
stages ([ADR 0003](0003-weforge-method-is-a-methodology-distribution.md),
[ADR 0004](0004-upstream-methodologies-are-dependencies.md)).

Answers copied into each project's instructions drift from the installed skills
that expect them, so a project commits only its connection to WeForge Method,
and WeForge Method keeps the answers. Both harnesses cap the context a
session-start hook adds: Claude Code at 10,000 characters with no setting to
raise it, and Codex by default at 2,500 tokens, estimated at four bytes each.
Text over either cap is replaced by a file path and a preview that the session
is not asked to read, so the answers are read from files. In WeForge projects a
project's `AGENTS.md` already works as a thin routing layer that points into
modular files, which suits agents: give them a map, not an encyclopedia
(library record, 1). What the reference library gave is kept privately in
`pentaxis93-library: citations/weforge-method/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md`.
The arrangement relies on the harnesses' mechanisms, `AGENTS.md`
and skills, working as intended; a mechanism that misbehaves gets a workaround
kept outside the arrangement, as plugin skills in Codex's `exec` sessions have.

## Decision

The Superpowers integration consists of its files and their routing, installed
with WeForge Method, their documentation, the integration's capability catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)) and its
contract ([ADR 0004](0004-upstream-methodologies-are-dependencies.md)). A
project connects through its committed selection and a pointer in its
`AGENTS.md` to the `weforge:method` skill
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)). The
skill's route has every session read `working.md` at once, and a skill's file
as the session uses that skill: `brainstorming.md`, `planning.md`,
`finishing.md` and `ship.md`. Each file stands on its own for the session that
reads it, a subagent inside someone else's run included.

The files name the caller as Superpowers' partner and finish by opening a
patch, which the WeForge package's ship carries through merge and delivery
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).
Ship reviews a change unless its own Radicle identity or a repository delegate
has accepted the same change and none of them has rejected it, and it records
its own review. The files say nothing about approvals, sessions or how a plan
is executed, which Superpowers decides.

The files are the integration's selection policy. Where Superpowers asks for a
cheap, standard or most capable model, they use the catalog's tier of that
name, whichever harness it runs on. They launch it through the session's own
subagent tool when that tool runs the tier's harness and can set its model and
effort. Otherwise they pass the model and effort to the harness worker skill
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)).

The contract lists the Superpowers instructions the files' answers depend on,
and the route checks it against each harness's installed Superpowers in every
session.

## Consequences

Superpowers runs as its maintainers wrote it, with its own approvals, sessions,
specs and plans. When a new version changes an instruction the contract lists,
the route reports it in the next session, and the answer that depends on it
changes with it and reaches every connected project when WeForge Method is
installed. Nothing WeForge Method delivers is bounded by a hook's output cap, so
an answer grows where it is needed. Model bindings change in the catalog, and
launch details in the worker skills. Reviews recorded on the patch let any
session, or any methodology, tell ship that a change has already been reviewed.
