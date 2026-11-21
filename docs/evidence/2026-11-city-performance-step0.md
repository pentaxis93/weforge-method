# city-performance step 0: what the tick costs and where

Step 0 is the measure phase of city-performance's
[part 3](../superpowers/plans/2026-11-21-city-performance.md#part-3s-step-0-the-measure-phase):
before any of the tick's fixes is built, it counts the controller's config loads
and bd processes by caller, tries upstream's native store, breaks the tick down
by phase and site, times `gc events --since`, and proves an identity for the
benchmark's hooks. This record holds what it found and what that decides,
by [the spec's "What step 0
decides"](../superpowers/specs/2026-11-21-city-performance-design.md#what-step-0-decides).
Task numbers are those of the plan as this record revises it.

Taken on Babbie on 2026-11-21, 04:55 to 07:45Z, by the hand charged with the
measure phase, beside part 1's build and part 6's. Three scratch cities ran
under `/var/mnt/scratch/city-performance/step0/`, where the raw readings,
scripts and logs this record names are kept: `a` (copies of the five stores,
the bd path), `b` (the same copies on the native store) and `c` (a fresh `gc
init` city holding no copy). The live city's trace, journal and event log were
read as files, and what was read from them is kept in `live-readings/`; no
`gc`, `bd` or `dolt` command ran against the live city. A few readings taken by
hand, named where they appear, are kept in the notes on the step's bead rather
than as files. Times are UTC. No store ID appears here.

## In short

- **The native store removes most of the bd chain.** On copies of the city's
  five stores, the supervisor started 1 bd process a tick on the native store
  against 174 on the bd path; the demand snapshot fell from 12.2 s to 1.0 s and
  an ordinary tick's own work from about 30 s to about 8 s. Adopting it is
  the operator's decision, and it is not a change of one flag: in `server`
  mode Gas City 1.5.1 runs one managed Dolt server for the whole city, the
  pack's bridge refuses such scopes, and every rig's database moves into the
  city's data directory. So no site on the store's path is built before the
  operator decides.
- **The supervisor's config loads are a small share of the bd path's tick and
  about half of the native store's.** It makes 3 loads a tick, not one per bd
  call; 2 of them resolve the bd binary, about 3.8 s of an ordinary tick of
  about 30 s on the bd path and about 4 s of about 8 s on the native store,
  timed on the scratch layout. So the call site is narrowed on either path
  (Task 8.1) in place of the spec's remedy of extending the memo to the
  supervisor, a departure the plan states. The 34 loads a tick that the orders' one-shot
  `gc` processes make are part 1's memo's to remove.
- **The live tick is 82.7 s at the median and 148.5 s at p95** against the 60 s
  patrol (its own trace, 100 ticks from 05:07 to 07:35Z). Of its mean of
  88.0 s, the demand snapshot is 47.5%, order dispatch 28.8%, the bead
  reconcile 14%.
- **Two sites the plan did not hold:** the order-tracking retention watchdog
  inside order dispatch, about 9 bd calls for each closed tracking row it
  deletes; and the demand snapshot's `ready` fingerprint, whose reads the
  rebuild repeats. One site's premise fails: the plan's filter of the
  ephemeral tier by metadata finds no ephemeral row in proxied-server mode.
- **Normal work runs `gc events --since`.** Three of Gas City's core orders run
  it 58.9 times an hour on the live city. Near the event log's rotation size
  the supervisor's reader takes 9.7 s for one call, so its fix is a site.
- **The benchmark's identity is a session bead in a state the reconciler does
  not know.** It stayed untouched over 30 ticks and a supervisor restart, was
  never started, and made both hooks, run directly, do their real work. The
  plan's two candidates fail.
- **The eight safety checks were not enough for a city holding store copies.**
  The copies carry the live sessions' beads, with their commands and work
  directories; the first scratch city tried to start them and reached the live
  liaison's directory. The live city's content is unchanged. A ninth check and
  three guards close the gap.

## The scratch cities and their safety

Each city was built by `bin/mkcity.sh` and guarded by `bin/guard.sh`, and the
checks' output is kept beside it (`a-checks-pre.txt`, `b-checks-pre.txt`,
`c-checks-pre.txt` and the `-post` files). The stores were restored once by
`dolt backup restore` from the live backups, newest 01:42Z (`restore.log`); no
file of a live store was copied. Each city had its own `GC_HOME`, supervisor
port, tmux socket and Dolt ports, ran under `nice -n 19`, and was started from
`env -i` with only its own variables (`bin/in`). Its config was the live
city's, with every live path rewritten into the scratch tree; its rigs were
shallow clones with no remote; every agent's pool was capped at 0, the two
named sessions were suspended, and every provider ran a command that only
records a start. The WeForge pack's orders and `mol-dog-backup` were skipped;
Gas City's own orders ran, so that the order dispatch is the city's.

Three facts found while building them belong in the checks:

- **A shell started under a scratch supervisor re-reads the system's
  environment** on NixOS unless `__NIXOS_SET_ENVIRONMENT_DONE` is set. Without
  it the shell's `PATH` names the system's `gc`, and it gains
  `GC_SUPERVISOR_SYSTEMD_UNIT=gascity.service`, the live supervisor's unit.
  `bin/in` sets it.
- **bd sends anonymous usage metrics unless they are turned off in its home.**
  The live setting is off; a scratch home starts with them on. City `a`'s bd
  ran with them on from 05:17 to about 05:38Z, sending command names, bd's
  version and the platform by bd's own account. Every scratch home now runs
  `bd metrics off` before its first bd call.
- **The copied stores carry the live sessions.** Each session bead keeps the
  live session's stored command and work directory, and work assigned to it
  wakes it whether its agent is suspended or capped. The first run of city `a`
  (05:17 to 05:45Z) tried to start three of them on every tick. Each start
  reached the session's `pre_start`, `gc internal materialize-skills` against
  the bead's work directory, and failed on its 10 s timeout; no tmux server and
  no agent ever started. Two of the directories no longer exist. The third is
  the live liaison's: the starts most likely rewrote its `.gc/settings.json`,
  last at 05:45:06Z, with bytes identical to the city's own settings (equal
  sha256), and its skill files all still carried 03:21Z. The city was stopped at
  05:45:16Z and the Mayor told. Those observations were taken by hand at 05:47
  to 05:50Z and are in the bead's notes; run 1's own post-start check file was
  overwritten by run 2's when the files were copied aside, so it is not kept.

So a city holding store copies now also passes a ninth check: in each store, the
`metadata` column of `issues` and `wisps` names no path under the operator's
home or the worktrees' root, and no copied session bead is open; `tmux` on its
`PATH` refuses to create a session; and bd's metrics are off. Its guard
(`bin/guard2.sh`) rewrites those two prefixes in that column, closes the copied
session beads in the copy, and puts a tmux shim in front of every session
creation. The check reads only that column and those prefixes; the plan's
check 9 widens it to every text column for the next city. Run 2 of city `a`
(05:53 to 06:28Z) and city `b` made no start attempt at all. Run 2's post-start
check lists one change in the live liaison's directory, its skill catalog at
06:03:57Z; that file names only the live supervisor's home (33 times) and no
scratch path, so the live supervisor wrote it. Closing the copied sessions
costs fidelity, stated under [Limits](#limits-of-these-readings).

## 1. The count

A probe build (`src/`, one scratch commit over v1.5.1 with #7497, not carried)
writes one JSON line for every config load and every bd process `gc` starts,
each with its caller stack and the tick it ran in (`bin/analyze.py`). It ran in
city `a` for 22 ticks; the figures are ticks 2 to 21 as the probe counts them,
the first being the cold start (`run2/`, `a-count.txt`). Upstream's trace
counts the start-up reconcile as a cycle of its own, so its tick *n* is the
probe's *n − 1*, and `a-phases.txt` and `b-phases.txt` read its ticks 3 to 22.

**Config loads a tick.** The supervisor made 4: the tick's reload, and 3 in
order dispatch, 2 of which resolve the bd binary
(`workspacePinnedBdBinary` and `workspacePinnedBdBinaryOptional`) for the
orders' exec environment, the third opening a bd store (`bdStoreForCity`). A
load took about 1.8 s on this layout. The plan read the source as resolving the
binary once for every bd call; the count shows otherwise, since the
supervisor's bd calls take the binary from an environment already pinned. The
reload is not paid on the live city (see [Limits](#limits-of-these-readings)),
so the tick's own loads come to 3, about 5.6 s of an ordinary tick of about
30 s, 3.8 s of it the bd binary's resolution. On the native store the store
opening's load is gone and the two resolutions remain, about 4 s of a tick of
about 8 s (`b-count.txt`). The one-shot `gc` processes the orders start made
34 loads a tick at 2 to 7 s each, 12.7 of them resolving the bd binary: each
such process loads the whole config several times, which part 1's memo removes.

**bd processes a tick**, by caller:

| Where | A tick | The largest callers |
| --- | --- | --- |
| The tick's own stack | 62 | order dispatch 55 (the retention watchdog's deletes, the order cursor's lists, run creation), the demand snapshot 6 |
| The supervisor's other goroutines | 112 | the completion sweep 42 (`currentStepRows`, `applyConvergenceStamp`), the caching store's reconcile 29, the demand snapshot's workers 19, the order runs' bookkeeping 8 |
| The orders' `gc` processes | 68 | `gc order sweep-tracking`'s retention deletes 24 and their guard's walks (`storeOpenDescendantIDs`, `orderWispParentChildren`) 32 |

The third row's 56 calls are the order-tracking sweep's (`gc order
sweep-tracking`, `cmdOrderSweepTrackingWithOptions`, which deletes through
`sweepClosedOrderTrackingRetentionAcrossStores`, `cmd/gc/cmd_order.go:1907`),
which the `order-tracking-sweep` order runs every five minutes: the same
per-row delete and guard as the supervisor's retention watchdog. Shell scripts
that orders run call bd directly as well; the probe sees only the bd processes
`gc` starts.

## 2. The native-store trial

City `b` held the same copies with each store's `dolt_mode` set to `server`
(`run-b/`, `b-count.txt`, `b-phases.txt`).

**The topology it takes.** In `server` mode Gas City 1.5.1 treats the stores as
its own managed topology: it runs one Dolt server for the city (its config
under the city's `.gc/runtime/packs/dolt/`), with the data directory at the
city's `.beads/dolt`, and rewrites each rig's metadata to inherit that
endpoint. A first start with the rig databases in their own directories made
new, empty rig databases in the city's data directory, with new project ids
(`b-aborted/`). The trial ran with all five copies in the city's data
directory under their own project ids.

**1. Does the native store pass its preflight with the city's versions?** Yes,
for the work stores, with bd 1.3.2 and Gas City 1.5.1: the caching store
reconciled each rig in 31 to 58 ms against about 560 ms on the bd path, and the
only bd processes left were the preflight's `bd context`, once a tick at about
0.16 s, and a start-up repair plan. The control path opens bd by construction
(`openControlBdStoreThroughFactory`, `cmd/gc/store_rollout.go:82`) and made no
call here, since no control dispatcher ran. The managed store took 4 minutes 25
seconds to start.

**2. What does a tick cost, and how much of the bd chain is gone?**

| Over ticks 2 to 21, unless named | The bd path (`a`) | The native store (`b`) |
| --- | --- | --- |
| bd processes the supervisor starts a tick | 174 | 1 |
| The demand snapshot | 12.2 s | 1.0 s |
| Order dispatch, on a tick without the retention watchdog | about 12 s | 5.3 s |
| Completion reconcile | 2.9 s | 0.4 s |
| `wisp_gc`, its one run, in each city's first tick | 78 s | 8.7 s |
| Start-up's order phase, which held a 100-row retention prune in each | 327.6 s | 36.4 s |
| Tick wall, median | 43.6 s | 22.1 s |
| Tick wall, median, less the scratch-only reload of about 13 s | about 30 s | about 8 s |

Order dispatch keeps 5.3 s on the native store because the orders still run as
processes that start `gc` and bd: their 24 loads a tick are part 1's.

**3. Do the bridge, the backups and recovery hold unchanged?** No. The pack's
bridge refuses every scope whose mode is not `proxied-server`
(`require_proxied`, `src/bridge.rs:271`), since it publishes through `bd sql`
with Dolt's own procedures, and its tidy works on each scope's own Dolt
directory, which the managed topology merges into the city's. The rigs'
databases would leave the directories Babbie holds locally for them, so the
held paths and the recovery procedure that names them change too. `bd backup
status` answers in `server` mode; `mol-dog-backup`, which takes the live
backups, was not run here.

## 3. The breakdown

**The live tick, by phase.** The live city's own trace, 100 ticks from 05:07 to
07:35Z, after the move off virtiofs, read as files
(`live-readings/trace-0507-0735.txt`):

| Phase | Mean a tick | Share of wall time |
| --- | --- | --- |
| The demand snapshot | 41.8 s | 47.5% |
| of which per-agent scale demand | 10.1 s | 11.5% |
| of which collecting assigned work | 7.3 s | 8.3% |
| of which collecting unassigned routed work | 1.5 s | 1.7% |
| Order dispatch (median 19.5 s, p95 67.9 s) | 25.3 s | 28.8% |
| The bead reconcile (sessions, nudge dispatch) | 12.3 s | 14.0% |
| Finalizing drain acks | 3.5 s | 4.0% |
| Completion reconcile | 2.7 s | 3.1% |
| `wisp_gc` | 1.5 s | 1.7% |

Tick wall: median 82.7 s, p95 148.5 s, mean 88.0 s, max 227.7 s, against the
60 s patrol. The session-snapshot loads cost nothing measurable on the live
city (2 to 3 ms, served from the cache), and the trace holds no config reload
in that window.

**The demand snapshot's four parts** are the ones the trace names: the
per-agent scale demand, collecting assigned work, collecting unassigned routed
work and collecting open session beads, the last negligible. On the live tick
they hold 18.9 s of its 41.8 s, and the trace does not attribute the other
22.9 s. In the scratch city the snapshot's bd calls on the tick's own stack are
the readiness fingerprint (`readyDemandSnapshotFingerprint`): a `bd ready` for
each leg of the routed-work plan, 3.5 a tick at about 0.5 s, and the blocker
lookup that `BdStore.Ready` runs inside a readiness call (`filterReadyByWorkOutcome`,
`internal/beads/bdstore.go:3266`), a closed scan of 1.4 `bd list` calls at
2.9 s and its ephemeral half of 1.4 `bd query` calls at 0.5 s, so in 1.4 of
the 3.5 readiness calls a tick. That is about
6.6 s a tick on the scratch layout. When the fingerprint differs, the rebuild
reads the same legs again. So the blocker lookup and the fingerprint are the
measured candidates for the live remainder, but about 16 s of it is not
attributed by any reading here, and their ranking below is provisional. The
per-agent scale demand runs each agent's scale check, which the scratch cities
could not show with every pool capped at 0.

**`wisp_gc` runs inside the tick** (`cmd/gc/city_runtime.go:1472`, on the
tick's stack in the probe). It runs once an hour at the city's interval, and in
the live trace it took 37, 66 and 48 s in its three runs and purged nothing in
each; in city `a` it took 78 s and made 133 bd calls, 74 of them the orphan
reap's, 38 the repair of closed roots' generated members and 8 the roots'
listing.

**The order-tracking retention watchdog** runs inside order dispatch every 15
minutes (`runOrderTrackingRetentionWatchdog`, `cmd/gc/city_runtime.go:1690`) and
deletes up to 100 closed tracking rows past the city's 6-hour retention. Each
deletion costs about 9 bd calls: the check that nothing is stranded lists both
tiers and reads the row, then the delete reads its dependencies twice, reads
the row again and deletes it. In city `a`, catching up on the copies' age, it
deleted 100 rows in one tick of 401 s. The live supervisor deleted 5 to 24
rows a run between 03:37 and 06:28Z (`live-readings/journal-retention.txt`),
about 45 to 220 bd calls in one tick every 15 minutes.

**Callers off the tick**, ranked by the bd time they add to the same servers in
city `a`: the completion sweep, about 29 s of bd time a tick (42 calls); the
caching store's reconcile, about 15 s (29 calls); the order runs' bookkeeping,
about 4 s (8 calls).

**The candidate sites, kept, dropped or ranked.** "Inside" ranks by the live
tick's share where the live trace attributes it and by the scratch probe where
it does not; "off" by the bd time added beside the tick.

| Site | Verdict | The reading behind it |
| --- | --- | --- |
| The blocker lookup (Task 3.2) | kept, inside, first, provisional | runs inside each readiness call of the demand snapshot, the measured part of its 22.9 s remainder; its main-tier filter works in proxied-server mode |
| The readiness fingerprint's repeated reads (Task 3.3, new) | added, inside, second, provisional | a `bd ready` a leg on the tick's stack, read again by the rebuild |
| The retention deletes (Task 3.4, new) | added, inside, third | about 9 bd calls a deleted row, every 15 minutes inside order dispatch and every five minutes in `gc order sweep-tracking` |
| The open-work gate (Task 3.5) | kept, inside, fourth | the cursor and gate reads in the tick's dispatch |
| `wisp_gc` (Task 3.6, new, the spec's conditional site) | added, inside, fifth | 37 to 66 s once an hour, purging nothing |
| The supervisor's bd binary (Task 8.1) | kept, inside, on either path | 2 loads a tick, about 3.8 s on the bd path, about half the native store's tick |
| The completion sweep (Task 3.7) | kept, off, first | about 29 s of bd time a tick |
| A run's bookkeeping (Task 3.8) | kept, off, second | about 4 s of bd time a tick |
| The snapshot's reloads | dropped | the live session-snapshot loads cost nothing measurable |
| Metadata for the ephemeral tier | dropped | `bd list --include-ephemeral` returns no ephemeral row in proxied-server mode |
| The `gc events --since` reader (Task 8.2, new) | added, off, on either path | see [section 4](#4-gc-events---since-in-normal-work) |

**The ephemeral tier's metadata filter, read in a proxied-server store.** In
city `a`'s copies, `bd list --include-ephemeral` returned the same 241 open rows
as `bd list`, none of them ephemeral, while `bd query "ephemeral=true" --all`
returned 969 ephemeral rows; with `--metadata-field` added it found none of the
rows a gc-side filter of the full ephemeral fetch finds. `bd list
--metadata-field` on the main tier filters correctly. These readings were
taken by hand, with `bd list --include-ephemeral --limit 0 --json`, `bd query
"ephemeral=true" --all --limit 0 --json` and each with `--metadata-field` on a
key an ephemeral row carries, and their counts are in the bead's notes. So no bd 1.3.2 command takes a
metadata clause on the ephemeral tier in this mode, and the shared cause behind
the hook's ladder scans and the blocker lookup's ephemeral half has no fix in
`gc` alone.

**Task 4.2's source, read in the same store, by hand.** `bd history --json`
versions carry no metadata, no assignee and no start time, so the latency from
routing to claim cannot be read from them. Dolt's `dolt_history_issues` table,
read through `bd sql`, carries each commit's status, assignee and metadata
(`gc.routed_to` among them) in proxied-server mode. It holds the main tier
only.

## 4. `gc events --since` in normal work

**Who runs it.** Three of Gas City's core-pack orders, which the city imports
and does not skip: `nudge-on-route` (`gc events --type bead.updated --since 2m`,
on every `bead.updated`), `cascade-nudge-on-blocker-close` (`bead.closed`, 5m)
and `notify-on-human-gate-creation` (`bead.created`, 5m), in
`internal/bootstrap/packs/core/assets/scripts/`. In the live event log from
03:34 to 06:45Z they fired 34.3, 14.2 and 10.4 times an hour, 58.9 in all
(`live-readings/events-since-orders.txt`). Nothing else uses `--since`: the
WeForge pack, at its pinned commit and at `main`, uses `--seq` and `--watch`
(`src/wake.rs`); the city's own config, the internal pack and the imported
gascity packs use none; the investigation's traces record only its own
benchmark's call.

**What it costs.** Timed twenty times each in city `c` with its supervisor
running, so that the command was answered through the supervisor's API, on the
build at hand, since the memo is part 1's and not yet built. The event log was
a copy of the live log at its size then, and a log of 250 MB built from whole
lines of the live log's last archive, which held the 234,244 events from before
its rotation at 03:34Z (`bin/time-events.sh`, `c-events-*.txt`). The live log
grew from 2.3 MB at 05:03Z to 5.6 MB at 06:29Z, and the archive before it
rotated a week after the one before, so the log spends its week between 0 and
256 MiB and a `--since` call's cost grows with it:

| Event log | `--since 2m`: the API reader, median | `--since 2m`: wall, median and p95 | `--seq`: the reader, median |
| --- | --- | --- | --- |
| 5.6 MB, the live log's size at 06:29Z | 185 ms | 2.2 s, 4.1 s | 12 ms |
| 250 MB, under the 256 MiB rotation threshold | 9.7 s | 12.5 s, 18.2 s | 18 ms |

Each call made 4 config loads in this small city, under 1 s in all, so the
memo cannot bring the call near 1 s at the log's larger sizes; the reader can.
A log copied above the threshold is rotated when the supervisor starts
(`c-events-prerotation-overlapping-rotation.txt` holds that run, timed while
the rotation ran, and is not used).

**The reader, confirmed.** The API handler (`humaHandleEventList`,
`internal/api/huma_handlers_events.go:22`) pages through
`fetchEventPageAscending` (`:163`). Its fast path, `ListTail`
(`readFilteredTailFromFile`, `internal/events/reader.go:595`), walks the active
log backward and stops only at 501 matches or the file's start, never at the
window's edge, with no scan bound set. Short of 501 matches, as a 2-minute
window always is, it falls back to `listWithInFlight` and reads the whole file
forward from offset 0, since `activeScanStart` (`reader.go:170`) skips ahead
only for a `--seq` cursor. So a `--since` call reads the active log twice.

## 5. The benchmark's session

The question is which identity lets the reading time the hooks as a prompt
runs them, while no controller path starts it, changes it or closes it. Each
candidate was made in city `c` and watched for 20 ticks, then across a
supervisor restart with no tmux server on its socket, then for 10 more ticks
(`c-candidates.txt` names them by letter, `c-hooks-direct.txt`,
`c-hookpair-*.txt`). The hooks' work was read with each hook's child run
directly, without the wrapper's 15 s bound.

| Candidate | What the reconciler did | What the hooks did |
| --- | --- | --- |
| A: a task bead with the alias in its metadata, not a session bead | nothing | the mail check walked the whole ladder in 37 bd calls and ended "no mail identity resolved"; it read no mailbox |
| B: the hooks' explicit-target forms | not a bead | on A's alias, "session not found"; on C's alias, the same path as C, so it needs C's bead |
| C: a session bead in a state the reconciler does not know, at priority 1, with the three unknown-state stamps preset | nothing: byte-identical over 30 ticks and the restart, never started, one event at its creation | the mail check resolved it and read its routes and message lists, 17 bd calls; the nudge drain resolved it and read its step queries, 12 |
| D (control): a session bead in the state `asleep` with no template | closed as orphaned on the first tick | |

**So the benchmark's session is candidate C.** The reconciler skips a bead
whose `state` is not one it knows, before both the orphan close and the start
path, and the resolvers never read `state`. It writes the unknown-state stamps
once and nothing after, so presetting all three, the escalation stamp
included, leaves the bead unchanged; the proof set each to the bead's creation
day. The reap before a host's boot takes only beads that are active, asleep or
awake (`reapableStateForPreBoot`, `cmd/gc/session_beads.go:2998`), so a reboot,
which the proof did not cover, leaves it too. Two things would still close it:
a standalone `gc start` that reconciles without the supervisor, and the
reaper's close of beads above priority 1 untouched for 720 hours, which
priority 1 avoids. A bead in the state `draining` or `archived` would be taken
by the drain path or read as dead, so the state is a name of its own.

**The hook pair, timed.** Under the wrapper, both hooks started together, every
pair in city `c` ran to the 15 s bound at a machine load of 17 to 21, under C, A
and B alike: about 40 config loads a pair, the count part 1 and part 2 remove.
With no identity at all the pair returns in 0.8 s and makes no bd call.

## Limits of these readings

- **The scratch tree is on virtiofs; the live stores are on ext4.** Counts are
  unaffected. Store and load timings in the scratch cities run longer than live
  ones would, and the bd path's timings more than the native store's. The
  ranking inside the tick rests on the live trace where it attributes the time,
  and is provisional where it does not.
- **The scratch cities had no live session.** The copied session beads were
  closed and every pool capped at 0, so the session reconcile, the per-agent
  scale demand and the nudge dispatch cost nothing there. Their share comes
  from the live trace alone.
- **Both store-copy cities reloaded their config on every tick**, from the file
  watcher, finding no change each time (24 of 24 reloads in city `a`'s trace),
  for about 13 to 14 s a tick. The live trace holds no reload in its window, so
  it is left out of every comparison above; its cause in the scratch layout was
  not traced.
- **The retention watchdog's catch-up** in city `a` deleted 100 rows a run
  against the live supervisor's 5 to 24; its live cost is taken from the live
  rate.
- **The machine was shared** with part 1's suite and part 6's build, at loads
  of 9 to 22 on 10 vCPUs, and no reading of the live city ran meanwhile.

## What step 0 decides

- **The native store goes to the operator before any site on the store's path
  is built.** It removes most of the bd chain: 174 bd processes a tick to 1.
  Its adoption also changes the stores' topology, the bridge and the held
  paths, which is why it is the operator's. On the native store the demand
  snapshot took 1.0 s in all, completion reconcile 0.4 s, `wisp_gc` 8.7 s
  against 78 s, and start-up's order phase with its 100-row prune 36.4 s
  against 327.6 s, so the bd path's sites save little there and wait on that
  decision (part 3). The blocker lookup and the fingerprint narrow what a
  readiness call reads, but on the native store the whole snapshot took 1.0 s,
  so neither is shown needed there.
- **Two sites are needed on either path,** and so do not wait (part 8): the
  supervisor's bd binary, kept by its inputs, since its two loads remain on
  the native store as about half its tick; and the `gc events --since`
  reader, which is the supervisor's own read of its event log.
- **Part 1 is not revised.** The supervisor's loads are narrowed at their call
  site, and the memo is not extended to the supervisor. Since those loads are
  a material share of the native store's tick, that departs from the spec's
  remedy, and it goes to the operator with the native store.
- **If the bd path stays,** part 3's sites are built in the ranking above, the
  demand snapshot's two kept only once a reading of the live tick attributes
  its remainder to them, and the ephemeral metadata filter and the snapshot's
  reloads dropped.
- **`gc events --since` is held to the 1 s figure** beside `--seq`, and the
  reading times it, by Decision 27's own condition.
- **The benchmark's session is settled** as candidate C, so part 4 can be
  derived from the plan as revised here.
