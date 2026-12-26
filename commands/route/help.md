# Show, assign and prove the city's routes

Use the city's capacity table to see which models each convoy kind can run,
choose the providers a part's build or the city's upkeep runs on, or open and
close a proving run.

```sh
gc weforge-method route show
gc weforge-method route assign <part> [--implement <provider>] [--review <provider>] [--move <kind>=<up|down>] [--reason <text>]
gc weforge-method route assign city [--upkeep <provider>] [--move upkeep=<up|down>] [--reason <text>]
gc weforge-method route prove --rig <rig|city> <kind>=<model> [<kind>=<model> ...]
gc weforge-method route proved <task> --merge <commit>
gc weforge-method route proved <task> --run <text>
gc weforge-method route failed <task> --reason <text>
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused. The table is
`capacity.toml` in that city; its `dir` holds the routes state, and the
fragment is `routes.toml` at the city's root where `city.toml` includes it, or
in that `dir` otherwise.

## Show and assign

`show` lists each convoy kind (`implement`, `review`, `upkeep`) with its tier,
each provider's model at that tier with its standing (proven, due a smoke test
with what differs, or unproven), each rig's or `city`'s standing assignment,
and each open proof. It warns of a provider's harness it cannot read; that
provider's pairs are read by effort alone.

A pair is a kind of work on a model line, and its standing is read at the effort
of the model's class. A line is a provider's releases of one family. The family
is read from the model ID for the providers whose releases `models-current`
compares; any other model's ID is a line of its own. `[1m]` makes no difference.
A pair stays proven across pin moves and across its line's releases: once
`capacity.toml` names a newer release, it holds the proofs of the one before. It
is refused when unproven or due a smoke test: its effort or its provider's
harness command or version differs from its newest passing proof's. A proof that
recorded no harness is read by effort alone. A proof recorded under the older
`janitor` name is read as `upkeep`.

The `wake-doctor` order tells the Mayor when a line in the table has a newer
release in the lists `models-current` reads, and names it again every six hours
until the table names it. The [policy help](../policy/help.md) says how to take
one.

`assign` chooses the providers a part's build runs on. The part's rig is the
rig its id's prefix names; `city` assigns upkeep, and names its provider with
`--upkeep` where no reading is fresh. Where the Mayor names a provider with
`--implement`, `--review` or `--upkeep`, or a one-tier move with `--move`,
`--reason` is required. Otherwise the providers are chosen by what each account
has left: implement on the provider with the most, review on another, both on
one where the city holds one provider, and nothing chosen, with the Mayor asked
to name the providers (for the city, the upkeep provider), where no meter is
fresh. A rig whose assigned build is running keeps its assignment. Only then
are the chosen models read through their standing: where one is unproven or due
a smoke test, `assign` prints the `route prove` to run for that pair and
changes nothing. Otherwise it writes the assignment to the routes state and the
complete `routes.toml` fragment by rename, comments on the part, and runs
`gc reload --soft`. Existing sessions keep their model when the reload can
accept the configuration drift; a warning names sessions it could not keep,
which may drain. When a reload fails, the written state and fragment remain for
a retry.

A Codex run past the account's allowance is paid from its credits. So before
`assign` leaves a build or the upkeep on an assignment, chosen, named or
standing, and before `prove` opens a proof, each works out what that work's
agents would run on, open proofs over assignments over the table, as this
program writes them: it does not read a hand's edit of the fragment or an
override included after it. Where one would be on Codex, or the assignment
itself names Codex, which outlasts a proof standing over it, it asks Codex's
app-server for the account's limits, which runs no agent, and while the answer
says ordinary use is not allowed it refuses and changes nothing, whether or
not another provider could take the work. Where no answer comes within ten
seconds, it goes on. Nothing asks when a session of a build starts, so where
the allowance runs out after this check, a build routed to Codex still starts
its workers there. `proved` and `failed` uncover the routes beneath a proof
without asking, and every writer publishes the other rigs' routes as they
stand.

`show` reads the saved routes and proofs without writing anything. A route
added by hand to `routes.toml` alone survives a read but does not appear in
the saved routes. A writer rebuilds the fragment from state, replacing such
edits. Writers serialize their state read, writes and reload through a lock; a
lock unavailable for thirty seconds is a refusal. Keep the included fragment in
place.

The card's `Routes` lines show the same tiers, standings and assignments; see
the [capacity help](../capacity/help.md).

## Run and end a proof

`prove` opens a city-scoped `route-proof` task with the pairs, formula, current
pack pins and each provider's harness, its command and version. It is refused
when a provider's harness cannot be read, when the provider is absent from the
resolved city configuration, or while a provider's resume command overrides its
model to another model of that provider. It writes temporary entries for those
kinds in the named rig, reloads, and prints the formula to sling. It refuses a
rig with an open proof or proof entries still present. All pairs in one proof
use one formula.

While that task is open, every new session of those kinds in the rig runs the
proof's models. Sling only the proving part in that rig until the proof ends;
the command prints the sling instruction for the Mayor to carry out. Other rigs
retain their routes.

End a successful proving part with `proved <task> --merge <commit>`, naming
its full forty-hex merge. Use `failed <task> --reason <text>` when it fails.
Both record the result before closing the task, remove that proof's entries
and reload, exposing the routes beneath them again. A metadata or close
failure retains the proof's entries so the operation can be retried.

`upkeep` alone can prove in `--rig city`, by a completed order run. End it
with `proved <task> --run <text>` instead of `--merge`; the text names the run
without a meter figure. `--run` is refused for other proofs.

`show` warns when a proof's task is closed but its temporary entries remain.
The warning keeps an abandoned override visible; it does not remove it.

## Output

On standard output, the relevant lines precede the routes as `show` prints
them:

```text
assigned: <rig|city> implement <model>@<effort> on <provider>, review <model>@<effort> on <provider>
meter: <provider> <word>
stands: <rig> runs <part's build>; the new build runs on it
one model: <why>
prove: route prove --rig <rig> <pairs>
recorded: <part>
opened: route-proof <task>
sling: <formula> in <rig>, alone, until the proof ends
closed: route-proof <task> <proved|failed>
removed: proof entries in <rig>
reloaded: soft
warning: proof <task> is closed and its entries remain in <rig>
warning: cannot read <provider>'s harness version; its pairs are read by effort alone
warning: the reload could not keep <sessions>; they may drain
refused: <why>
```

This output names store IDs and is for the Mayor. Do not copy it into public
reports or briefings.

## Exit status

`0` done; `1` a command failed, with the later independent steps still run;
`2` invalid arguments or a refusal, such as an unknown kind or model, a
used-up Codex account, a command override or an unavailable lock.
