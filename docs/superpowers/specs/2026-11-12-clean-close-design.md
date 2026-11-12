# Clean close: nothing is left behind when work merges

Date: 2026-11-12. Status: approved by the operator on 2026-11-12, after an
outside review and one round of changes. Amended the same day at the
brainstorm's triage, with the three findings the change's label gained after
its reading; each is named under Findings. Revised the same day from the
plan's spike. Home: weforge-method, the
WeForge pack. Slug: `clean-close`. Change 7 of the city upgrade, the arc
`gascity-adoption`, whose record is weforge's
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`. This change
moves the arc: it takes hands in, gives the forge contract two verbs and has
an order, not publish, move the city's pin. The arc record's revision for it
is on weforge's `main`.

## Intent

When work merges in the weforge city, what it used to get there stays. Read
on Babbie on 2026-11-12:

- weforge-method's rig held the five item worktrees of a part merged the day
  before, a delivery worktree and branch that a rebuilt publish had renamed
  and kept, seven untracked report files in the checkout, and that part's
  convoy still open with its close reason already written on it.
  weforge-infra's rig held four item worktrees, two kept delivery worktrees
  with their branches, fourteen untracked reports, a folder of loose reports,
  and a checkout eight commits behind the forge.
- Hands whose work had merged were still there as worktrees and branches,
  three in weforge-infra alone. Where a hand's worktree had been removed by
  hand, its directory had come back holding one file that Gas City writes.
- Babbie's namespace on the forge held 45 branches whose work is on `main`,
  across five repositories. Nobody had ever removed one.
- The city's pin named a pack twelve commits behind weforge-method's `main`,
  and three orders ran programs from a scratch directory through a path
  override, because a fix to the programs could not reach the city by the pin.

None of this is anyone's neglect. The Mayor has removed what each change's
build left, by hand, since the pilot, and on the night of 11 to 12 November
it closed a session, removed a worktree and deleted a branch after every
hand's merge. The Mayor's archive holds twenty scripts written one at a time
to merge a hand's branch. The arc's first verdict named the cost: a city
that leaves "a mess to clean up at the end of every work unit". The
operator's bar for this change is that cleaning up is a property of the
system and not a Mayor's habit, whoever did the work.

This change makes the step that confirms a merge remove what the work left,
for a dispatched part and for a hand alike, makes the city's pin follow the
pack by itself, and removes from publish the copying that created some of
the leftovers in the first place.

## Principles this change applies

The arc's two principles govern it. **A distribution supplies the minimum
glue:** each piece is first sought in Gas City's own vocabulary, and a piece
upstream lacks and should have is named as upstream's. **Users adapt to the
system:** upstream's defaults run as shipped.

It adds one rule of its own: **a close removes only what it can prove is
merged or empty.** It lists what it leaves and why. Work that will never
merge is removed only on a decision someone recorded.

## Goals

- After a dispatched part merges, the rig holds nothing of the build: no open
  task, convoy or part, no worktree, branch, working directory or untracked
  file, and its checkout is at the merged commit.
- After a hand's work merges, nothing of the hand remains: no session, no
  worktree or directory, no local branch and no branch on the forge.
- The same removal exists for work that will never merge, on a recorded
  decision, and for what is already on the machine.
- The city's pin follows the pack whoever merged, never names a pack whose
  programs are not installed, and is checked before the running city moves.
- Publish makes one tree for a part, not two, and leaves no copy of it.
- What is left behind is visible to a check, not to a careful reader of
  `git worktree list`.

## Non-goals

- Merging a hand's branch. The forms by which a hand's work is proposed and
  merged are the GitHub adapter's; this change adds their last step.
- Gas City's own runtime state under the city's `.gc`: the session logs, the
  name locks, the poller lock files and the scope entry kept for a removed
  rig. The source keeps each by design or without harm (Findings, below).
- A command that removes a rig. A rig is removed with Gas City's own
  command, and the sweep follows it.
- A prepared contribution to upstream. The pieces that are upstream's to have
  are named as such.
- The operator's own earlier branches and worktrees that hold unmerged work.
  The sweep lists them once and the operator decides.
- An interval, a threshold or a path chosen here by guess. Each is the plan's
  to measure or the city's to set.

## Anti-goals

- A removal on a guess. No timer closes a session someone may be working in,
  and no rule infers from a name or an age that work is finished.
- An unmerged commit deleted without a recorded decision.
- A merged build failed or parked because its cleanup failed. The merge
  stands, the failure is recorded, and the check shows what stayed.
- A publisher agent editing the city's configuration from a rig's step.
- A second path to the forge. Every read and every removal on the forge goes
  through `weforge-forge`.
- More mail. A merge already wakes the Mayor once.

## Constraints

- **The city's pins:** Gas City 1.5.1 with #7497, bd 1.3.2, Dolt 2.6.2, the
  gascity packs at `0b0d962`. This change is planned on weforge-method's
  `main` as loop-in-city's part 5 leaves it: `gc weforge-method derive`, a
  build's working directory outside the checkout at
  `<worktrees>/weforge-build.<slug>.<n>/`, publish's `write-evidence` step,
  and the Mayor's fragment re-poured.
- **What Gas City removes, read in its source at v1.5.1:**
  - `gc session close` stops the runtime and closes the session's bead. It
    removes no directory. Its stop spares the calling process's own PID
    alone: it kills the pane leader's process tree and process group, then
    the tmux session. A process the session started outlives the close only
    when it has left both, by a fork whose parent exits and a session of its
    own (`setsid -f`); in the spike one under `setsid` alone, or in the
    pane's foreground, died before `gc session close` returned. A session's
    working directory keeps the skill-catalog file under `.gc/tmp`, the
    materialized skills and, for some providers, hook files; nothing removes
    them. Gas City writes the catalog whenever it resolves a session's
    template, and the reconciler re-resolves every open session on each of
    its ticks. `gc session close` closes the bead through its own store
    handle and does not wake the controller, which sees the close at its
    cache's next reconcile, every 30 to 120 seconds by the store's size,
    with a patrol tick every 30 seconds: read in the source, the catalog
    can be written into a closed session's directory until that reconcile
    and the tick after it, an estimate of about two and a half minutes after
    the close that the source does not bound and the drill measures. The Mayor saw that on 12 November: a
    hand's directory, removed after its session's close, came back holding
    that one file, and `hand` refused the next session for the slug. Seven
    hand directories on the machine hold that one file and nothing else.
  - The controller's reaper of closed beads' worktrees is off by default and
    considers only trees under the city's `.gc/worktrees/<rig>/`. The
    worktrees a formula makes at `<rig>/worktrees/<bead>` have no reclaim:
    upstream's doctor check `rig:<name>:worktrees` counts them and says they
    "are removed by hand". The core pack's `prune-branches` order deletes
    only `gc/*` branches against `origin/main`. No core order removes a
    worktree.
  - A convoy closes itself when its last child closes, but the close's error
    is dropped: the reason is written first, and a close that does not hold
    leaves the convoy open with the reason on it, as observed. `gc convoy
    close` closes one.
  - `gc rig remove` edits `city.toml` and the rig's binding and asks for a
    reload. It stops no process and has no flag for it; the removed scope's
    store processes stay, as the pilot found.
  - `gc import prune` removes pack-cache clones that no registered city's
    `packs.lock` pins, as a dry run unless `--apply`, and keeps a clone
    younger than `--keep-days`, seven by default. `gc import install` has no
    dry run. It makes a full `git clone` of a `file://` source and checks
    the pinned commit out in the clone, so it finds only a commit that a
    branch or a tag of the source holds: in the spike, a commit that only a
    remote-tracking ref held failed with `unable to read tree`, and passed
    once the local branch was fast-forwarded to it.
  - A second checkout of the city is a city to `gc` when `--city` names it.
    Its rigs' paths come only from `.gc/site.toml`, which a fresh worktree
    lacks; without it `gc formula --rig` fails, which is why the Mayor's
    check of a pin in a city worktree failed on 12 November. With the
    running city's `.gc/site.toml` copied in, `gc rig list` there, which
    both `formulas-win` checks run first, opens every rig's store through
    the running city's store proxies. With each rig bound instead to an
    empty directory of the copy's own, it opens none: the compiled
    `publish` of the rig the spike compared was the same JSON, the city's
    path aside, and both `formulas-win` checks passed in a copy so bound. Each `gc rig
    list` in a copy also starts a Dolt server for the copy's own scope, with
    a watchdog that restarts it, and both outlive the command. `gc lint`
    takes the pack's directory as its argument. The Superpowers check runs
    longer than the doctor's default minute a check.
  - `gc session wait --on-beads <ids> --note <text> --sleep` records a wait on the
    session and refuses without a controller. The controller drains the
    session and kills its process; when the beads close, it starts the
    session again as a new process that resumes its conversation, with the
    nudge `Wait satisfied`. A claimed bead does not cancel the wait. Read in
    the source and not run: a controller is the running city's.
- **The forge contract** is `weforge-forge`, with the verbs
  `default-branch`, `state`, `propose`, `merge`, `delete` and `push-ref`
  today and `review` and `reviews` once the GitHub adapter is built.
  `delete` withdraws a proposal: on Radicle it removes the patch's own
  record, so it cannot be used on a merged one. On GitHub `merge` deletes the
  pull request's branch; a Radicle patch has no branch.
- **The programs and the pack arrive by different roads.** A merge to
  weforge-method reaches Babbie's programs through pentaxis93-nix-config's
  input, weforge-infra's pin and a deploy from a workstation; it reaches the
  city's formulas, prompts, orders and fragment through the pin. A deploy
  that restarts Babbie is a proposal with a deadline.
- **The route audit** (ADR 0024): a pin move that changes a formula, a
  step's prompt, a check or the worker role opens a `route-audit` task, and
  nothing is slung through that route but its proving run while it is open.
- **Public text names a change by its slug.** Bead IDs stay in the store.
- **Where decisions go.** A decision that binds more than one WeForge
  repository is a record in weforge-commons; a decision about the pack is a
  record in this repository's series.

## Approaches

Each was laid out in the brainstorm and settled there.

**Who closes a hand.** A dispatched part has publish; a hand has no such
step. Four ways were weighed. *One command, the inverse of `hand`, run by
whoever merges as the merge's last step:* chosen. It is the dispatched rule
applied to hands, and it is the Mayor's commands of 11 to 12 November as one
tested program. *One command that merges and closes together:* a hand's
branch could not be merged without being closed, but the command would wrap
the forge's verbs and restate the merge form the GitHub adapter's spec gives
the fragment, and `ship` delivers from the worktree after the merge and would
still need a separate close. *An order that closes a hand when the bead it
was charged with closes:* no act at all, but a person's hand has no charge
record and a brainstorm's bead closes before its merge, so the command would
be needed anyway. *A timed sweep that closes any hand whose branch is
merged:* it needs an idle threshold to spare a session still in use, which
would be a guess.

**What moves the pin.** The arc's record had publish move it. *Publish, with
the hand's close and the Mayor doing the same after a hand's merge and after
a deploy:* three callers, and the two times the pin stayed behind were a
merge and a deploy that no publish saw. *The Mayor, with a program, on its
own judgement:* the Mayor chooses the moment, and it stays a habit. *An
order that brings the pin level on a cooldown:* chosen. The pin then follows
the pack whoever merged and picks up a finished deploy by itself, and no
agent edits the city's configuration from a rig's step.

**When the pin may move.** The arc's record had the pin wait when a merge
"changes the contract of a program the pack calls", which someone must judge
at every merge. *The pin moves only to a pack whose programs are the
installed ones:* chosen. It needs no judgement, and it is the check the cold
read asked for. A merge that changes the programs then waits for its deploy
even where the pack's text does not need them, which costs only the delay.

**How a branch leaves the forge.** A hand publishes its branch, and nothing
removes it on Radicle; a hand discarded before any proposal has a branch no
verb can remove on either forge. *A new verb, `delete-ref`, under a lease:*
chosen. *Hands propose instead of pushing a bare branch,* so that `merge`
and `delete` cover every case: no new verb, but it reverses the hand-back
form the GitHub adapter's spec sets, and the old branches would still need
removing outside the contract. *Radicle's `merge` and `delete` remove any
branch of the node's at the proposal's head,* with no change to the
interface: it misses a branch pushed before a rewrite and one never
proposed. The outside review added a read beside the chosen verb,
`branches`: the sweep and the check must list the forge's branches, and
without it they would reach around the contract to do so.

## Design

### The rule

The step that confirms a merge removes what the work left. For a dispatched
part that step is the build's last, the publish pointer. For a hand it is
the last step of whichever form merged its work. Both run one program.

### `weforge-close`

A program of the pack, in the crate beside `weforge-hand` and
`weforge-stop`, run as `gc weforge-method close`. It has three entries.

| Entry | Run by, and when | It removes |
| --- | --- | --- |
| `close build <build root>` | the publish pointer, as the build's last act after the confirmed merge | the delivery worktree; each of the convoy's item worktrees, with its parked refs; the build's working directory. It closes the convoy and the part, and brings the rig's checkout level |
| `close hand <rig\|city> <slug>` | whoever merges a hand's work, as the merge's last step | the session; the worktree and the directory Gas City leaves; the local branch; the branch on the forge. It brings the main checkout level |
| `close sweep [--dry-run]` | the Mayor: once when this change is delivered, after a rig is removed, and when the check lists something | the same things for work already merged, and what a removed rig left running |

Every entry prints one line for each thing it removed and one for each thing
it left, with the reason. An item worktree's path carries its task's ID, so
this output is store text: the pointer records it on the build root, in the
rig's scope, and nothing of it goes into mail, a proposal or the evidence.
An entry exits 0 when done, 1 when a command it ran failed, and 2 when it
refuses.

**`close build`.** It reads the build root, the publish helper's root the
build records, and that root's records of the proposal, the tested commit,
the part, the convoy and the artifact root. It first reads the forge as the
merged check does, and refuses unless the proposal is merged at the tested
commit. Then, in this order:

1. It brings the rig's checkout to the merged commit, by a fast-forward of
   the default branch when the checkout is on it and nothing in it blocks.
   Otherwise it leaves the checkout and says what blocked it.
2. It removes the delivery worktree, and a delivery branch where an older
   build recorded one, the branch only while its tip is the tested commit.
3. It removes the worktree each task of the convoy records, and the refs
   under `refs/weforge/parked/` for that task. A merged part's item worktree
   is removed whatever its tree holds, since what was not committed was not
   delivered.
4. It removes the build's working directory when the artifact root is one,
   `weforge-build.<slug>.<n>` under the rig's worktrees directory. Where an
   older plan put the artifact root inside the checkout, it removes the
   untracked files under that root and nothing tracked.
5. It closes the convoy, then the part with the reason `Merged as <commit>`
   when no bead beneath the part is open. When one is, it records the merge
   on the part and leaves it open.

The beads beneath a part are its tasks. The continuation is slung on the
convoy, so no build task carries the formula, as one did in the pilot, and
the build's own workflow, the pointer's step among it, is not beneath the
part. `close build` therefore closes the part while its own build is still
open, as the merge step does today, and the build's root closes after it by
Gas City's own finalizer.

Run again, it removes what is still there and reports the rest as already
gone. A failure of any step is printed and the later steps still run.

**`close hand`.** It resolves the repository, the worktree and the session's
alias as `hand` does, so the two commands take the same arguments. The
hand's work has merged when the forge's default branch, freshly read through
`weforge-forge default-branch`, contains the branch's tip, or when the
proposal named with `--proposal <id>` reads merged at that tip, for a forge
that writes a merge under a new ID. A branch with no commit of its own, a
hand that only read, talked or deployed, counts as merged. The worktree must
hold no change to a tracked file and no untracked file but the session's own
litter, which the program names in one list. Otherwise it refuses and says
what it found. Then:

1. It closes the session, when one is open under the alias, before it
   removes anything, so that nothing is still writing into the directory.
   When the caller is that session, the program first runs itself again in
   a fork whose parent exits and which starts a session of its own, outside
   both the pane's process tree and its process group, so that it outlives
   the close; the caller's own copy ends there, saying so.
2. It removes the worktree and what remains of its directory. Since Gas
   City may write its catalog there after the close, for an estimated two
   and a half minutes, it looks again for that long, and removes a directory
   that has come back holding nothing but that litter, saying when it came
   back.
3. It deletes the local branch, while its tip is the commit it proved
   merged, and the branch's remote-tracking refs.
4. It deletes the branch on the forge with `delete-ref`, under a lease on
   the tip the forge holds, when that tip is the commit it proved merged or
   is on the default branch. Any other tip is left and reported.
5. It brings the repository's main checkout to the merged commit, as `close
   build` does. For the city's own repository that is the running checkout.

Like `close build`, it can be run again. Each step skips what is already
gone, so a second run finishes a close that failed part-way, and closes a
branch that has no session or worktree left. A failure of a step is printed
and the later steps still run.

The proof protects commits and files. Whether an open hand's conversation
is finished is the caller's to know, as it is with `gc session close`: a
hand that has committed nothing closes without a flag, since that is how a
deploy's or a strategy session's hand ends.

**`hand`** changes with it. A directory at the worktree's path that holds
nothing but a session's litter is taken as absent: `hand` removes it and
makes the worktree, where today it refuses. A late write of Gas City's can
then never keep the next hand of a slug from starting, whenever it lands.
`hand` also prints the worktree's real path, not the path through the rig's
`worktrees` link, which Nix refuses as a flake's path; `close hand` compares
paths by their real form; and the hand's prompt tells the session to work
from `pwd -P`, since a session's working directory is Gas City's to set.

**`--discard`** on `close build` or `close hand` removes work that will
never merge: a build stopped and given up, a hand whose branch the project
has decided against. It differs in three things. It skips the proof of a
merge. Where the work has a proposal, the one the build records or the one
named with `--proposal`, it first withdraws it with `weforge-forge delete`
when it is still open. And it removes the branch on the forge whatever its
tip, under the lease. The decision is the Mayor's and is recorded on the
bead the work belongs to, in its words, before the command runs, as the
fragment's record-first rule already requires. This is ADR 0011's rule, that
discarded work is deleted and not parked, given its command.

**`close sweep`.** It reads every rig's repository, store and worktrees
directory, and the city's repository and worktrees directory, which also
holds the worktrees of repositories that are not rigs. It removes or closes:

- for every build in a rig's store whose helper records a confirmed merge,
  what `close build` removes and closes: the item worktrees and their
  parked refs; the delivery worktree, and the copies of it that an older
  publish renamed and kept, which carry the helper's name, with their
  branches; the working directory, or the untracked reports under an
  artifact root inside the checkout; the convoy and the part;
- an item worktree whose task is closed and whose part records a merge,
  where the build itself is no longer in the store;
- a convoy whose children are all closed, with Gas City's own `gc convoy
  check`, and a part that records a merge and has no open bead beneath it;
- a hand's worktree whose session is closed and whose branch is merged, with
  the branch;
- any other worktree under a worktrees root that is clean, whose head is on
  the default branch, and that no open session or open task names;
- a local branch that no worktree holds and whose tip is on the forge's
  default branch;
- a branch on the forge whose tip is on the default branch: it lists them
  with `weforge-forge branches` and removes each with `delete-ref`;
- a directory under a worktrees root that holds nothing but a session's
  litter, and an empty one that no repository's `worktrees` link names;
- the store processes of a scope that is no longer the city's or a rig's;
- pack-cache clones that no city pins, with `gc import prune --apply` and
  its own guard for a recent clone.

It also brings each rig's checkout to its forge's head, where the checkout
is on the default branch and nothing in it blocks. And it writes the names a
session leaves in a checkout, the litter list, into the `.git/info/exclude`
of each rig's repository and the city's. That file is a clone's own ignore
list and serves every worktree of the clone, so a session's files never show
as untracked there and never reach a patch.

It never removes a worktree whose session is open, a worktree of an open
task, or anything holding a commit that is not on the default branch, but
for the item worktrees of a build whose merge is confirmed, which `close
build` removes whatever they hold, since a rebased delivery leaves their
own commits off the default branch. Those
it lists, with any untracked file in a rig's checkout that it cannot tie to
a build. `--dry-run` lists what it would remove, close or move, and changes
nothing.

**The check.** `weforge-method:left-behind` is a doctor check of the pack
that runs the sweep's dry run. It errors when the sweep would remove or
close something, or where a session's litter shows as untracked in a
checkout. It warns for what the sweep only lists and for a checkout behind
its forge, and names each. The
Mayor reads it before closing a change's epic.

**A part whose last task no patch delivers.** A part with a deploy task
after its merge is left open by `close build`, with the merge recorded on
it. Whoever closes the part's last task closes the part, with that merge in
the reason, as weforge-commons' ADR 0013 has always said. The fragment and
CONTRIBUTING say so where the closer reads, and the check lists a part that
records a merge and has no open task.

**`weforge-stop` is unchanged.** A stopped build keeps its item worktrees,
its tasks and its convoy for the re-sling of the same convoy, whose drain
skips what passed. A build that is given up instead is closed with `close
build --discard`.

**A removed rig.** The procedure is `gc rig remove <rig>`, then `gc
weforge-method close sweep`, which stops the scope's leftover store
processes and removes what the rig's work left under its worktrees root.
The city's README states it.

**Telling the Mayor.** The wake already mails once when a build merges.
Publish and `close` send nothing.

### The forge contract's two new verbs

**`weforge-forge delete-ref <ref> --lease <commit>`** removes exactly that
ref from the forge, while the forge still holds the leased commit for it.

- It answers `{"deleted": true, "announced": <bool>}`, and `{"deleted":
  false}` with exit 0 when the forge holds no such ref.
- It refuses `stale-lease`, with what the forge holds, when that is another
  commit, as `push-ref` does.
- The lease is required, and the default branch is an error.
- A proposal is not removed this way. On Radicle a patch's own head ref is
  an error, since it is `delete`'s. On a forge whose proposals are made from
  a branch, a branch with an open proposal is refused, `proposal-open`,
  until `merge` or `delete` has dealt with the proposal.
- It judges nothing about merges. The caller has read the ref and decided;
  the lease guarantees it removes what the caller saw.

It is the inverse of `push-ref`: what a caller published by one, it can
withdraw by the other.

**`weforge-forge branches`** lists the branches a caller could remove:
`{"branches": [{"name": <name>, "head": <commit>}, ...]}`, the default
branch left out. On Radicle they are the branches of the node's own
namespace, read from the forge's storage as a lease is. On GitHub they are
the repository's branches. It is the read `delete-ref` needs: without it a
caller could remove only a branch whose name it already knew, and the check
could not see the forge at all.

This change builds both on the Radicle adapter. There a branch of the
node's namespace is deleted by a push of the empty ref, `git push -o
no-sync --force-with-lease=<ref>:<lease> rad :<ref>`, which git refuses as
`stale info` when the forge holds another commit, and its absence is read
back from the repository's storage, where `refs/namespaces/<node>/<ref>` no
longer resolves. Radicle rejects the delete of a ref its storage does not
hold, so the adapter reads the storage first and answers `{"deleted":
false}` without a push. `branches` lists `refs/namespaces/<node>/refs/heads/`
from the same storage. The spike ran each of these on a private repository
made for it. The GitHub adapter builds both verbs with its other verbs
(Left to the Mayor).

### The pin follows the pack

`weforge-pin` is a program of the pack. A city-scoped order, `pin`, runs it
on a cooldown, with `no_work_gate = true`, beside the bridge and the wake;
`gc weforge-method pin` runs it by hand. Each run brings the pin level or
says why it cannot.

**What it compares.** Three commits of weforge-method: the pin in the
city's `packs.lock`; the head of the forge's default branch, read through
`weforge-forge default-branch` in the checkout the city imports the pack
from; and the installed build, which the programs print. From this change
on `weforge-forge --version` names the commit the package was built from,
which the flake hands the build. The installed build is the one on the
supervisor's own path; a path that an order's override sets does not count.
The programs are level when nothing differs between the installed commit
and the head under the paths Babbie builds from, kept as the program's
constant and stated in `docs/delivery.md`: `src/`, `Cargo.toml`,
`Cargo.lock`, `flake.nix`, `flake.lock`, `nix/` and `rust-toolchain.toml`.

**The rule.**

| The pin | The programs, installed to head | The run |
| --- | --- | --- |
| is the head | the same | does nothing: the pin is level |
| is not the head | the same | moves the pin to the head |
| either | differ | waits |

The pin therefore never names a pack whose programs are not installed, and
once they are installed it names the head. Every merge moves it, one that
touched only documents or tests too. The brainstorm first had the pin
compare the pack's text and stay where nothing the city reads had changed.
The outside review showed what that costs: a list of paths whose first
omission would leave the pin behind with nothing saying so, and a pin whose
commit no longer tells a reader whether it is level. A build that prints no
commit is read as differing.

**Waiting.** A run that waits records it: one task in the city's scope,
which names the head, the installed commit and what differs, and one mail
to the Mayor. While the pin waits there is one such task. A run that finds
the head moved again rewrites the task and mails nothing. The Mayor carries
the gap by the delivery procedure: the input in pentaxis93-nix-config, the
pin in weforge-infra and the deploy from a workstation. When the installed
build is level, the next run moves the pin where it is not the head, and
closes the task either way, with the outcome in the reason. An urgent fix
to a program may run ahead of Babbie's from a path override in `city.toml`,
as on 12 November; the override is recorded on the waiting task and removed
before that task closes.

**The move.** In this order:

1. It fast-forwards the local default branch of the checkout the city
   imports from to the forge's head, since the city installs the pack from
   that checkout and `gc import install` finds only a commit a branch holds.
2. It makes a scratch worktree of the city at the head of the city's own
   default branch, and writes its `.gc/site.toml` from the running city's,
   with each rig's path an empty directory inside the scratch copy, so that
   `gc` resolves the rigs and their formulas there and opens none of the
   running rigs' stores.
3. In the scratch copy it rewrites the `version` of the WeForge packs'
   imports, in `pack.toml` and in every rig's and the default rig's table of
   `city.toml`, to the head, and nothing else in either file.
4. Naming the scratch copy with `--city` on every call, it runs `gc import
   install`, `gc lint` on the copy's directory, and `gc doctor` with the two
   `formulas-win` checks and a check timeout of five minutes.
5. It stops the store processes the checks started for the scratch copy's
   own scope, the Dolt server and the watchdog that restarts it.
6. When every check has passed and the move changes a formula, a step's
   prompt, a check or the worker role, it opens the `route-audit` task in
   the city's scope before the pin moves, naming the files that changed and
   the pins, and mails the Mayor.
7. It commits `pack.toml`, `city.toml` and `packs.lock`, proposes and merges
   the commit on the city's forge through `weforge-forge`, brings the
   running checkout to it, and runs `gc import install` there. This is the
   one repository where the city writes to its own `main` with no review, as
   the arc decided, since the pin is the city's runtime state.
8. It removes the scratch worktree.

The plan's spike ran steps 1 to 5 at weforge-method's head, step 1 on a
scratch clone of the checkout and the rest in a scratch copy of the city,
and none of them reached the running city's stores, with every `gc` call
under an environment that named no city, store or runtime but the copy's
own. The copy's `gc` reads
the machine's supervisor and lists the tmux server of the city's name,
which is the running city's, and changes neither.

The move leaves the pack cache alone. A build that was running when the pin
moved may still read the pack it started under, so the clone of the pin
just left is pruned later, by the sweep.

**A failed check.** Nothing of the running city was touched. The run
stops the copy's store processes, removes the scratch worktree, records a task in the city's scope with the
check's output, mails the Mayor once, and does not try that head again while
the task is open. The clone its install left in the pack cache is the
sweep's to prune.

**The check on the pin.** `weforge-method:pin-level` is a doctor check of
the pack. It reads the three commits and passes when the pin is the head
and the programs are the head's. Otherwise it warns, naming which of the
three is behind and whether a waiting task records it. It also warns while
an order's override in `city.toml` sets a path, since that is how a program
runs ahead of Babbie's, and it is there to be removed.

### Publish, re-read

The stacked worktree made publish's assembly unnecessary. A task blocked on
another starts its worktree at that task's head, and a part's tasks form one
chain, so the last task's head holds every commit of the part, in order.
`push` today builds a second copy, cherry-picking each item's commits onto a
new branch in a new worktree, and a rebuilt copy is renamed and kept.

**`push`** is re-poured to this:

- It checks the chain from the items' records: every worktree is of the
  rig's repository, each item's base is the head of the item before it, and
  the last head descends from the first base with at least one commit for
  each item. A break parks with its reason, as now.
- The delivery worktree is made at the last item's head, detached. There is
  no delivery branch: `propose` takes a commit.
- Only when the forge's default branch is no longer the first item's base
  does `push` rebase, and it rebases inside the delivery worktree, onto the
  new head. No item's worktree is rewritten: they stay the source a rebuilt
  delivery starts from. A conflict parks.
- The evidence is committed as the last commit, as loop-in-city's part 5
  has it, and the project's checks run on that tree.
- A delivery that must be rebuilt, for a moved target or changed evidence,
  replaces the old worktree. The items' worktrees hold the work, so nothing
  is renamed and kept.

What leaves the prompt: the cherry-pick and its rules, the recorded list of
item commits and every comparison with it, the branch and its name, the
rule that preserves an earlier assembly, and the two paragraphs on an
assembly mode the pilot never qualified. Its recovery of a proposal already
opened, its parks and its record of the tested commit stay.

**`open-pr`**, the merge step, loses its closing of the part and its removal
of the delivery worktree and branch. It confirms the merge and records it.

**The pointers** gain one last act on their success path: after the helper's
records are copied, run `gc weforge-method close build <build root>` and
record what it printed for the briefing. A failure of it is recorded and
never changes the step's passing close. The pointer runs it, and not the
helper, because the pointer reads the helper's result from the working
directory after the merge.

**The pointer's wait.** Today the pointer's session polls for the helper's
whole run, 25 minutes and 10k tokens in parking and recovery's drill, and
through any park. Gas City's own form for it is `gc session wait --on-beads
<helper root> --note <text> --sleep`, which drains the waiting session, kills its process
and starts it again, resuming its conversation, when the beads close
(Constraints). Whether a publisher's session resumed that way, its step
still claimed, takes the step up again and finishes it is shown only by a
controller, and a controller is the running city's, so the plan's spike
could not run it. This change leaves the pointer's wait as it is. The run is
the Mayor's (Left to the Mayor); if it holds, the pointer's wait becomes a
change of its own. Until then the catalogue's row on it is upstream's, with
the publish step's listing as an override point already among the
contributions prepared in `docs/upstream/`.

**Publish does not touch the pin.**

These edits change a route's files. The pin's move to them opens the route
audit, and the audit's proving run is this change's drill.

### What the instructions say

**The Mayor's fragment** carries the closure above the part once, added to
loop-in-city's re-pour:

- The form for merging a hand's branch ends with `gc weforge-method close
  hand`.
- Work that will never merge is discarded by the Mayor's decision, recorded
  on the bead, and then `--discard`.
- Publish closes a merged part's convoy and the part. Whoever closes the
  last task of a part that was left open closes the part.
- The pin follows the pack by itself. A waiting task means the programs are
  behind, and the Mayor's part is the delivery procedure; a failed check's
  task means the pin is where it was.
- After `gc rig remove`, run the sweep.
- Before a change's epic closes, the `left-behind` check reports nothing of
  the change.

It no longer tells the Mayor to move the pin.

**`ship`.** Its last paragraph, which removes the worktree and the branch
by hand, becomes `gc weforge-method close hand`. A hand that ships its own
work mails its outcome first, since the command ends the session it runs
in.

**The hand's prompt** gains one sentence: a hand that ships its own work
ends with `close hand` after its mail; any other hand is closed by whoever
merges its work, and a hand removes nothing else of itself.

**The `radicle` skill.** Where a patch that will not be merged takes its
worktree and branch with it, the skill names `close hand --discard`.

**`commands/hand/help.md`** names its inverse, and `close` has a help file
in its form.

**`docs/delivery.md`.** Its step for the city's pin is replaced by the
order and its rule, with the programs' paths. Its verification reads the
commit the programs print, the `pin` order in `gc order list` and the two
checks. The README and the roadmap describe `weforge-close`, `weforge-pin`,
`delete-ref` and `branches`.

### The records

- **weforge-method,** two records in this repository's series, at the next
  free numbers at the build: that what merged work leaves is removed by the
  step that confirms the merge, by one program that removes only what it can
  prove merged; and that the city's pin follows the pack by an order and
  never names a pack whose programs are not installed. The first amends ADR
  0011, which gave the rule and no command, and the second ADR 0019's
  account of delivery.
- **weforge-commons,** one record: nothing is left behind when work merges,
  and the step that confirms a merge removes what the work left, a
  dispatched part's or a hand's, in every repository a session works in. It
  amends the record of the forge contract's verbs with `delete-ref` and
  `branches`, and ADR 0013's ship moment. CONTRIBUTING's ship moment gains the sentence.
- **The arc's record** carries the revision on weforge's `main`: change 7's
  paragraph, the closure in "The arc in the store", and the convention "the
  pin follows the pack", each rewritten whole.

### Upstream's to have

Four pieces of this change are glue that Gas City lacks and should have.
Each is named so in the pack's documents, and retires at the pin bump that
brings upstream's own:

- a reclaim of the worktrees formulas make at `<rig>/worktrees/`, which
  upstream's own doctor check says does not exist yet;
- a rig's removal that stops its scope's store processes;
- a convoy's close that holds, or is tried again, when its last child
  closes;
- a session's own files kept out of its checkout's status, which Gas City
  could do where it writes them.

## Findings this change takes

Seven findings are filed under the change's working label, all in the
city's scope. The last three joined the label after the brainstorm's
reading and were taken at its triage.

| Finding | Disposition |
| --- | --- |
| Rigs keep merged work's worktrees and branches, and the worktrees root holds empty member directories | Taken whole. `close build` and `close hand` end it; the sweep's first run removes what is there, the five empty directories no `worktrees` link names among it |
| The city's runtime keeps what removal left | Taken in part. The sweep prunes the pack cache with `gc import prune`, which removes the old pins and the probe's pack, and stops a removed rig's store processes. The rest is left, and the finding's close says so: the scope entry of a removed rig is kept by Gas City for a later re-add, a poller's lock file is kept as the lock itself and holds nothing, and the session logs and name locks are Gas City's own state |
| The pin stayed behind after a merge and a deploy, and nothing checks it against the installed build | Taken whole, by the pin's order, its rule and the `pin-level` check |
| A rig part whose last task no patch delivers is never closed | Taken whole, by the merge recorded on the part, the rule where its closer reads it, and the `left-behind` check |
| A Codex session leaves `.codex/` and `.agents/` untracked in the rig's checkout, and Codex's trust of a directory is seeded by hand | Taken in part. The files are the litter `close` already knows, and the sweep writes their names into each clone's `.git/info/exclude`. Committing them to every repository's `.gitignore` was set aside, since an adopter's repository should not carry a tool's names. Where Codex's trust lives is the environment's question, and is filed as a finding of its own for the public steps, which register rigs |
| Pilot framing left in runtime text | Taken whole. `push`'s passage leaves with the re-pour; the `move-parts` help, the bridge order's comment and `weforge-forge`'s help are re-poured as what the pack does now |
| `hand` prints a worktree path through the rig's `worktrees` link, which Nix refuses as a flake's path | Taken whole, by the real path `hand` prints, `close hand` comparing real paths, and the prompt's sentence |

## Parts, in order

The programs must be on Babbie before a prompt or an order calls them, so
weforge-method has two parts with the delivery between them.

1. *weforge-method, the programs.* `delete-ref` and `branches` on the
   Radicle adapter;
   `weforge-close` with its three entries, its command and help; `hand`
   taking a directory of litter as absent and printing the real path;
   `weforge-forge`'s help re-poured; the
   programs printing their build commit; `weforge-pin`, its order and
   command; the two doctor checks; the two records. Dispatched, built by
   publish as it stands, so its own build leaves what builds leave today.
   Its order calls a program Babbie does not have yet, which is the case the
   pin's rule exists for: the city's pin stays where it is until part 3's
   deploy.
2. *pentaxis93-nix-config.* The `weforge-method` input. A hand.
3. *weforge-infra.* The pin and the deploy from a workstation, as the
   part's task after its merge. A hand, and the Mayor's proposal for the
   restart.
4. *weforge, the city.* The pin's first move, run by its program by hand,
   since the order arrives with that pin; the order's settings; then the
   sweep's first run, on what is already there, part 1's build among it.
   What the sweep lists and cannot tie to a build, such as the folder of
   loose reports, the Mayor removes by hand on its own reading. The Mayor.
5. *weforge-method, the callers.* Publish's prompts re-poured; the
   pointers' last act; `ship`; the hand's prompt; the `radicle` skill's
   sentence; the fragment; the `move-parts` help and the bridge order's
   comment re-poured; the README, the delivery procedure and the
   roadmap. Dispatched, built by the prompts it replaces, so the Mayor runs
   `close build` on its build by hand. Its programs are the installed ones,
   so its merge is the first the order follows with no hand, and that move
   opens the route audit.
6. *weforge-commons.* The record, with its amendment lines, and
   CONTRIBUTING's sentence, two chained tasks made by `derive`. Dispatched:
   it is the route's proving run and the drill's dispatched half.
7. *weforge, the city's documents.* `AGENTS.md`'s Sessions lines on how a
   hand ends, and the README's removal of a rig. A hand, merged by the
   Mayor's form: the drill's hand half.

## Completion

The change is complete when:

- the installed programs print the commit they were built from, and after
  part 5's merge the `pin` order moved the city's pin to it with no hand,
  having installed and checked it in the scratch copy first, and opened the
  route-audit task itself;
- the dispatched half of the drill left nothing. Part 6 was slung by the
  Mayor and merged with no hand between the sling and the part's close.
  Read on the machine afterwards: no open task, convoy or part of the change
  in weforge-commons' scope; `git worktree list` in its checkout names no
  tree of the build; no working directory of it under the worktrees root; no
  local branch of it; `git status --porcelain` is empty; the checkout is at
  the merged commit; and the route audit's task closed on the merge;
- the hand half left nothing. After part 7's merge and its `close hand`: no
  open session under the hand's alias; no worktree and no directory of it;
  no local branch of the slug; and no branch of that name in the node's
  namespace on the forge;
- the sweep ran once on what was there, and the `left-behind` check reports
  no merged work in the city or in any rig. What it lists as unmerged and
  unowned is recorded on the change's epic for the operator's decision;
- the two records are in this repository's series, weforge-commons' record
  and CONTRIBUTING's sentence are on its `main`, the arc's revision is on
  weforge's `main`, and the seven findings are closed with their
  dispositions.

## Left to the Mayor

- **The GitHub adapter's plan** is revised before the proof run is slung:
  its seam and its `push-ref` task gain `delete-ref` and `branches` on the
  GitHub adapter, and the forge skill teaches both; its edits to publish's prompts, the
  fragment and `ship` are applied to the text this change leaves, the
  merge form for a hand's branch ending with `close hand`; and its step for
  the city's pin is the order's, with no act of the Mayor's but the deploy.
- **The first live wait** is that change's own part, which alters the
  programs: the pin holds at its merge until its deploy.
- **The path override of 12 November** is loop-in-city's delivery task. The
  pin's program rewrites the packs' versions and nothing else, so the
  override stands until that task removes it.
- **The pointer's wait on a publisher's session.** Whether `gc session wait
  --on-beads <helper root> --note <text> --sleep` holds a publisher's session with its
  pointer step claimed and wakes it to finish the step needs a controller,
  so it is tried in the running city, on a step of no build.

## Left to the builder

The plan's spike, in a scratch city on the city's pins, settled the rest of
what this spec states as measured. Two points it could not settle:

- the pointer's wait on `gc session wait --sleep`, which is the Mayor's run
  above, and which this change does not build;
- when Gas City's last write into a closed session's directory comes. Read
  in the source, it comes by the controller's next cache reconcile and the
  tick after it, estimated at about two and a half minutes after the close;
  `close hand` looks again for that long, and the drill's hand half reads
  the time of the last write against the close.

The builder also decides: the lines `close` and `pin` print and their exit
codes within the forms above; the keys under which a merge is recorded on a
part and a wait on a task; the list of a session's litter; how a scope's
store process is told from another's; the `pin` order's interval and the
sender of its mail; what marks a task of the pin's as one, so that a later
run finds it; the form of `weforge-forge --version`; and the names and
numbers of the records.

## Inputs

- The arc's record and evidence, in weforge:
  `docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`, change 7,
  "Until clean close lands", The arc in the store, Conventions and
  Completion; and `docs/evidence/2026-11-gascity-adoption.md`, sections 1 to
  5, for what each change's close removed by hand; the pilot's evidence,
  `docs/evidence/2026-11-gascity-pilot.md`, the catalogue's rows on a
  build's closure, delivery artifacts, the publish pointer and rig removal.
- This repository: publish's three prompts and the two pointers; the
  stacked worktree's prompt; `src/hand.rs`, `src/stop.rs`, `src/merged.rs`,
  `src/forge.rs` and `tests/forge.rs`; the Mayor's fragment as loop-in-city's
  part 5 leaves it; the `ship` and `radicle` skills; the README,
  `docs/delivery.md` and ADRs 0011, 0012, 0019, 0023 and 0024; the specs and
  plans of loop-in-city and of the GitHub adapter.
- Gas City's source at v1.5.1: `gc session close` and the session manager,
  the worktree reaper and `gc worktree`, the doctor's rig-worktrees check,
  convoy autoclose and `gc convoy`, `gc rig remove`, `gc import`, city and
  rig resolution, the nudge pollers, and the core pack's orders.
- The machine on 2026-11-12, read only: the worktrees and branches of each
  rig, of the city and of pentaxis93-nix-config; the worktrees root; the
  node's namespace in Radicle's storage; the city's sessions, convoys and
  pins; and the Mayor's merge scripts in its archive.
- weforge-commons' `CONTRIBUTING.md` and its ADRs 0013, 0015 and 0020 to
  0023.
- The seven findings filed under the change's label in the city's scope.
- The operator's words: that cleaning up is one of the big expectations of
  the Mayor; that hands are in, of 12 November 2026; no formal approval
  gates; a distribution supplies the minimum glue, and users adapt to the
  system.
