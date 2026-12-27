# Each piece of work is cleared as it ends

Date: 2026-12-27

Slug: piece-end-clear

Home: weforge-method

Status: derived in the city by the hand piece-end-clear, on Claude Opus 5.6
(`claude-opus-5-6`), from the operator's decision of 2026-12-27 15:02Z and the
Mayor's charge of the same day. Not yet reviewed.

Sources: weforge-method at `90f68e1c`; Gas City at `v1.5.1`; the 489 logs that
closes of hands wrote from 18 November to 27 December; the city's stores and
Babbie's disk on 27 December, read only. Figures come from these.

## What it is for

Whoever finishes a piece of work leaves the place clear for the next, and no
work is lost in doing so.

Today `weforge-close` does this in two ways. One closes a single hand when its
work ends. It runs about 15 times a day, and the Mayor hears nothing of it. The
other, the sweep, goes over the whole city later and has to guess what is
finished. Four times it removed something that was in use. It kept
52 of 52 task folders whose merge was on record, and on a busy day it was still
reading after 25 minutes. The operator decided that
the first way is rebuilt and the second goes.

The new program is `weforge-clear`, run as `gc weforge-method clear`. It is good
when one command at the end of a piece leaves nothing of it behind, when what it
could not remove is named with the reason, and when someone new can read the
whole program in one sitting.

## The command

```sh
gc weforge-method clear [<piece>] --done "<what was done>" [--proposal <id>]
gc weforge-method clear [<piece>] --set-down "<why>"
gc weforge-method clear [<piece>] --given-up "<why>" [--proposal <id>]
gc weforge-method clear --list
```

`<piece>` is a bead, or a hand's alias. A hand leaves it out and means itself.

Whoever ends a piece knows how it ended, so they say it, and the program never
works it out:

| Word | Meaning | The bead |
| --- | --- | --- |
| `--done` | The work is finished | Closed with these words, and with `Merged as <commit>` where it merged |
| `--set-down` | It stops here and is not finished | Open again, assigned to the Mayor |
| `--given-up` | It will never land. The decision and its reason are written on the bead by the command itself | Closed with these words |

A bead that is already closed needs none of the three.

**A bead closes only when nothing of its piece is left.** Where something stays,
the bead goes to the Mayor, open, with a comment that names each thing and why.
So an open bead always stands behind what is left, and the same command finishes
the job later.

`--list` prints every folder with the piece it belongs to and whether that piece
is open, closed or not known. It changes nothing.

## The three kinds of piece

| | A hand's piece | A build | A feature |
| --- | --- | --- | --- |
| Named by | The hand's bead or alias | The part's bead | The epic |
| Ended by | The hand, as its last act, or the Mayor | Publish, as its last act, or the Mayor | The Mayor |
| Session | The hand's | None. Its workers end by themselves | None. Every piece of it must be closed first |
| Folders | The hand's, any other it made, and its subagents' | Each task's, the delivery's and the build's files | Any still there |
| Branches | The slug's, here and on the forge | The proposal's, where the forge keeps one | The slug's, in every repository of the feature |
| Scratch | `<scratch>/<slug>/` | None of its own | `<scratch>/<slug>/` and the feature's publish evidence |

A task's folder ends with its part and not with the task, because the next task
starts from the last one's commit and publish reads the whole chain. That
answers for a worker that died too: its folder carries the task's name and goes
with the part.

A hand may work under its feature's own slug, as a brainstorm's hand does. Its
bead then carries that slug as a label, and an unlanded branch and the scratch
belong to the feature. They stay for the next phase and do not keep the bead
open. The command records the repository on the bead, so that the feature's end
finds the branch.

## How a folder says whose it is

Nobody guesses from what a folder looks like. It says so in one of two ways:

1. **Its name**, for what the factory makes at a fixed path: a task's folder is
   the task's ID, a hand's is `weforge-method.<slug>`, a build's files are
   `weforge-build.<slug>.<part number>`, which the part's bead records too. The
   delivery folder is named by a helper that is later deleted from the store. It
   becomes `publish-<part's ID>`.
2. **Git's own lock**, for every worktree that a session makes:
   `git worktree add --lock --reason "piece <alias>"`. The hand command does this
   for the hand's folder. The hand's instructions give the same line for a second
   folder, in another repository for example. Of today's 256 folders 52 are such
   second folders that nothing ties to a piece.

The lock costs no code to keep. `git worktree list` shows the reason, and Git
refuses to remove or prune a locked worktree even with `--force`. A folder is
locked in the same act that makes it, so there is no moment at which a new hand's
folder looks finished.

A worktree inside a folder of the piece belongs to the piece. That is where
Claude Code puts a subagent's. The harness removes one that holds no change, and
the hand takes in the rest before it ends.

A piece is **open** while its bead is not closed or, for a hand, while a session
runs under its alias.

## What happens at a clear

### First, in front of whoever runs it

These are looked at before anything changes. Any of them stops the command, with
every reason named, and the session goes on as it was:

- a folder holds a change that no commit has;
- a folder stands at a commit that has not landed and is not on the piece's
  branch, so that removing the folder would lose it;
- the hand holds another bead that is not closed;
- a session of another piece works in one of the folders;
- the session under the alias started after this bead was closed. That is a new
  hand under an old name;
- the live session is another hand's, and neither the Mayor nor a person asks;
- for a feature, a piece of it is still open.

One change is not the hand's. Gas City writes its hooks into
`.claude/settings.json`, which some repositories track. If that file equals its
commit once the key `hooks` is taken out of both, it does not count.

### Then, on its own

The command hands the rest to a systemd unit of the account and returns. The
unit outlives the session it ends, carries none of the session's names, and
keeps its own log. A second run for the same piece is refused by the unit's
name. Tried on 27 December: a unit with only `PATH` and the city set reads the
forge and the store.

1. **The session** is closed by its ID. The program then waits until 150 seconds
   have passed in which no session ran under the alias. If one comes back, it is
   closed and the wait begins again, five times at most.
2. **The folders are looked at again**, since the session could still write until
   it closed. A process that still works in one keeps it.
3. **The forge.** A landed branch is deleted there, on condition that it still
   stands where it was proved. One that has not landed is pushed, so that no
   commit is only on this disk.
4. **The folders** are removed, then the local branch if it landed or was given
   up, and the refs that parked a task's earlier attempts.
5. **The scratch** is removed.
6. **For a build**, Gas City's check closes the finished convoy. For any piece
   that landed, the repository's main checkout is moved forward where Git can do
   that by itself.
7. **The bead** is settled, last.

**It stops at the first thing that fails.** Everything after that point is still
in place, and running it again goes on from there.

**A clearing that is cut off says so by itself**, because the bead comes last.
Until then the piece is still in progress, held by a hand that has no session.
That is exactly what the one watcher tells the Mayor of.

The program sends the Mayor one letter when something is left or a step failed.
When all is clear it sends nothing.

### Why the wait, and why once

After 199 of 489 closes the folder came back, and after 45 the session did. The
cause is in Gas City. A pass of its controller that is already running holds the
picture from before the close. It writes into the folder and sometimes starts the
session again. In the 24 cases that could be measured, the last such write came
at most 124 seconds after the close. The present program removes the folder at
once and then hunts it. The new one waits first and removes it once.

A mend in Gas City would be a patch to carry through every release, for a wait
nobody sits through. The hand's start lock is held throughout, so a new hand of
the same name cannot start in between.

## How work is seen to have landed

A commit has landed when one of these holds. The forge's default branch is read
fresh each time:

1. the default branch contains it;
2. `--proposal` reads merged on the forge, and the head it merged at contains it;
3. each of its commits is on the default branch as the same change under another
   number, and none of them is a merge. `git cherry` says this.

The third is new. Of 87 local branches that the first does not prove, it proves
43 of them. Comparing the merged trees as well would have proved none more, so that is
left out. A merge commit is not accepted because `git cherry` passes over it, and
what was settled in it could be lost.

A build's tasks are proved by their part. Publish passes the proposal, the
delivery's commit is proved as above, and the merge is written on the part before
anything goes. The tasks' own commits were the delivery's source.

**Where nothing proves it, the branch stays.** It is pushed, named on the bead
and told to the Mayor. Someone looks. If the work did land in another shape, they
say so with `--given-up "landed as <commit>"`, which is a decision with a name
and a reason on record. The comment also holds the commit each removed branch
stood at.

`--given-up` covers commits and never a change that no commit has. Whoever gives
up such a change removes it in the folder first.

## Scratch without a sweep

One rule replaces the old name matching: **a piece's scratch is
`<scratch>/<slug>/` and nothing else.** The program removes that one directory
and never compares names. The hand command makes the directory and prints its
path, so that using it is easier than not.

The city's early word at 70 percent stays; the watcher gives it. The host's own
check at 80 percent stays too. What lies outside a piece's directory is then the
business of whoever put it there. The letter names the largest entries by
`du`, as today.

## The line to the one watcher

As the charge draws it, and it holds. Three facts for that design:

- a piece is without a session for about 3 to 5 minutes while it is cleared. The
  watcher tells of a lost session only at its second run, 5 minutes later. A
  clear that is still running then has a unit named `weforge-clear-<bead>`, and
  the Mayor's run is refused by that name;
- a hand with no bead is no piece to the watcher. The Mayor clears it by alias;
- a build's clearing that is cut off leaves the part open with its merge
  recorded. No session holds it, so the watcher does not see it. The feature's
  clear refuses until that part is closed, and names it.

From the bead alone the program finds the alias (the assignee), the session (by
alias), the folders (by name and lock), the branch (the slug) and the scratch
(the slug). A proposal is needed only where a merge changed the commits so far
that `git cherry` cannot tell.

## What lies there today

Counted on 27 December, read only.

| | Count | What becomes of it |
| --- | --- | --- |
| Task folders of a merged and closed part | 35 | Clear the part |
| Task folders of a part still open | 5 | Stay, and go with the part |
| Build files of an open feature | 87 | Stay, and go with their parts |
| Build files of a closed feature | 13 | Clear the part |
| Delivery folders | 2 | Clear the part |
| Hands' folders | 16 | 7 are open. 9 have a closed bead or none: clear each by bead or alias |
| Folders Gas City keeps for the hand role itself | 8 | Stay. It makes them again |
| Second folders with no piece, 37 of them landed | 52 | Read one by one |
| Folders that are not worktrees, most of them older projects' | 38 | Read one by one. For those that are the operator's own a list goes to them through the liaison |
| Local branches in eight repositories | 145 | 58 are contained and 43 proved by `git cherry`. 44 are read one by one |
| Scratch of open pieces | 97 entries, 8.4 GiB | Stay |
| Scratch of closed pieces | 77 entries, 2.4 GiB | Remove |
| Scratch that names no piece | 161 entries, 3.0 GiB | Read one by one |
| The scratch archive | 1.0 GiB | Stays. It is kept on purpose |

**One upkeep hand settles it once**, charged by the Mayor when the new program
has proved itself. It works from `--list`, clears what a piece answers for with
the new command, and puts the rest on its bead with what it saw in each. The
Mayor decides those from the list. What is the operator's own follows their
decision of 22 December: only where nothing of theirs uses it, with a full copy
first and a word afterwards.

## Who calls the old program, and where each goes

| Caller | Change |
| --- | --- |
| The hand's instructions | The last act is `clear --done`, `--set-down` or `--given-up`. The line for a second folder and the scratch rule come in |
| `commands/hand` | Locks the folder, makes the scratch directory, and writes a session's own file names into the repository's ignore list, which the sweep did |
| Publish's two pointers | `clear <part> --done … --proposal <id>`. The two records of the close's output go, since the bead holds the outcome |
| Publish's proposal step | The delivery folder's name |
| `ship`, `forge`, `loop`, `design-desk` | The new command. In `loop`'s table a hand's piece is closed by its clear |
| The Mayor's instructions | The new command; the epic's end is `clear <epic> --done <evidence>` |
| The doctor's check `left-behind` | Goes. The feature's clear refuses while something is open and names what is left |
| The scratch letter in the wake | Names the owner's clear and not the sweep |
| After `gc rig remove` | One line in the Mayor's instructions: find the rig's store processes by its path and stop them. 100 lines of code served this rare act |
| The pack cache's pruning | `weforge-pin` calls it after a move, which is what leaves an old clone |
| Gas City's orders | None calls the close or its sweep |
| The city's own `AGENTS.md` | Its paragraph on closing a hand, in that repository, at the change-over |
| `docs/reference.md`, `docs/roadmap.md`, `docs/delivery.md`, the ledger of departures | The new command |
| weforge-commons ADR 0032 | Names the program. A change there cites the operator's decision |
| The modules that borrow helpers from `src/close.rs` | The helpers move to a small module of their own, unchanged |

## The findings read as evidence

| Finding | Does this end it? |
| --- | --- |
| wm-7pwmoq: merged work is kept | Yes. Folders are found by name and lock and not by a stored path; `git cherry` proves the renumbered; build files go with their part; scratch has one name |
| wm-mdfjrq: a hand made during a sweep can lose its folder | Yes, and on the first day: the lock stops the old sweep too |
| wm-0mq3h: the check outlives its time | Yes. The check goes |
| wm-2ywivp: a one-word slug is passed over | Yes. No shape of a slug is tested |
| wm-4azvo1: a comment names the wrong document | Yes. The code goes |
| wm-wzqmpx: a hand that closes itself is started again | Yes, as far as it shows. The stray session is closed before the folder goes. Its cause stays in Gas City |
| wm-jwdp50: a close is refused over Gas City's hooks | Yes |
| wf-pc0m: a dead worker's folder is left | Yes. It goes with its part |
| wf-dt8i: commits only on Babbie's disk | At a piece's end, yes. A handoff, a suspension and a restart are not ends, so that half stays open |

## What this leaves out

- **Any later look over everything.** A folder made with no lock and no known
  name stays until someone reads `--list`. The bound is the disk's early word.
- **A trial mode.** The first look already refuses before anything changes, and
  one named piece needs no list to compare.
- **The ref that kept history an owner replaced.** No repository holds one. If
  the delivery's commit is not proved, the build's folders stay and are named.
- **Moving hand by hand past a failed step.** It stops, and is run again.
- **Settings.** The wait and the limits are constants with their reasons.

## Size

Lines with comments, without tests. These are limits and not forecasts.

| Part of `src/clear.rs` | Lines | Why it is there |
| --- | --- | --- |
| Command and words | 60 | |
| Finding the piece | 100 | Bead or alias; its slug, session, tasks and pieces |
| Finding its folders | 60 | Name, lock, nested worktrees |
| The first look | 90 | Every reason that would lose work or stop someone |
| Landed | 40 | The three proofs. The first two exist in `src/merged.rs` |
| The unit | 30 | The program outlives its session |
| Session and wait | 45 | |
| Forge, folders, branches | 80 | |
| Scratch, parked refs, convoy, checkout | 50 | |
| The bead and the letter | 85 | Close, hand to the Mayor without a route left on it, name what is left |
| The list | 50 | Whoever looks at a folder can tell |
| **Together** | **690** | |

What goes: 5,069 lines of the close, of which about 200 are the shared helpers
that move, 8,073 lines of its tests, and the `left-behind` check with its own.
The hand command grows by about 30 lines. Tests of the new program are held to
900 lines.

The tests run on real Git repositories in a temporary directory, with a false
`gc`, `weforge-forge` and `systemd-run`. Each sentence of the charge's list has
one: unlanded work stays, on every one of the three words; the renumbered branch
goes; a session of another piece, a new hand under an old name, and a second open
bead each stop it; a session that comes back is closed; a stop at each step can
be run again to the end; a bead handed back carries no route; what is left is on
the bead with its reason.

## Changing over

1. **Beside the old one.** The new command and the lock come in together with the
   texts that name the command, so every new hand ends the new way. From then on
   the old sweep is not run. A hand that started before has no lock, and the new
   command finds its folder by name.
2. **A drill in a throwaway city**: a hand that ends itself, one whose session was
   killed, one with a change not committed, a build whose merge renumbered its
   commits, a unit killed half way, a new hand under the same name, a feature.
3. **What proves it.** 50 hands, 3 builds and 1 feature cleared in the live city.
   `--list` then shows no folder of theirs, the forge no landed branch of theirs,
   and no bead of theirs is open without a comment that says why. The Mayor reads
   the first five itself.
4. **The settling** of what lies there today.
5. **The old one goes**: its code, tests, check and its 489 logs.

**The way back**, until step 5, is the old command, still installed, after
`git worktree unlock <folder>`. The texts go back by reverting one commit. After
step 5 it is a revert of the removal.

## Choices

Each with the option not taken.

1. **The caller says how the piece ended.** The program could close the bead when
   it sees a merge. But a hand that died after the first of two merges looks the
   same as one that finished.
2. **Git's lock carries the owner.** A file in the folder or a table in the city
   would hold more. Both need code to keep them true, and neither stops another
   tool.
3. **The bead is settled last.** Settled first, it would lower the chance that a
   session comes back. But then a clearing that is cut off would look finished.
4. **Always a unit, also when the Mayor runs it.** In front of the Mayor it would
   show each step. It would also hold a turn for three minutes and be a second
   way through the program.
5. **A bead that is set down goes to the Mayor by name.** Left unassigned, it
   stands in the ready list, where a session that a person asks what to take
   would find it.
6. **Unlanded work keeps the bead open even under `--done`**, unless the branch is
   the feature's. For a design made as a piece of its own the Mayor then closes
   one bead by hand once the building has taken the branch over.
7. **It stops at the first failure.** The old program went on and did what it
   could. Going on leaves more cleared and is harder to reason about, and a
   second run costs nothing.

## How to cut the building

Three parts, in order.

1. **The program and its callers.** The helpers' move, `weforge-clear`, the hand
   command's lock, the delivery's name, the instructions and skills, and the
   drill. It brings the ADR of this decision, which amends ADR 0030 and ADR 0039.
   ADR 0011 stands. A hand can build it as one patch.
2. **The settling of today's**, by an upkeep hand, once the proof of step 3 above
   is on the bead. No code.
3. **The removal** of the old program, its tests, the check and the last texts.

Part 1 changes what weforge-method's programs are built from, so it merges only
after the Mayor has confirmed Babbie's restart of 28 December.
