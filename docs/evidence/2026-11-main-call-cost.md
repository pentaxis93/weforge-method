# main-call-cost: what upstream main costs the city on a quiet machine

gc-main-lane's stage 1 ran the live city on upstream Gas City main
(`ffd9f6b0c`) with the city's series, the patches the city carries on each
line (five on stage 1's main, three on the city's 1.5.1), `load-once` among
them, which keeps a process from loading the city's config more than once. The benchmark's readings judged it against two
readings of the city on 1.5.1: R0 (2026-11-22) for the timed measures and the
tick, and C0 (2026-11-23) for the bd counts. Stage 1's reading, R1, and the
repeat the operator allowed after it both failed
([the readings](2026-11-gc-main-lane-readings.md)). Their per-call probes ran
1.5 to 2.7 times R0's medians, the tick rose from 38.8 s to 47 and 48 s, the
supervisor ran 1.3 times C0's bd processes a minute, the core order
`nudge-on-route` timed out on most runs, a routed step seemed to wait 15
minutes for a session, and a claim closed a build skipped. The readings ran
at 11.5% and 13.2% steal against R0's 3.3%, with more claims than R0, so they
could not say how much of the gap was main's.

This record finds each cause on a quiet machine, with main against 1.5.1, and
says where each fix belongs. It fixes nothing. It was built from
2026-11-26 to 2026-12-10 on Babbie by a session working alone, by
[the plan](../superpowers/plans/2026-11-26-main-call-cost.md) and
[the spec](../superpowers/specs/2026-11-25-main-call-cost-design.md); "Decision
<n>" and "Task 1.<n>" name the plan's entries. The live city stayed on 1.5.1
throughout and was only read. Times are UTC. No store ID appears here.

Every counted figure comes from a script under
`/var/mnt/scratch/main-call-cost/bin/`, run from that tree's root on the raw
logs kept there; each figure names its script. The times of single events,
in causes 4 and 5, are read from the copies of the live event log, trace
and journal kept in that tree's `copies/`. "Main" alone means upstream
main at `ffd9f6b0c`; "newest main" means `bdffdda2`, fetched on 2026-12-09.
A ratio is main's figure over 1.5.1's. A log ratio is `ln(main / 1.5.1)`, or
for stage 1's gap `ln(S / R)`; +0.10 is about 10.5% more.

## In short

**What main costs on a quiet machine.** Little, and not where stage 1 failed.

- **The per-call probes:** `gc version` costs 8.6% more client CPU on main,
  `gc events --seq` and `--since` 23 to 24% more, and the capacity card 3%.
  `gc bd show` costs 5% less, and bare `bd show`, which runs no `gc`, is
  level, so `bd` itself is unchanged. Bare main against bare 1.5.1, without
  either line's series, gives 8%, 16%, 16% and 7%: each regression is present
  without the series, so each is upstream's, and the series adds a little on
  the `events` probes.
- **The tick:** main's is not slower. Idle, it is 9% shorter (6.5 s against
  7.1 s a tick), and under the same scripted work 12% shorter (18.8 s against
  21.3 s).
- **The bd processes:** main's idle supervisor runs 41% more, 93.3 a minute
  against 66.1, and 34 a tick against 13.

**What explains stage 1's gap.** [The whole](#the-whole-measure-by-measure)
splits each failed measure's gap, in log ratios, into shares each measured on
its own: main's quiet cost, the store server's load, the host, the extra work,
and for the tick the orders main moved off it. What is left is the residual,
given with its sign. The host's share is calibrated on bare `bd show`, whose
own gap sets it, so bare `bd show` is the calibration row and has no residual
of its own: anything unexplained there is counted as the host's.

- For the per-call probes, main's quiet cost is a small part of the gap: 9 to
  11% on `gc version`, 21 to 23% on `events --seq`, 2% on the card, and below
  zero on `gc bd show`, where main is faster.
- The host's share is a factor of 1.23 in R1 and 1.54 in the repeat. It is
  the larger part in the repeat; in R1 the residual is larger on `gc version`,
  `gc bd show` and `events --seq`.
- The residual is +0.23 to +0.50 on those three probes (35 to 69% of their
  gaps), which the measurements do not explain. The card's is +0.16 in R1,
  its interval only just above zero, and zero in the repeat.
- The tick's residual is +0.38 for R1 and +0.18 for the repeat, 14.7 s and
  7.8 s of its median. It is larger than the tick's whole gap in R1 (+8.3 s),
  since main's tick is quieter and lost its orders.
- The bd counts close in differences: main's idle supervisor adds 27 processes
  a minute and the extra claims 35 to 50, which leave 3 to 4 a minute
  unexplained.

**The causes, each with its share and where its fix belongs.**

1. **The per-call cost** is upstream's, from two sources, and its share of
   stage 1's gap is main's quiet share above. *The binary's start* costs about
   20 ms more CPU a process, the whole of `gc version`'s difference; main
   initializes 507 packages against 488, a likely part of it, though the
   init's own time (7 to 19 ms across readings) is not CPU and was not set
   equal to it. *The bundled pack caches are validated twice*: in a city
   whose `packs.lock` was written under 1.5.1, main's every config load
   validates two synthetic caches of the same gascity content, one at main's
   bundled commit and one at the commit the lock pins, where 1.5.1 validates
   one. That costs about 55 ms a call on the `events` probes and 79 ms a `gc`
   process on the card, and it is most of the `events` probes' difference.
   The fix is upstream's and small: validate one content once, or skip a
   superseded pin's cache whose content matches. A test that would show it:
   the pack cache's file opens per call (1,482 on 1.5.1, 2,345 on main), or
   `EnsureBuiltinRuntimeAssets`'s time in a CPU profile (58 ms against 113
   ms). Whether re-locking the city's packs to main's commit avoids the cost
   was not measured; the stock cities suggest it would. Two upstream issues
   are drafted: [the double validation](#draft-1-a-new-issue-the-bundled-gascity-cache-is-validated-twice-on-every-config-load)
   and [the start](#draft-2-a-new-issue-a-gc-process-costs-about-20-ms-more-cpu-before-main-than-on-v151).
2. **The tick and the bd counts** have no cause on main that a quiet
   machine shows. Main moved order dispatch off the tick (about 9.9 s of
   1.5.1's tick), and its live tick gained time in the demand snapshot,
   `bead_reconcile` and `nudge_dispatch`. A replay under scripted work on
   both builds showed main's tick faster, which refuted the hypothesis that
   main's added phases grow with the work. The residual lies in conditions
   no scratch city held: the live sessions with their demand and nudges, the
   live stores' size, and the live host's contention. No report is drafted.
   The bd counts are main's idle supervisor (37 and 41% of their gap in
   differences) plus the work; a fresh stage 1 would meet them again, on
   newest main too.
3. **`nudge-on-route`'s timeouts** come from main's script, not from main's
   binary. They are failures, not a share of a timed gap: 135 of the order's
   240 fires over the main boot. Timed by hand on a copy of stage 1's busiest
   hour, main's script was killed at the 5-minute bound in all 40 runs on
   both binaries, and 1.5.1's script finished in 2 to 7 s on both. 1.5.1's
   script is fast because it nudges nothing: it reads the routing from a
   payload shape the events API does not serve (upstream #5968), and in the
   live record gc made 47 nudges to pool sessions in 87 hours on 1.5.1
   against 926 in 10 on main. Main's script finds the routed pairs and nudges
   them one at a time, at about 8 to 13 s each; the busiest hour held 173
   pairs, so a run needs 23 to 27 minutes. A killed run writes neither its
   mark nor its dedup state, so the next run faces the same hour again, which
   is why the live timeouts came in two long streaks (83 and 52 in a row).
   The controller's watchdog also closes a run's tracking bead after 2
   minutes, so runs overlapped. Each killed run burned about 150 s of CPU in
   scratch; live, the 135 timeouts would have cost the host about half a CPU
   over the boot. The fixes are upstream's and small, a pack script and a
   watchdog bound: the open pull request #9400 nudges each target once a run,
   and #5481 holds the watchdog's case. The test is this record's timing:
   main's script on the busiest hour finishes inside 300 s. Two comments are
   drafted:
   [on #9400](#draft-3-a-comment-on-pull-request-9400-nudge-on-routes-timeouts-measured)
   and [on #5481](#draft-4-a-comment-on-issue-5481-the-watchdog-closes-event-orders-tracking-beads-too).
4. **The 15-minute session wait** was not a wait. The step was not ready:
   its own task's chain of steps held it, one implementer session worked
   those steps back to back, and a session was asked for 4 s after the step
   became ready. It has no share of any gap, nothing on main delayed it, and
   no fix is needed.
5. **The late claim** was not late. Main's `gc hook --claim` ends a workflow
   whose input convoy's work is all closed, by upstream's design, and a
   build's convoy closes by itself when its tasks close, while its review and
   publish are still to run. Three live claims retired workflows that way,
   none after a nudge, so the cause is not `nudge-on-route`'s. It is a
   failure, not a share of a timed gap. Reproduced in scratch with no model.
   Upstream already treats a workflow that settles its own input as a bug
   (#8870, open, p1, with two open pull requests: one adds a formula
   declaration, the other spares the teardown tail). The city cannot avoid it
   in its formulas, since the rule reads the convoy's members, not the
   convoy. The test is this record's reproduction: after the convoy closes,
   the claim takes the next step on main as it does on 1.5.1.
   [A comment on #8870](#draft-5-a-comment-on-issue-8870-a-city-whose-every-convoy-build-loses-its-tail)
   is drafted. In scratch the retirement also ran out of its 10 s budget and
   left a half-retired workflow whose steps were marked skipped but stayed
   open, and the claim then took one of them;
   [a comment on #9178](#draft-6-a-comment-on-issue-9178-the-retirement-shares-the-claims-10-s-budget-and-can-stop-halfway),
   which reports the same shared budget in the claim's other path, is
   drafted.

**The three suspects, by name.** The operator named three suspects for the
per-call cost: the binary's start, `load-once` (whether its memo covers a
probe on one line and not the other), and the event reads (each probe's
requests to the supervisor). *The binary's start:* a share, the whole of
`gc version`'s difference; inconclusive for the `events` probes, not it for
the card. *load-once:* not it. With the memo every probe loads the city's
config once on both lines, and one load costs the same on both; the extra
file reads the earlier comparison counted are the double validation, which
runs outside the counted load. *The event reads:* not it. On `events --seq`
the supervisor's CPU and the request's time are level, and on
`events --since` main's server is faster (5 ms a request against 68 ms).

**The first question.** gc-main-lane's comparison of 2026-11-24 found main's
client start 24% slower on `events --seq`, yet main no slower overall. The
quiet windows give 23.0% in CPU and 23.4% in wall time: they match. Stage 1's
`events --since` held at 0.39 and 0.47 of C0. The likely reason is the
server's read: 1.5.1's walks back with no time horizon over the live log (146
and 155 MB in R1 and the repeat), and main's stops at the horizon, as the
quiet windows show on small logs (5 against 68 ms a request). The client
dominates on a small log, where main is 18% slower. The comparison and stage
1 did not disagree.

**What a fresh stage 1 on main would still meet.** Each cause was read again
at newest main `bdffdda2` (189 commits later) and its costs timed on a bare
build of it, against stage 1's main bare, in 10 counted windows with no
failed call (`bin/analyze-calls.py --pair main-bare,main-newest-bare --label
p113`); the files of every cause were read again at `2928014f0` on
2026-12-10, five commits later.

| Cause | At newest main |
| --- | --- |
| The start and the double validation | Both stand. Newest main is level with stage 1's main on every regressing probe (within 3%). |
| The idle supervisor's background CPU | Fixed. Stage 1's main's supervisor spent 3.4 to 3.9% of a CPU while the probes ran; newest main's 0.9%, like 1.5.1's 1.0 to 1.1% (`bin/sup-background.py`). The likeliest fix is #8566 (`a052e2287`), not confirmed by a build. |
| The bd counts | Stand. Newest main's idle supervisor runs more bd processes than stage 1's main, 57.9 a minute against 39.0, with 411 updates against 70. |
| The tick | Unexplained either way; #8776 (`88a8a0d0c`) changes `realize_pools`, one of the phases main's live tick added. |
| `nudge-on-route` | Stands: the script is unchanged and the watchdog is still 2 minutes. |
| The late claim | Stands, with the half-retire: `skipDoneWorkflow` and the 10 s budget are unchanged, and #8870 is open. |
| The 15-minute wait | Nothing to meet. |

One more effect stage 1 would meet: on 1.5.1 the city's `nudge-on-route`
nudges nothing, so a move to main turns on route nudges the city has not had,
and with them the timeouts, unless #9400 or its successor comes too.

**The residuals, and the replay.** The replay ran for the tick alone, six
gated tick windows with C0's scripted work on both builds, and found main's
tick faster: the residual stands. The `gc` probes' residuals were not
replayed. Their hypothesis is the live host's own contention bearing harder
on `gc` than on `bd`, which a gated window excludes by design. The live fit
on 1.5.1 shows these probes about as sensitive to steal as bare `bd show`
(1.2 to 2.0% of R0's median a point, against 1.5%), which over the 8 to 10
points between R0 and stage 1 accounts for at most about 0.05 of a residual
of 0.23 to 0.50. Every residual is reported with its sign and interval in
[the whole](#the-whole-measure-by-measure).

**What this proposes.** Six upstream drafts for the Mayor to post (two new
issues, four comments), and four findings for the operator and the Mayor,
each with a proposed change of its own ([the findings](#the-findings-and-their-proposed-changes)):
the benchmark's doubled order failures, the formula list for the late claim,
`nudge-on-route` on a move to main, and a re-lock check before a fresh stage 1.

## The measures, as judged and on a quiet machine

R0, C0, R1 and the repeat are the readings of
[gc-main-lane's stage 1](2026-11-gc-main-lane-readings.md), medians in
seconds (processes a minute for the bd counts), as judged there. The quiet
ratios are main over 1.5.1 in the gated windows, with 95% block-bootstrap
intervals over windows: the patched pair (the two builds the city ran,
`release-city` and `main-stage1`, 30 windows, 300 calls a probe a build and
120 capacity cards) by `bin/analyze-calls.py --pair release-city,main-stage1
--label p19`, and the bare pair (`release-bare` and `main-bare`, 30 windows,
the same counts) by `bin/analyze-calls.py --pair release-bare,main-bare
--label p112`. No call failed in either.

| Measure | R0 | C0 | R1 | Repeat | R1 / R0 | Repeat / R0 | Quiet, client CPU | Quiet, wall | Bare, client CPU | Bare, wall |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `bd show` | 0.254 | 0.258 | 0.376 | 0.443 | 1.48 | 1.74 | 0.998 [0.991, 1.004] | 1.000 [0.999, 1.002] | not timed | not timed |
| `gc bd show` | 0.823 | 0.899 | 1.314 | 1.503 | 1.60 | 1.82 | 0.952 [0.946, 0.969] | 0.921 [0.909, 0.938] | not timed | not timed |
| `gc events --seq` | 0.640 | 0.732 | 1.611 | 1.742 | 2.52 | 2.72 | 1.230 [1.208, 1.250] | 1.234 [1.208, 1.265] | 1.155 [1.143, 1.168] | 1.158 [1.131, 1.177] |
| `gc events --since` (held) | 1.895 | 3.672 | 1.416 | 1.708 | 0.75 | 0.90 | 1.237 [1.218, 1.264] | 1.179 [1.156, 1.211] | 1.159 [1.148, 1.171] | 1.139 [1.125, 1.170] |
| `gc version` | 0.441 | 0.478 | 0.800 | 0.953 | 1.82 | 2.16 | 1.086 [1.078, 1.095] | 1.069 [1.047, 1.080] | 1.082 [1.070, 1.099] | 1.044 [1.024, 1.063] |
| the capacity card | 4.098 | 4.276 | 5.969 | 6.423 | 1.46 | 1.57 | 1.030 [1.020, 1.044] | 1.008 [1.005, 1.012] | 1.071 [1.048, 1.089] | 1.019 [1.011, 1.028] |
| the tick | 38.776 | 37.233 | 47.111 | 48.335 | 1.21 | 1.25 | | idle 0.909; under C0's work 0.884 | | |
| bd processes a minute | | 217.0 | 291.6 | 282.8 | 1.34 of C0 | 1.30 of C0 | | idle 1.413 | | |

The bare pair was timed on the probes that regressed in the patched pair, as
the spec orders; `gc bd show` and bare `bd show` did not regress. The bare
builds lack the `load-once` memo, so they cost more a call on both lines
(0.62 s of CPU on an `events` probe against 0.35 s patched), and only their
ratios are compared across pairs.

The tick and the bd counts come from idle scratch cities with the live
city's 60 s patrol: six tick windows of 20 minutes on each build
(`bin/tickfig.py`, `notes/tick110.json`): `release-city` 116 ticks, median
7.121 s, p95 18.560 s, 13 bd processes a tick; `main-stage1` 117 ticks,
6.476 s, 15.033 s, 34 a tick. Under C0's scripted bd load on both builds,
the replay's six windows gave 114 and 115 ticks, medians 21.28 s and 18.80 s
(`bin/terms.py`, its `tick_work` row). The bd processes a minute are each
city's own over the idle windows (`bin/terms.py`): 66.1 and 93.3.

## The whole, measure by measure

Each row is one failed measure for one stage 1 reading, split in log ratios
by Decision 12 of the plan: `G = ln(S / R)` is the gap, with `R` R0's median
(C0's for the bd counts) and `S` the reading's. The shares, each estimated
from its own experiment:

- `Q`, main's quiet share: the patched pair's line difference, in wall time;
  `Qu` is the bare pair's, upstream's part, and `Q - Qu` is the series'.
- `T`, the store server's share: the probe's median under the repeat's
  scripted bd load over its median under C0's, on `main-stage1`, for the
  measures that read the store.
- `H`, the host's share, from bare `bd show`, the calibration row:
  `H = G_bd - T_bd - Q_bd - W_bd`, applied to every other timed measure.
- `W`, the work's share: from a fit over the live readings on 1.5.1 of each
  measure against claims an hour and steal, shown only where it is
  identified (see [the method](#the-decomposition)).
- `O`, for the tick alone: the order dispatch 1.5.1's tick ran inside it,
  which main runs off the tick, from R0's live trace.
- `U`, the residual: `G - Q - T - H - W - O`, with its 95% interval over the
  terms' bootstrap draws. It is what the gap holds beyond the shares, not the
  rest of the gap by construction.

`U` in units is `S - R exp(G - U)`, the seconds (or processes a minute) of
stage 1's median that the shares leave unexplained. "n.s." is a share not
shown, which stays in the residual. Figures by `bin/terms.py` and
`bin/decompose.py`, in `notes/t113/decompose-wall.txt` (wall time),
`decompose-cpu.txt` (the per-call shares in CPU time) and
`decompose-wall-C0.txt` (against C0).

| Measure | Reading | G | Q | Qu | T | H | W | O | U [95%] | U in units | U, CPU clock |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `bd show`, the calibration row | R1 | +0.390 | +0.000 | | -0.004 | +0.208 | +0.185 | | zero by construction | | |
| | repeat | +0.554 | +0.000 | | -0.004 | +0.434 | +0.124 | | zero by construction | | |
| `gc bd show` | R1 | +0.468 | -0.083 | | +0.018 | +0.208 | n.s. | | +0.324 [+0.140, +0.485] | +0.36 s | +0.296 |
| | repeat | +0.602 | -0.083 | | +0.018 | +0.434 | n.s. | | +0.233 [+0.048, +0.383] | +0.31 s | +0.204 |
| `gc events --seq` | R1 | +0.923 | +0.210 | +0.147 | | +0.208 | n.s. | | +0.504 [+0.351, +0.617] | +0.64 s | +0.514 |
| | repeat | +1.001 | +0.210 | +0.147 | | +0.434 | n.s. | | +0.357 [+0.197, +0.459] | +0.52 s | +0.366 |
| `gc events --since` (held) | R1 | -0.291 | +0.165 | +0.130 | | +0.208 | n.s. | | -0.664 [-0.819, -0.556] | -1.33 s | -0.705 |
| | repeat | -0.104 | +0.165 | +0.130 | | +0.434 | n.s. | | -0.702 [-0.860, -0.598] | -1.74 s | -0.744 |
| `gc version` | R1 | +0.596 | +0.067 | +0.043 | | +0.208 | n.s. | | +0.321 [+0.171, +0.434] | +0.22 s | +0.312 |
| | repeat | +0.771 | +0.067 | +0.043 | | +0.434 | n.s. | | +0.270 [+0.120, +0.376] | +0.23 s | +0.261 |
| the capacity card | R1 | +0.376 | +0.008 | +0.019 | -0.004 | +0.208 | n.s. | | +0.164 [+0.012, +0.274] | +0.90 s | +0.139 |
| | repeat | +0.449 | +0.008 | +0.019 | -0.004 | +0.434 | n.s. | | +0.012 [-0.144, +0.114] | +0.08 s | -0.013 |
| the tick | R1 | +0.195 | -0.124 | | +0.028 | +0.208 | n.s. | -0.293 | +0.375 [+0.211, +0.500] | +14.7 s | +0.381 |
| | repeat | +0.220 | -0.124 | | +0.028 | +0.434 | n.s. | -0.293 | +0.175 [+0.003, +0.297] | +7.8 s | +0.181 |
| bd processes a minute | R1 | +0.296 | +0.346 | | | | +0.206 | | -0.257 [-0.403, -0.175] | see below | |
| | repeat | +0.265 | +0.346 | | | | +0.147 | | -0.228 [-0.374, -0.147] | see below | |

How to read the rows:

- **The host's share** is large and differs between the readings: a factor
  of 1.23 in R1 and 1.54 in the repeat, on bare `bd show`, after its store
  and work shares. Applying it to the other measures assumes the host scales
  them alike; the `gc` probes' positive residuals say it bore harder on
  them.
- **The `gc` probes' residuals** are positive and their intervals exclude
  zero in both readings for `gc version`, `gc bd show` and `events --seq`.
  Their hypothesis, the live host's contention bearing harder on `gc` than on
  `bd`, needs the live host, which a gated window excludes; the live fit on
  1.5.1 shows these probes changing with steal at 1.2 to 2.0% of R0's
  median a point (`gc bd show` 1.2%, `events --seq` 1.5%, `gc version`
  2.0%), against bare `bd show`'s 1.5%, each with a wide interval (the
  fit's `h` over R0's median, `bin/ledgers.py --fit`,
  `notes/work-fit.txt`). Over the 8 to 10 points of steal between R0 and
  stage 1, the largest of those differences is worth about 0.05, so a larger
  host factor seen through steal does not explain residuals of 0.23 to
  0.50.
- **`events --since` held** and its residual is negative: 1.5.1's server walks
  back with no time horizon over the live log (146 and 155 MB in R1 and the
  repeat), and main's stops at the horizon (code read in Task 1.2). That is
  the likely reason, not a measurement: the quiet windows' small logs show
  the server faster on main (5 against 68 ms a request) but cannot show the
  live log's size, so `Q` carries the client's cost and the residual the
  server's saving.
- **The capacity card** has 7 samples in each live reading, which the
  benchmark marks not judged. Its R1 residual is +0.16, with an interval
  that only just excludes zero, and its repeat's is zero.
- **The tick's `Q`** is the replay's, under C0's work on both builds. With
  the idle tick's `Q` (-0.095) instead, `U` is +0.346 and +0.146. The
  replay's ticks are longer than `main-stage1`'s under the same load a week
  earlier (18.8 s against 14.5 s), when it ran alone under that load with
  `release-city` idle and steal at 0.8 to 2.6%; in the replay both cities
  carried the load at once, doubling the scripted load on the host, at 2.7
  to 4.8% steal. `Q` is taken within the replay, where both builds met the
  same conditions.
- **The bd counts** close in differences of medians but not in log ratios.
  The gap is +74.6 and +65.8 a minute; main's idle supervisor adds 27.3 and
  the work's fit 50.3 and 34.8, which leaves -2.9 and +3.7. The log form
  scales the work's share by main's idle ratio, which a count made mostly of
  work does not follow, so its residual (-85 and -72 a minute) overstates
  what is unexplained.

Against C0 as the reference for the timed measures too, the residuals keep
their signs and order: `events --seq` +0.41 and +0.26, `gc version` +0.28
and +0.23, `gc bd show` +0.28 and +0.19, the card +0.16 and +0.01, the tick
+0.42 and +0.22 with the idle `Q` (`notes/t113/decompose-wall-C0.txt`).

The shares as differences of medians, in the row's units, R1 then the repeat
(`notes/t113/decompose-wall.json`): `gc bd show` gap +0.49 and +0.68 s, `Q`
-0.081 s, `T` +0.018 s; `events --seq` gap +0.97 and +1.10 s, `Q` +0.209 s;
`events --since` gap -0.48 and -0.19 s, `Q` +0.185 s; `gc version` gap +0.36
and +0.51 s, `Q` +0.031 s; the card gap +1.87 and +2.32 s, `Q` +0.21 s, `T`
-0.10 s; the tick gap +8.3 and +9.6 s, `Q` -2.47 s, `T` +0.42 s, `O` -9.86 s.
Each `Q` rests on 300 paired calls in 30 windows (120 cards), each `T` on 50
calls a probe under each load in 5 windows each, the tick's `Q` on 114 and
115 ticks in 6 windows each, `O` on R0's 173 ticks, and `W` on the 6 live
readings on 1.5.1 that hold claims and steal (5 for the bd counts).

## Cause 1: the per-call cost

The spec named three suspects for the per-call cost. Each was read on its own
clock (Decision 11): the client's CPU, the supervisor's CPU and wall time,
never summed across clocks. A suspect is a share for a probe when its own
difference's interval lies above 5% of 1.5.1's median on its clock, "not it"
when it lies inside that band, and inconclusive otherwise; an interval wholly
below the band is reported as "below, not it". Figures by
`bin/suspects.py`, `bin/inittrace.py` and `bin/openats.py`, in
`notes/step4/`.

**The binary's start.** `gc version` loads no config, so its cost is the
start. Its client CPU is +0.0221 s on main [+0.0155, +0.0303] (0.280 s
against 0.302 s). Package init, read with `GODEBUG=inittrace=1` on 50 calls
a build outside the counted windows, sums to +15.3 ms [+1.6, +29.2]: 507
packages against 488, and 10.0 against 7.3 MiB allocated. The largest
growth is in `main`, `internal/session`, `json-iterator`,
`olebedev/when/rules/nl`, and the new `internal/connect`,
`internal/opjournal` and `encoding/json/v2`. The code read agrees: main's
non-test Go grew from 652k to 971k lines, its package-level `regexp`
compiles from 123 to 193 and its map literals from 99 to 174. With no city
at all, `gc version` costs 13.6% more CPU on main [12.0, 15.8%], 12.8% bare
against bare, and the series changes nothing on either line (30 windows, 300
calls a build, `bin/analyze-calls.py --label v13`). Verdict: a share for
`gc version`, the whole of its difference; inconclusive for both `events`
probes, whose band (0.018 s) the start's interval straddles; not it for the
card; inconclusive for `gc bd show`, whose line difference is below zero.

**load-once.** With the memo, every probe loads the city's config once on
both lines (`GC_LOAD_COUNT` 1 and 1), so the loads' count share is zero, not
it, for both `events` probes and the card. It cannot be identified for
`gc version`, which loads nothing either way, nor for main's `gc bd show`,
which loads once even without the memo where 1.5.1 loads six times. One
load costs nearly the same on both lines, measured as the CPU difference
with and without the memo: 0.069 and 0.071 s on `events --seq`, 0.067 and
0.063 s on `events --since`, 0.070 and 0.094 s on the card, each difference
inside the band. Verdict: not it.

**The event reads.** On `events --seq` the supervisor's CPU over a call has a
median of 0.01 s on both builds and the request's wall time is 5.3 against
5.8 ms: not it. On `events --since` main's server is faster, 0.01 against
0.08 s of supervisor CPU and 4.9 against 67.6 ms a request: below, not it.

**What it is instead: the bundled caches validated twice.** The suspects
left about 0.06 s of client CPU a call unexplained on both `events` probes.
`strace` showed main opening 2,345 files under the pack cache a call against
1,482, walking every directory of the cached gascity pack repositories
twice. CPU profiles of 200 calls a probe a build, from a scratch-only patch
that starts the profile in `main()` (`bin/cpuprofile.patch`, quoted in
[the method](#the-cpu-profile)), place the time (`bin/prof-top.py`,
`notes/step5/fast.md`, `logs/prof-*.top`):

| ms a call | `events --seq`, 1.5.1 | main | `events --since`, 1.5.1 | main | the card a `gc` process, 1.5.1 | main |
| --- | --- | --- | --- | --- | --- | --- |
| `main.main` | 154 | 215 | 157 | 215 | 158.2 | 241.9 |
| `EnsureBuiltinRuntimeAssets` | 57.6 | 112.6 | 58.6 | 114.6 | 62.0 | 140.8 |
| `ensureRequiredBuiltinSourcesCached` | 2.0 | 28.5 | 1.9 | 28.9 | 2.7 | 31.6 |
| `lockedBundledImportsUsable` | 0.8 | 26.6 | 0.8 | 27.2 | 0.7 | 37.9 |

On every config load, `EnsureBuiltinRuntimeAssets` checks the synthetic
caches of the bundled gascity packs. Its code and its verifier are the same
on both lines; what differs is what they are given. Main bundles gascity at
`e38ce9cc`, while the city's `packs.lock`, written under 1.5.1, pins `core`
and `examples/bd` at 1.5.1's bundled `2e643dc2`. So main's cache holds two
synthetic gascity caches with the same content hash, and each check validates
both in full through `ValidateSyntheticRepo`, where 1.5.1's single directory
lets the verifier's memo answer the second check. That is +55 ms a call on
the `events` probes, nearly all their remainder, and +79 ms of the card's
+84 ms in `main()`. The bare builds' profiles show the same, 61 against 120
ms (`notes/t112/cum-*.txt`, `logs/prof-diff-bare-*.top`), so it is upstream's.

**The stock cities.** Two cities made by `gc init` offline from each bare
build's own packs, holding none of the city's packs, reproduce every
regression (10 windows, 100 calls a probe a build, none failed;
`bin/analyze-calls.py --pair release-bare,main-bare --label p112stock`):
`gc version` +16.9% CPU (+0.020 s), `events --seq` +11.3% (+0.022 s),
`events --since` +12.2% (+0.026 s). The card is the city's pack's own command
and has no stock form. In the stock cities the `events` probes' extra is
close to the start's alone, against +0.095 s in the bare city pair, because
main's init pins its own bundled commit and its cache holds one gascity
source. This reading suggests that a city locked to main's own commit pays
the start and little of the double validation. It is a reading, not a
measurement of the walk, since the two stock cities differ in the commit they
pin.

**The series.** On the `events` probes about two thirds of the patched gap is
upstream's (log 0.147 of 0.210); the series adds about 0.06. The series runs
on both lines, so this is how main's series meets main's tree, not one patch
on one side. On the card the series halves upstream's CPU gap.

**Main's idle supervisor.** Stage 1's main's supervisor spent 3.4 to 3.9% of
a CPU throughout the counted calls, even on `gc version` and bare `bd show`,
which never reach it; 1.5.1's spent 1.0 to 1.1% (its CPU over the calls'
summed wall time, p19 and p112, `bin/sup-background.py`,
`notes/t114/sup-background.txt`). So the card's supervisor CPU of 0.905 s
against 0.120 s a call is mostly that background over a 24 s call, not the
card's own work. Newest main's supervisor spends 0.9%, against 3.6% for
stage 1's main beside it (p113). In the two cities' supervisor logs the
beads cache's reconcile of the largest store (318 beads) took a median 4.34 s
on stage 1's main against 1.23 s on newest main, and of the next (150 beads)
2.79 s against 0.96 s (the same script). Upstream #8566
(`a052e2287`, which stopped listing every closed bead to resolve a few
blockers) is the likeliest fix; no build confirmed it.

## Cause 2: the tick and the bd counts

**What the live record shows.** The reconciler's trace for the four readings,
joined tick by tick to its operations (`bin/tickphase.py`,
`notes/tickphase.txt`), gives each phase's median:

| Phase, median s | R0 | C0 | R1 | Repeat |
| --- | --- | --- | --- | --- |
| the tick | 38.8 | 37.2 | 47.1 | 48.3 |
| the demand snapshot | 22.5 | 22.4 | 32.5 | 32.3 |
| its store read | | | 31.3 | 35.4 |
| its `realize_pools` | | | 9.6 | 6.3 |
| `bead_reconcile_tick` | 2.3 | 3.4 | 9.2 | 10.1 |
| its `nudge_dispatch_tick` | 1.0 | 1.4 | 5.9 | 6.3 |
| order dispatch, inside the tick | 8.0 | 8.8 | | |
| order cycles off the tick | | | 167, median 17.0 | 152, median 20.1 |

On 1.5.1, order dispatch runs inside the tick; on main it runs in a lane of
its own (upstream #6830). So main's tick lost about 9 s of orders and gained
about 10 s in the demand snapshot, 6 to 7 s in `bead_reconcile` and 5 s in
`nudge_dispatch`, whose collectors rose 20 to 30%. 1.5.1 records no store
read or `realize_pools` stage, so those are main's own.

**What a quiet machine shows.** The tick in an idle scratch city with the
live patrol is shorter on main (6.5 against 7.1 s, log -0.095), and the
store server's share between C0's and the repeat's scripted bd load on
`main-stage1` is small (+0.028 [+0.008, +0.063], `bin/tickfig.py`). Idle
ticks hold little demand, though, and the hypothesis left was that main's
added phases grow with the work. The replay tested it: both builds, from one
restore, under C0's scripted bd load on their own stores, in six gated tick
windows (2026-12-10 03:24 to 08:28Z). Main's tick was faster, a median 18.80
s against 21.28 s over 115 and 114 ticks (log -0.124). The hypothesis is
refuted on a quiet machine. The residual, +0.375 for R1 and +0.175 for the
repeat, lies in conditions no scratch city held: the live sessions with
their demand, routing and nudges, the live stores' size and the native reads
under them, and the live host's contention.

**The bd counts.** In the idle windows main's supervisor ran 93.3 bd
processes a minute against 66.1 (log +0.346), 34 a tick against 13. The work's
fit over the live readings on 1.5.1 gives the extra claims of R1 and the
repeat (17.5 and 15.5 an hour against C0's 11.2) +50.3 and +34.8 a minute,
and in differences the gap closes to within 4 a minute. Per claim, main used
fewer processes than 1.5.1 (about 1,000 and 1,090 against 1,170). Newest
main's idle supervisor runs more still, 57.9 a minute against 39.0 for stage
1's main in the per-call windows (patrol 6 h, so its background, not its
tick), with 411 updates against 70 and 204 `show` calls against none
(`bin/idle-bd113.py`, `notes/t114/idle-bd113.txt`).

Where the fix belongs: nowhere this record can name. The tick's residual has
no cause a quiet machine shows, and the bd counts are main's supervisor and
the work, which a fresh stage 1 meets again. No upstream report is drafted.

## Cause 3: `nudge-on-route`'s timeouts

**The live record.** Over the main boot (10 hours), `nudge-on-route` fired 240
times, 24 an hour: 135 runs were killed at the 5-minute bound and 93
completed (median 2.6 s). R1 had no completed run, with 46 timeouts; the
repeat had 15 completions and 41 timeouts. On 1.5.1, before stage 1 and after
the way back, it ran 984 and 1,527 times with no failure, at medians of 5.4
and 6.5 s (`bin/order-runs.py`, `notes/nudge-runs*.txt`). The timeouts came
in two streaks: 83 in a row from 18:42 to 23:02Z, after the boot's first
runs had completed, and 52 in a row from 23:29Z to 02:17Z, with a stretch of
completions between them and after them (`bin/streaks.py`,
`notes/t114/streaks.txt`).

**The script against the binary.** Each script was run by hand ten times on
each binary of the patched pair, through the harness, on a copy of the live
event log cut at stage 1's busiest hour (2,595 events, 173 distinct routed
pairs) and shifted so that the hour ended as the run began, with the
script's mark and dedup state removed before each run and a run past 300 s
killed, as the order's bound kills it. Then the same again with routed
updates emitted at the live rate (1.50 a minute, achieved 1.49) and a
scripted stand-in session for each of the nine target pools
(`bin/run110.py`, `bin/fig110.py`, `notes/fig110-step2.json` and
`fig110-step3.json`):

| Script, binary | Without the routing load: median, p95 | Timeouts | With it: median, p95 | Timeouts |
| --- | --- | --- | --- | --- |
| 1.5.1's, `release-city` | 4.94 s, 5.93 s | 0 of 10 | 5.37 s, 6.67 s | 0 of 10 |
| 1.5.1's, `main-stage1` | 1.77 s, 2.37 s | 0 of 10 | 1.91 s, 2.42 s | 0 of 10 |
| main's, `release-city` | 300.0 s | 10 of 10 | 300.0 s | 10 of 10 |
| main's, `main-stage1` | 300.0 s | 10 of 10 | 300.0 s | 10 of 10 |

The script decides the outcome, not the binary. Main's binary even runs
1.5.1's script faster. No killed run wrote its state.

**Why 1.5.1's script is fast: it nudges nothing.** It asks for
`gc events --type bead.updated --since 2m` and reads the routing from
`.payload.metadata`, but the events API serves a bead event's payload as
`.payload.bead`, so it never finds a routed pair. Across its 20 runs with the
routing load the stand-ins received no line. Upstream #5968 reports this
("the shipped nudge-on-route order never nudges"), and #9279 made main's
script accept both shapes. The live record agrees: every nudge gc makes is
recorded with its target session, and on 1.5.1 47 nudges reached pool
sessions in 86.8 hours (0.5 an hour, all to implementers, whatever sent
them), against 926 in main's 10.1 hours, 813 of them to control-dispatcher
sessions (`bin/nudge-targets.py`, `notes/t114/nudge-targets.txt`). On 1.5.1
the city's routed work is woken by other means.

**Why main's script times out.** Main's script (since upstream #6197) reads
every event of the last hour, takes the routed pairs above its mark, and for
each new pair lists the target's active sessions and nudges them, one pair
at a time; it writes its mark and its dedup state only after the loop. On
the copied hour it read for about 45 s, then nudged pair by pair until the
bound killed it. In the runs with the routing load, it made a median of 23
nudge deliveries a run, at about 13.0 s a delivery as measured. Each delivery
to a stand-in waited about 4.3 s for a busy state the stand-in never shows;
net of all that waiting, main's own cost is 9.3 s a delivery on
`release-city` and 8.0 s on `main-stage1`, a lower bound since some
deliveries were gc's own retries running beside the script
(`bin/fig110x.py`, `notes/fig110x-step3.json`). At that rate the 173 pairs take 23 to 27 minutes, so the
bound kills the script with or without the stand-ins. A killed run keeps
neither mark nor state, so the next run faces the whole hour again: that is
how the live timeouts ran in long streaks. Live, a run after a completed
one faced only the pairs routed since, which is why some live runs
completed; each scratch run started from no mark by design and faced all
173.

**The watchdog.** Both lines' controller closes an order's tracking bead as
stale after 2 minutes (`orderTrackingSweepWatchdogStaleAfter`, unchanged at
newest main, `cmd/gc/order_dispatch.go:66`), while an exec order's bound is
5 minutes. The open tracking bead is the order's single-flight gate, so
closing it lets the next run fire beside the old one. On main, 140 of
`nudge-on-route`'s tracking beads were closed by that sweep while their runs
were still going, about 3 minutes after the fire, and runs overlapped.

**The cost to the host.** Each killed run of main's script spent 140 to 170 s
of CPU in scratch (user and system, `notes/fig110-step2.json`). If live runs
spent the same, the 135 live timeouts cost about half a CPU on average over
the boot: a reading, not a measurement, and one part of the live host's
contention that the per-call residuals carry.

Where the fix belongs: upstream's. The open pull request #9400 reads 2
minutes a run with a mark and the hour only to catch up, and nudges each
target once a run; the hour's nine target pools would take nine nudges, not
173. The watchdog's case is #5481's. On the city's side, see
[the finding](#nudge-on-route-on-a-move-to-main).

## Cause 4: the 15-minute session wait

owner-merge part 4's spec-review step looked ready and unclaimed from 23:26
to 23:41Z on 2026-11-24. The trace and the event log say it was not ready
(`bin/tickphase.py`, the copied journal). Its native step dependencies held
it behind the task-review setup step, which waited on `verify-test-passes`.
One implementer session worked five steps of the task back to back, from
`implement` at 23:08 to `verify-test-passes` from 23:33 to 23:39, each started
10 to 20 s after the one before. The setup step was unblocked at 23:39:16
and a run-operator session started at 23:39:28; it closed at 23:41:05, the
spec review was unblocked at 23:41:36, and a spec-reviewer session was
created at 23:41:40. The step's dependencies are metadata, not bd edges, so
a bd read showed it ready. No session was asked for late, and nothing on
main delayed it. It needed no scratch reproduction, and there is no fix.

## Cause 5: the late claim

**The rule.** Main's `gc hook --claim`, before any claim tier, retires a
workflow when every bead its input convoy tracks is closed or held
elsewhere: it closes the root and every open step with `gc.outcome=skipped`
and the reason `hook --claim: input convoy work already terminal; nothing to
do` (`skipDoneWorkflow`, `cmd/gc/cmd_hook_claim.go:2542` at newest main). It
reads the convoy's members, never the convoy's own status or the workflow's
own open steps. 1.5.1 has none of it. Upstream's intent, from #6101, #6134,
#6475 and the maintainers' ruling on #9103: a workflow whose input work
finished or moved elsewhere ends ("closing the target should stop the
workflow"). It treats a workflow that settles its own input and must still
run its tail as a bug: #8870, open, triaged p1, with pull requests #8871
(an `input_lifecycle = "graph"` declaration) and #8937 (sparing the teardown
tail) open.

**The live record.** Three retirements, not two, each after its input convoy
closed by itself ("convoy autoclose: all children closed"): a
superpowers-development workflow's closing tail (5 beads at 23:04:50Z),
owner-merge part 4's build at about 01:09Z (its implement step, after which
the session's drain failed), and the same build again at 02:29:37Z (the root
and 14 steps: review, repair-review, publish, finalize and the finalizers).
The live log holds no nudge before any of them. Each claim was the start-up
claim of a session that pool demand had woken 10 to 40 s earlier, while
`nudge-on-route` was timing out throughout. So the Mayor's guess that the
late claim shares `nudge-on-route`'s cause is not supported: the claims were
not late, they fired the rule as written.

**The reproduction.** In each city of the patched pair, with no model: one
task and a convoy tracking it, the city's `superpowers-build-from-convoy`
slung over the convoy with `push=false` and `open_pr=false` (a root and 22
steps), the task closed with `bd close` (the convoy closed itself 33 s later
on 1.5.1 and 68 s later on main), then one claim of the next ready step as its pool. On 1.5.1 the claim
took the step and the 21 others stayed open. On main the claim ran the
retirement, but it did not finish: the input verdict and the retirement share
one context of `hookClaimMutationTimeout`, 10 s (`cmd/gc/cmd_hook_claim.go:82`
and `:2358`), and in scratch, where every command runs at nice 19 and
`ionice` idle on a copy of the live stores, the verdict's reads spent it. The
retirement's writes then failed on an expired context ("timed out after 0s
(caller deadline)"), so the claim kept its candidate and took it: 16 steps
were left marked skipped but open, the step it claimed in progress, and the
root in progress. A second claim, beyond the plan, wrote the rest of the
marks, including the root's reason, and every close timed out again. The
outputs and states are kept in `notes/t111/`. Live, the retirement finished
within its budget, since part 4's root and steps were closed.

**The formula list.** Every formula file of the city's packs was read, 61 in
all, with nothing run: `core` and `bd` as main embeds them, gascity-packs at
the city's pin, and weforge-method's own (`notes/formula-audit.md`). On main
every targeted graph.v2 sling gives its root an input convoy, every drained
item gets a per-member convoy, and the build formulas' decompose and
prepare-convoy steps set the root's input convoy to the implementation
convoy. The compiler adds `workflow-finalize` to every graph workflow, so a
routed step always remains after the member closes.

- **Reached, losing the whole tail after the drain** (review, repair,
  finalize, publish): weforge-method's `superpowers-build-from-convoy`
  (owner-merge part 4's case); gascity's `build-from-convoy`, `build-basic`,
  `build-base`, `build-from-decompose`, `build-from-plan`,
  `build-from-requirements` and `implement`; superpowers'
  `superpowers-build` and `superpowers-implementation`; core's `mol-do-work`;
  and core's `mol-scoped-work` if its submit closes the work bead.
- **Reached, losing only the closing tail** (`close-source-anchor`,
  `workflow-finalize` and the root, closed skipped instead of pass):
  `superpowers-development` (the 23:04Z case) and
  `superpowers-development-item` in both packs; gascity's `do-work`,
  `do-work-item`, `same-session-implement`, `implementation-base` and
  `implementation-item-base`; weforge-method's `do-work`; core's
  `mol-polecat-commit`, `mol-polecat-report` and `mol-prompt-synth`.
- **Not reached by their own steps:** core's `mol-polecat-base` and
  `mol-review-quorum`; bd's `mol-dog-stale-db` (poured by an order, not
  graph.v2); gascity's `build-from-review`, `code-review-base`,
  `decomposition-base`, `design-review`, `fix-convoy`, `fix-loop-base`,
  `gap-analysis`, `github-issue-fix`, `github-issue-triage`,
  `github-pr-review`, `planning-base`, `publish` and `review`; superpowers'
  `superpowers-decomposition`, `superpowers-fix-loop`,
  `superpowers-planning` and `superpowers-review`; weforge-method's
  `publish`. `build-from-review` and `fix-convoy` are retired at their first
  claim if slung on an open convoy whose members are all closed.
- **Fragments**, taking their host's verdict: gascity's `build-basic-review`
  and `github-issue-fix-design-review-work`; superpowers'
  `superpowers-brainstorming`, `superpowers-code-review`,
  `superpowers-plan-review` and `superpowers-task-review`; weforge-method's
  `superpowers-code-review` and `superpowers-task-review`. weforge-method's
  copies and extensions change no verdict.

Not settled by reading: whether a task assigned outside the claimer and the
workflow's seats can fire the rule before any step runs; how the drain
controller handles a skipped item root; and the launchers of `fix-convoy`,
`same-session-implement` and the polecat formulas.

Where the fix belongs: upstream's, in #8870. The city cannot avoid the rule in
its formulas: the verdict reads the convoy's members, so a convoy kept open
would not help, and every build drains its tasks before its review.

## The windows

A window counted when, over its own span, Babbie's steal was under 5%, its
busy share less the scratch processes' own CPU was under 60% of its ten CPUs,
and no one-minute load sample was 8 or more, less the scratch's own run queue
from 2026-12-01 on (see [the method](#the-gate)); a per-call window also
needed no tick of either scratch city inside it. The logger of
`/proc/stat` and `/proc/loadavg` ran from 2026-11-26 18:18Z to 2026-12-10
08:37Z, and the windows ran from 2026-11-27 to 2026-12-10. Over all, 410
windows ran: 303 counted, 106 were refused and one was struck
(`bin/window-tally.py`, `notes/t114/windows.txt`).

| Windows | Run | Counted | Reasons the refused gave (one may give several) | Counted: steal | busy | load max |
| --- | --- | --- | --- | --- | --- | --- |
| `gc version` with no city (v13) | 49 | 30 | steal 19, load 5 | 0.6 to 4.6% | 10 to 48% | 2.5 to 7.1 |
| the patched pair's probes (p19) | 40 | 30 | load 10, a tick inside 8, steal 4 | 0.4 to 1.3% | 12 to 33% | 3.2 to 7.9 |
| the suspects' readings (init, memo, strace) | 14 | 13 | a tick inside 1 | 0.5 to 2.7% | 17 to 43% | 3.2 to 7.8 |
| its store loads (C0, the repeat) | 21 | 12 | load 9, steal 4 | 0.5 to 3.1% | 16 to 26% | 5.0 to 7.1 |
| its profiles (fast probes, card) | 37 | 30 | steal 5, load 3 (6 refused); 1 struck | 0.3 to 4.5% | 9 to 31% | 2.2 to 7.5 |
| its idle ticks | 14 | 6 | load 8 | 0.6 to 2.9% | 18 to 24% | 5.1 to 7.5 |
| its ticks under C0's and the repeat's load | 20 | 12 | load 8 | 0.8 to 2.6% | 24 to 33% | 3.9 to 8.0 |
| `nudge-on-route`'s runs, without and with the load | 95 | 83 | load 11, steal 4 | 0.3 to 4.7% | 6 to 53% | 0.7 to 7.9 |
| the bare pair's probes (p112) | 32 | 30 | load 1, aborted 1 | 0.8 to 4.8% | 13 to 27% | 2.0 to 6.8 |
| its profiles | 35 | 30 | load 3, a tick inside 2 | 0.6 to 2.9% | 13 to 25% | 2.9 to 7.0 |
| the stock cities (p112stock) | 11 | 10 | aborted 1 | 0.3 to 2.3% | 6 to 31% | 1.8 to 4.9 |
| newest main (p113, init) | 12 | 11 | aborted 1 | 1.0 to 2.2% | 14 to 27% | 2.3 to 5.5 |
| the replay's ticks (t113rC0) | 30 | 6 | load 22, steal 7, aborted 5 | 2.7 to 4.8% | 28 to 33% | 6.1 to 8.0 |

"Aborted" is a window a benchmark reading of the live city interrupted; none
counted. The struck window overlapped weforge-infra's full `tests/run` on
metal-1, which the Mayor ruled no window may overlap, though its steal read
0.6%; the strike and its reason are kept in `logs/struck.jsonl`.

Windows passed mostly at night and in the morning hours the Mayor placed. The
first 24 hours of the logger passed 9.8 hours, and on 2026-12-09 no window
passed from 10:00 to 16:00Z (busy 47 to 55%, load 17 to 24), by
`bin/window.py --summary`. The plan's
deadlines were met, with two exceptions: Task 1.10's 72 hours were restarted
from its first window after the operator's decision of 2026-12-02 gave
Babbie to other building changes until 2026-12-07, and the replay's first
deadline passed with no tick window counted, which stopped the work until
the liaison answered (see [the stops](#the-stops)).

## The builds

Each build's `gc version --long`, read through `bin/in none` (no city, a
scratch `GC_HOME`), with its size and the start of its SHA-256
(`notes/versions.txt`):

| Build | `gc version` | Size, bytes | SHA-256 |
| --- | --- | --- | --- |
| `release-city` | `1.5.1+7497.load-once.hook` (commit `4f698fe2`, built 2026-10-24T09:43:04Z) | 135,586,944 | `d825fe94fc10` |
| `release-branch` | the same line | 135,586,944 | `93ed2ff7a163` |
| `main-stage1` | `1.5.2-main.20261123+load-once.hook.native-reads.7835.spawn-storm` (commit `ffd9f6b0`, built 2026-11-23T02:49:28Z) | 153,890,592 | `3b3af58f67db` |
| `release-bare` | `1.5.1+bare` (commit `4f698fe2`) | 135,500,800 | `c4eb7400073b` |
| `main-bare` | `1.5.2-main.20261123+bare` (commit `ffd9f6b0`) | 153,812,704 | `57cd5452d6e0` |
| `main-newest-bare` | `1.5.2-main.20261209+bare` (commit `bdffdda2`, built 2026-12-09T02:32:42Z) | 155,003,520 | `654cd5930b74` |

- `release-city` is the live supervisor's own binary, copied; the 1.5.1 side
  of every patched figure is this binary, as the city runs it.
- `release-branch` is weforge-method's `.#gc-unwrapped-release`: the same
  version and size, a different content, and level with `release-city` on
  `gc version` (CPU 1.002 [0.979, 1.016]).
- `main-stage1` is weforge-method's `.#gc-unwrapped-main`, stage 1's own
  derivation, built again since its output had left the store; its check
  phase passed.
- The bare builds are `bin/bare.nix` over the same expression without its
  series and with no check phase. `main-newest-bare` is the same file with
  `base` set to `bdffdda2`. Newest main's `go.mod` was not tidy for
  `go mod vendor` (upstream builds with Bazel), so `bin/newest-tidy.patch`,
  made by `go mod tidy` with Go 1.27.4, adds the one line it asked for,
  `github.com/google/go-cmp v0.7.0 // indirect`, which selects no other
  version.
- The profiling builds are each of the four with `bin/cpuprofile.patch`:
  `1.5.1+series-prof`, `1.5.2-main.20261123+series-prof`, `1.5.1+bare-prof`
  and `1.5.2-main.20261123+bare-prof`. Each served only the calls that asked
  for a profile; the cities' supervisors stayed on their own builds.

Main's binary is 18.3 MB (13.5%) larger than 1.5.1's. Upstream v1.5.1 is
built with Go 1.26.10 and main with Go 1.27.4; newest main still asks for Go
1.27.4.

## The method

### The ground

Everything ran under `/var/mnt/scratch/main-call-cost/`: the copies of the
live record, the builds, the scratch cities, the raw logs and the scripts.
The live city's files were read only at the paths the spec names, and copied
first: its event log over stage 1's span, stage 1's two reading files with
their ledgers and every reading on 1.5.1 beside them, the reconciler's trace
for the main boot's days, and the supervisor's journal for the main boot.
Scratch cities were made from one restore of the live stores' backups and the
live config, each with its own `GC_HOME`, ports and tmux socket, never more
than two at once. Every scratch command ran through `bin/in`, which runs in
the city's directory under `nice -n 19 ionice -c3 env -i`, with the city's
own `bin/` first on `PATH`, and refuses to run unless `gc`, `bd` and `tmux`
resolve there.

### The harness

`bin/probe.py` timed every call, one call at a time, in rounds whose order
rotated each round, so that each build was measured alone. It is the only
timer of every per-call figure:

```python
#!/usr/bin/env python3
"""Run one call and record it as one JSON line: its command, its start and
end, its user and system CPU (with every child it waited for), its exit, its
config loads and the supervisor's CPU over it. Its output goes to files."""
import ctypes, json, os, signal, sys, time, uuid

TICK = os.sysconf("SC_CLK_TCK")
CALLS = "/var/mnt/scratch/main-call-cost/logs/calls"

def proc_cpu(pid):
    """utime and stime of a process, in seconds, from /proc/<pid>/stat."""
    with open(f"/proc/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return int(fields[11]) / TICK, int(fields[12]) / TICK

def become_subreaper():
    """Adopt every orphaned descendant (prctl PR_SET_CHILD_SUBREAPER), so
    that none outlives the call unseen, even one that left the group."""
    if ctypes.CDLL("libc.so.6", use_errno=True).prctl(36, 1, 0, 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "prctl(PR_SET_CHILD_SUBREAPER)")

def signal_adopted(sig):
    """Signal every child of this process: the leader and the adopted."""
    me = str(os.getpid())
    for entry in os.listdir("/proc"):
        if entry.isdigit():
            try:
                with open(f"/proc/{entry}/stat") as f:
                    if f.read().rsplit(")", 1)[1].split()[1] == me:
                        os.kill(int(entry), sig)
            except (FileNotFoundError, ProcessLookupError):
                pass

def group_alive(pgid):
    """Whether any process, a zombie leader included, is left in the group."""
    try:
        os.killpg(pgid, 0)
        return True
    except ProcessLookupError:
        return False

def signal_group(pgid, sig):
    try:
        os.killpg(pgid, sig)
    except ProcessLookupError:
        pass

def main():
    meta = json.loads(sys.argv[1])  # build, probe, round, window, city, timeout, supervisor_pid
    argv = sys.argv[2:]
    become_subreaper()
    call = uuid.uuid4().hex
    out = open(f"{CALLS}/{call}.out", "wb")
    err = open(f"{CALLS}/{call}.err", "wb")
    sup = meta.get("supervisor_pid")
    sup_before = proc_cpu(sup) if sup else None
    start_wall, start = time.time(), time.monotonic()
    pid = os.fork()
    if pid == 0:
        os.setsid()
        os.dup2(out.fileno(), 1)
        os.dup2(err.fileno(), 2)
        os.execvp(argv[0], argv)
    deadline = start + meta["timeout"]
    status = usage = end = None
    term_at = killed_at = None
    timed_out = stray = unkillable = False
    while True:
        # Reap every child that has ended: the leader, and any descendant
        # adopted as this process is the subreaper.
        children_left = False
        while True:
            try:
                done, st, us = os.wait4(-1, os.WNOHANG)
            except ChildProcessError:
                break              # no child at all is left
            if done == 0:
                children_left = True
                break              # children are left, none has ended
            if done == pid:
                status, usage, end = st, us, time.monotonic()
        if status is not None and not group_alive(pid) and not children_left:
            break
        now = time.monotonic()
        if term_at is None:
            if status is None and now > deadline:
                timed_out = True
            elif status is not None and now > end + 1:
                stray = True       # the leader is gone, a descendant is not
            if timed_out or stray:
                term_at = now
                signal_group(pid, signal.SIGTERM)
                signal_adopted(signal.SIGTERM)
        elif killed_at is None and now > term_at + 5:
            killed_at = now
            signal_group(pid, signal.SIGKILL)
            signal_adopted(signal.SIGKILL)
        elif killed_at is not None and now > killed_at + 5:
            unkillable = True      # the window stops; Decision 15's teardown
            break
        time.sleep(0.005)
    out.close(); err.close()
    loads = None
    with open(f"{CALLS}/{call}.err", errors="replace") as f:
        for line in f:
            if line.startswith(meta.get("load_prefix", "\0")):
                loads = int(line.rsplit(":", 1)[1])
    sup_after = proc_cpu(sup) if sup else None
    meta.update({
        "call": call, "argv": argv, "start": start_wall,
        "end": start_wall + ((end or time.monotonic()) - start),
        "wall": (end or time.monotonic()) - start,
        "user": usage.ru_utime if usage else None, "sys": usage.ru_stime if usage else None,
        "exit": os.waitstatus_to_exitcode(status) if status is not None else None,
        "timed_out": timed_out, "stray": stray, "unkillable": unkillable, "loads": loads,
        "supervisor_user": sup_after[0] - sup_before[0] if sup else None,
        "supervisor_sys": sup_after[1] - sup_before[1] if sup else None,
    })
    print(json.dumps(meta), flush=True)

if __name__ == "__main__":
    main()
```

The probe set is the benchmark's: `gc --city <c> version`,
`gc --city <c> bd show <bead> --json`, bare `bd show <bead> --json` in the
city's store, `gc --city <c> events --seq`,
`gc --city <c> events --type bead.updated --since 2m` and
`gc --city <c> weforge-method capacity`, the card in rounds 0, 3, 6 and 9 of
a ten-round window. A probe's line difference is the median over rounds of
the paired log ratio of its two builds' calls in the same round, and its 95%
interval a block bootstrap of 2000 resamples over counted windows
(`bin/analyze-calls.py`). A probe regresses when its interval lies above
zero in client CPU or in wall time. Failed calls are kept and never counted;
no counted figure here lost a call.

### The bare builds

`bin/bare.nix` is weforge-method's own expression without its series:

```nix
# A line's gc from weforge-method's own expression, without its series.
# base, for another main commit: { rev, hash, commitTime, commitDate }.
{ repo, line, base ? null, vendorHash ? null, keepSeries ? false, extraPatches ? [ ], suffix ? "bare" }:
assert base == null || line == "main";
let
  flake = builtins.getFlake ("git+file://" + toString repo);
  pkgs = import flake.inputs.nixpkgs { system = "x86_64-linux"; };
  lined = pkgs.callPackage (repo + "/nix/gascity.nix") { inherit line; };
  patched = lined.gc;
  pinned = builtins.fromJSON (builtins.readFile (repo + "/nix/gascity-main/base.json"));
  head = builtins.head (builtins.split "\\+" patched.version);
  prefix = if base == null then head else "${builtins.head (builtins.split "-" head)}-main.${base.commitDate}";
  version = "${prefix}+${suffix}";
  from = [ patched.version ] ++ pkgs.lib.optionals (base != null) [ pinned.rev pinned.commitTime ];
  to = [ version ] ++ pkgs.lib.optionals (base != null) [ base.rev base.commitTime ];
in
patched.overrideAttrs (prev: {
  pname = "gascity-${suffix}";
  inherit version;
  patches = (if keepSeries then prev.patches else [ ]) ++ extraPatches;
  doCheck = false;
  ldflags = map (builtins.replaceStrings from to) prev.ldflags;
} // pkgs.lib.optionalAttrs (base != null) {
  src = pkgs.fetchFromGitHub { owner = "gastownhall"; repo = "gascity"; inherit (base) rev hash; };
  # The first build of a new commit uses the fake hash, whose mismatch
  # message gives the real one for the second.
  vendorHash = if vendorHash == null then pkgs.lib.fakeHash else vendorHash;
})
```

It skips the check phase, since the series' tests are what that phase runs,
and it renames the version so that `gc version` tells a bare binary from a
patched one.

### The CPU profile

`bin/cpuprofile.patch` is the only change a profiling build carries. It is a
measuring tool, carried nowhere:

```diff
diff --git a/cmd/gc/main.go b/cmd/gc/main.go
--- a/cmd/gc/main.go
+++ b/cmd/gc/main.go
@@ -10,6 +10,7 @@
 	"log/slog"
 	"os"
 	"path/filepath"
+	"runtime/pprof"
 	"slices"
 	"sort"
 	"strings"
@@ -30,7 +31,21 @@
 )
 
 func main() {
-	os.Exit(mainExitCode(os.Args[1:], os.Stdout, os.Stderr))
+	os.Exit(func() int {
+		// main-call-cost's profiling builds only (Decision 2). "%p" in the
+		// path becomes the process id, so that each gc process a probe
+		// starts (the capacity card's children among them) writes its own
+		// profile rather than truncating another's.
+		if path := os.Getenv("GC_CPUPROFILE"); path != "" {
+			path = strings.ReplaceAll(path, "%p", fmt.Sprint(os.Getpid()))
+			if f, err := os.Create(path); err == nil {
+				if pprof.StartCPUProfile(f) == nil {
+					defer func() { pprof.StopCPUProfile(); _ = f.Close() }()
+				}
+			}
+		}
+		return mainExitCode(os.Args[1:], os.Stdout, os.Stderr)
+	}())
 }
```

The profile starts in `main()`, after package initialization, so it does not
see the start, which `inittrace` alone reads. A short call gives few samples
at 100 Hz, so each probe's profile merges the 200 calls of its counted
windows. The `%p` substitution is the one change from the plan's Decision 2,
so that the card's child `gc` processes each keep their own profile.

### The gate

`bin/gate.py` wrote the raw counters of `/proc/stat` and `/proc/loadavg`
every 10 s, so that each window's figures come exactly from the samples at
its ends; `bin/window.py` judged each window. Two changes to the gate were
made on the way, each recorded on the change's task with its reason:

- **A tick inside a window** was counted by overlap, not only by a tick begun
  and ended inside it (2026-11-28), which is stricter.
- **The load bound** is read less the scratch's own running tasks, counted by
  `bin/runq.py` from `/proc` and averaged as the kernel averages its load
  (2026-12-01). Under a scripted bd load the load's own run queue is the
  condition being measured, and the busy bound already took out the scratch's
  own CPU. This was the Mayor's call as the liaison's envoy; windows judged
  before it stand under the stricter rule.

### The store server's load

`bin/bd-load.py` drove the scratch stores with `bd` calls at C0's total rate
(217.0 a minute) and the repeat's (282.8), with Poisson arrivals, at most four
at once, in the ledger's disjoint buckets: other reads as `bd list --json`
(83.0 and 110.7 a minute), show and query as `bd show --json` (95.1 and
131.1), writes as `bd update --set-metadata` on beads made for the load (29.2
and 32.7), and SQL as `bd sql` (9.6 and 8.3). Neither the trace nor the
journal gives each kind's split over the five stores, so the load was spread
equally over them. A store window counted only when its total and every
bucket came within 5% of the target, and every counted one did, with no
failed call.

### The event log's copy

`bin/shift-events.py` cut the copied event log at stage 1's busiest hour
(2026-11-24 18:37 to 19:37Z, 2,595 events) and shifted every timestamp by one
constant so that the hour ended as the run began, keeping every seq.
`bin/anchor.py` accepted a run only when it was invoked at most 10 s after the
hour's end, its lookback missed under 1% of the hour's events, the
supervisor served the copy's last seq before the run, and a read after it
held every event of the copy in its span; a run that failed any was
discarded and its shift redone.

### The decomposition

`bin/terms.py` assembles every term with its 2000 bootstrap draws from the
raw logs, and `bin/decompose.py` sums them (Decision 12). Draws of terms from
the same experiment are paired draw by draw, and those of different
experiments drawn independently; the live medians `S` and `R` are taken as
fixed. Five choices differ from the plan's Decision 12, each for a reason
the measurement met:

- **The work's share is shown only where it survives leaving one reading
  out.** The fit has six live readings on 1.5.1 (five for the counts), so
  its block bootstrap has nine distinct draws and intervals too narrow to
  judge by. A share is shown only where `W` keeps its sign with any one
  reading left out, and a fit whose prediction is not positive counts as a
  failure. That kept bare `bd show` and the bd counts, and set aside the
  capacity card, `gc bd show`, `events --seq`, `gc version` and the tick.
  Claims and steal are not too closely tied to tell apart (correlation 0.25,
  0.48 for the counts).
- **The host's share also takes out bare `bd show`'s own work share**,
  `H = G_bd - T_bd - Q_bd - W_bd`, since leaving it in would count the work
  twice wherever a row's own `W` is shown.
- **The orders term `O`** is new. 1.5.1's tick runs order dispatch inside it
  and main's does not, and every scratch order is held, so no scratch window
  shows it. `O` is `ln` of the median of R0's ticks less their order
  dispatch over the median tick, -0.293 (-9.9 s), with a bootstrap over R0's
  173 ticks.
- **The tick's `Q` is the replay's** once it ran, under C0's work on both
  builds; the idle `Q` is given beside it. The idle tick's per-tick trace was
  pruned by the scratch supervisors' own retention, so its interval comes
  from the windows' medians kept in `notes/tick110.json`.
- **The residual is also given as a difference**, `S - R exp(G - U)`, in the
  row's units.

### The suspects' readings

`inittrace` ran on 50 `gc version` calls a build in gated windows outside the
counted ones; the memo comparison on 50 calls a probe with and without
`GC_NO_LOAD_MEMO=1`; `strace -f -e trace=openat` on 20 calls a probe a build,
kept whole; the supervisor's CPU over each call from the harness; and the
request's wall time from the scratch supervisor's API log lines.

### `nudge-on-route`'s stand-ins

gc judges a session alive by the process its tmux pane shows and a claude or
codex session ready by its prompt. The scratch's scripted agent ran as
`sleep`, so gc recycled each target session as dead. Each of the nine
targets therefore ran a stand-in (`bin/standin110.sh`): a copy of `bash`
named for the process gc looks for, showing the provider's prompt, recording
each line typed into it, and running no model. A nudge met a prompt that took
the line, and never a busy state. The guard that refused a run on any event
after the copy allowed, for these runs only, three classes it counted per
run: the target sessions' own events, the execution reconcile's
`step_completed` events for the copied stores' open runs as the sessions
woke, and gc's retries of nudges an earlier run had queued. The routed
updates reached the log through the supervisor's cache re-read, as a live
routing does.

## The safety contract

The comparison's contract held for every scratch city, checked by
`bin/preflight.sh` before each start and `bin/postflight.sh` after it and at
the end of each task, which fail closed: every scratch process at nice 19;
`benchmark` and `github-mirrors` on the skip list and every order held;
providers scripted, running no model; every session bead copied from the live
city closed in the copy; the mended tmux shim, refusing any session but the
city's own in both its forms; no `BEADS_*`, `GC_*` or `BD_*` variable but
those `bin/in` sets; the stores' remotes and backups empty; the ports free
before the start and held only by the city's own processes after it; and
every process's environment naming the city's own `GC_HOME` and no live path.

The checks' outputs are in `notes/`, counted by `bin/safety-tally.py`
(`notes/t114/safety-tally.txt`). 157 preflight outputs are kept, one of them
a planted fault's. Seven hold a failure, and each refused its start as
built: a port a previous supervisor still held (two), a store's text check
that could not run (two), the event log copy (two, the stop of 2026-12-07
and a trial the next day), and the planted fault. 60 postflights ran; one
failed, on a session count that the closing of the target sessions had made
wrong, and it passed once the list kept the closed sessions' lines. Every
one of the 29 teardowns left nothing running under its city.

### The stops

- **2026-11-27, check 2 and three comment lines.** The fetched weforge-method
  pack held three TOML comment lines naming example secret paths. The
  liaison answered that a whole-line TOML comment does not fail the check;
  a `#` line inside a multi-line string still does.
- **2026-12-07, the event log copy.** The copy is the live log by nature, so
  its payloads name live paths, and check 2 refused the city. The liaison
  answered (A): check 2 exempts the copy and only it, proven by checksum to be
  the shift of the scratch tree's own copy, on the condition that a planted
  case show nothing in a scratch city acts on a path it reads from the log.
  The proof: a copy with every live-path prefix rewritten to a canary tree
  outside the scratch tree (766 paths), watched by inotify and by sampling
  every scratch process's working directory and open files each second,
  through each city's start-up replay, both scripts and three patrol ticks.
  It passed on both cities with no event and no hit, after one run that
  another session's file search touched was not counted. Its limit: a bare
  `stat` or a failed lookup is seen by neither means.
- **2026-12-09, the replay's deadline.** None of the replay's tick windows
  counted in its first span (load 8.4 to 11.7 after the scratch's own share,
  and five readings of the benchmark). The liaison answered: retry overnight,
  since the tick's residual was the one part of the gap a quiet-machine test
  could still decide. It counted six windows from 03:24Z on 2026-12-10.

### Two breaches, both found and undone

- **The scratch layout poked the scratch cities' ticks.** Every `gc` call
  runs `git status` in its cached pack repositories, which creates and removes
  `.git/index.lock`, and the supervisor's config watcher filtered only paths
  under a `.gc` directory. The scratch `GC_HOME` had none, so about half the
  `gc` calls poked a full tick, and the first day's windows were all refused.
  Each scratch city's `GC_HOME` was moved to `<city>/home/.gc`, the live
  layout, after which the probes poked no tick. The live city was never
  affected. Upstream fixed the watcher on 2026-12-10 (`2928014f0`, #6033),
  which now skips `.git` at any depth.
- **One bare `gc version` wrote into the live `GC_HOME`.** On 2026-12-09 at
  02:48:13Z a build script printed a profiling build's version from a bare
  shell, not through `bin/in`, breaking the rule that exists for exactly this
  failure. The call created one synthetic pack cache directory (3.2 MB) in the
  live `GC_HOME`; nothing else there changed. The Mayor removed it at 02:49Z,
  and the script now prints versions through `bin/in none`. No `gc`, `bd` or
  `dolt` command ran against the live city's stores or supervisor at any
  time.

## The findings and their proposed changes

Each finding is for the operator and the Mayor, with a change of its own to
open if they choose. This change opens none of them.

### The benchmark counts each order failure twice

The supervisor writes each `gc: order exec` line to its journal twice, once
with Go's log timestamp, and the benchmark's journal reader counts both. So
R1's 104 order failures were 52, and the repeat's 84 were 42. It was so on
1.5.1 too.

- **Proposed change:** `benchmark-order-failures`, in weforge-method's
  benchmark (`src/benchmark/journal.rs`): count each failure once, by the line
  without the second timestamp or by deduplicating each seq. Small: one
  function and a test with a doubled journal fixture.

### Every convoy build loses its tail on main

Until upstream fixes #8870, a fresh stage 1 on main retires the tail of every
formula in [the "whole tail" list](#cause-5-the-late-claim) once its drain
closes the convoy's members (review, repair, finalize and publish), and closes
the closing tail of the "closing tail" list skipped instead of pass. The
city's formulas cannot avoid it.

- **Proposed change:** `graph-owned-tails`, in weforge-method's main series
  (`nix/gascity-main/`), only when the city next tries main and upstream has
  not yet merged a fix: carry the upstream pull request that lands (#8871 or
  #8937) as a patch, with its own test, and prove it by this record's
  scratch reproduction ([cause 5](#cause-5-the-late-claim)), which should then
  take the step on main as it does on 1.5.1. Small to medium, depending on the pull request.

### `nudge-on-route` on a move to main

On 1.5.1 the city's `nudge-on-route` nudges nothing, so routed work is woken
by other means. On main the order works, and on any hour holding more routed
pairs than it can nudge in 5 minutes, it times out every run, costs the host
about 150 s of CPU a run, and overlaps itself under the 2-minute watchdog.

- **Proposed change:** `nudge-on-route-main`, in weforge-method's main series,
  when the city next tries main: carry upstream #9400 (or its successor) if it
  has not merged, or hold the order in the city until it does. Small: one
  pack script. The test is this record's timing in
  [cause 3](#cause-3-nudge-on-routes-timeouts): main's script on the shifted
  busiest hour finishes inside 300 s on `main-stage1`.

### Re-lock before a fresh stage 1

The double validation needs a city whose `packs.lock` pins another commit
than the build's bundled one. The stock cities suggest that a city locked to
main's commit pays little of it, but that was not measured on the city.

- **Proposed change:** `main-relock-check`, in gc-main-lane's next stage: in a
  scratch pair, re-lock the city's packs under main and time `events --seq`
  and the card against this record's figures. Small: one restore and ten
  gated windows. If it holds, the next stage 1 re-locks as part of its
  deploy, until upstream's fix lands.

Two facts for the operator need no change of their own. A fresh stage 1
should build from a main past #8566, since stage 1's main's idle supervisor
spent three to four times 1.5.1's background CPU and newest main does not. And newest
main's idle supervisor runs more bd processes than stage 1's main did, so the
bd count gate would meet them again; that is city-performance's store work,
not this change's.

## Upstream drafts

Each draft is ready for the Mayor to post under the operator's standing
decision of 2026-11-16; this change's session posted nothing. Each was checked
against upstream's tracker by a read-only search on 2026-12-10 and is marked a
new issue or a comment on the issue or pull request found. Where a draft gives
a reproduction this record did not run as written, it says so.

Open issues found that bear on the drafts but are not their targets: #5314
(`nudge-on-route` subscribes to every `bead.updated` and slows under load),
which Draft 3 names, since the fix in flight is #9400; #8611 (the order's dedup
state is never persisted with jq 1.6), another way the state is lost, though
here it was the kill; #7258 (the per-pass cap stretches order cadence) and
#9100 (an event line over 1 MiB stalls every event order), neither seen here;
and #9325 (`build-basic` retires its workflow with this reason), one case of
#8870, which holds the fixes in flight. #6036 and #6033, the config watcher's
reaction to `.git`, are fixed by `2928014f0`.

### Draft 1, a new issue: the bundled gascity cache is validated twice on every config load

**Title:** perf(config): a city locked under an older release validates two
synthetic gascity caches on every config load (about +58 ms a gc call)

**Gas City version:** measured at `ffd9f6b0c`; the code is unchanged, and
the timing level, at `bdffdda2`, and the code unchanged at `2928014f0`.

**What we saw.** We timed `gc events --seq` and `gc events --type bead.updated
--since 2m` on v1.5.1 (`4f698fe2`) and on main, both built from source without
patches, in an idle city on a quiet machine (steal under 5%, one call at a
time, 300 calls a build). Main costs 15.5% and 15.9% more client CPU. A CPU
profile of 200 calls a build puts the difference in
`EnsureBuiltinRuntimeAssets`: 61 ms a call on v1.5.1 against 120 ms on main.
Within it, `ensureRequiredBuiltinSourcesCached` rises from under 3 ms to 29.5
ms, and `lockedBundledImportsUsable`, absent from v1.5.1's profile, takes 28
ms; `ValidateSyntheticRepo` runs 37 ms a call against 75 ms. A command that
runs several `gc` processes pays it in each: 69 against 148 ms a process in
our city's heaviest command. On the builds our city runs, which carry a few
patches of ours on each line and show the same profile, `strace -f -e
trace=openat` counts 1,482 opens under the pack cache a call on v1.5.1 and
2,345 on main: main walks every directory of the cached gascity pack
repositories twice.

**Why.** The city's `packs.lock` was written under v1.5.1 and pins `core` and
`examples/bd` at v1.5.1's bundled gascity commit `2e643dc2`, which main lists
in `SupersededBundledPackImportVersions`
(`internal/config/public_packs.go:63`). Main bundles `e38ce9cc`
(`BundledPackImportVersion`, `:52`). So the GC_HOME cache holds two synthetic
gascity caches with the same content hash, and each pass of
`EnsureBuiltinRuntimeAssets` (`cmd/gc/embed_builtin_packs.go:70`) validates
both: the required builtin sources through
`ensureRequiredBuiltinSourcesCached` (`:276`) and the locked bundled imports
through `lockedBundledImportsUsable` (`cmd/gc/legacy_pack_preflight.go:113`).
On v1.5.1 the two are one directory and the verifier's memo answers the
second check. The function and the verifier are the same on both lines; what
differs is that main is handed two directories of one content.

**How to reproduce.** We have not run this exact sequence; it is what the code
and two readings lead us to expect. `gc init` a city with v1.5.1, so that its
`packs.lock` pins `2e643dc2`; then run main's `gc events --seq` in it under
`strace -f -e trace=openat` and count opens under `$GC_HOME/cache/repos/`, and
again in a city made by main's own `gc init`. Our two readings: the first case
on a copy of our city, as above; and the second in stock cities each made by
its own build's `gc init`, offline and holding nothing of ours, where main's
`events` probes cost only 0.022 to 0.026 s more CPU than v1.5.1's, close to
the 0.020 s that `gc version` alone costs more, against 0.095 s in our city
locked under v1.5.1.

**What would fix it.** Validate one content once per process, keyed by its
content hash, or skip validating a superseded pin's synthetic cache whose
content hash matches the current bundled one. A test: in a city locked to a
superseded bundled commit, `EnsureBuiltinRuntimeAssets` walks the gascity
cache once.

### Draft 2, a new issue: a gc process costs about 20 ms more CPU before main than on v1.5.1

**Title:** perf(cli): a gc process spends about 20 ms more CPU before `main()`
on main than on v1.5.1

**Gas City version:** measured at `ffd9f6b0c`; level at `bdffdda2`.

**What we saw.** `gc version` loads no config, so it mostly measures the
binary's start. On a quiet machine, one call at a time, both built from
source without patches: with no city, main costs 12.8% more client CPU than
v1.5.1 (0.107 against 0.122 s, 300 calls a build); in an idle city, 8.2%
(0.304 against 0.328 s); and in a stock city made by each build's own
`gc init`, 16.9% (+0.020 s). A CPU profile that starts in `main()` sees
little of it (100 against 106 ms a call, most of the difference lying
before `main()`). `GODEBUG=inittrace=1` on 50 calls a build shows package
initialization grown: 507 packages against 488, 10.0 against 7.3 MiB and
62,894 against 51,695 allocations at init, and 18.6 ms more of summed init
clock (86.2 against 104.8 ms). Init clock is elapsed time, not CPU, so it is
a likely part of the gap, not a measure of it. The largest growth is in
`main`, `internal/session`, `json-iterator`, `olebedev/when/rules/nl`, and the
new `internal/connect`, `internal/opjournal` and `encoding/json/v2`.
Package-level `regexp.MustCompile` calls in `cmd/gc` and `internal/` rose
from 123 to 193, and map literals from 99 to 174. Newest main is level with
`ffd9f6b0c` in CPU (511 packages, 10.1 MiB at init).

**How to reproduce.** Outside any city, run `gc version` with
`GODEBUG=inittrace=1` on each build and sum the clock time of its `init`
lines, or time `gc version` alternately on the two builds.

**Why it matters.** Every `gc` process pays it, and agents, hooks and order
scripts start many short ones. Our guess, not measured, is that compiling
package-level regular expressions and building large maps lazily, on first
use, would take part of it out of commands that never use them.

### Draft 3, a comment on pull request #9400: nudge-on-route's timeouts, measured

We ran main's `nudge-on-route.sh` (at `ffd9f6b0c`, after #6197) and v1.5.1's
by hand, on a copy of one busy hour of our city's event log (2,595 events,
173 distinct routed pairs), shifted so that the hour ended as each run began,
with the seq mark and the dedup state removed before each run and a run past
300 s killed as the order's default exec timeout kills it. Ten runs each, on
our city's v1.5.1 build and our city's main build (each with a few patches of
ours, none touching this script or the order dispatch), then the same with
routed updates arriving at our live rate (1.5 a minute) and a session for
each of the nine target pools:

- main's script was killed at 300 s in all 40 runs, on both binaries;
- v1.5.1's script finished in all 40, on both binaries, at medians of 1.8 to
  5.4 s and a p95 of at most 6.7 s, because it reads `.payload.metadata` and
  the API serves `.payload.bead`, so it finds no pair (#5968) and nudges
  nothing.

Main's script found the pairs and nudged them one at a time. In the runs with
the routed updates, it made a median of 23 deliveries a run at about 13 s
each as measured, or 8 to 9 s net of our stand-in sessions' wait for a busy
state, so the hour's 173 pairs need 23 to 27 minutes. A killed run writes
neither its mark nor its state, so the next run reads the same hour again.
Live, over 10 hours on main, the order fired 240 times, and 135 were killed
at the bound, in two streaks of 83 and 52 in a row. Each killed run spent 140
to 170 s of CPU in our runs.

So the two parts of this pull request that matter most for us are the 2m
read with the mark and one nudge per target a run: our hour's 173 pairs go to
nine targets. This is the cost #5314 reports, at its extreme. To reproduce without our log: route about 170 beads to a few
pools within an hour (`bd update --set-metadata gc.routed_to=<pool>`), keep
one session active in each pool, remove the order's seq and state files, and
run the script by hand; we expect it killed at 300 s, as ours was. One more
observation, beyond this pull request: since the order's default bound is
300 s and the controller's watchdog closes a tracking bead as stale after 2
minutes (#5481), live runs past 2 minutes overlapped; 140 of the order's
tracking beads were closed by the sweep while their runs were still going.

### Draft 4, a comment on issue #5481: the watchdog closes event orders' tracking beads too

The same mechanism reaches event-triggered exec orders, not only cooldown
orders. On main at `ffd9f6b0c` the core order `nudge-on-route` (`trigger =
"event"`, `on = "bead.updated"`, no timeout set, so 300 s) ran past 2 minutes
on most fires in our city. Over 10 hours, 140 of its tracking beads were
closed by the stale-tracking watchdog about 3 minutes after the fire, while
the run was still going, and the next `bead.updated` fired a second run
beside it. `orderTrackingSweepWatchdogStaleAfter` is still 2 minutes at
`bdffdda2` and at `2928014f0` (`cmd/gc/order_dispatch.go:66`), against the
300 s default exec bound (`internal/orders/order.go`). To reproduce, which we
read from the code and our city's record and have not run as written: an exec
order with `trigger = "event"` on `bead.updated` whose script sleeps 200 s;
update a bead to fire it, then another after about 150 s. We expect the
first run's tracking bead closed by the sweep at about 2 minutes and a second
run started beside the first. Deriving the stale cutoff from the order's
effective timeout, as the comment above suggests, would cover both kinds.

### Draft 5, a comment on issue #8870: a city whose every convoy build loses its tail

Our city ran main at `ffd9f6b0c` for 10 hours and met this through its own
build formula, which, like gascity-packs' `build-from-convoy`, is slung on an
implementation convoy and has a prepare step point the root's
`gc.input_convoy_id` at it. The convoy closes by itself when its tasks close
("convoy autoclose: all children closed"), before review and publish run. In
those 10 hours three claims retired workflows that way: one workflow's
closing tail (5 beads, closed skipped instead of pass), and one build twice,
the second time the root and 14 steps (review, repair-review, publish,
finalize and their finalizers). Each claim was the start-up claim of a
session that pool demand had just woken; none followed a nudge.

We reproduced it with no model on main and on v1.5.1: one task, a convoy
tracking it, our build formula slung over the convoy (a root and 22 steps),
the task closed, then one `gc hook --claim` as the next step's pool. v1.5.1
took the step; main ran the retirement. Without our pack, we expect the same
with gascity-packs' `build-from-convoy` slung on a one-task convoy, though we
did not run that. Reading our formula packs (61 formula files, nothing run),
11 formulas lose their whole tail after the drain on main, and a 12th when its
submit closes the work bead: gascity-packs' `build-from-convoy`,
`build-basic`, `build-base`, `build-from-decompose`, `build-from-plan`,
`build-from-requirements` and `implement` among them. 13 lose their closing
tail (`close-source-anchor`, `workflow-finalize` and the root), the `do-work`
and `superpowers-development` families among them. Keeping the convoy open
would not help, since the verdict reads the members. We would use either
#8871's declaration or #8937's teardown exemption; the first covers our
builds' review and publish, which are not teardown.

### Draft 6, a comment on issue #9178: the retirement shares the claim's 10 s budget and can stop halfway

The same shared budget reaches claim-time input retirement. In
`hookRetireIfInputSettled` (`cmd/gc/cmd_hook_claim.go:2358` at `bdffdda2`)
the input verdict's reads and the retirement's writes run under one context
of `hookClaimMutationTimeout` (10 s, `:82`). On a slow store (our
reproduction ran every command at nice 19 and `ionice` idle on a copy of a
live store), the verdict spent the budget, and the retirement's metadata
writes and closes failed with "timed out after 0s (caller deadline)". The
retirement is not atomic, so it left a half-retired workflow: 16 of 22 steps
marked `gc.outcome=skipped` but open, the root in progress. The claim then
kept its candidate and claimed it, a step of the workflow it had just judged
to have nothing to do. A second claim wrote the remaining marks, the root's
close reason among them, and every close timed out again, so the workflow was
left wholly marked skipped and wholly open. To reproduce without our store:
the steps of #8870's case, with the store slowed so that the verdict's reads
take longer than 10 s, as this issue's own sketch slows it. A separate budget
for the retirement's writes, as `claimMutationContext` gives the claim's CAS,
and not claiming from a workflow whose retirement failed, would close both
halves.
