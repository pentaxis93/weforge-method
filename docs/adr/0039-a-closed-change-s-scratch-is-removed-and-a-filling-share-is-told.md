# 39. A closed change's scratch is removed, and a filling share is told

Date: 2026-11-30

## Status

Proposed

Amends ADR [12](0012-an-environment-configures-where-scratch-and-worktrees-go.md)
and ADR [30](0030-what-merged-work-leaves-is-removed-by-the-step-that-confirms-the-merge.md).

Amended 2026-12-28 by [ADR 0073](0073-whoever-finishes-a-piece-clears-it-on-their-word-and-nothing-guesses-what-is-finished.md): a piece's scratch is `<slug>/` alone, and its clear removes it.

## Context

[ADR 0012](0012-an-environment-configures-where-scratch-and-worktrees-go.md)
had an environment name its scratch directory in its workspace configuration
and left the directory's retention to the environment. Since
[ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md) retired the
loader, nothing in the pack reads that configuration, and nothing in the
environment removed what work left on scratch either. Sessions kept their
build caches, a trial's copies of a city and a measurement's readings there,
mostly under the change's slug, and kept them after the change closed.
[ADR 0030](0030-what-merged-work-leaves-is-removed-by-the-step-that-confirms-the-merge.md)'s
close removes worktrees, branches and working directories, and none of it is
on scratch.

On 2026-11-29 the host's scratch share, of a fixed size, filled. Writes to it
failed and the host's health check went down, and no one was told before
either. A change long closed still held a gigabyte and a half, and two live
changes held most of the rest.

A close removes only what it can prove belongs to merged or closed work, and
no timer, name or age decides that work is finished. Scratch also holds what
no change owns, such as a nightly archive the environment keeps, and what live
work is using.

## Decision

A change's scratch is named by its slug. What a piece of work writes outside
its worktree goes in the environment's scratch directory, in `<slug>/` or in an
entry whose name begins `<slug>-` (or `<slug>.`, for a file), where `<slug>` is
the change's. The slug decides whose an entry is, and only the change's own
epics decide whether it is finished: `close sweep` removes an entry directly
under the scratch directory when every epic carrying the owning slug with no
parent, in the city's scope and in each rig's, is closed, and no bead carrying
it, of any type, is still open, in progress or blocked. A slug has the shape
weforge-commons' CONTRIBUTING gives it, two words or more in kebab case, so a
one-word label never owns an entry, whatever it is put on. A label of that
shape on an epic is taken for a slug, as CONTRIBUTING makes it, since `bd list
--label <slug> -t epic --no-parent` resolves a slug to its change's epic: an
epic that carries another such label, as `withdrawn-duplicate` once was, lends
it that label's entries, and labels on epics are kept to the convention for
that reason. An environment's own directory on scratch takes a one-word name, or
one no epic's label begins. The longest slug
that matches owns the entry, so a change whose slug begins as another's keeps
its own, and an open hand's slug owns its entries while the hand is open. An
entry no slug owns is never removed and never named. An entry that an open
session or an open bead names, or that a running process works in or names
among its arguments, is left with its reason. The Mayor runs the sweep after
closing a change's epic, and the `left-behind` check reports an entry the sweep
would remove.

Work that has no epic, such as a finding a hand carries alone, keeps its
scratch under the hand's slug, and the hand removes it before its close; once
the hand is closed, the sweep has no record that would prove whose it is. The
guard against a process is a reading of the process table, each process's
working directory and the absolute paths among its arguments; a process that
reaches scratch only through its environment or an open file is not seen, and
the open epic of a live measurement is what keeps its scratch.

The pack reads the workspace configuration's `scratch` and no other key, and
refuses a `scratch` that is the root or the home. It reads the file under the
home that the running account's passwd entry names, never `HOME`, which a
check's or an order's environment replaces with the city, and the variable
`WEFORGE_WORKSPACE_SETTINGS`, an absolute path, names another file for a test.
With no file or no `scratch`, nothing on scratch is read. A file that cannot be
read or breaks the format is a failure the sweep and the wake report, and never
a reason to remove anything.

The wake's doctor run, every 30 minutes, also reads how full the file system
holding the scratch directory is, as `df` reads it, and mails the Mayor once,
under its own key, while that share is 70 percent full or more. The mail names
the share, its fill and what to do. Seventy percent leaves room to trim before
the host's own health check, which on Babbie fails at eighty, and well before
a write fails.

A per-change quota was not taken. The share's quota is the environment's, and
a bound for each change would need the environment to make a project quota for
each slug as work starts; telling the Mayor while there is room to act, and
removing what closed work left, answers the failure that happened.

## Consequences

ADR 0012's statement that the Method does not remove scratch no longer holds
for an entry a closed change owns; the environment still decides the
retention of everything else on scratch, an archive among it. Its `worktrees`
key still has no reader.

The rule is the hand's to follow: an entry under another name stays until
someone removes it by hand, and a live change's scratch is its own to trim.
What closed changes left before this decision is removed by the first sweep
after it is installed.

The output kind `scratch` joins the close's kinds, and the doctor order's mail
gains the check `scratch-share`; both are the commands' public lines.
