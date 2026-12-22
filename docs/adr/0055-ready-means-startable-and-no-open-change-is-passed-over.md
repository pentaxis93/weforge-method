# 55. Ready means startable, and no open change is passed over

Date: 2026-12-22

## Status

Proposed

Amends [ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md),
whose cases for a meter's room give way to the offer of the next piece, and
[ADR 0026](0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md),
whose hold no longer exists.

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

The design this record decides is
[workflow-deep-dive](../superpowers/specs/2026-12-22-workflow-deep-dive-design.md).
These alternatives were set aside:

- **bd's reference across projects,** `external:<project>:<capability>`. It is
  met only when someone runs `bd ship` for a label on the target after it
  closes, one more step to forget at the place where steps were forgotten, and
  it cannot say that a bead merged.
- **Upstream's gate for a bead in another rig.** Upstream's own gate sweep
  skips it, and it cannot say that a bead merged either.
- **The store's edges alone.** An edge can stand for one of several waits, and
  when it is met it leaves no sign that the others were read.
- **Treating a part with no recorded order as free.** A part would start before
  the part it follows had merged.
- **A program that starts work by itself.** It would need the charge's words and
  the judgment of a failed start, which are the Mayor's
  ([ADR 0026](0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md),
  [ADR 0049](0049-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md)).
- **A hold that keeps ready work back.** The operator decided on 2026-11-28
  that only a real dependency stops work, planned as one, so that every wait
  names something that can be checked.

## Decision

**Ready means startable.** A piece of work is what one start begins, or what
one act of the Mayor's finishes: an expedite finding, a plan, a part's build, a
part worked by a hand, a build phase with no part yet, a part to settle, a
deploy, a suspended hand to wake, or a batch of accepted fixes. A piece is ready
when it can be started now, with nothing it waits for unmet.

**Every open change is accounted for.** The program reads every epic at P0 to
P3 that has no parent and is not closed. One that has or has had a phase bead is
a change; any other is outside the loop, and is counted. Each change is worked,
ready, parked, waiting on something the store can check, with a person, or
stranded. A stranded change, and a record the program cannot read on any
change, is shown with its remedy.

**The order between parts is a key of the one wait record.**
`weforge.wait.for` holds entries, each a bead with what satisfies it,
`<bead>:merged` or `<bead>:closed`, or the word `none`. A bead is merged when it
records its merge commit or is closed as `Merged as <commit>`. `derive` writes
the key from the plan, and `wait --for` states it by hand. For a close within
one scope the store's edge is written beside the entry, so that the key states
the whole order by itself. A part with no record is not offered: it is stranded
until someone who has read its plan records its order.

**The program offers and the Mayor starts.** The capacity card opens with the
next piece and the command that starts it, and the wake's sweep mails the offer
while a piece waits. The Mayor may take another ready piece, and records why. A
hold no longer exists: a piece that should wait has something it waits for, and
recording it takes the piece out of the queue. A suspended hand whose bead names
its wait is waiting, and the Mayor is told when it can be woken.

**The order of the pieces** is, within each class, the lowest priority number
first and then the piece ready longest:

1. Everything at P0, and expedite findings.
2. Changes at P1: those in motion, then those queued.
3. Changes at P2 and P3 that are in motion.
4. One batch of accepted fixes.
5. Changes at P2 and P3 that are queued.

The place of the fix batch is an answer the design gave in the operator's
absence, which the operator may correct: a fix finishes something already
noticed, a new change opens an arc, and one batch at a time bounds it.

## Consequences

The sweep's notices of a meter's room retire for the offer, the notice of work
left ready for a day, and the liaison's notice that nothing is ready.
`gc weforge-method lost` lists the stranded changes beside the waits that name
nothing. A part made before this record carries no order and is stranded until
it is recorded, so a city records the order of its open parts when it takes
this up.

The queue reads what the listings of the stores already carry. A bead they do
not list is looked up, a bounded number each run, and one that cannot be looked
up is unknown and not met.

The wait's key is a departure from upstream, recorded in
[the ledger](../upstream/departures.md). It retires when the store resolves an
edge across scopes and by merge. Which subscription takes the next piece stays
the Mayor's to judge from the card's readings.
