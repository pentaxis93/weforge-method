# 35. An order that keeps failing reaches the Mayor by the watchdog's read of the event log

Date: 2026-11-22

## Status

Proposed

It supersedes and amends no record. It extends the watchdog of
[ADR 0021](0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md)
by a fifth condition, and applies city-performance's rule that the event log has
one reader in the pack.

Superseded 2026-12-31 by [ADR 0079](0079-one-watcher-tells-each-thing-once-and-an-alarm-apart-from-the-city-acts-for-the-mayor.md): the watcher reads the orders' outcomes, and the alarm watches the watcher.

## Context

When an order's run exits with an error, Gas City records an `order.failed`
event in the city's event log, with the end of the run's output, and labels
the run's tracking bead `exec-failed`. It mails no one. The wake's sweep failed
61 times on 13 November without anyone hearing. The wake failed again from 21
November 03:33Z to 22 November 15:12Z, about 2,700 times on 22 November alone.
Two merges waited five hours, and the operator found the failure by seeing
that no hand was running. A failing order cannot report itself, because the
failure may be in the part that would report. The operator wants the city to
report its own failures, so that no session has to watch for them.

Gas City as pinned has the facts but no report. Each exec run of an order ends
in an `order.completed` or `order.failed` event. `gc doctor`'s
`order-outcome-healthy` check reads those events, flags an order after three
failures in a row, and skips a failure within ten minutes after a controller
start, the window in which exec orders fail spuriously because dispatch begins
before the pack is staged (gastownhall/gascity#3898). That check mails no one.
It reads the whole log on every run, which took 20 seconds on the live 63 MB
log, and it checks only cron and cooldown orders. The wake's orders are
condition orders, so it could not have caught 22 November. The run's tracking
bead holds no output, and `gc order history` gives no outcome in 1.5.1. The
`gc events` API was itself what timed out on 22 November.

The watchdog already runs every five minutes as a separate order. Its own
failure is caught by the dead-man's check, which alerts the operator when no
ping arrives. The pack already has one reader of the event log's tail, which
keeps a cursor across a rotation and fails on a line it cannot read rather
than skipping it.

## Decision

The watchdog's fifth condition, The orders, reports an order whose runs keep
failing to the Mayor, once for each streak.

- It reads `order.completed`, `order.failed` and `controller.started` events
  from the event log's tail through the pack's one reader of the log,
  `crate::events` (moved from `benchmark::events`). It reads the file, not
  `gc events`, so it does not depend on the API that failed. Its first read
  starts at the log's end, as the wake's does, keeping only the last
  controller start from what the log already held.
- It counts by upstream's rule. A completed run ends the order's streak, and a
  failed run adds to it unless it came within ten minutes after a controller
  start. At three failures the Mayor is mailed with `--dedup` on the order and
  the streak's first failure, so one streak gives one mail.
- It covers every order except the watchdog's own, which stays with the
  dead-man's check. Upstream's check leaves out manual and event orders so that
  an abandoned order does not alarm for ever. Mailing once a streak avoids that
  without the restriction, and the wake's condition orders are the ones that
  failed.
- The mail names the order, how long it has failed, its runs and where to read
  them, and what its last failure said. It leaves out Gas City 1.5.1's
  configuration warnings, which hid the cause on 22 November, and the IDs of
  store beads, found by the city's store prefixes and after the word `bead`.
- The condition fails the dead-man's check only when the log cannot be read, a
  mail cannot be sent, or its state cannot be kept. A failing order is the
  Mayor's to handle, not an alert to the operator. The streaks and the cursor
  are kept in `watchdog.json` under `orders`, so that a mail that failed is
  sent by the next run; a watchdog that could not keep them would start each
  run at the log's end and never see a streak, which is why that fails.
- A gap in the log, events lost between the cursor and what the log keeps,
  starts every streak again, since the completion that ended one may be among
  them. A streak with no failure for 30 days is dropped: its order was renamed
  or removed, and a weekly order that fails every week keeps its streak.

## Consequences

An order failing every run reaches the Mayor at the watchdog's first run after
its third counted failure, at most five minutes and a run later, without a
session watching for it. It is mailed again only after a run that completes
and a new streak. A streak that ends before the watchdog's next run is not
mailed, because the order works again; an order that fails three times and
then completes between two of the watchdog's runs, over and over, is not
reported. Read on the live log, the rule would have mailed ten streaks
over 21 and 22 November, each a real failure.

The watchdog's run reads only the log's new lines after its first. That first
read takes 0.6 seconds on the live 64 MB log, within the run's 210 seconds.

The watchdog now reads the event log, so a change to the log's form fails the
condition and so reaches the operator, rather than silencing the report. If
`gc doctor` or Gas City's controller comes to report a failing order itself,
this condition is retired in favour of upstream's report.
