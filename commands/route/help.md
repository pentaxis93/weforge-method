# Show, set and prove the city's role routes

Use the city's capacity table to see which models each group can run, move a
group or one role to a proven model, or open a proving run. The Mayor chooses
the swap and supplies its reason; the command records it on the city's
capacity bead.

```sh
gc weforge-method route show
gc weforge-method route assign <part> [--implement <provider>] [--review <provider>] [--move <kind>=<up|down>] [--reason <text>]
gc weforge-method route assign city [--upkeep <provider>] [--move upkeep=<up|down>] [--reason <text>]
gc weforge-method route set <group|role> <model> --reason <text> [--rig <rig>]
gc weforge-method route prove --rig <rig|city> <group>=<model> [<group>=<model> ...]
gc weforge-method route proved <task> --merge <commit>
gc weforge-method route proved <task> --proposal <id>
gc weforge-method route failed <task> --reason <text>
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused. The table is
`capacity.toml` in that city; its `dir` holds the routes state and fragment.

## Choose a route

`show` lists each group's current model, effort and class range, each model
in that range as proven, due a smoke test with what differs, or unproven, and
any rig or role overrides. It warns of a provider's harness it cannot read;
that provider's pairs are read by effort alone. A role uses the range and
effort of its group.

`set` accepts only a model the table names, within that range, and proven.
A pair stays proven across pin moves. It is refused when unproven or due a
smoke test: its effort or its provider's harness command or version differs
from its newest passing proof's. A proof that recorded no harness is read by
effort alone. A standing model still needs its proof. While a provider's
resume command overrides its model, `set` and `prove` refuse another model of
that provider.

A swap applies to the city unless `--rig` restricts it to one rig. The command
writes the routes state and the complete `routes.toml` fragment by rename,
then runs `gc reload --soft`. Existing sessions keep their model when the
reload can accept the configuration drift; a warning names sessions it could
not keep, which may drain. The command records the swap and reason even when
the reload fails. Its written state and fragment remain for a retry.

`show` reads the saved routes and proofs without writing anything. A route
added by hand to `routes.toml` alone survives a read but does not appear in
the saved routes. A writer rebuilds the fragment from state, replacing such
edits. With a table of groups, writers repair a missing or incomplete
fragment before calling gc because `city.toml` includes it. Writers serialize their
state read, writes and reload through a lock; a lock unavailable for thirty
seconds is a refusal. Keep the included fragment in place.

## In a table of kinds

A table that holds `[policy]` names kinds of work, not groups, and the tool
reads it differently. `show` lists each convoy kind (`implement`, `review`,
`upkeep`) with its tier, each provider's model at that tier with its standing,
each rig's standing assignment and each open proof. A pair's standing is read
by its kind, at the effort of the model's class.

`route set` is refused: moving a group between providers for the city retires
as the Mayor's lever, and `assign` stands in its place.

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
fragment, comments on the part, and reloads softly. It is refused in a table of
today's shape.

The card's `Routes` line shows the same tiers, standings and assignments; see
the [capacity help](../capacity/help.md).

## Run and end a proof

`prove` opens a city-scoped `route-proof` task with the pairs, formula, current
pack pins and each provider's harness, its command and version. It is refused
when a provider's harness cannot be read. It writes temporary entries for those
groups in the named rig, reloads, and prints the formula to sling. It refuses
a rig with an open proof or proof entries still present. All pairs in one
proof use one formula.

While that task is open, every new session of those groups in the rig runs
the proof's models. Sling only the proving part in that rig until the proof
ends; the command prints the sling instruction for the Mayor to carry out.
Other rigs retain their routes.

End a successful proving part with `proved <task> --merge <commit>`, naming
its full forty-hex merge, or with `proved <task> --proposal <id>`, naming the
build's reviewed proposal when the proof passes at `proposed`, before any owner
merges it. Exactly one of `--merge`, `--run` and `--proposal` is taken. The
proposal's identifier is kept whole and is never stored as a merge; `show`
prints `proven by proposal <id>`. Use `failed <task> --reason <text>` when it fails.
Both record the result before closing the task, remove that proof's entries
and reload, exposing the routes beneath them again. A metadata or close
failure retains the proof's entries so the operation can be retried.

The janitor alone can prove in `--rig city`, by a completed order run. End it
with `proved <task> --run <text>` instead of `--merge`; the text names the run
without a meter figure. `--run` is refused for other proofs, and the janitor's city proof takes no
`--proposal`. A janitor city
proof renders its `dog` entry without a rig selector.

`show` warns when a proof's task is closed but its temporary entries remain.
The warning keeps an abandoned override visible; it does not remove it.

## Output

On standard output, the relevant lines precede the routes as `show` prints
them:

```text
set: <group|role> <model>@<effort> for <the city|rig>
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
recorded: capacity <bead>
warning: proof <task> is closed and its entries remain in <rig>
warning: cannot read <provider>'s harness version; its pairs are read by effort alone
refused: <why>
```

This output names store IDs and is for the Mayor. Do not copy it into public
reports or briefings.

## Exit status

`0` done; `1` a command failed, with the later independent steps still run;
`2` invalid arguments or a refusal, such as a model outside its range,
a pair unproven or due a smoke test, a command override or an unavailable lock.
Local argument refusals precede writes; checking proofs through gc can first
repair the fragment the city's configuration needs.
