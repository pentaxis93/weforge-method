# workflow-deep-dive: design

> Replaced on 2026-12-23: the queue this asks for was built and taken out for a
> smaller one, since the Mayor needs only what can start and what the rest waits
> for ([ADR 0055](../../adr/0055-ready-means-startable-and-no-open-change-is-passed-over.md)).

Amended 2026-12-25: the operator decided that no private city is stood up
(weforge-commons ADR 0057), so the order that put this work before one has no
subject left.

Date: 2026-12-22

Slug: workflow-deep-dive

Home: weforge-method

Status: derived alone, on the pinch route, on 2026-12-22, by a hand of the
weforge-method rig on Claude Opus 5.6 (`claude-opus-5-6[1m]`), from the
Mayor's charge of 2026-12-22 00:10Z and the change's brief on its epic. The
operator was not in the chair. Every answer that would have been theirs is
marked so under Answered from silence. Reviewed on 2026-12-22 by
`gpt-6.2-sol` at high effort, in Codex (the run's record shows that model),
read-only against the live repositories; its twelve findings are answered
under The outside review and the spec is revised to those answers. Approved by
the liaison on 2026-12-22 (its comment of 01:03Z on the brainstorm's bead),
read whole at ebe90563, with five points, which are written into this text: a
suspended hand's wait, what may stop a start for the machine, a pool with a
banked reset, Docket's program and host left to the operator, and the bound on
the release's step. The plan's reading of the live stores corrected it in nine
points of how, which
[the plan](../plans/2026-12-22-workflow-deep-dive.md) gives under "Where the
live stores correct the spec". Where the two differ, the plan holds.

Sources read: weforge-method at 5ed9f3c3 (including
`skills/derivation/SKILL.md`, the method followed here), with
lost-wakeup-alarm's approved spec at 7007b50a; weforge-commons at 7f668a3;
pentaxis93-city, the city's repository, at 4a20337, with its prepared policy
table at 6361261; weforge-docket at 99dd10a; a private member, named here in
general terms only; Gas City's core pack and reload command at v1.5.1; `bd`
1.3.2's own help; capacity-to-spend's spec (57ae7372) and its outside review,
which this change folds in; the operator's standing decisions, the planning
stores, and the meters' record, read live on 2026-12-22 between 00:15Z and
01:00Z. Claims about the repositories, tools or host that these
sources do not establish are marked [unverified] and gathered under Unverified
repository claims (for the plan).

## Intent

A city has one decision to make over and over: what starts next, and on which
model. Three things bear on it. The queue says what is ready. The model table
says which model each kind of work takes. The meters say which subscription
has room. Today each of the three is kept apart, and the Mayor joins them by
hand. It reads the meters every few hours, works out in prose what may start
and what must wait, and dates its next reading. Four pacing records in the
city's store hold about two hundred such notes. Work falls through in between:
a part whose turn comes is announced by nothing, and the Mayor finds it by
looking, or the operator does. The card itself leaves work out. Read on
2026-12-22, it showed 29 of the 71 epics at P0 to P3 that have no parent and
are not closed. Nineteen of the others were changes under way or planned,
eleven of them at P1, and were missing for a label.

This change makes the decision once, in one place, by a program that states
what to do. The capacity card opens with an instruction: start this piece of
work, on this model, reviewed on that one, with the command that does it.
Beneath it stands whatever is stranded, each with what would mend it. The
Mayor acts on the instruction and need not assemble it. When the change is
done:

- Every open change is worked on, ready, waiting on something the store can
  check, with a person, or shown as stranded with its remedy.
- Whatever is ready is offered until it is taken, so nothing ready waits for
  someone to remember it.
- Work is added one piece at a time to each subscription, and its effect is
  read before the next. Where a subscription is being spent quickly, the next
  piece goes to another one, with no alarm raised and nothing parked.
- A model's new release reaches the city by itself.
- The small accepted fixes are worked off in the same queue as everything
  else.
- The city has fewer rules, states, and mails about capacity than it had.

## Decided and proposed

### Decided by the operator before this session

The standing decisions named here are on the bead of the operator's standing
decisions in the city's store. Reasons are the operator's unless marked.

- **One work line, before the private city** (2026-12-10 17:09Z to 17:19Z;
  kept before the private city on 2026-12-21 23:14Z). Queue management, the
  city's model configuration (the standard assignments by the work's weight,
  and the pins), and when to spend capacity and when to hold back are designed
  and built together. Reason: when to burn tokens and when to hold back is the
  essential choice, each of the three bears on it, and designing them apart
  would split one decision. Work falling through the cracks was found more
  serious than thought, and a user of the factory would meet the same failure.
- **The order of the city's work** (2026-12-10 17:09Z to 17:19Z). First the
  open Escape Wheel work, since its site is in production; then the city
  working properly, its queue and its performance, as the minimum before the
  release. The order says which work goes first where work competes, on every
  provider, and never idles capacity. Arcs in motion finish.
- **Capacity is an autonomous function** (2026-12-11 18:06Z). It is not a loop
  of watching each pool, raising an alarm when it deviates, and correcting it
  toward a line that moves with every hour. Two halves get there. The reading
  is the guidance: the card itself states what the Mayor is to do, so that it
  needs no transformation before it is an instruction, as Rust's error
  messages state the fix. And change is gradual: where a pool has room, work
  is added a piece at a time and its effect observed before the next; where a
  pool is over, future work goes to other models until it rebalances. The
  evidence given: a reset that started at least five lines at once.
- **The card leads with what can be spent** (2026-12-10 16:11Z, for
  capacity-to-spend, since folded in here). Reason: the card's word and its
  projection led to holding work that should have run.
- **What may stop work** (2026-11-28). The city has no holds. Only a real
  dependency stops work, planned as one, so that every wait names something
  that can be checked: a merge, another bead, a machine reading, the
  operator's word. A priority decides only which ready work goes first. There
  is no exception for pacing. Reason: that week's stalls came from holds that
  outlived their reasons, and routing and ordering are enough.
- **Pressing a banked reset** (2026-12-02 23:37Z). It is pressed when the meter
  reads 99, or before it would expire, whichever is first, and is never lost
  because the operator was away. Reason: it is free and it expires.
- **How the city treats the operator's time** (2026-12-09 16:08Z). Nothing asked
  of them needs an answer sooner than 24 hours. Reason: humans and agents work
  on different time frames.
- **Pacing a subscription's burn** (2026-11-22). Each subscription aims to
  land near 100% at its reset, with a margin that is the Mayor's. Capacity is
  steered with the work nobody is waiting on, and work someone attends to
  keeps its time. Running to zero in the last night is acceptable; running out
  earlier is not, above all on the subscription the Mayor and the liaison run
  on. Where attended work alone would overrun, the choice among it is the
  operator's. Reason: the operator's attention is perishable, tokens renew
  each week, and tokens unused at a reset are lost.
- **The fewest arcs at once** (2026-11-18). When there is room, an arc in
  motion is finished before a new one starts. Capacity never sits idle for it.
- **Bugs, issues, findings, and ideas** (2026-11-16 22:05Z). Triage gives each
  item a stage: expedite, accepted, parked, waiting, or closed with a reason.
  Expedite is small and prompt. Other bugs are worked off in batches as
  capacity allows, with no routine backlog. Ideas may wait. A weekly review
  reads what is parked or untriaged.
- **Taking up filed findings when a subscription would end short**
  (2026-11-27). The city may then take up small filed findings with no
  handover, each read again first. It does not let findings move ahead of work
  on the route at any other time. The operator gave no reason of their own.
- **The policy never steps work up to use quota** (2026-11-19 16:05Z). Spare
  capacity is filled by more work, each piece at its proper settings.
- **The weight of the work sets the model** (2026-12-13 04:11Z to 05:37Z).
  `capacity.toml` is the one place that sets it for every kind of work, every
  provider, and every tier. Design runs on the premium class at high effort,
  extra-high only for recursive work such as crafting a skill. Implementation,
  deliveries, and chores run on the heavyweight class or smaller, indexing on
  light or middle models. Routine work is reviewed by Sol even when Sol wrote
  it; complex or critical work by another family. Reasons: premium models on
  implementation are wasteful; that night's model choices looked almost
  randomized; Sol is a competent reviewer of regular work, and Claude's week
  was projected over, most of it reviews.
- **Models are their line's newest** (2026-12-11 19:48Z, and 2026-12-21 21:00Z,
  release by release as soon as each is out). The configuration should make
  this hold on its own, simply. Reason: falling a version behind is drift
  nobody chose, and gradual moves are better than catching up all at once. The
  form, that the configuration names a line and never a version and resolves
  it from the harness's own list, is the Mayor's rendering of that decision
  (2026-12-11 19:49Z), and the epic's brief makes it a condition.
- **The model table is enforced** (2026-12-13 05:16Z, on model-policy's epic).
  model-policy becomes a priority: the table is to be enforced for every
  session's agents, and not remembered. It follows the decision of 2026-12-10
  17:19Z that no model or pin changed until this line had designed them.
  Reason: as for the entry above.
- **The Mayor and the liaison keep the long window** (2026-12-21 21:01Z, on
  model-5-6's epic). No
  session of theirs runs a model at a 200,000-token window. Reason: they need
  the long window, and the short one would be a serious limit.
- **Models come through flat-rate subscriptions** (2026-12-05 06:13Z). A
  per-token route is worth a look only where a cap holds work back.
- **Less internal machinery** (2026-12-19). A principle weighed by its reason,
  and not an absolute rule: less is better, and new machinery is built only
  where what exists cannot carry the work, and the design says why. Reason:
  everything the city builds must be kept working by its own sessions for its
  whole life.
- **A mechanism upstream already has** (2026-11-17). Upstream's way is the
  default, and a departure needs a recorded reason.
- **What WeForge puts first next quarter** (2026-12-21 23:12Z). First, the city
  costs the operator less, in time and attention and in money. A direction
  says what it does to both.
- **How a design is made** (2026-12-21 21:46Z, until 2026-12-25 14:00Z).
  Designs are derived without the operator in the loop, reviewed by a model of
  another family, and approved by the liaison.

### Set by the Mayor and the liaison before this session

- No design adds an order until dispatch keeps up (the liaison, 2026-12-21).
  Reason: the controller's tick is far over its line and orders run late.
- The small accepted fixes that trajectory-week chose for docket and its host
  are designed inside this line, whole (the liaison, 2026-12-21 23:15Z).
- One wait record, the method's (the liaison, 2026-12-21 23:40Z, for
  lost-wakeup-alarm). Reason: two records of one wait come to disagree.
- lost-wakeup-alarm, design-desk, model-policy, and factory-definition are not
  this design's to redesign (the Mayor's charge).

### Decided by the operator in this session

None: the operator was not in the chair.

### Proposed by this design

1. **One reading states the next act.** The card opens with one instruction,
   `Next`, and with what is stranded. In time they replace the Room line the
   Mayor writes and the pace words.
2. **Ready means startable.** The order between parts is recorded where a
   program reads it, and no open change is passed over.
3. **Pools are ranked by what is free against the time left**, both observed.
   No figure projects the end of a window. A reserve ranks a pool and does not
   close it, except on the Mayor's own.
4. **One piece at a time on each pool**, the next offered once the effect of
   the last can be seen.
5. **Holds leave the program and the texts.**
6. **The model table names lines**, and the city takes a line's new release by
   itself.
7. **Accepted fixes are a place in the queue**, worked by the city's own
   hands. Whether Docket's own program and host are then given up waits for the
   operator.

## Design

### 1. The card's first lines

The card gains blocks at its head, and the program writes them:

```text
Next      start    <slug> part 4, weforge-method · build
            on     Codex (Sol), reviewed on Claude (Opus)
            by     gc weforge-method route assign <part>, then the sling
          then     <slug>'s plan · fixes in weforge-infra · 6 more ready
Overdue   <slug>   ready since Thu 17 Dec, 3 changes wait on it
Stranded  <slug>   its build phase is open and no part of it is
            fix    close the phase on its merges, or make the parts the plan names
Pools     Codex    resets Sat 21:57Z · takes the next piece
          Gemini   resets Tue 04:42Z · below what it owes, so it comes last
          Claude   resets Fri 14:00Z · kept for the Mayor and the liaison
```

`Next` names the first piece in the queue's order that can start now. The
program looks down the queue past each piece that cannot, and gives one of two
answers:

- `start <piece>`, with the pools, the models, and the command, in the form
  the city's table takes today. A line that needs a store ID gives the `gc bd`
  command that prints it, since the card is given in the briefing and prints
  none.
- `none can start`, with what stops each of the first three pieces, who can
  mend it, and when it ends where that is known. The causes are a fixed list:
  the pool took a piece whose effect is not yet seen; every pool it could use
  is spent, kept, or cannot be read; its pair of models has no proof; its kind
  cannot run on the provider left; no other family can review it; the host has
  no memory for a start (section 4).

The answer names an act and not a state, which is the first half of the
operator's intent of 2026-12-11. One pure function works it from the table,
the readings, the stores' rows, and the clock. The card, the wake's sweep, and
`route assign` call it or its parts, so that they cannot disagree.

**The Mayor still judges.** The program starts nothing. The Mayor may take
another ready piece first, and records why on that change's epic. What the
Mayor cannot do is leave a piece standing with no word. A piece that should
wait has something it waits for, and recording it takes the piece out of the
queue. A program that slung work by itself was weighed and not taken: it would
need the charge's words and the judgment of a failed start, which are the
Mayor's (weforge-method ADRs 0026 and 0049).

### 2. The queue: ready means startable

**What fell through, and why.**

| Kind | In the evidence | What tells of it today |
| --- | --- | --- |
| A wait written in prose, or parked with no reason | a hold that outlived its reason; findings parked under a withdrawn rule; a route's unread date | lost-wakeup-alarm, once built, for a wait that names nothing |
| Order between parts, kept in the plan's text | a delivery that followed a merged part and was never placed | nothing |
| A phase whose state is not its parts' | a plan's phase in progress for two days with no one on it | the card's word `idle`, for a build or a deploy only |
| Ready work no one took | an accepted fault on file for days until the operator met it | the notice of room, only while a meter reads `behind` |
| A change no program sees | nineteen open changes on 2026-12-22 | nothing |

The first is lost-wakeup-alarm's. The others are designed here.

**No open change is passed over.** The last kind was found in this design. The
card and the sweep read a change only where its epic has exactly one label
without a colon and its open phase bead has a `phase:<name>` label, and pass
over every other epic in silence. On 2026-12-22 fifteen changes had an open
build or deploy bead without that label, and four had an epic with more than
one plain label. The Mayor mended the labels the same night. The card had
hidden a change that was ready for four days with three others waiting on it,
and one that was complete. Phase beads are made by hand, and nothing refuses
one without its label.

The program now reads every epic with no parent that is not closed, at P0 to
P3, and sorts each into one of two:

- **A change** has, or has had, a phase bead: a child with a `phase:` label, or
  one titled as the city titles them (`Build: <slug>`).
- **Not in the loop** is everything else: an arc, a collection, or a change not
  opened yet. The card gives their count in one line and says nothing more.

**The order between parts is recorded.** The store's blocking edges join beads
of one scope (weforge-commons' CONTRIBUTING), and an edge ends when its bead
closes. A plan's parts lie in several scopes, and a part often waits for
another's merge and not for its close, since a part with a deploy task stays
open after it merges. So the order stands in prose, and the store calls a part
ready while its predecessor is unmerged. On 2026-12-22 one change had fifteen
open parts that its plan orders, and none of them showed a blocker. The
method's one wait record, which `src/wait.rs` owns, gains one key:

- `weforge.wait.for` holds entries separated by single spaces, each a bead's
  ID with what satisfies it: `<bead>:merged` or `<bead>:closed`.
- `merged` is met when the bead records `weforge.close.merged_commit`, the key
  the close already writes [unverified: that every close of a part writes it],
  whatever its status. `closed` is met when the bead
  is closed. A bead that closed with no merge does not meet `merged`: the
  waiting change is stranded, and the remedy names the bead.
- `gc weforge-method wait <bead> --for <bead>:<merged|closed>...` writes it,
  and `--for-none` records that the bead waits on nothing. The command refuses
  an entry whose bead it cannot find, and one that closes a circle. For
  `closed` within one scope it writes the store's own blocking edge and no
  entry.
- Nothing has to clear an entry. A reader that finds each one met reads the
  bead as free.

The sweep's listing holds open beads only, so an ID missing from it may be
closed, deferred, or wrong. The program looks up each missing ID once, by `bd
show` in its own scope, and keeps an answer of `closed` or `merged` in the
sweep's state, as it keeps the charges it has read, until the ID is in the
listing again. A run looks up a bounded number, the longest unread first. An ID
it cannot look up is unknown, not met: the piece is not offered, and the
sweep's outcome says so. A deferred bead is not met. lost-wakeup-alarm still
tells of that bead itself.

bd has a reference of its own across projects,
`external:<project>:<capability>`. It is met only when someone runs `bd ship`
for a label on the target after it closes: one more step to forget, at the
place where steps were forgotten. Upstream's gate for a bead in another rig is
skipped by upstream's own gate sweep. Neither can say `merged`. The ledger
`docs/upstream/departures.md` records both, with what would retire the key: an
edge the store resolves across scopes and by merge.

**A plan's order reaches the store when its parts are made.** A plan's part
gains two lines beneath its heading:

```text
**Waits on:** Part 2 merged, Part 3 closed
**Weight:** routine
```

`derive` writes the first as `wait --for` does, and the second as
`weforge.plan.weight` (section 5). It checks both before it makes anything,
and run again it mends what a first run left half written. A part with neither
line is derived as today. Its order is then **not recorded**, which is what
every part of the plans in flight is on the first day. Such a part is never
offered as ready. It is stranded, with the remedy `wait --for` or
`--for-none`, until someone who has read the plan records its order.

`route assign <part>` and the hand command check the same record. Each refuses
a start whose wait is not met, unless the Mayor gives `--reason`.

**A piece of work** is what one start begins, or one act of the Mayor's
finishes:

| Piece | Ready when | The act |
| --- | --- | --- |
| an expedite finding | open, unheld, at the stage `expedite` | charge a hand |
| a plan | the brainstorm's phase is closed, the plan's is open and unheld, and the epic waits on nothing open | charge a hand |
| a plan's merge | the plan's review has passed and its hand's proposal is open | merge it |
| a part's build | the plan's phase is closed, the part's order is recorded and met, it is unworked, and its rig runs no build | assign and sling |
| a hand's part | the same, for a part no rig builds | charge a hand |
| a part's settling | its merge is recorded and an open task of it is not a deploy | close it, or place the task |
| a deploy | its deploy task is open and unheld, and what it delivers has merged | place it with the next delivery |
| a suspended hand | what its bead waits for is met | wake it |
| a fix batch | section 6 | charge a hand |

**A suspended hand that names its wait is waiting, and not gone.** The sweep
reads a suspended hand with a claimed bead as gone today. Where its bead names
an unmet wait, by an edge, `weforge.wait.for`, `weforge.wait.on`, or a due
date, the `hands` case now passes it over. When the wait is met, waking it is a
piece at the head of its change's class, and the Mayor is told of it under a
key of its own at the next run, whatever else is offered. A date is told by the
`dated` case alone. A suspended hand whose bead names no wait is told of as
gone, as now, since nothing else would bring anyone back to it.

A brainstorm is never offered: the active pole opens it (weforge-commons ADR
0027). A dated check is not a piece: the sweep's `dated` case calls it. Two
pieces of one change can be ready at once, and a change can have one piece
worked and another ready.

**The order of the pieces.** Within a class, the lowest priority number goes
first, then the piece ready longest.

1. Everything at P0, and expedite findings.
2. Changes at P1: those in motion, then those queued.
3. Changes at P2 and P3 that are in motion.
4. One fix batch.
5. Changes at P2 and P3 that are queued.

Classes 1, 2, 3, and 5 follow commons' table of priorities and the decisions
that put expedite first, the route before findings, and an arc in motion
before a new one. The operator's order among the changes of the route is held
by their blocking edges, which this leaves alone. Class 4's place is an answer
from silence (3). A change is in motion once its build's phase is in progress.

**Where a change stands** is worked from its pieces, and not beside them:

| State | Reading, the first that holds |
| --- | --- |
| stranded | its records cannot be read, or it has nothing worked, ready, waiting, parked, or with a person |
| worked | some piece has a live claim, a running build, or an open hand |
| ready | some piece is ready |
| parked | a step of it is parked, which the sweep's `parks` case has told the Mayor of |
| waits | everything left waits on an open bead, an unmerged part, a date, or an owner's merge or word |
| a person's | its brainstorm is briefed or under way with a person |

A deferred epic waits where it has a date, and is stranded where it has none.
The remedies the program knows:

| Stranded because | Its remedy, as the card words it |
| --- | --- |
| an open phase bead has no phase label | add `phase:<name>` to it |
| its epic has no plain label, or more than one | leave the epic one plain label, its slug |
| a part's order is not recorded | record it from the plan, `wait --for` or `--for-none` |
| a wait names a bead that closed unmerged, or that no scope holds | name the right bead, or decide what follows |
| its phase is open and no part of it is | close the phase on its merges, or make the parts the plan names |
| every phase is closed and no dated check is open under it | close the epic on its evidence, or file the follow-up with its date |
| a phase is in progress with none of its pieces worked, ready, or waiting | start its next piece, or record what it waits for |
| its epic is deferred with no date | give it a date, or a wait |

An epic whose slug cannot be read is shown by its title, on the card alone and
never in a mail.

**Telling the Mayor.** One case, `next`, takes the place of the sweep's room
cases, at the end of the sweep:

- **The offer.** Where a piece can start, and pieces have been ready past the
  sweep's quiet limit, the Mayor is mailed the instruction, under one fixed
  key, so that a change at the queue's head starts no new wait and no second
  mail. It comes back by ADR 0049's rule while a piece can start.
- **Overdue.** Pieces ready for a day are one condition of their own, under a
  fixed key, told once a day whatever stops them: the machine, or a queue in
  which nothing can start. The mail gives how long the oldest has been ready
  and what stops it. The sweep's state keeps when it first found each piece
  ready.
- **Stranded** changes are one condition under one fixed key, every six hours,
  with their count and the card to read. When lost-wakeup-alarm's case for
  waits lands, whichever change is second folds the two into one, keeping all
  that alarm covers, and adds these classes to `gc weforge-method lost`.
- **Nothing is ready**: the liaison is told once a day, since only new work
  can use the room.

The mails give slugs, parts' numbers, and pools' names, and no store ID,
title, or figure. The listing the sweep makes does not grow, and carries the
two keys with each bead's metadata [unverified]. What is added is one lookup
for each named bead that is not open, once.

### 3. When to spend: ranking the pools

**A pool** is one subscription's weekly window as its meter reads it. The
Mayor, the liaison, the Gazette, and the crafting circle draw on the same
pools as the city's work, and the city does not choose when. Each pool has one
figure for what it owes them:

- **keep** is the points a day the pool keeps for work the city does not
  start, the attended sessions the Mayor expects among it.
- **free** is 100, less the points used, less `keep` times the days to the
  reset.

`keep` shrinks by itself as the reset nears and is nothing at the reset, so
the last night spends what is left, as the decision of 2026-11-22 allows. It
is one form for three needs that today have three: the Mayor's margin worked
by hand, the circle's reserve kept in a comment of the table, and the
Gazette's share kept in the Mayor's notes.

**Which pool a piece goes to.** Among the pools that can take a piece, the one
with the largest **share** goes first:

```text
share = free ÷ ((100 − keep × the window's days) × the part of the window left)
```

It is what is left of the pool's own work against the time left to do it. A
share above 1 is being spent slower than its window, and below 1 faster. Every
start goes to the slowest-spent pool that can take it, so the pools level out
by themselves, with no target line, no band, and nothing to raise an alarm
about: the second half of the operator's intent of 2026-12-11. A pool that has
spent into what it owes has a negative share. It comes last, and still takes a
piece that no other pool can.

**Nothing is parked for pace.** A pool takes no piece in two cases only, each
a reading of its meter:

- It is **spent**: it reads 99 or more, or a meter within it does. A meter
  that the table gives a `use`, as the design model's, stops that use alone. A
  shorter window with none stops the pool until it resets.
- It is **kept**: it is the Mayor's own pool, and fewer than `piece` points of
  it are free. The city's own work then starts elsewhere. A person's session,
  the Mayor, and the liaison go on.

The second is where two decisions meet. That of 2026-11-28 has no exception
for pacing. That of 2026-11-22, which it otherwise leaves standing, says that
running out early is not acceptable above all on the pool the Mayor and the
liaison run on, since the operator then has no way into the city. The design
keeps the second on that one pool, as the Mayor has done each time it came up
(Answered from silence, 4). A piece waits for it only where no other pool can
take it, which is seldom, since the table no longer ties work to one provider
(section 5).

The reserve is not a guarantee. A piece costs what it costs, and work already
running goes on. `piece` is the most that one piece usually takes, so that a
start does not by itself spend what is owed. Where running work still carries
the Mayor's pool below half of what it owes, the card says so. The Mayor then
suspends idle hands that work alone, with the reset as each bead's due date so
that the sweep calls for its waking, while running builds finish: its present
practice at the wall, now with a reading to act on. Where attended work alone
would do it, the Mayor tells the liaison, since that choice is the operator's.

**Why no projection.** The present figure projects a window's end from past
spending. Run again over the meters' record, the card's rule missed the
window's end by 22 points or more on average through the first quarter of
every Claude window recorded, and by 8 to 55 in the second. (A window is the
readings that share a reset within two hours, its end the highest of them, and
its first tenth is left out, as the card does.) The city steers by that figure,
so its error is partly its own effect. That is the fault: it describes what
the city has been doing and was read as what the city may do.

The rule was run on 2026-12-10, the day this began, with `keep` and `piece` at
5. From 04:58Z to 16:10Z, while the card read `over` or `on pace` and work was
held, it reads Claude able to take a piece at eleven of twelve readings. At
17:11Z, after a fast hour, it reads Claude kept. Between 17:16Z and 17:27Z the
Mayor started five hands on it, on an older figure of room, and suspended them
by hand at 17:32Z.

**A pool with a banked reset owes nothing until the press.** The operator's
decision of 2026-12-02 has a banked reset pressed at the wall, or before it
expires. A reserve would stop the city's work short of the wall and so hold the
press off. So while a provider's entry in the table names one, as `banked` with
the time it expires, its `keep` counts as zero and the Mayor's own pool is not
kept. At the wall the card says that the press is due. The Mayor takes the
entry out once a reading shows the press, and an entry past its time is not
read. A press the operator's hand must make is asked of them a day ahead, by
their decision of 2026-12-09, and on the Mayor's own pool above all, since the
way into the city closes at that wall until it is made.

**A pool that cannot be read** comes after those that can, and the Mayor's own
takes nothing then. A gauge that moves only when its harness runs, as Codex's
does, is not unread for standing still. Its last reading holds until its
reset, and since such a pool is ranked and not closed, the next piece that
needs it renews the gauge. On 2026-12-20 the city lifted nothing overnight on
a gauge sixteen hours old.

**At the edges.** A reading whose reset has passed, or a window not begun,
counts as a whole window unspent, and the pool takes one piece on it. The next
waits for a reading of the new window, as section 4 has it. The Mayor's own
pool waits for that reading first. A `keep` that would owe a whole window or
more is refused when the table is read. A pool of prepaid credit, which
gemini-api-credits is adding, has no window, and takes a piece only where no
subscription can (Answered from silence, 9).

The table, with start values:

```toml
piece = 5            # points free before the Mayor's own pool takes a piece
memory_floor = 0.125 # share of the host's memory a start leaves alone

[providers.claude]
reader = "claude-oauth-usage"
keep = 5             # a day, for the Mayor, the liaison, and attended sessions
[providers.codex]
reader = "codex-session-files"
keep = 4             # a day, for the Gazette
[providers.gemini]
reader = "agy-usage"
keep = 4             # a day, for the crafting circle
```

The figures are the Mayor's to set and revise, each with its reason in the
file, from how the last windows ended. Which pool a provider draws on is
harness-adapter's key `allowance`, which this design reads and does not add.
Until that lands, an Antigravity entry has no pool of its own name, and the
program reads Gemini's for it, by the one pairing the card's reader already
knows.

### 4. Gradual change

**The next start on a pool waits until the last one's effect can be seen.** A
start is seen by its claim, a hand's bead or a build's root in progress, and
not by a command that was run. A failed sling claims nothing and so uses no
turn. Between the start and its claim, an assignment or a hand's record younger
than the quiet limit counts as one, so that a slow launch draws no second
offer. The claim's time is in the store and outlives the hand. The sweep, which
reads open beads alone, keeps the newest it has seen on each pool. One that
opened and closed between two runs is missed there, and a piece that short has
spent little. The rule governs what is offered and locks nothing, since one
session, the Mayor's, makes the starts. A build draws on the pool that
implements and on the one that reviews, and counts on both, or once where they
are one.

The effect can be seen once the pool's gauge gives a reading whose own time
[unverified: that the record holds it for every provider] is at least half an
hour after the claim. Where the gauge has not moved two hours
after it, as when a session spends nothing, the wait ends all the same. With
an hourly record this comes to between half an hour and two hours, so a reset
takes work up over an afternoon and not in one burst.

These start without waiting, and count for what follows: anything in class 1,
a session a person asked for, and a piece that replaces one that has just
ended on the same pool, since it keeps the pool's work level and adds none.

The rate is enough for the city as it runs. Its records show about twenty to
forty hands charged on most days of the last three weeks, by the charge's
time, and most of those replace one that ended. The plan reads this again on
confirmed starts before the rule is switched on.

**The machine.** How many builds the host carries stays the Mayor's to judge
(ADR 0026), from the card's lines on what runs and on the host. One reading of
the machine stops a start: the memory the host has available, read as the card
is read, is below `memory_floor`. Then `Next` says that nothing which starts a
session or a build can start, with the memory left and what runs. The host has
no swap, so a start without room for it ends in some process being killed, a
running one as likely as the new. The reading is live, it ends by itself as
work ends, and it is a wait on a machine reading that the decision of
2026-11-28 allows. The floor is a share of the host's memory, an eighth to
start with, which the city was well clear of on 2026-12-22 with two builds and
fourteen hands at work.

While it holds, a merge or a settling is still offered, since it starts no
session. Overdue work is still told. The Mayor may still start a piece, with a
reason.

The benchmark's watch gives no such reading. Its breach had held without a
break since 2026-12-20 16:33Z, through a day and a half in which the city
worked, so a stop on it would have been a hold made by a program. For the same
reason it does not order the work either: a mark that is always set tells one
hour from another no better than none. Of its stop rules, the supervisor's
exits stand for a day to a week after the last, and the stalled tick's limit is
shorter than the city's ordinary tick under load. Neither is used. The breach
stays what it is, a mail to the Mayor.

### 5. The city's models

model-policy built the table of kinds, the resolver, the doors, and the audit.

**model-policy's parts 6 and 7 go ahead.** The operator's decision of
2026-12-10 took them into this line, to be designed here. This is that design,
and it settles them so: they go ahead as prepared, and wait on nothing here
once this spec is approved. The prepared table takes effect at the moment the
Mayor chooses, and the instructions land. This change then edits both as they
stand. The operator's decision of 2026-12-13, which made the enforced table a
priority, asks for no less.

**A class names a line.**

```toml
[classes.heavyweight]
claude = { line = "opus", name = "Opus", effort = "high", suffix = "[1m]", window = 1000000 }
codex = { line = "sol", name = "Sol", effort = "high" }
```

- `line` is the family's name in the harness's own identifiers, which
  `src/capacity/models.rs` already reads to warn of a newer model. An
  identifier it cannot place in a line is never chosen.
- `suffix` is what the harness needs on the identifier. `window` is the least
  context window the line must have, which keeps the operator's condition for
  the Mayor and the liaison. Both are optional.
- The version each line runs is in `models.json`, beside the routes' state,
  with the one before it, when it was taken, and on which version of the
  harness. A table that still names an `id` is read as today.

**The city takes a release by itself.** The hourly `policy-audit` order, which
exists, gains the step:

1. It finds each line's newest identifier in the harness's own list. Codex's
   list is a cache its CLI writes, so an old cache shows an old list. Where it
   is older than a day, the step's turn runs on the present version instead,
   which renews the cache for the next hour's run [unverified].
2. It runs one print-mode turn on a newer one, with the resolver given the
   candidate for that turn alone, and reads from the run's own record which
   model ran and with what window [unverified for each harness]. The turn has
   to fit the order's timeout of two minutes on a loaded host [unverified].
3. Where both are right, it writes the identifier to `models.json`, renders
   the fragment with the program that renders it now, and reloads softly. A
   soft reload lets each open session keep what it runs. New sessions start on
   the release, and the Mayor and the liaison take it at their next fresh
   start [unverified: that nothing else restarts them for it].
4. It mails the Mayor once: what was taken, or what stops it. The usual cause
   is a harness that is behind, whose installed version it names. Moving the
   harness is a deploy and rides the next one.

A run that stops partway is mended by the next, since the fragment is always
rendered from `models.json`. One lock covers the step and the command. If the
trial turn cannot be made to fit the order's time on the loaded host, the step
only tells the Mayor that a release is out, and the Mayor runs the command
below. The step saves one command a release, and nothing more is built to
rescue it.

`gc weforge-method policy take <line>` runs the same step at once. With `--back
--reason <text>` it returns the line to the version before and records the
release it left, which the step then passes over until a later one. That is how
the Mayor answers a release that fails its first work.

This is the decision of 2026-12-11, that the configuration hold the newest
version on its own and simply. The latest release took a change of its own,
with an epic, a hand, edits in several repositories, and a hand edit that
stopped every command that loads the city. A line is replaced by another line
only by an edit of the table, since the operator chooses models one by one
(2026-12-05 15:18Z). Where harness-adapter's list of models, its launch, and
its record of what ran have landed, the step uses them in place of its own.

The city's other files that name a version are the provider defaults, the
subagents' variable, and the standing sessions' patches in `city.toml`, which
model-policy's part 6 moves into the fragment, and the agents of the city's
private pack, which part 6 here moves.

**A proof belongs to a line.** ADR 0027 ties a proof to a model's identifier,
so each release makes every pair unproven, and an unproven pair is not
assigned until a proving run has its rig alone. That would keep every release
waiting. A pair becomes a kind on a line, at its effort, on its harness. A
release leaves a proven pair proven, as a pin move does. The first build of
each pair on it says so in the part's assignment. If that build parks or fails
on what the model did, the Mayor takes the line back. A new line, a new
effort, and a new harness are unproven as now (Answered from silence, 11).

**The standard assignments.** The prepared table stands, with these changes:

| Kind | Tier | Provider | What changes, and why |
| --- | --- | --- | --- |
| design | premium, high effort | any | `deep = "xhigh"`, taken by the hand command's `--deep` with a reason, for recursive work alone |
| plan, critique, deploy | heavyweight | any | critique loses its tie; its reviewer is of another family than the author |
| orchestrate | heavyweight | Claude | none: Remote Control and the long window are reasons that no pool changes |
| implement | heavyweight | any | loses its tie; on Claude it takes the middleweight model, by `on = { claude = "middleweight" }` |
| review | heavyweight | any | loses its tie; the rule below chooses |
| research, upkeep | middleweight | any | upkeep loses its tie |

A tie sends every piece of a kind to one pool whatever the pools hold. `on`
names a provider's own tier for a kind, where the models of one class are not
equal for it. It states what the city already runs and has proven: Sol, or
Sonnet, implementing. A kind goes only to a provider whose seat for it exists.

**Who reviews.** The piece's weight decides, by the decision of 2026-12-13:

- **routine**: Sol, its own work included. Where Codex's pool is spent, a
  model of another family than the author's.
- **complex**: a model of another family than the author's, and never the
  same. Where none has a pool that can take it, the piece cannot start on that
  pairing, and the program tries the others before it goes down the queue.

A family is who made the model, read from the run's own record, since one
harness serves several (weforge-commons ADR 0040). The plan sets a part's
weight, and its review sees the line. A part without one is complex. A fix
batch is routine. On 2026-12-19 and 2026-12-20 the city started nothing for
most of a day because each ready line needed a reviewer of another family,
and no record said which of the work was routine.

A city whose providers serve one family alone cannot meet ADR 0040 for complex
work. The operator decided that such a city works as it does and nothing breaks
(2026-11-18 23:10Z), before the rule of another family was made. There a review
runs in a session of its own, and the part's record says that one family did
both (Answered from silence, 6).

**Choosing a pair.** `route assign` tries every pairing that can take the
piece before it gives up, an unproven one last, where today it stops at the
first choice if that is unproven. Among those the weight allows, it takes the
pair whose poorer pool has the larger share, and gives implementing to the
richer.

### 6. The small accepted fixes

**The state of them.** On 2026-12-22 the stores held 282 findings at the stage
`accepted` that were not closed, half of them older than about three weeks. Of
the items that carry a stage, about 375 were filed in the five weeks to
2026-12-20, and about 135 closed. The weekly review of 2026-12-21 found that
repeats outnumber fixes: one correction of a line had been filed six times.
The program that looks for a ready fix batch reads a label,
`fixes:<repository>`, that 256 of the 282 do not carry.

**The lane.** A fix batch is a piece of the queue like any other:

- **What is in it.** Up to five accepted findings of one repository, the
  oldest first. The repository is the scope they are filed in, or, in the
  city's scope, the one a `member:` or `fixes:` label names. The card counts
  findings whose repository cannot be told, and the weekly review labels them.
- **When it is ready.** No open bead charges another batch: one runs at a
  time in the city. The repository whose oldest finding has waited longest
  goes first.
- **Who.** A hand that works alone, on the implement kind, charged by the
  usual record on a bead of its own that names the findings. If the hand is
  lost, the Mayor returns or closes that bead, and its findings are ready
  again, since nothing else was marked on them.
- **What it does.** It reads each finding again, closes a stale one or a repeat
  with its reason, and fixes the rest, one commit each, in one patch that it
  ships. A finding closes with its merge and `weforge.close.kind`, so fixes,
  repeats, and the superseded are counted apart.
- **What leaves it.** A finding that turns out to need a decision, a new
  dependency, a change to an interface, or a change to what sessions are told
  loses its stage, with a comment that says what it needs. The weekly review
  then gives it a stage. This is Docket's routine line, kept in the charge.

The decision of 2026-11-27, which lets the city take up small filed findings
outside their stage when a subscription would end short, stands beside this
and is not built in. The Mayor uses it when `Next` finds nothing ready.

**Docket.** Docket was built to do this for the forge's issues, before the
city existed, and has never been deployed. Its work has since moved to the
store, and the city has gained a home for each thing it brought: a clock, a
launcher, a model table, a record. So:

- Docket's work returns as this lane, which is approved and goes ahead.
- Whether its program is then given up, and the host reserved for it, is the
  operator's: they reserved both when its deployment was deferred. This design
  recommends giving up both (Answered from silence, 1 and 2). Until they say,
  the program stays undeployed and the reservation stands, as today, and parts
  9 and 10 wait with no deadline.
- Its repository stays a member either way. Part 9 is a README that says where
  its work is done.
- Its check of a patch's paths and size outside the worker's judgment
  (`crates/docket/src/routing.rs`) is not carried over now, since the lane's
  patches pass a review and the project's checks as every hand's do. If two of
  the lane's fixes are reverted or reopened within a month, it goes into
  `ship` for the lane.

### 7. What goes, and what it does to the city's cost

**Removed from the program and the texts:**

- the hold: `weforge.capacity.hold`, its owners, the card's `held:`, the
  sweep's reading of held lines, the ledger's row for it, and the Mayor's hold
  lever. No open bead carried one on 2026-12-22;
- the projection, the points to spare, and the words `over`, `ahead`, `on
  pace`, `behind`, and `early`;
- the sweep's room cases, ready, held, none, and design, with their state;
- the table's `target`, `ahead`, `behind`, and `brainstorm_cost`, and the
  brainstorm's gate;
- the Room line, the `fixes:` rule for finding a batch, and the four pacing
  records;
- the table's old shape: `[groups]`, `route set`, and the code that reads both
  shapes;
- the versions of models in the city's files.

**Added:** the card's first blocks and one flag, one function that works them,
two keys on beads (`weforge.wait.for` and `weforge.plan.weight`) with two lines
of a plan's part, keys of the table (`keep`, `piece`, `memory_floor`, `banked`,
`on`, `deep`, and a class's `line`, `suffix`, and `window`), one state file,
one step of an existing order, and one subcommand, `policy take`. There is no
new order, program, store, session, or label.

**The operator's hours.** They stop being the one who finds stranded work,
which the card shows with its remedy and the sweep tells the Mayor of. A
model's release asks nothing of them, and no question about pace reaches them.
What remains is counted before anything is claimed: for the two weeks before
part 1 and the two after part 4, the Mayor counts the times the operator found
work that had stopped, and the proposals about capacity or a model's release.

**The city's money.** The subscriptions are flat, so a token saved is not a
dollar saved, and only a smaller plan is. The change does two things there. It
spends less of the tightest pool on steering: the Mayor's several pacing reads
a day, and the notices of room, of which the mail the city still holds has
about a hundred, more than half about design room the Mayor could not use. And
it gives the evidence for the size of each plan. `gc weforge-method capacity
--windows` prints, for each pool, how its last eight windows ended. Where a
pool ends four in a row with a fifth of it or more unspent while nothing ready
was waiting, the Mayor puts the smaller plan to the operator as a proposal.

### 8. The Mayor's instructions

In the Mayor's fragment, the capacity section, the briefing's Room, and the
response to room are rewritten. They say, each with its reason:

- The card's first line is the next act. Do it, or do another ready piece and
  record why.
- Nothing is held. A piece that should wait has something it waits for: record
  it with an edge, `wait --for`, a due date, or the operator's word on a bead.
- A stranded change is mended by its remedy, in the turn it is seen.
- `keep` and `piece` are the Mayor's figures. At each window's close the Mayor
  reads how it ended and revises them. A session with the operator that has a
  set time goes into `keep` for the days until it.
- A person's session never waits for a pool.
- What to do when running work spends into what the Mayor's pool owes
  (section 3).
- A fix batch's charge, by section 6.

Once part 3 is in, the briefing opens with the card as the program prints it.
In the city's `AGENTS.md`, the paragraph on the brainstorm's gate goes.

### 9. Beside the changes in flight

- **lost-wakeup-alarm** (approved). It tells of a wait that names nothing, for
  single beads, and leaves phase beads and epics out. This change covers those
  and adds no second record. An unmet `weforge.wait.for` is a named wait to
  its case C, by the same parser. Neither waits for the other.
- **design-desk** (planned). It adds `weforge.wait.on` to the same record. A
  brainstorm that waits so is a person's here. Its part 1 also changes the
  notice of design room, with a test, and that notice goes with part 1 here.
  The Mayor owns the seam. If this lands first, the Mayor strikes that item
  from design-desk's part and tells its hand; if design-desk lands first, part
  1 here removes the item with the case.
- **model-policy** (building). Section 5.
- **harness-adapter** (planned). Its `allowance`, list of models, launch, and
  record of what ran are used as each lands.
- **gemini-api-credits** (building). Section 3 covers its pool.
- **factory-definition** (building). The template's `capacity.toml` and the
  plan's cutover read the table's old keys, so the template takes the new ones
  before part 7 here removes the old. A city with one provider has one pool,
  and the queue, the gradual rule, and the stranded lines work as they are.
- **acknowledged-crossings** and **native-pipeline** (later) stay apart. The
  queue reads parts, waits, and claims, and not how a build runs.

## Tests

- **The wait record**: each form of entry met, unmet, and unknown; a bead
  closed with no merge; a deferred one; a circle and a missing bead refused;
  the other keys untouched.
- **`derive`**: both lines read; a run that failed halfway mended by the next;
  a part with neither line left unrecorded.
- **The queue**: every shape of open epic at P0 to P3 sorted, and none passed
  over; each piece at the edge of its readiness; the classes' order, and
  priority and age within one; a head that cannot start passed; a change with
  one piece worked and another ready; each stranded class with its remedy.
- **The start doors**: an unmet wait refused, and taken with a reason.
- **The pools**: share at a window's start, middle, and end, below what is
  owed, and past a reset; a spent pool and a spent window within one; the
  Mayor's pool kept, and another pool in the same state not; a table that owes
  a whole window refused; a banked reset named, pressed, and expired; a
  standing gauge; a credit pool; one provider alone.
- **The replay**: made-up readings in the shape of 2026-12-10, able to take a
  piece through the standstill and kept after a fast hour.
- **Gradual change**: a claim counted and a failed sling not; one pool for two
  roles; a gauge that moves and one that does not; a hand that closes at once;
  each exception; the host below its memory floor, with a merge ready and
  without, and above it again; a standing breach that changes nothing.
- **The sweep**: one mail while the head of the queue changes; an overdue piece
  told while the machine stops starts; a suspended hand with an unmet wait
  passed over, told once when it is met, and one with no wait told as gone; no
  store ID, title, or figure in any mail; a missing ID looked up once and never
  again.
- **Lines**: each harness's list; an unplaceable identifier; a stale cache; a
  release that runs as another model or with too small a window, and writes
  nothing; a run stopped between the state and the fragment; `--back`, and a
  later release after it; a table with `id` read as today.
- **The pair**: routine and complex, with each pool able and not; an unproven
  first choice passed for a proven second.

No test compares the wording of the card, a mail, or an instruction to a
stored copy, by the operator's standing decision of 2026-11-19.

## The records

- **weforge-method, an ADR for the queue** (part 1): *Ready means startable,
  and no open change is passed over*. It amends ADR 0024 (the room cases) and
  ADR 0026 (the hold).
- **weforge-method, an ADR for the pools** (part 3): *A pool is ranked by what
  is free against the time left*. It amends ADR 0026 (the projection, the
  levers, the brainstorm's gate, the Room line).
- **weforge-method, an ADR for the lines** (part 5): *A class names a model's
  line, and a proof belongs to a line*. It amends ADR 0027 and the ADR that
  model-policy's part 7 brings.
- **The ledger**: the row for the hold goes, the entry for the capacity meter
  and the notice of room is reworded, and a row for `weforge.wait.for` comes.
- **weforge-commons**: ADR 0027's sentence that the Mayor may decline a
  brainstorm for want of allowance is amended, since a person's session opens
  when asked. ADR 0040 takes the operator's decision of 2026-12-13 on routine
  work, which the city has on file as a task. CONTRIBUTING's account of a
  plan's parts gains the two lines and the wait across scopes.
- The help of each command changed, the reference, the roadmap, and the
  sweep's order comment follow their parts.

## The parts, in order

Each part closes on its repository's checks and a review by another family.
Each delivery is the Mayor's to charge, by `docs/delivery.md`, and rides the
next deploy. Each part's live check is named with it.

1. **weforge-method, the queue: an audit and a notifier.** The reading of every
   epic, the wait's key and command, `derive`'s two lines, the pieces and their
   order, `Next` in the queue's order with no pool named, `Overdue`,
   `Stranded`, the `next` case in place of the room cases, the suspended hand's
   wait, the hold's removal, and the fragment's text for these. The card's burn
   lines and the Room line stay, and the Mayor chooses the pool from them as
   today.
   - Waits on nothing. It is the part that stands alone early.
   - Meets lost-wakeup-alarm's and design-desk's first parts in the same
     files. Whichever is second rebases, and section 9 names the one seam.
   - Live check: the card accounts for every epic a listing of the store
     gives, and each plan in flight shows its unrecorded order.
2. **The city, the queue made true.** A hand the Mayor charges records each
   open part's order from its plan, and mends or brings to the Mayor each
   stranded change.
   - Waits on part 1's delivery.
   - Live check: no part is stranded for an unrecorded order.
3. **weforge-method, the pools.** `keep` and `piece`, the ranking, the gradual
   rule, the machine's floor, the banked reset, route choice, `--windows`, the
   pools' lines in place of the burn lines, the start doors' check, and the
   fragment's rewrite. The JSON's old `burn` keys are worked as they are now
   until part 7.
   - Waits on part 1's merge and model-policy's part 7's, whose text it edits.
   - The table's `keep` and `piece` may stand in the city's file first, since
     today's program ignores them there. The table's old keys stay until part
     7, so the program can be taken back.
   - Live check: the replay above, on the city's own record.
4. **The city, the figures.** The Mayor sets `keep` and `piece` before part 3
   is delivered, and after it closes the pacing records and takes the gate out
   of `AGENTS.md`.
   - Waits on part 3's merge.
5. **weforge-method, the lines.** `line`, `suffix`, `window`, `on`, and `deep`,
   `models.json`, the audit's step, `policy take`, the proof's rule, and the
   reviewer's rule by weight.
   - Waits on part 3's merge, and on model-policy's part 6 in force.
   - Live check: in a scratch city whose table is one release behind.
6. **The city, the lines.** The table names lines with section 5's
   assignments, and the private pack's agents name none.
   - Waits on part 5's delivery, since the reader before it refuses `on` and
     `deep` and needs an `id`. To go back, the table goes back first.
   - Live check: a session of each kind runs its line's version.
7. **weforge-method, the old shape removed**: `[groups]`, `route set`, the old
   keys, and the JSON's old `burn` keys.
   - Waits on part 6's delivery, on the template naming kinds
     (factory-definition's part 4), and on every reader named below moved. Its
     hand takes the old keys out of the city's table once it is delivered.
   - Live check: the card, `route assign`, and a scratch city from the template
     read a table with none of the old keys.
8. **weforge-commons, the records**, by a hand of its rig. Waits on part 3's
   merge. Live check: the records on its `main`.
9. **weforge-docket, the README**, by a hand the Mayor charges. Waits on the
   operator's word on Docket, with no deadline. Live check: the README on its
   `main`.
10. **weforge-infra, Docket's reserved host released.** Its rig's hand, with
    the next deploy that touches it, and shown gone after. Waits on part 9.

## Completion

The change is done when, on the operator's city:

- parts 1 to 8 are closed, each with its live check recorded, and the city's
  pin is level. Parts 9 and 10 wait on the operator and are no condition of
  this change;
- the briefing opens with the card, its first line is an instruction, and the
  Mayor's Room line is gone;
- for seven days in a row, over completed runs of the sweep, every open change
  at P0 to P3 was in a state other than stranded, or was mended within a day
  of being shown;
- a part that waited on a part in another scope was offered within an hour of
  its predecessor's merge, with no one looking;
- a subscription's reset has passed, and the claims on that pool in the six
  hours after it came one at a time;
- one full window of each pool has closed under the rule, the Mayor has read
  how it ended and recorded what it revised, and neither standing session was
  stopped by a pool before its last night;
- a line's release was taken by the audit's step, on the city or, where none
  has come out, in the scratch city;
- three fix batches have merged, and the weekly review has recorded what was
  fixed, repeated, superseded, and sent back;
- no text of the pack or the city tells the Mayor to hold work;
- the counts of section 7 are taken and given to the liaison.

## The outside review

Reviewed on 2026-12-22 by `gpt-6.2-sol` at high effort, in Codex 0.177.1, by
the run's own record, read-only. It read weforge-method at this spec's first
draft (0b251390), weforge-commons at 7f668a3, the city at 4a20337,
weforge-docket at 99dd10a, Gas City's source, an export of the planning stores,
the meters' record, and the operator's decisions. Verdict: approvable after
revision. Each finding, and the designer's answer, for the liaison's triage:

1. **Blocking: `kept` parks work for pace and does not protect the Mayor.**
   Taken. The reserve ranks pools and closes none but the Mayor's own, whose
   exception is marked as the operator's. The edges are given, and what
   protects the standing sessions when work costs more than expected.
2. **Blocking: a later poll does not show an effect.** Taken. A start is a
   claim, its effect is read by the gauge's own time, and a gauge that does
   not move has a bound. The offer of a piece to renew a stale gauge is
   dropped, since a ranked pool is used anyway.
3. **Blocking: the sweep cannot resolve a wait across scopes.** Taken. An entry
   says `merged` or `closed`, a missing ID is looked up once, unknown is not
   met, circles are refused, and the start doors check the record.
4. **Blocking: the five states do not settle what is actionable.** Taken.
   Changes are told apart from the rest, states follow from pieces, two pieces
   are added, `Next` looks past what cannot start and says why, one key holds
   as the head changes, and a piece ready for a day is told whatever stops it.
5. **Blocking: the order of delivery.** Taken. The dependency on model-policy
   is dispositioned by the operator's decision of 2026-12-13. Part 1 is an
   audit and a notifier that leaves the Room line. A part with no recorded
   order is never offered. Strictly read keys follow their reader, and old keys
   stay until the end.
6. **Blocking: the release path.** Taken, and simplified by it. A soft reload
   leaves open sessions alone, so the audit's step takes a release by itself
   and the act is not the Mayor's. The candidate, the recovery, and the way
   back are given.
7. **Blocking: priority and review.** Taken. Sol reviews routine work, P0 is
   first, the release has left the queue, a one-provider city is stated, and
   the route's order of 2026-12-10 is in the record.
8. **Should-fix: the removal's readers.** Taken. They are named under
   Unverified repository claims, design-desk's seam has an owner, and
   `allowance` is used in place of a key of this design's.
9. **Should-fix: the lane.** Taken. Its order is age alone, a lost batch frees
   its findings, the decision of 2026-11-27 stays outside, part 9 is split, and
   the savings are to be counted.
10. **Should-fix: choices presented as settled.** Taken. The machinery
    decision is recorded as the principle it is, attended and scheduled work
    have their place in `keep`, and the choices are listed and marked.
11. **Should-fix: the evidence.** Taken. The predicates are given. The count
    of changes with every phase closed is left out, since it turns on how a
    phase without its label is read.
12. **Should-fix: public text.** Taken in part. The private member's commit and
    the detail of the reserved host are out. The Library section names its
    record by its place, as the library skill's form requires of every spec.

The same model read the revision in a second, bounded pass on the same day, at
high effort by the run's own record. It held most of the twelve answered in
part and brought seven more. Each was taken: a mail of its own for overdue
work; what counts as a start before its claim; a pool past its reset, and a
meter with a use; the review in a city of one family, marked as the operator's;
the suspending of hands kept to the Mayor's present practice; one lock and a
remembered way back for a release; and a live check for each part. It also
asked that the last part not name its repository. That is declined: the member
is on weforge-commons' public list, and nothing of its content is given.

## Answered from silence

Each answer is the designer's (this hand's). Those marked **the operator's**
are ones the operator would have answered.

1. **Docket's program is given up, now that its work returns as a lane of the
   city's queue (the operator's, and waiting for their word).** The choice was
   reserved to them, and nothing acts on this answer before they give it.
   Reason: what
   it was built to do is wanted now, and each thing it brought to do it has
   since gained a home in the city.
2. **The host reserved for Docket is released (the operator's, and waiting for
   their word).** As for 1. A
   host of its own would take room and upkeep for work the city's hands can
   do, and an order in the city is ruled out until dispatch keeps up.
3. **A fix batch goes before a queued P2 or P3 change, after everything at P0
   and P1 and every change in motion (the operator's).** The decisions put
   findings behind the route and call for no routine backlog. They do not say
   where a fix stands against a new change beside the route. A fix finishes
   something already noticed, and a new change opens an arc. One batch at a
   time bounds it.
4. **The Mayor's own pool closes to the city's work when what is left is owed
   to the Mayor and the liaison (the operator's).** It is an exception to "no
   exception for pacing", for the reason of 2026-11-22. The alternative is to
   rank it last like the others and accept that the city's way in may close
   for days.
5. **No capacity is reserved for a session a person might open (the
   operator's).** One with a set time is counted in `keep`. One that opens
   always opens. Reserving for one that may never come idles capacity for a
   guess. The cost is that a busy week can leave Claude with little for a long
   design session late in the window.
6. **A complex piece waits when no other family can review it, except in a
   city that has one family (the operator's).** The alternative in a city with
   several is to review complex work within one family on a tight day, and the
   decision of 2026-12-13 relaxes the rule for routine work only. In a city
   with one, waiting would stop all complex work for good.
7. **The hours the city keeps off Gemini around the circle go (the
   operator's).** `keep` ranks Gemini last as its week runs down, and the
   circle can move to another model on a bad day, by their word of 2026-12-08.
   The cost is that a build's reviews may share the circle's five hours.
8. **The city takes a release with no one's word (the operator's).** They asked
   that the configuration hold the newest on its own. The cost is that a weak
   release reaches new sessions before anyone has judged it. `--back` is the
   remedy.
9. **Prepaid credit is used only where no subscription can take the piece (the
   operator's)**, by the reason of 2026-12-05.
10. **A part that names no weight is complex, and a part with no recorded
    order is not offered.** The careful reading is the default.
11. **A new release does not wait for a proving run (the operator's).** It
    amends the rule for proofs they decided on 2026-11-18. The decision of
    2026-12-21 is to move as soon as a release is out, and a proving run alone
    in a rig delays that. The first build on a release may meet its faults.
12. **The start values**: `piece` 5, and `keep` 5, 4, and 4. Claude's is the
    Mayor's and the liaison's measured share of a week, about a third.
    Gemini's is the Mayor's figure of 2026-12-14. Codex's is the low end of the
    Gazette's use as the Mayor noted it.
13. **The memory floor, an eighth of the host's.** It is far below what an
    ordinary working day leaves, so that it stops a start only where one would
    do harm. The Mayor revises it.
14. **Half an hour after a claim, by the gauge's own time, and two hours at
    most.** The first is the shortest time in which a session has begun to
    spend, and the second is two runs of the meter.
15. **The mails' rhythm.** The offer after the quiet limit, stranded every six
    hours, overdue after a day, and nothing ready once a day.
16. **The program offers and the Mayor starts** (section 1).
17. **`external:` references and bead gates are not used** (section 2).
18. **Five findings a batch, one batch at a time, the oldest first.** A batch
    is one session's work and one review.
19. **Docket's check of paths and size is not carried over**, with the
    condition that would bring it.
20. **capacity-to-spend's headline is not taken.** Its review found seven
    blocking faults in its figure of points to spend, and the operator's
    intent of 2026-12-11, given after it, asks for an instruction. What is
    taken from it: a reserve that shrinks to the reset, the ends of past
    windows, and no word that reads as a reason to wait.

## Non-goals

- A program that starts, slings, or stops work by itself.
- A count of builds the machine may carry.
- A command that makes a change's epic and phase beads. The card shows one
  made wrong within a run of the sweep.
- The city's tick, its dispatch, and its orders' lateness (city-performance).
- How a build runs inside a part, and the stacked worktree (native-pipeline).
- Telling of unread mail and of single beads that wait on nothing
  (lost-wakeup-alarm); acknowledging a crossing (acknowledged-crossings).
- Reading the forges' issues. An issue from outside is taken up as the Radicle
  skill says.
- Retiring Docket's repository.
- The saved default models of the operator's own harness settings.
- Which model the Gazette or the crafting circle runs on.

## Constraints

- No new order, program, store, or standing session. The sweep's listing does
  not grow, and no run of it looks up more than a bounded number of beads. The
  controller is the city's narrow point.
- A person's session is never refused or delayed by a pool's state.
- No figure of a meter, store ID, or title enters a mail or a bead.
- The city's table is read by the installed program at every step of the
  delivery, and each step can be taken back.
- `capacity --json` keeps its keys for the pipeline, the machine, and what
  runs, and its `burn` keys until part 7.
- What lost-wakeup-alarm covers stays covered.
- weforge-method's ADR 0049 holds: the program notices, and the Mayor judges.

## Library

Need: how a system fed by one queue should choose which of several renewable
allowances takes the next piece of work, add load without oscillating, and keep
small defects from piling up, as a decision among techniques, to settle the
queue's order, the pool rule, and the lane for fixes.

Form: citations. The library was read, and the record holds the passages
cited: pentaxis93-library:
`citations/weforge-method/2026-12-22-workflow-deep-dive-design.md`.

The design's judgments that rest on them:

- one queue feeding every pool, each piece taken by the pool best able to, and
  attention on what waits between acts and not on how busy each pool is
  (library record, 1);
- steering on what the meter shows and not on a plan of future spending
  (library record, 2);
- adding load by a fixed step, with a period of watching before the next
  (library record, 3);
- finishing what is in motion before pulling more, and keeping small fixes
  outside that limit (library record, 4);
- a short list of defects that does get fixed, against a long one that is only
  kept (library record, 5), which For the operator takes further.

The record lists two corrections to the catalogue.

## For the operator

One choice waits on the operator, with no deadline, and holds up nothing else:

- **Docket** (Answered from silence, 1 and 2). Its work comes back as a lane of
  the city's queue. Are its own program, and the host reserved for it, given
  up? The recommendation is to give up both, since the city now has a home for
  each thing they would do. Keeping them costs the reserved room and a program
  that ages undeployed.

The rest is answered, for you to correct, in the order it matters:

- **Your way into the city** (4). When Claude has only what the Mayor and the
  liaison need, the city's own work stops starting there. It is the one place
  the design departs from "no exception for pacing".
- **A new model release reaches the city by itself** (8 and 11), without a
  proving run first.
- **Prepaid credit** (9) is spent only where no subscription can take the
  piece. Your decision of 2026-12-05 says when such a route is worth a look,
  and the use of what is already prepaid was mine to answer.
- **Four trade-offs I answered for you**: fixes before new changes beside the
  route (3), no reserve for a session you might open (5), complex work waiting
  for another family (6), and no hours fenced for the circle (7).
- **A settled thing I believe should change: how much `accepted` may hold.**
  Your guidelines of 2026-11-16 ask for no routine backlog, and the stage
  holds 282. The lane will not empty it at the rate findings arrive.
  Recommendation: `accepted` holds at most ten findings for each repository,
  and the weekly review parks the rest. A repeat brings a parked one back. The
  cost is that some real, small faults are never fixed. The design works on
  the guideline as it stands.
- **The size of the plans.** If a pool ends its windows well short with
  nothing waiting, a proposal for a smaller one will come to you (section 7).

## Unverified repository claims (for the plan)

- That the listings the card and the sweep read carry each bead's metadata,
  which the two keys need.
- That every close of a part writes `weforge.close.merged_commit`, or which do
  not.
- That a gauge's own time is in the record for each provider's readings, and
  what stands in for it where it is not.
- That a print-mode turn on each harness records the context window that ran.
  It was read from a run's own output on Claude Code on 2026-12-21.
- That a Codex turn renews its cached list of models.
- That the audit's step fits its order's timeout of two minutes with one turn
  in it, on a loaded host. Section 5 says what holds if it does not.
- That an eighth of the host's memory is more than a build or a session takes
  in its first minutes.
- That a fragment rendered with a standing session's new model, and reloaded
  softly, leaves that session running until its next fresh start.
- Every reader of the card's text, of `capacity --json`'s `burn` keys, of the
  room cases' names, of the hold, and of the table's old keys, beyond this
  floor: `src/capacity/card.rs`, `src/capacity/assign.rs`, `src/wake.rs`,
  `src/packet/`, the benchmark's timed run of the card
  (`src/benchmark/reading.rs`), the outcome's scopes, `tests/`, the Mayor's
  fragment, the strategy command's help, the capacity and route help, the
  reference, the ledger, design-desk's part 1, and factory-definition's
  template and cutover.
- The next free ADR numbers in weforge-method and weforge-commons. 0050 is
  claimed in weforge-method by more than one change in flight.
- That no text of the private pack that holds the Mayor's charter names a hold
  or the Room line. The charter is private and was not read.

## Mid-session asks

None

## Left to the plan

- The names of the functions and the modules, and where the queue's function
  lives beside `src/capacity/pipeline.rs`.
- The card's exact layout, the `by` line of each piece in each shape of the
  table, and the JSON of the new blocks.
- How the claim of a build's root or a hand's bead is joined to its pools, in
  each shape of the table.
- The bound on lookups in one run of the sweep.
- How long a merged change may wait for a batched deploy before its deploy
  counts as ready.
- The probes for the live checks, and their removal.
