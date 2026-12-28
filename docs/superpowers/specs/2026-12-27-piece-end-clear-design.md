# Each piece of work is cleared as it ends

Date: 2026-12-27

Slug: piece-end-clear

Home: weforge-method

Status: derived in the city by the hand piece-end-clear, on Claude Opus 5.6
(`claude-opus-5-6`), from the operator's decision of 2026-12-27 15:02Z and the
Mayor's charge of the same day. Reviewed by Codex on GPT-6.2 Sol
(`gpt-6.2-sol`), which found it not ready; its findings are answered at the end.

Sources: weforge-method at `90f68e1c`; Gas City at `v1.5.1`; the 489 logs that
closes of hands wrote from 18 November to 27 December; the city's stores and
Babbie's disk on 27 December, read only. Figures come from these.

## What it is for

Whoever finishes a piece of work leaves the place clear for the next, and no
work is lost in doing so.

Today `weforge-close` does this in two ways. One closes a single hand when its
work ends. It runs about 15 times a day, and the Mayor hears nothing of it. The
other, the sweep, goes over the whole city later and has to guess what is
finished. Four times it removed something that was in use. It kept 52 of 52 task
folders whose merge was on record, and on a busy day it was still reading after
25 minutes. The operator decided that the first way is rebuilt and the second
goes.

The new program is `weforge-clear`, run as `gc weforge-method clear`. It is good
when one command at the end of a piece leaves nothing of it behind, when what it
could not remove is named with the reason, and when someone new can read the
whole program in one sitting.

## The command

```sh
gc weforge-method clear [<piece>] --done "<what was done>" [--proposal <id>]
gc weforge-method clear [<piece>] --set-down "<why>"
gc weforge-method clear [<piece>] --given-up "<why>" [--proposal <id>]
```

`<piece>` is a bead, or a hand's alias. A hand leaves it out and means itself.

Whoever ends a piece knows how it ended, so they say it, and the program never
works it out:

| Word | Meaning | The bead |
| --- | --- | --- |
| `--done` | The work is finished | Closed with these words, and with `Merged as <commit>` where it merged |
| `--set-down` | It stops here and is not finished | Open again, assigned to the Mayor |
| `--given-up` | It will never land. The decision and its reason are written on the bead by the command itself | Closed with these words |

A bead that is already closed needs none of the three. A hand that holds no bead
has its words in the program's log alone.

**A bead closes only when nothing of its piece is left.** Where something stays,
the bead is the Mayor's, open, with a comment that names each thing and why. So
an open bead with an owner always stands behind what is left, and the same
command finishes the job later.

With no `<piece>`, the hand's alias must hold exactly one unclosed bead, or none.
The command answers 0 when all is clear or, for a hand that ends itself, when the
rest has been handed on; 1 when something is left; 2 when it refused and changed
nothing.

## The three kinds of piece

| | A hand's piece | A build | A feature |
| --- | --- | --- | --- |
| Named by | The hand's bead or alias | The part's bead | The epic |
| Ended by | The hand, as its last act, or the Mayor | Publish, as its last act, or the Mayor | The Mayor |
| May be cleared when | It says so | Its tasks are closed, and no step of its workflow is open but publish's own, which runs the clear | Every piece of it is closed |
| Session | The hand's | None. Its workers end by themselves | None |
| Folders | The hand's, any other it made, and its subagents' | Each task's, the delivery's and the build's files | Any still there |
| Branches | The slug's, here and on the forge | The proposal's, where the forge keeps one | The slug's, in every repository of the feature |
| Scratch | `<scratch>/<slug>/` | None of its own | `<scratch>/<slug>/` and the feature's publish evidence |

A task's folder ends with its part and not with the task, because the next task
starts from the last one's commit and publish reads the whole chain. A worker
that died leaves a folder with the task's name, which goes the same way.

A build that failed or was stopped has not ended. It can be resumed or slung
again from what lies there, so its folders stay and its part stays open with the
Mayor. It ends when it is published, or when the Mayor gives the part up.

Only finding the parts of a piece differs between the three. What is then asked
and done is one path for all.

A hand may work under its feature's own slug, as a brainstorm's hand does. Its
bead then carries that slug as a label, and an unlanded branch and the scratch
belong to the feature. They stay for the next phase and do not keep the bead
open. The record the command writes on the bead names the repository, so the
feature's end finds the branch.

## How a folder says whose it is

Nobody guesses from what a folder looks like. It says so in one of two ways:

1. **Its name**, for what the factory makes at a fixed path: a task's folder is
   the task's ID, and a build's files are `weforge-build.<slug>.<part number>`,
   which the part's bead records too.
2. **Git's own lock**, for every other worktree:
   `git worktree add --lock --reason "piece <bead or alias>"`. The hand command
   does this for the hand's folder, and locks one that it finds and reuses.
   Publish does it for the delivery folder, whose name is that of a helper which
   is later deleted. The hand's instructions give the same line for a second
   folder, in another repository for example. Of today's 256 folders 52 are such
   second folders that nothing ties to a piece.

So `git worktree list -v` says whose a folder is, and `gc bd show <bead>` whether
the piece is open. The hand's instructions and the reference say this in one
line. No program is needed for it.

The lock costs no code to keep. Git refuses to prune a locked worktree, or to
remove one with a single `--force`. It is a mark with some protection and not a
guarantee: a second `--force` removes it. A folder is locked in the same act that
makes it, so there is no moment at which a new hand's folder looks finished.

A worktree inside a folder of the piece belongs to the piece. That is where
Claude Code puts a subagent's. The harness removes one that holds no change, and
the hand takes in the rest before it ends.

A piece is **open** while its bead is not closed or, for a hand, while a session
runs under its alias.

## What happens at a clear

### First, before anything changes

Under the lock that also guards a hand's start, the program finds the piece's
session, folders, branches and commits. Any of these stops it, with every reason
named, and the session goes on as it was:

- a folder holds a change that no commit has;
- a folder stands at a commit that has not landed and is on no branch, so that
  removing the folder would lose it. `--given-up` answers this one;
- the hand holds another bead that is not closed;
- a session of another piece, or a process, works in one of the folders;
- the session under the alias started after this bead was closed. That is a new
  hand under an old name;
- the live session is another hand's, and neither the Mayor nor a person asks;
- the piece may not be cleared yet, by the table above.

One change is not the hand's. Gas City writes its hooks into
`.claude/settings.json`, which some repositories track. The hooks it writes stand
in the pack, in `overlay/per-provider/claude/.claude/settings.json`, beside its
own base. If the file equals its commit once exactly those entries are taken out,
it does not count. A hook that the hand wrote stays a change.

### Then it writes down what it will do

It puts one record on the bead, `weforge.clear`: how the piece ended, by whose
word, the session's ID, and each folder and branch with its repository and
commit. **In the same write the bead goes to the Mayor**, still in progress and
with nothing left on it by which a worker could be sent to it.

Both have a reason. Gas City gives up the work of a session that is closed: the
bead would stand open and unassigned, and anyone could take it. And a clearing
that is cut off is then a piece in the Mayor's hands which says what was to go.
Running the command again with the bead reads that record and goes on.

### Then it clears

**In front of whoever runs it, unless its own session is the one to end.** Then
the same program goes on in a systemd unit of the account, under the unit's name
`weforge-clear-<bead>`, which outlives the session and carries none of its names.
A second run for the same piece is refused by that name. Tried on 27 December: a
unit with only `PATH` and the city set reads the forge and the store.

1. **The session** is closed by the ID in the record, and the program waits until
   Gas City has let go of it, as below.
2. **The first look is taken again**, since the session could still write until it
   closed.
3. **The forge.** Where the piece is given up and its proposal is open, the
   proposal is withdrawn. A branch that landed or was given up is deleted there,
   on condition that it still stands at the recorded commit. Any other is pushed
   to the repository's own forge, and counts as kept there only when the forge
   shows that commit.
4. **The folders** are removed, an inner one before the one around it. Then the
   local branches and the refs that parked a task's earlier attempts, each only
   if it landed or was given up and still stands at the recorded commit.
5. **The scratch** is removed, unless an unclosed bead of another alias carries
   the slug. 16 of 527 slugs have been used under two aliases.
6. **For a build**, its convoy is closed by name. For any piece that landed, the
   repository's main checkout is moved forward where Git can do so by itself,
   since the rig's own sessions read their instructions there.
7. **The hand's record of its kind** goes, and **the bead** is settled, last.

**It stops at the first thing that fails**, and names that and everything after
it. All of that is still in place, and running it again goes on from there. A
thing that is only kept, such as a branch that has not landed, is no failure.

**A clearing that is cut off says so.** In front of the Mayor or of publish, it is
seen where it runs. The unit has a last command that systemd runs when the
program ends in any way but well, killed included, and which sends the Mayor the
bead. That was tried too. If the machine itself stops, the bead lies with the
Mayor, in progress, with its record.

The unit sends the Mayor one letter when something is left or a step failed.
When all is clear it sends nothing.

### The wait after a session closes

After 199 of 489 closes the folder came back, and after 45 the session did. Gas
City's controller works in passes. One that is under way when the session closes,
and the first full one that begins after it, can still write into the folder and
start the session again. The present program removes the folder at once and then
hunts it.

Gas City writes the start and the end of each pass into its trace, which is
always on. All 39 returns whose close could be matched to that trace, from 20 to
27 December, came before the end of the first full pass that began after the
close. A pass that only runs orders does not count. So the program waits for that
end, and for the end of every pass that was under way. It then closes a session
that came back, waits once more, and removes the folder once.

After those closes the wait would have been 68 seconds in the middle case and
768 in the longest. A fixed time would not do: of 17,752 passes one in a hundred
took longer than 183 seconds. After 20 minutes the program stops waiting, keeps
the folder and names it. If the session has been closed for longer than that
already, there is no wait.

`gc trace show` answers this and costs 20 seconds of one processor, so it is
asked once a minute at most. Why the next pass still holds a closed session is
not established. The rule rests on what was measured, and the drill tests it
again.

## How work is seen to have landed

A commit has landed when one of these holds. The forge's default branch is read
fresh each time:

1. the default branch contains it;
2. `--proposal` reads merged on the forge, and the head it merged at contains it;
3. each of its commits is on the default branch as the same change under another
   number, and none of them is a merge. `git patch-id --verbatim` compares them.

The third is new. Of 87 local branches that the first does not prove, it proves
43 of them. `git cherry` asks nearly the same, but it leaves out white space: it
takes `one two` for `onetwo`. The exact form proves the same 43. A merge commit
is not accepted, because what was settled in it could be lost.

A build's tasks are proved through the delivery. Publish records the commit it
took as the source, passes the proposal, and writes the merge on the part. A
task's commit has landed when that source contains it. One added later has not.
An attempt that a retry replaced is asked the same question as any other work.
If it did not land, its ref stays and is named, and the Mayor looks.

**Where nothing proves it, the branch stays.** It is pushed, named on the bead
and told to the Mayor. Someone looks. If the work did land in another shape, they
say so with `--given-up "landed as <commit>"`, which is a decision with a name
and a reason on record. The comment also holds the commit each removed branch
stood at.

`--given-up` is the written decision. The record names who gave the word, the
reason, and each commit it covers. A hand can give up its own piece; for any
other the Mayor or a person does. It never covers a change that no commit has:
whoever gives that up removes it in the folder first.

## Scratch without a sweep

One rule replaces the old name matching: **a piece's scratch is
`<scratch>/<slug>/` and nothing else.** The program removes that one directory
and never compares names. The hand command makes the directory and prints its
path, so that using it is easier than not.

The city's early word at 70 percent stays; the watcher gives it. The host's own
check at 80 percent stays too. What lies outside a piece's directory is then the
business of whoever put it there, and the word at 70 percent is what brings the
Mayor to it.

## The line to the one watcher

As the charge draws it, and it holds. The watcher names a piece whose session is
gone, and the Mayor runs this program with that bead. Two facts for that design:

- a piece that is being cleared is the Mayor's from before its session closes, so
  the watcher does not take it for one that lost its session;
- a hand with no bead is no piece to the watcher. The Mayor clears it by alias.

From the bead alone the program finds the alias (the assignee, or the record of
an earlier clear), the session (by the alias), the folders (by name and lock,
under the two places where the city keeps worktrees), the branches (those the
folders are on, and the slug's), and the scratch (the slug). A proposal is needed
only where a merge changed the commits so far that the third proof fails.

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
| Local branches in eight repositories | 145 | 58 are contained and 43 proved by their changes. 44 are read one by one |
| Scratch of open pieces | 97 entries, 8.4 GiB | Stay |
| Scratch of closed pieces | 77 entries, 2.4 GiB | Remove |
| Scratch that names no piece | 161 entries, 3.0 GiB | Read one by one |
| The scratch archive | 1.0 GiB | Stays. It is kept on purpose |

**One upkeep hand settles it once**, charged by the Mayor when the new program
has proved itself. It counts again, clears what a piece answers for with the new
command, and puts the rest on its bead: one line for each, with whose it seems
to be, whether it landed, whether anything uses it, and what should become of
it. The Mayor decides those, and the hand removes them itself. That covers the
scratch under older, longer names, which the new command does not know. What is
the operator's own follows their decision of 22 December: only where nothing of
theirs uses it, with a full copy first and a word afterwards.

## Who calls the old program, and where each goes

| Caller | Change |
| --- | --- |
| The hand's instructions | The last act is `clear --done`, `--set-down` or `--given-up`. The line for a second folder and the scratch rule come in |
| `commands/hand` | Takes its start lock in every city, not only in one with a policy table. Locks the folder, makes the scratch directory, and writes a session's own file names into the repository's ignore list, which the sweep did |
| Publish's two pointers | `clear <part> --done … --proposal <id>`. The two records of the close's output go, since the bead holds the outcome |
| Publish's proposal step | Locks the delivery folder with the part's ID |
| `ship`, `forge`, `loop`, `design-desk` | The new command. In `loop`'s table a hand's piece is closed by its clear |
| The Mayor's instructions | The new command; the epic's end is `clear <epic> --done <evidence>` |
| The doctor's check `left-behind` | Goes. The feature's clear refuses while something is open and names what is left. The pin's list of the program's files changes with it |
| The scratch letter in the wake | Names the owner's clear and not the sweep |
| After `gc rig remove` | One line in the Mayor's instructions: find the rig's store processes by its path and stop them. 100 lines of code served this rare act |
| The pack cache's pruning | `weforge-pin` calls it after a move, which is what leaves an old clone |
| Gas City's orders | None calls the close or its sweep |
| The city's own `AGENTS.md` | Its paragraph on closing a hand, in that repository, at the change-over |
| `docs/reference.md`, `docs/roadmap.md`, `docs/delivery.md`, the ledger of departures | The new command |
| weforge-commons ADR 0032 | Names the program. A change there cites the operator's decision |
| The modules that borrow helpers from `src/close.rs` | The helpers move to a small module of their own, unchanged |

## The findings read as evidence

| Finding | Does this end it, once built? |
| --- | --- |
| wm-7pwmoq: merged work is kept | Yes for its four causes. Folders are found by name and lock and not by a stored path; renumbered commits are proved; build files go with their part; scratch has one name |
| wm-mdfjrq: a hand made during a sweep can lose its folder | Yes, when the sweep is no longer run. Until then the lock stops its removal of the folder, but not of a forge branch |
| wm-0mq3h: the check outlives its time | Yes. The check goes |
| wm-2ywivp: a one-word slug is passed over | Yes. No shape of a slug is tested |
| wm-4azvo1: a comment names the wrong document | Yes. The code goes |
| wm-wzqmpx: a hand that closes itself is started again | What it leaves, yes: the stray session is closed before the folder goes. Its cause stays in Gas City |
| wm-jwdp50: a close is refused over Gas City's hooks | Yes |
| wf-pc0m: a dead worker's folder is left | Yes where the part ends. While a failed build can be resumed its folder stays, with an open part behind it |
| wf-dt8i: commits only on Babbie's disk | At a piece's end, yes. A handoff, a suspension and a restart are not ends, so that half stays open |

## What this leaves out

- **Any later look over everything**, and any list of every folder. A folder made
  with no lock and no known name stays until the disk's early word.
- **A trial mode.** The first look already refuses before anything changes.
- **Files that a repository's own rules ignore.** By that rule they are not work,
  and they go with the folder, as when Git removes a clean worktree. The same
  holds for a session's own directories, such as `.claude`. The hand's
  instructions say so.
- **Going on past a failed step.** It stops, and is run again.
- **Settings.** The limits are constants with their reasons.

## Size

Lines with comments, without tests. These are limits and not forecasts.

| Part of `src/clear.rs` | Lines | Why it is there |
| --- | --- | --- |
| Command and words | 65 | |
| Finding the piece | 100 | The one place where the three kinds differ |
| Finding its folders and branches | 50 | Name, lock, inner worktrees |
| The first look | 100 | Every reason that would lose work or stop someone |
| Landed | 55 | The three proofs. The first two exist in `src/merged.rs` |
| The record | 30 | A clearing that was cut off can be finished |
| The unit | 35 | The program outlives its session |
| Session and wait | 55 | |
| Forge, folders, branches | 85 | |
| Scratch, convoy, checkout | 45 | |
| The bead and the letter | 80 | Close it, or name what is left |
| **Together** | **700** | |

What goes: 5,069 lines of the close, of which about 200 are the shared helpers
that move, 8,073 lines of its tests, and the `left-behind` check with its own.
The hand command grows by about 40 lines. Tests of the new program are held to
900 lines.

The tests run on real Git repositories in a temporary directory, with a false
`gc`, `weforge-forge` and `systemd-run`. Each sentence of the charge's list has
one, and so has each thing the review found: a change of white space only, a
branch that moved after it was proved, a hook of the hand's own, a commit added
after publish took its source, a parked attempt that did not land, a slug under
two aliases, a session that comes back. What rests on Gas City itself, the wait
and the giving up of a closed session's work, only the drill can prove.

## Changing over

1. **Beside the old one.** The new command and the lock come in together with the
   texts that name the command, and the check `left-behind` goes, since it runs
   the sweep. From then on nobody runs the old sweep. A hand that started before
   has no lock, and the new command finds its folder by its name, as it finds an
   older delivery folder by its helper's record.
2. **A drill in a throwaway city**: a hand that ends itself, one whose session was
   killed, one with a change not committed, a build whose merge renumbered its
   commits, a build with a replaced attempt, a unit killed half way, a new hand
   under the same name, a feature, and the way back with a hand and a build under
   way.
3. **What proves it.** 50 hands, 3 builds and 1 feature cleared in the live city,
   with no folder of theirs left, no landed branch of theirs on the forge, and no
   bead of theirs open without a comment that says why. The Mayor reads the first
   five itself.
4. **The settling** of what lies there today.
5. **The old one goes**: its code, its tests and its 489 logs. First every build
   that was slung before step 1 has ended, because its steps still name the old
   command.

**The way back**, until step 5, is the old command, still installed, after
`git worktree unlock <folder>`. The texts go back by reverting one commit, once
no unit `weforge-clear-*` is running. After step 5 it is a revert of the removal.

## Choices

Each with the option not taken.

1. **The caller says how the piece ended.** The program could close the bead when
   it sees a merge. But a hand that died after the first of two merges looks the
   same as one that finished.
2. **Git's lock carries the owner.** A file in the folder or a table in the city
   would hold more. Both need code to keep them true, and neither stops another
   tool.
3. **The bead goes to the Mayor first and closes last.** Left with the hand until
   the end, it would be given up by Gas City when the session closes.
4. **A bead that is set down goes to the Mayor by name.** Left unassigned, it
   stands in the ready list, where any session that asks for work would find it.
5. **Unlanded work keeps the bead open even under `--done`**, unless the branch is
   the feature's. For a design made as a piece of its own the Mayor then closes
   one bead by hand once the building has taken the branch over.
6. **The wait follows Gas City's own trace.** A mend in Gas City would be better
   in principle. It is a patch to carry through every release, for a wait that
   nobody sits through. If the trace changes its form, the folder stays and is
   named.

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

## The review

Codex, `gpt-6.2-sol` at high effort by the run's own record, read the first
version (`36d601b0`) with the charge, the code and Gas City's source. It judged
it not ready, with 26 findings.

**Taken**, and now in the text: the wait by a real signal in place of 150 seconds
(20); the comparison of commits that minds white space (6); tasks and replaced
attempts proved one by one (7); local refs deleted only at the proved commit (8);
the session bound by its ID, and the start lock in every city (9); scratch kept
while another alias uses the slug (10); the bead taken from the session before it
closes (11); the proposal withdrawn before work is given up (12); the written
record, and the word when a unit is cut off (13, 14, 25); builds that failed or
were stopped (15); the unsaved named, and the push confirmed (16); the older
scratch (17); the exact claims on each finding, the lock and the letter (18, 21,
23); the change-over with work under way (19); the convoy by name (22); the size
counted again (24); the delivery folder's owner (26). Only Gas City's own hooks
are excepted (4). `--list`, the unit for every caller, and the texts on trial
mode and tree comparison went (3).

**Not taken:**

- *Drop the step that moves the main checkout forward* (2). The rig's sessions
  read their project instructions there, and no other program does it after a
  hand's merge. It is about ten lines on a helper that the pin uses as well.
- *Look into ignored files* (5). Most are build output, and a list that names them
  at every clear would be read by nobody.
- *A guard on every resource at each place that makes one* (10, 26). A build is
  cleared only when no step of its workflow but publish is open, so no worker can
  still enter its folders. A hand's folder is covered by the start lock and the second look.
- *A given-up decision that lists its commits beforehand* (12). The command
  itself records the commits, the person and the reason in one write.
- *Leave the old logs* (3). They are what the old program leaves behind.
