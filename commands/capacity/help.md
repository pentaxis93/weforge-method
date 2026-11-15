# Read the city's capacity card

Show the work in flight, recorded burn, routes, what is running and the
machine's reading so the Mayor can decide what the city can take next.

```sh
gc weforge-method capacity [--json] [--city <path>]
```

`--city` names the city; otherwise `GC_CITY`, which gc sets for a pack command,
must name it. The program reads `capacity.toml` there and the readings and route
state in the directory its `dir` names. It reads the city's planning store and
every rig's once, and the host's `/proc`. It writes nothing and does not refresh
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
  Gated meters show spare without a projection. Old readings show `as of` with
  their time and no computed values. A failed run adds its kind and first failure
  time. Missing reset times are shown as unknown. Times are UTC.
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

## JSON output

`--json` prints one object with the same facts. Its keys are:

- `at`: the current UTC time, to the second.
- `queues`: `briefed` and `queued` counts.
- `pipeline`: six objects with `stage` and `lines`. Each line has `slug`,
  `priority`, `note`, `parts`, `tasks`, `deploy`, and `reason`. Counts have
  `closed` and `total`; a reason has `kind` and `text`.
- `burn`: rows with `label`, `meter`, `state`, `percent`, `gone` (a fraction),
  `projection`, `spare`, `word`, `resets_at`, `as_of`, and `failure`. States are
  `fresh`, `early`, `gated`, `old`, `missing`, and `no_gauge`. A failure has
  `kind` and `since`. Times use the UTC ISO format.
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
