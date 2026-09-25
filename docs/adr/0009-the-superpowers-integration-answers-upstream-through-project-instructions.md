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
writing-plans keeps an execution method already supplied, and using-git-worktrees
honors a declared preference.

WeForge projects carry work from a request to delivery, continuing wherever the
reasoning settles a question, delegating across Claude Code and Codex, and
publishing through Radicle patches.

WeForge skills that wrap or restate Superpowers' stages could supply these
answers too, but they give agents a second set of instructions for the same
stages ([ADR 0003](0003-weforge-method-is-a-methodology-distribution.md),
[ADR 0004](0004-upstream-methodologies-are-dependencies.md)). The
[design](../superpowers/specs/2026-09-25-upstream-conformance-design.md) gives
the reasoning in full.

## Decision

The Superpowers integration consists of standing answers that each selecting
project keeps in its instructions, their documentation, and the integration's
capability catalog ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).
The answers name the caller as Superpowers' partner. Where a skill waits for
approval, the work is presented and continues once its reasoning holds; the
caller is asked when the intent is unclear or a decision is a genuine trade-off.

The answers choose subagent-driven execution and finish by opening a patch, which
the WeForge package's ship carries through merge and delivery
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).

The answers are the integration's selection policy. Where Superpowers asks for a
cheap, standard or most capable model, they use the catalog's tier of that name,
whichever harness it runs on. They launch it through the session's own subagent
tool when that tool runs the tier's harness and can set its model and effort, and
otherwise pass the model and effort to the harness worker skill
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)).

## Consequences

Superpowers runs as its maintainers wrote it. When a new version changes its
choice points, the standing answers change with it and reach projects through
their instructions. Model bindings change in the catalog, and launch details in
the worker skills.
