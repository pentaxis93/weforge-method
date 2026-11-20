# Read the city's capacity card

Show the work in flight, recorded burn, routes, what is running and the
machine's reading so the Mayor can decide what the city can take next.

```sh
gc weforge-method capacity [--json] [--city <path>]
```

`--city` names the city; otherwise `GC_CITY`, which gc sets for a pack command,
must name it. The program reads `capacity.toml` there and the readings and route
state in the directory its `dir` names. It reads the city's planning store and
every rig's once, with `bd` itself in each store's directory where the city's
files name the stores (it reads no description or note), and the host's `/proc`. It writes nothing and does not refresh
a gauge or repair routes.

## What the card shows

The Mayor supplies the `Capacity` heading and the `Room` judgement above this
output. The program starts at `Queues` and reports facts from these sources:

- `Queues`: the city's phase beads count lines briefed for the operator and
  queued for the city.
- `Pipeline`: every stage, including its zero, in lifecycle order. City epics
  supply the slugs and stages; parts and tasks across the scopes supply progress.
  Build bars count parts, or tasks when there is one part; deploy bars count
  deploy tasks. Waiting notes and `parked`, `held:` or `idle` explain a pause.
- `Burn`: each meter in `readings.jsonl`, or a missing/no gauge row for a provider.
  It shows used points, the window gone, projection at reset and points to spare.
  Old readings show `as of` with their time and no computed values. A failed run
  adds its kind and first failure time. Missing reset times are shown as
  unknown. Times are UTC. A meter the table declares within another
  (`[meters."<meter>"]`, with `within` and `use`) is a share of that meter's
  capacity, not capacity beside it: it is indented under the meter it is part
  of, as `of it, <name>  <used>% of its cap · <use> only · resets <time>`, with
  no window gone, projection, points to spare or word. Where that meter has no
  row, the line names it in place of `it`; where the table gives no use, the
  use is left out; an old reading shows `as of <time>` in place of its reset.
- `Routes`: each group's city model by its capacity class name, plus the standing
  alternate's display name on another provider and its current proof status.
  `set apart` counts role, rig and proof entries
  that select a different model; `gc weforge-method route show` names them.
  Proofs and audits come from the city's store; routes come from `routes.json`,
  using table defaults when absent. Closed proof entries still in that state warn
  by rig and group. A city with one provider has no Routes line.
- `Running`: the running convoy builds and their rigs, charged hands working
  parts or their tasks, and brainstorms in progress. No count holds them: the
  Mayor judges the machine from the next line.
- `Machine`: the host's one-minute load against its cores, its available memory
  against its total, and whether a Nix build is running in its store. A build
  runs while a child of a `nix-daemon` worker is not itself the daemon: a local
  builder, or a build hook with its `ssh` to a remote builder. A fact the host
  does not give prints as `unknown`, and the card names `machine` unreadable.

An unreadable scope or local input is named after the card as `unreadable:`;
readable scopes still appear. No store identifiers are printed.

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
- `queues`: `briefed` and `queued` counts.
- `pipeline`: six objects with `stage` and `lines`. Each line has `slug`,
  `priority`, `note`, `parts`, `tasks`, `deploy`, and `reason`. Counts have
  `closed` and `total`; a reason has `kind` and `text`.
- `burn`: rows with `label`, `meter`, `state`, `percent`, `gone` (a fraction),
  `projection`, `spare`, `word`, `within`, `use`, `resets_at`, `as_of`, and
  `failure`. States are `fresh`, `early`, `old`, `missing`, and `no_gauge`. A
  meter within another names that meter in `within` and its use in `use`, and
  its `projection`, `spare` and `word` are null; `within` and `use` are null
  for any other meter. A failure has `kind` and `since`. Times use the UTC ISO
  format.
- `routes`: `group`, `model` (the city model's capacity class name), `alternate`
  (its display name), `proven` for the alternate, and `set_apart`. A single
  provider gives an empty array.
- `warnings`: route warnings and `unreadable: <scope>` messages. JSON remains
  one object even when a scope cannot be read.
- `running`: `builds`, `rigs`, `hands`, `brainstorms`.
- `machine`: `load`, `cores`, `memory_available` and `memory_total` in bytes,
  and `nix_build`, true or false.

Absent optional facts are `null`; stages without lines have empty arrays.

## Exit status

`0` the inputs were read and the card printed; `1` an input or store could not
be read, after the other scopes were read and the card printed; `2` invalid
arguments or an unusable city, table or clock.
