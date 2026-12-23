# Read the city's capacity card

Show the next piece of work that can start and what is stranded, then the work
in flight, each meter's burn as it is now, routes, what is running and the
machine's reading, so the Mayor can decide what the city takes next.

```sh
gc weforge-method capacity [--json] [--city <path>]
```

`--city` names the city; otherwise `GC_CITY`, which gc sets for a pack command,
must name it. The program reads `capacity.toml` there and the readings and route
state in the directory its `dir` names. It reads the city's planning store and
every rig's once, with `bd` itself in each store's directory where the city's
files name the stores (it reads no description or note), and the host's `/proc`.
While it reads them, it reads each provider's meter now, with the reader the
table names for it, the one the hourly meter runs: a reader asks to start no
program once 10 seconds from the card's start have passed, and gives each the
time left to then; scheduling can delay a start or a stop a little past it, and
output a program's children hold after it exits is waited for up to a second
longer. A read that ends past 12 seconds from the card's start shows as a
timeout, and the card does not wait for it. It reads the city's sessions with `gc session
list` beside the meters, under the same bound. It writes nothing: the readings
in `readings.jsonl` are the meter's record of the city's burn, the card adds
none to it, and it repairs no routes.

## What the card shows

The Mayor supplies the `Capacity` heading and the `Room` judgement above this
output. The program starts at `Next`.

### The queue's blocks

The first blocks are read from the same store rows as the rest of the card, by
the queue's rules, which the wake's sweep reads by too.

- `Next`: the first piece of work that can start, as `start` with the feature's
  slug, the part, the repository and the kind; `by`, the command that finds its
  bead and what to do with it; and `then`, the next two pieces and how many
  more are ready. With no piece it says `nothing is ready`, or `nothing is
  ready in what could be read` where the card names something `unreadable:`.
- `Overdue`: the pieces ready for a day or more, the longest first, up to
  five, each with its day and how many features wait on its feature's epic.
- `Stranded`: one entry for each feature and class of finding, with the parts it
  concerns, the day the sweep first found it, and `fix`, its remedy. A feature
  whose epic has no one plain label is named by its title.
- `Features`: the open features counted by state, the open epics outside the
  loop, and the accepted findings whose repository cannot be told.

The times come from the sweep, which records when it first found each ready
piece and each finding. The card reads that record and writes nothing to it.
Where the record is missing, pieces are ordered by their beads' creation,
`Overdue` is left out, and a finding has no day.

A piece is one start, or one act of the Mayor's:

| Kind | It is ready when |
| --- | --- |
| `expedite` | a bead at the stage `expedite` is free |
| `plan` | the feature's brainstorm is done and its plan's phase is free |
| `build` | a part that `derive` made a convoy for is free, its order is recorded and met, and its rig runs no build |
| `hand-part` | the same for a part no convoy tracks, which a hand builds |
| `phase` | the build's phase is free and no part is left or made yet |
| `settle` | a part's work is merged or its tasks are all closed, or a plan's merge has been read |
| `deploy` | a deploy task is free and what it delivers has merged, or one filed on its own in the city's scope is free |
| `wake` | every wait is met that a suspended hand names on the beads it has taken up |
| `fixes` | accepted findings wait and no fix batch is open |

A bead is free when it is `open`, has no assignee, and waits for nothing.
A `plan`, `phase`, `build`, or `hand-part`, and a feature's deploy that is not
in a merged part, also waits while the feature's epic is not `open` or
`in_progress`, or waits for anything but the feature's own deploy tasks.
`build` names the plan and, in a city whose table names kinds, the part, which
the command before it prints. The order is by class, then features in motion
before queued ones, then priority, then the time ready. The classes are the
pieces of features at P0 with the expedite findings; features at P1; features at
P2 and P3 in motion; the fix batch; and queued features at P2 and P3. A `wake`
goes to the head of its class.

Each open epic at P0 to P3 with no parent and a phase bead is a feature, in the
first of these states that holds:

| State | When |
| --- | --- |
| `worked` | a claim of it is live, or a build of it is open and not parked |
| `ready` | it has a piece |
| `parked` | a build of it is parked |
| `waiting` (`waits` in JSON) | each of its next steps waits on something outside it |
| `with a person` (`person` in JSON) | its brainstorm is not closed |
| `stranded` | none of these |

The findings and their remedies:

| Class | What it says | Remedy |
| --- | --- | --- |
| `phase-label` | a phase bead not closed has no `phase:` label, or several; it offers no piece until mended | add `phase:<name>` to the phase's bead |
| `slug-label` | the epic has no plain label, or more than one | leave the epic one plain label, its slug |
| `order` | a part not merged records no order, or delivers and names nothing to deliver | record it from the plan, `wait --for` or `--for-none` |
| `wait-broken` | a wait names a bead that closed unmerged, or that no scope holds | name the right bead, or decide what follows |
| `unreadable` | a scope that may hold beads of the feature was not read | read the scope the card names |
| `no-part` | the build's phase is in progress and no part of it is | close the phase on its merges, or make the parts the plan names |
| `phases-closed` | every phase is closed, and no deploy task or dated check is open | close the epic on its evidence, or file the follow-up with its date |
| `deferred` | the epic is deferred with no date | give it a date, or a wait |
| `idle` | nothing of the feature is worked, ready, or waiting | start its next piece, or record what it waits for |

The first five are shown whatever the feature's state. The other four are shown
only for a stranded feature that has none of the first five.

### The rest of the card

The rest reports facts from these sources:

- `Queues`: the city's phase beads count lines briefed for the operator and
  queued for the city.
- `Pipeline`: every stage, including its zero, in lifecycle order. City epics
  supply the slugs and stages; parts and tasks across the scopes supply progress.
  The stages are `briefed`, `brainstorm`, `queued`, `plan`, `build` and
  `merge`; a feature ends at its merge.
  Build bars count parts, or tasks when there is one part. A proposal waiting for its owner's merge appears in `merge`
  when its current phase records the wait, or a part records it with no open
  task beneath it, and no build of the line runs. A declined part waits there
  even with a round's task open. The line names `plan` or `part <repository>`
  and says when the wait began, or `declined`. A line with a build or a round
  still at work stays in `build`, with a note that a proposal waits.
  A merged part whose round is unsettled says `merged; a round's work is
  unsettled`, in `build` while its task is open and in `merge` afterwards.
  Notes also name a proposal that cannot be watched, an owner's word that
  cannot be read here, or an answer that could not be written. A `merge`
  line is never `parked` or `idle`, and contributes nothing to
  Running. Those reasons continue to explain other build pauses.
- `Burn`: each meter as the card reads it now, or a missing/no gauge row for a
  provider. A row with no time is the meter now: the card read it itself, its
  gauge's own time is within five minutes of the card's, which is when it is
  put together after its reads, and its window resets after both. Claude's and
  Gemini's gauges answer for the moment they are read. It shows used points,
  the window gone, the projection at reset and points to spare, worked at the
  gauge's time. The projection blends the window's rate with the day's, which
  runs from the record's reading of up to a day before, twelve hours before at
  the least. A row that is not the meter now shows `as of` with the time its
  points are from, its date too where it is six days or more before the card's
  or ahead of it, or `as of an unknown time` where a Codex report gives none,
  and nothing worked from them. Codex's meter is the newest report in its ten
  most recently written session files, so a Codex idle for a while reads as of
  its last report, and a window whose reset had passed when it was read reads
  `0%` as of its reset (one that resets while the card reads shows its report
  as of the report's time). A meter whose read fails now, or that a successful
  read leaves out, shows the record's newest reading as of its time, never the
  meter now; a provider with no reading at all shows `missing`, and a meter
  within another that neither the read nor the record holds has no row. A
  failed read adds its kind, `timeout` where it ran past its bound, and `now`,
  or `since` the first failure the hourly meter recorded after its last
  reading; a `missing` row says the same after `missing:`. No reading from the
  record stands in for a meter's present. Gemini's reader answers from one of
  two snapshots about half a point apart, and percents are whole, so a point
  between two reads is not burn: the card draws the day's rate across twelve
  hours at least, where such a point moves the projection by a few points
  (more early in the week), and reads a fall in use as no burn. Times are UTC.
  A meter the table declares within another (`[meters."<meter>"]`, with
  `within` and `use`) shares the enclosing meter's allowance. The card indents
  the contained meter as
  `of it, <name> <used>% of its cap · <use> only · resets <time>`.
  It adds `projected over cap` if the meter is forecast to exceed its own cap.
  The enclosing meter's row gives the pace, forecast and points to spare for
  the allowance. Where the enclosing meter has no row, the line names it in
  place of `it`. The purpose appears when the table supplies one. An old
  reading shows `as of <time>` in place of the warning and reset.
- `Routes`: each group's city model by its capacity class name, plus the standing
  alternate's display name on another provider and its current proof status.
  `set apart` counts role, rig and proof entries
  that select a different model; `gc weforge-method route show` names them.
  Proofs and audits come from the city's store; routes come from `routes.json`,
  using table defaults when absent. Closed proof entries still in that state warn
  by rig and group. A city with one provider has no Routes line.
  In a city whose table names kinds, the line shows each convoy kind's tier
  with each provider's model at it and that model's proof, as `implement:
  middleweight (Sonnet proven, Terra smoke test due)`, and a second `Routes`
  line gives each rig's standing assignment, as `assigned workshop: implement on
  codex (Terra, middleweight, high), review on claude (Sonnet, middleweight,
  high, proof)`: the provider, then the model, the tier it runs at, its effort,
  `moved up` or `moved down` where the Mayor moved the kind a tier, and `proof`
  where an open proof, not the ordinary assignment, gives it. A rig running its
  first proof shows it alone. It names no part or proof task: those are store
  ids. The routes state is read in both shapes, and an unreadable one is named
  as `unreadable: routes`. The proof shown is the one `route` derives: the card
  reads each provider's current harness, so a proof recorded under another
  command or version shows `smoke test due`, and a harness it cannot read is
  a `Routes    warning:` line, its proofs read by effort alone.
- `Running`: the running convoy builds and their rigs, charged hands working
  parts or their tasks, and brainstorms in progress. No count holds them: the
  Mayor judges the machine from the next line.
- `Machine`: the host's one-minute load against its cores, its available memory
  against its total, and whether a Nix build is running in its store. A build
  runs while a child of a `nix-daemon` worker is not itself the daemon: a local
  builder, or a build hook with its `ssh` to a remote builder. A fact the host
  does not give prints as `unknown`, and the card names `machine` unreadable.

An unreadable scope or local input is named after the card as `unreadable:`;
readable scopes still appear. Where the sessions cannot be read, `sessions` is
named so and the queue is read without them: no `wake` is offered, and every
claim counts as live. No store identifiers are printed.

The card decides nothing. The Mayor opens a brainstorm when the brainstorm's
provider's meter has a brainstorm's cost to spare, the table's
`brainstorm_cost`; when that meter projects above the table's `behind`, or the
meter within it for design is near its cap, the Mayor looks more closely
before opening one.

A table that still names a meter with the retired `gated` key is read as that
meter within its provider's, with no use, and every command warns on standard
error that the key is to be replaced by the meter's declaration. A `gated`
that names no scoped meter of a provider in the table is not read, and the
warning says to remove it.

## JSON output

`--json` prints one object with the same facts. Its keys are:

- `at`: the current UTC time, to the second.
- `queue`: the queue's blocks.
  - `next`: `null`, or the first piece with `kind`, `slug`, `part`,
    `repository`, `priority`, `since` and `by`, an array of lines.
  - `ready`: every piece in order, each as `next` without `by`.
  - `overdue`: every piece ready for a day or more, the longest first, each
    with `holds`, how many features wait on its feature's epic.
  - `stranded`: each finding's `class`, `slug`, `parts` (`part`,
    `repository`), `since` and `fix`.
  - `changes`: each open feature's `slug`, `priority`, `state` and `parts`, the
    parts not closed, each with `part`, `repository` and `order`: `recorded`,
    `missing`, `broken`, `lone` (the only part, with no number and so no order
    to record), `early` (its plan is not approved yet) or `merged`.
  - `outside` and `unplaced`: the open epics outside the loop, and the accepted
    findings with no repository that can be told.

  A feature with no one plain label has a null `slug`. The key holds no store
  ID.
- `queues`: `briefed` and `queued` counts.
- `pipeline`: six objects with `stage` and `lines`. Each line has `slug`,
  `priority`, `note`, `parts`, `tasks`, `reason`, and `wait`. Counts
  have `closed` and `total`; a reason has `kind` and `text`. A wait has `what`,
  `since`, `declined`, and `notes`. `what` names `plan` or `part <repository>`
  from the part's `member:` label; `since` is the recorded UTC time or `null`
  if it could not be read; `declined` is a boolean. When several proposals
  wait on one line, `what` lists their names in sorted order, `since` is the
  oldest wait and `declined` records whether any was declined. `notes`
  combines their stable codes, without duplicates, as listed below.
- `burn`: rows with `label`, `meter`, `state`, `percent`, `gone` (a fraction),
  `projection`, `spare`, `word`, `within`, `use`, `resets_at`, `as_of`, and
  `failure`. States are `fresh`, `early`, `old`, `missing`, and `no_gauge`:
  `fresh` and `early` are the meter now, and `old` is a meter shown as of
  `as_of`, the time its points are from (null where its gauge gives none), with
  nothing worked from them. A failure's `since` is the card's own time where
  its read is the first to fail. A meter within another names that meter in
  `within` and its purpose in `use`. Its `projection` and `spare` are null,
  and its `word` is `over` if it is forecast to exceed its own cap and null
  otherwise. Other meters have null `within` and `use`. A failure has `kind`
  and `since`. Times use the UTC ISO format.
- `routes`: `group`, `model` (the city model's capacity class name), `alternate`
  (its display name), `proven` for the alternate, and `set_apart`. A single
  provider, and a table of kinds, give an empty array.
- `kinds`: in a table of kinds, one object per convoy kind with `kind`, `tier`
  and `providers`, each with `provider`, `model`, `effort` and `proof` (`proven`,
  `smoke test due` or `unproven`); an empty array otherwise.
- `assignments`: in a table of kinds, an object by rig, or `city`, holding for
  each kind it stands assigned (`implement`, `review`, `upkeep`) the `provider`,
  the `tier` it runs at after any move, its `model` and `effort`, `move` (`up`,
  `down` or null) and `proof` (true where an open proof gives it); an empty
  object otherwise.
- `warnings`: route warnings and `unreadable: <scope>` messages. JSON remains
  one object even when a scope cannot be read.
- `running`: `builds`, `rigs`, `hands`, `brainstorms`.
- `machine`: `load`, `cores`, `memory_available` and `memory_total` in bytes,
  and `nix_build`, true or false.

Absent optional facts are `null`; stages without lines have empty arrays.
The printed card gives each wait's note codes as words:

| Code | Meaning |
| --- | --- |
| `part-waits` | A proposal waits while the line is in `build`. |
| `merged-unsettled` | A part merged with a round's work unsettled. |
| `merged` | The merge of a hand's or the Mayor's proposal was reported. |
| `unwatchable` | The proposal cannot be read or its owner cannot merge. |
| `word-unread` | The owner is unnamed or is the factory itself. |
| `unanswered` | An answer could not be written. |

## Exit status

`0` the inputs were read and the card printed, a meter that could not be read
now among them, since its row says so; `1` an input or store could not be
read, after the other scopes were read and the card printed; `2` invalid
arguments or an unusable city, table or clock.
