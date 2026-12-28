# 75. Whoever finishes a piece of work clears it, on their word, and nothing guesses what is finished

Date: 2026-12-28

## Status

Proposed

Amends ADR [30](0030-what-merged-work-leaves-is-removed-by-the-step-that-confirms-the-merge.md)
and ADR [39](0039-a-closed-change-s-scratch-is-removed-and-a-filling-share-is-told.md).
ADR [11](0011-discarded-work-is-deleted-not-archived.md) stands.

## Context

[ADR 0030](0030-what-merged-work-leaves-is-removed-by-the-step-that-confirms-the-merge.md)
gave the removal of merged work to one program with three entries, the third a
sweep that found leftovers later. The sweep had to work out from names, stored
paths and merge records what was finished, and four times it removed something
in use. The program grew to five thousand lines, and most of them served the
looking back.

The operator decided on 2026-12-27 that the place is cleared by whoever
finishes the piece, and that the operator's work is safe the whole time.

## Decision

One program, `weforge-clear`, clears one piece as it ends: a hand's, a build or
a feature. Its caller says how the piece ended. It finds the piece's folders by
their fixed names and by Git's lock, `piece <bead or alias>`, and its scratch
as `<scratch>/<slug>/` and nothing else. Work leaves a branch only where it is
seen to have landed or where the caller gave it up in writing. What it leaves is
named, and the bead stays open with the Mayor until nothing is left. Nothing
looks over the city for leftovers.

The design is
[piece-end clearing](../superpowers/specs/2026-12-27-piece-end-clear-design.md).
[The command's help](../../commands/clear/help.md) says what it does.

Against ADR 0030: the proof of a landing no longer asks the merged head to be
the tip or the tested commit alone, since a commit found on the default branch
under another number with the same change, author and author's date has landed
too. The sweep and the doctor check `left-behind` are no longer run, a removed
rig's store processes are stopped by hand, and `weforge-pin` prunes the pack
cache after a move.

Against ADR 0039: a piece's scratch is the one directory named for its slug,
removed by the piece's clear. No entry is matched by the start of its name, and
no sweep removes what a closed feature left.

## Consequences

A folder made with no lock and no known name is found by nobody until the
scratch or the disk fills. A piece whose ender dies before its clear waits for
the Mayor, who finds it by its open bead.

The old command stays installed until the builds started before this change
have ended, as the way back. It no longer deletes the refs that park a task's
earlier attempts when it closes a build.
