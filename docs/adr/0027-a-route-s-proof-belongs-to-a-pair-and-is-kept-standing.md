# 27. A route's proof belongs to a pair and is kept standing

Date: 2026-11-13

## Status

Proposed

Amends [ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md)'s route rule.

## Context

ADR 0024 requires an audit and a proving run before a new route carries real
work. It treats a change of provider or model as a new route. That leaves a
swap between already proven alternatives needing another audit, while a
proof of one group's settings says nothing about another group's settings.
The capacity card must tell the Mayor whether an alternate can carry work
before its current provider runs out of room.

A proof must describe what actually ran: the group's model and effort, the
formula and the current pins. It must also have a clear boundary when those
inputs change. Keeping a map from individual files to affected groups would
allow narrower invalidation, but an omitted file could leave an obsolete
proof standing with nothing saying so. Proving the standing alternatives
through real work avoids that second map and the cost of synthetic work.

## Decision

The route rule of ADR 0024 is amended in four places.

1. **What makes a route new.** An act is the first use of a formula, a pin
   move that changes a formula, step prompt, check or worker role, or a
   table change that introduces a model or version it did not hold. A swap
   between models already proven on the current pins is not an act.
2. **What a proof belongs to.** A pair is a group on a model at that
   provider's effort for the group. Its proof is through one formula, on
   the pins current when the run merged. It covers the group's roles that
   the formula routes to and holds in every rig on those pins. Each group
   names the formula whose proofs gate its swaps. An act opens a city-scope
   task labelled `route-audit` and leaves every pair unproven. A hand audits
   the path once for that act, for every model within the roles' ranges:
   each step's outputs against its gate and consumers, and its prompt
   against the worker role's authority. Findings are fixed before the sling.
3. **How a proving run ends.** The smallest ready part of real work is
   slung alone in its rig with the named pairs. `route prove` opens the
   `route-proof` task and installs temporary entries for those groups in
   that rig. The part's merge without a hand ends it through `route proved`,
   recording the merge. A run proves a pair of each group it exercises;
   a build can prove its implementing and reviewing pairs together. The
   first run after an act proves the pairs in use, and its close closes
   the audit task. While a proof is open nothing else is slung in its rig;
   other rigs continue on proven pairs, and already running builds continue.
   A failed run leaves its pairs unproven. A prompt and role seam is a pack
   finding whose fix is another act; a model unable to do the work is
   recorded on the proof task. Ending a proof removes its temporary entries
   and reloads, exposing the routes beneath them again.
4. **What stays proven.** The city's table names a standing model on each
   provider for each group. After an act the Mayor proves the standing
   set's other pairs with the next smallest ready parts, a run at a time.
   These are parts the city was going to build, whose proof costs only
   that they run alone in their rigs. A model outside the standing set is
   proven when the Mayor wants it. A provider command override can limit
   the usable standing set until that override is retired.

The test of a proven pair is a closed city-scope task labelled `route-proof`,
with `weforge.capacity.proof.result=proved`, the pair at its effort in
`weforge.capacity.proof.pairs`, and a merge in `weforge.capacity.proof.merge`,
created after the newest task labelled `route-audit`, whatever that audit's
status. The janitor's city-scoped proof alone substitutes a completed order
run with nothing escalated, recorded in `weforge.capacity.proof.run`, for a
merge. This is the test that `route show`, `route set` and the card read.
Proof tasks also record the formula, rig and pins; being in the standing
set does not itself make a pair proven.

An act invalidates every pair, including other groups' pairs. There is no
per-file impact list to maintain or silently omit from. A resumed session's
provider command override is part of the route actually proven: the proof
task records how its start and resume settings differ. Retiring that override
changes what runs and is an act requiring its own audit.

When an alternate is unproven after its audit has been read, the Mayor can
move work and prove it together by using the next smallest ready part as
its proving run. The card shows an unproven alternate plainly. The route
tool warns when a closed proof still has entries in the routes state rather
than silently treating an abandoned override as the normal route.

## Consequences

A proven swap no longer spends an audit and a run merely to use a proof the
city already holds. The Mayor keeps alternatives ready through the standing
set and sees when that readiness has expired.

Broad invalidation spends more proving runs than a per-file rule would.
Those runs advance real parts and avoid a second dependency map whose errors
could invalidate the evidence without invalidating its recorded status.
While the pack changes frequently an alternate may often be unproven; its
visible state lets the Mayor plan the proving run before needing a swap.

The pack's route tool and card supply the proof records and their test. The
Mayor's standing-proof instructions and the city's table must adopt this
rule in their city-capacity parts. ADR 0024's wake decisions remain in effect.
