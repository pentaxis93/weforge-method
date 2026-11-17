# Owner merge: a build ends at its reviewed proposal, and the city reads its owner's verdict from the forge

Date: 2026-11-17. Status: proposed to the operator for approval, with two
choices open (For the operator). Derived from first principles by a design
session working alone, which is the method the operator chose for this design
on 2026-11-17; it has had no outside review yet.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `owner-merge`. A gate of the factory release. It follows
`factory-definition`, whose refusal of the merge it designs the waiting for,
and `github-adapter`, whose adapter and review verbs it builds on.

## Intent

A released factory does not merge its own work. `factory-definition` made the
merge an autonomy setting: unless the city's `weforge.toml` says `merge =
"factory"`, `weforge-forge merge` refuses with `operator-merge`, and a build
stops at its reviewed proposal until its owner merges it. That feature built
the stop and left the waiting to this one.

Until this feature the stop is a park, and a park is how the factory reports
a failure. Read in the pack on 2026-11-17, a build that stops for its owner
does all of this:

- **It reports a failure.** The publish helper's merge step is set
  `blocked`, the Mayor is mailed that a build parked, and the card marks the
  line `parked`. A publish that parks also closes its build's root failed,
  and the wake mails that failure too. The session that waits for the
  publish helper waits by polling, which no session can do for days.
- **It needs the Mayor's hand at the end.** After the owner merges, the Mayor
  records a resume and sets the step open; a session starts, reads the forge
  and confirms what a program could have read.
- **It accepts one kind of merge.** The merged check wants the proposal's
  head to be the tested commit. An owner who squashes or rebases, which
  GitHub offers beside every merge button, has merged work the check cannot
  confirm, and the Mayor finishes the part by hand.
- **It has no answer for an owner who does not merge.** An owner may ask for
  a change, or close the proposal. Neither is read by anything.

The same stop meets a hand. A feature's plan reaches `main` by a proposal
too, so in a released factory every feature waits for its owner at least
twice, once for its plan and once for each part.

This feature makes the wait a state of the work and not a failure of a
build. A build ends when its proposal is reviewed and on the forge. The work
then waits, under a record the card shows as a stage of its own, and the
city reads its owner's verdict from the forge on a patrol: a merge closes
the part with no hand, in whatever form the owner merged; a proposal closed
unmerged is reported as declined; and what the owner writes on the proposal
reaches the Mayor, who answers by the operator's two decisions of
2026-11-17.

## Terms

**An owner** is whoever holds a city, as in `factory-definition`. The pack's
own text says "the operator" for that person, and this spec says "owner"
except where it gives the pack's words.

**A proposal** here is a pull request or a Radicle patch: what the forge
contract's `propose` makes. A decision sent to the owner through `escalate`
is also called a proposal in the records; this spec calls that an
escalation.

**The wait** is the time between a reviewed proposal and its owner's
verdict. **The verdict** is the owner's merge of the proposal or their close
of it unmerged.

**The owner's word** is anything written on a proposal by an account with
authority over its repository that does not carry the factory's mark (The
owner's word).

**A round** is one piece of further work on a waiting proposal that its
owner asked for.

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
answered. A wait holds no session, spends nothing, wakes no one and has no
time limit, and a released factory takes no decision from its owner's
silence (ADR 0031).

**The factory never puts out a change it knows is broken.** Nothing reaches
a proposal that has not passed the gates a first delivery passes.

**A cautious default is held where the act happens** (`factory-definition`).
A program holds each guarantee this feature makes, and an instruction to the
Mayor describes it.

**A distribution supplies the minimum glue.** Each piece is first sought in
what Gas City and the pack already do.

**The obligation to dissent holds for every agent,** the factory toward its
owner included (the operator's decision of 2026-11-17).

## Goals

- A build that reaches the merge in a city whose owner merges ends there, in
  success, and its rig is free.
- The card shows every line that waits for its owner in a stage of its own,
  with how long it has waited.
- An owner's merge is noticed within one run of the patrol, and the part is
  closed and what the build left is removed with no session and no hand.
- A merge by a merge commit, a rebase or a squash is accepted alike on
  GitHub, and on Radicle whatever Radicle itself records as the patch's
  merge.
- A merge that is not of the tested tree is accepted and recorded as such.
- A proposal closed unmerged is reported once, and nothing is removed for
  it.
- What an owner writes on a proposal reaches the Mayor within one run of the
  patrol, and the factory's answer is written on the proposal, marked as the
  factory's.
- A round passes every gate a first delivery passes and updates the same
  proposal.
- A hand's proposal and a branch the Mayor proposes wait and are noticed the
  same way.
- A city that sets `merge = "factory"` runs as it does today.

## Non-goals

- **A fourth phase.** A feature keeps the three phases of weforge-commons
  ADR 0030. The wait is a stage on the card and a record on a bead, and no
  phase bead is made for it.
- **A time limit on a wait, or a reminder of one** (For the operator, the
  second choice).
- **Keeping a waiting proposal fresh.** The factory does not rebase or
  rebuild a waiting proposal because its target moved. Its owner asks, and
  that is a round.
- **Building on an unmerged proposal.** A later part of a feature waits for
  the part before it to merge, as today.
- **Recognising a merge the forge did not record.** On Radicle a rebase or a
  squash pushed to the default branch without a revision of the patch leaves
  the patch open (Constraints). The design reads the patch and does not
  search the branch for its content.
- **A round on a proposal whose head the owner has changed,** by a build.
  Such a round is a hand's work (A round).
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
- A request acted on because of who wrote it on a public repository: only
  an account with authority over the repository speaks for its owner.
- The text of what an owner wrote, or a store ID, in a mail.
- A second path to the forge. Every read and write here goes through
  `weforge-forge`.

## Constraints

- **The refusal, as `factory-definition` plans it.** Without the line,
  `weforge-forge merge` prints `{"refused": "operator-merge", "detail":
  ...}` and exits 3, before any forge call. `ship`, the `radicle` skill and
  the Mayor's form for a hand's branch all merge through it.
- **A park, as it runs today.** The merge step is set `blocked` with
  `gc.work_outcome=blocked`, and the Mayor resumes it in place
  (weforge-method ADR 0023). The session that waits for the publish helper
  polls for the helper's whole run and through any park (`clean-close`'s
  spec, The pointer's wait). A publish that parks closes its build's root
  failed, and the wake mails a resumed publish's merge from the helper's
  close (weforge-method ADR 0024, and the pack's commit of 2026-11-14 that
  mails it).
- **The merged rule, as it stands.** `merged::merged_commit` passes a
  proposal that reads `merged` with a merged commit, whose `head` is the
  tested commit and whose `ci` is `pass` or `none`. The merged check and
  `close build` both judge by it.
- **GitHub, as `github-adapter`'s spec records it.** `state` reads a merged
  pull request as `merged` with GitHub's merge commit, however it was
  merged, and `head` stays the pull request's head commit. Every merge
  GitHub makes writes a new commit. The factory works as the owner's own
  account (weforge-commons ADR 0022), so the author of every proposal is the
  owner.
- **GitHub's reviews, read in its documentation on 2026-11-17.** "Pull
  request authors cannot approve their own pull requests." The pages do not
  say whether an author may submit a review that requests changes; the
  design does not depend on the answer, and the plan's trial measures it. A
  person's notification of their own activity is a setting of their
  account, which the design does not rely on either.
- **Radicle, as `factory-definition`'s second spike ran it.** An owner's
  merge commit of the tested head made the patch merged at that head. A
  rebase left the patch open.
- **Gas City's `gastown` pack, read at the city's pin.** Its
  `pr-merge-reconcile` keeps work in a pull request's mode `blocked` under a
  record of the pull request, and a patrol closes it once GitHub reports the
  merge and the merge commit is on the target. Merge, squash and rebase all
  qualify, "because GitHub's merge commit, not the PR head, is checked". A
  pull request closed unmerged, or merged with a changed head, is escalated.
- **The wake's sweep** runs every five minutes with a two-minute limit and
  reads every `blocked` workflow step. **The card** derives a line's stage
  from its phase beads and marks a line `parked` when any bead of it is
  `blocked`.
- **`close build`** removes a build's worktrees, closes its convoy and
  closes its part or records the merge on it, after proving the merge
  (weforge-commons ADR 0032). It removes only what it can prove merged.
- **WeForge's own city sets the merge line,** so this feature's path never
  runs there, and its proof needs a city without the line.

## Approaches

**Where the wait is held.** Two were weighed.

*The merge step stays `blocked` and is resumed in place when the owner has
merged,* which is the present park with the Mayor's resume done by a
program. It keeps one workflow from sling to close. But the hold is Gas
City's word for work that cannot go on, so the card and the sweep read it as
a park unless each learns an exception; the session that waits for the
helper cannot wait for days, so the build's root closes failed in the
meantime; and after the merge a session is started to confirm it.

*The build ends at its reviewed proposal, and the work waits.* Chosen. Gas
City's own build ends there in success: its `publish` pushes a branch and
opens a pull request. The part, which is the record of what a repository is
to receive, stays open and carries the wait. Nothing is blocked, nothing
polls, the rig is free, and what remains to do after the merge is the close,
which is already a program.

`gastown`'s shape is taken in its substance: unfinished work carries a
record of its pull request, a patrol reads the forge, and the forge's merge
commit, not the head, decides.

**What counts as the owner's merge.** *The tested commit, as today:* the
factory's own merge needs it, but applied to an owner it is a condition on
their act, and a squash fails it. *What the forge says, with the difference
recorded:* chosen. The merge stands whatever the factory thinks of it, so
the only thing left in the factory's power is to record truthfully what was
tested and what was merged. `gastown` escalates a merge whose head changed;
here that is the owner's right, and it is information.

**How a request for changes is read.** *The forge's review states,* a
review that requests changes on GitHub and a rejecting review on Radicle:
the handover's starting point. On GitHub the factory writes as the owner's
account, so the owner is the author of the proposal, and GitHub's review
states belong to people other than the author. The one person the first
release serves could not use them. *Everything the owner writes on the
proposal, read by an agent:* chosen. A request, a question and a thank-you
arrive the same way, and telling them apart is judgement, which is an
agent's work. The program's part is to notice that the owner has written.

**Who answers the owner.** *A session of the build,* started when the owner
writes: it would judge a request against the feature's design on a model
the build's roles are held to, and could not start further work. *The
Mayor:* chosen. It holds the feature's brief, it may take a design-grade
judgement to a premium model, and adding work to a part and slinging it are
already its acts.

**How a round is worked.** *A hand on the proposal's branch:* it can start
from any head, but it leaves the part half a build's and half a hand's, and
its work passes a different set of gates. *A task added to the part and the
part's convoy slung again:* chosen. The round passes the task review, the
build's review, the project's checks and publish's own, so that the factory
puts out nothing it knows is broken by the same mechanism as for the first
delivery, and the pack already slings a convoy again after a stopped build.

## Design

### A proposal's states

From the reviewed proposal on, the forge holds the state and the city reads
it.

| The forge says | The city does |
| --- | --- |
| Open, and its owner has written nothing new | Nothing. The work waits |
| Open, and its owner has written | Mails the Mayor once, who reads it and answers (The owner's word) |
| Merged | Closes the part and removes what the build left; mails the Mayor once |
| Closed unmerged | Mails the Mayor once that the proposal was declined; removes nothing |
| Nothing the patrol can read | Mails the Mayor once for the episode |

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
it proposed, after each `propose`. This takes the finding
`github-adapter`'s plan left: a dispatched part's proposal carried its
review in its description alone, and in a released factory the proposal is
what the owner reads before merging.

The build pointer copies the helper's records and runs `gc weforge-method
close build <build root>` as its last act, as today. For a build whose
proposal is open and whose helper records `proposed`, the command removes
nothing and closes nothing: it writes the wait's record on the part and
prints `waits: part <part>: proposal <id>`. The build's root then closes
passing.

`wake-closed` mails the Mayor once when such a root closes, as it does for a
merge, with the case that a proposal waits for the operator's merge.

The line is read when a merge step runs. An owner who sets `merge =
"factory"` while proposals wait changes what later builds do; a proposal
already waiting stays theirs to merge.

### The wait's record

A wait is a few keys on the bead the work belongs to: a part, or the phase
bead of a plan.

| Key | Holds |
| --- | --- |
| `weforge.wait.proposal` | The proposal's identifier, as the forge contract gives it |
| `weforge.wait.repository` | A checkout of the repository that stays: the rig's, or the repository's main checkout |
| `weforge.wait.since` | The UTC time the wait began |
| `weforge.wait.build` | The build's root, where a build made the proposal |
| `weforge.wait.declined` | The UTC time the patrol read the proposal closed unmerged; absent otherwise |

`close build` writes the first four for a build. A hand and the Mayor write
the first three with `gc bd update`, as the Mayor writes a charge's record.
The patrol writes the last, and removes it when a proposal is reopened.

The record stands while the proposal is open, through any round, and is
removed by whatever ends the wait: `close build` at a merge, and the Mayor
at a merge of a hand's work or on the decision that follows a declined
proposal.

The bead is not set `blocked`. `blocked` is the pack's hold for work that
cannot go on (weforge-method ADR 0023), and nothing stops this work from
going on but its owner's time.

### The patrol

The wake gains a fourth order, `wake-waits`, which runs `weforge-wake waits`
every five minutes. It reads the open beads that carry a wait's record in
the city's scope and each rig's, and for each asks the forge for `state`
and, while the proposal is open, `comments`, through `weforge-forge` with
the recorded repository. It then acts by the table above.

It is an order of its own and not a case of the sweep because it reads a
forge over the network and its close removes worktrees, and neither should
hold the two-minute run that reports a quiet hand or a blocked step. It
reads the waits least recently read first and stops at its time limit, so a
city with many waits reads each in turn.

Its mails follow the wake's rules (weforge-method ADR 0024): one mail an
episode, sent with `--notify` and followed by a nudge, naming the feature's
slug, the rig and the case, and carrying no store ID and none of what the
owner wrote. An episode is a verdict, or the newest thing the owner has
written, so a second comment mails again and a burst between two runs mails
once. A proposal the patrol cannot read mails once until it reads again.

### What counts as the owner's merge

A proposal is merged when its forge's `state` reads `merged` with a merged
commit. Nothing else is asked: not the head, not the checks, not the way it
was merged. `merged::merged_commit` loses its conditions on `head` and
`ci`, and the merged check and `close build` go on judging by the one rule.

In a city whose factory merges, the rule changes nothing the factory does,
since `weforge-forge merge` names the head it expects and refuses red or
unfinished checks before it merges. A person who merges by hand there is
that city's owner, and the same right holds.

What the close records beside the merged commit is the truth about what was
tested:

- the commit the factory tested and reviewed;
- the head the forge reports for the merged proposal, and whether it is the
  tested commit;
- whether the merged commit's tree is the tested tree, read after a fetch of
  the default branch;
- the forge's `ci` at the read.

A merge is *as tested* when the tree is the tested one. It differs for one
of two reasons, and the record says which: the proposal's head was not the
tested commit, because someone pushed to it; or the head was, and the
default branch had moved, so that what reached it holds other work too. The
Mayor's mail says `as tested` or names the difference, and the Mayor gives
it in the briefing. It gates nothing.

**On each forge.** On GitHub a merge commit, a rebase and a squash all read
`merged` with the commit GitHub wrote. On Radicle a patch is merged when
Radicle records it so, which it does when the default branch takes a
revision of the patch. A rebase or a squash pushed to the default branch
alone is not recorded, the patch stays open, and the work goes on waiting.
An owner on Radicle who wants to merge otherwise than by the patch's own
head pushes their version to the patch as a revision first, which is
Radicle's own convention; the README says so. For a merged proposal `state`
reports the head that was merged: on Radicle the head of the merged
revision, where today it reports the author's latest.

### The close at an owner's merge

The step that confirms a merge removes what the work left (weforge-commons
ADR 0032). For an owner's merge that step is the patrol's: it runs `gc
weforge-method close build <build root>` for the recorded build, and the
command does what it does today after the factory's merge. It closes the
convoy, closes the part with the merge commit in the reason, or records the
merge on a part with a task still open, removes the build's worktrees and
working directory, and brings the rig's checkout level. It also removes the
wait's record and, on GitHub, deletes the proposal's branch under a lease
on the merged head where the forge has left it, since the factory's own
`merge` did that and an owner's merge may not.

Its proof of what it removes follows the merged rule. The factory's work is
proven merged when the forge reads the proposal merged and the merged head
is the tested commit or descends from it: the forge then certifies that
what merged held every commit the factory made. Where an owner replaced the
proposal's history, so that the merged head does not hold the tested
commit, the part still closes, since the proposal merged, and the close
leaves the worktrees and lists them. They hold commits no branch on the
forge holds, and such work is removed only on a recorded decision, as ADR
0032 has it.

The patrol's mail of the merge is the wake's mail of a build's merge today,
and the Mayor's response is the same: close what the merge completes and
sling what is next. From the owner's merge to the next part's sling nothing
needs a hand.

The Mayor may run the same command at once when an owner says they have
merged; the patrol's next run then finds nothing to do.

### A proposal closed unmerged

The forge reads it `archived`. The patrol records the time on the wait's
record and mails the Mayor once that the proposal was declined, and nothing
else happens: the part stays open, the build's worktrees stay, and the
record stays so that the card can say what the line is waiting on.

A close says that the owner does not want this proposal. It does not say
whether they want the feature dropped, done another way or left for later,
and each of those is theirs to decide. The Mayor reads what the owner wrote
on the proposal. Where that says what they want, the Mayor records it on
the feature's epic as the owner's decision and acts on it. Where it does
not, the Mayor records a hold on the epic, says in the briefing that the
proposal was declined and that the feature waits for the owner's word, and
does nothing more. Work given up is then removed as any is: on the decision
recorded on its bead, with `close build --discard`.

A proposal its owner reopens reads `open` again, and the wait goes on.

### The owner's word

An owner answers a proposal where it is, on the forge, and the factory
answers there too.

**The contract gains two verbs,** beside `review` and `reviews`, and has
twelve.

- `comments <id>` returns what has been written on the proposal, oldest
  first: each entry's identifier, author, time and text; whether it is a
  comment or a review, with a review's verdict; the file and line of a
  comment on code; `factory`, whether it carries the factory's mark; and
  `counts`, by the rule `reviews` already uses. On GitHub it reads the pull
  request's comments, its reviews and their comments on code. On Radicle it
  reads the patch's reviews and the comments on its revisions.
- `comment <id> --body-file <file>` writes one comment on the proposal. The
  adapter adds the factory's mark, a fixed sentence saying that the comment
  is the factory's own, written by a session under the author's identity.

**The mark is what tells the two apart.** On GitHub the factory and its
owner are one account, and on Radicle a person's factory signs with that
person's key. Everything the factory writes on a proposal names itself, as
its review already does (weforge-commons ADR 0023). What an account that
counts writes without the mark is the owner's word.

**Who counts** is who could merge: the running identity, a delegate on
Radicle, an account with write access on GitHub. On a public repository
anyone may comment. Such an entry is returned with `counts` false, the
patrol does not wake the Mayor for it, and the Mayor acts on none; a
stranger cannot put work into a factory by writing on its proposal.

**The patrol notices, and the Mayor reads.** When the newest entry that
counts and is not the factory's is one the patrol has not yet mailed, it
mails the Mayor that the operator has written on the feature's proposal.
The Mayor reads the proposal with `comments` and answers with `comment`.
What it reads may be a question, which it answers; a remark that asks
nothing, which it leaves; or a request for a change.

### Dissent, and an objective problem

The operator decided both rules on 2026-11-17, and the Mayor's fragment
states them.

**A request is first weighed.** The factory's obligation to dissent comes
first. The operator's reason: the obligation holds for every agent in
WeForge, the factory toward the owners it works for included. Where the
Mayor has grounds, it pushes back, or offers a better shape or a better
timing, and only where what it offers is genuinely better; the operator's
words are "it has to be better". A preference is not grounds. The dissent
is one comment: what the factory would do instead, and why. Dissent is a
duty to speak and not a veto, so the owner decides.

After a dissent the proposal waits for the owner's answer, and their answer
settles it: the change as first asked, the factory's offer, or something
else. Silence leaves the proposal waiting, and the owner may still merge it
as it is, close it or make the change by their own hand. This reading, that
the factory waits for the answer and does not go to work beside its
dissent, is the first choice put to the operator below.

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
| The change has a defect the build's review rejects and its repair could not clear, a security hole among them | The finding, the file and line, and how the defect is reached | In the round |
| The change contradicts a constraint the owner has stated | The text and its place: the feature's approved spec, the project's instructions or its decision records | Before the round, by the Mayor, or in the round's review |

Anything else is at most grounds for dissent.

The first two are found by working the round, and the gates that find them
are the build's own. A round whose build cannot pass its gates proposes
nothing, since publish proposes only a tree that passed, so the proposal's
head does not move. The Mayor first treats the failure as any failed build;
where what fails is the change itself, it stops the build, closes the
round's task as not made with the reason, and names the problem on the
proposal with the evidence. The owner may then ask for something else,
which is another round.

Each answer the factory gives its owner as a dissent or a problem is also
recorded by the Mayor as a comment on the feature's epic, with its reason,
as its own calls are.

### A round

The Mayor files the round as a task beneath the part, blocked by the part's
last task, carrying the slug and the epic's priority, and describing in
full what the owner asked. It then slings the part's convoy again. The
drain skips what passed, the new task starts from the head of the task
before it, and the build runs as any does: the task's review, the build's
review, finalization and publish.

Publish updates the part's proposal and makes no second one. Its `push`
step, finding no proposal recorded for its own run, reads the part's wait
record and takes that proposal as its own. It rebuilds the delivery from
the last task's head, as it does for any changed tree, and proposes with
`propose --id`, under a lease on the head the factory last proposed. The
round's build then ends at the proposal as the first did, `close build`
writes the wait's record again with the new build's root, and the Mayor is
mailed that the proposal waits.

**The factory replaces no commit it did not make.** Where the owner has
pushed to the proposal, its head is not the one the factory last proposed,
the lease fails, and `push` parks as it already does for a head it does not
know. A build cannot carry such a round, since its tasks start from the
factory's own chain. The Mayor charges a hand with it, on the proposal's
branch from its present head, so that the owner's commits stay beneath the
hand's own.

**A build carries one round, and a part carries as many as its owner asks
for.** No count limits them. Every round begins with an act of the owner's,
so nothing here can loop by itself, and the cost of each falls on the
owner's own subscription, which the card shows. Where a request undoes the
one before it, that is grounds for dissent.

**An owner who merges while a round runs** has given the verdict: the
patrol records the merge on the part, which stays open for the round's
task, and removes nothing a running build's sessions hold. The round's
publish then finds the proposal merged and parks. The Mayor asks the owner
whether the round's work is still wanted, as a further proposal of the
part, or records its discard.

### A hand's proposal, and a branch the Mayor proposes

`ship` and the Mayor's form for a hand's branch meet the same refusal. Each
then records the wait on the bead the work belongs to, without a build's
root. The hand notes on its bead where the work stands, mails the Mayor that
the proposal waits for the operator's merge, and ends its turn; it does not
close itself, since its work is not merged. While a wait's record stands on
a charged bead, the sweep does not report that hand quiet.

The patrol reads these waits as it reads a part's. At a merge it mails the
Mayor, who does what it does today after merging a hand's branch: runs `gc
weforge-method close hand`, removes the wait's record and closes what the
merge completes, a plan's phase bead among it. `close hand --proposal`
proves the merge as it does today, by the proposal read merged at the
branch's tip, which holds after a squash as after a merge commit. When the
owner writes, the Mayor reads
and answers as above, and a round is a charge to the hand, mailed to it or
to a hand started in its worktree.

### The card

The card gains a stage, `merge`, after `build`. A line is in it when a
wait's record stands on its current phase's bead, or on a part of it with
no open task beneath, and no build of the line runs. Each line there shows
its parts as today and `waits for the operator's merge since <time>`, or
`declined` once the patrol has read the proposal closed. `--json` carries
the stage and the time.

The stage is the owner's list: everything in it moves when they act, and
nothing else on the card does. A line in a round has an open task and a
running build, so it reads as `build`. A waiting line is not `parked`, not
`idle`, and not counted under Running; it holds no rig.

### What the instructions say

**The Mayor's fragment** gains the wait: that a build in a city whose owner
merges ends at its proposal; the wait's record and who writes it; the four
mails and the response to each; the two decisions on a request, with the
kinds of objective problem and their evidence; the round's form; that later
parts wait for a merge; and that a waiting proposal is named in every
briefing among what waits on whom. It mails the liaison once when a proposal
begins to wait and once when the factory has answered the owner with a
dissent or a problem, since each asks something of the operator. Its
sentences on parks and merges are true of both kinds of city.

**Publish's steps** say what happens in each kind of city. `open-pr` gains
the end at a refusal `operator-merge`, `push` the part's proposal and the
review's record, and the pointer the two outcomes of its last act.

**`ship`, the forge skill and the hand's prompt** say what a hand does at
the refusal, and the forge skill teaches `comment` and `comments`.

**The loop's skill,** `weforge-method.loop`, says in its account of the ship
that where the owner merges, a part's proposal waits and the part closes at
their merge.

**The README** tells an owner what to expect: the factory stops at a
reviewed proposal; merging it in any way the forge offers finishes the
part; closing it declines it; writing on it asks the factory something, and
the factory answers there under the owner's own name with a line that says
it is the factory; the factory will say when it disagrees and will not make
a change it can show to be broken; and on Radicle a merge is what the patch
records.

### The records

One record is proposed in weforge-commons, since it binds the pack, the
forge contract and every project a released factory delivers to. It
decides: a build ends at its reviewed proposal where the owner merges, and
the work waits under a record; the forge is the record of the owner's
verdict, and a merge is what the forge says, with its difference from what
was tested recorded and never a gate; the step that confirms an owner's
merge is the patrol; and the factory answers its owner on the proposal,
marked as itself, by dissent first and by refusing only what it can show to
be broken. It amends ADR 0020, whose contract has twelve verbs; ADR 0023,
whose mark covers the factory's comments; ADR 0031, whose consequence
describing the time before this feature has ended; and ADR 0032, for the
proof at an owner's merge.

In weforge-method's own series the builder records the build's end at
`proposed` and the wait's record, and amends ADR 0023, since a refusal
`operator-merge` is not a park, ADR 0024, for the wake's fourth order, and
ADR 0030, for the close's proof.

### The checks

- The forge doubles answer `comments` and `comment` on both adapters, with
  answers captured from GitHub and from Radicle in the plan's trial, and
  `state` for a proposal merged in each way each forge offers.
- The merged check passes a proposal merged at another head, and a proposed
  one only in a city without the line, with a review that counts.
- `close build` on an open proposal writes the record and removes nothing;
  on a merged one it closes, and it leaves and lists work the merged head
  does not hold.
- The patrol's tests cover each row of the states' table, one mail an
  episode, and a comment that does not count.
- The card's tests show the `merge` stage, and a waiting line that is
  neither parked nor running.
- The test that there is one path to the forge still passes.

## How this departs from the handover

The handover's sketch was offered as a starting position, and the design
keeps most of it: the forge as the record, a merge that differs as
information, no time limit, a close as a decline. It departs in three
places, each for a reason found in the pack.

- **The build does not resume. It ends, and the close runs.** The brief and
  `factory-definition`'s spec say the build "resumes with no hand". A build
  held open through its owner's time closes its root failed today and is
  reported as a failure twice. What a hand
  did at the end was confirm the merge and close the part, and that now
  happens with no hand, which is what the brief asks. The session that
  waits for the publish helper cannot wait through days.
- **The patrol is an order of its own,** where the sketch had the wake's
  existing sweep, for the reason given under The patrol.
- **A request for changes is not read from the forge's review states,** for
  the reason given under Approaches. The states are read where someone uses
  them, as entries like any other.

The brief also names a build alone. The design covers a hand's proposal and
a branch the Mayor proposes, because `factory-definition` holds the line
for a hand as for a build, and a feature's plan would otherwise wait for a
merge nobody notices.

Neither of the operator's decisions has a problem this design found.

## For the operator: two choices

Everything else above is settled, with its reason beside it. These two rest
on what only the operator holds: what they meant, and what they want the
product to be for the people who install it.

**1. After a dissent, does the factory wait for its owner's answer?**

- *It waits* (recommended). The factory says its piece once and does
  nothing until the owner answers on the proposal. The reason: a dissent the
  work has already overtaken is not a push-back, and a better timing cannot
  be offered for work already done. The decision as recorded has dissent
  "first", and the liaison's reading has the owner decide once the factory
  has spoken. The cost is one reply from the owner, paid only where the
  factory has something it can show to be better.
- *It speaks and goes to work at once.* The owner gets what they asked with
  no second turn, and reads the dissent beside the finished change. The cost
  is a round spent on work the owner might have withdrawn, and a dissent
  that changes nothing unless the owner asks again.

**2. Is an owner reminded that a proposal waits?**

- *No reminder in the first release* (recommended). A waiting proposal is on
  the card, in every briefing and in one mail to the liaison when the wait
  begins. The reason: the Mayor's channel to a phone carries decisions that
  pass the three doors, which are rare, and a merge is the ordinary end of
  every part. An owner who left the merge line off chose to merge by hand.
  A reminder is a rule an owner can be offered later as a setting, off
  until they turn it on. The cost: GitHub may not notify a person of a pull
  request their own account opened, so an owner who talks to their city
  rarely learns of a waiting proposal when they next do.
- *A reminder every 72 hours through the channel,* as the watchdog already
  reminds for an escalation that waits on a hand. The owner is told wherever
  they are. The cost: every part of every feature becomes something the
  channel carries, in a city that has turned nothing on.

## Findings this feature takes

| Finding | Disposition |
| --- | --- |
| Publish records no review through the forge contract, so a dispatched part's proposal carries its review in its description alone (filed from `github-adapter`'s plan, in weforge-method's scope) | Taken whole: `push` records the build's review with `review` after each `propose` |
| A stop for the owner's merge is reported as a park and closes its build's root failed | Taken whole, by the build's end at `proposed` |
| `factory-definition`'s upgrade reads `weforge.forge.merge.refused=operator-merge` on an open helper root to know a build stopped at its proposal | Taken whole: such a build has ended and holds no open root, and the upgrade's exception goes |
| On Radicle a rebase or a squash pushed without a revision leaves the patch open (`factory-definition`'s second spike) | Taken as a limit, stated in the README |
| On GitHub the factory's comments and its owner's come from one account | Taken whole, by the mark |

## Parts, in order

The build follows `factory-definition`'s part that holds the autonomy
settings and `github-adapter`'s part that builds the adapter and the review
verbs, both on `main`.

1. *The trial, in the plan phase.* On a scratch GitHub repository and a
   scratch Radicle repository the planning hand measures what this spec
   leaves open (Left to the planner and the builder) and captures the
   forges' answers for the doubles.
2. *weforge-commons, the record.* A hand.
3. *weforge-method, the build.* One part, its tasks in one chain,
   dispatched: the merged rule and the merged check; `comments` and
   `comment` on both adapters, and `state`'s head for a merged patch;
   `close build` on an open proposal and at an owner's merge; the wake's
   fourth order, `wake-closed`'s case and the sweep's rule for a hand whose
   proposal waits; the card's stage; publish's
   steps and the pointer; the Mayor's fragment, `ship`, the forge skill, the
   hand's prompt and the loop's skill; the README; the records in this
   repository's series; the upgrade's exception removed.
4. *The drill.* The Mayor, with a hand, in a scratch city made from the
   template with no merge line, on a scratch GitHub repository and a
   scratch Radicle one.

WeForge's own city needs no part. It holds the merge line, and nothing
there changes.

## Completion

The feature is complete when, on the delivered factory:

- in a scratch city with no merge line, a part of at least two chained
  tasks was slung against a GitHub repository, its build ended at a
  reviewed pull request with no park and no failure mailed, the rig was
  free, and the card showed the line under `merge`;
- its owner wrote a request on the pull request, the Mayor was mailed
  within one run of the patrol and answered there with the factory's mark,
  and a round updated the same pull request and waited again;
- a request that breaks the project's checks was not made: the pull
  request's head did not move, and the factory's comment named the failing
  command with its output;
- the owner merged by squash, and within one run of the patrol the part was
  closed with the merge commit, the build's worktrees and the pull
  request's branch were gone, the merge was recorded as tested or not, the
  Mayor was mailed, and no hand acted between the merge and the mail;
- a second pull request was closed unmerged, the Mayor was mailed that it
  was declined, and nothing was removed;
- a plan's branch, proposed by the Mayor's form, waited and was noticed at
  its merge;
- on the Radicle repository an owner's merge commit closed a part the same
  way;
- a comment by an account without write access woke no one;
- in WeForge's city, with its merge line, a dispatched part merged through
  the loop as before, with no hand between the sling and the part's close;
- the checks pass, and the record is on weforge-commons' `main`.

## Left to the Mayor

- The feature's brief on its epic, rewritten from this spec at its
  approval; the plan's opening; and the dispatch.
- The scratch city and the two scratch repositories of the drill, and their
  removal; the GitHub repository's deletion is the operator's, as the
  factory's token cannot delete one.
- The record's number in weforge-commons, the next free at its merge.
- The order against `factory-definition` and `github-adapter`: this
  feature's build is slung once both parts named above are on `main`, and
  its plan is written against their merged text.
- The finding on publish's review, closed on this feature's merge.

## Left to the planner and the builder

The trial measures, and the plan states:

- what GitHub answers when a pull request's author submits a review that
  requests changes, and how a comment, a review's text and a comment on code
  each read through the REST calls a fine-grained token may make;
- what Radicle records when a delegate merges a patch by a merge commit, by
  a rebase and by a squash, each with and without a revision of their own,
  and how a patch's reviews and comments read in `rad cob show`;
- that a task added to a part joins its convoy, and that a second sling of
  the convoy builds that task alone and publishes the whole chain;
- what a round's evidence file holds of the rounds before it.

The builder decides: the mark's sentence and how `comments` recognises it;
the names of the keys that record how a merge differs; the patrol's time
limit and its state file; the wording of the four mails; how the card
prints an empty `merge` stage; and the names and numbers of the records.

## Inputs

- The handover brief of 2026-11-17, in the operator's own record, and the
  operator's two decisions of that day as recorded on the feature's design
  bead.
- weforge-commons' ADRs 0013, 0016, 0020, 0022, 0023, 0030, 0031 and 0032,
  `CONTRIBUTING.md`, and `factory-definition`'s amended spec: The line, The
  factory's autonomy and Left to the Mayor.
- This repository's `docs/superpowers/specs/2026-11-11-github-adapter-design.md`
  and `2026-11-12-clean-close-design.md`; `factory-definition`'s plan,
  Decisions "The merge" and the second spike's point 3; `github-adapter`'s
  plan, "The dispatched build's review on GitHub"; ADRs 0023, 0024 and
  0030.
- This repository's `src/merged.rs`, `src/forge.rs`, `src/wake.rs`,
  `src/close/build.rs`, `src/close/sweep.rs`, `src/capacity/pipeline.rs` and
  `src/capacity/card.rs`; publish's four steps and the build pointer's; the
  Mayor's fragment; the wake's orders.
- Gas City's `gastown` pack at the city's pin: `commands/pr-merge-reconcile`.
- GitHub's documentation as read on 2026-11-17: reviewing proposed changes
  in a pull request, the REST calls for pull request reviews, and
  configuring notifications.
