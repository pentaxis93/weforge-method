# 27. A route's proof belongs to a pair and is kept standing

Date: 2026-11-13

## Status

Proposed

Amends [ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md)'s route rule.

Amended 2026-12-22 by [ADR 0052](0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-and-refused-at-the-harness-s-doors.md): a pair is a kind of work on a model at its tier's effort; a group's range and the table's standing set retire, a kind's tier on each provider being what stands ready; a table of kinds refuses `route set`, which there no longer reads the proof test; and a proof recorded for a group is read as its kind's.

Amended 2026-12-25 by [ADR 0070](0070-a-model-line-takes-its-newest-release-and-keeps-its-proof.md): a pair is a kind of work on a model line rather than on one release, so a newer release of a proven line is proven once the table names it; a change of effort or of the harness still makes the pair due a smoke test.

## Context

ADR 0024 introduced an audit and a proving run before a new route carried
real work. Treating every change of provider or model as a new route made
swaps between already proven alternatives need another audit, while a proof
of one group's settings said nothing about another group's settings. The
capacity card must tell the Mayor whether an alternate can carry work before
its current provider runs out of room.

A proof must describe what actually ran: the group's model and effort, the
formula, the pins and the provider's harness. Proving standing alternatives
through real work avoids the cost of synthetic work. Invalidating every pair
on a pin move avoids a per-file impact map whose omissions could leave an
obsolete proof standing, but repeatedly leaves proven capacity idle while
the pack changes.

The operator decided that this rule no longer holds a model back on a pin
move, ahead of `declared-wiring`, which replaces the rule. Idle subscription
capacity defeats the city's capacity target. The accepted cost is that wiring
at a new pin goes unchecked for a model until a build runs on it: a build may
park where the model reads a prompt's wiring differently. The gates show it
and the work goes to another model. Real builds' gates and the Mayor's record
of parks and failures measure model quality instead of proving it again at
each pin move.

## Decision

The route rule of ADR 0024 is amended in four places.

1. **What makes a pair due a smoke test.** A pair is due when its effort
   in the table or its provider's harness command or version differs from
   its newest passing proof's. A new model or model version in the table
   is a new pair, unproven until its first passing run. A pin move marks no
   pair, even when it changes a formula, step prompt, check or worker role.
2. **What a proof belongs to.** A pair is a group on a model at that
   provider's effort for the group. Its proof is through one formula, on
   a provider's harness, its command and that command's version. It covers
   the group's roles that the formula routes to and holds in every rig.
   Each group names the formula whose proofs gate its swaps. The `pin`
   order opens a city-scope task labelled `route-audit`, naming the changed
   paths and pins, and mails the Mayor. The audit is information for the
   Mayor and holds no pair back and nothing slung. Where a build parks on
   wiring the move changed, a hand audits that path: each step's outputs
   against its gate and consumers, including which bead, key or file they
   read, and its prompt against the worker role's authority on each model.
   It fixes what it finds and lists what it read in the task's notes.
3. **How a proving run ends.** The smallest ready part of real work is
   slung alone in its rig with the named pairs. `route prove` opens the
   `route-proof` task and installs temporary entries for those groups in
   that rig. The part's merge without a hand ends it through `route proved`,
   recording the merge. A run proves a pair of each group it exercises;
   a build can prove its implementing and reviewing pairs together. The
   proof records the pins and each provider's harness. While a proof is
   open nothing else is slung in its rig; other rigs continue on proven pairs,
   and already running builds continue.
   A failed run changes no pair's standing. A prompt and role seam is a pack
   finding; a model unable to do the work is recorded on the proof task.
   Ending a proof removes its temporary entries
   and reloads, exposing the routes beneath them again.
4. **What stays proven.** The city's table names a standing model on each
   provider for each group. The Mayor proves standing pairs that are due a
   smoke test or unproven with the next smallest ready parts, a run at a time.
   These are parts the city was going to build, whose proof costs only
   that they run alone in their rigs. A model outside the standing set is
   proven when the Mayor wants it. A provider command override can limit
   the usable standing set until that override is retired.

The newest passing proof of a pair governs: the latest-created closed
city-scope task labelled `route-proof`, with
`weforge.capacity.proof.result=proved`, the pair in
`weforge.capacity.proof.pairs`, and a valid merge in
`weforge.capacity.proof.merge`. The janitor's city-scoped proof alone
substitutes a completed order run with nothing escalated, recorded in
`weforge.capacity.proof.run`, for a merge. The model must still be within
its group's range. Compare its recorded effort and each provider's harness
in `weforge.capacity.proof.harness` with the current table and harness.
No difference means proven; a difference means due a smoke test, with what
differs; no passing proof means unproven. A proof that records no harness
is read by its effort alone. An unreadable current harness also compares
by effort alone, with a warning; opening a proof requires a readable harness.
This is the test that `route show`, `route set` and the card read. Proof
tasks also record the formula, rig and pins, but no audit or pin is compared.
Being in the standing set does not itself make a pair proven.

No act invalidates a pair. The gates of real builds and the Mayor's record
of parks and failures stand where invalidation stood. A provider command
override can limit the usable set; the proof task records how its start and
resume settings differ.

When an alternate is unproven or due a smoke test, the Mayor does not wait for
a proof but moves work and proves it together, using the next smallest ready
part as its proving run. The card distinguishes a proven alternate, one due a
smoke test and one unproven. The route tool warns when a closed proof still has
entries in the routes state rather than silently treating an abandoned override
as the normal route.

## Consequences

A proven swap no longer spends an audit and a run merely to use a proof the
city already holds. A pin move no longer leaves an alternate unproven. The
Mayor keeps alternatives ready through the standing set and sees when a
changed harness or effort calls for a smoke test.

The wiring at a new pin is unchecked for a model until a build runs on it.
A build may park where a model reads a prompt's wiring differently; the
gates show it, the work goes to another model, and a hand audits the path.
The audit informs the Mayor without holding another pair or sling back.

The pack's route tool and card supply the proof records and their test. The
Mayor's standing-proof instructions and the city's table must adopt this
rule in their city-capacity parts. ADR 0024's wake decisions remain in effect.
