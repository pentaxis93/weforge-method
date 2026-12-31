# 53. Mail no session takes, and a wait that names nothing, are told to the Mayor by the wake's sweep

Date: 2026-12-22

## Status

Proposed

It amends [ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md),
whose sweep gains three cases, and
[ADR 0037](0037-a-dated-check-carries-its-date-as-the-bead-s-due-date-and-the-wake-s-sweep-calls-it.md)
on what the sweep reads of a deferred bead. Its mail takes the form of
[ADR 0049](0049-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md).

Amended 2026-12-24 by [ADR 0068](0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md): the three cases are told in the sweep's one letter, as every case is.

Amended 2026-12-31 by [ADR 0079](0079-one-watcher-tells-each-thing-once-and-an-alarm-apart-from-the-city-acts-for-the-mayor.md): the watcher tells of mail no session takes and of a feature or a part set aside with no wait; a session's unread mail and other beads without a wait are told no more.

## Context

A city of sessions works by crossings: one session mails another and waits, or
sets a piece of work aside until something happens. When a crossing is lost,
nothing errors, and the work stops in silence. The operator asked that someone
be told, and decided that this change detects and does nothing more: every
crossing acknowledged, and every wait bounded, is a later change of its own.

The sweep already opened the turn the Mayor or the liaison owes for unread
mail. Nothing told of three other silences:

- mail that a hand or a pool's worker leaves unread, since a hand that waits
  on its bead is never quiet and no case read a worker's mail;
- unread mail whose recipient has gone, since Gas City leaves it where it is
  and its mail sweep closes only mail that was read;
- a bead set `blocked` with nothing blocking it, deferred with no date, or in
  progress with no holder, since nothing in Gas City or bd returns to one.

The operator's standing decision of 28 November 2026 says that only a real
dependency stops work, so every wait names something that can be checked. The
reason is that holds outlived their reasons and stalled the city for a week.
Nothing held the stores to it.

Three other ways were weighed:

- **Reading Gas City's failed nudges.** Gas City withdraws a nudge whose mail
  was read, so a failed nudge for read mail loses nothing, and a mail sent
  without one has none to fail. The mail is what is lost, and its own state
  shows it.
- **A program, an order or a session of its own.** The sweep already reads
  every open bead, the sessions and their records, and holds the keys and the
  time bounds of a watcher's mail. A second reader would repeat them all.
- **Telling the sender.** The sender of such mail has often gone too, and
  ADR 0049 puts the judgment with the Mayor.

## Decision

The wake's sweep gains three cases. Each tells the Mayor and none acts: no case
nudges, wakes, restarts, forwards, archives or changes a bead, since a limit
alone cannot tell a slow session from a gone one.

- `holder-owed`: a session that is a hand, or is assigned an open, in-progress
  or blocked bead, is in no turn and has left mail unread for fifteen minutes.
  A bead the store keeps as a wisp is work held like any other, and a mail is
  none. The mail counts by its own age, since a session's activity does not
  show that it saw it, and whoever sent it. A hand a person works in is left
  out: its mail waits for the person, and a record on any of its beads that
  says a person works in it is enough. A session that is no hand and holds no work is
  left out too, and its mail is told of once it closes. A session that the
  sweep's case of sessions or of hands told of in the same run is not told of
  again, but for a hand with no readable charge, which is another fault.
- `letters`: unread mail, older than the sweep's quiet limit, at none of the
  addresses an open session can receive at, which are Gas City's own: its ID,
  its alias, its earlier aliases and its runtime name. Mail to `human` is a
  person's, read at the person's pace, and is not watched.
- `open-waits`: a bead of any scope, `blocked` or `deferred`, or in progress
  with no assignee, whose wait names nothing and whose last update is older
  than the quiet limit. A wait is named only where a reader that exists
  watches it. For any of the three, that is an open bead that blocks it, or a
  workflow's own bead. For a deferred bead it is otherwise its defer date
  alone, at which bd returns it. For another it is the record
  of a hand's wait; an escalation in the city's scope, which the watchdog attends; or,
  on a blocked bead, a due date, which the dated case reads. The values are
  read, not the presence of a key. Phase beads and epics in progress are left
  out, since their parts hold their state, and so are Gas City's own types of
  bead, which are not work. Open, unblocked work waits to be taken up, which
  is the queue's question and not this one.

The first is one mail for each session and its oldest unread mail. The other
two are one mail each for the whole condition, with a count and no name. The
Mayor acts on the details from the host, where they can be read in scope.
All three repeat no oftener than every six hours.

`gc weforge-method lost` lists each letter and each such wait, for the Mayor's
eyes on the host. The cases and the command use the same functions and the
same quiet limit, so that the count and the list cannot be judged by different
rules. The command writes nothing.

A session that sets a bead aside names its wait in one of these forms. The
hand's prompt and the Mayor's fragment say so. No other record of a wait is
kept: two records of one wait come to disagree, and each needs its own reader.

A notice of a restart is of no use once the time it names has come. The act
that restarts archives the notice's unread copies first, by upstream's archive
filter on the notice's subject, so that a notice never stands as mail that was
lost.

## Consequences

The sweep reads the open mail of every recipient once, in place of the Mayor's
and the liaison's apart, and asks for the deferred beads in the read that gives
it the open ones, so the three cases add no call to a store, with one
exception: `holder-owed` reads a hand's record where the case of hands did not
read it in the same run. A failed read of the mail now skips the owed turns of
both standing sessions, where it skipped one. Of the sweep's cases, only
`open-waits` is given the deferred beads.

The three cases run after every other case, and their mail, their nudges and
the notices of their skips go out after the others', so that no case that was
there before waits on them or loses its time to them. A run that has mail of
both kinds for the Mayor therefore nudges twice.

The read of the beads asks for the store's wisps too, without sessions and
mail, so that a worker that holds only a wisp is seen. It is the same call,
and every other case is given the rows it was given before.

None of the three is a core case, so a run that skips one still counts as
complete for the watchdog.

A bead left `blocked` on nothing by a session that knows what it waits on is
told of as if it did not. That is the rule's cost, and naming the wait ends it.

Upstream has nothing that reports either thing.
[The ledger](../upstream/departures.md) says what would retire the cases and
the command.
