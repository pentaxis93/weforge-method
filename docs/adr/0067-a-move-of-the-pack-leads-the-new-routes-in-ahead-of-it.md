# 67. A move of the pack leads the new routes in ahead of it

Date: 2026-12-23

## Status

Proposed

Amends ADRs [31](0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md)
and [62](0062-the-factory-is-upgraded-at-its-owner-s-command.md).

## Context

In a city whose table holds `[policy]`, every agent's provider, model and
effort come from the routes fragment that `city.toml` includes
([ADR 0038](0038-the-routes-fragment-declares-the-policy-s-providers-and-city-toml-patches-them.md)).
The fragment has an entry for each agent the pack and the city declare. A pin
move and a factory upgrade change the pack under a running city, and the
fragment cannot change in the same step. A controller tick that fell between
the two loaded the new pack with the old routes, and loaded it in silence: a
pack that added an agent of the same name as one the city keeps of its own took
the old entry for that name, and the city's own agent ran on the workspace's
provider.

Two facts of Gas City's loader bound the answer. It reads the included
fragment before it expands the packs. It refuses a whole configuration that
patches an agent it lacks, and among patches of one agent the later stands over
the earlier.

Writing the new routes before the move was rejected: an entry for an agent only
the new pack has fails every load of the old pack, and an entry whose model
changed would restart the old pack's agents on it. Holding the controller still
across the move was rejected: every command loads the configuration too, and a
suspended or stopped city is a change the city does notice.

## Decision

Whatever moves a pack under a running city leads the new routes in ahead of the
move, in `weforge-pin` and in `weforge-upgrade`, a rollback and an upgrade alike.

1. In a scratch copy that holds the new pack, the new routes are rendered and
   loaded as `apply` would load them. What `apply` would fail on moves nothing.
2. Just before the move, the fragment is written with the new routes and,
   ahead of their entries, the old entries for agents they do not name, and a
   soft reload is asked for. Its answer means no load the controller began on
   the old fragment is still running.
3. The pack moves. The new routes are then written alone, or, where the move
   failed, the old fragment is put back.
4. `apply` runs. Where it fails the move fails: it is not reported as done.

A run killed between the writes leaves a fragment that says it was led in. The
pin resumes its move, and the upgrade's next run, before it reads any store,
runs `apply`, which writes the routes of the pack the city then has.

## Consequences

A load the controller makes resolves every agent with a route of the pack it
loads, or of the move, or fails aloud. A command's own load that read the
fragment before the transition was written and expands the packs after the move
is outside this: Gas City reads the two apart, and nothing holds a command back.

A move that adds an agent has a short time, from the write of the transition
fragment until the pack has moved, in which the old pack does not load: the
fragment patches an agent it lacks. The controller keeps its configuration, and
a command run then fails and is to be run again. Gas City offers no way to
write an entry that applies only where its agent is.

A move that drops an agent the fragment routes fails the check of the scratch
copy, which loads the old fragment with the new pack, and nothing moves. That
limit is older than this decision, which does not mend it.

A city whose `city.toml` includes no fragment, or whose table holds no
`[policy]`, moves as it did.
