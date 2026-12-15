# 44. The liaison's items are beads of a store of its own behind one command, and its note is removed

Date: 2026-12-14

## Status

Proposed

Amends [ADR 0029](0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md)
on the liaison's commands,
[ADR 0033](0033-a-session-s-continuity-is-gas-city-s-and-the-city-lists-each-departure-from-upstream-with-its-reason.md)
on its continuity, and
[ADR 0037](0037-a-dated-check-carries-its-date-as-the-bead-s-due-date-and-the-wake-s-sweep-calls-it.md)
on the sweep's dated cases.

## Context

The liaison has given instructions about sources it never opened, made
proposals from too little context, and lost threads when orders came fast.
It cannot tell when its context is thin or when unrelated threads have
fragmented it. A continuity note that restates every live thread carries
that load into a fresh session. The operator decided on 2026-12-14 that the
liaison would keep a record of each item in motion and make each product
from the one record it opens for the work in hand.

A scratch store established that bd can serve a store of its own outside
any rig and that a session can reach it by directing bd to its directory.
The city's claim and maintenance machinery enumerate the city's routes,
the city store and the rigs' stores. A store outside these lists stays out
of claim and survives the cleanup of temporary databases. The ordinary
backup and forge bridge also leave it out. The host already archives the
city's backup directory under the Dolt backup lock.

## Decision

Keep the liaison's items as beads in a store at
`<city>/.gc/weforge-liaison/.beads` with prefix `lia`. The item command,
`gc weforge-method item`, makes it explicitly with `item init` and keeps it
outside the city's routing. It records each item and its acts in the
store. Taking up an item opens its record and the sources the command can
read. The liaison opens any other sources it needs before it acts.
Closing an item records why it ended and leaves its history in the store.

Back up the store every six hours under the Dolt backup lock beside the
city's stores in `<city>/.dolt-backup/lia`. The store has no hub and is
published nowhere. The sweep's second dated case reaches the store through
the item implementation. It mails the liaison when a queued or waiting
item's own due time comes, or the Mayor where no liaison runs. That mail
opens the turn the item needs.

Show the liaison a status line at each prompt with its items in hand, counts,
the nearest due titles and evidence of the session's load. The liaison
chooses when to take a fresh start from that evidence. It sets down or
closes the item in hand first, because a restart in the middle of an item
can lose the thread. The fresh-start command asks the controller to restart
only after reading the store and finding no item in hand. The operator may
also call it.

The continuity note is removed. Leave-note captures anything still in
motion that needs an item. A start reads the notebook index, returns any
item left in hand to the queue with a line in its record, and uses the
resulting list to take up one queued item. Before a delivery or planned restart that will
restart the liaison, the Mayor proceeds on the liaison's reply that it
has set down the item in hand.

## Consequences

The record of work in motion survives a fresh start and the next liaison
opens the record of one item. When the writes of completed turns have
succeeded, an unplanned end costs at most the turn in flight. Capturing
what will outlast a turn and judging whether the opened sources are enough
remain the liaison's work.

A city enables the mechanism by running `item init`. Until then the hooks,
backup and sweep case have nothing to act on. The status line and load
hooks are supplied for Claude Code. A liaison on another harness uses
`item list` for the item state until that harness has hooks of its own for
the status line and load.
