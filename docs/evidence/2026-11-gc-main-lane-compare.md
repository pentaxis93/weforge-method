# gc-main-lane: 1.5.1 and main under the same load

[The proving](2026-11-gc-main-lane-proving.md) failed two of its fourteen
checks: check 4 (the session's hook pair past its 15 s bound, main with the lane
off, only under load) and check 6 (`wake-closed`'s read of the events past the
wake's 20 s bound, on a read that took about twice 1.5.1's). The proving timed
1.5.1 and main at different hours, under different loads. Stage 1 waits until
both checks are settled on evidence that compares the two builds under the same
load. This record is that evidence.

It was taken on Babbie on 2026-11-24, 08:47 to 10:16Z, by the hand charged with
the comparison, working alone. The scratch tree is
`/var/mnt/scratch/gc-main-lane/compare/`, and its scripts, notes and run logs
are kept there; `bin/analyze.py` computes this record's hook and probe figures
from them. Its cities were removed when their runs ended. No `gc`, `bd` or
`dolt` command ran against the live city, apart from the hand's notes on its
own bead and its mail. The live city's files were only read: its store
backups, its config and its event log, which was copied. Times are UTC. No
store ID appears here.

## In short

- **Check 4: under the same load main is not worse than 1.5.1, and at the
  lighter level it is better.** The two cities ran at the same time on one
  machine. At L0 (load 12 to 31, 76% busy), main's hook pair ran at a median of
  8.6 s, and none of its 32 runs exceeded 15 s. 1.5.1's ran at 11.7 s, and 4 of
  30 exceeded it. With eight busy loops added (L8, 98% busy), both exceeded the
  bound in nearly every run: main 12 of 16, 1.5.1 14 of 15. In every row the
  pair's time is the mail check's, and main's mail check is the faster one.
  This record does not isolate why. The proving's four overruns came from the
  load, not from the build: at L0, main did not exceed the bound once.
- **Check 6: under the same load, main's read is not twice 1.5.1's; it is
  about the same.** Paired round by round, main took 0.4 s longer at L0 (slower
  in 13 of 20 rounds) and 0.5 s longer at L8 (8 of 15), on medians of 15 and
  31 s. Main's supervisor sends the events faster (by 0.9 s at L0, faster in all
  20 rounds), and main's client starts slower (by 1.5 s at L0, slower in all
  20). The client's start takes most of the read in both builds. Both lines
  missed the wake's 20 s bound when the machine was loaded. The supervisors'
  own runs failed 8 of 11 times on 1.5.1 and 11 of 14 on main.
- **The read's cost is mostly the same code in both lines.** `gc --city <city>
  events --follow --after <seq>` composes the city's config several times, and
  neither line's memo covers it (`city.toml` is opened 13 times in each
  build). The supervisor then decodes the whole active event log from byte 0
  before it sends the first event: 131 MB, 113,053 lines. Main's client costs
  about a sixth more CPU (measured on `--seq`), its read opens its built-in
  packs' files more often (counted on `--follow`), and its faster Go decodes
  the log in half the time.
- **What would settle each:** stage 1's own reading at the live city's
  priority, whose gates are these two checks. No fix is proposed in the pack's
  series, because main does not cause either failure. The evidence does not say
  a bound is wrong. It says that at nice 19 on a loaded machine both lines
  exceed both bounds.

## The builds and the cities

**The builds.** Main is `.#gc-unwrapped-main` at weforge-method `8268a58d`.
That is the proving's build, from the same store path, since nothing under
`nix/` changed after `66547cf8`. It is Gas City upstream main at `ffd9f6b0c`
with the series `load-once`, `hook`, `native-reads`, `7835` and `spawn-storm`,
built with Go 1.27.4, and `gc version` reads
`1.5.2-main.20261123+load-once.hook.native-reads.7835.spawn-storm`. The release
line is the one the live city runs, `1.5.1+7497.load-once.hook`: v1.5.1 with the
patches `7497`, `load-once` and `hook` in `nix/`, built with Go 1.26.10. Each
ran as a copy inside its city, with bd 1.3.2, Dolt 2.6.2 and tmux 3.6a from the
supervisor's tool directory.

**Two cities, `r` (1.5.1) and `m` (main, the lane off: stage 1's build).**
Each was built by step 0's scripts, repointed to the comparison's tree. Both
were made from one restore of the five live backups, taken 08:52 to 08:54Z, so
the two held the same stores. Each had its own `GC_HOME`, supervisor port
(19470 and 19480), Dolt ports (19471 to 19475 and 19481 to 19485), tmux socket
and workspace name. Both had the same config (the live city's, guarded), the
same pack sources, and a copy of the same live event log (130,966,627 bytes,
113,053 lines, copied at 08:51Z). Both had the proving's scripted session
`prover`, which runs no model. `wake-closed` was taken out of the skip list in
both, as the proving took it out for check 6. Both supervisors started together
at 08:59Z and stopped together at 10:15Z.

## The load

**The defined load** is the two cities themselves, running side by side, plus
a number of busy loops added at two levels. Every process of the two cities
and every busy loop runs at nice 19. The live city runs at its own priority
above them.

- **L0**, 09:22 to 09:50Z: no busy loop. The two cities' own work (supervisor
  ticks, orders, five Dolt servers each, the session's hooks every 15 s, the
  probes) and the live city's held the machine at a load of 12 to 31, 76% busy
  on average.
- **L8**, 09:50 to 10:15Z: eight busy loops added (`bin/burn`, one runnable
  thread each, started by `bin/load.sh 8`). The machine was 98% busy at a load
  of 23 to 47.
- The start-up window (08:59 to 09:22Z) is reported apart. Both cities were
  then working off their start-up orders, at a load of 6 to 39.

**What the load stands for.** Both of the proving's failures fell while the
hand's own work, at nice 19, loaded the machine beside the scratch city: check
9's second city, the full doctor, the bridge's push. A scratch process loses
time when it does not get CPU at nice 19, against its peers and against the
live city above it. L0 puts that condition on both builds at once, near the
loads the proving's overruns fell at (16 to 22). L0 is busier than the live
city's normal load: city-performance's r0 read 53 to 71% busy at a load of 8.5
to 13.7, all at nice 0. L8 saturates the machine, to show how each build holds
when CPU is short. L0 did not reproduce check 4's failure on main, and L8 and
the start-up window did.

The load is repeatable: the same restore, the same config, the same start, the
same number of loops and the same scripts. The live city's own variation,
which this load cannot fix, falls on both cities alike, because they ran at
once. Each probe round ran in both cities at the same moment.

**Priority.** An audit (`bin/audit.sh`) read every scratch process every 20 s.
That is any process whose environment's `HOME` is in the comparison's tree,
plus the busy loops, and the audit renices any that is not at nice 19. In the
168 samples after 09:12Z it found none. Before 09:12Z it flagged the two tmux
servers 30 times, in 18 samples. This was a misread: their process name,
`tmux: server`, holds a space, which shifted the field the audit read. `ps`
showed both at nice 19, and the audit was mended. Every Dolt server ran at
nice 19 from its start, since every command of the comparison ran through
`bin/in`, which runs under `nice -n 19`.

## The safety contract

The proving's contract held whole, with the proving's own mends:

- the tmux shim reads sourced scripts;
- `benchmark` and `github-mirrors` are on the skip list;
- every process runs at nice 19;
- providers run nothing but the scripted session;
- every copied session bead was closed in the copy (`guard2`: no live path
  left in any text column of the five stores, in either city).

Step 0's pre-start checks ran before each city started, and the post-start
checks ran after its first ticks. Both supervisors' registries named only
their own city, every store's remotes and backups were empty, every port was
the city's own, and tmux refused every session but the scripted one. Nothing
of the scratch cities reached the live `GC_HOME`, and its `cities.toml` names
no scratch path. `reading-clear.sh` ran before the restore, before the cities
started and before each level, and each time found no benchmark reading being
timed.

The scratch disk stood at 34% before the restore and 59% with both cities. It
read 42% after both cities, the restore and the event log's copies were
removed. The comparison's tree now holds 6.2 MB.

## Check 4: the hook pair

This is the proving's measurement. Each city's scripted session runs
`gc hook run --timeout 15s --timeout-exit-code 0 -- mail check --inject` and
the same with `nudge drain --inject` together, every 15 s. A pair's time is the
longer of the two hooks. A pair exceeds the bound when either hook reaches
15 s.

| Level | Build | Pairs | Median | p95 | Over 15 s | Mail check, median | Nudge drain, median |
| --- | --- | --- | --- | --- | --- | --- | --- |
| start-up | 1.5.1 | 14 | 14.3 s | 15.9 s | 6 | 14.3 s | 12.6 s |
| start-up | main | 17 | 10.8 s | 15.8 s | 2 | 10.8 s | 2.9 s |
| L0 | 1.5.1 | 30 | 11.7 s | 15.6 s | 4 | 11.7 s | 10.1 s |
| L0 | main | 32 | 8.6 s | 11.3 s | 0 | 8.6 s | 2.2 s |
| L8 | 1.5.1 | 15 | 15.8 s | 16.9 s | 14 | 15.7 s | 15.7 s |
| L8 | main | 16 | 15.9 s | 16.4 s | 12 | 15.9 s | 14.9 s |

Under the same load, main's pair is shorter than 1.5.1's or the same, and it
exceeds the bound no more often. In every row the pair's median is the mail
check's median, or within 0.1 s of it at L8: the mail check sets the pair's
time, and main's is the faster one. This happens although main's mail check
makes one bd process more (the proving's check 9: it lists each identity's open
messages where 1.5.1 lists every open message, 4 bd processes against 3).

The record does not isolate why main's mail check is faster. Main's lists are
narrowed to the session's identities, it runs on a newer Go, and it makes
fewer bd processes elsewhere in the pair: its nudge drain makes one where
1.5.1's makes five, and it is much the lighter hook (2.2 s against 10.1 s at
L0). Any of these may count, and none was measured alone.

At L8 the figures are censored. A hook is killed at its 15 s bound, so a
median near 15.8 s is the kill time and says nothing finer. What L8 shows is
that both builds exceed the bound in nearly every pair once a nice-19 process
gets CPU only after everything else. Main's nudge drain at L8 still finished
in 2.8 to 4.2 s in 7 of its 16 pairs, which 1.5.1's never did.

## Check 6: the event read

**The read.** `weforge-wake` reads with `gc --city <city> events --follow
--after <cursor>` and gives it 20 s from launch to its first event
(`src/wake.rs`, `READ_BOUND`). Each probe round (`bin/probe-pair.sh`) ran these
three steps in both cities at the same moment:

1. `gc events --seq` for the head, timed: the client's start and one small
   request.
2. The wake's read, `gc --city <city> events --follow --after <head − 50>`,
   timed from launch to its first event.
3. The supervisor's stream alone, timed by `curl` on
   `/v0/city/<city>/events/stream?after_seq=<head − 50>` to its first event.

| Level | Build | Rounds | Read: median | p95 | Over 20 s | `--seq`: median | Stream alone: median |
| --- | --- | --- | --- | --- | --- | --- | --- |
| L0 | 1.5.1 | 20 | 14.6 s | 58.4 s | 2 | 7.5 s | 2.1 s |
| L0 | main | 20 | 15.0 s | 49.2 s | 5 | 9.3 s | 1.1 s |
| L8 | 1.5.1 | 15 | 30.3 s | 50.2 s | 13 | 15.3 s | 5.7 s |
| L8 | main | 15 | 31.2 s | 40.1 s | 13 | 17.2 s | 3.5 s |

Paired by round, main less 1.5.1:

| Level | The read | `--seq` | The stream alone |
| --- | --- | --- | --- |
| L0 | +0.4 s, main slower in 13 of 20 | +1.5 s, 20 of 20 | −0.9 s, 0 of 20 |
| L8 | +0.5 s, 8 of 15 | +3.0 s, 14 of 15 | −2.2 s, 3 of 15 |

Main's read exceeded 20 s five times at L0, against 1.5.1's two. Twenty rounds
do not tell that apart from chance, and at L8 the two builds are 13 and 13.
At L8 main's `--seq` alone exceeded 20 s in 5 rounds. In four L8 rounds the
stream alone took 15.05 to 15.13 s in both builds, and the record does not
explain that cluster.

**The supervisors' own runs.** Runs fired were counted from each city's event
log (`order.fired` for `wake-closed`) at 10:14Z, before the logs were removed
with the cities. Failures are from each supervisor's log, where every one
reads `wake: cannot read the events after <seq>: no event arrived within 20s`:

| Window | 1.5.1: failed of fired | main: failed of fired |
| --- | --- | --- |
| start-up | 2 of 3 | 5 of 7 |
| L0 | 0 of 1 | 1 of 2 |
| L8 | 6 of 7 | 5 of 5 |

L8's last failure in each city came in the minute of the stop (10:15:03 on
main, 10:15:19 on 1.5.1). It was the run that was still under way at 10:14Z.
Main fired the order more often, because its condition passed more often.
These counts are small. They show that both lines fail the bound on a loaded
machine, not that either fails it more.

### Where the time goes, in the code

The code read here is main at `ffd9f6b0c` with its series
(`/var/mnt/scratch/gc-main-lane/series`). The release line is v1.5.1
(`4f698fe2`, `/var/mnt/scratch/gascity-src/gascity`) with the release patches
in `nix/`.

- **The client** (`cmd/gc/cmd_events.go`, the same in both trees):
  `cmdEventsFollow` → `resolveEventsScope` → `resolveDashboardContext`
  (`cmd/gc/cmd_dashboard.go`) → `loadCityConfig`, a full composed load of the
  city and its packs. Then come `GET /events?limit=1`
  (`probeCityEventsReachable`) and the stream. Neither line's config memo
  covers this read. In both lines the `load-once` patch begins its memo for
  every command except the long-running ones (`memoNeverBegins` in
  `cmd/gc/root_argv.go`, called from `cmd/gc/main.go`), and `events
  --follow` is one of those. Main's series adds a second, per-command memo
  (`beginInvocationConfigMemo`), which `events` does not open either. So
  `events --seq` is memoized in both lines and `--follow` in neither. Under
  `strace`, one read opens `city.toml` 13 times and the city's `pack.toml` 4
  times in each build, and it reads each pack file many times.
- **The server** (`internal/api/huma_handlers_events.go` `streamEvents` →
  `internal/events` `FileRecorder.Watch` → `stepBackfill`):
  `activeSegmentReader` seeks the active log to 0, and `readInto`
  (`internal/events/watch_backfill.go`) decodes every line with
  `json.Unmarshal` until it reaches the events after the cursor. The whole
  131 MB is decoded before the first event is sent. The cost grows with the log
  until it rotates at 256 MiB, and `backfillConcurrency = 2` lets two such
  scans run at once in a supervisor. This code is the same in both trees,
  except that `os.Open` becomes `livefile.Open`, which is `os.Open` on Linux.

**The shares.** At L0 the stream alone, which holds the scan, takes about 2 s
of 1.5.1's 14.6 s read and about 1 s of main's 15.0 s. The rest is the client
and its two requests. `--seq` covers about 7.5 s and 9.3 s of it. The rest of
the read's client time, about 5 s in each build, was not broken down. The
strace counts show where the client's composition reads files, but no
measurement here gives that time.

Where the two builds differ:

- **The server is faster on main.** The scan was run alone, as a standalone
  program built from the trees' `readInto` (`bench/`), over the same log copy,
  quiet, six runs each. It took 0.60 to 0.66 s built with Go 1.27.4, against
  1.18 to 1.30 s with Go 1.26.10: main's Go decodes the log in half the time.
  The stream alone was faster on main in 20 of 20 rounds at L0.
- **Main's client is slower.** One `gc events --seq` used 1.25 s of CPU on main
  against 1.08 s on 1.5.1 (16% more, user and system, medians of eight, L0),
  within about 6 s of wall time. In the L0 rounds, main's `--seq` took 9.3 s
  against 7.5 s (24% more), slower in 20 of 20. Both lines memoize `--seq`,
  so the memo is not the difference, and what is was not measured for
  `--seq`: `GC_LOAD_COUNT=1` would count its real loads in each build, and the
  cities were gone before it was taken. The one difference traced is in the
  read itself:
  - **Main reads its built-in packs' files more often.** One `--follow`
    (memoized in neither line) on main tries 2,219 `.toml` opens against
    2,079, of which 1,937 and 1,798 succeed. Every
    extra open is of a built-in pack's file in the pack cache: bd 234 against
    182, bootstrap 155 against 111, dolt 50 against 25, gastown 34 against 17.
    This is spread through the composed load; no single call carries it. The
    upstream change is not localized. The series checkout's base is one
    squashed commit of upstream's tree, no diff of `internal/config` between
    the trees was attempted, and a profile of one composed load in each build
    is what would find it.

In the read as a whole the two differences nearly cancel: main's slower client
against its faster server. That leaves the read at about 15 s in both builds
at L0, and past 20 s in most rounds at L8 in both.

**Why the proving read twice.** It timed 1.5.1 at 07:29 to 07:59Z, after
main's runs had cleared the copied stores' backlog, and main at other hours,
beside main's start-up sweep or the hand's work. Under the same load at the
same moments there is no such gap. The comparison took no quiet level, so it
does not show what each build reads on a quiet machine. Main's slower client
start (+24% on `--seq` at L0) may carry into a quiet reading and account for
part of the proving's quiet difference; this record does not show it.

## What would settle each

- **Check 4.** Main is not worse than 1.5.1 under the same load, and nothing
  in main needs a fix. The proving's overruns came from the load at nice 19.
  Stage 1's reading settles it at the live city's priority, under its gate (no
  more hook timeouts than R0's). The live city's last reading has the pair at
  a median of 2.7 s, at nice 0. The evidence does not say the 15 s bound is
  wrong.
- **Check 6.** Main is not worse than 1.5.1 under the same load, and the
  failure is not main's, so no patch to the pack's series is proposed. Stage
  1's reading settles it, under its gate (`wake-closed` times out on no run).
  The live city's journal on 1.5.1, read at 10:20Z, holds 39 `wake-closed`
  lines over the last 24 hours and no failure. If the reading fails, two
  changes would shorten the read in both lines:
  - the supervisor finds the cursor's offset in the active log and seeks to
    it before `readInto`, rather than decoding from byte 0 (upstream's to
    have);
  - `events --follow` composes once before it streams, with a memo that ends
    when the stream starts (a series patch, whose safety in a long-running
    process would first have to be shown).

  The evidence does not say the wake's 20 s bound is wrong for the live city.
  Both lines exceed it at nice 19 on a machine 76% busy or more, and the scan's
  share grows as the log nears its rotation.

## Limits

- No level here is the live city's own condition, which is nice 0 at normal
  load. The comparison holds the two builds against each other, not against
  the bounds where the live city runs. That is stage 1's reading.
- The comparison took no quiet level.
- The live city's load was not fixed. It fell on both cities at once.
- L8's hook figures are 15 and 16 pairs, censored at the 15 s kill. They show
  both builds at the bound, and they cannot show a finer difference.
- The `wake-closed` runs are few (11 and 14), and the event logs that counted
  the runs fired were removed with the cities.
- Main's mail check is faster, and this record does not isolate why. Main's
  client start costs more (measured on `--seq`). The record saw more reads
  of the built-in packs in `--follow`, counted no `--seq`, and does not
  localize the cost further.
- The scratch tree, like the live city, is on virtiofs. Timings are of this
  machine.
