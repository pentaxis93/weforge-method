# 37. A dated check carries its date as the bead's due date, and the wake's sweep calls it

Date: 2026-11-24

## Status

Proposed

Amended 2026-12-14 by [ADR 0044](0044-the-liaison-s-items-are-beads-of-a-store-of-its-own-behind-one-command-and-its-note-is-removed.md): The sweep adds a second dated case that calls the liaison at an item's own due time.

Amended 2026-12-22 by [ADR 0053](0053-mail-no-session-takes-and-a-wait-that-names-nothing-are-told-to-the-mayor-by-the-wake-s-sweep.md): the sweep's read of the beads takes the deferred ones too and gives them to one case alone, which tells of a deferred bead with no defer date and no open bead that blocks it. The dated case still reads none.

It supersedes and amends no record. It adds a case to the wake's sweep of
[ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md).

Amended 2026-12-24 by [ADR 0068](0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md): a dated check is told in the sweep's one letter and named again every six hours while it is due.

Amended 2026-12-31 by [ADR 0079](0079-one-watcher-tells-each-thing-once-and-an-alarm-apart-from-the-city-acts-for-the-mayor.md): the watcher tells of a dated check, once for each date.

## Context

A Mayor makes checks for later dates: a second assessment of a session's work,
a first read of a new record, a follow-up reading. On 23 November three of the
city's checks were found a week and three days past their dates. Each was an
open task whose date was written only in its prose. Nothing reads prose for a
date: the wake reads no such check, and the Mayor's start reads the open
changes, not every open task. A check whose date nobody remembers passes it
unseen.

bd has two date fields that could hold the date:

- A defer date (`--defer`, `bd defer --until`) keeps a bead out of `bd ready`
  until the date, then returns it to ready. That return is silent. A check
  back in ready waits for someone to read ready, which is the failure found.
- A due date (`--due`) records when the bead is due, and `bd list --overdue`
  lists the beads past theirs. It calls no one by itself either.

Two readers could call the check:

- The briefing, which the Mayor gives at its start and on attach. A Mayor can
  run for days between starts, so a briefing that read due checks would still
  see one only at the next start after its date.
- The wake's sweep, which runs every five minutes, reads every scope's open,
  in-progress and blocked beads already for its other cases, and mails the
  Mayor with a nudge. Its mail opens the Mayor's turn whatever the Mayor is
  doing.

## Decision

A check made for a date carries the date as the bead's due date, written with
`--due` when the check is made and moved with `update --due`. The Mayor's
fragment says so, with the reason.

The wake's sweep has a case, `dated`, that mails the Mayor once for each bead,
in any scope, open or blocked, whose due date has come. A bead in progress is
in someone's hands and is not mailed. The mail names the rig, the date and the
bead's title, never its ID, and points to `bd list --overdue` in that scope.
Its subject names a change's slug only where the bead's own record names it,
since a check's one label may be any word.

Its dedup key is the bead and its due date. The mail stays open after it is
read, so while it is open it holds the key and the sweep sends no second mail
for the same date. A check still due whose mail is closed is mailed again,
since it is still unanswered; the Mayor answers a check by closing it or
giving it a new date. A new date is a new key, so a check moved to a later
date is mailed again when that date comes.

Several checks can come due at once, and a send with its nudge has taken most
of a half minute. Once the case has sent one mail, it begins another only
while a send's room is left in its time, and leaves the rest to the next run,
which passes over the mail already open. A backlog is mailed over a few runs
and never counts as a skip, so it cannot raise a false tell that the case is
not being watched.

A bead whose due date the sweep cannot read as a UTC time, or whose ID names
no scope it knows, stops no other check's mail. The case then ends as skipped,
so that three runs in a row tell the Mayor the case is not being watched.
Otherwise a change in how bd writes the date would let every check pass its
date unseen again, the failure this case exists to end.

## Consequences

Any bead with a due date that has passed reaches the Mayor, whoever made it.
A due date in this city means that someone is to be called on that date.

A deferred bead is outside this case, which takes open and blocked beads,
until bd returns it to open. A check that must call on its
date therefore carries a due date and no defer date.

A date given alone is the start of that day. A check whose hour matters is
given a time.

Checks made before this change keep their dates in their prose, or in a defer
date, until the Mayor gives them a due date, and clears a defer date. The
sweep cannot call them until then.
