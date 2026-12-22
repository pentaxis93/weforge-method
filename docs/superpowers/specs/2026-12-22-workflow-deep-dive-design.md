# workflow-deep-dive: design

Date: 2026-12-22

Slug: workflow-deep-dive

Home: weforge-method

Status: derived alone, on the pinch route, on 2026-12-22, by a hand of the
weforge-method rig on Claude Opus 5.6 (`claude-opus-5-6[1m]`), from the
Mayor's charge of 2026-12-22 00:10Z and the change's brief on its epic. The
operator was not in the chair. Every answer that would have been theirs is
marked so under Answered from silence. Awaiting its review by a model of
another family.

Sources read: weforge-method at 5ed9f3c3 (including
`skills/derivation/SKILL.md`, the method followed here), with
lost-wakeup-alarm's approved spec at 7007b50a; weforge-commons at 7f668a3;
pentaxis93-city, the city's repository, at 4a20337, with its prepared policy
table at 6361261; weforge-docket at 99dd10a; weforge-infra at 68349a19, which
is private and is named here in general terms only; Gas City's core pack at
v1.5.1; `bd` 1.3.2's own help; capacity-to-spend's spec (57ae7372) and its
outside review, which this change folds in; the operator's standing decisions,
the planning stores and the meters' record, read live on 2026-12-22 between
00:15Z and 01:00Z. Claims about the repositories, tools or host that these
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
2026-12-22, it showed 29 of the 71 open changes at P0 to P3. Nineteen of the
others were under way or planned, ten of them on the route, and were missing
for a label.

This change makes the decision once, in one place, by a program that states
what to do. The capacity card opens with an instruction: start this piece of
work, on this model, reviewed on that one, with the command that does it.
Beneath it stands whatever is stranded, each with what would mend it. The
Mayor acts on the instruction and need not assemble it. When the change is
done:

- Every open change is worked on, ready, waiting on something the store can
  check, or shown as stranded with its remedy. None is in a fifth state.
- Whatever is ready is offered until it is taken, so nothing ready waits for
  someone to remember it.
- Work is added one piece at a time to each subscription, and its effect is
  read before the next. Where a subscription is being spent quickly, the next
  piece goes to another one, with no alarm raised and nothing parked.
- A model's new release is taken with one command and no change of its own.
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
- **The Mayor and the liaison keep the long window** (2026-12-21 21:01Z). No
  session of theirs runs a model at a 200,000-token window.
- **Models come through flat-rate subscriptions** (2026-12-05 06:13Z). A
  per-token route is worth a look only where a cap holds work back.
- **Less internal machinery** (2026-12-19). New machinery is built only where
  what exists cannot carry the work. Reason: everything the city builds must be
  kept working by its own sessions for its whole life.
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
   `Next`, and with what is stranded. They replace the Room line the Mayor
   writes and the pace words.
2. **Ready means startable.** A wait on work in another scope is recorded where
   a program can read it, and a plan's order reaches the store when its parts
   are made.
3. **A pool is judged by what is free against the time left**, both observed.
   No figure projects the end of a window.
4. **One piece at a time on each pool**, the next offered once a later reading
   exists.
5. **Holds leave the program and the texts.**
6. **The model table names lines.** One command takes a line's new release.
7. **Accepted fixes are a place in the queue**, worked by the city's own hands.
   Docket's program is not deployed and gets no host.

## Design

### 1. The card's first lines

The card gains two blocks at its head, and the program writes both:

```text
Next      start    <slug> part 4, weforge-method · build
            on     Codex (Sol), reviewed on Claude (Opus)
            by     gc weforge-method derive <plan> --part 4, then route assign and the sling
          then     <slug>'s plan · fixes in weforge-infra · 6 more ready
Stranded  <slug>   its build phase is open and no part of it is
            fix    close the phase on its merges, or make the parts the plan still names
Pools     Codex    open · free for new work, resets Sat 21:57Z
          Claude   open · being spent faster than its week, resets Fri 14:00Z
          Gemini   kept · what is left is the circle's, until Tue 04:42Z
```

`Next` gives exactly one of these answers:

| Answer | When |
| --- | --- |
| `start <piece>` | A piece is ready and the pools it needs can take it (sections 2 and 3) |
| `after <time>` | Pieces are ready, and each pool they need took one since its last reading (section 4) |
| `when <pool> resets, <time>` | Pieces are ready, and every pool they need is kept for its owners |
| `nothing is ready` | No piece is ready |

The answer names an act and not a state, which is the operator's first half
of 2026-12-11. The `by` line gives the command or commands. A line that needs
a store ID gives the `gc bd` command that prints it, since the card is given
in the briefing and prints no store ID.

One pure function works the answer from the table, the readings, the stores'
rows, and the clock. The card, the wake's sweep, and `route assign` call it or
its parts, so that they cannot disagree.

**The Mayor still judges.** The program starts nothing. The Mayor may take a
later line of `then` first, and records its reason on that change's epic, as
for any call of its own. What the Mayor cannot do is leave the offer standing
with no word: a piece that should wait has something it waits for, and naming
it takes the piece out of the queue (section 2). A program that slung work by
itself was weighed and not taken. It would need the charge's words and the
judgment of a failed start, which are the Mayor's (weforge-method ADRs 0026
and 0049).

### 2. The queue: ready means startable

**What fell through, and why.** Each case in the brief is one of four kinds:

| Kind | Cases in the evidence | What tells of it today |
| --- | --- | --- |
| A wait written in prose, or parked with no reason | a hold that outlived its reason; findings parked under a withdrawn rule; a route's unread date | lost-wakeup-alarm, once built, for a wait that names nothing |
| Order between repositories, kept in the plan's text | a delivery that followed a merged part and was never placed | nothing |
| A phase whose state is not its parts' | a plan's phase in progress for two days with no one on it | the card's word `idle`, for a build or a deploy only |
| Ready work no one took | an accepted fault on file for days until the operator met it | the notice of room, only while a meter reads `behind` |
| A change no program sees | nineteen open changes on 2026-12-22 | nothing |

The first kind is lost-wakeup-alarm's. The others are designed here. The last
was found in this design. The card and the sweep read a change only where its
epic has one label without a colon and its open phase bead has a
`phase:<name>` label, and pass over every other epic in silence. Fifteen
changes had an open build or deploy bead without that label, and four had an
epic with more than one plain label.

**No epic is passed over.** The program reads every open epic with no parent
at P0 to P3. One it cannot place is stranded, and says why. One with no phase
beads at all has not been opened, and the card counts those in one line. An
epic at P4 is parked and is not read, as now.

**A wait on work in another scope is recorded.** Blocking edges join beads of
one scope (weforge-commons' CONTRIBUTING). A plan's parts lie in several, so
their order stands in prose, and the store calls a part ready while its
predecessor is unmerged. On 2026-12-22 one change had fifteen open parts that
its plan orders, and none of them showed a blocker. The method's
one wait record, which `src/wait.rs` owns, gains one key:

- `weforge.wait.for`: the IDs of the beads this bead waits for, each in any
  scope, separated by single spaces.
- `gc weforge-method wait <bead> --for <bead>...` adds to it, and
  `--for-none` clears it. Within one scope the command writes nothing and
  prints the `bd dep add` to use, since there the store's own edge does the
  work.
- The wait is over when every named bead is closed. Nothing has to clear it:
  a reader that finds each one closed reads the bead as free. A named bead
  that no scope holds is a wait that can never end, and is shown as stranded.

bd has a reference of its own across projects, `external:<project>:<capability>`.
It is met only when someone runs `bd ship` for a label on the target after it
closes. That is one more step to forget, at the very place where steps were
forgotten, so it is not used. Upstream's gate for a bead in another rig is
skipped by upstream's own gate sweep. Both reasons go into the ledger
`docs/upstream/departures.md`, with what would retire the key: a blocking
edge that the store resolves across scopes.

**A plan's order reaches the store when its parts are made.** A plan's part
gains two lines beneath its heading, which `derive` reads:

```text
**Waits on:** Part 2, Part 3
**Weight:** routine
```

`derive` writes a blocking edge where the named part is in the same scope and
`weforge.wait.for` where it is not. `Waits on: nothing` is written out, and a
part with no such line is refused by `derive`, so that an order left unsaid is
found while the plan is open. `derive` refuses a part whose predecessor has no
bead yet, and names it: parts are made in order. `Weight` is `routine` or
`complex`; a part that says neither is complex (section 5). Plans approved
before this change keep their form: the refusals bind a plan whose header
carries `Queue: 1`, which the plan's template gains [unverified: how the plan
template and upstream's planning skill let the header carry it]. A part worked
by a hand, which `derive` does not make, gets the same two records from the
hand that plans it, by the same command.

**A piece of work** is what one start begins:

| Piece | Ready when |
| --- | --- |
| a plan | the brainstorm's phase is closed, the plan's phase is open and unheld, and the epic waits on nothing open |
| a part's build | the plan's phase is closed, the part is open and unworked, its waits are over, and its rig runs no build |
| a hand's part | the same, for a part no rig builds |
| a deploy | the build's phase is closed or the part's merge is recorded, and its deploy task is open and unheld |
| an expedite finding | it is open, unheld, and at the stage `expedite` |
| a fix batch | a repository holds accepted findings and no fix batch runs (section 6) |
| a model's new release | a line the table uses has one that is not taken (section 5) |

A brainstorm is never offered. The active pole opens it (weforge-commons ADR
0027). A dated check is not a piece either: the sweep's `dated` case calls it.

**The order of the pieces.** Within a class, the lowest priority number goes
first, then the oldest change.

1. Expedite findings.
2. A model's new release.
3. Changes at P0 and P1: those in motion, then those queued.
4. Changes at P2 and P3 that are in motion.
5. One fix batch.
6. Changes at P2 and P3 that are queued.

Classes 1, 3, 4, and 6 follow the standing decisions: expedite is prompt, the
route comes before findings, and an arc in motion is finished before a new
one starts. Class 5's place is an answer from silence (Answered from silence,
3). A change is in motion once its build's phase is in progress.

**Where a change stands.** Every open change at P0 to P3 is in one of five
states, worked from its phases, its parts, and their waits:

| State | Reading |
| --- | --- |
| worked | a live claim, a running build, or an open hand on it |
| ready | it has a piece in the table above |
| waits | everything left in it waits on an open bead, a date, an owner's merge or word, or a parked step |
| a person's | its brainstorm is briefed or under way |
| stranded | none of these, or its records cannot be read |

A stranded change is shown with its remedy. The program knows these:

| Stranded because | Its remedy, as the card words it |
| --- | --- |
| its phase is open and no part of it is | close the phase on its merges, or make the parts the plan still names |
| every phase is closed and the epic is open with no dated check | close the epic on its evidence, or file the follow-up with its date |
| a phase is in progress with nothing worked, ready, or waiting | start its next piece, or record what it waits for |
| a wait names a bead no scope holds | name the right bead |
| its epic has no plain label, or more than one | leave the epic one plain label, its slug |
| an open phase bead has no phase label | add `phase:<name>` to it |

The second row replaces the card's silence on a change whose phases are all
closed, of which there were six on 2026-12-22. A phase bead without its label
is one directly beneath the epic whose title opens with a phase's name, as the
city writes them (`Build: <slug>`). An epic whose slug cannot be read is shown
by its title, on the card alone and never in a mail.

**Telling the Mayor.** The sweep's `room` case is replaced by one case,
`next`, in the same place at the end of the sweep:

- An offer that has stood for longer than the quiet limit is mailed to the
  Mayor under one key for the piece, with the instruction itself: what to
  start, and where. The mail comes back by ADR 0049's rule while the offer
  stands. It gives slugs, a part's number, and the pools' names, and no store
  ID, title, or figure.
- Stranded changes are one condition under one fixed key, repeated every six
  hours, with their count and the card to read. When lost-wakeup-alarm's case
  for waits lands, whichever change lands second folds the two into one case
  and adds these classes to `gc weforge-method lost`, which prints the IDs.
- `nothing is ready` while a pool is open goes to the liaison once a day,
  since only new work can use it.

Nothing else about capacity is mailed but a meter that has stopped.

The sweep's reads do not grow. It already lists every open bead of every scope
once a run and works the pipeline from them. A closed bead is one missing from
that list, as the `hands` case reads it today. The card's own read also has
the closed ones. Where the sweep cannot tell a phase whose parts are all
merged from one whose parts were never made, the remedy covers both.

### 3. When to spend: pools

**A pool** is one subscription's window as a meter reads it. The Mayor, the
liaison, the Gazette, and the crafting circle draw on the same pools as the
city's work, and the city does not choose when. So each pool has one figure
for what it owes them:

- **keep** is the points a day the pool keeps for the work the city does not
  start.
- **free** is 100, less the points used, less `keep` times the days to the
  reset.

`keep` shrinks by itself as the reset nears and is nothing at the reset, so
the last night spends what is left, as the decision of 2026-11-22 allows. It
is one form for three needs that today have three: the Mayor's margin worked
by hand, the circle's reserve kept in a comment of the table, and the
Gazette's share kept in the Mayor's notes.

A pool is in one of three states:

- **open**: at least `piece` points are free. It takes the city's work.
- **kept**: fewer are free. The city starts nothing on it that another pool can
  take. A person's session, the Mayor, and the liaison go on as before, since
  what is kept is kept for them.
- **blind**: no current reading, by the record's `stale_hours`.

`piece` is the most that one piece of work usually takes from a weekly pool.
It keeps a start from eating what the pool owes. One figure serves all pools.

**Which pool a piece goes to.** Among the pools that can take a piece, the one
with the largest **share** goes first:

```text
share = free ÷ ((100 − keep × the window's days) × the part of the window left)
```

It is what is left of the pool's own work against the time left to do it. A
share above 1 is being spent slower than its window, and below 1 faster. Every
start goes to the slowest-spent pool that can take it. The pools therefore
level out by themselves, with no target line, no band, and nothing to raise an
alarm about: the operator's second half of 2026-12-11.

Both terms are observed, or are the Mayor's own setting. The present figure
projects a window's end from past spending. Run again over the meters' record,
that projection missed the window's end by 22 points or more on average
through the first quarter of every Claude window recorded, and by 8 to 55 in
the second quarter. It also describes what the city has been doing, and was
read as what the city may do. A share asks for no forecast. The decision of
2026-11-22 already says that a projection far from its reset is no reason to
hold.

Tested on the day the change began from, 2026-12-10, with `keep` at 5 and
`piece` at 5: from 04:58Z to 16:10Z, while the card read `over` or `on pace`
and work was held, the rule reads Claude open at eleven of twelve readings. At
17:11Z, after five hands had started within ten minutes, it reads Claude
kept. Those hands had to be suspended by hand that evening.

**When every pool a piece needs is kept**, the piece waits for the earliest
reset among them, and the card names the pool and the time. This is a wait on
a machine reading, which the decision of 2026-11-28 lists, and it ends by
itself. The city meets it rarely: a pool is kept only near its end or after a
fast start. It is never a reason to start nothing at all while another ready
piece can run elsewhere, and the program looks down the queue for one.

**A blind pool** is not chosen while another can take the piece. Where the
blind pool is the Mayor's own, the city starts nothing on it. A gauge that
moves only when its harness runs, as Codex's does, is not blind for standing
still: its last reading holds until its reset, since nothing the city did
moved it. Such a gauge can still be wrong. On 2026-12-20 the city lifted
nothing overnight on a reading that had been out of date for sixteen hours. So
a kept pool whose gauge has stood for a day is offered one light piece, whose
run renews the gauge.

**A meter within a pool** limits it, by one key. Where the table gives such a
meter a `least`, a piece that needs it starts only while that many points of
it are left. A meter with a `use` limits that use alone, as the design model's
does. One without limits every piece on the pool, as Gemini's five hours do.

**A pool of prepaid credit**, which gemini-api-credits is adding, has no
window and so no share. It ranks after every open subscription, as the
decision of 2026-12-05 has it.

The table for it, with start values:

```toml
piece = 5            # points free before a pool takes a new piece

[providers.claude]
reader = "claude-oauth-usage"
keep = 5             # a day, for the Mayor and the liaison
[providers.codex]
reader = "codex-session-files"
keep = 4             # a day, for the Gazette
[providers.gemini]
reader = "agy-usage"
keep = 4             # a day, for the crafting circle
[providers.antigravity]
pool = "gemini"      # this provider draws on Gemini's pool

[meters."gemini:Five-hour"]
within = "gemini"
least = 40
```

The figures are the Mayor's to set and revise, each with its reason in the
file, from how the last windows ended (`capacity --windows`, section 7).
`pool` says which meter a provider with no reader of its own draws on. Today
such a provider always reads as stale to route choice, since no meter bears
its name. When harness-adapter's `allowance` key lands, it says the same, and
`pool` goes. The keys `target`, `ahead`, `behind`, and `brainstorm_cost` are
no longer read, and a table that still holds them is read without complaint.

### 4. Gradual change

**One start on a pool between two readings.** After a start that draws on a
pool, the next start on that pool is offered once the meters' record holds a
reading of it taken at least half an hour after the start. The hourly meter
makes that thirty to ninety minutes. A reset, or a pool that opens again,
therefore takes work up over hours and not in one burst. The limit is on each
pool, so with three pools the city still makes more starts in a day than it
makes now, about twenty to forty.

A start's time and pools are read from what the start's own command writes: a
build's assignment in the routes' state, and a hand's record in `hands.json`
with its provider and time. Today that record is written only where the city's
table has a policy, and the command comes to write it in either shape.

Three kinds of start do not wait for a reading, and count as starts for what
follows: an expedite finding, a session a person asked for, and a piece whose
predecessor on the same pool has just ended. The last keeps a pool's work
level rather than adding to it.

**The machine.** The card reports the host, and how many builds it carries
stays the Mayor's to judge (ADR 0026). The reading helps in one way. While
the benchmark's watch holds a breach (its `watch.json` in the pack's state),
`Next` offers a piece that builds nothing before one that builds: a plan, a
reading, a review, or a fix to text. Where only builds are ready, it offers
the build and says that the machine is over its line and what runs. The sweep
sends no mail for that offer while the breach holds. So a loaded machine
changes the order of work and never stops it by a rule.

### 5. The city's models

model-policy built the table of kinds, the resolver, the doors, and the audit.
This section settles what that change left to this one, and changes how a
model is named.

**model-policy's parts 6 and 7 wait on nothing here.** Its city table can
take effect as prepared, at the moment the Mayor chooses, and its Mayor's
instructions can land. This change then edits both as they stand.

**A class names a line.**

```toml
[classes.heavyweight]
claude = { line = "opus", name = "Opus", effort = "high", suffix = "[1m]", window = 1000000 }
codex = { line = "sol", name = "Sol", effort = "high" }
antigravity = { line = "neon", name = "Neon", effort = "high" }
```

- `line` is the family's name in the harness's own identifiers. The program
  already parses Claude's and Codex's to warn of a newer model
  (`src/capacity/models.rs`), and gains Antigravity's, from `agy models`. An
  identifier it cannot place in a line is never chosen.
- `suffix` is what the harness needs on the identifier, and `window` the least
  context window the line must have, which keeps the operator's condition for
  the Mayor and the liaison. Both are optional.
- The table holds no version. The version each line runs is kept in
  `models.json`, beside the routes' state, with when it was taken and on which
  version of the harness. A table that still names an `id` is read as today.

**Taking a release.** `gc weforge-method policy take <line>` does it whole:

1. It reads the harness's own list for the line's newest identifier.
2. It runs one print-mode turn on it, through `policy run`, and reads from the
   run's own record that this model ran and what window it had.
3. It writes the identifier to `models.json`, renders the fragment, and
   reloads softly. New sessions start on it, and running ones keep theirs.

Where step 2 fails, nothing is written, and the command says what must move
first: usually the harness, whose installed version and the version its list
needs it names. That is a deploy, and rides the next one.

The hourly `policy-audit` order, which exists, looks for a newer release of
each line the table uses, and records it. `Next` then offers it, second in the
queue. The act stays the Mayor's because the reload restarts a standing
session whose model changes, and the Mayor knows when that costs nothing. This
is what "on its own, simply" comes to: found within an hour, taken by one
command. The latest release took a change with an epic, a hand, edits in four
repositories, and two failures of the live configuration made by hand edits.

A line is replaced by another line only by an edit of the table. A new name is
a choice someone makes, since the operator chooses models one by one
(2026-12-05 15:18Z).

**A proof belongs to a line.** ADR 0027 ties a proof to a model's identifier,
so each release makes every pair unproven, and an unproven pair may not be
assigned until a proving run has the rig alone. That would keep each new
release waiting. A pair becomes a kind on a line, at its effort, on its
harness. A release leaves a proven pair proven, as a pin move does. The first
build on it is named in the part's assignment, and the audit and the gates
show how it went. A new line is still unproven.

**The standard assignments.** The prepared city table stands, with these
changes:

| Kind | Tier | Provider | What changes, and why |
| --- | --- | --- | --- |
| design | premium, high effort | any | `deep = "xhigh"`, taken by the hand command's `--deep` with a reason, for recursive work alone |
| plan, critique, deploy | heavyweight | any | critique loses its tie; its reviewer is of another family than the author |
| orchestrate | heavyweight | Claude | none: it is the one kind with a reason for its tie |
| implement | heavyweight | any | on Claude it takes the middleweight model, by `on = { claude = "middleweight" }` |
| review | heavyweight | any | loses its tie; the rule below chooses |
| research, upkeep | middleweight | any | upkeep loses its tie |

A tie sends every piece of a kind to one pool whatever the pools hold, and the
prepared table ties four kinds. Only orchestration has a reason that no pool's
state changes: Remote Control and the long window. `on` names a provider's own
tier for a kind, where the models of one class are not equal for it. It states
what the city already runs and has proven: Sol, or Sonnet, implementing.

**Who reviews.** The piece's weight decides:

- **complex**: a model of another family than the author's. Where no such pool
  is open, the piece is not ready on that pairing, and the program looks for
  another pairing or another piece.
- **routine**: another family where such a pool is open, and otherwise Sol,
  its own work included, by the decision of 2026-12-13.

The weight is on the part (section 2). A fix batch is routine. On 2026-12-19
and 2026-12-20 the city started nothing for most of a day because every ready
line needed a review by another family. The operator's decision for routine
work was eight days old by then, but no record said which work was routine.

**Choosing a pair.** `route assign` keeps its rule of two providers before
one. It reads each provider's pool by section 3 in place of its points to
spare, and leaves out a kept pool. It takes the pair whose poorer member has
the larger share, and gives implementing to the richer. A hand's kind takes
the richest open pool that holds a model at its tier.

### 6. The small accepted fixes

**The state of them.** On 2026-12-22 the stores held 282 open findings at the
stage `accepted`, half of them older than about three weeks. Of the items that carry a stage,
about 375 were filed in the five weeks to 2026-12-20, and about 135 closed. The
weekly review of 2026-12-21 found that repeats outnumber fixes: one
correction of a line had been filed six times. The program that looks for a
ready fix batch reads a label, `fixes:<repository>`, that about 250 of the 282
do not carry, so it sees one in ten.

**The lane.** A fix batch is a piece of the queue like any other:

- **What is in it.** Up to five accepted findings of one repository, which is
  the scope they are filed in, or in the city's scope the one a `member:` or
  `fixes:` label names. An accepted finding whose repository cannot be told is
  stranded, and the remedy is the label.
- **Which goes first.** The finding filed most often, by the duplicates closed
  onto it, then the oldest. The batch is its repository's.
- **When.** Class 5 of the queue, one batch at a time in the city, and at any
  class where a pool's window would close with points free and nothing ahead of
  it can start. That is the decision of 2026-11-27, which the queue's order
  carries out with no reading of its own.
- **Who.** A hand that works alone, on the deploy or implement kind's model,
  charged by the usual record. The charge names the findings. The hand reads
  each again, closes a stale one or a repeat with its reason, fixes the rest
  with one commit each, and ships one patch.
- **What leaves it.** A finding that turns out to need a decision, a new
  dependency, a change to an interface, or a change to what sessions are told
  loses its stage, with a comment saying what it needs. It is then untriaged,
  and the weekly review gives it a stage again. This is Docket's routine line,
  kept in the charge.
- **The record.** A finding is closed with its merge and
  `weforge.close.kind=fixed`, as now.

**Docket.** Docket was built to do this for the forge's issues, before the
city existed, and has never been deployed. Its work has moved to the store,
and its host, its clock, its launcher, its model table, and its ledger have
each since been given a home in the city. So:

- Docket returns as this lane. Its program is not deployed.
- It gets no host. The guest and the build account reserved for it are
  withdrawn, which frees what they reserve.
- Its repository stays a member and is not changed, but for a README that
  says where its work is done now.
- One piece of it is kept in mind: the check of a patch's paths and size
  outside the worker's judgment (`crates/docket/src/routing.rs`). The lane's
  patches go through a review and the project's checks, as every hand's do,
  so the check is not built now. If two of the lane's fixes are reverted or
  reopened within a month, it goes into `ship` for the lane.

The operator reserved two of these, whether Docket returns and where it runs
(Answered from silence, 1 and 2).

### 7. What goes, and what it does to the city's cost

**Removed from the program and the texts:**

- the hold: `weforge.capacity.hold`, its owners, the card's `held:`, the
  sweep's reading of held lines, the ledger's row for it, and the Mayor's hold
  lever. No open bead carried one on 2026-12-22;
- the projection, the points to spare, and the words `over`, `ahead`, `on
  pace`, `behind`, and `early`;
- the sweep's room cases, ready, held, none, and design, and the state they
  keep;
- the table's `target`, `ahead`, `behind`, and `brainstorm_cost`, and the
  brainstorm's gate. A person's session opens when they ask, and the card says
  which pool is richest;
- the Room line and its form;
- the label rule for fix batches;
- the four pacing records, and the twice-daily hand edit that moves reviews
  around the crafting circle, which `keep` and `least` replace;
- the table's old shape: `[groups]`, `route set`, and the code that reads
  both shapes, once the city and the template run on the policy;
- the versions of models in the city's files;
- Docket's guest, account, and clock.

**Added:** two blocks and one flag of the card, one function that works them,
one key of the wait record, two lines of a plan's part, six keys of the table
(`piece`, `keep`, `pool`, `least`, `on`, `deep`) and a class's `line`,
`suffix`, and `window`, one state file, and one subcommand, `policy take`.
There is no new order, program, store, session, or label.

**The operator's hours.** They stop being the one who finds stranded work,
which the card shows with its remedy and the sweep tells the Mayor of. A
model's release asks nothing of them. No question about pace reaches them. The
city's accepted faults are worked off, so fewer of them bite twice.

**The city's money.** The subscriptions are flat, so a token saved is not a
dollar saved, and only a smaller plan is. The change does two things there.
It spends less of the tightest pool on steering: the Mayor's four or more
pacing reads a day, and the notices of room, of which the city's kept mail
holds about a hundred, mostly about design room the Mayor could not use. And
it gives the evidence for the size of each plan. `gc weforge-method capacity
--windows` prints, for each pool, how its last eight windows ended and how
long it was kept. Where a pool ends four windows in a row with a fifth of it
or more unspent and nothing ready was waiting, the Mayor puts the smaller plan
to the operator as a proposal. What a plan costs is the operator's.

### 8. The Mayor's instructions

In the Mayor's fragment, Capacity, the briefing's Room, and the room response
are rewritten, after model-policy's part 7. They say, each with its reason:

- The card's first line is the next act. Do it, or do another ready piece and
  record why.
- Nothing is held. A piece that should wait has something it waits for: name
  it with an edge, `wait --for`, a due date, or the operator's word on a bead.
- A stranded change is mended by its remedy, in the turn it is seen.
- `keep`, `piece`, and `least` are the Mayor's figures. At each window's close
  the Mayor reads how it ended and revises them, with the reason in the file.
- A person's session never waits for a pool. Where what is kept would not
  carry the Mayor and the liaison to the reset because of attended work alone,
  the Mayor tells the liaison, since that choice is the operator's.
- A fix batch's charge, by section 6.

The briefing opens with the card as the program prints it. In the city's
`AGENTS.md`, the paragraph on the brainstorm's gate goes.

### 9. Beside the changes in flight

- **lost-wakeup-alarm** (approved). It tells of a wait that names nothing, for
  single beads, and leaves phase beads and epics out. This change covers those
  and adds no second record. `weforge.wait.for` with an open bead is a named
  wait to its case C, by the same parser. Neither waits for the other.
- **design-desk** (planned). It adds `weforge.wait.on` to the same record, for
  a hand's wait on a person. A brainstorm that waits so is a person's here. Its
  change to the notice of design room falls away, since that notice goes.
- **model-policy** (building). Section 5.
- **harness-adapter** (planned). Its `allowance` replaces `pool`, its list of
  models replaces the parsing here, and its record of what ran is a better
  source for step 2 of `policy take`. Each is taken when it lands.
- **gemini-api-credits** (building). Section 3's last rule covers its pool.
- **factory-definition** (building). The template's `capacity.toml` takes the
  new keys with one provider's rows. A city with one provider has one pool:
  the queue, the gradual rule, and the stranded lines work as they are, and a
  complex piece is reviewed by the one family it has, in a session of its own,
  as model-policy already allows.
- **acknowledged-crossings** (later) stays apart, as the operator set it.
- **native-pipeline** (later) may replace how a part is built. The queue reads
  parts, waits, and claims, and not how a build runs.

## Tests

- **The wait record**: `--for` across scopes and within one; every named bead
  closed, one open, one unknown; the other keys untouched.
- **`derive`**: both lines read; an edge within a scope and the record across;
  the refusals in a plan that carries the header; an older plan unchanged.
- **The queue**: an open epic of every shape accounted for, none passed over;
  each piece's readiness at its edge; the order of the classes,
  and priority and age within one; a rig with a build running; each stranded
  class with its remedy; an epic with two plain labels shown. One test holds
  that every open change is in exactly one state, over a store built to hold
  each case.
- **The pools**: free and share at a window's start, middle, and end; each
  state; a reset passed; a standing gauge; a meter within, with a use and
  without; a provider on another's pool; a credit pool; one provider alone.
- **The replay**: made-up readings in the shape of 2026-12-10, open through
  the standstill and kept after the burst.
- **Gradual change**: two starts on one pool; a start on each of two; a later
  reading; the three exceptions; a breach with light work ready and with none.
- **The sweep**: an offer told after the quiet limit and not before, once for
  a piece while its mail is open; stranded changes as one condition; the
  liaison's daily notice; no store ID, title, or figure in any of them; no
  read added to a run.
- **Lines**: each harness's list with the newest found; an unplaceable
  identifier; a release that fails its run, or has too small a window, and
  writes nothing; a table with `id` read as today; a proof that stands across
  a release.
- **The pair**: complex and routine, with each pool open or kept.

No test compares the wording of the card, a mail, or an instruction to a
stored copy, by the operator's standing decision of 2026-11-19.

## The records

- **weforge-method, a new ADR** at the next free number: *The card states the
  next start, and a pool is judged by what is free against the time left*. It
  amends ADR 0026 (the levers, the projection, the hold, the brainstorm's
  gate, the Room line) and ADR 0024 (the room cases).
- **weforge-method, a second ADR**: *A class names a model's line, and a proof
  belongs to a line*. It amends ADR 0027 and the ADR model-policy's part 7
  brings.
- **The ledger**: the row for the hold goes; a row for `weforge.wait.for`
  comes, with what retires it.
- **weforge-commons**: ADR 0027's sentence that the Mayor may decline a
  brainstorm for want of allowance is amended, since a person's session opens
  when asked. ADR 0040 takes the operator's decision of 2026-12-13 on routine
  work, which the city already has on file as a task. CONTRIBUTING's account
  of a plan's parts gains the two lines and the wait across scopes.
- The capacity, route, policy, wait, derive, and hand help, the reference, the
  roadmap, and the sweep order's comment follow their parts.

## The parts, in order

1. **weforge-method, the queue.** The wait's key and command, `derive`'s two
   lines, the pieces and their order, the stranded classes, the card's
   `Next` and `Stranded` with the queue's order alone, the `next` case in
   place of the room cases, the hold's removal, and the fragment's text for
   them. Until part 3, `Next` names no pool, and the Mayor chooses it from the
   card's present lines.
   - Waits on nothing. This is the part that stands alone early.
   - Meets lost-wakeup-alarm's and design-desk's first parts in `src/wake.rs`,
     `src/wait.rs`, and the fragment. Whichever lands second rebases.
   - Closes on `cargo test`, `nix flake check`, and a review by another family.
2. **The city, the queue made true** (the Mayor, or a hand it charges). Every
   open part's waits recorded from its plan, every stranded change mended, and
   every accepted finding given its repository.
   - Waits on part 1's delivery, but for the labels, which can be mended today
     and which the Mayor was told of on 2026-12-22.
3. **weforge-method, the pools.** The table's keys, the pools and their
   states, the gradual rule, route choice on them, `--windows`, and the
   removal of the projection and its words.
   - Waits on part 1, and on model-policy's part 7, whose text it edits.
4. **The city, the figures.** The Mayor's `keep`, `piece`, and `least`, the
   paragraph of `AGENTS.md`, and the pacing records closed. The table's new
   keys land before the program that reads them, since today's program ignores
   them.
   - Waits on part 3's merge for its delivery, and not for its patch.
5. **weforge-method, the lines.** `line`, `suffix`, `window`, `on`, and
   `deep`, `models.json`, `policy take`, the audit's look for a release, the
   proof's rule, and the reviewer's rule by weight.
   - Waits on part 3, and on the city's policy taking effect (model-policy
     part 6).
6. **The city, the lines.** The table names lines, with the assignments of
   section 5, and the first release is taken by the command.
   - Waits on part 5's delivery.
7. **weforge-method, the old shape removed.**
   - Waits on part 6, and on factory-definition's template naming kinds.
8. **weforge-commons, the records.** Waits on part 3's merge.
9. **docket and weforge-infra.** Docket's README, and the reserved account and
   guest withdrawn, with the next deploy that touches them. Waits on part 2.

Each part that changes a program is delivered by `docs/delivery.md`. None
needs a deploy of its own: each rides the next one.

## Completion

The change is done when, on the operator's city:

- the briefing opens with the card, its first line is an instruction, and the
  Mayor's Room line is gone;
- the card accounts for every open epic with no parent at P0 to P3, checked
  against a listing of the store;
- for seven days in a row, every open change at P0 to P3 has stood in one of
  the first four states or been mended within a day of being shown stranded,
  read from the card at each briefing;
- a part in one rig that waited on a part in another was offered within an
  hour of its predecessor's merge, with no one looking;
- a subscription's reset has passed, and the starts on that pool in the six
  hours after it were made one at a time, by the record of starts;
- one full window of each pool has closed under the rule. The Mayor has read
  `--windows` and recorded what it revised, and neither standing session was
  stopped by a pool before its last night;
- a line's new release was taken by `policy take`, or, where none comes out,
  the command was proven in a scratch city against a table one release behind;
- three fix batches have merged, and accepted findings closed in a week
  outnumber those filed, in at least one week;
- no text of the pack or the city tells the Mayor to hold work;
- the records above are on `main`, and the epic's brief matches this spec.

## Answered from silence

Each answer is the designer's (this hand's). Those marked **the operator's**
are ones the operator would have answered.

1. **Docket returns as a lane of the city's queue, and its program is not
   deployed (the operator's).** Its return was reserved to them. Reason: what
   it was built to do is wanted now, and each thing it brought to do it has
   since gained a home in the city. Deploying it would add a second clock,
   ledger, launcher, and model table beside the city's.
2. **Docket gets no host (the operator's).** Its place was reserved to them. A
   guest of its own would take memory and upkeep for work the city's hands can
   do, and an order in the city is ruled out until dispatch keeps up.
3. **A fix batch goes before a queued P2 or P3 change, after everything at P0
   and P1 and every change in motion (the operator's).** The decisions put
   findings behind the route and call for no routine backlog. They do not say
   where a fix stands against a new change beside the route. A fix finishes
   something already noticed, and a new change opens an arc. One batch at a
   time bounds what it can take.
4. **A pool that is kept takes no new work of the city's, on every pool and not
   on Claude alone (the operator's).** On Claude the decision of 2026-11-22
   asks for it. On the others it protects the Gazette and the circle, which
   the operator has said can move to another model on a bad day. A city that
   prefers to spend a pool to the end sets its `keep` to nothing.
5. **No capacity is reserved for a session a person might open (the
   operator's).** A session that opens draws on what is kept, and always
   opens. Reserving for one that may never come idles capacity for a guess.
   Its cost is that a busy week can leave Claude with little for a long design
   session late in the window. Design work's present home in another
   subscription's app lowers that cost.
6. **A complex piece waits when no other family's pool is open (the
   operator's).** The alternative is to review complex work within one family
   on a tight day. The decision of 2026-12-13 relaxes the rule for routine
   work only.
7. **A part that names no weight is complex.** The careful reading is the
   default, and the plan's review sees the line.
8. **The start values**: `piece` 5; `keep` 5, 4, and 4; `least` 40. Claude's is
   the Mayor's and the liaison's measured share of a week, about a third.
   Gemini's is the Mayor's figure of 2026-12-14. Codex's is the low end of the
   Gazette's use as the Mayor noted it. `least` leaves the circle its five
   hours with a piece running. The Mayor revises them.
9. **Half an hour after a start, then the next reading.** It is the shortest
   time in which a session has begun to spend, and the hourly meter sets the
   rest.
10. **The offer's mail follows the quiet limit; stranded changes repeat every
    six hours; `nothing is ready` once a day.** The first two are the sweep's
    present values. The last was every six hours, and nothing about it changes
    within a day.
11. **The program offers and the Mayor starts.** Section 1.
12. **`policy take` is the Mayor's act and not the audit's own.** The reload
    can restart a standing session. The operator may prefer that it take a
    release by itself in a city whose Mayor is idle; nothing here prevents
    that later.
13. **A new release does not wait for a proving run.** The decision of
    2026-12-21 is to move as soon as a release is out, and a proving run alone
    in a rig delays that. Its cost is that the first build on a release may
    meet its faults.
14. **`external:` references and bead gates are not used** (section 2).
15. **The lane's batch size, five, and one batch at a time.** A batch is one
    session's work and one review.
16. **The lane keeps Docket's routine line in its charge, and builds no
    check.** The condition that would build it is stated in section 6.
17. **capacity-to-spend's headline is not taken.** It led with a figure of
    points to spend, and its review found seven blocking faults in the figure
    and its notices. The operator's intent of 2026-12-11, given after it, asks
    for an instruction. What is taken from it: the reserve that shrinks to the
    reset, the ends of past windows, and no word that reads as a reason to
    wait.
18. **A meter's figures stay on the card and out of this text**, but where an
    error or a count is the evidence for a choice.

## Non-goals

- A program that starts, slings, or routes by itself.
- A count of builds the machine may carry.
- The city's tick, its dispatch, and its orders' lateness (city-performance).
- How a build runs inside a part, and the stacked worktree (native-pipeline).
- Telling of unread mail and of single beads that wait on nothing
  (lost-wakeup-alarm); acknowledging a crossing (acknowledged-crossings).
- Reading the forges' issues. An issue from outside is taken up as the
  Radicle skill says.
- Retiring Docket's repository.
- The saved default models of the operator's own harness settings.
- Which model the Gazette or the crafting circle runs on.

## Constraints

- No new order, program, store, or standing session, and no more store reads
  in a run of the sweep. The controller is the city's narrow point.
- The Mayor and the liaison are never without a pool before a window's last
  night because of the city's own work.
- A person's session is never refused or delayed by a pool's state.
- No figure of a meter, store ID, or title enters a mail or a bead.
- The city's table is read by the installed program at every step of the
  delivery: a new key lands before its reader, and an old one goes after it.
- A table in either shape works until part 7.
- `capacity --json` keeps its keys for the pipeline, the machine, and what
  runs. The keys that go with the projection go in part 3, whose review
  searches for their readers.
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

The record lists its corrections to the catalogue: two.

## For the operator

Nothing waits on the operator. In the order they matter:

- **Docket** (Answered from silence, 1 and 2) was yours to bring back and to
  place. The design brings its work back without its program or a host.
- **Fixes before new changes beside the route** (3), **`keep` on every pool**
  (4), **no reserve for a session you might open** (5), and **complex work
  waiting for another family** (6) are the four trade-offs I answered for you.
- **A settled thing I believe should change: how much `accepted` may hold.**
  Your guidelines of 2026-11-16 ask for no routine backlog, and the stage
  holds 282. The lane will not empty it at the rate findings arrive.
  Recommendation: `accepted` holds at most ten findings for each repository,
  and the weekly review parks the rest. A parked finding is told the truth
  about, and a repeat brings it back. The cost is that some real, small faults
  are never fixed. The design works on the guideline as it stands.
- **The size of the plans.** If a pool ends its windows well short with
  nothing waiting, a proposal to take a smaller one will come to you
  (section 7).

## Unverified repository claims (for the plan)

- How a plan's header can carry `Queue: 1` through the planning skill and the
  plan's template, or a better mark for a plan that must state its waits.
- That `bd duplicate` leaves a link from which the number of duplicates of a
  finding can be read in the listing the card makes.
- That the listing the sweep reads carries each bead's metadata, which the
  wait's key needs, in both of its forms.
- That a soft reload after `policy take` restarts only sessions whose own model
  changed, and which those are.
- That `policy run` can start a print-mode turn on each harness on an
  identifier the table does not hold yet, and that each harness's record shows
  the context window that ran. The window was read from a run's own output on
  Claude Code on 2026-12-21.
- That every slug of `agy models` that the table would use can be placed in a
  line with a version.
- Every reader of `capacity --json`'s `burn` keys, of the card's text, and of
  the room cases' names, beyond this floor: `src/capacity/card.rs`,
  `src/capacity/assign.rs`, `src/wake.rs`, `src/packet/selector.rs`, the
  outcome's scopes, `tests/`, the Mayor's fragment, the help pages, and the
  reference.
- The next free ADR numbers in weforge-method and weforge-commons. 0050 is
  claimed in weforge-method by more than one change in flight.
- That no text of the private pack that holds the Mayor's charter names a hold
  or the Room line. The charter is private and was not read.

## Mid-session asks

None

## Left to the plan

- The names of the functions and the modules, and where the queue's function
  lives beside `src/capacity/pipeline.rs`.
- The card's exact layout and the `by` line of each piece.
- The JSON of `Next`, `Stranded`, `Pools`, and `--windows`.
- Whether the record of a hand's start moves out of `hands.json` for a table
  in the old shape, or that file is written in both.
- The number of days a change may stand at a merged part before its deploy
  counts as a piece, where deploys are batched.
- The probes for the live checks, and their removal.
