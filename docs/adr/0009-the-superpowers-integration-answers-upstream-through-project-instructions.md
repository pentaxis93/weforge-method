# 9. The Superpowers integration answers upstream through project instructions

Date: 2026-09-25

## Status

Proposed

## Context

Superpowers carries work from brainstorming to a merged branch or an open pull
request. At several points its skills ask a partner to decide: whether a design,
spec or plan is right, how to execute a plan and on which models, whether to
create a worktree, and how to integrate the finished branch. Its
`using-superpowers` gives project instructions precedence over skills;
writing-plans keeps an execution method already supplied, and
using-git-worktrees honors a declared preference.

WeForge projects carry work from a request to delivery, continuing wherever the
reasoning settles a question, delegating across Claude Code and Codex, and
publishing through Radicle patches.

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
modular files, as *Building Reliable AI Systems* (§7.9.2, "Designing
agent-legible environments") recommends: give agents a map, not an
encyclopedia. The arrangement relies on the harnesses' mechanisms, `AGENTS.md`
and skills, working as intended; a mechanism that misbehaves gets a workaround
kept outside the arrangement, as plugin skills in Codex's `exec` sessions have.

Superpowers' stages each leave an artifact written to be read without their
conversation: brainstorming a spec, writing-plans a plan for an engineer with
no context, and subagent-driven development a ledger that outlives its
controller's memory. Run in one session, the stages still share one context
that fills with every earlier stage's work. If each stage started the next, no
single session would carry the caller's conversation; if the caller started each
stage, the run would stop at every one.

The boundaries fall where an artifact is complete. Subagent-driven development's
final whole-branch review and its fixes belong to the execution, and finishing
needs the base branch and the rulings that the execution's session holds, so
finishing runs in that session. Ship returns to its review whenever the target
has moved, and merging and delivering need only the patch, its recorded reviews
and the project's delivery procedure, so ship runs in one session. A fresh ship
session cannot know that the execution's final review ran unless the patch
records it.

The spec and the plan fix the caller's intent before execution spends effort on
it. A misreading found in either costs a revision; found after implementation,
it costs the implementation. Runs that continued past every approval did not
reliably show the design to the caller before execution began. After
implementation, a review checks the change against what was designed: the
execution's final whole-branch review, or ship's own when no recorded review
covers the change.

## Decision

The Superpowers integration consists of its files and their routing, installed
with WeForge Method, their documentation, and the integration's capability
catalog ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)). A
project connects through its committed selection and a pointer in its
`AGENTS.md` to the `weforge:method` skill
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)). The
skill's route has every session read `working.md` at once, and each stage's file
as the session uses that stage's skill: `brainstorming.md`, `planning.md`,
`execution.md`, `finishing.md` and `ship.md`. Each file stands on its own for
the session that reads it, a subagent inside someone else's run included.

The files name the caller as Superpowers' partner. Where a skill waits for
approval, the work is presented and continues once its reasoning holds, except
at two checkpoints where the run waits for the caller to confirm that the work
carries their intent: the end of design, at the spec or a bounded change's short
design, and the end of planning, at the plan. The caller is otherwise asked when
the intent is unclear or a decision is a genuine trade-off.

The files choose subagent-driven execution and finish by opening a patch, which
the WeForge package's ship carries through merge and delivery
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).

The session where brainstorming runs stays with the caller and supervises the
run. writing-plans, subagent-driven development through finishing, and ship
each start in a fresh session that receives only the worktree and its artifact:
the spec, the plan or the patch. What the development session knows and ship
needs travels on the patch: the execution's rulings in its description, and its
final whole-branch review as an accepting Radicle review of the revision it
covered. Ship reviews a change unless its own Radicle identity or a repository
delegate has accepted the same change and none of them has rejected it, and it
records its own review.

The files are the integration's selection policy. Where Superpowers asks for a
cheap, standard or most capable model, they use the catalog's tier of that
name, whichever harness it runs on. They launch it through the session's own
subagent tool when that tool runs the tier's harness and can set its model and
effort. Otherwise they pass the model and effort to the harness worker skill
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)).

## Consequences

Superpowers runs as its maintainers wrote it. When a new version changes its
choice points, the files change with it and reach every connected project when
WeForge Method is installed. Nothing WeForge Method delivers is bounded by a
hook's output cap, so an answer grows where it is needed. Model bindings change
in the catalog, and launch details in the worker skills.

Each stage works in an empty context, and its artifact is the whole of what the
next stage receives. A run stops for its caller at its design and, when it has
one, at its plan, and otherwise only on a question or a blocker. A stage's
question reaches the caller through the supervising session. Reviews recorded on
the patch let any session, or any methodology, tell ship that a change has
already been reviewed.
