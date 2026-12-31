# 68. The watch tells what became true in one letter, and names what stands every six hours

Date: 2026-12-24

## Status

Proposed

Amends [ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md),
[ADR 0037](0037-a-dated-check-carries-its-date-as-the-bead-s-due-date-and-the-wake-s-sweep-calls-it.md),
[ADR 0049](0049-the-city-s-watch-is-gas-city-s-the-controller-and-programs-notice-and-the-mayor-judges.md)
and
[ADR 0053](0053-mail-no-session-takes-and-a-wait-that-names-nothing-are-told-to-the-mayor-by-the-wake-s-sweep.md)
on the form of the watch's mail and on the report after a start of the city, and
[ADR 0041](0041-a-pool-worker-keeps-its-turn-while-a-command-runs-and-the-wake-tells-only-of-unattended-work.md)
on what the sweep reads of pool work.

Superseded 2026-12-31 by [ADR 0079](0079-one-watcher-tells-each-thing-once-and-an-alarm-apart-from-the-city-acts-for-the-mayor.md): each thing is told once, and what stands is printed at a start and after a compaction, not mailed again every six hours.

## Context

The sweep sent one mail for each condition, held back while the mail was open
and sent again once it had been read and closed. Sending them took an order of
rounds, a budget for each case and a record of the nudges still owed, and a
burst of quiet hands once held every later case back for forty minutes. The
reader got many mails, and whether one came back depended on whether it had been
closed.

The commonest letter that told nothing was that a hand was quiet while it only
waited: for a check on a lent computer, for a place at a lock, or for a reading.
Its harness shows nothing while such a command runs.

The operator decided on 23 December that code is not kept because it is already
written: each repository holds the least code that does its job and reads
plainly. The watch is written anew from what the Mayor and the waiting sessions
need of it.

## Decision

The sweep's cases only judge. One record holds each thing that was found, by
what it concerns, for as long as it holds. A thing is told when it becomes true,
in one letter to each reader at a run for all that is new. Once anything a
reader was told of is six hours old, the reader's letter names all that still
stands, for a letter read may be lost at a restart or a compaction before it is
acted on. What ends is forgotten, and is new if it begins again. A case that
could not be judged forgets nothing. Two things whose lines read the same are
said once. A letter is kept until it is sent and a
nudge follows it, and is sent again under its own key, which keeps gc from
writing it twice. The doctor's run tells by the same record.

A hand is not quiet while a command it started runs: a process in a process
group apart from its parent's, where both name the hand's session in
`GC_SESSION_ID`, as the harness gives each command it runs. After four hours the
hand is told of all the same, so that a command that hangs hides nothing.

The sweep reads no events. A stalled step and a stranded worker are pool work
that two runs in a row find unattended, which is what decided them already.

The report after a start of the city goes: what it named has its own line, and a
hand that waits on its owner and has no session, which nothing else notices, is
now told of at any run. The mail that a capacity meter has stopped goes, since
the card shows it.

## Consequences

The Mayor gets fewer letters, and each says all that is new. No mail holds a
condition's key, so reading or closing a letter changes nothing about what comes
next, and a standing condition returns in six hours at most, not sooner.

The record's form changes, so the first run after the pack moves tells all that
stands as new.

The rule for a running command reads `/proc`, so it holds on Linux, where the
pack runs. It was seen with Claude Code. A harness that runs its commands in its
own process group, or takes `GC_SESSION_ID` from their environment, is told of as
quiet, as every harness was before. A process that leaves its parent, as a
server a command starts and leaves behind, holds no hand.
