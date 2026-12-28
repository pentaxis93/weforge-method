# 30. What merged work leaves is removed by the step that confirms the merge

Date: 2026-11-15

## Status

Proposed

Amends ADR [11](0011-discarded-work-is-deleted-not-archived.md).

Amended 2026-11-30 by [ADR 0039](0039-a-closed-change-s-scratch-is-removed-and-a-filling-share-is-told.md): the sweep also removes what a closed change keeps under the environment's scratch directory.

Amended 2026-12-28 by [ADR 0075](0075-whoever-finishes-a-piece-clears-it-on-their-word-and-nothing-guesses-what-is-finished.md): whoever finishes a piece clears it, and no sweep looks back.

## Context

[ADR 0011](0011-discarded-work-is-deleted-not-archived.md) decided that what a
project does not keep is deleted. It gave the rule and no command, and it was
written for work that is discarded. Work that merges leaves as much behind, and
nothing owned its removal. A dispatched part left its delivery worktree, an item
worktree for each task with the refs that park its commits, a working directory,
an open convoy and an open part. A hand left its session, its worktree and the
directory Gas City writes after the worktree is gone, a local branch and a
branch on the forge. A removed rig left its store processes running. A session's
own files, the directories it makes at the top of a checkout, showed in that
checkout's status and could reach a patch.

Each leftover was harmless and each was removed, when it was removed, by whoever
noticed it. The cost was a worktrees directory no one could read, a status that
hid real changes, and a city that grew with every merge. The change that made
this decision is named `clean-close`.

The arc's principles govern the answer. A distribution supplies the minimum
glue, first seeking what Gas City already does. Users adapt to the system. A
close removes only what it can prove is merged or empty, lists what it leaves
and why, and removes work that will never merge only on a decision someone
recorded. No timer, name or age decides that work is finished.

## Decision

The step that confirms a merge removes what the work left. For a dispatched
part that step is the build's last, the publish pointer. For a hand it is the
last step of whichever form merged its work. Both run one program of the pack,
`weforge-close`, run as `gc weforge-method close`, with three entries:

- `close build <build root>` removes the delivery worktree, each item worktree
  of the convoy with its parked refs, and the build's working directory. It
  closes the convoy and brings the rig's checkout level with the merge. It
  closes the part with the reason `Merged as <commit>` when no bead beneath it
  is open, and otherwise records the merge on the part and leaves it open for
  whoever closes its last task.
- `close hand <rig|city> <slug>` closes the hand's session, removes its
  worktree and the directory left at its path, deletes the local branch and the
  branch on the forge, and brings the main checkout level. A session that closes
  itself runs the close from a process it has left behind, so the close outlives
  the session.
- `close sweep [--dry-run]` does the same for work that already merged, and
  stops the store processes of a scope that is neither the city's nor a rig's,
  and prunes the pack cache's clones that no city pins. It also writes the names
  of a session's files into the clone's own ignore list, once, so they never
  show as untracked or reach a patch. The doctor check `left-behind` runs its
  dry run.

The proof is the forge's. A build is merged when the proposal reads merged at
the commit the build tested, with a merge commit and passing or absent checks. A
hand is merged when the forge's default branch contains its tip, or when its
proposal reads merged at that tip. Every read and every removal on a forge goes
through `weforge-forge`, which gains `delete-ref` and `branches`. A branch on the
forge is deleted under a lease on the tip it was proved at.

Every entry prints a line for each thing it removed and each thing it left, with
the reason. The sweep never removes a worktree whose session is open, a worktree
of an open task, or a commit that is not on the default branch, but for a merged
build's item worktrees, since a rebased delivery leaves their commits off the
default branch and what was not committed was not delivered. For the same reason
`close build` removes the delivery worktree and the convoy's item worktrees
whatever they hold. `close hand` closes the hand's session before it removes the
hand's worktree. A hand's worktree must hold no change to a tracked file and no
file that is not a session's own. An entry run again skips what is gone, and a
failed step does not stop the later ones.

`--discard` on `close build` and `close hand` is ADR 0011's rule given its
command. It skips the proof of a merge, withdraws an open proposal first, and
removes what the work left whatever its tip, which for a hand includes the
local branch and the branch on the forge, under the lease. The decision is
recorded on the bead the work belongs to before the command runs.
For a build it closes the convoy and leaves the part and its tasks open, because
the decision may give the part up or plan it again and only its author knows
which. For a hand it keeps the clean-worktree rule, since a decision about a
branch does not discard a change no commit holds.

Four pieces of this are glue Gas City lacks and should have. Each is named so in
the pack's documents and retires at the pin bump that brings upstream's own:

- a reclaim of the worktrees that formulas make at `<rig>/worktrees/`;
- a rig's removal that stops its scope's store processes;
- a convoy's close that holds, or is tried again, when its last child closes;
- a session's own files kept out of its checkout's status.

## Consequences

A merge leaves a repository, a rig's worktrees directory and the city as they
were before the work began, and the doctor check says when one does not. The
Mayor reads the check before it closes a change's epic, and runs the sweep once
when this change is delivered and after a rig is removed.

`weforge-stop` is unchanged: a stopped build keeps its worktrees, tasks and
convoy for the same convoy's re-sling, and a build given up is closed with
`close build --discard`.

The sweep's look at a directory Gas City writes late, and the close from inside
a session, rest on how Gas City behaves today. The look-again lasts as long as
the city sets, and a drill measures it. They are the first thing to read when a
directory comes back.

weforge-commons records the same rule for every repository a session works in.
This record is the pack's part of it.
