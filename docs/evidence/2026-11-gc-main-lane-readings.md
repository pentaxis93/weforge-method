# gc-main-lane: the readings, and the way back

The move was to put the city's `gc` on a build of Gas City's upstream main,
first with the proxied-native lane off (stage 1) and then with it on
(stage 2), as [the spec](../superpowers/specs/2026-11-22-gc-main-lane-design.md) and
[the plan](../superpowers/plans/2026-11-22-gc-main-lane.md) set out. This
record is the spec's report of the readings. Stage 1 failed its gate twice, on
R1 and on R1's repeat, so stage 2 was not taken and there is no R2. By the
operator's decision the city went back to 1.5.1, and the move was not made.

The figures come from the benchmark's kept results, each named by its start
time: R0 (2026-11-22T04:14:42Z), C0 (2026-11-23T19:29:15Z), R1
(2026-11-24T19:31:49Z) and R1's repeat (2026-11-24T22:41:52Z). The Mayor's
judgments and the operator's decisions are recorded on gc-main-lane's epic in
the city's scope. Times are UTC. The record holds aggregates and chosen
examples, and no bead's content.

## In short

- **Stage 1 fails its gate on both readings, and on every line it fails,
  against R0 and against C0.** Five of seven timed measures have medians
  between 1.40 and 2.72 times the reference, against the 1.2 allowed. The tick's
  median is above R0's. The supervisor's bd processes per minute are 1.30 to
  1.34 times C0's, which the gate allows to be at most 1.0 times. The lines
  that hold are `gc events --since`, the hooks' timeouts, the wake orders,
  `spawn-storm-detect` and the stop rules. The hook pair's median is within
  its line, on too few samples to judge.
- **No stop rule fired over either reading.** The table's last rule, a
  reading that fails its gate, fired on the verdicts, and the city acted on
  it by going back to 1.5.1.
- **`nudge-on-route` failed 104 times over R1 and 84 times over the repeat.**
  The Mayor read R1's failures as its 5-minute timeout, and found no failure
  of the order on 1.5.1. This is not a gate.
- **The city went back to 1.5.1 and stayed on the release line.** The deploy
  from Mani was confirmed at 2026-11-25 04:34Z. The weekly rebase does not run,
  and the pack carries the main line pinned beside the release line, as
  [ADR 0036](../adr/0036-the-pack-carries-a-pinned-gas-city-main-line-beside-the-release-line-the-city-runs.md)
  now says.
- **This record does not give a cause.** Finding why main costs more per call,
  and why `nudge-on-route` times out, is the work of a separate change,
  main-call-cost.

## The sides

| Reading | Build | Pack pin | Lane | Started | File written | Started by |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | `1.5.1+7497.load-once` | `94821b3c` | (not named) | 2026-11-22 04:14:42 | 06:45:19 | a person |
| C0 | `1.5.1+7497.load-once.hook` | `0f4a0484` | off | 2026-11-23 19:29:15 | 21:59:50 | the order |
| R1 | `1.5.2-main.20261123+load-once.hook.native-reads.7835.spawn-storm` | `c4db7c06` | off | 2026-11-24 19:31:49 | 22:03:07 | the order |
| R1's repeat | the same | `63e4866f` | off | 2026-11-24 22:41:52 | 2026-11-25 01:12:46 | the order |

Each reading was judged by the benchmark, and each passed its load check.
C0, R1 and the repeat record their side at the end as well, and it was the
same as at the start. R0 was taken before the benchmark recorded the side at
the end, or named the lane in it, and on a release build, which has no such
lane. Each reading ran for about 151 minutes, the length of R0.

The context each reading ran in:

| Reading | Load average (1, 5, 15 min) | Steal | Event log | Claims | Claim latency, median |
| --- | --- | --- | --- | --- | --- |
| R0 | 7.7, 7.8, 8.2 | 3.3% | 50 MB | 30 | 23.8 s |
| C0 | 9.6, 10.3, 8.1 | 4.5% | 118 MB | 28 | 30.3 s |
| R1 | 11.3, 11.8, 12.2 | 11.5% | 146 MB | 44 | 7.3 s |
| R1's repeat | 13.8, 13.5, 13.4 | 13.2% | 155 MB | 39 | 18.3 s |

The load averages are as the benchmark read them at each reading's start.
Steal is the host's over the whole run. The benchmark records claim latency as
a lower bound.

## Stage 1's gate, line by line

The spec's "Stage 1 passes, against R0 and C0" takes the timed measures and
the tick from R0, part 1's reading, and the bd counts from C0. The Mayor's
judgments on the epic took the timed measures' and the tick's reference figures
from C0's reading, which was taken on 1.5.1 with the same instrument as R1. The
tables give both references. On every line they reach the same verdict.

### Every timed measure's median at most 1.2 times R0's

Medians in seconds, with the ratio to R0 and then the ratio to C0:

| Measure | R0 | C0 | R1 | R1's repeat | R1 / R0 | Repeat / R0 | R1 / C0 | Repeat / C0 | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `bd show` | 0.254 | 0.258 | 0.376 | 0.443 | 1.48 | 1.74 | 1.46 | 1.71 | fails |
| `gc bd show` | 0.823 | 0.899 | 1.314 | 1.503 | 1.60 | 1.82 | 1.46 | 1.67 | fails |
| `gc events --seq` | 0.640 | 0.732 | 1.611 | 1.742 | 2.52 | 2.72 | 2.20 | 2.38 | fails |
| `gc events --since` | 1.895 | 3.672 | 1.416 | 1.708 | 0.75 | 0.90 | 0.39 | 0.47 | holds |
| `gc version` | 0.441 | 0.478 | 0.800 | 0.953 | 1.82 | 2.16 | 1.67 | 1.99 | fails |
| the capacity card | 4.098 | 4.276 | 5.969 | 6.423 | 1.46 | 1.57 | 1.40 | 1.50 | fails, see below |
| the hook pair | 5.724 | 2.673 | 2.374 | 2.857 | 0.41 | 0.50 | 0.89 | 1.07 | within the line, on too few samples |

The hooks timed out on no run in any of the four readings, so the clause
that the hooks have no more timeouts than R0 holds.

Sample counts set how far two rows can be trusted. The capacity card has 7
samples in R1 and in the repeat, and 5 in C0, which is under the sampling
rule's 30. The benchmark therefore marks it not judged, and its row fails
here only on its medians. The hook pair has 15 samples in R1, 26 in the repeat
and 4 in R0, all under the rule's 30, and the benchmark marks it not judged in
R1 and the repeat. Its medians are within the line against both references,
but the samples do not meet the rule, so the row is no evidence that the hook
pair passes. Every cheap call has at least 136 samples in each reading.

`bd show` does not call `gc`, and it slowed by about as much as `gc bd show`.
It reads the same store server that the supervisor's load also bears on, so
it is no clean control for main's own cost.

**Verdict: fails, on both readings.**

### The tick's median at most R0's

| Reading | Tick cycles | Median | p95 | Patrol cycles | Patrol median |
| --- | --- | --- | --- | --- | --- |
| R0 | 173 | 38.776 s | 72.028 s | 145 | 38.98 s |
| C0 | 206 | 37.233 s | 72.558 s | 139 | 41.136 s |
| R1 | 159 | 47.111 s | 87.055 s | 100 | 46.543 s |
| R1's repeat | 152 | 48.335 s | 84.186 s | 99 | 48.016 s |

R0's tick figures are `weforge-benchmark ticks` over R0's window. R1's median
is 1.21 times R0's and 1.27 times C0's. The repeat's is 1.25 times R0's and
1.30 times C0's. On 1.5.1 the tick includes order dispatch. On main the orders
run in their own lane, off the tick (see [the cycle mix](#the-cycle-mix-and-the-orders-lane)),
so R0's and C0's ticks include work that R1's does not.

**Verdict: fails, on both readings.**

### The supervisor's bd processes per minute at most C0's

| Reading | Reads | Writes | SQL | All | `show` and `query` reads | All, per claim |
| --- | --- | --- | --- | --- | --- | --- |
| C0 | 178.2 | 29.2 | 9.6 | 217.0 | 95.1 | about 1,170 |
| R1 | 248.2 | 34.9 | 8.5 | 291.6 | 135.4 | about 1,000 |
| R1's repeat | 241.8 | 32.7 | 8.3 | 282.8 | 131.1 | about 1,090 |

R0 holds no bd counts, which is why C0 was taken. The counts are processes
per minute from the benchmark's process ledger, which misses a process that
lives less than one 100 ms poll. Reads are `list`, `show`, `query` and
`dep list`; writes are `create`, `update`, `close`, `delete` and the other
verbs that change the store. The `show` and `query` reads are the kind
[gastownhall/gascity#9206](https://github.com/gastownhall/gascity/issues/9206)
concerns; they rose by 1.42 and 1.38 times. All processes rose by 1.34 times in
R1 and 1.30 times in the repeat. The per-claim column is all processes over the
run divided by its claims. Per claim, main used fewer, since it carried 39 to
44 claims to C0's 28. The gate is per minute.

**Verdict: fails, on both readings.**

### `wake-crashed` and `wake-closed` time out on no run; `spawn-storm-detect` fails on no run

Over R1 and over the repeat, the benchmark counted no failure of
`wake-crashed`, `wake-closed` or `spawn-storm-detect`. It counts every order's
failures over a reading, but not the order's runs.

**Verdict: holds, on both readings.** These are the proving's checks 5 and 6
and its spawn-storm check, which
[the comparison](2026-11-gc-main-lane-compare.md) left to be judged here, at
the live city's priority.

### No stop rule fired over the reading, and the spool stays unwritten

See [What each stop rule saw](#what-each-stop-rule-saw). None of the rules
the watch reads fired over either reading. The metrics opt-out held from stage 1's deploy to the way
back: the supervisor's environment carried `DO_NOT_TRACK=1` and
`GC_DISABLE_USAGE_METRICS=1`, and the saved usage preference read disabled.

**Verdict: holds, on both readings.**

### The verdicts

- **R1: fails.** The Mayor judged it at 2026-11-24 22:07Z. The machine did not
  match the references': steal was 3.4 times R0's and 2.6 times C0's, and the
  city carried 47% more claims than in R0 and 57% more than in C0. The
  measures that fail are the ones that move with both. The Mayor put it to
  the operator whether to read the gate as failed or to take the
  reading again in a like window. The operator decided at 22:15Z: R1 would be
  taken once more in a like window and judged by the gate as written. If the
  repeat failed, the city would go back to 1.5.1, whatever the machine had been
  doing, and stage 1 would get no further reading. The reason, which the
  operator adopted from the liaison: a repeat taken because the first reading's
  machine was unlike R0's must not become a series of readings run until one
  passes.
- **R1's repeat: fails.** The Mayor judged it at 2026-11-25 01:25Z. Its machine
  was further from R0's than R1's was (steal 13.2%). By the operator's
  decision, the city went back.

## What each stop rule saw

The rules are the spec's table. The benchmark's watch reads them from the
controller's trace and the supervisor's journal. Stage 1 ran from the deploy
confirmed at 2026-11-24 18:25Z to the way back's at 2026-11-25 04:34Z.

| Rule | Stage 1's line | What it saw |
| --- | --- | --- |
| The supervisor's fatal exits | two in 24 hours, three in 7 days, or any that loses a session | None. The watch's exits list holds no exit between the two deploys, and the Mayor found no fatal exit in the supervisor's journal. The supervisor's two restarts were the deploys, each inside a window marked as planned. |
| The tick's liveness | no tick cycle in three patrol intervals | Did not fire. The watch recorded no stop. |
| Sessions | a session that cannot claim, take mail or a nudge, or run its hooks within its bound | Did not fire. The hooks timed out on no run, and nudges were delivered. Two things near this rule are under [What else main showed](#what-else-main-showed). |
| Reads | a bead read that differs between the lanes | Stage 2's rule; the lane was off. |
| The lane's fallbacks | over ten in an hour, or a scope served by bd for an hour | Stage 2's rule. With the lane off, the watch recorded no fallbacks. |
| Metrics | anything written to the spool | Nothing written; the opt-out held. |
| A failed reading | a stage's reading that fails its gate | Fired: R1 failed, and then its repeat. The city went back to 1.5.1. |

The watch also reported a breach of city-performance's bar, the tick's p95
over the last hour above 45 s, which is 75% of the patrol. The breach has held
since 2026-11-22, on 1.5.1, through stage 1 and after the way back. That bar
belongs to the arc and is no stop rule.

## The cycle mix and the orders lane

On main, the orders run in a lane of their own, off the tick. The benchmark
reads that lane's passes from the controller's trace:

| Reading | Orders passes | Time in the orders lane | Median pass | Share of the run | Runtime inventory passes |
| --- | --- | --- | --- | --- | --- |
| R1 | 166 | 3,269 s | 17.0 s | 36% | 51, 0.09 s in all |
| R1's repeat | 152 | 3,592 s | 20.1 s | 40% | 55, 0.13 s in all |

The share is the lane's time over the reading's wall time. On 1.5.1 the same
work runs inside the tick, so R0 and C0 have no separate figure. Their ticks
already include it, and R1's tick does not.

## The orders' failures

| Order | R1 | R1's repeat |
| --- | --- | --- |
| `nudge-on-route` | 104 | 84 |
| `cross-rig-deps` | 0 | 2 |
| every other order | 0 | 0 |

The benchmark counted order failures only from R1 onward, so R0 and C0 hold no
such counts. The Mayor read R1's `nudge-on-route` failures as its 5-minute
timeout. In the
time between stage 1's deploy and 19:00Z, 6 of its 22 runs failed. On 1.5.1 it
ran about fifty times an hour, and the Mayor found no failure of it there. The
nudges themselves were delivered.

## The fallbacks

The lane stayed off through stage 1, so no read went by the native path and
none fell back to bd. The watch recorded no `head_moved` or other fallback.
#9206's by-id forks and the read-only comparison between the lanes belong to
stage 2, which was not taken.

## What else main showed

These were seen on main during stage 1, beside the gate. None was a stop rule.
The record reports them and does not diagnose them.

- **A pool worker's step starts in its task's worktree, not in the rig's
  root.** On 1.5.1 it started in the rig's root. The task review's lanes found
  no guidance under `$GC_DIR`, so every review parked. Fixed forward in the
  pack: weforge-method `63e4866f` reads the guidance from the rig's root.
- **An empty inbox's JSON lists its messages as `null`.** 1.5.1 printed `[]`.
  The watchdog read `null` as a failure and pinged its check's fail twice.
  Fixed forward: weforge-method `056a3066`.
- **A routed step waited about 15 minutes for a session.** On 2026-11-24, a
  spec-review step was ready and unclaimed from 23:26Z until a reviewer
  started at 23:41Z. Inside that span, every `nudge-on-route` run from 23:31Z
  to at least 23:39Z timed out.
- **A drain failed falsely when a late claim closed a finished item's root
  as skipped.** This happened twice to the same build, owner-merge's part 4:
  first as the Mayor reported at 01:07Z on 2026-11-25, and again when the
  build ended skipped at 02:29Z. The build was
  slung again on 1.5.1 after the way back. No wake reported the workflow root
  that closed skipped.

[The proving](2026-11-gc-main-lane-proving.md)'s check 11, which checks what
the pack parses, never ran the watchdog or a task review. The first two seams
fall in that gap.

The operator decided on 2026-11-25 to find the cause of main's extra cost per
call (the binary's start, load-once and the event reads), and why
`nudge-on-route` times out, before any fresh stage 1. That work is the change
main-call-cost. It reports causes only, every fix is a change of its own, and
it takes its measurements on a quiet machine. A fresh stage 1 is a separate
decision of the operator's.

## The way back

- **The decision.** The operator decided at 2026-11-24 22:15Z that a failed
  repeat takes the city back to 1.5.1. The Mayor judged the repeat failed at
  2026-11-25 01:25Z.
- **The route.** It was the spec's usual way back, the revert of the line
  file, because nothing forced a rollback to the kept system generation: the
  city ran, only slower. weforge-method `2a2135a0` reverts `27c41b7c`, so
  `nix/gascity-line.txt` names `release` again. The main line stays exported
  beside the release line. pentaxis93-nix-config and weforge-infra took the
  revert, and weforge-infra's full tests passed on the deploy's commit, from
  03:02Z to 04:14Z. The deploy also carried Babbie's backup fix, to spare the
  city a second restart.
- **The deploy.** It was triggered from Mani at 04:31Z, after the liaison
  answered go, and confirmed at 04:34Z with no de-activation.
- **After it.** The supervisor and the `gc` on the path are
  `1.5.1+7497.load-once.hook`, and the supervisor loads its config once. Its
  environment has both metrics settings and no native-reads variable. There is
  no lane file. The four saved pack-cache entries and the gascity tables of
  `packs.lock` matched their saved copies, so nothing had to be put back. The
  pin order moved the pack's pin to `2a2135a0`, and the pin is level. The wake's
  cursor follows the event log with no hand edit, and no wake order has failed
  since the restart. The benchmark order is on again. Its next reading reads
  the city back on 1.5.1, which is a reading of the way back's city and not a
  stage 1 reading.
- **What it leaves.** Stage 2 and its reading were not run. Part 6 of the plan
  (the wrapper's lane and the weekly rebase's reminder) waits on stage 2, so it
  is not built in this change. The weekly rebase does not begin. The pack keeps
  the main line pinned at its first base, upstream main `ffd9f6b0c`.

## What the move achieved

Nothing, as the spec measures it. "What the move achieved" is R2 against R0
and C0, and there is no R2. The design expected stage 2 to bring the tick's
median to at most half of R0's and the bd processes to at most a fifth of
C0's. Stage 1 was to be no worse than 1.5.1, and it was worse on most of its
lines. city-performance's own bar, the tick's p95 within 75% of the patrol, was
not met on 1.5.1 or on main.
