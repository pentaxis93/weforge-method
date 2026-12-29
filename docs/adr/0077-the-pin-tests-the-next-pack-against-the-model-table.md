# 77. The pin tests the next pack against the model table

Date: 2026-12-29

## Status

Proposed

Amends [ADR 0067](0067-a-move-of-the-pack-leads-the-new-routes-in-ahead-of-it.md).

## Context

The city will switch from the policy routes to a model table while its
sessions stay up. The programs that make the switch possible arrive in an
earlier deployment, when the policy routes still run the city. The first
line of the included fragment identifies its writer, including when a
copy of the policy routes sits at the model fragment's path.

Gas City refuses to load a fragment that patches a role absent from the
pack. Leading the next pack's full fragment into the current city has the
same problem in reverse when a pack adds a role.

## Decision

The pin follows the included fragment's writer. With policy routes in
force, [ADR 0067](0067-a-move-of-the-pack-leads-the-new-routes-in-ahead-of-it.md)
continues to govern the move. With the model fragment in force, the pin
installs the next pack over provider-only lines in the scratch city. It
then uses the installed pack's agents to validate the full table before
proposing the move. Its lint and doctor checks use those candidate lines.

Before moving the running checkout, the pin takes the refresh lock and
leaves retired roles out of the fragment. Gas City validates the transition
with both packs. The pin holds the lock through the checkout move so an
ordinary refresh cannot put the retired roles back in the gap. After the
move the pin refreshes on the resulting pack. If the checkout cannot move,
the pin restores and reloads the previous fragment under the lock.

During coexistence, Claude's old admission hook lets its judgement agent
definition bind the model and effort once the model fragment is in force.
The definition is supplied by the resolved provider at session start.

## Consequences

The city can load both packs across the move. During that interval the
agents without a patch use their provider defaults. A later refresh
renders the full fragment for whichever pack is running. The pin can
resume an interrupted move using the city commit it recorded.

The [procedure for a compatible pin move by hand](../delivery.md#a-compatible-pin-move-by-hand)
covers pack changes that keep the current agents. A pack that retires a
role takes the automatic pin's transition.
