# Owner merge: a build ends at its reviewed proposal, and the city reads its owner's verdict from the forge

Date: 2026-11-17. Status: approved by the operator on 2026-11-17, after two
outside reviews and a round of changes for each. Revised on 2026-11-18 for
the factory's own identity (the revision `factory-identity`), from the
operator's decision of that day, and again that day for their decision on
the feature's scope and an outside review of the revision; what the
revision changed is listed under The revision of 2026-11-18, and it awaits
the operator's approval. Revised on 2026-11-20 from the plan's trial, in the
places the spec left to it; what that changed is listed under The revision
of 2026-11-20. Revised again that day for the operator's decision that the
factory release is Radicle-only, to say which half of the feature each
release carries; what that changed is listed under The revision for the
Radicle-only release, and it awaits the liaison's approval. Derived from first
principles by a design session working alone, which is the method the
operator chose for this design.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `owner-merge`. A gate of the factory release in its Radicle half. It
follows `factory-definition`, whose refusal of the merge it designs the
waiting for; its GitHub half, in the next release, follows `github-adapter`,
whose adapter and review verbs it builds on there.

## Intent

A released factory does not merge its own work. `factory-definition` made the
merge an autonomy setting: unless the city's `weforge.toml` says `merge =
"factory"`, `weforge-forge merge` refuses with `operator-merge`, and a build
stops at its reviewed proposal until its owner merges it. That feature builds
the stop and leaves the waiting to this one.

As `factory-definition` builds it, the stop is a park, and a park is how the
factory reports a failure. A build that stops for its owner does all of
this:

- **It reports a failure.** The publish helper's merge step is set
  `blocked`, the Mayor is mailed that a build parked, and the card marks the
  line `parked`. A publish that parks also closes its build's root failed,
  and the wake mails that failure too. The session that waits for the
  publish helper waits by polling, which no session can do for days.
- **It needs the Mayor's hand at the end.** After the owner merges, the Mayor
  records a resume and sets the step open; a session starts, reads the forge
  and confirms what a program could have read.
- **It accepts a merge only at the tested commit, with passing checks.** On
  GitHub that holds through a merge commit, a rebase and a squash, since the
  pull request's head stays the tested commit. It fails when the owner
  pushed a commit to the proposal before merging, or merged over a check
  that had not passed, and the Mayor then finishes the part by hand. Both
  are the owner's right.
- **It has no answer for an owner who does not merge.** An owner may ask for
  a change, or close the proposal. Neither is read by anything.

The same stop meets a hand. A feature's plan reaches `main` by a proposal
too, so in a released factory every feature waits for its owner at least
twice, once for its plan and once for each part.

This feature makes the wait a state of the work and not a failure of a
build. A build ends when its proposal is reviewed and on the forge. The work
then waits, under a record the card shows as a stage of its own, and the
city reads its owner's verdict from the forge on a patrol: a merge the forge
records closes the part with no hand, whatever the owner did to the proposal
first; a proposal closed unmerged is reported as declined; and what the
owner writes on the proposal reaches the Mayor, who answers by the
operator's two decisions of 2026-11-17.

## Terms

**An owner** is whoever holds a city, as in `factory-definition`. The pack's
own text says "the operator" for that person, and so do the mails and the
card's words given here. Where this spec says **the operator** decided
something, it means WeForge's operator, who owns this design.

**A proposal** here is a pull request or a Radicle patch: what the forge
contract's `propose` makes. A decision sent to the owner through `escalate`
is also called a proposal in the records; this spec calls that an
escalation.

**A part** is what a feature delivers to one repository, a bead that holds
that repository's tasks and closes at its merge. **A hand** is a session
the Mayor charges with work outside a build.

**The publish helper** is the workflow that proposes and merges a build's
work, and **the pointer** is the build's last step, which starts the helper
and waits for it. A workflow's **root** is the bead that holds its records.
**The tested commit** is the head the helper ran the project's checks on and
proposed.

**The wait** is the time between a reviewed proposal and its owner's
verdict. **The verdict** is the owner's merge of the proposal or their close
of it unmerged.

**The owner's word** is what the owner writes on a proposal: an entry whose
author is one of the owner's identities on that forge, which the factory's
settings name (The owner's word). Others with authority over the repository
are read and answered there too, and only the owner's word starts work.

**The factory's identity** on a forge is the one it runs as: on GitHub its
App's bot, on Radicle its node's key. It is never one of the owner's
(weforge-commons' ADR 0033).

**A round** is one piece of further work on a waiting proposal that its
owner asked for. In this release a hand works it (A round).

**The patrol** is the order that reads each waiting proposal's state from
its forge.

## Principles this feature applies

Each is taken from a record, and the design is what follows from them.

**The proposal is its owner's.** The factory never merges it for them, never
closes it against them, and never holds their merge to a condition of its
own (weforge-commons ADR 0031; the handover's "what must not break").

**The forge is the record of the verdict.** A proposal is merged when its
forge says so. The factory asks no one and infers nothing from a branch.

**Waiting is not failing.** Nothing is wrong while an owner has not
answered. A wait holds no session, spends nothing and has no time limit,
and a released factory takes no decision from its owner's silence (ADR
0031).

**The factory never puts out a change it knows is broken.** Nothing reaches
a proposal that has not passed the gates a first delivery passes.

**An act is held by the program that performs it, and a judgement is an
agent's** (`factory-definition`). The design says of each guarantee which
it is (What holds each guarantee).

**A distribution supplies the minimum glue.** Each piece is first sought in
what Gas City and the pack already do.

**The obligation to dissent holds for every agent,** the factory toward its
owner included (the operator's decision of 2026-11-17).

## Goals

- A build that reaches the merge in a city whose owner merges ends there, in
  success, and its rig is free.
- The card shows every proposal that waits for its owner, with how long it
  has waited.
- An owner's merge is noticed within a few minutes, one run of the patrol in
  a city with few waits, and the part is closed and what the build left is
  removed with no session and no hand.
- Whatever the forge records as a merge is accepted: on GitHub a merge
  commit, a rebase and a squash, with or without commits of the owner's
  own; on Radicle whatever Radicle records as the patch's merge.
- A merge that is not of the tested tree is accepted and recorded as such.
- A proposal closed unmerged is reported once, and nothing is removed for
  it.
- What an owner writes on a proposal reaches the Mayor within a few minutes,
  and the factory's answer is written on the proposal under the factory's
  own identity.
- A round updates the same proposal, and nothing of it reaches the
  proposal before it has passed the project's review practice and its
  checks on the final tree, the gates a hand's delivery passes.
- A hand's proposal and a branch the Mayor proposes wait and are noticed the
  same way.
- A city that sets `merge = "factory"` merges as it does today. Two things
  change there, both named below: publish records its review on the
  proposal, and a merge its owner makes by hand is accepted as any owner's.

## Non-goals

- **A fourth phase.** A feature keeps the three phases of weforge-commons
  ADR 0030. The wait is a stage on the card and a record on a bead, and no
  phase bead is made for it.
- **A time limit on a wait, or a reminder of one.** The operator decided
  against a reminder in the first release (For the operator).
- **Keeping a waiting proposal fresh, unasked.** The factory does not rebase
  or rebuild a waiting proposal because its target moved. Its owner asks,
  and that is a round, whose delivery is built on the default branch as it
  then stands.
- **Building on an unmerged proposal.** A later part of a feature waits for
  the part before it to merge, as today.
- **Recognising a merge the forge did not record.** On Radicle a rebase or a
  squash pushed to the default branch without a revision of the patch leaves
  the patch open (Constraints). The design reads the patch and does not
  search the branch for its content (What counts as the owner's merge).
- **A round by a build, in this release.** In the first release a round is
  a hand's work, and the round by the part's convoy follows once a trial
  has measured it, by the operator's decision of 2026-11-18 (A round; The
  convoy round, later).
- **Policy slots.** How the Mayor judges a request is the product's text in
  its fragment. A slot by which an owner replaces it is the capability
  `factory-policy`'s.
- **Reviewing an outside contributor's pull request,** and reading issues.

## Anti-goals

- A wait that is reported, counted or shown as a failure or a park.
- A session, a poll or a claimed step held open through a wait.
- A merge, a close or a withdrawal of a waiting proposal by the factory
  without its owner's recorded decision.
- A gate of the factory's on its owner's merge: a merge the forge records is
  never refused, re-opened or left unclosed because of how it was made.
- A head pushed to a proposal that failed the project's checks or the
  build's review, whoever asked for the change.
- A push that replaces a commit on a proposal which the factory did not
  make.
- A worktree removed from under a session that is working in it.
- Work started at anyone's request but the owner's. A round spends the
  owner's subscription.
- The text of what an owner wrote, or a store ID, in a mail.
- A second path to the forge. Every read and write here goes through
  `weforge-forge`.

## Constraints

- **The refusal, as `factory-definition` plans it.** Without the line,
  `weforge-forge merge` prints `{"refused": "operator-merge", "detail":
  ...}` and exits 3, before any forge call. `ship`, the `radicle` skill and
  the Mayor's form for a hand's branch all merge through it. Publish's
  `open-pr` parks on that refusal as on any other. Neither that feature's
  settings nor the GitHub adapter is on `main` when this spec is written;
  it is written against their approved specs and plans.
- **A park, as it runs today.** The merge step is set `blocked` with
  `gc.work_outcome=blocked`, and the Mayor resumes it in place (weforge-method
  ADR 0023). The pointer's session polls for the helper's whole run and through
  any park (`clean-close`'s spec, The pointer's wait, at commit `34ecf013f2b1`
  in this repository's history). A publish that parks closes its build's root
  failed, and the wake mails a resumed publish's merge from the helper's close
  (weforge-method ADR 0024, from the incident of 2026-11-14).
- **The merged rule, as it stands.** `merged::merged_commit` passes a
  proposal that reads `merged` with a merged commit, whose `head` is the
  commit it is asked about and whose `ci` is `pass` or `none`. The merged
  check, `close build` and `close hand --proposal` all judge by it.
- **GitHub, as `github-adapter`'s spec records it.** `state` reads a merged
  pull request as `merged` with GitHub's merge commit, however it was
  merged, and `head` stays the pull request's head commit. Every merge
  GitHub makes writes a new commit. The factory acts as its own GitHub App
  (weforge-commons' ADR 0033), so the App is the author of every proposal
  the factory makes, and the owner is not.
- **GitHub's reviews, read in its documentation on 2026-11-17 and
  2026-11-18.** "Pull request authors cannot approve their own pull
  requests." The owner is not the author, so they can approve a proposal and
  request changes on it; where a repository's rule asks for an approval, the
  owner's meets it. A person's notification of their own activity is a
  setting of their account, and the App's pull requests are not the owner's
  activity, so GitHub notifies the owner of them as of any other account's
  in a repository they watch. Whether an owner watches a repository the
  factory's App created for them is not documented, and the trial measures
  it (Left to the planner and the builder).
- **Radicle's delegates.** On Radicle a merge is a delegate's act: a patch
  is merged when the repository's canonical default branch, which its
  delegates' signatures and its threshold make, takes a revision of it.
- **Radicle, as `factory-definition`'s second spike ran it.** An owner's
  merge commit of the tested head made the patch merged at that head. A
  rebase left the patch open.
- **Gas City's `gastown` pack, read at the city's pin.** Its
  `pr-merge-reconcile` keeps work in a pull request's mode `blocked` under a
  record of the pull request, and a patrol closes it once GitHub reports the
  merge and the merge commit is on the target. Merge, squash and rebase all
  qualify, "because GitHub's merge commit, not the PR head, is checked". A
  pull request closed unmerged, or merged with a changed head, is escalated.
- **`close build`** removes a build's worktrees, closes its convoy and
  closes its part or records the merge on it, after proving the merge
  (weforge-commons ADR 0032). Run by itself it guards no worktree; the
  guard against removing a worktree an open session or an open task names
  is `close sweep`'s. `close sweep` also runs Gas City's convoy check, which
  closes a convoy whose tasks are all closed.
- **Publish's chain.** Its `push` step walks every item of the convoy in
  order and parks where an item has no commits or does not start from the
  item before it, and an item's worktree is made only when every task that
  blocks it closed passing.
- **A route's proof, as `city-capacity` built it.** A proving run ends at
  its part's merge, through `route proved --merge`, and while a proof is
  open nothing else is slung in its rig.
- **The wake's sweep** runs every five minutes with a two-minute limit.
  **The card** derives a line's stage from its phase beads and marks a line
  `parked` when any bead of it is `blocked`.
- **WeForge's own city sets the merge line,** so this feature's path never
  runs there, and its proof needs a city without the line.
- **Upstream is the anchor.** The operator's standing decision of
  2026-11-17: where Gas City already has a mechanism, WeForge uses it;
  native is the default, and a deviation needs a good reason, recorded. Gas
  City's gates were named that day among what WeForge rebuilds, this wait
  among them, and the operator held this feature's plan until the design of
  the city's watch, `native-watch`, has answered whether Gas City's native
  gates, `gh:pr` on GitHub, carry the wait.

## Approaches

**Where the wait is held.** Two were weighed, and a third is held.

*The merge step stays `blocked` and is resumed in place when the owner has
merged,* which is the present park with the Mayor's resume done by a
program. It keeps one workflow from sling to close. But the hold is Gas
City's word for work that cannot go on, so the card and the sweep read it as
a park unless each learns an exception; the build's root closes failed in
the meantime; and after the merge a session is started to confirm it.

*The build ends at its reviewed proposal, and the work waits.* Chosen. Gas
City's own build ends there in success: its `publish` pushes a branch and
opens a pull request. The part, which is the record of what a repository is
to receive, stays open and carries the wait. Nothing is blocked, nothing
polls, the rig is free, and what remains to do after the merge is the close,
which is already a program.

`gastown`'s shape is taken in its substance: unfinished work carries a
record of its pull request, a patrol reads the forge, and the forge's merge
commit, not the head, decides.

*A native gate,* Gas City's own hold on work until something outside it
happens, `gh:pr` for a pull request. This design was derived before the
operator named gates among what WeForge rebuilds, and it does not weigh
one: `native-watch` does, and this feature's plan waits for its answer
(Constraints). Where a native gate carries the wait, the spec is revised
onto it before the plan, and what a gate does not carry stays as designed
here, with the reason recorded, as the standing decision asks.

**What counts as the owner's merge.** *The tested commit with passing
checks, as today:* the factory's own merge needs it, but applied to an owner
it is a condition on their act. *What the forge says, with the difference
recorded:* chosen. The merge stands whatever the factory thinks of it, so
the only thing left in the factory's power is to record truthfully what was
tested and what was merged. `gastown` escalates a merge whose head changed;
here that is the owner's right, and it is information.

**How a request for changes is read.** *The forge's review states,* a
review that requests changes on GitHub and a rejecting review on Radicle:
the handover's starting point. The owner can use them, since the factory's
App, not the owner, is the author of its proposals; but an owner asks as
often in a plain comment, and a question or a thank-you has no state at all.
A design that read the states alone would miss what is written beside them.
*Everything the owner writes on the proposal, read by an agent:* chosen. A request, a question and a thank-you arrive the same way,
and telling them apart is judgement, which is an agent's work. The
program's part is to notice that the owner has written. A review with a
verdict is read as one more thing written.

**Who answers the owner.** *A session of the build,* started when the owner
writes: it would judge a request against the feature's design on a model
the build's roles are held to, and could not start further work. *The
Mayor:* chosen. It holds the feature's brief, it may take a design-grade
judgement to a premium model, and adding work to a part and charging a hand
with it are already its acts.

**How a round is worked.** *A task added to the part and the part's convoy
slung again:* the round would pass every gate a build passes, on the models
the city routes a build to. But it rests on what Gas City's convoys do that
no one has measured, a task joining a slung convoy and leaving one while a
build runs on it, and the outside review of 2026-11-18 found its gravest
faults there, at a merge during a round. *A hand on the proposal's branch:*
chosen for this release, by the operator on 2026-11-18. It starts from the
proposal's present head, so an owner's commits stay beneath its own; it
runs `ship`'s gates; it sees what happened, a merge during its round among
it; and the owner can attach to it and talk with it. Its cost is that its
gates are a hand's, held by instruction where a build's are held by
programs (What holds each guarantee). The convoy round follows once a trial
has measured it (The convoy round, later).

## Design

### A proposal's states

From the reviewed proposal on, the forge holds the state and the city reads
it.

| The forge says | The city does |
| --- | --- |
| Open, and nothing new is written there by anyone who counts | Nothing. The work waits |
| Open, and its owner or another who counts has written | Mails the Mayor once, who reads it and answers; only the owner's word starts work (The owner's word) |
| Merged | Closes the part and removes what the build left; where a round's work is not in the merge, removes what the build left and leaves the part open for the Mayor to settle that work. Mails the Mayor once |
| Closed unmerged | Mails the Mayor once that the proposal was declined; removes nothing |
| Nothing the patrol can read | Mails the Mayor once for the episode, and the card says on the line that it cannot be watched |

### The build ends at its proposal

Publish's merge step, `open-pr`, keeps its preconditions: the project's
checks passed on the final tree, the build's review is current, and the
forge's `ci` is `pass` or `none` after `state --wait`. A `ci` that fails or
stays pending parks as today, so a wait begins only on a proposal the
factory would itself have merged.

The step then calls `weforge-forge merge` as today. On the refusal
`operator-merge` it does not park. It records the refusal on the helper
root with `gc.build.publish_status=published`,
`gc.build.publish_action=push_pr` and `gc.build.publish_reason=proposed`,
and closes passing. The first two are upstream's words for a pushed branch
and an opened pull request, which is exactly what happened; the reason
`proposed` beside `merged` is the one new word.

The step's exec check, `weforge-merged-check`, passes in two cases and no
other: the proposal is merged (What counts as the owner's merge); or the
helper root records `proposed`, the city's settings hold no `merge =
"factory"`, read by the code `weforge-forge merge` reads them with, and the
forge reads the proposal open at the tested commit with `ci` of `pass` or
`none` and an accepting review of that head that counts. A session cannot
therefore close the step at a proposal in a city whose factory merges, nor
at a proposal nobody reviewed.

The proposal carries the factory's review. Publish's `push` step records
the build's review on the proposal with `weforge-forge review`, at the head
it proposed, after each `propose`, in every city. This takes the finding
`github-adapter`'s plan left: a dispatched part's proposal carried its
review in its description alone, and in a released factory the proposal is
what the owner reads before merging.

The pointer copies the helper's records and runs `gc weforge-method close
build <build root>` as its last act, as today. For a build whose proposal is
open and whose helper records `proposed`, the command closes nothing: it
writes the wait's record on the part and prints `waits: part <part>:
proposal <id>`. The build's root then closes passing.

`wake-closed` reports that end. It reads a helper's root or a build's root
that closes in success with `proposed`, whichever it reads first, runs the
same command, and then mails the Mayor once, as it does for a merge, with
the case that a proposal waits for the operator's merge. The command is
idempotent, so a pointer that died after its helper closed still leaves a
record, and no proposal waits unwatched.

The line is read when a merge step runs, and at no other time. An owner
who sets `merge = "factory"` while a proposal waits leaves it waiting, since
the patrol merges nothing; the next merge step on it, a round's at its end,
merges it, as every merge step after the line is set does. The README says
so.

### The wait's record

A wait is a few keys on the bead the work belongs to: a part, or the phase
bead of a plan.

| Key | Holds |
| --- | --- |
| `weforge.wait.proposal` | The proposal's identifier, as the forge contract gives it |
| `weforge.wait.repository` | A checkout of the repository that stays: the rig's, or the repository's main checkout |
| `weforge.wait.since` | The UTC time the wait began |
| `weforge.wait.build` | The root of the newest build that proposed, where a build made the proposal |
| `weforge.wait.heads` | Every head the factory has put on the proposal: the tested commit first, from the build's records, and each of a round's written before it can reach the forge |
| `weforge.wait.declined` | The UTC time the patrol read the proposal closed unmerged; absent otherwise |
| `weforge.wait.read` | The owner's entries on the proposal that the factory has taken notice of, each as `<kind>:<id>@<version>` |
| `weforge.wait.merged` | The merge commit, where the close at a merge left the part open for a round's work; absent otherwise |
| `weforge.wait.reported` | The cases the patrol has mailed that still hold, each `<case>@<UTC time>`: `unreadable`, `cannot-merge`, `owner-unnamed` and `owner-is-factory` |
| `weforge.wait.unanswered` | The failure and its reason, where the factory's last answer could not be written; absent otherwise |

`close build` writes the first four for a build, and its tested commit as
the first of `heads`. A hand and the Mayor write the record for their own
work, and a round's hand adds its heads, with a command of the pack, `gc
weforge-method wait <bead> --proposal <id> --head <commit> [--repo
<path>]`. It writes the proposal, the repository and the time where the
bead holds no record, adds the head to `heads`, and changes nothing else,
so that running it again is harmless. `ship` and the Mayor's form for a
hand's branch run it at the refusal. A round's hand also runs it before each
`propose` on the part's proposal, so that a head of the factory's is
recorded before its owner can merge it (A round). The patrol writes
`declined`, removing it when a proposal is reopened, `merged` and
`reported`. The patrol and the Mayor both write `read`, and `answer` writes
`unanswered` (The owner's word).

The record stands while the proposal is open, through any round, and is
removed by whoever reports the wait's end: the patrol once it has mailed a
build's merge that closed the part; the Mayor once it has settled a round's
work that a merge left open, at a merge of a hand's work, or on the
decision that follows a declined proposal. Everything a mail rests on is in
the record, so no mail is repeated from a lost file. The one thing the
patrol keeps in the wake's state file is the time it last read each wait,
which orders its reading, and a lost file loses only that order.

The bead is not set `blocked`. `blocked` is the pack's hold for work that
cannot go on (weforge-method ADR 0023), and nothing stops this work from
going on but its owner's time.

### The patrol

The wake gains a fourth order, `wake-waits`, which runs `weforge-wake waits`
every five minutes. It reads the beads that carry a wait's record in the
city's scope and each rig's, and for each asks the forge for `state`
and for `comments`, through `weforge-forge` with the recorded repository.
It then acts by the table above.

Its two reads stand apart. Reading `state`, which notices a merge or a
decline, needs no identity of the owner's, and runs for every wait. Reading
the owner's word needs the factory's settings to name the owner on that
forge (The owner's word); where they do not, the patrol still reads the
state, and only what it can tell from the comments is narrowed, as that
section says. No wait goes unwatched for want of a setting.

It is an order of its own and not a case of the sweep because it reads a
forge over the network and its close removes worktrees, and neither should
hold the two-minute run that reports a quiet hand or a blocked step. Its
time limit allows one close. It reads the waits least recently read first
and stops at its limit, so a city with many waits reads each in turn, and a
close cut short is finished by the next run, since each of its steps skips
what is already done.

Its mails follow the wake's rules (weforge-method ADR 0024): one mail an
episode, sent with `--notify` under a dedup key and followed by a nudge,
naming the feature's slug, the rig and the case, and carrying no store ID
and none of what the owner wrote. An episode is a verdict, or what the
owner has written or changed since the factory last took notice, so a
second comment mails again and a burst between two runs mails once. A
case that stops the patrol reading all it should, a proposal it cannot
read, an owner who cannot merge, or an owner's word it cannot read, mails
once: only where `reported` does not hold the case, which the patrol then
adds. It removes the case once it no longer holds, so that a return of it
mails again.

The patrol always mails before it writes what would stop it mailing. For
the owner's entries it mails and then records them as read. At a merge it
runs the close, then mails, then removes the wait's record, or writes
`merged` where the close left the part open; and it reads a record on a
part the close has already closed, so that a run cut short after the close
still mails. A run cut short at any point is repeated by the next: the
close skips what is done, and the mail's dedup key, made from the proposal
and the entries or the verdict it reports, keeps a repeated mail single
while the first is still open in the Mayor's mail. Where the Mayor has
already closed it, the repeat is a second mail, which errs toward reading
twice and never toward an episode unseen.

### What counts as the owner's merge

The rule has two halves, where today it has one.

**Whether a proposal merged** is what its forge says: `state` reads `merged`
with a merged commit. Nothing else is asked, not the head, not the checks,
not the way it was merged. The merged check passes on this half, and a part
closes on it.

**Whether a commit is proven merged** is asked before anything is removed.
A commit is proven when the forge reads its proposal merged and the merged
head is that commit or descends from it, or when the default branch holds
it. The forge then certifies that what merged held the commit. `close
build` asks it of the tested commit and of the newest of the factory's
heads, and `close hand` of the branch's tip.
Where the commit is not proven, `close build` keeps it by a ref (The close
at an owner's merge). `close hand` refuses as today, which widens its
present proof by the descent alone: a hand whose commits an owner replaced
keeps its worktree, and closes with `--discard` on a recorded decision.

In a city whose factory merges, the rule changes nothing the factory does,
since `weforge-forge merge` names the head it expects and refuses red or
unfinished checks before it merges. A person who merges by hand there is
that city's owner, and the same right holds.

What the close records beside the merged commit is the truth about what was
tested:

- the heads the factory put on the proposal, from `weforge.wait.heads`, the
  commit it first tested and reviewed among them;
- the head the forge reports for the merged proposal, and which of the
  factory's heads it is or holds;
- whether the merged commit's tree is the tested tree, read after a fetch of
  the default branch;
- the forge's `ci` at the read.

A merge is *as tested* when the merged head is one of the factory's heads
and the tree is that head's. It differs for one of two reasons, and the
record says which: the proposal's head was none of the factory's, because
someone pushed to it; or it was, and the default branch had moved, so that what reached it holds other work too. The
Mayor's mail says `as tested` or names the difference, and the Mayor gives
it in the briefing. It gates nothing.

**On GitHub** a merge commit, a rebase and a squash all read `merged` with
the commit GitHub wrote.

**On Radicle** a patch is merged when Radicle records it so, which it does
when the default branch takes a revision of the patch. A rebase or a squash
pushed to the default branch alone is not recorded: the patch stays open
and the work goes on waiting, which the card shows. An owner on Radicle who
wants to merge otherwise than by the patch's own head pushes their version
to the patch as a revision first, which is Radicle's own convention, and
the README says so. An owner who has already merged the other way can still
have it recorded: pushing the commit their merge put on the default branch
to the patch as a revision makes the patch read merged at once (the plan's
trial, fact 14), and the README says so too. An owner who would rather not
says so on the patch or to their city. The Mayor records their word on the part as
the owner's decision, closes the part by hand naming their merge, and
removes the work with `close build --discard` on that record, which is how
`factory-definition` has the Mayor finish such a merge today. For a merged
proposal `state` reports the head that was merged: on Radicle the head of
the merged revision, where today it reports the author's latest. Radicle
records no merge commit: a merged patch names the merged revision and its
commit, which is what `merged_commit` reports (the plan's trial, fact 13), so
the close reads the commit that brought it onto the default branch from that
branch where it compares trees.

**Who can merge.** An owner's merge needs an owner who can merge. On GitHub
the owner's account owns the repository and can. On Radicle a merge is a
delegate's act, so the feature requires of a repository on Radicle that one
of the owner's DIDs is among its delegates and that the owner's DIDs alone
can meet its threshold, so that their push moves the canonical default
branch. The factory's node stays a delegate, since it also publishes a
scope's planning store and a delivery's tags to the repository, and Radicle
makes canonical only what delegates sign; with the owner's DIDs and the
factory's node as delegates, a threshold of one lets the owner merge alone.
The factory's node never moves the default branch where its owner merges,
since the merge line refuses it, so its copy of the branch stays behind the
owner's. The plan's trial measured what Radicle makes canonical with a
threshold of one when the two copies differ (the plan's trial, facts 15 and
17). Where the factory's copy is behind the owner's, the canonical branch is
the owner's, which is the case this design keeps. Where the copies diverge,
Radicle cannot choose: the canonical branch stays where it was, at the last
commit both agreed on or on the factory's copy where that copy moved it
before the owner's diverged, and the owner's later pushes do not move it; a
patch the owner merges on their own line can still read merged though the
canonical branch does not hold it; and the repository's identity can no
longer be changed. So the copies count as diverged whenever the factory's and
an owner delegate's are not on one line, whichever of them the canonical
branch follows. A diverged
copy therefore stops the owner's merges from reaching the default branch, so
it is reported as an owner who cannot merge, below. The remedy is the owner's
and takes no act of the factory's: they merge the factory's copy into their
own and push, and the canonical branch moves to that merge. The factory's
node does not move its own copy to agree, since a delegate's push to the
default branch is itself a merge.
That a delegate's push could also merge is no wall the factory relies on:
the merge line, held by `weforge-forge merge`, is what keeps the factory
from merging (weforge-commons' ADR 0031). Where a repository does not meet the requirement, or
the factory's copy of its default branch has diverged from the canonical
one, it is never a silent wait: `gc doctor` names the repository and what it lacks, the
patrol mails the Mayor once that a proposal there waits on an owner who
cannot merge it, and the card says so on the line. WeForge's own
repositories do not meet it today (weforge-method's only delegate is Babbie,
and weforge-commons' are Babbie and two of the operator's other devices),
and need not: their city sets the merge line, so this path does not run
there. The drill's Radicle repository is made with an owner's DID as a
delegate, and an adopter's repository on Radicle gets the owner's DIDs as
delegates from the release's install, which is that change's to build.

### The close at an owner's merge

The step that confirms a merge removes what the work left (weforge-commons
ADR 0032). For an owner's merge that step is the patrol's: it runs `gc
weforge-method close build <build root>` for the recorded build, and the
command does what it does today after the factory's merge. It closes the
convoy, closes the part with the merge commit in the reason, removes the
build's worktrees and working directory, and brings the rig's checkout
level, by a fast-forward that git refuses where the checkout holds a
change, touching no worktree. On GitHub it also deletes the proposal's
branch under a lease on the merged head where the forge has left it, since the factory's own `merge`
did that and an owner's merge may not.

Three rules are new to the command.

- **It removes nothing a session is working in.** It takes the guard `close
  sweep` has: a worktree or a working directory that an open session or an
  open task names is left and listed.
- **It closes the part only when the merge holds the factory's last
  work.** Where a round's task is open beneath the part, or the merged head
  holds one of the factory's earlier heads but not the newest, a round's
  work is not in the merge. The command then does what it does today where a task is open:
  it removes what the merged build left, records the merge on the part and
  leaves the part open, and the wait's record stays, which the patrol marks
  `merged` after its mail. The round's work is the Mayor's to settle (A
  round), and nothing of it is removed: its hand's worktree is the hand's,
  and the guard above holds. `close sweep` closes no part that carries a
  wait's record, so the part closes once the Mayor has removed it.
- **It keeps what it cannot prove, by a ref.** Where the merged head neither
  is the tested commit nor descends from it, and so holds none of the
  factory's heads, an owner has replaced the proposal's history, and the
  factory's commits are on no branch of the forge. The part still closes,
  unless a round's task is open, since the proposal merged and the ref
  keeps the work. Before it removes anything, the close makes the ref
  `refs/weforge/replaced/<part>` at the newest of the factory's heads,
  which holds the tested commit (A round), in the rig's repository, named
  for the part's bead, and records the ref on the part. It then removes the build's worktrees and
  working directory as usual. The commits stay reachable with nothing left
  on disk for a sweep to step round, and no unmerged commit is deleted
  without a decision, as ADR 0032 has it. The ref is local to the rig's
  repository and is pushed nowhere, and `close sweep` leaves every ref
  under `refs/weforge/replaced/`. The Mayor names the ref in the briefing
  and deletes it, with `git update-ref -d` in the rig's repository, once a
  decision to give the commits up is recorded on the part.

The patrol's mail of the merge is the wake's mail of a build's merge today,
and the Mayor's response is the same: close what the merge completes and
sling what is next; where a round's hand worked on the part, what the merge
completes includes that hand, closed with `close hand --proposal`. From the
owner's merge to the next part's sling nothing needs a hand.

The Mayor may run the same command at once when an owner says they have
merged; the patrol's next run then finds the close done, mails and removes
the record.

### A proposal closed unmerged, or gone

The forge reads a closed proposal `archived`. The patrol records the time
on the wait's record and mails the Mayor once that the proposal was
declined, and nothing else happens: the part stays open, the build's
worktrees stay, and the record stays, so that the card can say what the
line waits on and the patrol goes on reading what the owner writes there.

A close says that the owner does not want this proposal. It does not say
whether they want the feature dropped, done another way or left for later,
and each of those is theirs to decide. The Mayor reads what the owner wrote
on the proposal. Where that says what they want, the Mayor records it on the
feature's epic as the owner's decision and acts on it. Where it does not, the
Mayor records a hold on the epic, says in the briefing that the proposal was
declined and that the feature waits for the owner's word, mails the liaison
that it does, and does nothing more. Work given up is then removed as any is:
on the decision recorded on its bead, with `close build --discard`, after
which the Mayor removes the wait's record.

A proposal its owner reopens reads `open` again, and the wait goes on.

A proposal the forge no longer holds, because its repository or the patch
itself was removed, is one the patrol cannot read. The Mayor reads why, and
where the proposal is gone for good it is settled as one declined with
nothing said: the feature is held, and its owner's word is asked for as
above.

### The owner's word

An owner answers a proposal where it is, on the forge, and the factory
answers there too.

**The contract gains two verbs,** beside `review` and `reviews`, and has
thirteen, `github-adapter`'s `create-repository` among them.

- `comments <id>` returns what has been written on the proposal, oldest
  first: each entry's identifier, author, time and text; whether it is a
  comment or a review, with a review's verdict; the file and line of a
  comment on code; its `version`, a value that changes whenever its text
  does; `factory`, whether its author is the factory's identity; `counts`,
  whether its author has authority over the repository; and `owner`, whether
  its author is one of the owner's identities on that forge. The version is the forge's
  time of the entry's last change, and a digest of its text where the forge
  records no such time. On GitHub it
  reads the pull request's comments, its reviews and their comments on
  code. On Radicle it reads the patch's reviews and the comments on its
  revisions. It reads a closed proposal as it reads an open one.
- `comment <id> --body-file <file>` writes one comment on the proposal, as
  written, under the factory's identity.

**The authors tell the two apart.** On every forge the factory signs as
itself and its owner as themselves (weforge-commons' ADR 0033), so who wrote
an entry is the author the forge records: an entry by the factory's
identity is the factory's, and one by an owner's identity is the owner's.
No mark is written, and none is read for this. A review's record keeps its
fixed part, since `reviews` reads its verdict, head and fingerprint from it,
and `comments` reports such an entry as a review; a reply that quotes a
record is not the factory's, since its author is not.

**The two identities, from the factory's settings.** The factory's identity
is the one it runs as: on GitHub its App's bot login, on Radicle its node's
key. The owner's identities are a list for each forge, in the factory's
settings: on GitHub the account that registered the App, held by its
account ID, which a rename does not change, with its login for the mails,
both written by the registration into the factory's settings for GitHub; on Radicle
the DID of each of the owner's devices, since a Radicle key is a device's,
in the factory's settings for Radicle, `radicle.toml` beside them, as
`owner_dids`, which the release's install writes and the owner may edit,
and which the drill's Mayor writes for its scratch repository. The settings' check, which `gc doctor`
runs, refuses a list that includes the factory's identity, and reports an
empty one for a forge where a proposal waits. Neither stops the patrol from
reading the state. Where the list is empty, the patrol reads the comments
and mails what counts, as it would any collaborator's, but no entry is
`owner`, so nothing starts a round until the owner is named, and its mail
says so. Where the list holds the factory's own identity, the patrol does
not read the comments at all, since it could not tell its own entries from
its owner's. In either case the card notes on the line that the owner's
word is not read there, and why, and the Mayor is mailed once for it. A
light install on Radicle, whose factory signs with its owner's key until
the change that builds the install gives it a key of its own, is the second
case: the patrol reads its proposals' state, and not its owner's word, and
the README says so.

**Who counts** is who could merge: the running identity, a delegate on
Radicle, an account with write access on GitHub. That is `reviews`' rule,
with one narrowing: an account GitHub marks as a bot does not count, so
that a check's summary wakes no one. The factory's own bot is reported
`factory` before that narrowing is read. On a public repository anyone may
comment. Such an entry is returned with `counts` false, and the patrol does
not wake the Mayor for it.

**Only the owner starts a round.** The operator decided this on 2026-11-17,
choosing the liaison's recommendation and giving no reason beyond the
choice. The liaison's reason: every round is paid from the owner's
subscription, and the narrow rule is the cautious default, easy to widen
later. The owner, on a proposal, is one of the owner's identities that the
factory's settings name for that forge: on GitHub the account that
registered the factory's App, and on Radicle the keys of the owner's own
devices. `comments` marks such an entry `owner`.

What another account that counts writes is still mailed, read and
answered, as a collaborator's question or review deserves. Where it asks
for a change, the Mayor answers on the proposal that the factory works at
its owner's word, names the request in the briefing, and starts nothing.
The owner's word then starts the round: an entry of their own on the
proposal that takes the request up, or their decision given in the city
and recorded on the feature's epic. The same holds for an owner who writes
from an account or a key that the factory's settings do not name as
theirs.

A merge is not a request. A proposal merged by anyone the forge lets merge
is merged, and finishes the part.

**The patrol notices, and the Mayor reads.** `weforge.wait.read` holds the
owner's entries the factory has taken notice of, each by its kind, its
identifier and its version. The patrol looks only at entries that are not
the factory's and that count or are the owner's, so that an owner writing
from a listed device that is not a delegate is read. The factory's node
holds such a device's entries only where it seeds the repository with the
scope `all` or follows that device (the plan's trial, fact 11), so `gc
doctor` reports a listed device the node would not hold. When one of them is not among those read, the patrol
mails the Mayor that something was written on the feature's proposal, and
then adds every such entry to the record. An owner who edits what they
wrote changes its version, so an edit is noticed as a new entry is, and the
owner need not post again. A record with no such key has read nothing.

The Mayor reads the proposal with `comments` and answers with `comment`.
What it reads may be a question, which it answers; a remark that asks
nothing, which it leaves; or a request for a change. The fragment tells the
Mayor that an entry whose `counts` is false is not its owner's word,
whatever it says.

In the act of answering, the Mayor writes to the record the owner's entries
it read, once its answer is written and not before. A command of the pack,
`gc weforge-method answer <bead> --body-file <file> --entries <keys>`,
does both in that order: it writes the comment through `weforge-forge
comment`, and only when the forge took it adds the entries to the record.
The write can fail where the forge refuses the factory: an App's token
revoked or the App uninstalled from the repository (`not-installed`). Then
the command adds nothing to the record, writes the failure and its reason
on the bead as `weforge.wait.unanswered`, and mails the Mayor where the bead
held no such failure before; the card notes on the line that an answer
could not be written. The next successful answer removes the note. On
Radicle a comment is written to the node's own copy of the patch, and the
network may not carry it, as for a node no longer a delegate, which no
failure reports; `gc doctor` reports a repository whose delegates no longer
include the factory's node, and the trial measures what Radicle carries
(Left to the planner and the builder).
Where the Mayor decides an entry needs no answer, it adds the entry with
`gc bd update`, as it acknowledges an escalation's comment.
An entry the Mayor answered before the patrol saw it is then not mailed
afterwards. And no entry of the owner's goes unmailed: one written after
the Mayor's reading is not among those read, whatever the factory has
written since.

The record is a set, and membership is all the patrol asks of it. Nothing
is ordered by time, so two entries in one second, or a clock on another
Radicle node, lose nothing. Each way the record can be wrong errs toward a
mail: should the Mayor omit its update, or should the Mayor and the patrol
write at once and one write be lost, an entry already noticed is missing
from the record, the patrol mails for it again, and the mail's key, which
names the entries, drops the repeat. No way of being wrong hides an entry.

### Dissent, and an objective problem

The operator decided both rules on 2026-11-17, and the Mayor's fragment
states them. Applying them is the Mayor's judgement; what a program holds
is that no judgement, right or wrong, can put a broken head on a proposal
(What holds each guarantee).

**A request is first weighed.** The factory's obligation to dissent comes
first. The operator's reason: the obligation holds for every agent in
WeForge, the factory toward the owners it works for included. Where the
Mayor has grounds, it pushes back, or offers a better shape or a better
timing, and only where what it offers is genuinely better; the operator's
words are "it has to be better". A preference is not grounds. The dissent
is one comment: what the factory would do instead, and why. Dissent is a
duty to speak and not a veto, so the owner decides.

**After a dissent the factory waits for its owner's answer.** The operator
decided this on 2026-11-17. The owner's answer settles it, whether the
change as first asked, the factory's offer or something else. Silence
leaves the proposal waiting, and the owner may still merge it as it is,
close it or make the change by their own hand.

**A round is held whole.** What an owner writes may hold several requests.
Where any one of them meets a dissent, or contradicts a stated constraint
in a way the Mayor finds before the round, the Mayor answers and starts
nothing until the owner has replied, the requests it has no quarrel with
included. The operator's reason: no partial round is slung, so the proposal
does not change twice for one piece of the owner's writing.

**A request with no objective problem is made.** With no grounds, or once
the owner has answered, the Mayor says in one comment what the factory will
do and starts a round.

**A request with an objective problem is not made.** The operator chose
this among three, on the liaison's recommendation, and gave no reason
beyond the choice. The factory names the problem with its evidence, and the
proposal waits for its owner, who can still merge, close or make the change
by their own hand.

A problem is objective when the factory can show it, so that the owner can
check it without trusting the factory's judgement. There are three kinds,
and each has its evidence:

| The problem | Its evidence | When it is known |
| --- | --- | --- |
| The change breaks the project's checks | The command from the project's `Checks:` line and its failing output, on the tree that makes the change | In the round |
| The change has a defect the round's review rejects and its repair could not clear, a security hole among them | The finding, the file and line, and how the defect is reached | In the round |
| The change contradicts a constraint the owner has stated | The text and its place: the feature's approved spec, the project's instructions or its decision records | Before the round, by the Mayor, or in the round's review |

Anything else is at most grounds for dissent.

A stated constraint is its owner's to change, where it is written. A
request that also amends the text it would contradict is no contradiction,
and the round carries the amendment. The factory names the text so that the
owner changes it knowingly and not by an aside.

The first two kinds are found by working the round, and the gates that find
them are those its hand runs before it pushes. A round that cannot pass
them pushes nothing, so the proposal's head does not move. The hand reports
the failure to the Mayor with its evidence. Where what fails is the work and
not the change, the Mayor has the hand go on, as for any hand's failure;
where it is the change itself, the Mayor settles the round as not made (A
round) and names the problem on the proposal with the evidence. A round is
one task, so the requests that were worked beside the failing one are not
made either; the Mayor's comment says so and names those the factory can
make, and starts nothing more until the owner answers. Their answer is
another round.

Each answer the factory gives its owner as a dissent or a problem is also
recorded by the Mayor as a comment on the feature's epic, with its reason,
as its own calls are.

### A round

In this release a round is a hand's work, by the operator's decision of
2026-11-18 (For the operator).

The Mayor files the round as a task beneath the part, carrying the slug and
the epic's priority and describing in full what the owner asked, and
charges a hand with it in the part's rig under a slug of the round's own,
`<slug>-round-<n>`, so that the hand's worktree and branch are its alone. It
starts the hand when the rig and the meters have room, by `city-capacity`'s
rules for a session. The hand's worktree starts at the proposal's present
head, which `state` reads.

The hand makes the change on top of that head, adding commits and rewriting
none that is on the proposal, so that an owner's commits stay beneath its
own and every head the factory proposes holds the tested commit. It carries
the round through `ship`, whose gates all come before anything reaches the
proposal, since its owner may be reading it: the project's review practice,
its findings handled, and the project's checks on the final tree. Only then
does it record the head with `gc weforge-method wait <part> --proposal <id>
--head <commit>`, read the proposal's `state`, and, while it reads open,
propose the head with `propose --id`, record its review with `review` at
that head, read `ci` with `state --wait`, and call `merge`. The refusal
`operator-merge` ends the round: the hand runs `wait` again, closes the
round's task with the head in its reason, mails the Mayor that the proposal
waits again, and ends its turn. Its worktree stays until the merge, as a
build's do. In a city whose owner set the merge line during the wait,
`merge` merges, and the patrol closes the part at its next run.

**The factory replaces no commit it did not make.** `propose --id` pushes a
head that descends from the proposal's, so a push that finds an owner's
newer commit on the proposal is refused, and a rewritten history goes only
under a lease on the head the factory last proposed. Either refusal stops
the round's push, and the hand starts again from the proposal's new head.

**A round not made takes only its own work with it.** The Mayor closes the
round's task with the reason and discards the hand's work on that recorded
decision with `gc weforge-method close hand <rig> <the round's slug>
--discard`, without `--proposal`, so that the proposal is neither withdrawn
nor changed. The discard removes the hand's session, worktree and branch,
none of them the proposal's, and touches no task's worktree, nor the part
or the wait's record. A later round starts from the proposal's head as it
then stands.

**A part carries as many rounds as its owner asks for.** No count limits
them. Every round begins with an act of the owner's, so nothing here can
loop by itself, and the cost of each falls on the owner's own subscription,
which the card shows. Where a request undoes the one before it, that is
grounds for dissent.

While a round runs, the owner may still act, and the patrol goes on
reading.

| While a round runs, the owner | What happens |
| --- | --- |
| Writes again | The patrol mails the Mayor, who answers. A further request is a further round, filed when the running one has ended |
| Merges | The verdict is given, and the round's work is not in it. The patrol's close removes what the merged build left, records the merge on the part and leaves the part open with the wait's record, which the patrol marks `merged` once it has mailed the Mayor (The close at an owner's merge). The hand reads the proposal merged before it pushes, and pushes nothing. The Mayor settles the round: where `close hand --proposal` proves the hand's tip merged, the owner merged the round's own head, and the Mayor closes the hand and the round's task; otherwise it asks the owner, in a comment on the proposal, whether the round's work is still wanted, and the patrol, still reading, mails their answer. On it the Mayor files the work as a new part of the feature, which proposes it afresh, or discards it as a round not made. It then removes the wait's record, and the part closes |
| Closes the proposal | The patrol records the decline and mails the Mayor, who tells the round's hand to stop; the hand pushes nothing, since it reads the proposal's state before it pushes. The round's task stays open with the part until the owner's word on the feature |

The same rule holds where the owner merges a head of the factory's that is
not its last, in the moment between a round's push and their reading it:
the merge does not hold the newest of the factory's heads, so the part
stays open, and the Mayor settles the round as above.

**A proposal whose checks fail on the forge does not wait.** A head can pass
the project's checks on the machine and fail them on the forge. For a
build, `open-pr` parks on a `ci` that fails, as today, and the Mayor
resolves the park. For a round, `ship` reads `ci` before it calls `merge`,
and a `ci` that fails stops the round, which its hand reports. Because the
owner may be reading the proposal, the Mayor says there in either case, in
one comment, that this head fails its checks and that the factory is working
on it.

### The convoy round, later

The round by the part's convoy is what this spec first designed: the Mayor
files the round as a task beneath the part, blocked by the last task whose
work the proposal holds, and slings the part's convoy again; the drain
builds the new task alone, and publish updates the same proposal. It passes
every gate a build passes, on a build's models, and programs hold what a
hand's round holds by instruction. It follows once a trial has measured it,
and its design is revised from that trial and approved before it is built.
What it must settle, from this spec's first design and the outside review
of 2026-11-18:

- what Gas City's convoys do: that a task added to a part joins its convoy
  after the convoy's first sling; that a task can leave a convoy, one a
  build is running on among them; that a second sling builds the new task
  alone and publishes the whole chain; that a convoy whose tasks are all
  closed stays open, or reopens, for it, with `close sweep` leaving a
  waiting part's convoy; and what a round's evidence holds of the rounds
  before it;
- that a round's publish finds its proposal from what its sling recorded,
  the proposal's identifier on the round's task or its build's root, and
  not from the wait's record, so that a round a merge overtook ends
  `overtaken`, closing passing, and opens no second proposal;
- that its `push` records each head in `weforge.wait.heads` before the head
  can reach the forge, as a hand's round does here, so that a merge of the
  round's own head is read as one;
- that a merge during the round leaves the round's work to be settled by
  the rule of this release, and takes no task out of a convoy a build runs
  on;
- that a round not made is discarded by its task alone, `close build
  --discard --task`, touching no other task's worktree, nor the convoy, the
  part, the wait's record or the proposal.

### A hand's proposal, and a branch the Mayor proposes

`ship` and the Mayor's form for a hand's branch meet the same refusal. Each
then records the wait on the bead the work belongs to with `gc
weforge-method wait`, without a build's root. The hand notes on its bead
where the work stands, mails the Mayor that the proposal waits for the
operator's merge, and ends its turn. It does not run `close hand`, since its
work is not merged. Its session holds nothing through the wait, no step
claimed and nothing polled, and the Mayor may close it, the worktree and
the bead staying; an answer or a round is then charged to a hand started
again in that worktree. While a wait's record stands on a charged bead, the
sweep reports that hand neither quiet nor gone. A hand that omits the
record leaves a charged bead with none, which the sweep reports quiet as it
would any, so the omission is seen.

The patrol reads these waits as it reads a part's, and runs no close for
them. At a merge it mails the Mayor, who does what it does today after
merging a hand's branch: runs `gc weforge-method close hand`, removes the
wait's record and closes what the merge completes, a plan's phase bead
among it. `close hand --proposal` proves the merge of the branch's tip by
the rule above, and refuses, as today, where it cannot. When the owner
writes, the Mayor reads and answers as above, and a round is a charge to
the hand, mailed to it or to a hand started in its worktree.

### The card

The card gains a stage, `merge`, after `build`. A line is in it when a
wait's record stands on its current phase's bead, or on a part of it with
no open task beneath, and no build of the line runs; a line whose proposal
was declined is in it whether or not a round's task is open. Each line
there names what waits, `plan` where the record is on the plan's phase bead
and `part <repository>` where it is on a part, and says `waits for the
operator's merge since <time>`, or `declined` once the patrol has recorded
it. `--json`
carries the stage, what waits and the time. The owner so finds in one place
everything that moves only when they act, and can tell a plan to read from
a part to merge.

A line that builds one part while another part's proposal waits stays in
`build` and carries the note `a proposal waits for the operator's merge`.
Every waiting proposal is therefore on the card: in the `merge` stage, where
nothing of the line moves until its owner acts, or as that note. A line in a
round has an open task, so it reads as `build`. A line whose part's merge
left a round's work to be settled, its wait's record marked `merged`,
carries the note `merged; a round's work is unsettled`: in `build` while
the round's task is open, and in `merge` once it is not, since it then
waits on its owner's word. A waiting line is not `parked`, not `idle`, and not
counted under Running; it holds no rig.

**A proving run does not wait for an owner.** A route is proven when its
formula, prompts and roles have carried a part to the build's end, and
where the owner merges that end is the proposal. `route proved` therefore
passes a proving run when its `open-pr` closes at `proposed`, naming the
proposal, and, where the factory merges or the owner has merged before the
proof is passed, when its proposal merges as tested, naming the merge. A
proof passed at `proposed` records the proposal where one passed at a merge
records the merge commit, and `route show`, `route set` and the card accept
either. A proof would otherwise stay open for as long as an owner takes,
and nothing else could be slung in its rig meanwhile.

### What holds each guarantee

| The guarantee | What holds it |
| --- | --- |
| The factory merges nothing for its owner | A program: `weforge-forge merge` refuses without the line (`factory-definition`) |
| A build cannot end at a proposal where the factory merges, or at one nobody reviewed | A program: the merged check |
| A merge the forge records is never refused or left unclosed | A program: the merged rule asks the forge and nothing else |
| No head reaches a proposal that failed the checks or the review | For a build, its gates: publish proposes only after finalization, an approved review and the project's checks on the final tree. For a round, `ship`'s review and the project's checks, which its hand runs before it pushes, by instruction; the convoy round would hold it by programs |
| No commit the factory did not make is replaced | A program: `propose --id` pushes only a head that descends from the proposal's, or leases on the head the factory last proposed |
| No commit is lost that is not proven merged, and nothing is removed that a session works in | A program: `close build`'s proof, its ref for replaced history and its guard; a merge of an earlier head of the factory's leaves its part and the wait's record open until the Mayor settles the round |
| A merge of the factory's own head is read as one | A program: the close judges the merged head against `weforge.wait.heads`, which `close build` writes for a build's tested commit; a round's heads are written by `wait`, which its hand runs before each `propose`, by instruction |
| No entry of the owner's goes unmailed | A program: the patrol mails for every owner's entry the record does not hold, and looks at nothing of the factory's. That an answered entry is not mailed again rests on the Mayor's writing of the entries it read |
| A stranger's comment starts no work, and nor does a collaborator's | A program does not wake the Mayor for an entry that does not count, and marks each entry `counts` and `owner`; that the Mayor starts a round only at an `owner` entry or the owner's recorded decision is an instruction |
| No waiting proposal goes unwatched | For a build, programs: the wait's record is written by `close build` and again by `wake-closed`. For a hand's work, a program writes it, `gc weforge-method wait`, which `ship` runs at the refusal by instruction, and a hand that omits it is reported quiet by the sweep |
| A case the patrol cannot read through is mailed once an episode | A program: the patrol mails a case only where `weforge.wait.reported` does not hold it |
| The factory's words on a proposal are told from its owner's | The forges: each signs an entry with its author's identity, and the factory and its owner have identities of their own (weforge-commons' ADR 0033); and a program: the settings' check refuses an owner's identity that is the factory's |
| The factory dissents where it has grounds, and makes no change that contradicts a stated constraint | The Mayor's judgement, by the fragment's text. A wrong call here costs a round or a reply, and cannot put out a broken change, which the gates above hold |

### What the instructions say

**The Mayor's fragment** gains the wait: that a build in a city whose owner
merges ends at its proposal; the wait's record and who writes it; each mail
of the patrol's and of `wake-closed` and the response to it; that only the
owner's word starts a round, and the answer to anyone else's request; the
two
decisions on a request, with the kinds of objective problem and their
evidence; the round's charge to a hand at the proposal's present head, the
settling of a round's work that a merge left open, and the table of what an
owner may do while it runs; that later parts wait
for a merge; the writing of the entries it read as it answers; that a round
is held whole; that a round's hand starts within the city's capacity; and
that a
waiting proposal is named in every briefing among what waits on whom. It
mails the liaison when a waiting proposal meets a dissent, an objective
problem or a decline that says nothing of what its owner wants, since each
asks something of the operator. A wait that only waits is left to the card
and the briefing, and the liaison is mailed nothing for it. Its sentences
on parks and merges are true of both kinds of city.

**Publish's steps** say what happens in each kind of city. `open-pr` gains
the end at a refusal `operator-merge`, `push` the part's proposal and the
review's record, and the pointer the two outcomes of its last act.

**`ship`, the forge skill and the hand's prompt** say what a hand does at
the refusal, with `gc weforge-method wait`, and how a round is carried: its
gates before its push, each head recorded before it is proposed, and the
proposal's state read before every push. The forge skill teaches `comment`
and `comments`.

**The `route` and `close` commands' help** state the proof at `proposed`
and `close build`'s leaving a part open where a merge is of an earlier
head of the factory's; the `wait` command has help of its own.

**The loop's skill,** `weforge-method.loop`, says in its account of the ship
that where the owner merges, a part's proposal waits and the part closes at
their merge.

**The README** tells an owner what to expect: the factory stops at a
reviewed proposal; merging it in any way the forge records finishes the
part; closing it declines it; writing on it asks the factory something, and
the factory answers there under its own name, the App's on GitHub and its
node's on Radicle; an edit of what they wrote is read as a new entry is;
the factory will say when it disagrees and will not make a change it can
show to be broken; the factory answers anyone with write access and starts
work only at the owner's own word, written from an account or key named as
theirs in the factory's settings or given in their city; on Radicle a merge
is what the patch records, and needs one of the owner's devices among the
repository's delegates; a rebase or a squash already on the default branch
is recorded by pushing it to the patch as a revision; a copy of the default
branch on the factory's node that has diverged from theirs stops their
merges from reaching it, until they merge that copy into their own; setting the merge line while a proposal waits
leaves it waiting, and the factory merges it at the end of the next round;
and on a light install on Radicle the factory reads a proposal's state but
not its owner's word until it has a key of its own.

### The records

One record is proposed in weforge-commons, since it binds the pack, the
forge contract and every project a released factory delivers to. It
decides: a build ends at its reviewed proposal where the owner merges, and
the work waits under a record; the forge is the record of the owner's
verdict, and a merge is what the forge says, with its difference from what
was tested recorded and never a gate; the step that confirms an owner's
merge is the patrol; and the factory answers its owner on the proposal,
under its own identity, by dissent first and by refusing only what it can
show to be broken. It amends ADR 0020, whose contract has thirteen verbs; ADR
0031, whose consequence describing the time before this feature has ended;
and ADR 0032, for the proof at an owner's merge. It cites ADR 0033 for the
two identities, and amends no mark, since no comment carries one.

In weforge-method's own series the builder records the build's end at
`proposed` and the wait's record, and amends ADR 0023, since a refusal
`operator-merge` is not a park; ADR 0024, for the wake's fourth order; ADR
0027, for a proof that ends at `proposed`; and ADR 0030, for the close's
proof, its guard, its ref and the part it leaves open for a round's work.

### The checks

- The forge doubles answer `comments` and `comment` on both adapters, with
  answers captured from GitHub and from Radicle in the plan's trial, and
  `state` for a proposal merged in each way each forge offers.
- The merged check passes a proposal merged at another head, and a proposed
  one only in a city without the line, with a review that counts.
- `close build` on an open proposal writes the record, its tested commit
  first in `heads`, and removes nothing; on a merged one it closes; it
  leaves a worktree an open session names; where a round's task is open, or
  the merged head holds an earlier of the factory's heads but not the
  newest, it records the merge and leaves the part open; and where the merged head
  holds none of the factory's heads it makes the ref at the newest, records
  it and removes the worktrees. At a merge while another build runs in the
  rig, it leaves that build's worktrees and the commit it started from as
  they were. `close hand` refuses a tip the merged head does not hold, and
  `close hand --discard` without `--proposal` leaves an open proposal and
  its branch as they were.
- The patrol's tests cover each row of the states' table and of the round's,
  one mail an episode, a case of `reported` mailed once however often the
  Mayor closes its mail and mailed again when it returns, a run cut short between the close and the mail, a
  comment that does not count, a bot's, a reply that quotes a review's
  record, and a repository on Radicle whose delegates no owner's DID is
  among, which is mailed once and never waited on silently.
- `comments` marks `factory` on the running identity's entries and `owner`
  on the owner's identities' entries alone, on both adapters, with an owner
  of two Radicle devices, one of them not a delegate, whose entries are
  both mailed, and an owner on GitHub whose account was renamed; the settings' check refuses an owner's identity
  that is the factory's, and reports an empty list where a proposal
  waits.
- A proposal that carries only publish's own review wakes no one.
- An owner's entry written while a round runs is mailed although the
  round's review is recorded after it; an entry the Mayor's answer covered
  is not mailed; an edited entry is mailed again, a review's text among
  them; two entries in one second are both mailed; a run cut short between
  the mail and the record mails once while the first mail is open; and a
  write of the record that is lost costs no entry: with the Mayor's write
  dropped, or the patrol's after its mail, the next run mails the entry
  again, and the test fails where any entry of the owner's is in no mail.
- `route proved` passes a proving run at `proposed` and at a merge as
  tested, and `route show` reads either as proven.
- `wake-closed` writes a record its pointer did not.
- `gc weforge-method wait` writes a record where none is and only adds a
  head where one is, and run twice changes nothing more; a charged bead
  with no record whose hand is quiet is reported quiet, and one with a
  record is reported neither quiet nor gone.
- No mail of the patrol's, `wake-closed`'s or `answer`'s carries the text of
  an owner's entry or a store ID.
- In a city whose line is set while a proposal waits, the patrol merges
  nothing, and closes the part once the proposal reads merged.
- The card's tests show the `merge` stage with a waiting plan and a waiting
  part each named, a declined line with a round's task open, the two notes
  on a line in `build`, and a waiting line that is neither parked nor
  running.
- `propose --id` replaces no commit of the owner's: a round's push that
  finds an owner's newer commit on the proposal is refused, and the owner's
  commit stays.
- Publish's `push` records the build's review on the proposal after each
  `propose`.
- `close sweep` leaves the tasks' worktrees and the record of a waiting
  part, closes no part that carries a wait's record, and takes them up as
  usual once the record is gone.
- The close records why a merge is not as tested: a head that was not the
  tested commit, or a default branch that had moved.
- On Radicle, a repository whose owner's DIDs cannot meet its threshold, or
  whose factory's copy of the default branch has diverged from the canonical
  one, is reported by `gc doctor` and mailed once by the patrol.
- The patrol reads state for a wait whose forge names no owner, and for one
  whose list holds the factory's identity, and the card and one mail say
  that the owner's word is not read there.
- At a merge while a round runs, the part stays open with the merge
  recorded, the wait's record is marked `merged` after one mail, and the
  owner's answer on the merged proposal is mailed; a merge of a head of the
  factory's that is not its last does the same; and a merge of the round's
  own head, recorded before its push, is read as tested at that head, and
  the part closes.
- `answer` adds the entries to the record only once the comment is
  written; a write refused `not-installed`, or failed by a revoked token,
  adds nothing, records `weforge.wait.unanswered` and mails the Mayor, and a
  second failure of the same kind mails nothing more.
- The test that there is one path to the forge still passes.

## How this departs from what it was given

The handover's sketch was offered as a starting position, and the design
keeps most of it: the forge as the record, a merge that differs as
information, no time limit, a close as a decline. It departs from the
sketch in three places, each for a reason found in the pack.

- **The build does not resume. It ends, and the close runs.** The brief and
  `factory-definition`'s spec say the build "resumes with no hand". A build
  held open through its owner's time closes its root failed today and is
  reported as a failure twice. What a hand did at the end was confirm the
  merge and close the part, and that now happens with no hand, which is
  what the brief asks.
- **The patrol is an order of its own,** where the sketch had the wake's
  existing sweep, for the reason given under The patrol.
- **A request for changes is not read from the forge's review states
  alone,** for the reason given under Approaches.

The brief also names a build alone. The design covers a hand's proposal and
a branch the Mayor proposes, because `factory-definition` holds the line
for a hand as for a build, and a feature's plan would otherwise wait for a
merge nobody notices.

This design found no objective problem in either of the operator's
decisions of 2026-11-17 on a request for changes.

## For the operator

**Decided, on 2026-11-17.** Four things in this design were the operator's
to decide, and they decided each.

- *After a dissent the factory waits for its owner's answer.* The other
  course was to speak and go to work at once on what was asked. The reason:
  a dissent the work has already overtaken is not a push-back, and a better
  timing cannot be offered for work already done. A round is held whole
  where any request in it meets a dissent or a contradiction found before
  the round, so that the proposal does not change twice (Dissent, and an
  objective problem).
- *No reminder of a waiting proposal in the first release.* The other
  course was a reminder every 72 hours through the Mayor's channel. An
  owner sees a waiting proposal on the card and in every briefing, and
  nothing is sent to them for it. The reason: the card and the briefing are
  where an owner looks at their city, and every waiting proposal is on
  both; a merge is the ordinary end of every part, and an owner who left
  the merge line off chose to merge by hand. A reminder is a rule an owner
  can be offered later as a setting, off until they turn it on. The cost
  first taken, that GitHub may not notify a person of a pull request their
  own account opened, is lifted by the revision of 2026-11-18: the factory's
  pull requests are its App's, and GitHub notifies the owner of them as of
  any other account's in a repository they watch. On Radicle the cost
  stands as first taken.
- *Only the owner starts a round.* The other course was that anyone with
  write access to the repository does, which is the rule `reviews` uses for
  whose review counts. The operator chose the liaison's recommendation and
  gave no reason beyond the choice. The liaison's reason: every round is
  paid from the owner's subscription, and the narrow rule is the cautious
  default, easy to widen later. What others with write access write is
  still read and answered, and a merge by any of them still finishes the
  part (The owner's word).
- *The record of what an owner wrote is a set of the entries the factory
  has taken notice of.* The patrol adds an owner's entry as it mails for
  it, the Mayor adds those it read as it answers, and the patrol looks at
  nothing of the factory's. The other course was to skip the mail when the
  newest entry on the proposal, the owner's or the factory's, is the
  factory's, and to key that entry with the time of its last change. The
  reason: that course can lose an owner's entry. An owner writes while a
  round runs; the round records its review on the proposal before the
  patrol's next run; the newest entry is then the factory's, and the
  owner's is passed over, though the round's own table has it mailed. A run
  cut short, or a forge that could not be read for a while, does the same.
  And the factory's entries are not all answers: a review's record, and a
  note that a head fails its checks, answer nothing the owner wrote. A set
  keeps each entry's key and orders nothing by time, since an order by time
  loses a second entry in one second and trusts a clock on another node.
  Where a forge records no time of change, as GitHub is believed not to for
  a review's text, a digest of the text stands in the key, so that an edit
  is noticed. A README that told owners an edit is ignored would leave the
  factory working from text its owner had corrected, with nothing to show
  them it had not read the correction (The owner's word).

**Decided, on 2026-11-18.** *The feature's scope: one spec and one release,
in which a round is a hand's work, and the convoy round follows once a
trial has measured it* (A round; The convoy round, later). The operator
decided it at about 15:42Z. The other courses were to keep the convoy round
and fix it in place, and to split the owner's word, with its rounds and
dissent, into a spec of its own. The reasons, as put to the operator and
taken: it keeps the decision of 2026-11-17 that answering the owner is in
the first release; it takes the unmeasured convoy machinery, where the
outside review's three gravest findings sit, off the release's path; a
hand can see what happened, a merge during its round included, and the
owner can attach to it and talk with it; and the operator's own city merges
for itself, so only the tests and the proof run will prove this path.
Merging stays the owner's in every case.

## Settled here, and named for the operator

The design settled these by itself, each with its reason in the section
named. They are gathered so that the approval of the spec is an approval of
them, and an objection can name one.

- The build ends at its proposal and does not resume (How this departs from
  what it was given).
- A hand's proposal and a branch the Mayor proposes are in scope (the same
  section).
- The owner, on a proposal, is one of the owner's identities the factory's
  settings name, a list for each forge, and an owner writing from an account
  or key not named gives their word in the city or from one that is (The
  owner's word). This replaces the item of the approval of 2026-11-17 that
  the owner is the identity the factory runs as.
- On Radicle a repository whose delegates no owner's DID is among, or whose
  threshold the owner's DIDs cannot meet, is reported and never waited on
  silently (What counts as the owner's merge).
- The owner on GitHub is held by their account's ID, not their login (The
  owner's word).
- A merge line set while a proposal waits leaves it waiting, and the next
  round's merge merges it (The build ends at its proposal).
- A merge of an earlier head of the factory's leaves its part and
  the wait's record open until the Mayor settles the round's work (The
  close at an owner's merge; A round).
- No count limits the rounds of a part (A round).
- What an objective problem is, in three kinds, and that an owner changes a
  stated constraint where it is written (Dissent, and an objective problem).
- A declined proposal changes nothing until its owner says what they want
  (A proposal closed unmerged, or gone).
- On Radicle, a merge the patch does not record is not seen, and is finished
  by hand on the owner's word (What counts as the owner's merge).
- A waiting proposal is not rebased unasked (Non-goals).
- A proof passed at `proposed` records the proposal where one passed at a
  merge records the commit (The card).

The approval of 2026-11-17 also held the item that the factory writes on a
proposal under its owner's own name, with a mark that says it is the
factory. The operator has said that approval did not cover it, and their
decision of 2026-11-18 replaced it: the factory writes under its own
identity, and no comment carries a mark.

## Findings this feature takes

| Finding | Disposition |
| --- | --- |
| Publish records no review through the forge contract, so a dispatched part's proposal carries its review in its description alone (filed from `github-adapter`'s plan, in weforge-method's scope) | Taken whole: `push` records the build's review with `review` after each `propose` |
| A stop for the owner's merge is reported as a park and closes its build's root failed | Taken whole, by the build's end at `proposed`. The same holds of every other park, which is filed in weforge-method's scope and waits on the pointer's wait |
| `factory-definition`'s upgrade reads `weforge.forge.merge.refused=operator-merge` on an open helper root to know a build stopped at its proposal | Taken whole: such a build has ended and holds no open root, and the upgrade's exception goes |
| A route's proof ends only on a merge and holds its rig until then, so a proving run in a city whose owner merges would hold its rig for as long as the owner takes | Taken whole: `route proved` passes at `proposed` |
| On Radicle a rebase or a squash pushed without a revision leaves the patch open (`factory-definition`'s second spike) | Taken as a limit, stated in the README, and filed in weforge-method's scope, parked |
| On GitHub the factory's comments, its reviews and its owner's words come from one account | Taken whole, by the two identities of weforge-commons' ADR 0033, which the revision of 2026-11-18 put in place of two marks |
| `close build` run by itself guards no worktree a session works in, and its discard is of a whole part | The guard taken whole; a hand's round is discarded by a slug of its own, and the discard of one task is kept for the convoy round |

## Parts, in order

The feature is built in two halves (The revision for the Radicle-only
release). The factory release carries its Radicle half and follows
`factory-definition`'s part that holds the autonomy settings, on `main`. The
next release carries its GitHub half and follows `github-adapter`'s part that
builds the adapter and the review verbs.

1. *The trial, in the plan phase.* On a scratch GitHub repository and a
   scratch Radicle repository, and in a scratch city, the planning hand
   measures what this spec leaves open (Left to the planner and the
   builder) and captures the forges' answers for the doubles. Where the
   trial contradicts the design, the spec is revised from it before the
   build.
2. *weforge-commons, the record.* A hand.
3. *weforge-method, the build, on Radicle.* Its tasks dispatched: the merged
   rule's two halves, the merged check and `close hand`'s proof; on the
   Radicle adapter, `comments` and `comment`, the owner's DIDs read from the
   factory's settings and their check, `state`'s head for a merged patch,
   `propose --id`'s refusal, `default-branch`'s owner reading, and `review`
   and `reviews`, which `github-adapter`'s part would have built and which
   this half builds as that part's plan decides them; `close build` on an
   open proposal and at an owner's merge, with its guard, its ref for
   replaced history and the part it leaves open for a round's work; `close
   sweep`'s leaving of a waiting part; `gc weforge-method wait`; the wake's
   fourth order and the record of what an owner wrote, `wake-closed`'s case
   and the sweep's rule for a hand whose proposal waits; the card's stage and
   notes; `route proved` at `proposed`; publish's steps and the pointer; the
   Mayor's fragment, `ship`, the `radicle` skill in the forge skill's place,
   the hand's prompt and the loop's skill; the commands' help and the README;
   the records in this repository's series; the upgrade's exception removed.
4. *The drill on Radicle.* The Mayor, with a hand, in a scratch city made
   from the template with no merge line, on a scratch Radicle repository
   whose delegates include an owner's DID.
5. *weforge-method, the build, on GitHub, in the next release.* The GitHub
   adapter's half of each verb part 3 builds on Radicle, with `branches` and
   `delete-ref` there and the close's deletion of the proposal's branch; the
   owner's identity from the factory's settings for GitHub; the forge skill
   and the README's passages for GitHub.
6. *The drill on GitHub, in the next release.* The Mayor, with a hand, in a
   scratch city with no merge line, on a scratch GitHub repository the
   factory's App is installed on, after what needs the App is measured.

WeForge's own city needs no part. It holds the merge line, and what changes
there is named under Goals.

## Completion

The feature is complete when both halves are. Its Radicle half, the factory
release's gate, is complete when, on the delivered factory:

- in a scratch city with no merge line, a part of at least two chained
  tasks was slung against a Radicle repository, its build ended at a
  reviewed patch with no park and no failure mailed, the rig was free, the
  card showed the line under `merge` as a part, and the patrol's runs while
  the patch carried only the build's review mailed no one;
- its owner wrote a request on the patch from one of their listed devices,
  the Mayor was mailed within two runs of the patrol and answered there by
  the factory's node, no second mail came for the entry it answered, and a
  round, worked by a hand, updated the same patch and waited again;
- its owner wrote two requests at once, one of which met a dissent, and
  nothing was slung until they had answered;
- the owner edited a request they had written, and the Mayor was mailed of
  it;
- a request that breaks the project's checks was not made: the patch's head
  did not move, the factory's comment named the failing command with its
  output, and the discard of that round's hand left the patch, the build's
  worktrees and the wait in place;
- the owner pushed a revision of their own to the patch and merged it, and
  within two runs of the patrol the part was closed, the build's worktrees
  were gone, the merge was recorded as not of the tested commit, the Mayor
  was mailed, and no hand acted between the merge and the mail; and a squash
  pushed to the default branch without a revision left the part waiting
  until the owner pushed it to the patch as one;
- the owner's merge commit closed a part the same way;
- the owner merged a patch while a round's hand was working on it, the part
  stayed open with the merge recorded, the hand pushed nothing, the Mayor
  asked on the patch whether the round's work was still wanted, and the
  owner's answer was mailed and settled it;
- a second patch was archived unmerged, the Mayor was mailed that it was
  declined, and nothing was removed;
- a plan's branch, proposed by the Mayor's form, waited, showed on the card
  as a plan, and was noticed at its merge;
- a comment from a node that is neither a delegate nor one of the owner's
  listed devices woke no one;
- a request written from a second delegate that is not the owner's was
  answered on the patch and started no round until the owner wrote that they
  wanted it;
- a copy of the default branch on the factory's node that diverged from the
  owner's was mailed once as one where the owner cannot merge, and the owner's
  device that is not a delegate had its entries reach the factory's node;
- in WeForge's city, with its merge line, a dispatched part merged through
  the loop as before, with no hand between the sling and the part's close,
  and its proposal carried the build's review;
- the checks pass, and the record is on weforge-commons' `main`.

Its GitHub half, in the next release, is complete when, on the delivered
factory:

- in a scratch city with no merge line, a part of at least two chained
  tasks was slung against a GitHub repository, its build ended at a
  reviewed pull request with no park and no failure mailed, the rig was
  free, the card showed the line under `merge` as a part, and the patrol's
  runs while the pull request carried only the build's review mailed no
  one;
- its owner wrote a request on the pull request, the Mayor was mailed
  within two runs of the patrol and answered there by the factory's App,
  no second mail came for the entry it answered, and a round, worked by a
  hand, updated the same pull request and waited again;
- its owner wrote two requests at once, one of which met a dissent, and
  nothing was slung until they had answered;
- the owner edited a request they had written, and the Mayor was mailed of
  it;
- a request that breaks the project's checks was not made: the pull
  request's head did not move, the factory's comment named the failing
  command with its output, and the discard of that round's hand left the
  pull request, its branch, the build's worktrees and the wait in place;
- the owner pushed a commit of their own to the pull request and merged it
  by squash, and within two runs of the patrol the part was closed with the
  merge commit, the build's worktrees and the pull request's branch were
  gone, the merge was recorded as not of the tested commit, the Mayor was
  mailed, and no hand acted between the merge and the mail;
- the owner merged a pull request while a round's hand was working on it,
  the part stayed open with the merge recorded, the hand pushed nothing,
  the Mayor asked on the pull request whether the round's work was still
  wanted, and the owner's answer was mailed and settled it;
- a second pull request was closed unmerged, the Mayor was mailed that it
  was declined, and nothing was removed;
- a plan's branch, proposed by the Mayor's form, waited, showed on the card
  as a plan, and was noticed at its merge;
- a comment by an account without write access woke no one;
- a request written from a second account with write access was answered on
  the pull request and started no round until the owner wrote that they
  wanted it;
- the checks pass.

## Left to the Mayor

- The feature's brief on its epic, rewritten from this spec; the plan's
  opening; and the dispatch.
- The plan's hold: it is written once `native-watch` has answered whether
  native gates carry the wait, and this spec is revised from that answer
  first (Constraints).
- The convoy round, filed as later work of its own with its trial (The
  convoy round, later).
- The scratch city and the two scratch repositories of the trial and the
  drill, and their removal; the GitHub repository's deletion is the
  operator's, as the factory's App cannot delete one.
- The record's number in weforge-commons, the next free at its merge.
- The order against `factory-definition` and `github-adapter`: the Radicle
  half's build is slung once `factory-definition`'s part named above is on
  `main`, and the GitHub half's once `github-adapter`'s is, in the next
  release; the plan is written against their merged text or their plans.
- The finding on publish's review, closed on this feature's merge.

## Left to the planner and the builder

The trial measures, and the plan states:

- whether an owner watches, and is notified of pull requests in, a
  repository the factory's App created for them;
- how an owner's approving review and their review that requests changes
  read through `comments`; how a comment, a review's text and a comment on
  code each read through the REST calls the App's token may make, and which
  of them carry a time of last change; and how GitHub marks a bot, the
  factory's App's own among them;
- how the merged head of a pull request is brought into the repository for
  the descent test, where the owner pushed to it;
- what Radicle records when a delegate merges a patch by a merge commit, by
  a rebase and by a squash, each with and without a revision of their own,
  and how a patch's reviews and comments read in `rad cob show`, an edit's
  time among it;
- on Radicle, whether a comment written by a listed device that is not a
  delegate, and one written by the factory's node once it is no longer a
  delegate, reach the network's seeds; and what the canonical default
  branch is, with a threshold of one, when the factory's node's copy of it
  is behind the owner's and when the two have diverged;
- whether a build reads the rig's checkout after its start, so that a close
  levelling it while the build runs could move what the build reads.

The builder decides: the names of the keys that
record how a merge differs and that name the ref on the part; the patrol's
time limit; the wording of the mails; how the card prints an empty `merge`
stage; how `route proved` is told of a proposal and where its record holds
one; how the record of read entries, the heads and the reported cases are each
laid out in one key; and the names
and numbers of the records.

## The revision of 2026-11-18

The operator decided on 2026-11-18, at about 04:49Z, that on every forge the
factory signs as itself and the owner as themselves, and that on GitHub the
factory is a GitHub App of its own (weforge-commons' ADR 0033). This spec
had the factory write on a proposal under its owner's own name with a mark,
and take the owner to be the identity the factory runs as. The operator
said their approval of 2026-11-17 did not cover the first: what they had
stated was a fact of Radicle, that a node signs as itself. The revision was
made with `github-adapter`'s, in an envoy brainstorm with the liaison in the
user's chair; everything else this spec decided stands.

What the revision changed:

- Terms: the owner's word and the factory's identity, by authors, not by a
  mark.
- Constraints: the App is the author of the factory's proposals, so the
  owner can approve and request changes and GitHub notifies them; Radicle's
  delegates.
- Approaches: how a request for changes is read, its choice kept and its
  reason restated.
- The owner's word: the comment mark retires; `comments` marks `factory`
  and `owner` by the two identities; the owner's identities are a list for
  each forge in the factory's settings, checked against the factory's own.
- What counts as the owner's merge: who can merge, and on Radicle the
  owner's DIDs among the delegates, never a silent wait where they are not.
- What holds each guarantee, What the instructions say, The records, The
  checks, Settled here, Findings, Parts, Completion and Left to the planner:
  each brought level with the above.
- For the operator: the cost taken under the decision on no reminder is
  lifted on GitHub.

Settled with the liaison, for the operator's approval of the revision: the
owner's identities as a list for each forge, read from the factory's
settings; the requirement on a Radicle repository's delegates and its
threshold; and that a light install on Radicle runs no patrol until the
factory has a key of its own, which is filed for the change that builds the
install.

The outside review of 2026-11-18 found that the owner's Radicle DIDs had no
home and no writer, and that a factory's node removed from the delegates
could not publish the planning store or a delivery's tags; the revision
gives the DIDs the factory's settings for Radicle, and keeps the factory's
node a delegate with a threshold of one.

The liaison's check of this spec's design method, on 2026-11-18, found four
things the revision takes in, each restoring a guarantee the approved spec
states or adding the test that holds it: the patrol reads a proposal's
state for every wait, and only its reading of the owner's word needs the
owner named, with the card and one mail saying where it is not read; at a
merge while a round runs, the part closes, the round's work is settled on
its own, the wait's record is removed with the merge's mail, and the
round's publish ends `overtaken`, which is no failure, a rule the outside
review's findings then replaced (below); the checks gain the lease, the
round's taking over the record, `close sweep` around a waiting part, the record of why a merge is not as tested, and Radicle's threshold;
and the factory's answer has a failure state, the owner's entries recorded
as read only once the answer is written. A fifth, whether rounds, dissent
and comments become a spec of their own, went to the operator, who decided
the scope (For the operator).

The operator's decision on scope, and an outside review of this spec's
revision that they asked for, both of 2026-11-18, were taken in together.
Under the decision a round is a hand's work (A round), and what concerns the
convoy round alone is kept for its trial (The convoy round, later). The
review's findings, each with what the revision did:

- A merge of a round's own head was read as a merge of the old build: the
  wait's record holds every head the factory has put on the proposal,
  written before it can reach the forge, and the close judges a merge
  against them.
- An overtaken round's publish could not find its proposal, and a convoy
  lost a task while a build ran on it: no round's publish runs in this
  release, the hand reads its proposal from the wait's record, which now
  stands until its round is settled, and both points are kept for the
  convoy round.
- The Mayor's question on a merged proposal was never read: a merge that
  leaves a round's work unsettled leaves the part and the wait's record
  open, marked `merged`, and the patrol reads the owner's answer.
- A light install was described two ways: it reads state and not the
  owner's word, in every place.
- An owner's entry from a listed device that is not a delegate went
  unmailed: the patrol reads the entries that count or are the owner's.
- "Mailed once" had no state behind it: `reported` holds each case, and the
  order of reading is the one thing kept in the wake's state file.
- A hand's record was written by instruction alone: `gc weforge-method
  wait` writes it, a hand that omits it is reported quiet, and a waiting
  hand's session holds nothing and may be closed.
- The merge line set during a wait contradicted itself: it leaves a waiting
  proposal waiting, and the next round's merge merges it.
- Two claims on Radicle: a node no longer a delegate is no longer a failure
  `answer` reports, and what Radicle carries and makes canonical is
  measured in the trial.
- The native-gates hold was absent: it is named under Constraints and
  Approaches, and the question of who may start a round, decided, is no
  longer listed as open.
- Testability: the checks and the completion gain a merge during a round;
  Radicle's comments, answer and round; the anti-goal on mails; the
  levelling of a rig's checkout while another build runs; and a failing
  condition for a lost write.
- Clarity: the list under Settled here is whole again, the owner on GitHub
  is held by account ID, and GitHub's notification for a repository the App
  created is measured.

The revision's order is `github-adapter`'s: an outside review of the
finished revision, then the operator's approval through the liaison, then
the Mayor's merge of both branches together.

## The revision of 2026-11-20

The plan's trial measured what the spec leaves to the planner. Its record is
`docs/superpowers/builds/owner-merge-plan/trial.md`, cited here by its facts.
Where the spec said a section would be revised from the trial, it now says
what was measured; nothing the operator decided changes.

- What counts as the owner's merge, on Radicle: a merged patch names its
  merged revision and that revision's commit, and no merge commit (fact
  13); a squash or a rebase already on the default branch is recorded by
  pushing it to the patch as a revision afterwards (fact 14), which the
  README tells the owner.
- Who can merge: with a threshold of one, the canonical branch follows the
  owner's copy where the factory's is behind it, and freezes where the two
  diverge, so that the owner's merges stop reaching it (facts 15 and 17). A
  diverged copy is reported as an owner who cannot merge, by `gc doctor`, by
  the patrol's mail and on the card; the remedy is the owner's merge of the
  factory's copy into their own, and the factory's node never moves its copy
  to agree.
- The owner's word: the factory's node holds a listed device's entries,
  where that device is not a delegate, only by seeding the repository with
  the scope `all` or following the device (fact 11), and `gc doctor` reports
  a listed device it would not hold.
- The checks gain the diverged copy.

What the trial could not measure needs the factory's App (fact 19); it is
measured by github-adapter's App trial, or by a hand with the App before the
plan's part 8 is slung (its part 4 before the revision for the Radicle-only
release), and where it contradicts the spec the spec is revised from it
then.

## The revision for the Radicle-only release

The operator decided on 2026-11-20, at about 03:32Z, that the factory release
is Radicle-only, and that GitHub support moves to the next release, first in
it, owner-merge's GitHub half among it; the approved GitHub specs stand as
that release's first work. Their reasons: WeForge loses none of its identity
by shipping on Radicle alone; the Radicle path works end to end, and the city
proves it by shipping on Radicle every day; the GitHub side is new machinery,
an App never built among it; and before the factory ships GitHub with
confidence, it has to ship on GitHub every day itself. This revision says
which half of the feature each release carries. No design changes, and
nothing designed for GitHub is removed.

- **The factory release carries the Radicle half:** every part of the design
  that names no forge, and the Radicle reading of each of the forge's verbs.
  Its build follows `factory-definition`'s part alone, and needs nothing of
  `github-adapter`, the factory's App or what the trial left to the App.
- **`review` and `reviews` on Radicle,** which publish's review and the
  merged check's proposed case need, were `github-adapter`'s to build. That
  part is the next release's, so the Radicle half builds them, as
  `github-adapter`'s plan decides them, and `github-adapter` builds GitHub's
  beside them.
- **The forge skill** is `github-adapter`'s and does not exist in the
  factory release, so what this spec gives it is taught in the `radicle`
  skill until then. `ship`'s update of a patch goes through `propose --id`,
  so that a round's push meets the refusal of "A round" on Radicle as it
  would on GitHub.
- **The next release carries the GitHub half:** the GitHub reading of each
  verb; `branches` and `delete-ref` on GitHub, with the close's deletion of
  the proposal's branch; the owner's identity from the factory's settings
  for GitHub; what needs the factory's App (the plan's trial, fact 19); the
  words for GitHub; and the drill on GitHub.
- **Where the Design, What the instructions say or The checks give GitHub's
  reading,** that reading is the GitHub half's. On Radicle, `answer`'s
  refusal is `gone`, and its failure is the forge's write failing, where on
  GitHub they are `not-installed` and a revoked token. `state --wait` is
  `github-adapter`'s; on Radicle a plain `state` reads `ci`, which is `none`
  there, wherever this spec reads `ci` after `state --wait`. The check that
  the test of one path to the forge still passes is the GitHub half's, since
  `github-adapter` adds that test; in the factory release the rule holds and
  each part's review reads it.
- **The verbs the Radicle half gives the skills.** The Mayor's form for a
  hand's branch and for a branch it proposes, and a round's review, go
  through `weforge-forge`, as "A round" and "A hand's proposal, and a branch
  the Mayor proposes" have them; `github-adapter`'s part would have written
  that form and moved that review, so the Radicle half does it there.
- **Parts, in order and Completion are split by half.** The Radicle half's
  drill runs on nodes of the drill's own: an owner's device, a second device
  of theirs that is not a delegate, a second delegate that is not the
  owner's, and a stranger's node. It asks the operator for no account and no
  leave. The GitHub half's drill needs what the drill on GitHub always
  needed.
- **The feature is complete when both halves are;** the factory release's
  gate is the Radicle half's completion.

## Inputs

- The handover brief of 2026-11-17, in the operator's own record; the
  operator's two decisions of that day on a request for changes, and their
  decisions on this spec, as recorded on the feature's design bead; and the
  Mayor's mail that carried the six revisions.
- weforge-commons' ADRs 0013, 0016, 0020, 0022, 0023, 0030, 0031 and 0032,
  and, for the revision of 2026-11-18, ADR 0033 as proposed,
  `CONTRIBUTING.md`, and `factory-definition`'s amended spec: The line, The
  factory's autonomy and Left to the Mayor.
- This repository's `docs/superpowers/specs/2026-11-11-github-adapter-design.md`,
  and, at commit `34ecf013f2b1` in this repository's history,
  `2026-11-12-clean-close-design.md` and `2026-11-12-city-capacity-design.md`;
  `factory-definition`'s plan, Decisions "The merge" and the second spike's
  point 3; `github-adapter`'s plan, "The dispatched build's review on
  GitHub"; ADRs 0023, 0024, 0027 and 0030.
- This repository's `src/merged.rs`, `src/forge.rs`, `src/wake.rs`,
  `src/close/build.rs`, `src/close/hand.rs`, `src/close/sweep.rs`,
  `src/capacity/pipeline.rs` and `src/capacity/card.rs`; publish's four
  steps and the build pointer's; the Mayor's fragment; the wake's orders;
  the `route` and `close` commands' help.
- Gas City's `gastown` pack at the city's pin: `commands/pr-merge-reconcile`.
- GitHub's documentation as read on 2026-11-17: reviewing proposed changes
  in a pull request, the REST calls for pull request reviews, and
  configuring notifications; and as read on 2026-11-18 for the revision,
  each page listed in `github-adapter`'s spec's Inputs: approving a pull
  request with required reviews, about protected branches, the REST calls
  for issue comments and for a user's permission on a repository, and
  configuring notifications.
- Two outside reviews of 2026-11-17, each by a fresh session, and one of
  2026-11-18, of the revision; the operator's decision on scope of
  2026-11-18 and their hold of 2026-11-17 on this feature's plan.
- For the revision for the Radicle-only release: the operator's decision of
  2026-11-20 on the factory release, as recorded on the release's epic;
  `github-adapter`'s plan, its Decision "The review's record" and its Tasks
  4.1, 4.6 and 4.7; `factory-definition`'s plan, its Task 3.5; and the
  trial's facts 20 to 22.
