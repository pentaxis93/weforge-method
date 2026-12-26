# city-performance: the proxied-native trial

The operator chose this trial on 2026-11-21 (option E, recorded on the
native-store proposal's bead) in place of adopting Gas City's legacy managed
server: try upstream's proxied-native lane, which serves gc's reads natively
over bd's own proxy while the stores stay in proxied-server mode, measure the
tick against [step 0's figures](2026-11-city-performance-step0.md), and find
what breaks. Part 3 of the
plan (`docs/superpowers/plans/2026-11-21-city-performance.md` at commit
`e51473bd`) waits on the operator's decision from these figures. Nothing changed for the live city.

Taken on Babbie on 2026-11-21, 15:20 to 16:55Z, by the hand charged with the
trial, beside part 1's and part 4's builds and the gylf hand, at loads of 8 to
27 on 10 cores. Two scratch cities ran under
`/var/mnt/scratch/city-performance/proxied-native/`, where the raw readings,
scripts and logs this record names are kept: `a`, the lane off, and `b`, the
lane on, both on fresh copies of the five stores and on one build. No `gc`,
`bd` or `dolt` command ran against the live city. Times are UTC. No store ID
appears here.

## In short

- **The lane removes the supervisor's bd reads from the tick.** On the same
  copies and the same build, over ticks 2 to 21, the supervisor started 22 bd
  processes a tick with the lane on against 164 with it off, and all 22 are
  writes. Counting every bd process in the city, scripts and one-shot `gc`
  commands included, it is 30 a tick against 229. An ordinary tick's own work
  fell from a median of 19.5 s to 8.5 s, the demand snapshot from 10.1 s to
  3.7 s a tick, `wisp_gc` from 54.5 s to 9.3 s: close to what step 0 found for
  the legacy managed server, about 8 s a tick, without moving a store. A few
  reads still reach bd outside those ticks, the largest being #9206's.
- **Main differs from 1.5.1 even with the lane off.** Main's tick ran a
  median of 19.5 s of its own work with the lane off; step 0 estimated about
  30 s for 1.5.1 in a separate run, so part of that gap may be the run rather
  than the code. Main no longer loads the config to resolve the bd binary
  (upstream #9091), which was Task 8.1's site.
- **The native read path returns different beads from bd's.** Through the
  lane, every bead lacks its update time, a bead at priority 2 has no
  priority, and a message whose sender is kept in its metadata has none.
  `gc ready --json` and `gc mail inbox --json` differed between the lanes on
  the same stores. Two gc decisions read the missing time. This is a new
  upstream fault, drafted below.
- **Writes still cost a bd process each,** and once reads are native they are
  most of the city's bd work: the completion sweep's metadata stamps (16 a
  tick), order dispatch's closes and updates, the retention watchdog's
  deletes. The orders' own runs were no faster under the lane; their one-shot
  `gc` processes load the whole config at a median of 7 s a load, which is
  part 1's to remove.
- **Of the known faults, #9206 reproduces and #9173 did not.** The API's
  by-id walks forked bd 80 times for ids in stores that do not own them. A
  write landing during a native open demoted that open to bd once (#9156's
  mechanism), and the write was the supervisor's own. Two concurrent one-shot
  commands against a stopped Dolt issued no `bd dolt stop`, the recover rung
  #9173 is about, in three runs. #7484 concerns direct scopes and does not
  occur here.
- **The lane changes no stored mode and no bd verb.** The bridge's mode check
  and its `bd sql` publishing are untouched by it, though the bridge was not
  run; `bd backup init` and `bd backup sync` ran on a proxied copy under the
  lane, and the lane's next read was unchanged.

## The build and the scratch cities

**The build.** Upstream main at `9ba0ebde1` (2026-11-21T12:05Z), which
carries the lane since `7ae15b230` (#6533), with step 0's probe applied (a
scratch commit, not carried) and built as `nix/gascity.nix` builds
1.5.1+7497: static, `-trimpath`, the release's ldflags, with Go 1.27.4, which
main's `go.mod` requires (`build.sh`, `build.log`). It is not installed
anywhere. Main's bd floor is 1.3.0 (`deps.env` `BD_PREV_VERSION`), so the
city's bd 1.3.2 served both cities. Main links the beads library at v1.3.4;
the lane's schema gate admitted the 1.3.2 stores, and no schema skew was
reported. Main carries #7497, the fix the pack's build adds to 1.5.1.

**The cities.** Built by step 0's scripts, repointed (`bin/mkcity.sh`,
`bin/guard.sh`, `bin/guard2.sh`), from stores restored by `dolt backup
restore` from the live backups at 15:21 to 15:23Z (`restore.log`). Every
store stayed in `proxied-server` mode, upstream's default and the live
city's, with its proxy never idle as the live stores' are, so the lane could
admit the controller's long-lived handles. City `b` differed from `a` by one
variable, `GC_BEADS_PROXIED_NATIVE=1`. Three settings were new beside step
0's:

- **gc main collects anonymous usage metrics by default.** Both cities ran
  with `DO_NOT_TRACK=1` and `GC_DISABLE_USAGE_METRICS=1` (`bin/in`), and bd's
  metrics were off in each scratch home as before.
- **A bd shim first on each city's `PATH`** logged every bd process with its
  parent's command line before running bd (`bd-calls.tsv`). It sees the bd
  processes that scripts start, which the probe does not, at a cost of one
  `sh` start a call.
- **The file-path pack imports were installed into each scratch cache** with
  `gc import install`, from the scratch clones, since their cache keys carry
  the source path. Main serves its own embedded bd and core packs whatever
  commit the city's lock pins: the cache entry it made for the lock's 1.5.1
  commit holds main's content, so moving the city's gc moves those packs with
  it.

**The safety checks.** Before each city started, checks 1 to 4, 6, 8, 9 and
7's static part ran and their output is kept (`a-checks-pre.txt`,
`b-checks-pre.txt`). Check 1's wider grep lists absolute paths inside the
cloned rigs' prose and code, such as a NixOS module's `/var/lib/` paths and
another host's home in a research note; none is under the operator's home or
the worktrees' root, and no process reads them as paths, as in step 0. Check
9 ran as the plan now states it, over every text column of `issues` and
`wisps` rather than `metadata` alone. The wider guard found live paths in
copied beads' descriptions, notes and close reasons as well as their
metadata: 6,451 column matches over the five stores, 1,783 of them in the
city store, every one rewritten into the scratch tree, with none left after
(`a-guard2.txt`, `b-guard2.txt`).

Checks 5 and 7 ran after four ticks and again near the end of each run, at
16:05Z for `a` and 16:25Z for `b`, with 23 of `b`'s 42 ticks done
(`run-a/a-checks-post*.txt`, `run-b/b-checks-post*.txt`). No agent started,
the only tmux refusals were the checks' own probes, and the live registry
named no scratch path. Each lists files in the live tree changed since the
start: skill catalogs, a liaison note and a dog's settings. They were judged
the live city's by hand, not kept as files: the catalogs and the note named no
scratch path, the dog's settings had the same sha256 as the city's own, and
the live city started its own dog at 16:03:57Z.

## 1. The tick, lane off and on

City `a` ran 24 ticks, 15:39 to 16:05Z; city `b` 42 ticks, 16:06 to 16:31Z.
The figures are the probe's ticks 2 to 21 in each, the first being the cold
start, as step 0 took them (`run-a/a-count.txt`, `run-b/b-count.txt`). On
main the trace records poke-triggered cycles beside the patrol's, so its
cycles are not the probe's ticks; each phase below is the trace's time for
operations that end inside the probe's ticks, divided by the ticks
(`bin/phases2.py`, `*-phases-by-tick.txt`). Step 0's columns are its record's.

| Over the probe's ticks 2 to 21, unless named | Step 0: 1.5.1, the bd path | Step 0: 1.5.1, the managed server | `a`: main, the lane off | `b`: main, the lane on |
| --- | --- | --- | --- | --- |
| bd processes the supervisor starts a tick (probe) | 174 | 1 | 164, 6 of them on the tick's stack | 22, all writes |
| Every bd process in the city a tick (shim) | | | 229 | 30 |
| The demand snapshot, a tick | 12.2 s | 1.0 s | 10.1 s | 3.7 s |
| Completion reconcile, a tick | 2.9 s | 0.4 s | 5.3 s | 0.9 s |
| Order dispatch, background passes ending in the ticks, a tick | about 12 s, on the tick | 5.3 s, on the tick | 10.5 s | 10.1 s |
| `wisp_gc`, its one run | 78 s | 8.7 s | 54.5 s | 9.3 s |
| A 100-row retention prune, first delete to last | | | 159 s and 175 s | 38 s and 73 s |
| The caching store's reconcile, median: step 0 any store, here the city store | about 560 ms | 31 to 58 ms | 7.2 s | 1.1 s |
| Tick wall, median and p95 | 43.6 s | 22.1 s | 36.0 s, 62.4 s | 27.5 s, 56.0 s |
| Tick wall less the scratch-only reload, median and p95 | about 30 s | about 8 s | 19.5 s, 34.9 s | 8.5 s, 17.5 s |

Three readings sit behind the table:

- **The reload is measured, not estimated.** As in step 0, both cities
  reloaded their config from the file watcher on nearly every tick, a
  scratch-only cost the live trace does not hold. On main the reload runs on
  the tick's own stack, so the probe times it directly: 17.4 s a tick in `a`
  (17 of 20 ticks), 23.5 s in `b` (20 of 20). Each tick's wall less its own
  reload is the last row (`bin/align.py`); step 0's two figures there were
  estimates.
- **Order dispatch is off the tick on main.** Main runs it on a goroutine of
  its own (`cmd/gc/orders_lane.go`) and traces each pass, so the row is the
  passes that ended inside the ticks, divided by them, not time the tick
  waited on; step 0's figures were on the tick. Many ticks saw no pass end.
  Over `b`'s later ticks 22 to 41 the median was 3.6 s, with one pass of 169
  s that held the second retention prune. With the lane off, dispatch's bd
  work is reads and writes; with it on, what remains in bd is its writes:
  run creation, closes, updates and the watchdog's deletes.
- **City `b` settles further than ticks 2 to 21 show.** Both cities spent
  their first ten minutes in the start-up's completion sweep (11 min 14 s in
  `a`, 8 min 51 s in `b`, 356 roots, its writes on bd in both). Over `b`'s
  ticks 22 to 41 the tick's own work was a median of 4.3 s and p95 15.8 s,
  with 23 bd processes a tick in the city, 2.6 of them the supervisor's reads
  (`run-b/b-shim-count-22-41.txt`).

**What the supervisor's bd processes are.** With the lane off, 142 of `a`'s
229 bd processes a tick are the supervisor's reads (`bd list` and `bd query`
59 each, `bd show` 10, `bd dep list` 6), the orders' one-shot `gc` processes
add 51 reads, and the supervisor's writes are 20. With the lane on, the
supervisor made no bd read in ticks 2 to 21; its 22 a tick are the bd leaf's
writes, reached through the lane's mutation bracket
(`ProxiedStore.withMutation`): 19 updates, 16 of them the completion sweep's
metadata stamps, then closes and creates from order dispatch
(`run-b/b-shim-count.txt`). The one-shot `gc` commands the orders run read
natively too, from 51 bd processes a tick to 0.2; what remains beside them is
`gc bd`, a pass-through to bd by design.

**Config loads.** The supervisor's own were the reload and one store-opening
load off the tick (`bdStoreForCity`, about 4 s), in both cities. It made no
load to resolve the bd binary, where step 0 found two a tick: main resolves
the pin from a memoised raw table without a composed load (`1f5457b2c`,
#9091). The orders' one-shot processes made 12 to 15 loads a tick at a median
of 7.0 s each, against step 0's 34, and 535 in `b`'s run; the largest caller
is `gc bd`'s own load before it hands over to bd. These are part 1's. The
orders' runs were not timed against their loads, so the share of their time
the loads take is not established.

**Start-up.** The store started in 31.2 s with the lane off and 41.0 s with
it on, against step 0's 1 min 9 s on the bd path and 4 min 25 s on the
managed server.

## 2. What breaks

### The native read path's beads differ from bd's

Five one-shot commands ran on city `b`'s stores with no supervisor, each with
the lane on and then off (`eq/`, `eq/summary.txt`). `gc session list`,
`gc convoy list` and `gc order list` printed identical bytes. Two did not:

- `gc ready --json` returned the same 305 beads in the same order, but
  through the lane none carried `updated_at`, and the 155 at priority 2
  carried no `priority`; at priorities 0, 1 and 3 the values agreed.
- `gc mail inbox --json` returned the same 15 messages, but two had an empty
  sender through the lane where bd's read gave `human`. Both are ephemeral
  messages whose sender is kept only in their `from` metadata.

All three come from one conversion, `beadFromNativeIssue`
(`internal/beads/native_dolt_store.go:3384` at `9ba0ebde1`), which the
lane's reads and the direct native store share:

- it never sets `UpdatedAt`, so every natively read bead carries the zero
  time;
- `nativePriorityFromIssue` (`:3434`) returns no priority for P2, by its
  comment to match BdStore's sparse decode, but bd 1.3.2 emits `priority: 2`
  and BdStore keeps it;
- it takes the sender from the `sender` column alone, where BdStore's
  conversion falls back to `metadata["from"]`
  (`internal/beads/bdstore.go:1258`).

The missing time changes decisions. `mostRecentlyUpdatedMolecule`
(`cmd/gc/wisp_step_inject.go:405`) picks the most recently updated of several
in-progress molecule roots, and with every time zero it picks the first. An
asleep session drained before `slept_at` was recorded, with no
`suspended_at` either, takes its prune age from `UpdatedAt`
(`internal/session/manager.go:2263`) and falls back to its creation time, so
it can become prunable earlier than its last update allows. The caching
store's event freshness checks skip a zero time. Neither decision was
exercised in the scratch cities.

### Writes, and the opens they demote

Every write still forks bd, and with the reads native the writes are most of
the city's bd work: the completion sweep's `gc.completion_facts_converged`
stamps, order dispatch's run bookkeeping and the retention watchdog's
deletes, each about 0.3 to 1 s. A write that commits while a native open is
reading HEAD makes the open take bd's front door for its life, with the
non-terminal `head_moved` verdict. That happened once in `b`'s run, logged
twice, when a `gc order sweep-tracking` process opened the commons rig's
store at 16:11:44Z (`b-head-moved.txt`). HEAD moved from one commit to the
next; `dolt_log` names both as `bd: update` of single beads, and the bead of
the second is the one the supervisor's completion sweep stamped through the
lane's bd leaf 0.65 s earlier, with no other process writing it then. So the
commit that demoted the open was the supervisor's own. That order run later
timed out at its 5 minutes; the same order timed out in `a` without the lane,
so the demotion is not shown to have caused it. Upstream #9156 reports the
same fallback as a storm on a busy rig.

### #9206: by-id walks across stores

`ProxiedStore.Get` falls through to the bd leaf on a native miss for a
wisp-shaped id (`internal/beads/proxied_store.go:592`), a `bd show` and an
ephemeral `bd query`. The API's by-id walks ask every store in turn. In `b`'s
run the supervisor made 80 such bd processes, 40 `show` and 40 `query`, from
the convoy handler (`humaHandleConvoyGet`) and the federated reader's legs,
every one for an id in a store that does not own its prefix. This is #9206 on
main at `9ba0ebde1`, smaller here than its report, since this city has 5
stores and no suspended rig. They fell outside the probe's ticks 2 to 21.

### #9173 and #7835

#9173 says a one-shot command on a zombie proxy can spend admission's recover
rung, `bd dolt stop`, because the once-per-generation ledger is
process-local; #7835 proposes that only long-lived opens spend it. With city
`b`'s supervisor stopped, the city store's Dolt was stopped with SIGSTOP, so
that connections are accepted and nothing greets, and two `gc mail inbox
--json` commands ran at once (`bin/zombie.sh`, `b-zombie-*.txt`). No run
issued `bd dolt stop`:

- In the first (`b-zombie-lane-on.txt`), each one-shot spent the probe, a
  `bd ping`; bd's own ping replaced the stopped Dolt with a new process, and
  both commands succeeded in 26.7 s with no other bd process, so their reads
  were native.
- The second (`b-zombie-pingfails.txt`) made every `bd ping` fail as bd
  reports a zombie, and the third (`b-zombie-lane-on-rerun.txt`) was a real
  zombie again, on the generation the first had started. In both, neither
  one-shot spent a ping or a recover: both took bd's front door, whose own
  open timed out, and failed after 119 to 121 s.
- With the lane off (city `a`, `a-zombie-lane-off.txt`), the same commands
  failed the same way after 111 s.

So with bd 1.3.2 and a never-idle local proxy, the one-shot ladder either let
bd heal the store or fell to the bd path, which then failed 8 to 10 s later
than with the lane off. Since the second run spent no ping, its forced
failure never reached the branch it was meant to test, and it is
inconclusive for #9173. Why the later runs stopped before the probe rung was
not established: the verdict is not logged at that level, and `gc doctor`,
which reports it, did not finish within 5 minutes on this city. #7835's
change bears only on a ladder that reaches the recover rung, which none of
these did; by its diff, it makes such a one-shot decline after the ping
instead of stopping the server.

### #7484, the bridge and the backups

**#7484** is a `bd ping` before every gc command on provider-owned direct
scopes. On these proxied-server scopes every `bd ping` in both cities came
from the provider script's health pass, the `beads-health` order every 30 s:
32 in `a`'s run and 44 in `b`'s, and none from a one-shot command.

**The bridge** (`src/bridge.rs`) requires each scope's stored `dolt_mode` to
be `proxied-server` (`require_proxied`, `:271`) and publishes through `bd
sql`. The lane changes neither the stored mode nor bd, so the bridge's own
path is unchanged; its commits are writes like any other and can demote a
concurrent native open. It was not run, since the scratch stores have no
remote.

**The backups.** `mol-dog-backup` backs a scope up through `bd backup`,
which the lane does not touch. In city `b`, under the lane, `bd backup init`
to a scratch directory and `bd backup sync` of the 919 MB city store
completed in 6.3 s, and a one-shot lane read after it printed the same bytes
as before with no bd process (`b-backup-test.txt`).

## 3. Upstream drafts

Each is ready to post as written. Gas City takes one contribution from this
city at a time, so the Mayor chooses the order; the first is the new fault.

### A new issue: the native read path's beads differ from BdStore's

> **Native reads drop UpdatedAt, report P2 as unset and skip the metadata
> sender, so the proxied-native lane's beads differ from BdStore's**
>
> Build: main at `9ba0ebde1` with a local measurement probe (it counts config
> loads and bd processes and changes no read), `CGO_ENABLED=0`, bd 1.3.2,
> Linux. A proxied-server city (city and four rigs, proxies never idle), read
> with `GC_BEADS_PROXIED_NATIVE=1` and again with it unset, with no supervisor
> running, on the same stores.
>
> **Observed.** `gc ready --json` returns the same 305 beads in the same
> order either way, but with the lane on none has `updated_at`, and the 155
> beads at priority 2 have no `priority` (0, 1 and 3 agree). `gc mail inbox
> --json` returns the same 15 messages, but two have `from: ""` with the lane
> on and `from: "human"` with it off; both are ephemeral messages whose
> sender is set only in their `from` metadata. `gc session list`,
> `gc convoy list` and `gc order list` print identical bytes.
>
> **Cause.** `beadFromNativeIssue` (`internal/beads/native_dolt_store.go:3384`):
>
> - it sets no `UpdatedAt`, so every natively read bead carries the zero
>   time;
> - `nativePriorityFromIssue` (`:3434`) returns nil for P2 "matching
>   BdStore's sparse JSON decode", but bd 1.3.2's JSON carries `priority: 2`
>   and BdStore returns it;
> - `From` is `issue.Sender` alone, while BdStore's conversion falls back to
>   `Metadata["from"]` (`internal/beads/bdstore.go:1258`).
>
> The same conversion serves the direct native store.
>
> **Why it matters.** Callers read `UpdatedAt`:
> `mostRecentlyUpdatedMolecule` (`cmd/gc/wisp_step_inject.go:405`) picks the
> first root instead of the newest when every time is zero, and an asleep
> session drained before `slept_at` was recorded takes its prune age from
> `UpdatedAt` (`internal/session/manager.go:2263`), so with a zero time it
> falls back to `CreatedAt` and can become prunable early. Turning the lane on
> changes these answers without any change to the data.
>
> **Reproduction.** In a proxied-server city with no supervisor running, with
> ready work that includes a P2 bead, and with a message in your inbox whose
> sender is set only in its `from` metadata:
>
> ```sh
> GC_BEADS_PROXIED_NATIVE=1 gc ready --json > ready-on.json
> env -u GC_BEADS_PROXIED_NATIVE gc ready --json > ready-off.json
> GC_BEADS_PROXIED_NATIVE=1 gc mail inbox --json > mail-on.json
> env -u GC_BEADS_PROXIED_NATIVE gc mail inbox --json > mail-off.json
> ```
>
> Compare the field sets per id: `ready-off.json` has `updated_at` on every
> bead and `priority` on the P2 ones, and `ready-on.json` has neither;
> `mail-on.json` has an empty `from` where `mail-off.json` has the sender.
>
> **Suggestion.** Set `UpdatedAt` from the issue; return P2 as 2, or make
> BdStore and the native store agree on one representation of the default;
> apply BdStore's `metadata["from"]` fallback in the shared conversion. A
> conformance test reading one fixture through both leaves would hold them
> together.

### A comment on #9206

> Reproduced on main at `9ba0ebde1` with `GC_BEADS_PROXIED_NATIVE=1`, bd
> 1.3.2, a city of 5 proxied-server stores and no suspended rig. In 25
> minutes the supervisor's API made 80 bd processes through
> `ProxiedStore.Get`'s miss fallback (`internal/beads/proxied_store.go:592`),
> 40 `bd show` and 40 `bd query ephemeral=true AND id=<id>`, every one for an
> id in a store that does not own its prefix, from `humaHandleConvoyGet` and
> `FederatedReader`'s legs. On the controller's ticks in the same run, the
> supervisor's bd processes were all writes; these walks are the largest of
> the bd reads it still makes. Direction (a), routing a by-id read by its
> prefix, would remove all 80.

### A comment on #9156

> One more shape of the same fallback, on main at `9ba0ebde1`, bd 1.3.2: the
> commit that moved HEAD was this gc's own. A one-shot `gc order
> sweep-tracking` opening a rig store natively logged
> `proxied_native_head_moved site=open`. `dolt_log` names the two HEADs as
> consecutive `bd: update <id>` commits, and the second's bead is the one the
> supervisor's completion sweep had stamped (`gc.completion_facts_converged`)
> through the lane's bd leaf 0.65 s before, with no other writer of it at the
> time. So on a city where the controller writes steadily, the lane's own
> write path can demote its read path's opens. The open cannot tell such a
> commit from its own (the verdict's message, `ProxiedOpenUnmoved` at
> `internal/beads/schema_cursor.go:280`, says as much), so keeping the native lane in this case would need a way to
> know the commit came through bd, such as the process's own record of the
> writes its bd leaf made.

### A comment on #9173

> Tried on main at `9ba0ebde1`, bd 1.3.2, a proxied-server city with
> never-idle local proxies and no supervisor: the city store's Dolt stopped
> with SIGSTOP, then two `gc mail inbox --json` at once with
> `GC_BEADS_PROXIED_NATIVE=1`, three times. Neither one-shot ever issued
> `bd dolt stop`. The first time each spent one `bd ping`, bd's ping replaced
> the stopped Dolt itself, and both were served natively. The second time,
> with `bd ping` forced to exit 1, and the third, a real zombie again,
> neither spent a ping: both took the bd front door and failed after about
> 120 s, against 111 s with the lane off. The forced failure was therefore
> never reached, so this does not test the hazard; it stands as the code
> reads, and #7835's restriction addresses it.

## Limits of these readings

- **The scratch tree is on virtiofs; the live stores are on ext4.** Counts
  are unaffected; the bd path's timings run longer here than live, and the
  config reload is scratch-only and measured out.
- **The scratch cities had no live session,** as in step 0: copied session
  beads closed, every pool capped at 0, so the session reconcile, scale
  demand and nudge dispatch cost nothing, and neither decision that reads
  the missing update time ran.
- **The cities ran one after the other,** on a shared machine at loads of 8
  to 27, and step 0's figures come from a separate run, so the comparison
  with step 0 is weaker than the one between `a` and `b`. City `b` fired 60
  orders in its window against `a`'s 40, since its ticks were faster; about a
  third failed in each, on timeouts and on `spawn-storm-detect`, which
  rejects `gc ready --unassigned`'s output on main in both lanes.
- **Stale reads by a long-lived native handle were not tested:** no write
  was made beside a running supervisor and read back through its cache.
- **`gc doctor` did not finish within 5 minutes** on city `b`, so the
  lane's per-scope verdicts were read from the probe's callers and the
  connections held, not from doctor's report.
- **The figures are main's, 1,744 commits past 1.5.1.** Carrying the lane as
  a patch over 1.5.1+7497 was not tried.

## What the figures say for part 3

Each of part 3's held tasks, and the two of part 8 that step 0 added, read
against main with the lane on:

| Task | On main with the lane on |
| --- | --- |
| 3.1 The pack validation's stamp | Not about bd and not measured here; still needs its reading on main. |
| 3.2 The blocker lookup | A bd-specific read saving: the demand snapshot it sits in took 3.7 s a tick in all. Not shown needed. |
| 3.3 The demand fingerprint's reads | The same; not shown needed. |
| 3.4 The retention deletes, batched | Still useful: each delete is still a bd process, and a 100-row prune took 38 s and 73 s. |
| 3.5 The open-work gate | Its reads are native and off the tick; not shown needed without a reading of dispatch's passes. |
| 3.6 `wisp_gc` off the tick | Still useful, smaller: its hourly run took 9.3 s on the tick. |
| 3.7 The completion sweep's roots | Its reads are native; the sweep's per-root metadata stamps, 16 bd processes a tick, are writes the plan has no site for. |
| 3.8 A run's bookkeeping in three calls | Still useful: its calls are writes. |
| 8.1 The supervisor's bd binary | Already upstream (#9091), lane on or off. |
| 8.2 The `gc events --since` reader | Rewritten upstream to stop at the window's edge (`2fc891fd9`, #6063); read in the source, not timed. |

So part 3 follows from which gc the city runs, and that is the operator's
choice:

1. **Move the city to a gc built from main, with the lane on, as a change of
   its own (recommended).** The largest gain measured without moving a
   store: the supervisor's bd processes from 164 to 22 a tick and the tick's
   own work from 19.5 s to 8.5 s, on upstream's default topology, with the
   stored mode and every bd write path as they are. Part 3 shrinks to its
   write sites (3.4, 3.6, 3.8, the sweep's stamps) and 3.1, and part 8's two
   tasks are dropped or timed on main. It carries conditions, each to be met
   in that change: the read divergence above fixed, upstream or as a carried
   patch, since it changes two of gc's decisions; part 1's memo and the rest
   of the pack's carried series rebased onto main; the bridge run on the new
   build; and a write made beside a running supervisor read back through its
   long-lived handle. #9206's forks and `head_moved` demotions remain until
   upstream fixes them, and the city runs unreleased code until a release
   carries the lane.
2. **Move to main with the lane off.** Main's tick ran 19.5 s of its own work
   here, and Task 8.1's site is gone, with none of the lane's faults. The
   supervisor still forks 164 bd processes a tick, so part 3's read sites
   stay needed, built over main's bd path.
3. **Stay on 1.5.1+7497 and build part 3 as it stands.** No move of gc, and
   each site a small patch; the read sites trim a chain that main's lane
   removes, and they would be discarded at the first move to a release
   carrying it.
4. **Wait for an upstream release that carries the lane,** contributing the
   faults found here meanwhile, and keep part 3 waiting. The surest base, at
   an unknown date, while the live tick runs a median of 82.7 s against the
   60 s patrol.

The case for the first is option A's case, now on upstream's default path:
the lane removes the read chain at its root, with upstream's own code and
without moving the records. Its first condition, the read divergence, is
contained in one conversion function, and turning the lane on must not carry
it into the city.
