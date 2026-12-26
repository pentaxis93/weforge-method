# Babbie's host and store after store-fixes

The December 16 reading checks the infrastructure tests in the
city-performance design, part 5 (`docs/superpowers/specs/2026-11-21-city-performance-design.md`
at commit `e51473bd`), and measures the city store after the schema-opening and readiness fixes in
`248b8778`. All times are UTC.

At 10:06 the benchmark found the Mayor, liaison and a claiming worker, but
only one hand with a claim. This reading's hand claimed at 10:07. The
capacity card then showed one weforge-infra build, three open hands and
load 2.5 on ten vCPUs, with no Nix build on Babbie. The session list and
controller trace showed the build's pool reviewer in the host window.
Capacity counts open hands, while the benchmark counts claims. A fourth
hand appeared later and claimed at 10:09:32. At 10:18:30, just after the
store sample, three hands held claims and the build's new implementer
had yet to claim in the store snapshot. The tick figures below describe
the observed windows.

## What ran on metal-1

From 10:07:49 to 10:08:49 the restricted host reader took two snapshots of
`/proc/stat` and the guests' process and thread CPU counters. Babbie's
one-second `/proc/stat` samples gave **2.96% steal** and 31.6% busy over the
same minute. The median one-second steal was 1.44% and the highest sample
was 20.81%. Metal-1 was 5.820 cores busy, with 5.885 idle, 0.015 in I/O wait
and zero host steal. Its one-minute load average went from 4.79 to 6.90.

| Guest | Granted vCPUs | QEMU cores | virtiofsd cores |
| --- | ---: | ---: | ---: |
| Babbie | 10 | 4.738 | 0.390 |
| Seed | 2 | 0.079 | 0.024 |
| Gazette | 2 | 0.026 | 0.007 |
| Releases | 1 | 0.006 | 0.001 |
| Edge | 1 | 0.004 | 0.000 |
| Pages | 1 | 0.002 | 0.000 |
| Custodian | 1 | 0.002 | 0.000 |

Babbie used 5.128 cores on the host. Its virtiofsd time was 0.198 core
on the state share, 0.178 on scratch and 0.014 on worktrees. Other guests
used 0.151 core together. The host's remaining 0.541 busy core includes
its own work and interrupt accounting. The restricted reader gives that
residual in aggregate.

The configured guests share twelve host threads with eighteen granted
vCPUs and no four-thread reservation. CPU weights govern competition for
those threads. The paired minute passed the 5% steal line on its average.
The judged November 26 after-deploy benchmark that began at 03:10:27 had
14.61% steal and a tick p95 of 106.37 s. The windows differ in workload,
duration and deployed store code. The December minute gives one point of
comparison. Metal-1 fails the unshared-cores test at either steal level.

## What the city can leave on virtiofs

The stores are on local ext4, and the city's own configuration still resolves
through the virtiofs state share at `/var`. At about 10:10, ten alternating
pairs of bare `bd show` and `gc bd show` read the same closed city bead.
Their medians were 113 ms and 325 ms, with a median paired addition of
212 ms. Median steal during the two kinds of calls was 0.89% and 0.91%,
respectively. Every wrapped read reported one real config load.

The paired addition includes residence checks, so the plan also applies
the 260 ms line to the load itself. Around 10:13, debugger breakpoints on
the running binary timed `loadWithIncludesOptionsReal` and its calls to
`validateLockedRemoteCache` on ten fresh wrapped reads of the same bead.
The one load took 161 ms at the median and 126–202 ms across the sample,
including debugger overhead. Steal during that interval was 0.89% at the
median and 4.00% at most. Pack validation took a median 86 ms per read
across three checks, or a median 54% of load time. In a separate twelve-call
`gc version` run, ten loads below 5% steal had a median of 169 ms and
a maximum of 226 ms. Two loads exceeded the 5% steal line and took
298 and 338 ms, at 5.32% and 7.00% steal.

Both config tests pass in their low-steal samples. Keep the city's own
config on virtiofs. The November virtiofs sweep reached the same placement
by its separate measure, 0.030 waiting threads from the city's own files
against a 0.031-thread move line. Pack validation is a measurable share
of the one load. At low steal the load fits the 260 ms line, so
cross-process validation keeps its current behavior.

For the mount-root test, alternating warm `stat` batches used identical
targets by absolute path and by a descriptor opened past the first
component under `/var`. The median paired excess was 0.15 µs for the city
config file under `/var/home`, 0.20 µs for the local disk path and 0.23 µs
for scratch. Ten separate untraced `gc version` calls had a median of
175 ms. A file-syscall trace of one `gc version` counted 4,228 absolute
`/var/home` path operands. As an estimate for warm paths, multiplying
that count by the measured `/var/home` excess gives about 0.63 ms,
roughly 0.4% of a 175 ms untraced median call. Steal during the short warm
batches was 11.76%. A separate probe at 0.63% steal spaced the first stats
of each root component by 1.3 seconds. On `/var/home` the first stat took
22 µs at the median and an immediate repeat took 2.6 µs. The warm estimates
use path operands as a count of lookup opportunities. The cadence probe
shows that lookups after a pause can pay more, and neither probe counts
FUSE requests in `gc` itself. The warm result rules out charging a serial
round trip for every absolute path. Keep the mount-root path as it is
pending a demonstrated cost in the actual command.

## What the overnight breaches show

The watch tests the p95 of ticks ending in the preceding hour against
45 seconds. Each p95 describes an hour. At 05:20 Babbie read 37% steal
while VM tests were running on metal-1. The other steal figures are
spot readings near their alerts. The 02:24 update gives only tick p95.

| Watch window ended around | Tick p95 | Babbie steal | Work in the window |
| --- | ---: | ---: | --- |
| 01:04, still breached at 02:24 | 53.3 s, then 47.7 s | 0% at 01:04 | Build and hand bookkeeping, plus a short infra check. In the first hour demand and dispatch occupied 40% and 42% of tick time. |
| 05:20 | 63.7 s | 37% | weforge-infra VM tests ran on metal-1 while Babbie's vCPUs waited. |
| 07:44 | 69.9 s | 4% at the alert | A second weforge-infra VM-test window on metal-1, alongside site builds on another machine. The alert's spot reading leaves the hour's steal unknown. |
| 08:47 | 91.1 s | 0%, with the guest 88% idle at the alert | Work placement, hand closes, and a new build. Demand took 40.3%, dispatch 28.8%, bead reconciliation 18.3% and completion repair 4.5% of the hour's tick time. |

The 05:20 reading shows substantial host contention during the VM tests.
The readings at 01:04 and 08:47 recorded zero steal near the alerts, and
Babbie was 88% idle at the latter. These points leave steal in the
preceding hours unmeasured. No tick in the first three breach windows
reported named roots for completion repair. Nineteen ticks did so in
the hour to 08:47, when demand and dispatch still led.

## What the city store does on the tick now

The ten-minute store sample ran from 10:08:16 to 10:18:16 with Babbie
30.4% busy and at 2.75% aggregate steal. The median two-second steal
sample was 1.45% and the highest was 17.07%. The city's Dolt used 0.355
core, its proxy 0.045 and the supervisor 0.144.

The December 12 research method pairs process and socket samples with
proxy connection lifetimes and byte counts. It also samples active SQL
on one read-only observation connection and uses the existing reconciler
trace to attribute supervisor calls to phases. The December 16 run took
2,380 jittered SQL snapshots and saw 496 active statements from other
clients. Neither of the two formerly dominant schema probes appeared.
The former opening exchange fingerprint also appeared zero times. Wisp
hydration by filter, issue hydration by ID and ID-page selection were
among the largest recognizable SQL groups. The observer used 31 CPU
seconds over ten minutes and supplied about 1.8% of the server's
`Questions` counter increase.
SQL sample hits measure time in flight, with waits included.

The proxy recorded 343 occupied data-connection seconds and 531 MB
returned. Process and socket matching accounted for 72.3% of the
connection time. Among direct supervisor calls matched to a tick phase,
the demand snapshot had 106.9 seconds and 135.4 MB, dispatch had 26.8
seconds and 85.2 MB, and bead reconciliation had 23.5 seconds and 27.5 MB.
These are city-store connection figures. The phase trace measures elapsed
wall time across all stores.

The completion phase received one named root. It ran for 4.882 s and
started an all-status list that returned 18.56 MB over a 3.866 s proxy
connection, then a query that returned 5.33 MB. Together they account for
23.89 MB. The December 12 sample's 46.5 MB was from three all-status
lists. Both runs show the same broad list for a narrow request, at
different rates. The new list belongs to `reconcile_execution_completions`
by the trace interval and the direct supervisor's process and socket.

| Tick trace window | Ticks | p95 | Demand snapshot | Order dispatch | Bead reconciliation | Completion repair |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SQL sample, 10:08:16–10:18:16 | 15 | 37.74 s | 43.7% | 24.1% | 24.4% | 1.45% |
| Hour to 10:18:31 | 84 | 37.74 s | 44.8% | 27.5% | 16.5% | 4.15% |

Percentages are shares of total tick wall time. Within demand, default
scale demand and assigned-work collection each used about 11–12% of the
total wall time. The observed daytime hour fit the 45 s line and
included time outside normal load. The overnight hours crossed the
line. Completion repair accounted for at most 4.5% of wall time in the
breach windows and 4.15% in the daytime hour. The upstream filing and
caller-only `ReconcileRoots` patch require completion repair to lead.
The demand snapshot leads the daytime trace and matched connection
time. Use the demand and dispatch breakdown for follow-up on the
overnight breaches with zero steal at the alert.
