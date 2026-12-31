# 49. The city's watch is Gas City's: the controller and programs notice, and the Mayor judges

Date: 2026-11-30

Numbered 0038 until 2026-12-19, when it took the next free number, since an
earlier record already held 0038.

## Status

Proposed

It amends [ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md):
the crash wake's order retires, the wake for a finished build keeps its
condition order and its cursor with the reason now in the ledger, and one key
for a condition replaces a key for each episode. It cites
[ADR 0033](0033-a-session-s-continuity-is-gas-city-s-and-the-city-lists-each-departure-from-upstream-with-its-reason.md)
for the ledger, and
[ADR 0035](0035-an-order-that-keeps-failing-reaches-the-mayor-by-the-watchdog-s-read-of-the-event-log.md)
for the condition that tells the Mayor of an order that keeps failing.

Amended 2026-12-11 by [ADR 0041](0041-a-pool-worker-keeps-its-turn-while-a-command-runs-and-the-wake-tells-only-of-unattended-work.md): the sweep tells of a stalled step or a stranded worker only when its work is unattended at two runs in a row, and a pool worker keeps its turn while a command runs.

Amended 2026-12-24 by [ADR 0068](0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md): one letter to each reader replaces one key for each condition, and the report at a start of the city goes.

Amended 2026-12-31 by [ADR 0079](0079-one-watcher-tells-each-thing-once-and-an-alarm-apart-from-the-city-acts-for-the-mayor.md): one watcher and one alarm take the place of the wake, the watchdog and the benchmark's watch.

## Context

A session or a piece of work in the city can stop at any moment, and much of
that was noticed only when the operator looked. On 19 November a hand waited
17 minutes on a permission prompt until the operator opened its view. The
change's charge, [native-watch](../superpowers/specs/2026-11-20-native-watch-design.md),
is that the city's watch works the way upstream Gas City designs it: the city
notices when a session or a piece of work stops, announces a restart before it
happens, and recovers what a stop cut off.

Gas Town, upstream's pack, has a watch of agents: a Deacon that patrols the
city, a Witness for each rig, Dogs that carry out a warrant, and a Boot that
watches the Deacon. Gas City's own documents call them optional. Gas Town's own
record shows what the shape costs: its Witness's patrol loop died silently for
14 to 63 hours until a program was added to watch it, and an earlier Boot was
started again about 500 times an hour. Built for this city, the roles would add
three or four standing sessions that draw on the subscriptions at every hour,
and prompts of WeForge's own to keep. Imported as shipped, their patrols look
for witnesses, refineries and polecats the city does not run.

[ADR 0024](0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md)
built the city's own watchers before this reading was made. Three of its
mechanisms do not fit it. Its crash wake relied on `session.crashed`, which
upstream raises only for a pane that outlives its agent process, so it heard
almost no session that died. Its sweep read a hand from a record the Mayor wrote
as metadata on a bead, where upstream's own record of a hand's work is the
bead's assignment. And it made a new key for each episode, so that a standing
condition was mailed once and never again. Upstream's form for a watcher that
finds the same condition at every run is one stable key: `gc mail send` drops a
send while an earlier mail with that key is open, and the controller's mail
sweep closes a mail that was read and was sent more than an hour before, so the
condition comes back if it still stands.

## Decision

The city's watch is Gas City's. The controller and programs notice, the Mayor
judges, and a person hears only what the Mayor cannot act on.

The pack's watchers, `weforge-wake` and `weforge-watchdog`, read upstream's own
signals wherever one exists, and tell in upstream's form: mail to the Mayor or
the liaison with a dedup key, and a nudge after it. Where upstream records a
condition and announces it to no one, as for a session in quarantine, held for a
rate limit or failing to start, a stranded worker, a stalled step, a prompt that
waits and a city's start, the sweep reads the record and tells.

The city runs no patrol agent: no Boot, Deacon, Witness or Dog. Their work lies
where [the ledger](../upstream/departures.md) says. The one session the Mayor
cannot judge is itself, and for it the same ladder runs as a program: a nudge
when a turn is owed, a restart, and the outside check.

It amends ADR 0024 in three places.

- The crash wake's order, `wake-crashed`, retires. The sweep's cases read what
  upstream records without announcing, which a crash event does not.
- The wake for a finished build keeps its condition order, `wake-closed`, and
  its cursor in the event log. Upstream's event trigger writes its cursor before
  the order's program runs and passes the program no event, so a failed run
  loses its events and the program needs a cursor all the same. The reason is
  in the ledger, with the request to upstream that would retire the order.
- A mail holds one key for its condition, with no time in it, in place of a key
  for each episode. A standing condition is not mailed again while its mail is
  open, and comes back once upstream's mail sweep has closed the mail after it
  was read. A build's end is
  an event and not a condition, so `wake-closed` keeps its key for each
  incident.

The sweep also reads a hand from the bead assigned to its alias and from the
charge's record, a comment on that bead, in place of the Mayor's metadata
`weforge.charge.hand` and `weforge.charge.at`, which no program writes or reads.

The ledger, `docs/upstream/departures.md`, holds each departure this change
keeps with its reason and what would retire it, as ADR 0033 decided; this
change adds to it the departures kept, what the city adds where upstream has
nothing, and upstream's optional layer not taken.

The doctor's order, `wake-doctor`, runs the checks of `gc doctor` that bear on
the watch and leaves out `order-outcome-healthy`. The watchdog's condition "The
orders", which ADR 0035 added, reads the same events from the log's tail and
tells the Mayor once for each streak of three failures. Run in both, the same
failing order would be mailed twice, by two keys.

## Consequences

The sweep tells the Mayor of more than it did: a session that does not come
back, a stalled step, a stranded worker and a city's start, each by one key for
its condition. A prompt that waits is told to its owner, and the command
`gc weforge-method prompt` reads it and answers it, so that the answer is
a person's or the Mayor's and no program's.

A crashed pool worker is restarted by the controller. A hand that is killed is
read by the sweep as gone or quiet, as ADR 0024 already held, since the crash
event alone does not report it.

The Mayor's role, the liaison's prompt and the hand's prompt say what a planned
restart is and who answers a prompt. The texts that named the crash wake or the
charge's metadata say what is now true.

The pack's departures from upstream here are kept, each in the ledger, and each
retires when upstream takes the matching request. This change prepares no
contribution to upstream.
