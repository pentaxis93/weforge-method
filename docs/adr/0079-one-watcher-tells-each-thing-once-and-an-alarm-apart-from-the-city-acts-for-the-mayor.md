# 79. One watcher tells each thing once, and an alarm apart from the city acts for the Mayor

Date: 2026-12-31

## Status

Proposed

Takes the place of [ADR 0068](0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md) and of [ADR 0035](0035-an-order-that-keeps-failing-reaches-the-mayor-by-the-watchdog-s-read-of-the-event-log.md).

Amends [ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md), [ADR 0037](0037-a-dated-check-carries-its-date-as-the-bead-s-due-date-and-the-wake-s-sweep-calls-it.md), [ADR 0041](0041-a-pool-worker-keeps-its-turn-while-a-command-runs-and-the-wake-tells-only-of-unattended-work.md),
[ADR 0049](0049-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md), [ADR 0053](0053-mail-no-session-takes-and-a-wait-that-names-nothing-are-told-to-the-mayor-by-the-wake-s-sweep.md) and [ADR 0055](0055-ready-means-startable-and-no-open-change-is-passed-over.md): what
each has the wake's sweep, its closed-bead order or the watchdog read and tell,
the watcher reads and tells, but for what is let go below.

## Context

Four programs watched the city, each with a state, a rhythm and a letter of its
own: the wake, the watchdog, the benchmark's watch and the liaison's own. They
came to about 5,900 lines. The same stop was told by two of them, and what stood
was told again every six hours, so that letters were read past. A stop none of
them knew was told by nobody: a feature lay ready for five days because a part
lacked a label.

All four ran inside the city or beside the session they watched. When the
supervisor answered 404 for hours, the orders skipped quietly and nothing rang.
Whether a session had stopped was guessed from the silence of its terminal,
which a long test shares with a session that hangs.

## Decision

**One watcher.** `weforge-watch`, an order of the city, reads everything once
every five minutes. It tells the Mayor or the liaison, in one letter each, what
became true since the last run, and it tells each thing once. What still stands
is not mailed again: a session's start hook prints it at a start and after a
compaction, which is where a letter that was read gets lost, and `gc
weforge-method watch` prints it at any time. The watcher also keeps the
proposals' clock. It restarts nobody.

**One alarm.** `weforge-alarm` runs from a timer of the host, every two minutes
and not by the city, and judges three things alone: the Mayor, the liaison and
the watcher. It nudges the first two, restarts a Mayor that takes no mail or is
gone, tells the other of the two, and rings the operator when that did not help.
It asks the city's store nothing, since a store that hangs is one way for a
Mayor to stop. A check outside the machine rings when the alarm itself stops.

**The harness says whether a session has stopped.** Claude Code and Codex each
write when a turn began and ended. A session whose harness says nothing that can
be read is unknown, and is never called stopped.

**What could not be read is told.** A case the watcher cannot judge keeps what
it told and is itself told after 15 minutes. A run that judged leaves a record:
when the last useful run ended, how far the event log was read and what could
not be judged. The alarm sets that record beside the event log.

[The design](../superpowers/specs/2026-12-27-one-watcher-design.md) gives each
case, limit and choice, with the option not taken.

## Consequences

A Mayor that reads a letter and forgets it without a restart is not reminded.
Work that lies startable while nothing starts for three hours is told of, and the
list is there to ask for.

A build's end is told up to five minutes later than when the controller ran a
check for it at every pass.

These are told by nobody any more: mail that a session holding work leaves
unread, a bead other than a feature or a part set aside with no wait, a start of
the city, a failing check of `gc doctor` once
`wake-doctor` goes, a hook that timed out, the count of supervisor exits, and a
paid pool that refuses calls.

A new harness needs a reader before its hands are watched, and one that changes
the form of its files leaves its sessions unknown until the reader follows.

The old programs stay installed until the Mayor and the liaison have relied on
the two for seven days. Until then the way back is an edit of the city's
settings, and no two owners act at once.
