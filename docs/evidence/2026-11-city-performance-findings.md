# city-performance: the investigation's findings

The findings of the investigation that opened city-performance, taken on
Babbie on 2026-11-20, before that day's deploy. They are the evidence
the design rests on (`docs/superpowers/specs/2026-11-21-city-performance-design.md`
at commit `e51473bd`). The raw readings, the scripts and the probe build's diff that this
document names (`raw/`, `bin/`, `probe/`) are kept on the city's host, in the
investigation's scratch directory `/var/mnt/scratch/city-performance/`. The
"model" and the "source reading" it mentions are two earlier analyses kept
there too, `babbie-performance-model.md` and `gascity-cost-mechanisms.md`.

Kept by the city-performance-investigation hand. Raw readings are
in `raw/` and scripts in `bin/`, in the scratch directory named above. Every
reading names its file.
Times are UTC, from `date -u`. "Before deploy" means the city's store was still
on virtiofs (read by `findmnt` in `bin/ctx.sh`). No figure reported here was
taken under `strace`: where strace was used, only call counts are taken from it.

Last updated: 2026-11-20T23:00Z. Every reading here is from before today's
deploy; the deploy had not run when the investigation closed.

The [December 16 host and store reading](2026-12-16-city-performance-host-and-store.md)
records the infrastructure decisions and the remaining tick costs after
the store fixes.

## 0. In short

**The city waits; it does not compute.** At normal load the guest's processes
use 3.3 of 10 cores, 4.2 sit idle, and the host takes 2.3 (C3). The time goes
to waiting, in two places.

**Causes, ranked by measured share of the coordination time they explain:**

1. **gc's repeated config loads (C1), each paid on virtiofs (C2).** These
   explain gc's inflation under load, the handover's largest unknown. A gc
   command loads the whole city config 6 to 35 times (mail check 35, nudge
   drain 16, rig list 14, bd show 11), because each part of gc that needs one
   fact loads all of it. Each load costs 1.9 s on virtiofs at normal load and
   0.22 s off it (E1: virtiofs is 88% of a load). A memo within the process cuts
   a gc call by 70 to 75% (E2). Together they make `gc bd show` 20 s around a 0.44
   s read, the mail check 105 s, the card 106 s, and the per-prompt hook time
   out (fixed condition 1). Across the machine, gc processes are alive about
   three times as much as bd processes. The two multiply, so each must be fixed:
   with the memo alone the mail check is still 14.2 s against a 15 s bound.
2. **The tick's chain of bd subprocesses (C4).** 173 to 272 bd processes a tick,
   one running for 60 to 67% of the tick, at 0.6 to 0.9 s each: the order
   dispatcher's per-store gates and tracking writes (28% of 56 ticks, 40% of the
   four recorded) and the demand snapshot with its closed scans (41%). The tick takes a median 110 s against
   the 60 s patrol (fixed condition 2).
3. **Host steal (C3).** 23% of the vCPU time in a 60 s split (15 to 26% in
   samples), against 6 to 9% earlier today. It lengthens every wait above. Its
   cause is the host's; whether virtiofs traffic drives it is untested.

Smaller and already in hand: `gc rig list`'s 104 tmux calls (the pack's fix is
merged and waits on delivery); the card's reads through gc (likewise); `gc
events --since 2m`'s 6 to 7 loads.

**What the brainstorm must decide.**

- **Where the load fix lives.** Options: a carried Gas City patch that shares
  one config load per process (the measured memo, made safe: a copy or
  read-only use, validated by file fingerprints as upstream's
  `hostedCredentialProbeCache` already is); narrower call sites (rig from cwd
  without a load, the bd binary chosen once); or both. This is the largest gain
  per line changed, and upstream's comments show it has met the same cost.
- **Whether the city's config files leave virtiofs too.** The move covers the
  stores and the pack cache, not `city.toml`, `agents/`, `orders/` and
  `formulas/`, and every absolute path under `/var` keeps one round trip (the
  model's finding 3). On the reference machine C2 vanishes. On Babbie it is
  infrastructure's.
- **The tick.** Fewer store questions a tick (one gate read per store per tick,
  batched tracking writes, the closed scan narrowed), or a long-lived store
  connection in the controller (upstream's `NativeDoltStore` points that way).
  A carried patch either way, larger than the load fix.
- **Steal.** Whether to read the host (metal-1) while the city runs, and
  whether the reference machine should come before Babbie's steal is
  understood.
- **The figures** proposed in section 4, and the reference machine's.
- **The standing benchmark.** `bin/reading.sh` repeats this baseline in about
  ten minutes, and E1 and E2 are its experiments.

**Not yet read**, for the after-deploy reading (the virtiofs move's hand and
store-efficiency's reading own theirs): whether steal falls when the stores
leave virtiofs; C2's remaining share with the city's config on virtiofs; and E2
repeated after the move. `bin/reading.sh r1` takes the same readings as r0.

## 1. Baseline at normal load, before the deploy (reading r0)

Taken 2026-11-20 21:28Z to 21:50Z, all before the deploy. The load was normal
as the handover defines it: the Mayor, the liaison, one build (model-policy
part 2, its implementer at 21:25Z) and the hands (the virtiofs move's,
two rebuilding parked publishes, and this one). 8 tmux sessions.

Machine during r0: load average 8.5 to 13.7; 53 to 71% busy by 5 s samples;
host steal 15 to 23% of the CPU time (higher than the 6 to 9% seen earlier
today). Event log `.gc/events.jsonl` 262,893,282 to 263,271,594 bytes, about
5 MB short of its 268,435,456-byte rotation. My own probes ran inside the
window, so the window's figures are slightly high.

### The two fixed conditions: both fail

| Condition | Reading | Holds? | Raw |
| --- | --- | --- | --- |
| No per-prompt hook times out | `gc hook run --timeout 15s --timeout-exit-code 0 -- mail check` timed out at 15 s (16.9 s wall), exit 0, output discarded. The unbounded `gc mail check` took 105 s. | No | `raw/r0-b3.txt` |
| The tick fits the patrol interval (60 s) | 56 ticks since 20:00Z: median 110 s, p90 168 s, max 269 s; 52 of 54 over 60 s. The controller runs ticks back to back. | No | `raw/r0-b6-ticks.txt` |

### The three open measures

| Measure | Reading at load 9 to 12 | Raw |
| --- | --- | --- |
| A `gc` call's answer | `gc version` 1.98 to 2.78 s, median 2.43 s (user 0.11, sys 0.33). `gc bd show` 17.8 to 27.2 s, median 20.3 s. `gc events --since 2m` 18.9 s. `gc rig list --json` 68.3 s. `gc mail check` 105.0 s. | `raw/r0-b2.txt`, `raw/r0-b3.txt` |
| A bead read | `bd show --json` 0.42 to 0.45 s, median 0.44 s. The same read through `gc bd show`: median 20.3 s, 46 times longer. | `raw/r0-b2.txt` |
| The capacity card | `gc weforge-method capacity` 105.7 s (user 3.9, sys 12.4). | `raw/r0-b3.txt` |

### Machine, ten minutes (21:29 to 21:39Z)

From `store-efficiency/window.py`: 6.99 of 10 cores busy; 4,429 forks a minute;
the Dolt servers 0.75 cores (the city's 0.49); the supervisor 0.19 cores; all
named long-lived processes 1.02 cores; everything else 5.98 cores. Caution:
`window.py`'s busy counts host steal and interrupts as busy, so that 5.98 is not
the short-lived processes' CPU. The 60 s split (C3) gives the guest's processes
3.3 cores in all. 717 store connections a minute (one
per bd call), 434 of them to the city's store. `raw/r0-window.txt`.

### Filesystem unit costs, at load 11 to 12

| Path | Cost | At load 5 to 7 (the model's probe) |
| --- | --- | --- |
| Absolute path under virtiofs (`/var/...`), including the local disk at `/var/lib/pentaxis93-local` | 157 to 209 µs | 40 to 70 µs |
| Relative, cold (after 2.5 s) | 240 µs | 61 µs |
| Relative, warm | 3.4 µs | 2.5 µs |
| `/nix/store`, `/tmp` | 2.1 to 2.4 µs | 1.5 to 3 µs |

A virtiofs round trip costs 2 to 4 times more at load 11 than at load 6. `git
status` in this 481-file worktree: 0.54 s cold, 0.27 s warm. `raw/r0-b1-b4.txt`.

### The tick, by phase (56 ticks since 20:00Z, mean 117 s)

| Phase | Mean | Share |
| --- | --- | --- |
| `dispatch_orders` | 32.8 s | 28% |
| The demand snapshot (`load_demand_snapshot` and its four parts) | 48.6 s | 41% |
| `refresh_desired_state` (before and after sync) | 14.1 s | 12% |
| `nudge_dispatch_tick` | 6.6 s | 6% |
| The rest | 15 s | 13% |

`wisp_gc` runs twice an hour at 46 s. `raw/r0-b6-phases.txt`.

## 2. Causes, by measured share

### C1. `gc` loads the whole city config many times in one call (leading; share being measured)

`gc version` loads the config once. One `gc bd show` loads it about 11 to 12
times: it reads `city.toml` 28 times against once, `packs.lock` 581 times
against 50, and each order file 56 times against 5 (counts from `strace -f`,
`raw/r0-strace-paths-gc-bd-show.txt`, `raw/r0-strace-opens-gc-version.txt`).
Each load re-reads and re-parses every pack's `pack.toml` (one `pack.toml` was
opened 237 times in one call) and takes the pack cache's shared lock (367 times).
In total the call opens 9,130 files, 1,357 distinct, and makes 28,838 stats, 22,427
of them under `~/.gc/cache/repos`.

That is why `gc bd show` costs 8 times `gc version` (20.3 s against 2.4 s) when
the bd call inside it takes 0.44 s. It spends about 3.4 s of CPU (user 1.0, sys
2.4) against 0.13 s for bd. A split of one call by `/proc` schedstat
(`raw/r0-decomp-gc-bd-show.txt`; my 5 ms poller slowed that run to 70 s):
54% of samples had a `gc` thread runnable, 36% had it blocked on a virtiofs
request (`request_wait_answer`), 3% on a page read; the bd child was present in
9% of the time. The gc process's threads waited 18.8 s on a run queue against
6.9 s on a CPU.

Upstream knows the pattern. Its own comments record a `gc ready` that loaded
the config 147 times, 30 s of a 33 s query, and 72.7% of a controller's CPU
inside config loading (`cmd/gc/bd_env.go:757-777`). It memoized one caller
(`hostedCredentialProbeCache`), not the rest.

The pack cache's lock is not contended: `/proc/locks` showed 5 to 11 shared
holders at a time and no waiter. Its holding time only marks the load.

Loads per command, from `strace -f` counts of `packs.lock` reads (about 50 per
load, as `gc version`'s one load shows) and of `city.toml` reads
(`raw/r0-config-loads-by-command.txt`):

| Command | Config loads | File opens | Children |
| --- | --- | --- | --- |
| `gc version` | 1 | about 1,700 | 6 git |
| `gc events --since 2m` | 6 to 7 | 5,982 | 6 git |
| `gc bd show` | 11 to 12 | 9,130 | 8 git, 2 bd |
| `gc rig list --json` | 14 | 20,786 | 104 tmux, 8 git, 4 ps, 2 bd |
| `gc nudge drain` (per-prompt hook) | 16 | 12,659 | 14 git, 8 bd |
| `gc mail check` (per-prompt hook) | 35 | 27,702 | 22 git, 16 bd |

One prompt runs both hooks, each under `gc hook run`, which is a gc process
with its own load: about 53 config loads a prompt. At about 2 s a load under
load (C2), that is the 105 s `gc mail check` took, and why the hook's 15 s bound
is always exceeded.

**The call sites (probe build, `raw/r0-probe-loads-*.txt`).** A probe of gc
v1.5.1, built in the scratchpad with one change, logs each
`config.LoadWithIncludesOptions` call with its time and callers when
`GC_PROBE_LOADS` is set. (The running gc is v1.5.1 with #7497; the probe lacks
#7497.) Its counts agree with strace's: `gc bd show` 11 loads, 10.1 s inside
them; `gc mail check` 34 loads, 32.3 s; `gc nudge drain` 15, 14.8 s. Their
callers:

- `rigFromCwdDir` (from `rigFromCwd` and `rigFromGCDirOrCwd`): a full load to
  learn which rig the working directory is in. 16 of mail check's 34 loads, 2
  of each of the others.
- `workspacePinnedBdBinary` and `...Optional`: a load to choose the bd binary,
  about once per bd subprocess. 5 in each command.
- `bdStoreForCity`, `openStoreResultAtForCityWithConfig`: a load per store
  open, even where the caller holds a loaded config (the name says
  "WithConfig").
- `mailProviderNameForCity` (3 in mail check), `applyHostedBeadsCredentialEnv`,
  `cliStorageRoutes`, `resolveNudgeTarget`, and the eager discovery's advisory
  load: one each.

So each piece of gc that needs one fact from the config loads the whole of it,
and no load is shared within a process.

**Experiment E2, the share of C1 (`raw/r0-e2-memo.txt`).** The same probe with
an in-process memo of `LoadWithIncludesOptions` (keyed by path and options, on
when `GC_PROBE_MEMO` is set), alternated with the probe without it, at load 11
to 13, 22:32 to 22:37Z, three pairs each:

| Command | Without memo | With memo | Cut |
| --- | --- | --- | --- |
| `gc bd show` | 15.2 to 20.0 s, median 19.7 s | 5.6 to 7.5 s, median 5.9 s | 70% |
| `gc mail check` | 50.5 to 59.9 s, median 56.5 s | 13.4 to 15.3 s, median 14.2 s | 75% |

CPU falls in step (mail check: user 3.6 to 1.4 s, sys 7.0 to 2.1 s). With the
memo, mail check still takes 14.2 s, against the hook's 15 s bound: two or three
distinct loads remain (the options differ between loaders), each about 1.9 s on
virtiofs (C2), and 16 bd calls. So removing C1 alone does not make the hook pass.
C1 and C2 together should.

### C2. Each config load costs about 1.8 s on virtiofs under load, 0.2 s off it (measured, experiment E1)

Experiment E1 (`raw/r0-e1-local-vs-virtiofs.txt`), 22:03Z, load 10 to 11:
`gc version`, which is one config load, run alternately against the live city
and against a copy of the city's config files and `~/.gc/cache/repos` on the
guest's local tmpfs (clean environment, `GC_HOME` and `HOME` pointed at the
copy; 66 of about 10,000 lookups still reached virtiofs, the rig paths). Six
pairs:

| | Wall | User | Sys |
| --- | --- | --- | --- |
| Live, virtiofs | 1.60 to 2.08 s, median 1.89 s | 0.10 to 0.12 s | 0.27 to 0.34 s |
| Local copy | 0.21 to 0.23 s, median 0.22 s | 0.13 to 0.15 s | 0.07 to 0.08 s |

So virtiofs is about 88% of a config load's wall time at normal load. This
overturns the model's estimate of 20 to 35% and supports the stat-bound reading
(H1). The estimate assumed 45 to 100 µs a round trip, the cost at load 5 to 7;
at load 10 to 12 it is 157 to 240 µs (r0's B1), and a load makes about 10,000
calls that can round trip.

C1 and C2 multiply. gc's time is the number of loads times the cost of each.
Off virtiofs, `gc mail check`'s 35 loads would still cost about 7 s, plus its 16
bd calls at 0.3 to 0.4 s: near the hook's 15 s bound even on a local disk, and
over it on a machine slower than this one.

What the deploy changes and what it does not (prediction, to be checked by the
virtiofs move's own readings): the move puts the pack cache and the stores on a
local volume bound under `/var`. The city's own config files (`city.toml`,
`agents/`, `orders/`, `formulas/`) stay on virtiofs, and every absolute path
still pays one round trip at the virtiofs root (the model's finding 3). So a
load should fall well below 1.8 s, but not to 0.2 s.

### C4. The tick is a chain of about 200 to 270 bd subprocesses (measured)

Over ten minutes, 22:38 to 22:48Z, every direct child of the supervisor was
recorded with its arguments and lifetime (`bin/supkids.py`,
`raw/r0-supkids.jsonl`) and aligned with the tick's phase records
(`raw/r0-tickalign.txt`, `raw/r0-tick-bdchain.txt`). Four whole ticks, 96 to
138 s each:

| Tick | bd calls started | bd lifetime summed | Share of the tick with a bd call running |
| --- | --- | --- | --- |
| 137 s | 199 | 178 s | 61% |
| 106 s | 173 | 107 s | 61% |
| 96 s | 256 | 136 s | 60% |
| 138 s | 272 | 175 s | 67% |

The calls are mostly `list`, `query` and `show`, then `sql`, `update` and
`ready`. A bd call from the supervisor lives 0.57 s (`query`, `show`) to 0.90 s
(`list`) at this load. A bare `bd show` is 0.30 to 0.34 s, about a third its own
CPU (process start, the store open) and about half waiting on the Dolt server
(`raw/r0-decomp-bd-show.txt`). Some of the bd calls come from the supervisor's
off-tick loops (the completion sweep, the order runs' bookkeeping), which
compete with the tick for the same Dolt servers.

By phase over these ticks: `dispatch_orders` 40% (its children: the open-work
gates' `bd query` and `bd list` for each store, and each order run's tracking
bead, created, labelled and closed), the demand snapshot 41% (`bd ready`, `bd
list` and the closed scans), `nudge_dispatch_tick` 6% (tmux and bd). The
remaining third of the tick, with no bd call running, is the supervisor's own
work and its other children (git and tmux).

The morning's bd trace of the controller (store-efficiency, 05:56 to 06:10Z,
`raw/r-early-bdtrace-by-caller.txt`) adds the callers. The largest is the
execution-event completion sweep (`executionevent.reconcileRoots` ->
`currentStepRows`), 622 list calls in 14 minutes, 19% of the controller's bd
time, which runs off the tick. Then the demand snapshot's closed scan
(`readyDemandCache.liveSnapshot`, 2.35 s a call) and its open lists, and the
order runs' close bookkeeping (`CloseRuns`: `Get`, `setMetadataBatchAll`,
`CloseAll`, about 1.5 s a run).

So the tick is long because it asks the store hundreds of questions a minute,
each by a new bd process, and not because the store is slow to answer one. The
virtiofs move takes the stores' own files off virtiofs. The prediction is that
the tick changes little, since Dolt's work is compute (92% user time in the
earlier readings) and bd's start-up is CPU.

### C3. The host takes a quarter of the guest's CPU (measured)

Over 60 s at 22:00Z (`raw/r0-cpusplit.txt`): user 1.65 cores, system 1.69, irq
0.72, softirq 0.10, iowait 0.25, **steal 2.31**, idle 4.18. The guest's own work
is 4.17 cores, and 4.18 sit idle, so the city is not short of CPU. What it loses
is latency: a runnable thread waits while the host runs something else, and the
gc process's threads in r0 waited 2.7 times longer on a run queue than they ran.
Steal was 6 to 9% earlier today and 15 to 26% during r0. Its cause is on the
host (metal-1), not visible from the guest. One candidate to test: virtiofsd's
own threads on the host, which do the work of every virtiofs request, compete
with the guest's vCPUs, so the virtiofs traffic of C1 and C2 may itself appear as
steal. The deploy is a natural test: if steal falls with the stores and cache off
virtiofs, the two are linked.

### Where the guest's CPU goes (measured, `raw/r0-ledger.txt`, 21:55 to 22:00Z)

A /proc ledger over 300 s at a 100 ms poll accounts for 3.3 cores, matching
user plus system (3.34): Dolt servers 0.97; the bd clients about 0.55 (440 calls
a minute, 0.10 to 0.13 s of CPU each); short-lived gc commands about 0.9; the
supervisor 0.28; Claude sessions 0.24. The CPU is spread thin. The cost the
operator feels is wall time, which the gc commands spend waiting (C1, C2, C3):
a gc command takes 10 to 60 s of wall for 1.3 to 9 s of CPU.

## 3. Throughput, as a check (not a gate)

Counted as part epics closed a day: epics labelled `member:<repository>`,
one per repository a part touches, across the five stores
(`raw/r0-parts-a-day.txt`, read 22:20Z):

| Days | Part epics closed | A day |
| --- | --- | --- |
| 7 to 15 Nov | 41 | 4.6 |
| 16 Nov | 14 | 14 (factory-definition's parts) |
| 17 to 20 Nov (20th to 22:20Z) | 19 | 4.75 |

This count does not show the drop to "about two parts a day" that the
handover names, so the two measures differ: a part that touches two
repositories counts twice here, and a part epic can close at merge before its
delivery. Throughput is reported, as the handover asks, and not used to rank the
causes. A better measure for the timed run is the wall time from a part's sling
to its merge, against the model time its sessions spent.

## 4. Proposed figures

For the operator to set. Each is read at normal load (the Mayor, the liaison, a
build and two or three hands) over a timed run of at least 30 minutes, as a
median and a 95th percentile. The operator's own examples of 18:53Z (a gc call
in about a second, a bead read under a second, the card under 10 s) are the
starting point. The evidence says they are reachable: one config load costs
0.22 s off virtiofs (E2), a bare bd read 0.30 to 0.44 s, and the memo removes
70 to 75% of a gc call (E2).

### The three open measures, on Babbie and on the reference machine

| Measure | Proposed | Today on Babbie | Why this figure |
| --- | --- | --- | --- |
| A gc call's answer (`gc bd show`, `gc mail check`, `gc hook run ...`, `gc version`) | median ≤ 1 s, p95 ≤ 2 s | 2 to 105 s | one load (0.2 s) and its bd calls (0.3 s each) fit in 1 s for the commands that make one or two reads |
| A bead read (`gc bd show`) | median ≤ 0.7 s, p95 ≤ 1.5 s; bare `bd show` ≤ 0.5 s | 20.3 s; bare 0.44 s | gc's wrapper should add at most about 0.3 s to bd's own read |
| The capacity card | median ≤ 5 s, p95 ≤ 10 s | 106 s (before store-efficiency's delivery) | its store reads take 2.3 s once they run bd directly (store-efficiency's reading); the operator's example is 10 s |
| No collapse under load | each median at normal load ≤ 2 times the same median on a quiet machine | `gc version` about 2.4 s against 0.22 s for the same work off virtiofs | the operator's third condition, made checkable |

### The two fixed conditions, with margin

| Condition | Proposed reading |
| --- | --- |
| No per-prompt hook times out | zero timeouts over the run, counted (Gas City records none today: a counter or an event is part of the fix), and the pair of hooks p95 ≤ 5 s, a third of the 15 s bound |
| The tick fits the patrol | tick p95 ≤ 45 s against the 60 s patrol; mean ≤ 30 s, which would also let the city return to upstream's 30 s default |

### Coordination's CPU

At normal load the guest's processes use 3.3 cores today, nearly all of it
coordination (r0 ledger). The reference machine has 4. So the proposal:
coordination (gc, bd, Dolt, the supervisor, the pack's programs) uses ≤ 1.5
cores on Babbie and ≤ 1 core on the reference machine, leaving the rest for the
work itself (builds, tests, git).

### The reference machine

Proposed: 4 vCPUs, 16 GiB, a local SSD with ext4, no virtiofs or network
filesystem anywhere in the city's paths, the release's install, and the same
normal load. The same figures as Babbie, except coordination's CPU (≤ 1 core).
Reason: once C1 and C2 are fixed, a gc call's time is single-threaded start-up
and Dolt reads, which do not depend on the number of cores; a smaller machine
shows up first in CPU, so CPU is the figure that differs. Babbie's host steal
(C3) has no counterpart there, so steal is read on both machines and reported
beside every figure.
