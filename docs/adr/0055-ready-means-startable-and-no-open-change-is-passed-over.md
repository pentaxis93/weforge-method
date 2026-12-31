# 55. Ready means startable, and no open change is passed over

Date: 2026-12-22

## Status

Proposed

Amends [ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md),
whose cases for a meter's room give way to one mail for each piece whose last
wait is met, and
[ADR 0026](0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md),
whose hold no longer exists.

Amended 2026-12-31 by [ADR 0079](0079-one-watcher-tells-each-thing-once-and-an-alarm-apart-from-the-city-acts-for-the-mayor.md): the watcher tells of work that can start.

## Context

A city decides over and over what starts next. The Mayor made that decision by
hand, and work fell through between readings: a part whose turn had come was
announced by nothing. The programs that could have said so read a change only
where its epic and phase beads were labeled as they expected, and passed over
every other change without a word. The card and the sweep showed fewer than
half of the city's open changes when this was decided, and a ready change and a
finished one were among those hidden.

The order between a plan's parts stood in the plan's text alone. The store's
blocking edges join beads of one scope, and an edge ends when its bead closes,
while a plan's parts lie in several scopes and a part often waits for another's
merge and not for its close: a part with a deploy task stays open after it
merges. So the store called a part ready while its predecessor was unmerged.

## Decision

**Ready means startable.** A feature's piece of work is its open brainstorm or
plan, or, after them, each open part and each open task straight beneath its
epic. A piece can start when nobody holds it or a bead beneath it and nothing it
waits for is left.

**No open feature is passed over.** The capacity card opens with the pieces that
can start, in order, and then names every other open feature that nobody works
on, with what it waits for.

**The order between parts is a recorded wait.** Within one scope it is the
store's blocking edge. A wait on another scope's bead, or for a merge, is an
entry of `weforge.wait.for`: `<bead>:closed`, `<bead>:merged`, or `none`.
`derive` writes it from the plan and `wait --for` by hand. A part with no order
on record is not among what can start, since it could start before the part it
follows had merged; the card shows it as such.

**The Mayor starts.** The sweep mails the Mayor once of each piece whose last
wait is met, and starts nothing: that would need the charge's words and the
judgment of a failed start. A hold no longer exists, by the operator's decision
of 2026-11-28 that only a real dependency stops work: a piece that should wait
has something it waits for.

These alternatives were set aside: bd's `external:` reference, which is met only
when someone runs `bd ship`, and upstream's gate for a bead in another rig,
which its own gate sweep skips. Neither can say that a bead merged.

The [first design](../superpowers/specs/2026-12-22-workflow-deep-dive-design.md)
also gave each open change a state,
each fault a remedy and each idle day a mail; the Mayor needs only what can
start and what the rest waits for.

## Consequences

Nothing mails that a feature is stuck; the card shows it, and the wake's mail of
beads that wait on nothing covers a bead set aside without a reason. A circle of
waits across scopes is not refused; the card shows its features waiting for each
other. A batch of accepted fixes, a suspended hand to wake and a merged part to
settle are not in the queue.

The wait's key is a departure from upstream, recorded in
[the ledger](../upstream/departures.md). It retires when the store resolves an
edge across scopes and by merge.
