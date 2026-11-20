# Show and resolve the city's model policy

Use the city's capacity table to see which provider, model and effort each
kind of work runs on, and why. A city's policy takes effect when its
`capacity.toml` holds `[policy]`; until then the program says so and changes
nothing.

```sh
gc weforge-method policy show [--city <path>]
gc weforge-method policy resolve <kind> [--provider <provider>] [--city <path>]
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

## Exit status

`0` done, and also for a city whose table is in today's shape, where the
program says the city has no policy yet; `1` a resolution refused, or a role
that matches two agents of one scope; `2` a table that cannot be read whole,
whose message names `capacity.toml` and the line, or invalid arguments.

Both forms only read the city's configuration.
