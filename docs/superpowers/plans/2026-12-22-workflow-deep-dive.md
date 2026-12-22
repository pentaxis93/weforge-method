# workflow-deep-dive: implementation plan

Date: 2026-12-22. Status: planned by the workflow-deep-dive hand, alone, on
Claude Opus 5.6, from the spec the liaison approved on 2026-12-22 (at
07159b31). Parts 1 and 2 are planned in full. Parts 3 to 10 have their place,
their waits, and their outcomes here, and are planned in full once part 1 is
live, since what it shows will change them. Slug: `workflow-deep-dive`. Home:
weforge-method, the WeForge pack.

> **For agentic workers:** Part 1 is a rig part, built by the dispatched path
> (`superpowers-build-from-convoy` over one convoy, slung by the Mayor). A
> task's bead carries only the text under its heading, since that is what
> `derive` puts in it, so each brief opens with a **Read first** line naming
> the sections of this plan and of the spec that it rests on. Read them, at
> the plan's and the spec's paths in weforge-method, before starting. Part 2
> is the city's, worked by a hand and the Mayor. Steps use checkbox (`- [ ]`)
> syntax.

**Goal:** the capacity card and the wake's sweep account for every open
change, state the next piece of work that can start, and show each stranded
change with what would mend it.

**Architecture:** one pure function, `queue::read` in a new module
`src/capacity/queue.rs`, takes the rows of the planning stores, the session
list, what earlier runs learned, and the clock, and returns the ready pieces
in order, the state of every change, and the findings. The card and the sweep
gather its input and print or mail its answer, and neither judges for itself.
The order between parts becomes a key of the wait record that `src/wait.rs`
owns, written by `gc weforge-method wait` and by `derive`.

**Tech Stack:** Rust 1.98.1 in the pack's crate, with tests in `tests/`; bd
1.3.2; Gas City 1.5.1; Markdown for the prompts, the help, and the records;
Nix flakes for `nix flake check` and the deploy.

**Spec:** `docs/superpowers/specs/2026-12-22-workflow-deep-dive-design.md`
(weforge-method), cited as "the spec", with its Design sections as "Design,
n".

## Global Constraints

Every brief's **Read first** line names these.

- **Building and checking.** The pack's crate is the repository's root. On
  Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/workflow-deep-dive/target`. Wrap every
  `nix build` and `nix flake check` in `flock
  /var/mnt/scratch/heavy-run.lock` with no timeout, one at a time, and read a
  run longer than a tool call's limit from a log it writes when detached. A
  task's own verification runs the tests it names, then `cargo clippy
  --all-targets -- -D warnings` and `cargo fmt --check`.
- **Nothing starts work.** No program here slings, charges, wakes, or closes.
  It offers, and the Mayor acts (ADRs 0026 and 0049).
- **No new order, program, store, session, or label.**
- **The sweep stays inside its time.** It adds no store listing. What it
  looks up beyond the listings it already makes is at most ten beads a run.
  `CORE` and `last_complete` keep their meaning.
- **Public text.** No mail, bead, patch, or commit message holds a store ID, a
  title, or a meter's figure. The card and `gc weforge-method lost` print no
  store ID but where `lost` already does. Commit subjects are one imperative
  sentence with no prefix and no attribution lines. No em dashes. Plain
  American English with the serial comma (weforge-commons ADR 0037).
- **What tests never freeze.** No test compares the wording of the card, a
  mail, a help text, or an instruction to a stored copy (the operator's
  standing decision of 2026-11-19). Tests check facts, order, keys, states,
  pointers that must be present, and what must be absent. The sweep's tests
  answer a send by its recipient and key with `*` for its words, as they do
  for `prompt` and `boot`.
- **Other text on the same files.** lost-wakeup-alarm's part 1 lands first and
  changes `src/wake.rs`, `tests/wake.rs`, the Mayor's fragment, and the hand's
  prompt. Find the named function or passage, and not a line number. Every
  existing assertion stays unless a brief names it.
- **Records.** An ADR takes the next free number in `docs/adr/` at the build,
  after `git fetch` and `rad sync --fetch`. Files under `docs/adr/`,
  `docs/evidence/`, and `docs/superpowers/` keep their words, apart from the
  amendment notes Task 1.10 names.
- **One chain, one commit.** Each task is blocked by the one before it alone,
  and ends with one commit.

## Review Focus

What no single task's tests exercise by themselves.

1. **Nothing passed over.** Every epic with no parent, not closed, at P0 to P3
   is either a change with a state or counted outside the loop, on the card
   (which lists closed beads) and in the sweep (which does not). Check the two
   against each other on one made-up city.
2. **Unknown is never met.** A lookup that failed, a scope that could not be
   read, and a build whose change is not known each keep a piece from being
   offered. None of them may end as "ready" or as "merged".
3. **A build at its last step.** Its tasks and its convoy are closed while its
   root is still open and publishing. The part must read as worked, and not as
   one to settle.
4. **The suspended hand.** It must be told of exactly once by one case:
   waiting, waited out, or gone.
5. **The old state file.** The first run after the deploy reads a state file
   that holds the room cases' keys and none of the new ones.

## Decisions this plan makes

### The claims settled

Read on 2026-12-22 against the live city (its seven scopes, by the card's and
the sweep's own forms of listing), and weforge-method at 5ed9f3c3.

| The spec's claim | What was found | What the plan does |
| --- | --- | --- |
| The listings carry each bead's metadata | They do, both `bd list --all --brief` (the card's) and `bd list --status …` (the sweep's), with labels, dependencies, `due_at`, and `parent`. | Both keys are read from the rows. |
| Every close of a part writes `weforge.close.merged_commit` | It does not. Of the closed parts that carry a plan's number, about two in three hold only the close reason `Merged as <commit>`, which a build's close writes when it closes the part at once. A part a hand worked was often closed with a reason in free words. | A bead is merged when it holds the key, or is closed with a reason that opens with `Merged as `. That is the test the close's sweep already makes (`src/close/sweep.rs`). The Mayor's fragment says that a hand's part is closed in that form (Task 1.9). |
| The readers of the hold | `src/capacity/pipeline.rs` (`Reason::Held`, `Owner`), `src/capacity/card.rs`, `src/wake.rs`, the Mayor's fragment, `commands/strategy/help.md`, the ledger's row, ADR 0026, and the tests `capacity_pipeline`, `capacity_card`, `wake`, and `fragment`. No open bead carries one. | All are changed in Tasks 1.6, 1.9, and 1.10. |
| The readers of the room cases' names | `src/wake.rs` (`CASES`, `Room`), `tests/wake.rs`, `tests/watchdog.rs` (a made-up skip count), the order's comment, `docs/reference.md`, `docs/roadmap.md`, the ledger, and ADR 0024. The outcome's scopes are the names in `CASES` and no reader depends on one of them. | Tasks 1.6, 1.9, and 1.10. |
| No text of the private pack that holds the Mayor's charter names a hold or the Room line | A search of its pack and operations found no mention that this change makes false. | Nothing. |
| The next free ADR number | 0050 is claimed by design-desk, and lost-wakeup-alarm takes one. | Taken at the build. |

The claims about gauges, print-mode turns, the audit's time, and the host's
memory belong to parts 3 and 5, and are settled in their plans.

### Where the live stores correct the spec

Each is a matter of how, found by running the rules over the live stores. A
trial of the rules for changes, pieces, and findings, as they stand below, was
run on 2026-12-22 over the stores as they were then. It sorted all 72 open
epics at P0 to P3: 53 changes and 19 outside the loop, with none passed over.
Read as the card reads (closed beads listed) and as the sweep reads (none
listed, and 27 lookups answered), it gave the same states, pieces, and
findings. No bead carried an order yet, so 22 changes had that finding.

1. **A plan's merge is not a piece.** The spec has it ready when "the plan's
   review has passed and its hand's proposal is open". No store records either
   for a proposal the factory itself may merge. `weforge.wait.proposal` is
   written only where the merge is its owner's. So the plan's phase reads as
   worked while its hand lives. What the store does record is offered: a plan
   whose owner's merge has been read is a piece to settle, by making its
   parts' beads and closing its phase.
2. **A build phase that never started is a piece.** A small change can have a
   build phase and no part, worked by a hand on the phase's own bead. The spec
   would show it as stranded from the day it is made. Where the phase is still
   `open`, it is ready: charge a hand on it, or make the parts its plan names.
   Where it is in progress with nobody on it and no open part, it is stranded
   as the spec has it.
3. **A part whose tasks are all closed, with no merge on record, is a piece to
   settle.** The spec settles only a part whose merge is recorded.
4. **A finding is shown whatever the change's state.** A part with no recorded
   order must show while a sibling is being built, or part 2 could not see it.
   So the findings about records (a missing label, an unrecorded order, a wait
   that names the wrong bead) stand by themselves, and a change's *state* is
   stranded only where nothing of it is worked, ready, waiting, parked, or
   with a person.
5. **An edge does not record a part's order.** An entry of
   `weforge.wait.for`, or the word `none`, does. A blocking edge can stand for
   one of several waits, and when it is met it leaves no sign that the rest
   were read. So `wait --for` writes the key on every use, as `none` where the
   edges say it all.
6. **A change does not wait for itself.** The spec's `waits` holds where
   everything left waits on an open bead. In the loop every later phase waits
   on the one before it, by an edge, so a change with nothing moving would
   always read as waiting. Only a wait for something outside the change
   counts. In the trial, without this rule, changes with nothing recorded and
   nothing moving read as waiting, and so did two whose brainstorm waits for a
   person.
7. **The start doors come with part 3**, as the spec's list of parts has it.

### The wait record

- **The key.** `weforge.wait.for` is `none`, or entries separated by single
  spaces: `<bead>:merged` or `<bead>:closed`.
- **The command.** `gc weforge-method wait <bead> --for <bead>:<merged|closed>
  [--for …] [--city <path>]`, or `--for-none`. It states the whole order: the
  key is replaced and not added to, which is how a wrong entry is mended. This
  differs from the record's other sets, which only grow. It removes no
  blocking edge.
- **Closed, in one scope.** For an entry `<bead>:closed` whose bead is in the
  scope of the bead that waits, it adds the store's own edge (`bd dep add`)
  where it is missing, and writes no entry.
- **Refusals, before any write.** A malformed entry, a bead that names itself,
  a bead no scope holds, and an entry that closes a circle. The circle is
  sought by following the entries and the unmet `blocks` edges from each named
  bead, and a chain it cannot read to its end is a failure, not a pass.
- **Which scope.** A bead's scope is read from its ID's prefix by
  `workflow::rig_of`, over the city's rig list. The city is `--city`, or
  `GC_CITY`.

### The queue's rules

`queue::read` works in this order. "Open" is any status but closed.

**The beads of a change.**

- A **change** is an epic of the city's scope with no parent, open, at P0 to
  P3, that has a phase bead or has had one. A **phase bead** is a child that
  has a `phase:` label, or a task with no `member:` or `deploy` label whose
  title opens with `Brainstorm: `, `Plan: `, `Build: `, or `Deploy: `. Every
  other such epic is **outside** the loop and is only counted.
- Its **slug** is the epic's one label without a colon. Without exactly one,
  the change has the finding `slug-label`, and only its city beads are read.
- Its beads are the epic's descendants in the city's scope, and in a rig's
  scope the beads that carry the slug and their descendants.
- A **finding of the fix lane** (a bead with `weforge.stage`, or labelled
  `finding`) is not a bead of the change.
- A **deploy task** is one labelled `deploy`.
- A **part** is a topmost bead of the change that is no phase and no deploy
  task, and carries a `member:` label or, in the city's scope, has children.
  It need not be an epic.
- Whatever is left is **loose**. Loose work counts when it is claimed or
  waits, and is never a piece.

**Who works.**

- A bead is **claimed** when it is in progress with an assignee, or is
  assigned to a hand's alias (`charge::is_hand_alias`). A hand's claim is
  **live** while its session is listed and is neither stopped nor missing (the
  sweep's `session_phase`), or while the bead changed less than the quiet
  limit ago, so that a hand being started is not read as absent. Where the
  sessions could not be read, a claim is taken as live.
- A **build** runs in a rig while a workflow root with `gc.input_convoy_id`
  whose convoy has `gc.plan.kind` `convoy` is open there. Its part is the
  parent of the tasks its convoy tracks. Where the convoy is not in the rows,
  the root's change is looked up once. Until it is known, no part of that rig
  is offered.

**What a bead waits for**, the first that holds:

1. a `blocks` edge to a bead that is open;
2. the wait record: a proposal with no merge read, or a hand's wait on its
   owner or the liaison (`weforge.wait.on`, once design-desk adds it);
3. an entry of `weforge.wait.for` that is not met. An entry is met by the
   merge, or the close, that it names. It is **broken** where its bead closed
   with no merge or no scope holds it, and unknown where it has not been read;
4. a due date ahead, on an open or blocked bead; a defer date ahead, on a
   deferred one.

A bare `blocked` status, or a deferral with no date, names no wait. Such a
bead is not ready and not waiting. `gc weforge-method lost` lists it.

**The pieces.** A start (the first four rows after the expedite) also needs
the epic itself to wait for nothing. "Free" means open, with no assignee, and
waiting for nothing.

| Kind | Ready when |
| --- | --- |
| `expedite` | a bead of any scope with `weforge.stage` `expedite` is free |
| `plan` | the plan's phase is free and no brainstorm's phase is open |
| `build` | a part is free, its order is recorded and met, no claim beneath it is live, no brainstorm's or plan's phase is open, the build's phase is not blocked or waiting, it is not merged, a derived convoy tracks its tasks, one of its open tasks that is no deploy task is free, and no build runs in its rig |
| `hand-part` | the same for a part that no derived convoy tracks, whatever runs in the rig; one with no task at all is ready too |
| `phase` | the build's phase is free, no brainstorm's or plan's phase is open, and the change has no open part |
| `settle` | a part is merged, or all its tasks are closed, with no build of it running and no live claim beneath it, and it has no open task or has one that is no deploy task and is free; or a plan's phase holds `weforge.wait.merged` |
| `deploy` | a deploy task is free and what it delivers has merged: its part is merged; or its part has no derived convoy, is free, and has its order recorded and met; or it belongs to no part and every open part of the change is merged. Or the deploy's phase is free and the change has no other open phase, part, or deploy task |
| `wake` | a suspended hand's named wait is met (below) |
| `fixes` | the fix lane (below) |

A deploy is offered as soon as what it delivers has merged. The Mayor often
batches deliveries, and placing one means recording the delivery it rides,
with an edge, `wait --for`, or a due date. It then waits, and no figure for
how long a batch may take is needed.

**The order.** By class, then priority, then the time ready, then the slug and
the part's number.

1. Every piece of a change at P0, and each expedite finding.
2. Changes at P1 in motion, then changes at P1 queued.
3. Changes at P2 and P3 in motion.
4. The fix batch.
5. Changes at P2 and P3 queued.

A change is in motion where its build's phase is in progress, or no
brainstorm's, plan's, or build's phase of it is open. A `wake` goes to the
head of its change's class.

**The state of a change**, the first that holds: `worked` (a live claim or a
running build), `ready` (a piece), `parked` (a step of its build is blocked),
`waits` (something of it waits for a thing outside the change that the store
can check: a bead that is not the change's own, an owner's merge or word, a
date, or a running build in its rig), `person` (its brainstorm's phase is open), and
otherwise `stranded`. The spec's table names stranded first. Read last it is
the same set, since it is defined as none of the others.

**The findings.**

| Class | When | Shown |
| --- | --- | --- |
| `phase-label` | an open phase bead has no `phase:` label | always |
| `slug-label` | the epic has no plain label, or more than one | always |
| `order` | an open part that is not merged has no `weforge.wait.for`, and no brainstorm's or plan's phase is open | always |
| `wait-broken` | an entry is broken | always |
| `no-part` | the build's phase is in progress and no part is open | as the reason a change is stranded |
| `phases-closed` | no phase is open | the same |
| `deferred` | the epic is deferred with no defer date | the same |
| `idle` | anything else | the same |

A stranded change takes the first of the last four that holds, and only where
it has none of the first four, whose remedy comes before it.

A lone part with no plan's number and no other open part beside it has no
order to record, and is taken as recorded.

**The fix lane.** The findings are the beads of any scope with `weforge.stage`
`accepted` that are free. A finding's repository is its rig's name, or, in the
city's scope, what its one `member:` or `fixes:` label names. One with neither,
or with two that differ, is counted as unplaced. A batch is running while an
open bead's title opens with `Fix batch: `. Where none is, the piece is the
repository whose oldest finding was created first, with up to five of them,
the oldest first.

**The suspended hand.** A hand's bead **names a wait** where it holds a
`blocks` edge made after the bead's `started_at`, an entry of
`weforge.wait.for`, `weforge.wait.on`, or a due date. (Every plan's phase has
an edge to the brainstorm before it, which is no wait of the hand's.) For a
claimed bead whose hand's session is `suspended`:

- a named wait that is not met: the hand waits, and no case tells of it;
- a named wait that is met: the case `hand-waited` tells the Mayor, and the
  queue holds the piece `wake`. A due date that has passed is left to the
  `dated` case;
- no named wait: the hand is gone, as today.

**What the program remembers.** The sweep's state gains two fields: `ready`,
each piece's key with the time the sweep first found it, dropped when the
piece is ready no more; and `known`, what lookups have answered. A piece's key
is its kind and its bead's ID, and stays in the state file. The card reads
`ready` from that file, writes nothing, and orders by the bead's creation
where it holds no time.

**Lookups.** The sweep lists no closed bead, so `queue::read` returns what it
could not tell. The sweep looks up at most ten a run, those never asked first,
then those asked longest ago, and feeds the answers to the next reading. An
answer of closed is kept until nothing names the bead. An epic found to have
had a phase is kept as a change for good, and one that has not is asked again
after a day. A bead that could not be read is asked again after an hour.

### The card's blocks

At the head of the program's output, above `Queues`:

- `Next`: `start` with the slug, the part, the repository, and the kind of the
  first piece; `by`, the command; `then`, the next two pieces and how many
  more. Or `nothing is ready`. It names no pool: until part 3 the Mayor chooses
  the pool from the burn lines, and writes the Room line.
- `Overdue`: each piece ready for a day or more, the longest first, up to
  five, with its day and how many changes wait on its change's epic.
- `Stranded`: one entry for each change and class, with `fix`, its remedy. The
  parts of one class share an entry. An epic with no readable slug is named by
  its title, on the card alone.
- One line of counts: changes by state, epics outside the loop, and findings
  with no repository that can be told.

The command of each kind. A line that needs a store ID gives the command that
prints it.

| Kind | `by` |
| --- | --- |
| `expedite` | `gc --city <city> bd [--rig <rig>] list --metadata-field weforge.stage=expedite`, then charge a hand |
| `plan` | `gc --city <city> bd list --label <slug> --label phase:plan`, then charge a hand |
| `build` | `gc weforge-method derive <the plan> --part <n> --dry-run`, which prints the convoy and its variables, then the sling. In a table of kinds, `gc weforge-method route assign <part>` comes first |
| `hand-part` | `gc --city <city> bd [--rig <rig>] list --label <slug> --label member:<repository>`, then charge a hand |
| `phase` | `gc --city <city> bd list --label <slug> --label phase:build`, then charge a hand on it or make the parts its plan names |
| `settle` | the listing of the part, then close it as `Merged as <commit>`, or place its open task |
| `deploy` | `gc --city <city> bd [--rig <rig>] list --label <slug> --label deploy`, then place it with the next delivery |
| `wake` | `gc --city <city> session wake <alias>` |
| `fixes` | `gc --city <city> bd [--rig <rig>] list --metadata-field weforge.stage=accepted --sort created`, then charge a hand with the batch |

### The mails

The case `next` takes the place of `room` as the last of `CASES`, with
`room`'s thirty seconds. Every mail is one condition under a fixed identity.

| Mail | To | Holds while | Repeats |
| --- | --- | --- | --- |
| `next-offer` | the Mayor | a piece is ready, and the queue has held one for longer than the quiet limit | as ADR 0049: when its mail has been read and closed |
| `next-overdue` | the Mayor | a piece has been ready for a day | once a day |
| `next-empty` | the liaison | no piece is ready | once a day |
| `open-waits` (lost-wakeup-alarm's) | the Mayor | a bead waits on nothing, or a change has a finding | every six hours |

The offer's wait is the age of the longest standing piece, so a new head starts
no new wait. The program forgets a send's time after six hours today
(`last_sent` in `Wake::sweep`), which becomes a day.

### The seam with the changes in flight

- **lost-wakeup-alarm** goes first. It owns `gc weforge-method lost`, the case
  `open-waits`, and one read of open and deferred beads that keeps the deferred
  rows apart. Task 1.8 adds this change's findings to its listing and its
  mail, so that one listing holds what waits on nothing. If the Mayor slings
  this part first, Task 1.8 becomes that change's, Task 1.6 sends the findings
  under the key of `open-waits`, and Task 1.6 makes the read of deferred beads.
- **design-desk.** Its part 1 changes the notice of design room, which goes
  with Task 1.6. If this part lands first, the Mayor strikes that item from
  its Task 1.2. Its `weforge.wait.on` is read here as a wait by the raw key's
  presence until its record has a parser, and by that parser afterwards.
- **model-policy.** Its part 7 edits the fragment's `### Capacity`. Whichever
  lands second applies its change to the text it finds.

## File structure

| File | Its responsibility |
| --- | --- |
| `src/wait.rs` | the key `weforge.wait.for`: parsing, writing, and `--for` |
| `src/derive.rs` | a part's two lines, checked and written |
| `src/capacity/queue.rs` (new) | the rules above, pure: no file, no process, no clock |
| `src/capacity/card.rs` | gathers the queue's input for the card, prints its blocks, and gives its JSON |
| `src/capacity/pipeline.rs` | loses the hold and the old fix batches |
| `src/wake.rs` | the case `next`, the lookups, the suspended hand, and the mail of findings |
| `tests/capacity_queue.rs` (new) | the rules, a table of cases for each |

## Parts, in order

| Part | Where | Worked by | Waits on |
| --- | --- | --- | --- |
| 1. The queue | weforge-method (rig) | the dispatched path, one convoy | lost-wakeup-alarm's Part 1 merged |
| 2. The queue made true | the city and Babbie | a deploy hand, a hand, and the Mayor | Part 1 merged |
| 3. The pools | weforge-method (rig) | the dispatched path | Part 1 merged; model-policy's Part 7 merged |
| 4. The figures | the city | the Mayor and a hand | Part 3 merged |
| 5. The lines | weforge-method (rig) | the dispatched path | Part 3 merged; model-policy's Part 6 in force |
| 6. The table names lines | the city | a hand | Part 5 delivered |
| 7. The old shape removed | weforge-method (rig) | the dispatched path | Part 6 delivered; factory-definition's Part 4 merged |
| 8. The records | weforge-commons (rig) | a hand of its rig | Part 3 merged |
| 9. Docket's README | weforge-docket | a hand | the operator's word on Docket, with no deadline |
| 10. Docket's reserved host released | the host's configuration | its rig's hand | Part 9 closed |

Part 1 needs nothing of lost-wakeup-alarm to be of use. It waits because both
change the same files, a rig runs one build at a time, and the Mayor has set
that order. "Delivered" is the close of the deploy task of that part.

### Part 1: weforge-method, the queue as an audit and a notifier

**Waits on:** lost-wakeup-alarm Part 1 merged
**Weight:** complex

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method`. Built by the dispatched path: one
convoy over Tasks 1.1 to 1.10 in that order. The part makes the card and the
wake's sweep read every open change, state the next piece of work, and show
what is stranded with its remedy. It gives the order between parts a record,
and removes the hold and the notices of room. It changes `src/`, so its
programs reach the city by Part 2's deploy, and `agents/`, so its merge opens
a `route-audit` task. It stands alone: from the day it lands the card tells of
every open change, while the Mayor still chooses the pool from the burn lines
and writes the Room line. The part is done when its ten tasks are on `main`
and `nix flake check` passes there.

**Requirements**

1. A bead's wait record can say which other beads it waits for, in any scope,
   by their merge or their close, and that it waits for none. The command that
   writes it refuses a bead it cannot find and a circle.
2. `derive` reads a part's **Waits on:** and **Weight:** lines, checks both
   before it makes anything, writes them on the part's bead, and mends what an
   earlier run left half written.
3. One pure function gives the ready pieces of work in the queue's order, by
   the plan's rules.
4. The same function gives every epic of the city at P0 to P3 a state or
   counts it outside the loop, and names each finding with its class.
5. The card opens with the next piece and its command, what is overdue, and
   what is stranded with its remedy, in text and in JSON.
6. The sweep's case `next` offers the next piece, tells of overdue work, and
   tells the liaison when nothing is ready. The room cases and the hold are
   gone from the program.
7. A suspended hand whose bead names an unmet wait is told of by no case, and
   the Mayor is told once when that wait is met.
8. One listing and one mail hold the beads that wait on nothing and the
   changes with a finding.
9. The Mayor's fragment, the hand's prompt, and the pack's documents say what
   is now true, and none of them tells anyone to hold work.
10. An ADR records the queue, and the ledger and the amended ADRs follow.

#### Task 1.1: the order between beads in the wait record

**Covers:** 1

**Files:**
- Modify: `src/wait.rs`, `src/bin/wait.rs`, `commands/wait/help.md`,
  `tests/wait.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The claims
settled" and "The wait record"; the spec's Design 2, "The order between parts
is recorded".

In `src/wait.rs`:

```rust
pub const FOR: &str = "weforge.wait.for";

/// What of another bead ends a wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Until { Merged, Closed }

/// One bead a bead waits for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry { pub bead: String, pub until: Until }

/// `None` where no order is recorded. `Some` of no entries is `none`.
pub fn waits_for(bead: &Value) -> Result<Option<Vec<Entry>>, String>;

/// Whether a bead's work is merged: the key a close writes, or a close whose
/// reason opens with `Merged as `.
pub fn is_merged(bead: &Value) -> bool;
```

`Record` gains `pub waits_for: Option<Vec<Entry>>`, read through the same
function, and a value that does not fit its layout is reported as the module's
other keys are. `waits_for` returns the error, so that a reader can tell a
malformed order from an absent one. `src/close/sweep.rs` uses `is_merged` in
place of its own test.

`gc weforge-method wait <bead>` takes exactly one of three forms, and clap
refuses a mix with exit 2: `--proposal` with `--head`, as today; one or more
`--for <bead>:<merged|closed>`; or `--for-none`. The new forms work by the
rules of "The wait record". They print `recorded: weforge.wait.for` when they
write the key, `linked: <bead>` for each edge added, and `level: <bead>` when
nothing changed. A refusal names what is wrong and writes nothing. The
module's opening comment says that this key is replaced whole, and why.
`commands/wait/help.md` gains the section "What a bead waits for", with the
forms, what satisfies each, the refusals, and who runs it: `derive`, the Mayor
for a part whose plan does not say, and a hand that sets its bead aside for
another bead.

Tests in `tests/wait.rs`, by its test double:

- entries of both kinds across two scopes are written as one value, in the
  order given, and no other key changes;
- `closed` within the bead's own scope adds the edge and writes `none`; with a
  second entry in another scope the key holds only that one; an edge that is
  there is not added again;
- `--for-none` writes `none`; a second run of each form prints `level:`;
- a second `--for` replaces the first run's entries;
- refused with exit 2 and no write: a malformed entry, the bead itself, a bead
  the store does not return, a prefix no scope has, a circle of two and one of
  three across scopes, a circle that runs through a blocking edge, and a mix
  of the forms;
- a bead on the chain that cannot be read exits 1 and writes nothing.

Unit tests beside the parser: `none`, one entry, two, a repeated entry, an
empty value, a missing suffix, an unknown suffix; and `is_merged` for the key,
the reason, a close with other words, and an open bead with neither.

Verify: `cargo test --test wait --test close_sweep` and `cargo test --lib
wait`, then clippy and fmt.

Commit: `Record on a bead which other beads it waits for, by their merge or their close`.

- [ ] **Step 1: the failing tests**, and see them fail for the missing form.
- [ ] **Step 2: the parser, `is_merged`, and its use in the close's sweep.**
- [ ] **Step 3: the two forms, the scope of each bead, the edge, and the
  circle.**
- [ ] **Step 4: the help**; expected: the tests pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.2: a plan's order and weight reach the part's bead

**Covers:** 2

**Files:**
- Modify: `src/derive.rs`, `commands/derive/help.md`, `tests/derive.rs`
- Create: `tests/fixtures/derive/ordered-plan.md`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The wait
record"; the spec's Design 2, "A plan's order reaches the store when its parts
are made".

A part may carry two lines between its heading and `**Requirements**`:

```text
**Waits on:** Part 2 merged, Part 3 closed
**Weight:** routine
```

`Part` gains:

```rust
/// `None` where the plan has no such line; empty where it says `nothing`.
pub waits_on: Option<Vec<PartWait>>,
pub weight: Option<Weight>,

pub struct PartWait {
    /// The change whose part it is, where it is not this plan's.
    pub slug: Option<String>,
    pub part: u32,
    pub until: crate::wait::Until,
}
pub enum Weight { Routine, Complex }
```

`read_part` reads them outside fenced code. The value of **Waits on:** is
`nothing`, or items separated by commas, each `Part <n> merged` or `Part <n>
closed`, with another change's slug before `Part` where the part is not this
plan's. It may run on to the next lines, up to a blank line or a line that
opens with `**`. Refused with a `FormError`: any other wording, a repeated
line, an empty value, a repeated item, and a part of this plan that waits on
itself. Both lines stay in the part's prose, as today.

`derive` resolves each item to a bead before it makes anything: the one part
with that slug and `weforge.plan.part`, in any scope, closed ones included. In
the city's scope a part is a child of the change's epic. No match is refused,
naming the part to make first, and so are several. It then checks the entries
as `wait --for` does, by the same function.

- **A new part** is created with `weforge.wait.for` and `weforge.plan.weight`
  in the metadata of the one `create` call. For a wait on a close in its own
  scope it adds the edge afterwards.
- **A part that exists** gets a key it does not have, and an edge that is
  missing. A key that holds another value than the plan's is left, since the
  Mayor may have mended it, and `left: part <n> <key>` says so.
- **A part whose plan has neither line** is derived as today, with no key.
- **`--dry-run`** resolves and checks, prints `would record: <key>` and `would
  link: <bead>`, and writes nothing. A part of this same plan that has no bead
  yet is no refusal in a dry run. It prints `waits on: part <n>, not made yet`,
  so that a plan can be checked whole before any part of it exists.

The help gains the two lines under `--part`, the new output lines, and the
order in which to derive a plan's parts.

Tests in `tests/derive.rs`, by its double: both lines read, and the metadata
in the one `create`; `nothing` gives `none`; a wait on a part of another scope
and on another change's part; the edge for a close in the same scope; an
absent predecessor refused in a real run before any write, and named in a dry
run; a second run after a failure between the create and the edge adds the
edge alone; a differing key left and said; a plan with neither line makes
exactly the calls it makes today; each refusal of the form; the lines inside a
code fence not read; `Part 1` of this plan read by `read_part`.

Verify: `cargo test --test derive`, then clippy and fmt.

Commit: `Write a plan's order and weight on each part that derive makes`.

- [ ] **Step 1: the fixture and the failing tests.**
- [ ] **Step 2: the two lines in `read_part`.**
- [ ] **Step 3: the resolving, the checks, and the writes.**
- [ ] **Step 4: the dry run and the help**; expected: the tests pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.3: the pieces of work, in the queue's order

**Covers:** 3

**Files:**
- Create: `src/capacity/queue.rs`, `tests/capacity_queue.rs`
- Modify: `src/capacity.rs`, `src/capacity/pipeline.rs`

**Brief:**

**Read first:** this plan's Global Constraints, its Decisions "Where the live
stores correct the spec" and "The queue's rules", and its File structure; the
spec's Design 2, "A piece of work" and "The order of the pieces", and Design
6.

The module holds the rules and nothing else. It reads no file, runs no
process, and asks no clock (library record, 1):

```rust
/// What the queue is read from.
pub struct Facts<'a> {
    /// Open and deferred beads at the least. Closed ones where `closed` says.
    pub stores: &'a Stores,
    /// Whether the stores list closed beads too, so that a missing ID is a
    /// bead no scope holds and not one that may be closed.
    pub closed: bool,
    /// The scopes that could not be read, as `pipeline::read` names them.
    pub unreadable: &'a [String],
    /// `gc session list`'s rows, where they were read.
    pub sessions: Option<&'a [Value]>,
    pub known: &'a Known,
    pub since: &'a BTreeMap<String, Utc>,
    pub quiet: u64,
    pub now: Utc,
}

/// What lookups have answered, kept by the sweep across runs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Known {
    /// A closed bead a wait names, and whether it merged.
    pub closed: BTreeMap<String, bool>,
    /// The epics that have had a phase bead.
    pub changes: BTreeSet<String>,
    /// The change of a build's root whose convoy is not listed.
    pub roots: BTreeMap<String, String>,
    /// When a question that has no lasting answer was last asked.
    pub asked: BTreeMap<String, String>,
}

pub struct Queue {
    pub pieces: Vec<Piece>,
    pub changes: Vec<Change>,
    pub findings: Vec<Finding>,
    pub outside: usize,
    pub unplaced: usize,
    pub asks: Vec<Ask>,
}

pub struct Piece {
    pub key: String,
    pub kind: Kind,
    pub slug: Option<String>,
    /// The part's number in its plan, where it has one.
    pub part: Option<String>,
    /// The rig that holds the bead, `None` for the city's scope.
    pub rig: Option<String>,
    pub repository: Option<String>,
    /// The hand to wake, for `Kind::Wake`.
    pub alias: Option<String>,
    pub priority: u64,
    pub class: u8,
    pub since: Option<Utc>,
    /// How many changes' epics are blocked by this piece's.
    pub holds: usize,
}

pub enum Ask { Bead(String), Epic(String), Root(String) }

pub fn read(facts: &Facts) -> Queue;
```

`Kind` has the nine kinds of the plan's table, and `Kind::name` gives each its
word there. In this task `changes` and `findings` are left empty and `outside`
is zero; Task 1.4 fills them. `pipeline.rs` keeps its relationships
(`Scope`, `labels`, `parent`, `text`, `has_label`, `member`), and makes them
`pub(super)` for this module rather than having them written twice. Its
readers' results do not change.

Write one function for each question of the rules, so that Task 1.4 and the
sweep can use them: whose claim is live, which parts a build works, what a
bead waits for, and whether a wait is met, broken, or unknown.

Tests in `tests/capacity_queue.rs` call `queue::read` with made-up rows. Give
the file a small builder for a change with its phases, a part with tasks, a
convoy with its root, and a session, and write the cases as tables: the facts,
and the pieces expected, by kind, slug, and part. The cases:

- each kind at the edge of its readiness, one condition off at a time, for
  every condition its row in the plan's table names;
- a wait of each form met, unmet, and unknown; one that names a bead that
  closed with no merge; a deferred bead named; an ID missing where `closed` is
  true and where it is false, the second giving an `Ask::Bead`;
- a part merged by the key, and by the close's reason, frees what waits for
  its merge while its deploy task is open;
- a rig with a running build offers no other part of it, and offers a hand's;
- a build at its last step: its tasks and convoy closed and its root open. The
  part is no piece, with the convoy listed as closed and with it absent, the
  second giving an `Ask::Root` and no piece in that rig until it is answered;
- a deploy task in the chain of a part whose build is at its last step is not
  offered before the merge; the first task of a delivery's own part, in the
  city's scope, is offered once that part's order is met;
- a part whose open tasks all wait is not offered;
- a suspended hand whose named wait is met, unmet, a passed due date, and
  none; an edge older than the claim is no named wait;
- a live, an asleep, a starting, a suspended, and an absent session; no session
  list at all;
- the classes' order, priority and age within one, `wake` at the head of its
  class, and a change of the same class with no time recorded, by creation;
- the fix lane: five at most, the oldest first, the repository with the oldest
  finding; a claimed, a waiting, and a blocked finding left out; a finding of
  the city's scope placed by `member:`, by `fixes:`, by both alike, and by
  neither; no batch while a bead titled `Fix batch: ` is open, and one again
  when it is closed;
- a scope that could not be read: nothing that rests on it is offered;
- two pieces of one change at once.

Verify: `cargo test --test capacity_queue --test capacity_pipeline`, then
clippy and fmt.

Commit: `Read the pieces of work that can start from the planning stores, in order`.

- [ ] **Step 1: the module's types with a `read` that returns nothing, the
  test file's builder, and the failing cases.**
- [ ] **Step 2: the beads of a change, claims, builds, and waits.**
- [ ] **Step 3: the kinds, one at a time, each to its cases passing.**
- [ ] **Step 4: the order and the fix lane**; expected: every case passes.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.4: every open epic accounted for, and what is stranded

**Covers:** 4

**Files:**
- Modify: `src/capacity/queue.rs`, `tests/capacity_queue.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "Where the
live stores correct the spec" and "The queue's rules", its two last tables
above all; the spec's Design 2, "No open change is passed over" and "Where a
change stands".

```rust
pub struct Change { pub slug: Option<String>, pub title: String, pub priority: u64, pub state: State }

pub enum State { Worked, Ready, Parked, Waits, Person, Stranded }

pub struct Finding {
    pub class: Class,
    pub slug: Option<String>,
    /// The epic's title, for the card alone, where the slug cannot be read.
    pub title: String,
    /// Each part it concerns: its number where it has one, and its repository.
    pub parts: Vec<(Option<String>, Option<String>)>,
}

pub enum Class { PhaseLabel, SlugLabel, Order, WaitBroken, NoPart, PhasesClosed, Deferred, Idle }

impl Class {
    /// The class's word, as `lost` and the JSON give it.
    pub fn name(self) -> &'static str;
    /// What would mend it, naming no store ID.
    pub fn remedy(self) -> &'static str;
}
```

`read` fills `changes`, `findings`, and `outside`. Findings are ordered by
the change's priority, then its slug, then the class, and the parts of one
change and class share one finding. The remedies are the spec's table, with
these: `no-part` says to close the phase on its merges, or make the parts the
plan names; `idle` says to start its next piece, or record what it waits for.

An epic with no open phase bead that is neither in `known.changes` nor shown
by a closed row to have had one gives an `Ask::Epic` where `closed` is false,
and is counted in neither place until it is answered.

Tests, as tables beside Task 1.3's:

- every shape of open epic: each phase as the first open one, open and in
  progress, alone and with others; a phase name the loop does not use; two
  plans; all phases closed, with a dated check, with a loose task that has no
  date, and with nothing; no phase at all; a title in place of a label; an
  epic of each open status; P4 left out; a child epic left out;
- the invariant, over every table of the file: each epic at P0 to P3 with no
  parent is one `Change`, or is counted in `outside`, or has an `Ask::Epic`,
  and exactly one of them;
- the same city read with `closed` true, and read with its closed rows taken
  away and its asks answered, gives the same pieces, states, and findings;
- each state alone, and each pair of states in the order given, so that a
  change with one piece worked and another ready is `worked` and still offers
  the piece;
- a change whose later phases wait on its own earlier one, with nothing worked
  and nothing ready, is stranded and not waiting; with an edge to another
  change's bead it waits;
- each class of finding with the row that makes it and the row that mends it;
  those of records shown while the change is worked, the other four only where
  it is stranded with none of the first; a lone part with no number has no `order` finding;
- a change ready for days while three others wait for its epic, whose build's
  phase bead has no label: it is offered, with `holds` of three, and has the
  finding. This is what the card hid until 2026-12-22;
- a change whose every phase is closed is `phases-closed` and not outside.

Verify: `cargo test --test capacity_queue`, then clippy and fmt.

Commit: `Give every open change a state, and name what strands it`.

- [ ] **Step 1: the failing tables and the invariant.**
- [ ] **Step 2: the epics sorted, with their asks.**
- [ ] **Step 3: the states, then the findings**; expected: every case passes.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.5: the card opens with the next piece

**Covers:** 5

**Files:**
- Modify: `src/capacity/card.rs`, `src/wake.rs`, `commands/capacity/help.md`,
  `tests/capacity_card.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The card's
blocks" and "What the program remembers"; the spec's Design 1.

`Card` gains `queue: Queue` and the city's path for its commands. `print_card`
reads the sessions (`gc session list --json`) on a thread of its own beside
the meters, under the same bound, so that the card waits no longer than it
does. Where they cannot be read, `sessions` is named as `unreadable:` and the
queue is read without them. `wake` gives the card one read-only function, which
returns nothing for a missing or malformed file:

```rust
/// When the sweep first found each ready piece, by its key.
pub fn ready_since(city: &Path) -> BTreeMap<String, Utc>;
```

The card passes `closed: true` and an empty `Known`, and prints the four
blocks above `Queues`, then all it prints today. Columns wrap no line of their
own. `text` prints no store ID, which the existing test of that holds.

`--json` gains one key, `queue`, and changes no other:

- `next`: `null`, or `kind`, `slug`, `part`, `repository`, `priority`,
  `since`, and `by` (an array of lines);
- `ready`: the pieces in order, each as `next` without `by`;
- `overdue`: those ready for a day, with `holds`;
- `stranded`: `class`, `slug`, `parts`, and `fix`;
- `changes`: `slug`, `priority`, and `state`, for every change;
- `outside` and `unplaced`: counts.

A change with no readable slug has a null `slug` in the JSON and its title on
the printed card alone.

`commands/capacity/help.md` describes the blocks, the states, the classes with
their remedies, where the times come from, and the new key. Its text on the
Mayor's heading and Room line stays.

Tests in `tests/capacity_card.rs`: the blocks come before `Queues`, in order;
the first piece with its command for each kind; nothing ready; an overdue
piece with the sweep's state file, and none without the file; six overdue show
five; a finding with its remedy, and two parts of a class in one entry; an
epic with two plain labels named by its title in the text and not in the JSON;
no store ID in the text or under `queue`; a session list that fails names
`sessions`, exits 1, and still prints the blocks; the card writes nothing. The
double answers the session call by default, so that the existing cases stand.

Verify: `cargo test --test capacity_card --test capacity_pipeline --test
strategy --test benchmark_reading`, then clippy and fmt.

Commit: `Open the capacity card with the next piece of work and what is stranded`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the sessions' read, `ready_since`, and the queue in `Card`.**
- [ ] **Step 3: the blocks and the commands.**
- [ ] **Step 4: the JSON and the help**; expected: the tests pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.6: the sweep offers the next piece, and the hold goes

**Covers:** 6

**Files:**
- Modify: `src/wake.rs`, `src/capacity/pipeline.rs`, `src/capacity/card.rs`,
  `commands/capacity/help.md`, `commands/strategy/help.md`, `tests/wake.rs`,
  `tests/watchdog.rs`, `tests/capacity_pipeline.rs`, `tests/capacity_card.rs`,
  `tests/fixtures/strategy/city.json`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "What the
program remembers", "Lookups", "The mails", and "The seam with the changes in
flight"; the spec's Design 2, "Telling the Mayor".

**The case.** `next` replaces `room` at the end of `CASES`. It answers what
the last reading asked, reads the queue once with the answers, updates
`ready` and `known` in `State`, and files its mails by the plan's table. The
reading is kept on the `Sweep` for the run, so that Task 1.8's mail uses the
same one. A lookup goes through `StoreRead::show`, or for an epic `bd list
--parent <id> --all --brief --json -n 0`, each inside the case's time. One
that fails is no skip: its bead stays unknown, and the run prints `next: <n>
bead(s) not read yet`. The case is skipped only where a shared read it needs
failed, and `ready` then stands as it was.

The mails name slugs, parts' numbers, repositories, and kinds, give the time
an overdue piece has been ready, and end with the card's command. `last_sent`
is kept for the longest repeat of any case, a day.

**What goes.** From `src/wake.rs`: `Room`, `Behind`, `State::room`,
`room_meters`, `room_design`, `room_now`, `held_slugs`, `operator_holds`,
`holds`, and the imports they alone used. From `src/capacity/pipeline.rs`:
`Reason::Held`, `Owner`, the reading of `weforge.capacity.hold`, and
`fix_batches_ready`. From the card: the hold's words, and `owner` and
`owner_stated` in the JSON's `reason`, whose `text` stays and is null. A line
that a hold would have covered reads as what it is. The case `meter`, the burn
lines, and `route assign` stay as they are. The two help texts lose what they
say of a hold, and the strategy fixture loses its key.

Tests. The room cases' tests in `tests/wake.rs` go with their code, as do
those of holds and of `fix_batches_ready` in the other files. Three things
they held are kept in new tests: a mail that waits out the quiet limit, one
that comes back when its mail is closed, and a six-hour repeat of a surviving
case. New cases:

- a piece ready past the quiet limit is offered once while its mail is open,
  and again when that mail is closed; a new piece at the head of the queue
  sends no second mail and starts no new wait;
- nothing is offered before the limit, and a piece that goes and comes back
  begins its time again;
- a piece ready for a day is told in a mail of its own, once a day over the
  day's runs;
- nothing ready is told to the liaison once a day;
- eleven unknown beads take two runs, ten and one; an answer of closed is not
  asked again; an epic with no phase is asked again after a day and a failed
  lookup after an hour;
- a failed lookup offers nothing that rests on it and skips no case;
- a state file of the shape before, with `room`, is read;
- a run with the whole city's facts in no mail: no store ID, title, or figure
  in any subject or body;
- the outcome's scopes name `next` where `room` stood.

Verify: `cargo test --test wake --test watchdog --test capacity_pipeline
--test capacity_card --test strategy --test outcome`, and `rg -n
'capacity.hold|room-(ready|held|none|design)|fix_batches' src tests commands`
finds nothing, then clippy and fmt.

Commit: `Offer the Mayor the next piece of work, and drop the hold and the notices of room`.

- [ ] **Step 1: the failing tests of the case.**
- [ ] **Step 2: the state, the lookups, and the reading.**
- [ ] **Step 3: the mails.**
- [ ] **Step 4: the removals, with their tests**; expected: the tests pass and
  the search finds nothing.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.7: a suspended hand that names its wait is waiting

**Covers:** 7

**Files:**
- Modify: `src/wake.rs`, `tests/wake.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The queue's
rules", "The suspended hand" above all; the spec's Design 2, "A suspended hand
that names its wait is waiting, and not gone".

In `hands()`, a claimed bead whose session's state is `suspended` is judged by
its named wait, through the queue module's function for it: unmet, no mail;
met, the new `HandCase::Waited`, whose key is `hand-waited`; none, `Gone` as
today. A due date alone, ahead or passed, sends nothing here, since the
`dated` case calls it. A session in any other stopped state, or none at all,
is gone as today, whatever its bead says. An entry that is unknown reads as
unmet. The mail names the hand, says that what its bead waited for has
happened, and gives `gc --city <city> session wake <alias>`.

`waits_on_store`, by which a live hand is waiting and not quiet, also reads an
unmet or unknown entry of `weforge.wait.for` as a wait. The mail of a quiet
hand says to record what it waits for, with an edge, `gc weforge-method wait
--for`, or a due date, and no longer offers a bare `blocked`.

`hands` runs before `next`, so an entry it reads for the first time is unknown
at that run and is answered by a later one.

Tests in `tests/wake.rs`: a suspended hand with an unmet edge made after its
claim, with an unmet entry, with an unknown one, and with a due date ahead, is
told of by no case; each of the first three is told of once as `hand-waited`
when met, under one key while its mail is open; a due date that has passed is
told by `dated` alone; a suspended hand with only the edge its phase bead was
made with is gone; a drained hand and a hand with no session, each with an
unmet wait, are gone; a live hand that works alone and has an unmet entry is
not quiet. `a_hand_waiting_on_a_dependency_whose_session_ended_is_gone` keeps
its meaning, and its session is put in a state other than `suspended`.

Verify: `cargo test --test wake`, then clippy and fmt.

Commit: `Read a suspended hand that names its wait as waiting, and tell the Mayor when the wait is met`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the case and the quiet hand's reading**; expected: the tests
  pass.
- [ ] **Step 3: clippy, fmt, commit.**

#### Task 1.8: one listing of what waits on nothing

**Covers:** 8

**Files:**
- Modify: `src/wake.rs` and the module lost-wakeup-alarm gave `lost`,
  `commands/lost/help.md`, `tests/wake.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The mails"
and "The seam with the changes in flight"; the spec's Design 2, "Telling the
Mayor"; lost-wakeup-alarm's spec
(`docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md`), sections 4
to 6, and the code its part 1 left.

`gc weforge-method lost` gains a line for each finding of the queue, and
`--json` the same facts:

```text
change  <slug or ->  <class>  <parts or ->  <remedy>
```

It reads the stores as the card does, closed beads included, so it needs no
answer from the sweep's state. It still takes no lock and writes nothing. A
change with no readable slug prints its epic's store ID in place of the slug,
since the listing is for the Mayor's eyes on the host and prints IDs already.

The case `open-waits` counts the queue's findings with its own beads, in one
mail under its one key, every six hours. The mail gives both counts and the
one command. Where the queue could not be read, it tells of its own beads as
before, and `next` carries the skip. A bead that both would name is counted
once: a phase bead that is `blocked` with nothing named is `open-waits`'
own, and its change's `idle` finding is left out of the mail's count, and kept
in the listing.

All that lost-wakeup-alarm covers stays covered, and its tests stay. A named
wait to its case includes an unmet entry of `weforge.wait.for`, through the
one function that says whether a bead's wait is named.

Tests: findings alone send the mail; beads alone send it as before; both send
one; none, none; a bead `blocked` with an unmet entry is not listed, and with
a met one is; `lost` prints each class with its remedy, in both forms, and
writes nothing.

Verify: `cargo test --test wake --test pack --test order`, then clippy and
fmt.

Commit: `List stranded changes with the waits that name nothing, and tell of both in one mail`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the listing and its help.**
- [ ] **Step 3: the one mail and the named wait**; expected: the tests pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.9: the Mayor's fragment, the hand's prompt, and the documents

**Covers:** 9

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `agents/hand/prompt.template.md`, `docs/reference.md`, `docs/roadmap.md`,
  `README.md` where it names what the wake tells, `orders/wake-sweep.toml`,
  `tests/fragment.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The card's
blocks", "The mails", "The fix lane", and "The seam with the changes in
flight"; the spec's Design 2, 6, and 8. Use the skill
`weforge-method.documentation`.

The Mayor's fragment keeps, until part 3, the target, the swap, the order of
the Mayor's own provider, the brainstorm's gate, and the Room line. It
changes, each with its reason:

- **The next piece** (`### Capacity`). The card's first line is the next act.
  Do it on a pool the burn lines show room in, or do another ready piece and
  record why on that change's epic. Where no pool can take it, say so in Room.
  The offer comes back until something is done, because work that nobody takes
  is what this exists to end.
- **No hold.** The hold's lever and the paragraph on a hold's owner go, and
  the words `a hold or a lift` in `## Your WeForge role`. Nothing is held. A
  piece that should wait has something it waits for, and recording it takes the
  piece out of the queue: a blocking edge, `gc weforge-method wait --for`, a
  due date, or the operator's word on a bead. A meter that is ahead takes no
  new piece; that is a choice of pool, made at each start, and is written on
  no bead.
- **The order between parts** (`### The change and its phase beads`). `derive`
  writes it from the plan. For a part whose plan does not say, read the plan
  and record it with `wait --for` or `--for-none`. A part a hand worked is
  closed with `Merged as <commit>`, since that is how a later part's wait is
  met.
- **A stranded change** is mended by the remedy the card gives, in the turn it
  is seen.
- **A suspended hand** (`### Hands and work that stops`) has its wait on its
  bead before it is suspended. The mail `hand-waited` is answered by waking
  it.
- **Room's mails** in "When work stops" give way to the offer, the overdue
  work, and the stranded changes.
- **A fix batch.** Its charge goes on a bead titled `Fix batch: <repository>`
  that names up to five accepted findings of one repository, the oldest first.
  The hand works alone, on the implement kind. It reads each finding again,
  closes a stale one or a repeat with its reason, and fixes the rest, one
  commit each, in one patch that it ships. Each closes with its merge and
  `weforge.close.kind`. A finding that needs a decision, a new dependency, a
  change to an interface, or a change to what sessions are told loses its
  stage, with a comment that says what it needs, and the weekly review gives
  it one. If the hand is lost, close or return the batch's bead, and its
  findings are ready again.
- **The briefing.** The program prints from `Next` down. Room says which pool
  takes the next piece and whether a brainstorm can open.

The fragment names no provider, model, or figure, as its test holds.

The hand's prompt: a hand that sets its bead aside for another bead records it
with a blocking edge or `gc weforge-method wait <bead> --for`, beside the forms
lost-wakeup-alarm put there, before its session is suspended.

`docs/reference.md`, `docs/roadmap.md`, the README, and the order's comment
say what the sweep tells and what the card opens with, and lose the notices of
room and the hold. The roadmap gives this change its line.

`tests/fragment.rs`: the capacity section's list loses `hold` and
`weforge.capacity.hold` and gains `gc weforge-method wait`; the briefing's test
finds `Next` in place of `Queues`, and its stored paragraphs, which freeze
wording, give way to checks of the order of the heading, Room, and the
program's output, and of the pointers. New checks: the fragment names
`weforge.wait.for`, `Merged as`, and `Fix batch: `, and nowhere names
`weforge.capacity.hold`.

Verify: `cargo test --test fragment --test prompt --test hand --test pack
--test links --test order`, then clippy and fmt; and `rg -n 'capacity.hold'
template-fragments agents skills commands orders docs/reference.md
docs/roadmap.md README.md` finds nothing.

Commit: `Tell the Mayor to take the next piece, record every wait, and hold nothing`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the fragment.**
- [ ] **Step 3: the hand's prompt.**
- [ ] **Step 4: the documents and the order's comment**; expected: the tests
  pass and the search finds nothing.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.10: the records

**Covers:** 10

**Files:**
- Create: `docs/adr/<next>-ready-means-startable-and-no-open-change-is-passed-over.md`
- Modify: `docs/adr/0024-*.md`, `docs/adr/0026-*.md`,
  `docs/upstream/departures.md`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "Where the
live stores correct the spec", "The wait record", and "The queue's rules"; the
spec's Intent, Design 2, and "The records"; ADR 0001 for the form.

The ADR, Proposed, records: that ready means startable, and what a piece is;
that every open epic at P0 to P3 is accounted for; that the order between
parts is a key of the one wait record, met by a merge or a close, and why
neither bd's `external:` references nor upstream's gate for another rig serve;
that a part with no recorded order is not offered; that the program offers and
the Mayor starts; that a hold no longer exists, by the operator's standing
decision of 2026-11-28 that only a real dependency stops work; and the fix
lane's place in the queue, marked as an answer the operator may correct. It
gives the alternatives declined with their reasons, names no model or
version, and cites the spec.

ADR 0024 gains an amendment note for the room cases, and ADR 0026 for the
hold. In the ledger, the row for the capacity hold goes, the entry for the
meter, the card, and the notice of room is reworded to the offer of the next
piece, and a row for `weforge.wait.for` comes: upstream's edges join beads of
one store and end at a close; what would retire it is an edge the store
resolves across scopes and by merge.

Verify: `cargo test --test links --test pack --test upstream`, then `nix flake
check` under the lock (Global Constraints), then clippy and fmt.

Commit: `Record that ready means startable and that no open change is passed over`.

- [ ] **Step 1: the number, after a fetch, and the ADR.**
- [ ] **Step 2: the amendment notes and the ledger.**
- [ ] **Step 3: the checks**; expected: `nix flake check` passes.
- [ ] **Step 4: commit.**

### Part 2: the city, the queue made true

**Waits on:** Part 1 merged
**Weight:** routine

The city's stores and Babbie's system; not a rig, so the Mayor files these
tasks in the city's scope once Part 1 is merged, each blocked by the one
before it, on a part's bead with the slug, `member:weforge`, and
`weforge.plan.part` 2. The part delivers Part 1, records the order of every
open part from its plan, and mends or brings to the Mayor each stranded
change, so that what the card offers is true. It changes no repository's files
but the pins a deploy moves, and its evidence is its notes. It is done when no
part is stranded for an unrecorded order.

**Requirements**

1. Part 1's programs and pack run in the city, and what the change is to be
   measured against is recorded before they do.
2. The card accounts for every epic that a listing of the store gives.
3. Every open part has its order recorded from its plan.
4. Every other stranded change is mended by its remedy, or is with the Mayor
   as a named question.

#### Task 2.1: the deploy

**Covers:** 1

Labeled `deploy`. Charged by the Mayor to a deploy hand, by
`docs/delivery.md`, on the next deploy that suits it. No bead carries a hold
today; the Mayor removes any that does by then.

Before it, the Mayor records on the change's epic, for the two weeks before:
how often the operator found work that had stopped, and how many proposals
were about capacity or a model's release (the spec's Design 7). The hand
records the sweep's run time over the day before, and the share of its runs
that were partial, from the order's history.

Verify: `gc weforge-method pin --check` prints `level:`, `weforge-wait record
--help` shows `--for`, and `gc weforge-method capacity` opens with `Next`.

#### Task 2.2: the card's account of the store

**Covers:** 2

Charged to a hand that works alone, which carries Tasks 2.2 to 2.4. Compare
the card's JSON with the store's own listing:

```sh
gc --city <city> bd list --type epic --no-parent \
  --status open,in_progress,blocked,deferred --json -n 0 \
  | jq '[.[] | select(.priority <= 3)] | length'
gc weforge-method capacity --json --city <city> \
  | jq '(.queue.changes | length) + .queue.outside'
```

Then read three changes of each state against their beads, and the sweep's
first three completed runs for their mails and for any `not read yet` line.
Record the sweep's run time and its share of partial runs over the day after
the deploy. A growth that makes whole runs partial is a fault, filed as an
expedite finding and told to the Mayor.

Verify: the two numbers are equal; each change read agrees with its state; no
mail holds a store ID or a title; the share of runs that complete is no lower
than before.

#### Task 2.3: the order of every open part

**Covers:** 3

List the parts with the finding `order`, by change (`gc weforge-method lost`).
For each change, read its plan's table of parts and each part's prose, and
record each open part's order with `gc weforge-method wait <part> --for …`, or
`--for-none` where the plan lets it start at once.

- "After Part n merges" is `<n's bead>:merged`. "After Part n is delivered",
  or "once Part n is live", is its deploy task's bead with `:closed`.
- A wait on another change's part names that part's bead. A wait on the
  operator, an owner, or a date is not an entry: it is a due date, or the
  operator's word recorded on a bead that the part then waits for.
- A predecessor that closed as done with a free reason in place of `Merged as`
  is named with `:closed`.
- Where the plan does not say, or its order was changed since, ask the Mayor
  by one mail that lists every such part, and record the answer.

Note on the part's bead of this change how many were recorded, by change.

Verify: `gc weforge-method lost` prints no change with the class `order` or
`wait-broken`.

#### Task 2.4: the stranded changes

**Covers:** 4

Take each remaining finding to its remedy. A missing label is added. A change
whose phases are all closed is brought to the Mayor with the evidence that
meets its completion condition, or with what is missing; closing an epic is
the Mayor's. A phase with nobody on it, and a wait with no name, go to the
Mayor in the same one mail, each with the act the hand recommends. Accepted
findings that the card counts as unplaced are listed for the weekly review.

A day later, read the card again.

Verify: the card shows no part stranded for an unrecorded order; every other
finding older than a day is on the Mayor's list with its answer; and the note
gives the counts before and after.

### Part 3: weforge-method, the pools

**Waits on:** Part 1 merged, model-policy Part 7 merged

`keep` and `piece`, the ranking of pools by what is free against the time
left, the gradual rule, the host's memory floor, the banked reset, the choice
of a pair by `route assign`, `capacity --windows`, the pools' lines in place
of the burn lines, the check of a part's wait at the start doors, and the
fragment's rewrite. The JSON's `burn` keys are worked as today until Part 7.

Outcome: the card's `Next` names the pools and the models, or says what stops
each of the first three pieces, and the Room line goes. Live check: the replay
of 2026-12-10 on the city's own record. Its plan settles first what each
provider's record holds of its gauge's own time, what a build or a session
takes of memory in its first minutes, and the rate of confirmed starts.

### Part 4: the city, the figures

**Waits on:** Part 3 merged

The Mayor sets `keep` and `piece` before Part 3 is delivered, and afterwards
closes the pacing records, and the brainstorm's gate leaves the city's
`AGENTS.md`. Outcome: one place holds what each pool keeps, with its reason.
The Mayor's second count of the operator's interruptions runs for the two
weeks after it.

### Part 5: weforge-method, the lines

**Waits on:** Part 3 merged

And on model-policy's Part 6 in force, which its plan names by the bead that
closes then. `line`, `suffix`, `window`, `on`, and `deep` in the table,
`models.json`, the audit's step that takes a release, `policy take`, a proof
that belongs to a line, and the reviewer chosen by weight, which reads the
`weforge.plan.weight` that Part 1 writes. Outcome: a line's new release
reaches the city by itself, or the Mayor is told of it. Live check: a scratch
city whose table is one release behind.

### Part 6: the city, the table names lines

**Waits on:** Part 5 closed

The table names lines with the spec's assignments, and the private pack's
agents name no version. It waits for Part 5's delivery, since the reader
before it refuses the new keys. Outcome and live check: a session of each kind
runs its line's version.

### Part 7: weforge-method, the old shape removed

**Waits on:** Part 6 closed, factory-definition Part 4 merged

`[groups]`, `route set`, the table's old keys, and the JSON's `burn` keys go,
once every reader the spec names has moved. Outcome and live check: the card,
`route assign`, and a scratch city from the template read a table with none of
the old keys.

### Part 8: weforge-commons, the records

**Waits on:** Part 3 merged

By a hand of its rig. ADR 0027's sentence on declining a brainstorm for want
of allowance and ADR 0040's rule for routine work are amended, and
CONTRIBUTING's account of a plan's parts gains the two lines, the wait across
scopes, and the close of a hand's part as `Merged as <commit>`. Live check:
the records on its `main`.

### Part 9: weforge-docket, the README

It waits for the operator's word on Docket, with no deadline, and is no
condition of this change. Where the word is to give the program up, the README
says where its work is done.

### Part 10: the host's configuration, Docket's reserved host released

**Waits on:** Part 9 closed

With the next deploy that touches it. No condition of this change.

## The spec's completion, mapped

| Condition | Where it is met |
| --- | --- |
| Parts 1 to 8 closed with their live checks, the pin level | each part |
| The briefing opens with the card, its first line an instruction, the Room line gone | Task 1.5 and Task 1.9; the Room line with Part 3 |
| Seven days with no change stranded for more than a day | from Task 2.4's close, read by the Mayor from the sweep's completed runs |
| A part offered within an hour of its predecessor's merge in another scope | after Task 2.3, at the first such merge |
| A reset taken up one claim at a time; one full window of each pool | after Part 4 |
| A release taken by the audit's step | Part 5 or Part 6 |
| Three fix batches merged, and the weekly review's account of them | from Task 2.1, through the lane of Task 1.3 |
| No text that tells the Mayor to hold work | Task 1.9; the pace text with Part 3 |
| Section 7's counts | Task 2.1 and Part 4 |

## Left to the builder

The wording of the card, the mails, the help, the fragment, and the ADR,
within what each brief says they carry; the private functions of the queue's
module and of the wait's command; the layout of the card's columns; the test
builder's shape.

## Left to the Mayor

- **Part 1's convoy**, made with `gc weforge-method derive
  docs/superpowers/plans/2026-12-22-workflow-deep-dive.md --part 1`. The
  `derive` installed today reads the two lines as prose, so the Mayor records
  Part 1's order by hand once `wait --for` exists. Read each task's bead
  before the sling, since the dry run renders none.
- **Part 2's tasks**, filed in the city's scope in the order given, Task 2.1
  labeled `deploy`.
- **design-desk's Task 1.2**: the item on the notice of design room is struck
  if this part lands first.
- **The first days.** Until Task 2.3 is done most planned parts read as
  stranded for their order, and few are offered. That is the audit working.
- **The offer before Part 3** knows no pool. When every pool is short it still
  comes back about hourly, and the answer is to read it and say so in Room.

## Library

Need: how to structure and test a decision that is drawn from several stores,
two of whose readers hold different views of them, so that every case of it
can be tried without the stores, as a technique, to settle the queue module's
boundary and its tests. The questions of the queue's order, the pools, and the
lane for fixes are answered by the spec's own reading (its Library section).

Form: citations. The library was read, and the record holds the passage
cited: pentaxis93-library:
`citations/weforge-method/2026-12-22-workflow-deep-dive.md`.

The plan's judgment that rests on it: the queue is one function from gathered
rows to a list of acts and findings, with every read before it and every mail
after it, and its cases are tried on that function, with a few whole runs of
the card and the sweep to hold the joins (library record, 1).

The record lists no correction to the catalogue.
