# Take a reading of the city's performance

Time the measures that say whether the city is limited by its tokens or by its
machine, judge them against the figures, and keep the result. A reading runs at
least 60 minutes, and takes the city's own calls to do it, so run it only where
a reading is wanted, such as to see where a change left the city.

```sh
gc weforge-method reading [--minutes <60 or more>] [--quiet] [--by <person|order>] [--city <path>]
gc weforge-method reading --stop [--city <path>]
```

`--city` names the city; otherwise `GC_CITY`, which gc sets for a pack command,
must name it. `--by` records who started the run and is `person` unless an order
says otherwise. `--minutes` below 60 is refused before anything is called.

`--stop` sends SIGTERM to the reading named by the lock. The reading ends its
schedule, keeps what it measured as not judged with the note `stopped`, and
releases the lock. With no reading running, `--stop` succeeds and does nothing.

## What it does

1. **Takes the lock.** Only one reading runs. One that finds another running
   says so and exits at once; a lock left by a process that is gone is taken
   over.
2. **Checks the benchmark's session.** The reading times the hooks under the
   benchmark's own session and never a real one's, so the session bead must be
   made (`weforge-benchmark session create`) and still be the benchmark's.
3. **Checks the load.** It reads the city's session beads (the wisp-plane rows
   included) with `bd` in the city's store, the claimed beads from the city's
   store and each rig's (the rigs are those in `.gc/site.toml`), and `tmux
   list-sessions`, never through `gc`, which is what it measures. Normal load
   is the Mayor's and the liaison's sessions alive, at least one pool worker
   holding a claimed bead, and two or three hands holding claimed beads. With
   `--quiet` the load wanted is the Mayor and the liaison
   alive and no worker or hand holding a claim; a quiet run gives the medians
   the no-collapse figure compares with, one per machine per deploy side. A
   run off its load is written as not judged, with the reason, and times
   nothing.
4. **Times the measures.** One call at a time, in rounds spaced evenly over the
   run: `gc version`, `gc bd show` and a bare `bd show` of the benchmark's
   bead, `gc events --seq` and `gc events --type bead.updated --since 2m`; and
   every third round the capacity card and the hook pair, which is the two
   `--inject` hooks started together under the benchmark's session. The run
   lasts the minutes asked and then until every measure has its count (100 for
   a cheap call, 30 for the card and the hooks), to 150 minutes. Within a round,
   a measure that has its count is passed over, the rest run with the least
   active time spent first, and the round ends at the first call whose last
   duration would pass 15% of the run.
5. **Reads the ledger.** The process ledger runs beside the calls and gives
   coordination's CPU and the wait share; the latency from assignment to claim
   is read from the claims made in the run, in the city's store and each rig's,
   each by its own `BEADS_DIR`. The ledger also reports the supervisor's direct
   bd children per minute as reads, writes and SQL, with `show` and `query`
   reads together as a subset of reads. SQL is kept apart because it can read
   or write. These rates are lower bounds: the 100 ms poll misses a process
   shorter than a poll.
   The result also holds the load average, the steal over the sampled windows,
   the event log's size, and the deploy side:
   `<gc version's first line> | <pack pin> | lane=<on|off|unknown>`.
   The lane is read from the supervisor of this `GC_HOME`, through its
   `/proc/<pid>/environ`: `GC_BEADS_PROXIED_NATIVE=1` is `on`, any other value
   or its absence is `off`, and no supervisor or an unreadable environment
   gives `unknown`. The side is read at the start and end; a changed side
   leaves the run not judged with the note `the deploy side changed during
   the run`. The reading's trigger asks for the side again after a supervisor
   restart, so a lane change can start a reading of the new side.
   From the supervisor's user journal (`GC_SUPERVISOR_SYSTEMD_UNIT`,
   defaulting to `gascity`), the result records
   failed orders by name in `order_failures`, with `wake-crashed` and
   `wake-closed` failures also in `wake_order_failures`. These count failed
   orders, including timeouts, rather than their successful runs. An
   unreadable journal leaves a note that the failures could not be read.
6. **Judges and keeps the result.** Each figure in
   `assets/benchmark/figures.toml` is judged on the measures the reading has
   for it, and the result holds its verdict, `holds` or `fails`, marked
   provisional when a bound it rests on is. Coordination's CPU and the
   coordination wait share are figures, from the ledger, which leaves out the
   reading's own process and what it starts (its poller and its probes are not
   the city's); the latency from assignment to claim is reported with no
   figure. A measure short of its count is recorded with the count it reached
   and is not judged (one with no sample is absent), a note says why it fell
   short, and a measure no figure names is reported and not judged. The tick
   includes every `tick` cycle in the run's span,
   whatever its trigger (`patrol`, `poke` or `startup-poke`). A cycle without
   a phase is counted as a tick for older traces. The patrol-only median and
   count are reported beside the tick, and `cycle_mix` holds each other
   phase's count, summed seconds and median seconds, including the orders
   lane. A trace that cannot be read, or holds no tick in the run, leaves the
   tick not judged, and a note says why.
   The result's `notes` state what the reading could not see: a process shorter
   than one poll is missed, the claim latency is a lower bound, and a claim of an
   ephemeral bead is not read. `ledger.claims_unreadable` counts the claims
   whose latency could not be read, and a latency that could not be read at all
   is a note.
   The no-collapse figure compares each median with the newest quiet run's on
   the same machine and deploy side, and is not judged without one. The result
   is one file, `readings/<UTC start>.json` in the pack's state directory in
   the city, and a file is never overwritten. It holds no store identifier.

## Read cycles or count bd processes separately

To inspect a trace over an inclusive span of cycle end times, use RFC3339
bounds:

```sh
weforge-benchmark ticks --city <path> --from 2026-11-22T10:00:00Z --to 2026-11-22T11:00:00Z
```

It prints `tick <count> median <seconds> p95 <seconds>`,
`patrol <count> median <seconds>`, and a sorted
`phase <name> <count> <summed seconds> <median seconds>` line for each other
phase. An empty set has an `unknown` statistic. An unreadable trace exits 1.

To sample bd rates without running the timed calls:

```sh
weforge-benchmark counts --city <path> --minutes 60
```

This form reads `/proc` alone for a positive, finite number of minutes; it
needs no `--bead` and cannot be combined with `--hook` or `--ticks`. Set
`GC_HOME` to the home of the supervisor being measured, since that environment
selects it. The command refuses attribution when a supervisor's environment
cannot be read, and fails when no matching supervisor was seen. It prints
`supervisor-bd-<kind>-per-minute <rate>` for `reads`, `writes`, `sql` and
`show-query`, with the same lower-bound sampling as the reading.

## Exit status

`0` a result was kept, judged or not; `1` a command could not run, or the
result could not be kept; `2` the arguments were invalid, another reading was
running, or the benchmark's session is not usable.
For `--stop`, `0` means the signal was sent or no reading was running; the
result is kept by the reading as it finishes.
