# 11. Discarded work is deleted, not archived

Date: 2026-09-30

## Status

Proposed

Amended 2026-11-15 by [ADR 0030](0030-what-merged-work-leaves-is-removed-by-the-step-that-confirms-the-merge.md): the rule has a command, `weforge-close`, which removes what merged work leaves at the step that confirms the merge and takes `--discard` for work that will never merge.

## Context

Work in WeForge projects leaves things behind: branches and worktrees whose
work is merged or abandoned, patches that will not be merged, a methodology's
working files, and backups made before a rewrite. Much of this work is done by
agents that run unsupervised, and an agent that is unsure what to do with a
leftover tends to keep it somewhere out of the way. Radicle offers such a place
for patches: an archived patch leaves the list of open patches and stays stored.

Archiving reads as tidying, and each instance is harmless. Repeated by every
agent in every project, it fills repositories with material that someone decided
against, and a later reader cannot tell what in the archive still matters. The
first case was weforge-seed-tools, where a session archived eight patches whose
content had already reached `main` by another route.

The alternative considered was to archive by default and delete on request,
which keeps every record. It was rejected because the project's history, its
merged patches and its decision records already record what was kept, and
nothing needs a record of what was not.

[Reshape](../../skills/reshape/SKILL.md) already deletes its own
temporary copies and keeps an archive only when the caller asks for one. This
decision gives every practice the same rule.

## Decision

What a project has decided not to keep is deleted, not archived or parked. The
rule covers branches, worktrees, patches, a methodology's ignored working
files, backups and copies.

A thing that is no longer wanted for itself may still be needed: a patch can be
the only route to a commit that another repository pins. It is kept while a
named dependant needs it, the reason is recorded on the thing itself, and it is
deleted when the dependency ends.

A session deletes discarded work without asking. The decision was made when the
work was discarded, and asking again would make the caller the keeper of the
leftovers. When it is unclear whether something was discarded, such as a
worktree another session may still be using, the session leaves it and reports
it.

The WeForge package's skills state the rule where they discard something:
[reshape](../../skills/reshape/SKILL.md) for its temporary copies,
[radicle](../../skills/radicle/SKILL.md) for patches that will not be
merged and their branches and worktrees, and
[ship](../../skills/ship/SKILL.md) for the patch's worktree and
branch after delivery.

## Consequences

Repositories hold what their projects keep, and the list of archived patches in
a WeForge repository stays empty unless its owner chose otherwise. A project
that wants a different retention rule states it in its own `AGENTS.md`, which
takes precedence over WeForge Method's skills. Deleting a patch removes only
what the deleting identity wrote, so the rule cannot remove another person's
review or comment.
