# Show and resolve the city's model policy

Use the city's capacity table to see which provider, model and effort each
kind of work runs on, and why, and to write them into the routes fragment. A
city's policy takes effect when its `capacity.toml` holds `[policy]`; until then
the program says so and changes nothing.

```sh
gc weforge-method policy show [--city <path>]
gc weforge-method policy resolve <kind> [--provider <provider>] [--city <path>]
gc weforge-method policy apply [--city <path>]
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused.

## Show

`show` prints each kind with its tier, whether the tier is the table's or the
pack's default, its provider tie, roles and formula, the reason it is given,
and the model and effort each provider offers at that tier. It then prints the
policy's `speed` and `second`, and names each agent of the city that no kind
lists, except the hand's, which takes its kind from its charge. An unlisted
agent runs at the research tier. Where gc cannot list the agents it says so
and prints the rest.

A role that matches two or more agents of one scope, a rig or the city, is
refused: `show` names the kind, the role and the agents, and prints no table.
The same name in two scopes is two agents.

## Resolve

`resolve` prints one line, `<kind> <tier> <provider> <model> <effort>`, for a
kind of work. `--provider` names the provider of the session the work runs in,
which an agent keeps whatever its kind's tie. A kind with no model at its tier
on the provider it needs is refused.

## Apply

`apply` writes the routes fragment that `city.toml` includes, so that no agent
of the city runs on a model written by hand. Run it after editing the table.
It lists the city's agents, writes one entry for each at its kind's model and
effort, and reloads softly. The fragment also holds what every session of a
provider is given at its start: the research tier as the floor for an agent
that names no model, the four Claude short names, and the speed and second
model settings the table's `[policy]` makes.

Each entry names the provider the table gives, a kind's tie or else the
city's own, and never the provider the listing shows, which is what an earlier
fragment left. The hand's agent is written at the research tier and names no
provider, since a hand's kind comes from its charge. A provider section is
written only for a provider the city's configuration has.

`apply` prints `wrote: <path>` and `reloaded: soft`, and `unlisted: <agent>`
for each agent no kind lists, which runs at the research tier. A fragment that
names an agent the configuration has since lost stops every command that
loads the city, `gc config show` and `gc agent list` among them; then `apply`
writes the header alone, which loads, reads the configuration and the agents
again, writes the whole and prints `mended: the fragment named an agent the
configuration lacks`. A role that matches two agents of one scope is refused
and the fragment is not written; where the fragment had to be mended first,
the header alone stands, which loads.

## Exit status

`0` done, and also for a city whose table is in today's shape, where the
program says the city has no policy yet; `1` a resolution refused, a role
that matches two agents of one scope, or an `apply` that could not list,
write or reload; `2` a table that cannot be read whole,
whose message names `capacity.toml` and the line, or invalid arguments.

`show` and `resolve` only read the city's configuration; `apply` writes the
fragment and asks gc to reload.
