# The bead store's cost after store-efficiency's fixes

store-efficiency set out to bring the bead store's cost into line so that a
factory works on a modest machine. In November its settings took out what
settings could. The rest of the cost was found in code: the `gc` command's
cost per call, which the pack paid on every rig listing and store read, Dolt's
spool files left after each push, and logs that were never rotated. The pack's
fixes for those causes merged as `531f71b`. They reached Babbie with metal-1's
deploy of 2026-11-21 and the pin of 2026-11-22.

Other changes reached Babbie in the same weeks and act on the same costs. The
deploy of 2026-11-21 moved the city's store, the four rigs' stores and `gc`'s
pack cache off virtiofs onto a local volume. The city's `gc` gained the
per-invocation memo of its composed config, and store-fixes (`248b8778`) took
out bd's schema probes at each open and the readiness check's closed-row list.
The December readings therefore show what all of these did together. `531f71b`
alone accounts for the rig listing, for the card and close programs reading
their stores with `bd`, and for the spool and log tidying.

The fixes' hand named at the merge the readings that would show whether the
fixes worked. This record takes them on December 16, at normal load, and weighs
whether the store's cost is now in line. The
[host and store reading](2026-12-16-city-performance-host-and-store.md) of the
same morning measured the tick's cost and the host's steal, and this record
builds on it rather than measuring them again. All times are UTC.

## Conditions

A weforge-infra build ran with its pool worker claiming. Two hands were
rendering pages in a headless browser, two more were open and idle, and the
benchmark was on. Babbie's load moved between 5 and 14 on its ten vCPUs.

Steal was read from Babbie's `/proc/stat` once a second for the whole session,
so each figure below carries the steal of its own interval. Steal stayed
under 7% a minute until 10:59. Contention on metal-1 then came in
waves: 9% to 32% a minute from 11:00 to 11:03, back to 2% to 3% from 11:04 to
11:06, then 9% to 47% a minute from 11:07 to 11:18 and 11% to 48% from 11:21 to
11:38, with single seconds near 68%. The scripts and raw outputs are in
`/var/mnt/scratch/store-readings/` on Babbie, beside the November scripts in
`/var/mnt/scratch/store-efficiency/`.

## What the fixes changed

| Reading | Before the fixes | December 16 | Steal in the interval |
| --- | --- | --- | --- |
| `gc rig list` starts | about 4.5 a minute in all, 2.5 of them from weforge-derive and weforge-bridge (Nov 20) | about 2 to 3 a minute in all, none from a WeForge program | 3.2% |
| The capacity card, `weforge-capacity card` | 67.6 s wall, 16 s CPU at load 8.8 | 6.1–9.4 s wall, 4.6–5.2 s CPU, five runs | 3.8–9.9% per run |
| The close sweep's dry run | 23 minutes wall, 7.5 CPU-minutes, past its check's 10-minute timeout | 127 s wall, 41 s CPU; again later, 259 s wall, 57 s CPU | 18.4%, then 32.9% |
| The wake sweep's failed runs | 108 in six days, with 22 gaps over 15 minutes | none in 1,396 runs over six days, with 10 gaps | read from the event log |
| Spool files no process holds | 11,325 removed once, 6,437 MiB by the November tidy's own count | none: every spool file left is held open | not applicable |
| Proxy and server logs | 181 MiB to 9.3 GiB each in apparent size, never rotated | each under 32 MiB, and in the seven rig and city stores with its rotated tail beside it | not applicable |

**The rig listing.** For two minutes from 10:54:07, every `gc` and `git`
process was recorded with its caller, and for 90 seconds more the scripts
behind each `gc` call were named. The `gc rig list` calls that remain come from
upstream's core pack scripts: the cascade nudge, the renudge and the orphan
sweep. In November, weforge-derive and weforge-bridge started 2.5 a minute
directly. The rest came from shell callers that were not named then, so the
December count is the comparable total.

**The card.** It ran five times from 10:58:00 while the two hands rendered,
and load rose from 10 to 14 across the runs. The card's own CPU, about 5 s a
run, is a third of November's.

**The close sweep.** The first dry run started at 10:58:47 from this record's
session, whose environment sets `BEADS_DIR` to weforge-method's store. A second
run without that variable, from 11:11:45, listed the same 12 entries to
remove. Its output had two more lines, for two worktrees opened in between,
which it reported as kept because open sessions name them. The first run took
127 s and straddled the first wave of steal, at 18.4% aggregate. The second
took 259 s at 32.9%. Either way the sweep now finishes well within the doctor
check's 10-minute timeout. System time, 23 to 35 s, was more than half its CPU
in both runs.

**The wake.** The sweep's runs and failures were counted by day in the city's
event log and its archives. Failures ran from 5 to 153 a day between November
12 and November 21. There was one on November 22 and one on November 23, and
none since. The 10 gaps of the last six days include 7 on December 12. The
end of the failures belongs to the delivery as a whole, not to `531f71b`
alone.

**Disk.** The bridge's tidy now leaves no spool file that a process does not
hold. The files that remain are held by running Dolt servers, 2.9 GiB across
the seven rig and city stores. In weforge-method's store, four of them hold
1.3 GiB, and they stay until that server restarts. The stores' directories
hold 10.9 GiB in all: 3.6 GiB of database chunks, 3.8 GiB of Dolt's
git-remote caches, which the bridge's push fills, and the held spools. The
five stores moved in November hold 9.5 GiB of it on Babbie's local volume,
which is half full at 13 of 27 GiB with `gc`'s pack cache. The stores opened
since then are still on virtiofs, as the last section describes.

## Where the store's cost stands

**Latency is in line.** The factory reading's script (`reading.sh`, here
with steal added) took the median of five runs of each read at 11:05, with
steal between 1.4% and 3.2%:

| Read | Nov 19 baseline (8 vCPUs, load 6) | Nov 19 after the capacity deploy (10 vCPUs, load 3, idle) | Nov 20 after the settings (load 10) | Dec 16 (load 7) |
| --- | ---: | ---: | ---: | ---: |
| City `gc bd show` | 7.79 s | 6.94 s | 17.3 s | 0.63 s |
| City `gc bd ready` | 6.09 s | 3.94 s | 8.4 s | 0.51 s |
| A 50-row list in weforge-method | 5.49 s | 3.27 s | 4.4 s | 0.69 s |
| The card through `gc` | 28.47 s | 21.35 s | 57.9 s | 5.18 s |

The script's line for a bare `bd show` is left out of the table, because `bd`
honors `BEADS_DIR` and read weforge-method's store instead of the city's.
Ten alternating pairs at 11:41, without the variable and at 5.6% steal, gave a
bare `bd show` of a city bead 0.16 s wall and 0.14 s CPU, and `gc bd show` of
the same bead 0.64 s wall and 0.51 s CPU.

CPU pressure was 13.9% over five minutes, against 17% at the baseline, and
memory pressure was zero. The city's Dolt server has held 24% of a core over
its 19 hours of life, mostly overnight. The November figures, 84% at the
baseline and 60% after the settings, covered 11 hours and about one hour of
life, both through daytime work. In the daytime window below, the same server used 39% of a core.

**The store's long-lived processes hold about one core at normal load.** A
ten-minute window from 10:43:56, at 1.9% aggregate steal, read the machine at
3.18 of 10 cores busy. On November 20, with two hands working, it was 4.12.
The store's long-lived processes held 1.07 cores: the city's Dolt server 0.39,
weforge-infra's 0.20, weforge-method's 0.10, the supervisor 0.22, and the
proxies and other stores the rest. Everything else took the remaining 2.11
cores: the short-lived `bd` and `gc` clients, the harnesses and headless
browsers, other host services, and about 0.19 core of steal, which the
window's busy total includes. The clients' share is not separated from the
rest.

**The bd calls come from upstream.** At 11:08, two minutes of `bd` processes
counted 499 calls a minute, at 17.1% steal. The November samples were 259 and
305 a minute over five minutes, and 342 over two. The December calls came
from these callers:

| Caller | `bd` calls a minute |
| --- | ---: |
| Gas City's supervisor (query, show, list, ready, update, sql) | 275 |
| Upstream's order-tracking sweep, which runs every 5 minutes and fell in the sample | 62 |
| Upstream's `gc convoy control`, absent in November | 59 |
| Upstream's core pack scripts (cascade nudge, orphan sweep, renudge), through `gc bd`, `gc <rig> session` and `gc rig list` | 38 |
| Sessions' `gc mail` and `gc nudge` calls | 25 |
| A Codex session's `gc prime`, once | 18 |
| Other `gc bd` calls, and the `gc-beads-bd.sh` pings | 12 |
| WeForge's programs (items, benchmark) | 10 |

The city's store and weforge-infra's, where the build ran, took about 390 of the 499
calls, and the six other stores, the liaison's among them, the rest. The growth since November comes
from `gc convoy control`, more sessions, the benchmark's probes, and the
supervisor's own reads. The WeForge pack no longer drives the store's load.

## Whether the epic's bar is met

store-efficiency's charge was to bring the store into line for a modest
machine, not to perfect it. When the change opened, its description gave the
store as keeping two of eight cores busy at idle and answering `bd show` in a
minute or two. December 16 reads as follows:

- **Reads answer in under a second.** At low steal, a `gc bd show` of a city
  bead takes about 0.6 s, and the card about 5 s.
- **Logs and idle spool files no longer grow.** Logs are capped, and spool
  files go with the process that held them. Database chunks, Dolt's
  git-remote caches and spool files held between a server's restarts still
  grow, at a rate set by the work recorded and the bridge's pushes.
- **The city's own share of the CPU is small.** Its programs start about 10
  `bd` calls a minute of 499. The rest of the store's cost, about one core in
  long-lived processes at normal load plus the clients, is Gas City's
  controller, its convoy control and its core pack, and about 80% of it falls
  on the city's store and the one rig with a build.

The city's settings and its own code have done what they can. Latency now
meets the bar. Disk meets it for logs and idle spools, and the database and its
caches still grow. CPU does not yet meet a modest machine's bar at this city's
scale, and what remains of it is upstream's. The host reading found the
controller's tick over its 45 s line in four overnight windows, two of them with
no steal at their alerts. This record did not measure a smaller city.

What remains is upstream's, or belongs to settings the city has not yet
applied to its newer stores:

- **The newer stores.** The two rig stores and the liaison's own store opened
  since November are on virtiofs, not on the local volume. The move covered
  only the city's store and the four rigs of the time. The two rig stores'
  Dolt servers also still log at `info`, because November's
  `log_level: warning` was set by hand in each store of the time. Their logs
  are rotated, so the cost is CPU and churn rather than disk.
- **Upstream Gas City.** The supervisor's per-tick reads (275 `bd` calls a
  minute), `gc convoy control`'s 59, the order-tracking sweep's per-row calls,
  and the core pack scripts' `gc bd` and `gc rig list` per rig. The host
  reading found the demand snapshot leading the tick. A `gc bd show` still
  costs 0.51 s of CPU where the `bd show` it wraps costs 0.14 s, which keeps
  the pack's departure in the [ledger](../upstream/departures.md).
- **Upstream Dolt.** Spool files held by a live server, up to 1.3 GiB in one
  store, and a git-remote cache that grows with every push.
