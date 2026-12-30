# workflow-deep-dive: implementation plan

> Replaced on 2026-12-23: the queue this asks for was built and taken out for a
> smaller one, since the Mayor needs only what can start and what the rest waits
> for ([ADR 0055](../../adr/0055-ready-means-startable-and-no-open-change-is-passed-over.md)).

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
  looks up beyond the listings it already makes is at most ten store calls a
  run.
  `CORE` and `last_complete` keep their meaning.
- **Public text.** No mail this change adds, and no bead, patch, or commit
  message, holds a store ID, a title, or a meter's figure. The `dated` case's
  mail keeps the check's title it gives today. The card prints no store ID,
  and `gc weforge-method lost`, which is read on the host, does. Commit subjects are one imperative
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
  amendment notes Task 1.12 names.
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
   root is still open and publishing. That part, and not a sibling in the same
   rig, must read as worked, and nothing it delivers may be offered.
4. **The suspended hand.** It must be told of exactly once by one case:
   waiting, waited out, or gone.
5. **The old state file.** The first run after the deploy reads a state file
   that holds the room cases' keys and none of the new ones, and keeps the send
   times and owed nudges it holds.

## Decisions this plan makes

### The claims settled

Read on 2026-12-22 against the live city (its seven scopes, by the card's and
the sweep's own forms of listing), and weforge-method at 5ed9f3c3.

| The spec's claim | What was found | What the plan does |
| --- | --- | --- |
| The listings carry each bead's metadata | They do, both `bd list --all --brief` (the card's) and `bd list --status …` (the sweep's), with labels, dependencies, `due_at`, and `parent`. | Both keys are read from the rows. |
| Every close of a part writes `weforge.close.merged_commit` | It does not. Of the closed parts that carry a plan's number, about two in three hold only the close reason `Merged as <commit>`, which a build's close writes when it closes the part at once. A part a hand worked was often closed with a reason in free words. | A bead is merged when it holds the key, or is closed with a reason that opens with `Merged as ` and a commit (7 to 64 hexadecimal digits). Of the 91 numbered parts closed with those words, 90 fit it. Any other close is not read as a merge, and a wait on it is shown for repair. The Mayor's fragment says that a hand's part is closed in that form (Task 1.11). |
| The readers of the hold | `src/capacity/pipeline.rs` (`Reason::Held`, `Owner`), `src/capacity/card.rs`, `src/wake.rs`, the Mayor's fragment, `commands/strategy/help.md`, the ledger's row, ADR 0026, and the tests `capacity_pipeline`, `capacity_card`, `wake`, and `fragment`. No open bead carries one. | All are changed in Tasks 1.8, 1.11, and 1.12. |
| The readers of the room cases' names | `src/wake.rs` (`CASES`, `Room`), `tests/wake.rs`, `tests/watchdog.rs` (a made-up skip count), the order's comment, `docs/reference.md`, `docs/roadmap.md`, the ledger, and ADR 0024. The outcome's scopes are the names in `CASES` and no reader depends on one of them. | Tasks 1.7, 1.11, and 1.12. |
| No text of the private pack that holds the Mayor's charter names a hold or the Room line | A search of its pack and operations found no mention that this change makes false. | Nothing. |
| A deferral's date | `bd list`'s own help names the field `defer_until`. The only deferred beads in the stores have a due date and no such field. | A deferred bead with no `defer_until` has no date. lost-wakeup-alarm's plan settles the same field first, and its reading is used. |
| The next free ADR number | 0050 is claimed by design-desk, and lost-wakeup-alarm takes one. | Taken at the build. |

The claims about gauges, print-mode turns, the audit's time, and the host's
memory belong to parts 3 and 5, and are settled in their plans.

### Where the live stores correct the spec

Each was found by running the rules over the live stores. The liaison is told
of those that change what is shown or told (1, 2, 4, 6, and 8) with this
plan's merge.

The rules below for changes, pieces, waits, builds, and findings were tried on
2026-12-22 over the stores as they were then, as the card reads them (closed
beads listed) and as the sweep reads them (open and deferred beads, with its
questions answered). Both account for all 72 open epics at P0 to P3, as 53
changes and 19 outside the loop, and give the same states, the same findings,
and the same pieces in the same order. No bead carries an order yet, so the
trial was repeated sixty times with made-up orders and merges written on the
live parts, and the two readings agreed each time. In all of it the sweep's
rows were taken from the card's listing with the closed ones left out, and
every question was answered at once. It did not try a question left open, a
spent budget, expedites, the fix lane, a suspended hand, or a park, which the
tables of Tasks 1.3 to 1.5 and the tests of Task 1.7 do.

1. **A plan's merge is not a piece.** The spec has it ready when "the plan's
   review has passed and its hand's proposal is open". No store records either
   for a proposal the factory itself may merge. `weforge.wait.proposal` is
   written only where the merge is its owner's. So the plan's phase reads as
   worked while its hand lives, and the hand mails the Mayor as today. What
   the store does record is offered: a plan whose owner's merge has been read
   is a piece to settle.
2. **A build phase that never started is a piece.** A small change can have a
   build phase and no part, worked by a hand on the phase's own bead. The spec
   would show it as stranded from the day it is made. The build's phase goes
   to in progress at its first sling or charge, so one that is still `open`
   and has no open part has not begun: charge a hand on it, or make the parts
   its plan names. One in progress with nobody on it and no open part is
   stranded, as the spec has it.
3. **A part whose tasks are all closed, with no merge on record, is a piece to
   settle.** The spec settles only a part whose merge is recorded. The act is
   to find out what became of the work, and only then to record a merge.
4. **A finding about a record is shown whatever the change's state.** A part
   with no recorded order must show while a sibling is being built, or part 2
   could not see it.
5. **An edge does not record a part's order.** Only `weforge.wait.for` does. A
   blocking edge can stand for one of several waits, and when it is met it
   leaves no sign that the rest were read.
6. **A change does not wait for itself.** In the loop every later phase waits
   on the one before it, by an edge, so by the spec's words a change with
   nothing moving would always read as waiting. A change waits only where each
   step that could be next waits for something outside the change.
7. **A close in the same scope stays in the key.** The spec writes the store's
   edge and no entry. The entry is written beside the edge, so that the key
   states the whole order by itself.
8. **One teller for a suspended hand.** The spec leaves a date to the `dated`
   case. That case reads no bead in progress, and it would call a date while
   another wait of the same hand is still unmet. So `hand-waited` tells of
   every wait of a suspended hand, dates among them, and `dated` passes over
   the beads that `hands` judged so in the same run.
9. **The start doors come with part 3**, as the spec's list of parts has it.

### The wait record

- **The key.** `weforge.wait.for` is `none`, or entries separated by single
  spaces: `<bead>:merged` or `<bead>:closed`. A value that does not fit is
  malformed: the bead waits, and has the finding `wait-broken`.
- **The command.** `gc weforge-method wait <bead> --for <bead>:<merged|closed>
  [--for …] [--city <path>]`, or `--for-none`. It states the whole order: the
  key is replaced and not added to, which is how a wrong entry is mended. This
  differs from the record's other sets, which only grow.
- **An edge beside an entry.** For an entry `<bead>:closed` whose bead is in
  the scope of the bead that waits, it also adds the store's own edge (`bd dep
  add`) where there is none. It removes no edge, since nothing shows who made
  one and why. Where an entry that is replaced has such an edge, it prints
  `still linked: <bead>`, and the caller removes the edge with `bd dep remove`
  if only the old order had asked for it. Until then the bead waits, and is
  never freed by mistake.
- **The order of the writes.** The edges first, then the key. A run cut short
  leaves the old key, or none, and the same command run again ends in the same
  place.
- **Refusals, before any write.** A malformed entry, a bead that names itself,
  a bead no scope holds, and an entry that closes a circle. The circle is
  sought by following the entries and the unmet `blocks` edges from each named
  bead, and a chain it cannot read to its end is a failure, not a pass.
- **Which scope.** A bead's scope is read from its ID's prefix by
  `workflow::rig_of`, over the city's rig list. The city is `--city`, or
  `GC_CITY`.

### The queue's rules

`queue::read` works in this order. **Not closed** means any status but closed,
and the status `open` is named as such.

**The beads of a change.**

- A **change** is an epic of the city's scope with no parent, not closed, at P0
  to P3, that has a phase bead or has had one. A **phase bead** is a child that
  has a `phase:` label, or a task with no `member:` or `deploy` label whose
  title opens with `Brainstorm: `, `Plan: `, or `Build: `. A child whose one
  `phase:` label is `phase:deploy`, or such a task titled `Deploy: `, is no
  phase bead: unless it is labelled `deploy`, it is left from a fourth phase and
  is no bead of the change, though what lies beneath it is. Every other such
  epic is **outside** the loop and is only counted.
- Its **slug** is the epic's one label without a colon. Without exactly one,
  the change has the finding `slug-label` and offers no piece.
- Its beads are the epic's descendants in the city's scope, and in a rig's
  scope the beads that carry the slug and their descendants.
- A **finding of the fix lane** (a bead with `weforge.stage`, or labelled
  `finding`) is not a bead of the change.
- A **deploy task** is one labelled `deploy`.
- A **part** is a topmost bead of the change that is not closed, is no phase
  and no deploy task, and carries a `member:` label or, in the city's scope,
  has children. It need not be an epic.
- Whatever is left is **loose**. A live claim on it makes the change worked,
  and it is never a piece.
- The change is **early** while a brainstorm's or a plan's phase of it is not
  closed. Its parts then have no finding and are not offered.

**Who works.**

- A bead is **claimed** when it is in progress with an assignee, or is
  assigned to a hand's alias (`charge::is_hand_alias`). A hand's claim is
  **live** while its session, found as the sweep finds it (`hand_session`), is
  listed and is not stopped (`session_phase`), or while the bead changed less
  than the quiet limit ago, so that a hand being started is not read as
  absent. Where the sessions could not be read, a claim is taken as live.
- A **build** is a workflow root, not closed, whose input convoy
  (`gc.input_convoy_id`) has `gc.plan.kind` `convoy`, or a publish helper's
  root, not closed, that names such a root as `weforge.publish.caller_root`.
  Its **part** is, in this order: `weforge.publish.part` on the root or its
  helper; the parent of a task its convoy tracks; the answer of a lookup.
- A build whose part is not known holds every part of its rig that a derived
  convoy tracks: none is offered or settled.
- A rig is **busy** while a build is open in it. That is apart from which part
  it works.
- A build is **parked** where a blocked step's ancestry, as
  `workflow::build_root` follows it, ends at it.

**What a bead waits for.** Each of these is read, and none hides another:

- a `blocks` edge to a bead that is not closed. An edge joins beads of one
  scope, so where that scope was read whole, a bead missing from it is closed,
  as the sweep's `hands` already reads it. Where the scope could not be read,
  the edge is unknown;
- the wait record: a proposal with no merge read, or a hand's wait on its
  owner or the liaison (`weforge.wait.on`, once design-desk adds it);
- an entry of `weforge.wait.for` that is not met. It is **met** by the merge,
  or the close, that it names. It is **broken** where its bead closed with no
  merge, or where no scope holds it, or where the value is malformed. It is
  **unknown** where it has not been read;
- a due date ahead, or on a deferred bead a defer date ahead.

A bead is **free** when its status is `open`, it has no assignee, and it has
no wait of any kind, broken and unknown among them. So a bare `blocked`
status, or a deferral with no date, is not free and names no wait. `gc
weforge-method lost` lists it.

**The pieces.** A start (`plan`, `build`, `hand-part`, `phase`) also needs the
epic to be open or in progress and to wait for nothing but the change's own
deploy tasks, and every phase bead of the change that is not closed to have its
one label. A piece that rests on
there being no part (`phase`, and a deploy in no part) is not offered while a
scope could not be read.

| Kind | Ready when |
| --- | --- |
| `expedite` | a bead of any scope with `weforge.stage` `expedite` is free |
| `plan` | the plan's phase is free and no brainstorm's phase is left |
| `build` | a derived convoy tracks the part's tasks; the part is free, its order is recorded, the change is not early, and the build's phase is not blocked and waits for nothing outside the change; one of its tasks that is no deploy task is free; no claim beneath it is live; no build of it is open; and its rig is not busy |
| `hand-part` | no derived convoy tracks the part's tasks, and the same holds but for the rig; one with no task at all is ready too |
| `phase` | the build's phase is free, the change is not early, and it has no part left |
| `settle` | a part is merged, or has tasks and all are closed; no build of it is open and no claim beneath it is live; and it has no open task, or has a free one that is no deploy task. Or the plan's phase holds `weforge.wait.merged` |
| `deploy` | a deploy task is free and what it delivers has merged (below), or one filed on its own in the city's scope is free |
| `wake` | a suspended hand's named wait is met (below) |
| `fixes` | the fix lane (below) |

**What a deploy delivers.**

- In a part that is merged, that merge, once no build of the part is open.
- In a part that is not merged, a deploy task that has or had an edge to a
  sibling comes after the part's own work. It is not offered before the merge.
- In a part that is not merged and *begins* with a deploy task, one with no
  edge to a sibling, the part is a **delivery's part**. It delivers what its
  order names, so its order must hold an entry. It is offered when each is met.
  Where the order is `none`, it names nothing to deliver, and the part has the
  finding `order`.
- In no part, every part of the change: it is offered when the change is not
  early, its build's phase is closed or absent, and no part that is not merged
  is left. The close of the build's phase is the Mayor's word that its parts
  are done, so a part closed without a merge holds nothing back.

Outside a merged part, a deploy is also held by its change's epic as a start
is. An epic may wait for its deploys to close, and that wait holds neither a
deploy nor the work on whose merge one waits. A deploy task with no parent in
the city's scope is of no change: it is offered when it is free.

A deploy is offered as soon as this holds. The Mayor often batches deliveries,
and placing one means recording the delivery it rides, with an edge, `wait
--for`, or a due date. It then waits, and no figure for how long a batch may
take is needed.

**The order.** By class, then changes in motion before queued ones, then
priority, then the time ready, then the slug and the part's number.

1. Every piece of a change at P0, and each expedite finding.
2. Changes at P1.
3. Changes at P2 and P3 in motion.
4. The fix batch.
5. Changes at P2 and P3 queued.

A change is in motion where its build's phase is in progress, or no
brainstorm's, plan's, or build's phase of it is left. A `wake` goes to the
head of its change's class.

**The state of a change**, the first that holds:

| State | When |
| --- | --- |
| `worked` | a claim of it is live, or a build of it is open and not parked |
| `ready` | it has a piece |
| `parked` | a build of it is parked |
| `waits` | it has at least one next step, each of them waits outside the change, and it has no finding `order` or `wait-broken` |
| `person` | its brainstorm's phase is not closed |
| `stranded` | none of these |

A **next step** is a part or a deploy task of a change that is not early, or
the first phase not closed where the change is early or has no part, that is
not a piece and waits on no other open bead of its own change. It **waits
outside** where it, its epic, or, once the change is not early, the build's
phase waits for an owner, a date, a bead that is not the change's own, or an
entry not yet read; where all its free-standing tasks do; or where its rig is
busy. Where no phase is left, the next steps are the loose beads with a due
date. So a date on a late step hides nothing: the step that must move first is
judged by itself.

**The findings.**

| Class | When | Shown |
| --- | --- | --- |
| `phase-label` | a phase bead not closed has no `phase:` label, or several. It offers no piece until it is mended | always |
| `slug-label` | the epic has no plain label, or more than one | always |
| `order` | a part that is not merged has no `weforge.wait.for`, or is a delivery's part whose order is `none`, and the change is not early | always |
| `wait-broken` | an entry of any bead of the change is broken | always |
| `unreadable` | a scope that holds beads of the change could not be read | always |
| `no-part` | the build's phase is in progress and no part is left | where the change is stranded |
| `phases-closed` | no phase is left and no deploy task is open | where the change is stranded |
| `deferred` | the epic is deferred with no defer date | where the change is stranded |
| `idle` | anything else | where the change is stranded |

A stranded change takes the first of the last four that holds, and only where
it has none of the first five, whose remedy comes before it. A part with no
plan's number that is the change's only part has no order to record, and is
taken as recorded.

**The fix lane.** The findings are the beads of any scope with `weforge.stage`
`accepted` that are free. A finding's repository is its rig's name, or, in the
city's scope, what its one `member:` or `fixes:` label names. One with neither,
or with two that differ, is counted as unplaced. A batch is running while a
bead whose title opens with `Fix batch: ` is not closed. Where none is, the
piece is the repository whose oldest finding was created first, and it carries
that repository's five oldest.

**The suspended hand.** A hand's bead **names a wait** where it holds a
`blocks` edge made after the bead's `started_at`, an entry of
`weforge.wait.for`, `weforge.wait.on`, or a due date. (Every plan's phase has
an edge to the brainstorm before it, which is no wait of the hand's.) For a
claimed bead whose hand's session is `suspended`:

- a named wait that is not met, or not read: the hand waits, and no case tells
  of it. Where it names several, all must be met;
- every named wait met, a due date that has passed among them: the case
  `hand-waited` tells the Mayor, and the queue holds the piece `wake`;
- no named wait: the hand is gone, as today.

`hand-waited` is the one mail for a wake. The offer passes over it and names
the next piece, and `next-overdue` leaves it out. `dated` passes over a bead
that `hands` judged by its named waits in the same run. Where `hands` was
skipped, `dated` calls the date as it does today.

**What the program remembers.** The sweep's state gains three fields:

- `ready`: each piece's key, with the time the sweep first found it;
- `stranded`: each finding's epic and class, with the same;
- `known`: what lookups have answered, and when a question with no lasting
  answer was last asked.

An entry of the first two goes when a reading no longer holds it. A piece's key
is its kind and its bead's ID, and a fix batch's is its repository. The IDs
stay in the state file. The card reads the first two from it, writes nothing,
and orders by the bead's creation where it holds no time.

**Lookups.** The card lists closed beads and asks nothing: what it cannot find
is broken. The sweep lists none, so a reading returns what it could not tell,
and one run of the case goes so: read, look up, read again. Both readings are
pure and cost no call.

- A row in the listing always wins over what is remembered, and what was
  remembered of that bead is dropped, so that a bead opened again and closed
  another way is asked about anew.
- An answer of closed, and whether it was merged, is kept while an entry names
  the bead. An epic found to have had a phase is a change for good. A build's
  part is kept while its root is not closed.
- An epic with no phase is asked again after a day, and a bead that could not
  be read after an hour. The store answers alike for a bead it does not hold
  and for a read that failed, so the sweep calls neither broken. The card and
  `lost` can tell, since they list everything.
- At most ten store calls a run, for the questions never asked first, then
  those asked longest ago. A bead or an epic takes one call. A build takes up
  to three (its convoy where that is not listed, what it tracks, and one
  task), and is begun only while three are left. No question begins after half
  of the case's time, and each call is bounded by what is left of that half.
  Only a question that was put is marked as asked.

### The card's blocks

At the head of the program's output, above `Queues`:

- `Next`: `start` with the slug, the part, the repository, and the kind of the
  first piece; `by`, the command; `then`, the next two pieces and how many
  more. Or `nothing is ready`, which is said only where nothing is left unread.
  It names no pool: until part 3 the Mayor chooses the pool from the burn
  lines, and writes the Room line.
- `Overdue`: each piece ready for a day or more, the longest first, up to
  five, with its day and how many changes wait on its change's epic.
- `Stranded`: one entry for each change and class, with the day the sweep first
  found it and `fix`, its remedy. The parts of one class share an entry. An
  epic with no readable slug is named by its title, on the card alone.
- One line of counts: changes by state, epics outside the loop, and findings
  with no repository that can be told.

The command of each kind. A line that needs a store ID gives the command that
prints it. It filters by the labels below that the bead itself carries. A bead
that carries none of them is found by its title (`--title`), since the card is
read on the host alone.

| Kind | `by` |
| --- | --- |
| `expedite` | `gc --city <city> bd [--rig <rig>] list --metadata-field weforge.stage=expedite`, then charge a hand |
| `plan` | `gc --city <city> bd list --label <slug> --label phase:plan`, then charge a hand |
| `build` | `gc weforge-method derive <the plan> --part <n> --dry-run`, which prints the convoy and its variables, then the sling. In a table of kinds, `gc weforge-method route assign <part>` comes first |
| `hand-part` | `gc --city <city> bd [--rig <rig>] list --label <slug> --label member:<repository>`, then charge a hand |
| `phase` | `gc --city <city> bd list --label <slug> --label phase:build`, then charge a hand on it, make the parts its plan names, or close it where they are done |
| `settle` | the listing of the part, as for `hand-part`, then: close a merged part as `Merged as <commit>`, or place its open task; for a part with no merge on record, find what became of its work first. For a plan, the listing of its phase, then make the parts' beads and close it |
| `deploy` | `gc --city <city> bd [--rig <rig>] list --label <slug> --label deploy`, or `--title <title>` for one filed on its own, then place it with the next delivery |
| `wake` | `gc --city <city> session wake <alias>` |
| `fixes` | `gc --city <city> bd [--rig <rig>] list --metadata-field weforge.stage=accepted --status open --no-assignee --sort created`, then charge a hand with the five oldest that wait for nothing |

### The mails

The case `next` takes the place of `room` in `CASES`, with `room`'s thirty
seconds, and `open-waits` is moved to stand after it as the last case, since it
reads what `next` read. Every mail is one condition under a fixed identity.

| Mail | To | Holds while | Repeats |
| --- | --- | --- | --- |
| `next-offer` | the Mayor | a piece other than a `wake` is ready, and the queue has held one for longer than the quiet limit | as ADR 0049: when its mail has been read and closed |
| `next-overdue` | the Mayor | a piece other than a `wake` has been ready for a day | once a day |
| `next-empty` | the liaison | no piece is ready, and no question is unanswered | once a day |
| `open-waits` (lost-wakeup-alarm's) | the Mayor | a bead waits on nothing, or a change has a finding | every six hours |

- The offer's wait is the age of the longest standing piece, so a new head
  starts no new wait.
- The overdue mail gives how many, the oldest one's age and what stops it. In
  this part a ready piece is one that can start, so what stops it is that
  nobody has started it. Part 3 adds the pools' and the machine's reasons.
- The program forgets a send's time after six hours today (`last_sent` in
  `Wake::sweep`). It keeps it for a day.
- **What a failure leaves.** `next` returns an error only before it has changed
  the state, where a shared read it needs failed or its time ran out before the
  second reading. The state is then as it was, no reading is kept for the run,
  and `open-waits` tells of its own beads alone. A question that failed is no
  error. A mail that could not be sent keeps the state and is retried by its
  key, as for every case.

### The seam with the changes in flight

- **lost-wakeup-alarm** goes first. It owns `gc weforge-method lost`, the case
  `open-waits`, and one read of open and deferred beads that keeps the deferred
  rows apart. Task 1.10 adds this change's findings to its listing and its
  mail, so that one listing holds what waits on nothing. If the Mayor slings
  this part first, Task 1.10 becomes that change's, and Task 1.7 sends the
  findings as a case `open-waits` of its own and makes the read of deferred
  beads.
- **design-desk.** Its part 1 changes the notice of design room, which goes
  with Task 1.7. If this part lands first, the Mayor strikes that item from
  its Task 1.2. Its `--on` and `--off` are two more forms of `wait`, each
  alone in a run like the rest. Its pass-over in `hands`, by which a hand that
  waits on its owner or the liaison is told of by no case even with no session,
  stands and comes first. Until its key has a parser this part reads nothing
  of it, and whichever lands second adds it to the queue's one function for a
  bead's waits.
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
| `src/charge.rs` | takes in how a hand's session is found and what phase it is in |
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
convoy over Tasks 1.1 to 1.12 in that order. The part makes the card and the
wake's sweep read every open change, state the next piece of work, and show
what is stranded with its remedy. It gives the order between parts a record,
and removes the hold and the notices of room. It changes `src/`, so its
programs reach the city by Part 2's deploy, and `agents/`, so its merge opens
a `route-audit` task. It stands alone: from the day it lands the card tells of
every open change, while the Mayor still chooses the pool from the burn lines
and writes the Room line. The part is done when its twelve tasks are on `main`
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
/// reason opens with `Merged as ` and a commit of 7 to 64 hexadecimal digits.
pub fn is_merged(bead: &Value) -> bool;
```

`Record` gains `pub waits_for: Option<Vec<Entry>>`, read through the same
function, and a value that does not fit its layout is reported as the module's
other keys are. `waits_for` returns the error, so that a reader can tell a
malformed order from an absent one. The close's sweep keeps its own, wider
test, which only decides what a merged build left behind.

`gc weforge-method wait <bead>` takes one form in a run, and clap refuses a mix
with exit 2. The forms are `--proposal` with `--head`, as today; one or more
`--for <bead>:<merged|closed>`; or `--for-none`. The new forms work by the
rules of "The wait record", its order of writes above all. They print
`linked: <bead>` for each edge added, `still linked: <bead>` for each edge a
replaced entry leaves, `recorded: weforge.wait.for` when they write the key,
and `level: <bead>` when nothing changed. A refusal names what is wrong and
writes nothing. The module's opening comment says that this key is replaced
whole, and why.
`commands/wait/help.md` gains the section "What a bead waits for", with the
forms, what satisfies each, the refusals, and who runs it: `derive`, the Mayor
for a part whose plan does not say, and a hand that sets its bead aside for
another bead.

Tests in `tests/wait.rs`, by its test double:

- entries of both kinds across two scopes are written as one value, in the
  order given, and no other key changes;
- `closed` within the bead's own scope adds the edge and then writes the entry;
  an edge that is there is not added again;
- `--for-none` writes `none`; a second run of each form prints `level:`;
- a second `--for` replaces the first run's entries, removes no edge, and says
  which edge a replaced entry leaves;
- a failure after the first edge and at the key's own write each leave the old
  key, or none, and the same command run again ends level;
- refused with exit 2 and no write: a malformed entry, the bead itself, a bead
  the store does not return, a prefix no scope has, a circle of two and one of
  three across scopes, a circle that runs through a blocking edge, and a mix
  of the forms;
- a bead on the chain that cannot be read exits 1 and writes nothing.

Unit tests beside the parser: `none`, one entry, two, a repeated entry, an
empty value, a missing suffix, an unknown suffix; and `is_merged` for the key,
the reason with a commit and without one, a close with other words, and an open
bead with neither.

Verify: `cargo test --test wait` and `cargo test --lib wait`, then clippy and
fmt.

Commit: `Record on a bead which other beads it waits for, by their merge or their close`.

- [ ] **Step 1: the failing tests**, and see them fail for the missing form.
- [ ] **Step 2: the parser and `is_merged`.**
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

**The plan is checked first, by itself.** `derive` reads the **Waits on:** line
of every `### Part <n>:` heading of the plan, those of parts it cannot derive
among them. It refuses a part of this plan that no heading names, and a circle
among the parts, before it reads a store. A part with no such line is taken to
wait on nothing for this check alone.

It then resolves the asked part's items to beads: the one part with that slug
and `weforge.plan.part`, in any scope, closed ones included. In the city's
scope a part is a child of the change's epic. No match is refused, naming the
part to make first, and so are several. Last it checks the entries as `wait
--for` does, and writes by the same function, so that the key is written after
the edges.

- **A new part** is created with `weforge.plan.weight` in the metadata of the
  one `create` call, and its order is written next. A run that stops between
  them leaves a part with no order, which is offered to no one, and the next
  run writes it.
- **A part that exists** gets a key it does not have. A key that is there is
  left with its edges, whatever the plan says, since the Mayor may have mended
  it. Where it differs from the plan's, `left: part <n> <key>` says so.
- **A part whose plan has neither line** is derived as today, with no key.
- **`--dry-run`** makes every check, prints `would record: <key>` and `would
  link: <bead>`, and writes nothing. A part that the plan names and no store
  holds yet is no refusal there. It prints `waits on: part <n>, not made yet`,
  so that a plan can be checked whole before any part of it exists.

The help gains the two lines under `--part`, the new output lines, and the
order in which to derive a plan's parts.

Tests in `tests/derive.rs`, by its double: both lines read, with the weight in
the `create` and the order in the write that follows; `nothing` gives `none`; a
wait on a part of another scope and on another change's part; the edge for a
close in the same scope; an absent predecessor refused in a real run before any
write, and named in a dry run; a part number the plan does not have and a
circle of two parts, neither made, refused in both; a second run after a
failure at each write ends as a whole one does; a key and an edge the Mayor
changed left and said; a plan with neither line makes exactly the calls it
makes today; each refusal of the form; the lines inside a code fence not read;
`Part 1` of this plan read by `read_part`.

Verify: `cargo test --test derive`, then clippy and fmt.

Commit: `Write a plan's order and weight on each part that derive makes`.

- [ ] **Step 1: the fixture and the failing tests.**
- [ ] **Step 2: the two lines in `read_part`.**
- [ ] **Step 3: the resolving, the checks, and the writes.**
- [ ] **Step 4: the dry run and the help**; expected: the tests pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.3: what the queue is read from

**Covers:** 3

**Files:**
- Create: `src/capacity/queue.rs`, `tests/capacity_queue.rs`
- Modify: `src/capacity.rs`, `src/capacity/pipeline.rs`, `src/charge.rs`,
  `src/wake.rs`

**Brief:**

**Read first:** this plan's Global Constraints, its File structure, and in its
Decisions "The queue's rules": "The beads of a change", "Who works", "What a
bead waits for", and "Lookups"; the spec's Design 2.

This task makes the facts that the next two judge from. The module reads no
file, runs no process, and asks no clock (library record, 1):

```rust
/// What the queue is read from.
pub struct Facts<'a> {
    /// Beads not closed, deferred ones among them. Closed ones too where
    /// `closed` says so.
    pub stores: &'a Stores,
    /// Whether the stores list closed beads, so that a missing ID is a bead no
    /// scope holds and not one that may be closed.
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
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Known {
    /// A closed bead that an entry names, and whether it merged.
    pub closed: BTreeMap<String, bool>,
    /// The epics that have had a phase bead.
    pub changes: BTreeSet<String>,
    /// The part's ID of a build's root that the rows do not give.
    pub builds: BTreeMap<String, String>,
    /// When a question with no lasting answer was last asked, by its key.
    pub asked: BTreeMap<String, Asked>,
}

/// `none`: the store answered that an epic has no phase. `failed`: no answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Asked { pub at: String, pub answer: NoAnswer }

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoAnswer { None, Failed }

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ask { Bead(String), Epic(String), Build(String) }

/// One wait of a bead that is not met.
pub enum Wait { Edge(String), Entry(String), Owner, Date, Broken(String), Unknown(String) }
```

It answers, one function for each: the beads of a change, by kind; whose claim
is live; each open build with its part, its rig, and whether it is parked;
every wait of a bead, and whether the bead is free; and what must be asked.
`waits` returns all of a bead's waits and never the first alone.

`pipeline.rs` keeps its relationships (`Scope`, `labels`, `parent`, `text`,
`has_label`, `member`) and makes them `pub(super)` for this module, rather
than having them written twice. Its readers' results do not change.
`hand_session`, `session_phase`, and the enum `Phase` it returns move from
`src/wake.rs` to `src/charge.rs` as `pub(crate)`, with nothing else changed, and
`src/wake.rs` imports them for `hands`, `runs`, and its other readers. So the
sweep and the queue find a hand's session alike.

Tests in `tests/capacity_queue.rs`, through the module's public functions, with
a small builder for a change with its phases, a part with tasks, a convoy with
its root, a publish helper, and a session. Tables of the facts and the answer:

- each kind of bead of a change; a bead with `weforge.stage`; a part that is a
  task; a rig's bead with the slug beneath another with it;
- a claim live, asleep, starting, stopped, and absent; one changed within the
  quiet limit; a charge without its rig's prefix; no session list;
- each wait met, unmet, broken, and unknown; two of a bead at once, both
  given; a bead opened again after it was known as closed; an ID missing with
  `closed` true and false; an edge to a missing bead in a scope that was read
  and in one that was not; a malformed value;
- a build found by `weforge.publish.part`, by a task its convoy tracks, and by
  the answer of a lookup; two parts of one change in one rig, one of them
  building; an open convoy whose tracked tasks are all closed; a root still
  open after its convoy closed; a drain unit's root, which is no build; a
  parked step beneath a drain unit and in a publish helper.

Verify: `cargo test --test capacity_queue --test capacity_pipeline --test wake
--test charge`, then clippy and fmt.

Commit: `Read from the planning stores who works on a change and what each bead waits for`.

- [ ] **Step 1: the types, the builder, and the failing tables.**
- [ ] **Step 2: the shared relationships and the two moved functions**;
  expected: the existing tests pass unchanged.
- [ ] **Step 3: the beads of a change, claims, and builds.**
- [ ] **Step 4: waits, entries, and asks**; expected: every table passes.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.4: the pieces of work, in the queue's order

**Covers:** 3

**Files:**
- Modify: `src/capacity/queue.rs`, `tests/capacity_queue.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "Where the
live stores correct the spec" and "The queue's rules", from "The pieces" on;
the spec's Design 2, "A piece of work" and "The order of the pieces", and
Design 6.

```rust
pub struct Queue {
    pub pieces: Vec<Piece>,
    pub changes: Vec<Change>,
    pub findings: Vec<Finding>,
    pub outside: usize,
    /// Accepted findings whose repository cannot be told.
    pub unplaced: usize,
    pub asks: Vec<Ask>,
}

pub struct Piece {
    /// Its kind and its bead's ID, or a fix batch's repository. Never printed.
    pub key: String,
    pub kind: Kind,
    /// The beads it is made of: one, or a batch's findings. For the program
    /// alone, never printed.
    pub beads: Vec<String>,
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

pub fn read(facts: &Facts) -> Queue;
```

`Kind` has the nine kinds of the plan's table, and `Kind::name` gives each its
word there. Declare `Change` and `Finding` as Task 1.5 of this plan gives them.
In this task the two lists stay empty and `outside` zero.

Tests, as tables beside Task 1.3's: the facts, and the pieces expected, by
kind, slug, and part, in order.

- each kind at the edge of its readiness, one condition off at a time, for
  every condition its row names;
- a part merged by the key, and by the close's reason, frees what waits for
  its merge while its deploy task is open;
- a deploy task: after a part's own work, before and after the merge, and
  while its build is at its last step, with the merge recorded and not; the
  first of a delivery's part, with its order unrecorded, `none`, unmet, and
  met, only the last offered; in no part, while the build's
  phase is open, while a part is not merged, and after both;
- a rig with a build offers no other part a convoy tracks, and offers a
  hand's; a build whose part is not known holds the rig's derived parts, and
  gives an `Ask::Build`;
- a part whose free-standing tasks all wait is not offered; one with no task
  is;
- a suspended hand whose named wait is met, unmet, unknown, one of two met, a
  date passed, and none; an edge older than the claim is no named wait;
- the classes' order, motion, priority, and age within one, `wake` at the head
  of its class, and two pieces with no time recorded, by creation;
- the fix lane: five at most, the oldest first, the repository with the oldest
  finding; a claimed, a waiting, and a blocked finding left out; a finding of
  the city's scope placed by `member:`, by `fixes:`, by both alike, and by
  neither; none while a bead titled `Fix batch: ` is open, and one again when
  it is closed;
- a scope that could not be read: nothing that rests on it is offered;
- a change with a phase bead that has no `phase:` label, or two, starts
  nothing;
- two pieces of one change at once.

Verify: `cargo test --test capacity_queue`, then clippy and fmt.

Commit: `Give the pieces of work that can start, in the queue's order`.

- [ ] **Step 1: the types and the failing tables.**
- [ ] **Step 2: the kinds, one at a time, each to its cases passing.**
- [ ] **Step 3: the order, the deploys, and the fix lane**; expected: every
  case passes.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.5: every open epic accounted for, and what is stranded

**Covers:** 4

**Files:**
- Modify: `src/capacity/queue.rs`, `tests/capacity_queue.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "Where the
live stores correct the spec" and "The queue's rules", "The state of a change"
and "The findings" above all; the spec's Design 2, "No open change is passed
over" and "Where a change stands".

```rust
pub struct Change {
    /// The epic's ID. Never printed but by `lost`.
    pub epic: String,
    pub slug: Option<String>,
    pub title: String,
    pub priority: u64,
    pub state: State,
    pub parts: Vec<PartOrder>,
}

/// One part not closed, and whether its order is on record.
pub struct PartOrder { pub part: Option<String>, pub repository: Option<String>, pub order: Order }

/// `Early`: its plan is not approved yet. `Lone`: it has no order to record.
pub enum Order { Recorded, Missing, Broken, Lone, Early, Merged }

pub enum State { Worked, Ready, Parked, Waits, Person, Stranded }

pub struct Finding {
    pub class: Class,
    /// The epic's ID, and the beads it concerns. Never printed but by `lost`.
    pub epic: String,
    pub beads: Vec<String>,
    pub slug: Option<String>,
    /// The epic's title, for the card alone, where the slug cannot be read.
    pub title: String,
    /// Each part it concerns: its number where it has one, and its repository.
    pub parts: Vec<(Option<String>, Option<String>)>,
    pub since: Option<Utc>,
}

pub enum Class {
    PhaseLabel, SlugLabel, Order, WaitBroken, Unreadable,
    NoPart, PhasesClosed, Deferred, Idle,
}

impl Class {
    /// The class's word, as `lost` and the JSON give it.
    pub fn name(self) -> &'static str;
    /// What would mend it, naming no store ID.
    pub fn remedy(self) -> &'static str;
}
```

`read` fills `changes`, `findings`, and `outside`. Findings are ordered by the
change's priority, then its slug, then the class, and the parts of one change
and class share one finding. The remedies are the spec's table, with these:
`no-part` says to close the phase on its merges, or make the parts the plan
names; `idle` says to start its next piece, or record what it waits for;
`unreadable` says to read the scope the card names.

An epic with no phase bead in the rows, and not in `known.changes`, gives an
`Ask::Epic` where `closed` is false, and is counted in neither place until it
is answered.

Tests, as tables beside Task 1.4's:

- every shape of open epic: each phase as the first not closed, open and in
  progress, alone and with others; a phase name the loop does not use; two
  plans; all phases closed, with a dated check, with a loose task that has no
  date, and with nothing; no phase at all; a title in place of a label; an
  epic of each status not closed; P4 left out; a child epic left out;
- the invariant, over every table of the file: each epic at P0 to P3 with no
  parent, not closed, is one `Change`, or is counted in `outside`, or has an
  `Ask::Epic`, and exactly one of them;
- the two readers agree, over every table of the file: the facts with `closed`
  true, and the same with the closed rows taken away and the asks answered,
  give the same pieces in the same order, the same states, and the same
  findings;
- an early change that has parts already is judged by its plan's phase;
- each state alone, and each pair in the order given, so that a change with
  one piece worked and another ready is `worked` and still offers the piece;
- a change whose later phases wait on its own earlier one, with nothing moving,
  is stranded; one whose first step waits on another change's bead waits; one
  whose last step has a date ahead and whose first step waits for nothing is
  stranded; one with a step that waits outside and another with no order
  recorded is stranded;
- each class of finding with the row that makes it and the row that mends it;
  the first five shown while the change is worked, the others only where it is
  stranded with none of the five; a lone part with no number has no `order`;
- a change planned and ready for days while three others wait for its epic,
  whose build's phase bead has no label: it has the finding, and with the
  label added it is offered, with `holds` of three. This is what the card hid
  until 2026-12-22;
- a change whose every phase is closed is `phases-closed` and not outside.

Verify: `cargo test --test capacity_queue`, then clippy and fmt.

Commit: `Give every open change a state, and name what strands it`.

- [ ] **Step 1: the failing tables, the invariant, and the two readers.**
- [ ] **Step 2: the epics sorted, with their asks.**
- [ ] **Step 3: the states, then the findings**; expected: every case passes.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.6: the card opens with the next piece

**Covers:** 5

**Files:**
- Modify: `src/capacity/card.rs`, `src/wake.rs`, `commands/capacity/help.md`,
  `tests/capacity_card.rs`, `tests/capacity_pipeline.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The card's
blocks" and "What the program remembers"; the spec's Design 1.

`Card` gains `queue: Queue` and the city's path for its commands. The test
`card_json` in `tests/capacity_pipeline.rs` writes a `Card` out in full and
takes the new fields. `print_card` reads the sessions
(`gc session list --json`) on a thread of its own beside the meters, under the
same bound, so that the card waits no longer than it does. Where they cannot be
read, `sessions` is named as `unreadable:` and the queue is read without them.
`wake` gives the card one read-only function, which returns nothing for a
missing or malformed file:

```rust
/// When the sweep first found each ready piece and each finding, by its key.
pub fn first_found(city: &Path) -> BTreeMap<String, Utc>;
```

The card passes `closed: true` and an empty `Known`, and prints the four
blocks above `Queues`, then all it prints today. Columns wrap no line of their
own. `text` prints no store ID, which the existing test of that holds.

`--json` gains one key, `queue`, and changes no other:

- `next`: `null`, or `kind`, `slug`, `part`, `repository`, `priority`,
  `since`, and `by` (an array of lines);
- `ready`: the pieces in order, each as `next` without `by`;
- `overdue`: those ready for a day, with `holds`;
- `stranded`: `class`, `slug`, `parts`, `since`, and `fix`;
- `changes`: `slug`, `priority`, `state`, and `parts` (`part`, `repository`,
  and `order`), for every change;
- `outside` and `unplaced`: counts.

A change with no readable slug has a null `slug` in the JSON and its title on
the printed card alone.

`commands/capacity/help.md` describes the blocks, the states, the classes with
their remedies, where the times come from, and the new key. Its text on the
Mayor's heading and Room line stays.

Tests in `tests/capacity_card.rs`: the blocks come before `Queues`, in order;
the first piece with its command for each kind, the plan's phase to settle and
the deploy's phase among them, and for a part and a deploy task that lack the
label the command would filter by; nothing ready; an overdue piece with the
sweep's state file, and none without the file; six overdue show five; a finding
with its remedy, and two parts of a class in one entry; an epic with two plain
labels named by its title in the text and not in the JSON; no store ID in the
text or under `queue`; a session list that fails names `sessions`, exits 1, and
still prints the blocks; the card writes nothing. The double answers the
session call by default, so that the existing cases stand.

Verify: `cargo test --test capacity_card --test capacity_pipeline --test
strategy --test benchmark_reading`, then clippy and fmt.

Commit: `Open the capacity card with the next piece of work and what is stranded`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the sessions' read, `first_found`, and the queue in `Card`.**
- [ ] **Step 3: the blocks and the commands.**
- [ ] **Step 4: the JSON and the help**; expected: the tests pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.7: the sweep offers the next piece

**Covers:** 6

**Files:**
- Modify: `src/wake.rs`, `src/capacity/pipeline.rs`, `tests/wake.rs`,
  `tests/watchdog.rs`, `tests/capacity_pipeline.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "What the
program remembers", "Lookups", "The mails", and "The seam with the changes in
flight"; the spec's Design 2, "Telling the Mayor".

`next` replaces `room` in `CASES`, with its thirty seconds, and lost-wakeup-
alarm's `open-waits` is moved after it. The case, in order:

1. takes the shared reads: the beads with lost-wakeup-alarm's deferred rows
   added to a `Stores` of its own, the sessions, and the open mail. One that
   failed is the case's error, before anything is changed. Where the sessions
   alone failed, the queue is read without them;
2. reads the queue with a copy of `known`;
3. puts its questions, within ten store calls, by "Lookups", and reads the
   queue again;
4. keeps the reading on the `Sweep` for `open-waits`, and updates `ready`,
   `stranded`, and `known` in `State`;
5. files the mails.

A bead is looked up by `StoreRead::show`. An epic is looked up by
`bd list --parent <id> --all --brief --json -n 0`. A build is looked up by the
first task its convoy tracks, whose parent is the part. Where questions are
left, the run prints `next: <n> question(s) not answered yet`. `last_sent` is
kept for the longest repeat of any case, a day.

The mails name slugs, parts' numbers, repositories, and kinds, and end with
the card's command.

**What goes:** `Room`, `Behind`, `State::room`, `room_meters`, `room_design`,
`room_now`, `held_slugs`, `operator_holds`, `holds`, and the imports they alone
used, from `src/wake.rs`; `fix_batches_ready` from `src/capacity/pipeline.rs`.
The case `meter` stays.

Tests. In `tests/wake.rs` the tests of the room cases and of holds go with
their code, the fixture loses the room mails' words, and every test that lists
the cases' names takes `next` for `room`. The tests of `fix_batches_ready` go.
`tests/watchdog.rs` names another case in its made-up skip count. Three things
the old tests held are kept in new ones: a mail that waits out the quiet
limit, one that comes back when its mail is closed, and a six-hour repeat of a
surviving case. New cases:

- a piece ready past the quiet limit is offered once while its mail is open,
  and again when that mail is closed; a new piece at the head of the queue
  sends no second mail and starts no new wait;
- nothing is offered before the limit, and a piece that goes and comes back
  begins its time again;
- a piece ready for a day is told in a mail of its own, once a day over the
  day's runs;
- nothing ready is told to the liaison once a day, and not while a question is
  unanswered;
- a piece only to wake a hand sends none of the three;
- the first run after an old state file, with `room`, `last_sent`, and an owed
  nudge: the nudge is made, a send within its repeat is not sent again, and the
  questions of that run are answered in it; - eleven beads take two runs, ten
  and one; a build's question waits for a run with three calls left; an answer
  of closed is not asked again while an entry names the bead, and the bead
  opened again is read as open, then closed without a merge is asked about and
  broken; an epic with no phase is asked again after a day, and a failed
  question after an hour;
- a first question that takes fifteen seconds is the last of its run, the
  mails are still sent, and the case is not skipped;
- a failed question offers nothing that rests on it and skips no case;
- a shared read that failed skips the case and leaves `ready`, `stranded`, and
  `known` as they were; a mail that could not be sent keeps them, and the next
  run sends it;
- in this case's own mails, over a city with every kind of piece and finding:
  no store ID, title, or figure of a meter in a subject or a body;
- a part whose wait stays unanswered for a whole day is offered to no one;
- the outcome's scopes name `next`, and `last_complete` moves when `next` is
  skipped, as it did for `room`.

Verify: `cargo test --test wake --test watchdog --test capacity_pipeline
--test outcome`, then clippy and fmt.

Commit: `Offer the Mayor the next piece of work in place of the notices of room`.

- [ ] **Step 1: the failing tests of the case.**
- [ ] **Step 2: the state, the two readings, and the questions between them.**
- [ ] **Step 3: the mails.**
- [ ] **Step 4: the room cases gone, with their tests**; expected: the tests
  pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.8: the hold leaves the program

**Covers:** 6

**Files:**
- Modify: `src/capacity/pipeline.rs`, `src/capacity/card.rs`,
  `commands/capacity/help.md`, `commands/strategy/help.md`,
  `tests/capacity_pipeline.rs`, `tests/capacity_card.rs`,
  `tests/fixtures/strategy/city.json`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The claims
settled"; the spec's Design 7.

`Reason::Held`, `Owner`, and the reading of `weforge.capacity.hold` go from
`src/capacity/pipeline.rs`. The card loses the hold's words, and `owner` and
`owner_stated` leave the JSON's `reason`, whose `text` stays and is null. A
line that a hold would have covered reads as what it is, idle or not. The burn
lines and `route assign` stay as they are. The two help texts lose what they
say of a hold, and the strategy fixture loses its key.

Tests: those that check a hold's reason and its owner go. One new case: a build
line whose epic still carries the old key reads `idle`, with nothing of the
key's text on the card or in the JSON.

Verify: `cargo test --test capacity_pipeline --test capacity_card --test
strategy --test wake`, and `rg -n 'capacity.hold|Reason::Held|owner_stated' src
commands` finds nothing, then clippy and fmt.

Commit: `Drop the capacity hold from the card and the pipeline`.

- [ ] **Step 1: the failing case.**
- [ ] **Step 2: the removals, with their tests**; expected: the tests pass and
  the search finds nothing.
- [ ] **Step 3: clippy, fmt, commit.**

#### Task 1.9: a suspended hand that names its wait is waiting

**Covers:** 7

**Files:**
- Modify: `src/wake.rs`, `tests/wake.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The queue's
rules", "The suspended hand" above all, and "The seam with the changes in
flight"; the spec's Design 2, "A suspended hand that names its wait is waiting,
and not gone".

In `hands()`, a claimed bead whose session's state is `suspended` is judged by
its named waits, through the queue module's function for them, with the `known`
the last run kept: any unmet or unknown, no mail; all met, the new
`HandCase::Waited`, whose key is `hand-waited`; none named, `Gone` as today.
The IDs of the beads so judged are kept for the run, as `reported` keeps its
aliases (`#[serde(skip)]`, `None` where the case was skipped), and `dated`
passes over them. A session in any other stopped state, or none at all, is gone
as today. The pass-over of a bead whose record waits for an owner, which stands
before all of this, is not touched, nor is design-desk's of `weforge.wait.on`
where it has landed. The mail names the hand, says that what its bead waited
for has happened, and gives `gc --city <city> session wake <alias>`.

`waits_on_store`, by which a live hand is waiting and not quiet, also reads an
unmet or unknown entry of `weforge.wait.for` as a wait. The mail of a quiet
hand says to record what it waits for, with an edge, `gc weforge-method wait
--for`, or a due date, and no longer offers a bare `blocked`.

`hands` runs before `next`, so an entry it reads for the first time is unknown
at that run and answered in time for the next.

Tests in `tests/wake.rs`: a suspended hand with an unmet edge made after its
claim, with an unmet entry, with an unknown one, with a due date ahead, and
with one wait of two met, is told of by no case; with all met it is told of
once as `hand-waited`, under one key while its mail is open, and neither the
offer nor the overdue mail names it, at the head of the queue or not; a date
and an entry, with the date met first and with the entry met first, on a bead
that is blocked and on one in progress, send one `hand-waited` when both are
met and no dated mail; with `hands` skipped, `dated` calls a blocked bead's
date; a dated check that is no suspended hand's is called as before; a
suspended hand with only the edge its phase bead was made with is gone; a
drained hand and a hand with no session, each with an unmet entry, are gone; a
live hand that works alone and has an unmet entry is not quiet. Where
design-desk has landed, its tests of a hand that waits on its owner across a
start pass unchanged.
`a_hand_waiting_on_a_dependency_whose_session_ended_is_gone` keeps its meaning,
and its session is put in a state other than `suspended`.

Verify: `cargo test --test wake`, then clippy and fmt.

Commit: `Read a suspended hand that names its wait as waiting, and tell the Mayor when the wait is met`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the case and the quiet hand's reading**; expected: the tests
  pass.
- [ ] **Step 3: clippy, fmt, commit.**

#### Task 1.10: one listing of what waits on nothing

**Covers:** 8

**Files:**
- Modify: `src/wake.rs` and the module lost-wakeup-alarm gave `lost`,
  `commands/lost/help.md`, `tests/wake.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The mails"
and "The seam with the changes in flight"; the spec's Design 2, "Telling the
Mayor"; lost-wakeup-alarm's spec
(`docs/superpowers/specs/2026-12-21-lost-wakeup-alarm-design.md` at `f91be196`), sections 4
to 6, and the code its part 1 left.

`gc weforge-method lost` gains a line for each finding of the queue, and
`--json` the same facts:

```text
change  <slug or ->  <class>  <parts or ->  <remedy>
```

With `--json` it also gives `epics`: the ID of every epic at P0 to P3 with no
parent that is not closed, and `change` or `outside`. That is what an audit
compares with the store, since the card prints no ID.

It reads the stores as the card does, closed beads included, so it needs no
answer from the sweep's state. It still takes no lock and writes nothing. A
change with no readable slug prints its epic's store ID in place of the slug,
since the listing is for the Mayor's eyes on the host and prints IDs already.

The case `open-waits` counts the queue's findings, from the reading `next` kept
for the run, with its own beads, in one mail under its one key, every six
hours. The mail gives both counts and the one command. Where the run has no
reading, it tells of its own beads as before, and `next` carries the skip. A
bead that both would name is counted once: where a finding's `beads` hold one
of `open-waits`' own, the finding is left out of the mail's count and kept in
the listing.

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

- [ ] **Step 1: the failing tests, a run whose `next` was skipped among them.**
- [ ] **Step 2: the listing and its help.**
- [ ] **Step 3: the one mail and the named wait**; expected: the tests pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.11: the Mayor's fragment, the hand's prompt, and the documents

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
- **No hold.** Each of these goes or is said another way: `a hold or a lift` in
  `## Your WeForge role`; `hold later parts until their predecessors close`;
  the lever `Hold or push`; the sentence that a hold takes effect at a part's
  close; `hold at the next part's close`; the paragraph on a hold's owner; the
  brainstorm's gate `by holding the city's own work there`; the reason written
  to the store `for a hold or a swap`, which stays for a swap; and the
  briefing's `when holding the city's own work on that provider can make room`.
  Nothing is held. A piece that should wait has something it waits for, and
  recording it takes the piece out of the queue: a blocking edge,
  `gc weforge-method wait --for`, a due date, or the operator's word on a bead.
  A meter that is ahead takes no new piece; that is a choice of pool, made at
  each start, and is written on no bead.
- **The order between parts** (`### The change and its phase beads`). `derive`
  writes it from the plan. For a part whose plan does not say, read the plan
  and record it with `wait --for` or `--for-none`. A part a hand worked is
  closed with `Merged as <commit>`, since that is how a later part's wait is
  met. Where an open task, such as a deploy, keeps the part open, whoever
  merged it records the merge on the part as `weforge.close.merged_commit`, as
  a build's close does, and the deploy is then offered. A delivery's part names
  what it delivers in its order.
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

`tests/fragment.rs`: the capacity section's list loses `hold`,
`weforge.capacity.hold`, and `part's close`, and gains
`gc weforge-method wait`; the briefing's test finds `Next` in place of
`Queues`, and its stored paragraphs, which freeze wording, give way to checks
of the order of the heading, Room, and the program's output, and of the
pointers. New checks: the fragment names `weforge.wait.for`, `Merged as`, and
`Fix batch: `, and nowhere names `weforge.capacity.hold`.

Verify:
`cargo test --test fragment --test prompt --test hand --test pack --test links --test order`,
then clippy and fmt; and
`rg -n 'capacity.hold' template-fragments agents skills commands orders docs/reference.md docs/roadmap.md README.md tests/fragment.rs`
finds only the check that it is absent. Read each `hold` that is left in the
fragment: none may tell the Mayor to keep ready work back.

Commit: `Tell the Mayor to take the next piece, record every wait, and hold nothing`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the fragment.**
- [ ] **Step 3: the hand's prompt.**
- [ ] **Step 4: the documents and the order's comment**; expected: the tests
  pass and the search finds nothing.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.12: the records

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
3. Every open part of every change has been examined against its plan, and
   has its order on record or a named question about it with the Mayor.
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

Charged to a hand that works alone, which carries Tasks 2.2 to 2.4. The
program and the store's own listing must hold the same epics, and not only as
many. In a directory of the change's scratch:

```sh
gc --city <city> bd list --type epic --no-parent \
  --status open,in_progress,blocked,deferred --json -n 0 \
  | jq -r '.[] | select(.priority <= 3) | .id' | sort > in-store
gc weforge-method lost --json --city <city> > lost.json
jq -r '.epics[].id' lost.json | sort > accounted
diff in-store accounted
jq -r '.epics[] | select(.place == "outside") | .id' lost.json
```

The `diff` prints nothing. Look at each epic the last line names, and find that
it has no phase bead of any status. The card's counts are the same two. Then
read three changes of each state against their beads, and the sweep's first
three completed runs for their mails and for any `not answered yet` line.
Record the sweep's run time and its share of partial runs over the day after
the deploy, beside those of Task 2.1. A growth that makes whole runs partial is
a fault, filed as an expedite finding and told to the Mayor. The files stay in
the scratch directory, and the note gives counts and no ID.

Verify: the `diff` is empty; every epic outside has no phase; each change read
agrees with its state; no mail of `next` holds a store ID or a title; the share
of runs that complete is no lower than before.

#### Task 2.3: the order of every open part

**Covers:** 3

The inventory is the card's, which lists every part not closed, whatever its
change's state:

```sh
gc weforge-method capacity --json --city <city> \
  | jq -r '.queue.changes[] | .slug as $s | .parts[] | [$s, .part, .repository, .order] | @tsv'
```

`missing` and `broken` are this task's. `early` parts get their order from
`derive` when their plan is approved. A `lone` part has none to record, and a
`merged` one needs none. A part that already reads `recorded` is read against
its plan too, since an earlier hand may have written it.

For each change, read its plan's table of parts and each part's prose, and
record each part's order with `gc weforge-method wait <part> --for …`, or
`--for-none` where the plan lets it start at once.

- "After Part n merges" is `<n's bead>:merged`. "After Part n is delivered",
  or "once Part n is live", is its deploy task's bead with `:closed`.
- A wait on another change's part names that part's bead. A wait on the
  operator, an owner, or a date is not an entry: it is a due date, or the
  operator's word recorded on a bead that the part then waits for.
- A predecessor that closed with a reason that shows no merge is looked up in
  its repository. Where its work is on the default branch, record the commit
  on it as `weforge.close.merged_commit`, and name it with `:merged`. Where
  there was nothing to merge, name it with `:closed`. Where neither can be
  shown, it is a question.
- Where the plan does not say, or its order was changed since, it is a
  question. All the questions go to the Mayor in one mail, each with the
  answer the hand recommends. The Mayor owns the answer, and the hand records
  it. Until then the part keeps its finding, which is right.

The part's own key is the record of what was decided. Note on Part 2's bead,
by change, how many parts were examined, recorded, corrected, and asked about.

Verify: the inventory shows no part `missing` or `broken` but those on the
Mayor's list, and each of those has its question.

#### Task 2.4: the stranded changes

**Covers:** 4

Take each remaining finding of `gc weforge-method lost` to its remedy. A
missing label is added. A change whose phases are all closed is brought to the
Mayor with the evidence that meets its completion condition, or with what is
missing; closing an epic is the Mayor's. A phase with nobody on it, and a wait
with no name, go to the Mayor in one mail, each with the act the hand
recommends. Accepted findings that the card counts as unplaced are listed for
the weekly review.

A day later, read the inventory and the card again.

Verify: no part is stranded for an unrecorded order, the Mayor's questions of
Task 2.3 answered and recorded among them; every other finding older than a day
is on the Mayor's list with its answer; and the note gives the counts before
and after.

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
| The briefing opens with the card, its first line an instruction, the Room line gone | Task 1.6 and Task 1.11; the Room line with Part 3 |
| Seven days with no change stranded for more than a day | the Mayor's, from Task 2.4's close. At each briefing, at least twice a day, it notes on the epic every entry of `queue.stranded` whose change's state is `stranded` and whose `since` is older than twelve hours, and when it was mended. A day in which the sweep's runs skipped `next` for an hour or more, by the order's history, does not count |
| A part offered within an hour of its predecessor's merge in another scope | the Mayor's, at the first such merge after Task 2.3: the piece's `since` against `weforge.close.merged_at` on the predecessor, or its `closed_at` where the close wrote no such key, noted on the epic |
| A reset taken up one claim at a time; one full window of each pool | after Part 4 |
| A release taken by the audit's step | Part 5 or Part 6 |
| Three fix batches merged, and the weekly review's account of them | from Task 2.1, through the lane of Task 1.4 |
| No text that tells the Mayor to hold work | Task 1.11; the pace text with Part 3 |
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

## The review's round

The plan at aa2420b7 was reviewed on 2026-12-22 by `gpt-6.2-sol` at high
effort, in Codex, read-only, by the run's own record. It read the plan, the
spec, the code, and the stores as they were exported that day, and tried the
author's trial of the rules. Verdict: approvable after revision, with twelve
findings. Each was checked against the code and the stores.

1. **Blocking: a deploy offered before what it delivers has merged.** Taken.
   What a deploy delivers is defined by where it stands. A part with no merge
   on record is settled by first finding what became of its work.
2. **Blocking: the writes of an order.** Taken, and simplified by it. The key
   keeps every entry, edges are written before the key, a key that is there is
   left whole, and the plan's own parts are checked for a circle first.
3. **Blocking: one wait hiding another.** Taken. Every wait is read, `free` is
   defined by the status `open`, malformed and unreadable records have a
   finding, and a change waits only where each of its next steps does.
4. **Blocking: which part a build works.** Taken. It is resolved to the part,
   by the publish's own pointer first, with the rig's occupancy and a park kept
   apart. The card lists every bead and asks nothing.
5. **Blocking: the producer after its consumer, and what a failure leaves.**
   Taken. `next` runs before `open-waits`, reads twice in one run with its
   questions between, and changes the state only once it cannot fail.
6. **Blocking: the suspended hand and design-desk.** Taken. Its forms and its
   pass-over stand, a date on a bead in progress has a teller, and a wake has
   one mail.
7. **Blocking: commits that would not pass alone.** Taken. The callers and
   assertions are named, two tasks are split, and the types carry the beads
   they are made of.
8. **Blocking: part 2's inventory and evidence.** Taken. The card's JSON lists
   every part with its order, membership is compared, and the acceptance
   checks have an owner and a source.
9. **Should-fix: the trial.** Taken. It was written again for the revised
   rules and run over both forms of listing with a fixed clock, ordered
   pieces, and made-up orders. What it did not try is said.
10. **Should-fix: the corrections to the spec.** Taken in part. Each says what
    it changes, and those that change what is shown go to the liaison. The
    order after lost-wakeup-alarm is the Mayor's, by the plan's charge.
11. **Should-fix: the proof of a merge and the commands.** Taken. The reason
    must carry a commit, and each command finds the row it is offered for. A
    phase with no label is no longer offered before it is mended.
12. **Should-fix: mails, holds, and paths.** Taken in part. The privacy test
    is of `next`'s own mails, the overdue mail says what stops the work, and
    each passage on holding is named. The build lock and the scratch directory
    stay: the pack's own public prompt and guide name both.

The same model read the revision at 66afc670 in a second, bounded pass on the
same day, by the run's own record at the same effort. It held one of the twelve
resolved and the rest in part, and brought nine findings:

1. **Blocking: a delivery with nothing named, and a hand's merge.** Taken. A
   delivery's part must name what it delivers, a merge is recorded on a part
   that stays open, and an open build holds its deploy. Declined in one point:
   a part closed without a merge does not hold a deploy that belongs to no
   part, since the close of the build's phase is the Mayor's word on it.
2. **Blocking: an edge removed that something else had made.** Taken. The
   command removes no edge and says which one stays.
3. **Blocking: phases, labels, and unreadable scopes.** Taken. A build's phase
   that is open with its parts done is still offered, and its command names the
   close as one of the acts, since the sweep cannot see closed parts.
4. **Blocking: the lookups' cost and their cache.** Taken.
5. **Blocking: a date beside another wait.** Taken. A suspended hand has one
   teller.
6. **Blocking: the types of Task 1.3.** Taken.
7. **Blocking: the audit's membership and the acceptance evidence.** Taken.
   `lost --json` lists every epic. No history of each run is kept: a finding
   that comes and goes within twelve hours is not what the condition is about.
8. **Should-fix: what the trial shows.** Taken, in the words of its account.
9. **Should-fix: the commands.** Taken for labels. The fix batch's command
   lists the repository's accepted findings, and the Mayor names five of them
   in the charge. The hand reads each again, so another choice does no harm,
   and no command is built for it.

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
