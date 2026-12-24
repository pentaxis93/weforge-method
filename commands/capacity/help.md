# Read the city's capacity card

Show the work that can start and what every other open feature waits for, then
the work in flight, each meter's burn as it is now, routes, what is running and the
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
timeout, and the card does not wait for it. It writes nothing: the readings in
`readings.jsonl` are the meter's record of the city's burn, the card adds none
to it, and it repairs no routes.

## What the card shows

The Mayor supplies the `Capacity` heading and the `Room` judgement above this
output. The program starts at `Next`.

### The queue

- `Next`: the pieces of work that can start, in order, each with its feature's
  slug, its rig, its bead and the bead's title.
- `Idle`: every other open feature that nobody works on, with the beads and the
  dates it waits for. `an answer` is one its bead's wait record waits for from
  a person. A feature is also here for a part with no order on record, as
  `order not recorded: <part>`: record what the part waits for with `gc
  weforge-method wait`.

An open feature is an epic of the city's at P0 to P3 with no parent. While its
brainstorm or its plan is open, that phase is its one piece. After them, each
part and each task straight beneath the epic is a piece, or the build's phase
where there is none. An urgent finding (`weforge.stage` is `expedite`) and a
deploy task filed on its own in the city's scope are pieces too.

A piece can start when nobody holds it or a bead beneath it, no build works on
it, and it waits for nothing: no blocking edge and no entry of
`weforge.wait.for` is unmet, no due or defer date is ahead, it is neither
`blocked` nor `deferred`, and its epic waits for nothing. A bead is held when it
has an assignee.

The pieces go by priority, urgent findings first; then features in motion before
those not begun; then the oldest bead.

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
  Gemini's gauges answer for the moment they are read. It shows how much is
  used, how much is left and until when, then where the last day's use leads if
  it went on: `used up by <time>` where that is before the reset, or else
  `<points>% unused then`. That use runs from the record's reading of up to a
  day before, twelve hours before at the least, or from the first reading after
  a reset pressed since; with none, the row gives no forecast. A row that is not
  the meter now shows `as of` with the time its points are from, its date too
  where it is six days or more before the card's or ahead of it, or `as of an
  unknown time` where a Codex report gives none, and no forecast. A meter with
  nothing left shows `used up until <time>`, however old its reading is, since
  use does not fall before the reset; for Codex it adds that a run would be
  paid, from the account's credits. Codex's meter is the newest report in its ten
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
  between two reads is not burn: the card reads a fall of one or two points as
  no use, and a greater one inside a window as a reset pressed there. Times are
  UTC.
  A meter the table declares within another (`[meters."<meter>"]`, with
  `within` and `use`) shares the enclosing meter's allowance. The card indents
  the contained meter as
  `of it, <name> <used>% of its cap until <time> · <use> only`, with the same
  forecast and `as of`. Where the enclosing meter has no row, the line names it
  in place of `it`. The purpose appears when the table supplies one. A contained
  meter whose window is shorter than a day, as Gemini's five hours, is shown
  only from 80% used; `--json` always gives it.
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
readable scopes still appear. The queue names beads by their IDs; nothing below
it prints one.

The card decides nothing. The Mayor opens a brainstorm when the brainstorm's
provider has a brainstorm's cost left, the table's `brainstorm_cost`; when that
account would be used up before its reset, or the meter within it for design is
near its cap, the Mayor looks more closely before opening one.

A table that still names a meter with the retired `gated` key is read as that
meter within its provider's, with no use, and every command warns on standard
error that the key is to be replaced by the meter's declaration. A `gated`
that names no scoped meter of a provider in the table is not read, and the
warning says to remove it.

## JSON output

`--json` prints one object with the same facts. Its keys are:

- `at`: the current UTC time, to the second.
- `queue`: `ready`, every piece in order, each with `feature`, `rig` (`null`
  for the city's scope), `bead`, `title` and `priority`; and `idle`, each other
  feature with `feature`, `waits` and `unordered`, its parts with no order on
  record.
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
- `burn`: rows with `label`, `meter`, `state`, `percent`, `left`, `used_up_by`
  (a time) or `unused` (points), `within`, `use`, `resets_at`, `as_of`, and
  `failure`. States are `fresh`, `old`, `missing`, and `no_gauge`: `fresh` is
  the meter now, and `old` is a meter shown as of `as_of`, the time its points
  are from (null where its gauge gives none), with no forecast. A failure's `since` is the card's own time where
  its read is the first to fail. A meter within another names that meter in
  `within` and its purpose in `use`. Other meters have null `within` and `use`. A failure has `kind`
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
