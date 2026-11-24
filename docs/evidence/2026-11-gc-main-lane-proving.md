# gc-main-lane: the proving

The proving of the main build, as
[the spec](../superpowers/specs/2026-11-22-gc-main-lane-design.md)'s "The
proving" and [the plan](../superpowers/plans/2026-11-22-gc-main-lane.md)'s
"Beside the parts: the proving" give it: fourteen checks, each with its pass
condition, in both lanes where the lane bears on it, in scratch cities on
Babbie, before stage 1 of the move. Decision 20 of the plan has one proving
serve both stages while the build is the same.

Taken on Babbie on 2026-11-24, 03:48 to 08:35Z, by the hand the Mayor charged
with the proving, working alone, at loads of 3 to 22 on 10 cores. The scratch
tree is `/var/mnt/scratch/gc-main-lane/proving/`; the raw readings, scripts,
listings and logs this record names were kept there while it ran. No `gc`,
`bd` or `dolt` command ran against the live city, with one slip, named under
[the safety contract](#the-safety-contract). Times are UTC. No store ID
appears here.

## In short

- **Twelve of the fourteen checks pass; two do not, both under load.** Reads
  agree in both lanes (2,136 ids, no difference), every scope is served
  natively, a write beside the running supervisor shows within 3.4 s and never
  reverts, the bridge publishes with every store left `proxied-server`, the
  embedded packs' change passes delivery's pin-move steps, the schema of every
  store is unchanged, and 1.5.1 takes the city back on the same stores with a
  claimed bead, an unread mail, a queued nudge and cut-off orders, delivering
  and closing each.
- **Check 4 fails in its lane-off half:** the session's hook pair passed its
  15 s bound 4 times in 284 runs on main with the lane off, all while the
  hand's own work loaded the machine (three while the scratch Dolt servers ran
  at nice 0 by the hand's slip, one while check 9's second city ran beside),
  and in none of 64 runs of a quiet rerun, nor in 312 runs with the lane
  on.
- **Check 6 fails:** the hand's thirty runs of `wake-closed` against the
  live-size event log passed, but two of the supervisor's own runs on main, one
  in each lane, failed on the wake's 20 s bound for reading the events. On main
  that read takes about twice 1.5.1's in the same city (6 to 11 s quiet,
  against 4 to 9 s), and under the hand's heavier work it reached 27.7 s. By
  the spec this goes to the liaison before any stage.
- **The lane does what the trial found.** Over the same copies, main's tick
  ran a median of 16.3 s (p95 38.2 s) with the lane off and 9.3 s (p95
  19.2 s) with it on, in scratch conditions at nice 19, not a reading.
- **The safety contract held, with one slip and one gap found.** A `gc
  version` of main's from the hand's own shell wrote a cache entry into the
  live `GC_HOME`, which nothing live reads and which was removed. Main starts
  tmux sessions in a form step 0's shim did not see; the shim was mended, and
  nothing had started that should not.

## The build and the cities

**The build.** `.#gc-unwrapped-main` at weforge-method `66547cf8` (part 3
merged, Task 3.5's patch in it): Gas City upstream main at `ffd9f6b0c`
(2026-11-23T02:49Z), with the series `load-once`, `hook`, `native-reads`,
`7835` and `spawn-storm`, built with Go 1.27.4. `gc version` reads
`1.5.2-main.20261123+load-once.hook.native-reads.7835.spawn-storm`. The way
back's build is the release line the live city runs,
`1.5.1+7497.load-once.hook`. Each ran as a copy inside its city. bd 1.3.2,
Dolt 2.6.2 and tmux 3.6a from the supervisor's own tool directory.

**Task 4.1's settings.** Its patch is not yet opened, so its settings went into
the scratch supervisor's environment directly, as the unit would give them:
`DO_NOT_TRACK=1` and `GC_DISABLE_USAGE_METRICS=1` always, and
`GC_BEADS_PROXIED_NATIVE=1` from the city's own lane file when the lane is on,
the file absent when it is off.

**City `p`**, the proving's city, built by step 0's scripts repointed to the
proving's tree (`mkcity.sh`, `guard.sh`, `guard2.sh`, `textcols.py`, `in`),
from copies of the five stores restored by `dolt backup restore` from the live
backups at 03:53 to 03:55Z, every store in `proxied-server` mode. Its own
`GC_HOME`, supervisor port (19460), Dolt ports (19461 to 19465), tmux socket
and workspace name. It ran five times: main with the lane off (04:13 to
05:42Z), main with the lane on (05:52 to 07:27Z), 1.5.1 after the way back
(07:29 to 07:59Z), and main twice more for the quiet reruns of checks 4 and 6,
with nothing else of the hand's running: lane on (08:01 to 08:10Z), then lane
off (08:11 to 08:32Z).

**City `q`**, for check 9 alone: made by `gc init --file --no-start` on the
main build, holding no copy of a store, with a 3 s patrol, its two core agents
suspended, its own socket, ports and `GC_HOME`, and no order that reaches a
remote or another store. It was stopped and removed when its counts were
taken.

## The safety contract

Step 0's checks (city-performance's plan, "The scratch cities' safety
checks") ran before each start of each city, and their output was kept in the
proving's notes; step 0's post-start checks (5 and 7) ran after three ticks of
each run. They held throughout: the supervisor's registry named only the
scratch city, the live registry never named a scratch path, every store's
remotes and backups were empty or named only the proving's hub, no copied bead
named a live path (guard2 rewrote 7,695 column matches over the five stores,
none left) and no copied session bead was open, every scratch server ran on its
own port, and no live file changed that names a scratch path.

The three adaptations, and no others:

1. **One session, made for the proving.** An agent `prover`, city-scoped, with
   a pool of exactly one; the implicit per-rig agents of its provider capped at
   0. Its provider is a script that runs no model and holds no credential: it
   records its environment, runs the hook pair as a provider runs it at each
   prompt (`gc hook run --timeout 15s --timeout-exit-code 0 -- mail check
   --inject` and the same with `nudge drain --inject`, together), reads what is
   typed into its pane, claims what its hook holds, works it and closes it, and
   marks its mail read. A model session would need the operator's credentials
   copied into the scratch tree; a scripted one tests gc's claim, mail, nudge
   and hook paths without them. Every copied session stayed closed.
2. **The bridge's hub** is a directory inside the scratch tree
   (`proving/hub/`), each store's `sync.remote` and Dolt `origin` a `git+file://`
   URL to it, and no forge push named.
3. **The variables the proving sets**: `GC_HOME` (the scratch one),
   `DO_NOT_TRACK=1`, `GC_DISABLE_USAGE_METRICS=1`, and, with the lane on,
   `GC_BEADS_PROXIED_NATIVE=1`. Every live `BEADS_*`, `GC_*` and `BD_*`
   variable was unset (`env -i`).

What the contract found, and what was put right:

- **Main starts a session past step 0's tmux shim.** Main starts a tmux session
  as `tmux start-server ; source-file <script>`, with `new-session` inside the
  script (`internal/runtime/tmux/session_env_file.go`) and each argument
  single-quoted, so step 0's shim, which refuses by its arguments, never saw
  it. Its probe (`tmux -L <socket> new-session`) still failed, but a session
  main started would have passed it. Nothing passed that should not have: every
  other agent was at a pool of 0 or suspended and the guard's providers run
  nothing. The shim now reads a sourced script as it reads its arguments,
  quotes stripped, refuses any session, window or pane but the proving's
  agent's, and logs every call; the pre-start checks probe the script form too.
  The next scratch city's guard needs the same.
- **Two orders step 0's skip list predates**, `benchmark` (whose watch reads
  the live supervisor's journal) and `github-mirrors` (which can reach GitHub),
  were enabled in the copy; check 3 of the contract skipped them.
- **The scratch stores' Dolt servers ran at nice 0** for about 25 minutes, since
  bd started them from un-niced calls during check 1; every scratch process
  was reniced to 19 at 04:27Z and the scratch wrapper now runs everything under
  `nice -n 19`.
- **The slip.** At 03:49Z, before the scratch tree existed, the hand ran the
  main build's `gc version` from its own shell, whose `GC_CITY` names the live
  city. It wrote one bundled-pack cache entry into the live `GC_HOME`: a new
  directory keyed by main's embedded content hash, labelled with the lock's
  core and bd commit. 1.5.1's own entries sit under their own content keys and
  were not touched, so nothing the live city reads changed. The hand removed
  the entry at 03:57Z. The shell carries `GC_DISABLE_USAGE_METRICS=1`, and the
  live metrics spool was not written.
- **The guard's no-op agent command ran four times** (05:01:59 to 05:02:33Z),
  outside tmux: the supervisor's provider-readiness probe
  (`internal/api/handler_provider_readiness.go` runs each provider's binary
  with `--version`), asked by check 11's capacity card. Each was killed at the
  probe's timeout; no session was made.

## The checks

| # | Check | Result |
| --- | --- | --- |
| 1 | Reads agree | pass |
| 2 | The bridge | pass |
| 3 | A write beside the supervisor | pass |
| 4 | A live session | fails, lane off: 4 hook-pair runs past the bound under load |
| 5 | `spawn-storm-detect` | pass |
| 6 | The wake orders | fails: 2 supervisor runs past the wake's event-read bound |
| 7 | The lane's verdicts | pass |
| 8 | Metrics | pass |
| 9 | The counts | pass, one risen count, its cause found |
| 10 | The embedded packs | pass, the route audit's list given |
| 11 | What the pack parses | pass |
| 12 | What main leaves behind | pass |
| 13 | The way back, rehearsed with work in flight | pass |
| 14 | The lane reaches the city's processes, and leaves them | pass |

### 1. Reads agree: pass

With no supervisor running, lane off and then lane on (the lane file the one
difference), `gc ready --json` (and with `--status in_progress`),
`gc session list --json --state all`, `gc convoy list --json
--include-synthetic` for the city and each of the four rigs, `gc order list
--json` for the city and each rig, and `gc mail inbox <recipient> --json` for
every recipient holding an open message: 25 reads, 2,136 ids, no difference
in any field (`is_blocked` nil and false the same). With the lane on, doctor's
`beads-store` and `rig:<rig>:beads` read `native reads over bd proxy` for all
five scopes.

The copies held beads at P0 to P3, wisps, closed beads with reasons, deferred
beads with a `defer_until`, 31 open messages whose sender is only in their
metadata, no-history wisps and blocked beads. The hand made with bd, in the
city store's copy, a P4 bead and a molecule root (type `molecule`, label
`workflow`) with two steps assigned and described. A message with its sender
column could not be made: neither bd 1.3.2's `create` nor gc's mail sets the
column, and no message in any copy has it; `native-reads`' conformance case
holds that case. In both lanes the P4 bead reads as 4, a P2 bead as 2 and every
ready row carries its update time. The city's `order list` failed in both lanes
at first (an override for the newly skipped `benchmark`), and passed once the
override was dropped as the guard drops a skipped order's.

### 2. The bridge: pass

`weforge-bridge --hubs <the proving's hub>`, with the supervisor running and
the lane on, and no forge push named. The scratch city lacked two things the
live city has: a hub of its own (mkcity drops the live hub's `sync` block), and
a git repository in its directory, where the bridge keeps its record of what
each push published. Each was given it inside the scratch tree, and the third
run exited 0 in 49 s with all five scopes pushed and tidied (the first full
pushes, in the run before, took 17 minutes). Afterwards every store's
`dolt_mode` was still `proxied-server` (the bridge's own mode check passed for
each), every store's remotes named only the scratch hub, and doctor still read
all five scopes `native reads over bd proxy`.

### 3. A write beside the supervisor: pass

With the lane on and doctor reading the city scope `native reads over bd
proxy` before and after, and no lane fallback logged in the window, one bd
process outside gc set a bead's title, its status (`in_progress`), a metadata
key and its priority (to 2). The supervisor's long-lived handle, read through
its API (`GET /v0/city/<city>/bead/<id>`) every 5 s, showed all four 3.4 s
later, inside one 60 s patrol, and in each of the next 57 reads (4.75 min)
never showed an old value. The other way, a write through gc's API (`POST
.../bead/<id>/update`: title, status `open`, priority 1, a metadata key) was
read back by `bd show` at the first read, 0.6 s later, and in each of the next
44 (3.7 min). A first round read the same, but one `proxied_native_head_moved`
(site `open`, the city store) was logged in its window while the hand's other
bd writes moved that store's head, so it was run again clean of it.

### 4. A live session: fails, lane off

The proving's session started on its bead's route, claimed the bead, worked it
and closed it, in both lanes. Mail sent to it reached its mail hook in both
lanes. A nudge queued while its agent was down was delivered by its nudge
drain once gc restarted it (lane off); a nudge queued while it ran was injected
13 s later (lane on, `nudge delivered via provider injection`).

The hook pair, run as a provider runs it, bounded at 15 s:

| Run | Runs | Median | p95 | Timeouts |
| --- | --- | --- | --- | --- |
| main, lane off, 04:19 to 04:27Z (scratch Dolt at nice 0, load to 22) | 12 | 9.1 s | 15.9 s | 3 |
| main, lane off, 04:27 to 05:42Z | 272 | 5.7 s | 12.9 s | 1 (15.7 s) |
| main, lane on, 05:54 to 07:27Z | 312 | 4.9 s | 9.9 s | 0 |
| 1.5.1, after the way back, 07:34 to 07:59Z | 20 | 4.6 s | 9.2 s (max) | 0 |
| main, lane off, quiet, 08:12 to 08:32Z | 64 | 4.1 s | 6.3 s | 0 |

The live city's last reading has the hook pair at a median of 2.7 s with no
timeout, at nice 0.

The second case: two in-progress molecules assigned to the session, A made
first and touched last, B made second. The step reminder its nudge drain
prints named A's step, the most recently updated (`2 in-progress molecule
beads found ...; using most recent`), lane off and lane on. A second pair made
with the lane on was first stamped by the controller within the same second,
which ties their update times, so the reminder fell to creation order, as bd's
own times give it; once the newer-made one's elder was touched again and the
supervisor's handle had it (15 s), the reminder named the elder, the most
recently updated. The reminder needs the steps to be of type `step`.

### 5. `spawn-storm-detect`: pass

With two beads carrying `metadata.recovered` in the pool (P2 and P1),
`gc order run spawn-storm-detect` exited 0 twice in each lane; its seen file
held each bead's `updated_at` exactly as `bd show` gives it (and, lane on, as
`gc ready` does); each bead was counted once; after one was touched, a third
run (lane on) counted it again under its new time. The supervisor's own runs
logged no failure in any run.

### 6. The wake orders: fails

`wake-crashed` was retired from the pack on 2026-11-20 (`Retire the crash
wake and refuse its form`), before the spec named it, so it has no runs.
`wake-closed` ran against the live event log's copy (131 to 134 MB), taken out
of the city's skip list for this check. The hand's runs: thirty execs by `gc
order run` and thirty checks (`weforge-wake closed --due --city`), ten of each
lane off, lane on, and lane on with nothing else of the hand's running, none
timing out (execs 4.5 to 40.4 s against the order's 2 m, checks 2.3 to 18.9 s
against its 30 s).

The supervisor's own runs did not all pass: it fired `wake-closed` 3 times lane
off (one completed, one cancelled by the hand's stop) and 8 times lane on
(seven completed), and one run in each lane failed with `wake: cannot read the
events after <seq>: no event arrived within 20s`, the wake's own bound on `gc
events --follow --after <seq>`. Both fell while the hand's heaviest work ran
beside the city (check 9's counts at 05:40Z; the 13-minute full doctor at
06:09Z), at nice 19.

That read, timed alone (to the first event of `gc events --follow --after
<head minus 50>`, ten times each, same city and log):

| Build and conditions | First event |
| --- | --- |
| main, lane on, beside the bridge's 17-minute push | 6.3 to 27.7 s (one over 20 s) |
| main, lane on, nothing else of the hand's, during main's start-up sweep | 6.2 to 16.7 s |
| main, lane off, nothing else of the hand's, after the sweep | 6.1 to 10.8 s |
| 1.5.1 | 3.7 to 8.9 s |

On main the read takes about twice 1.5.1's in the same city, and under load it
can pass the wake's 20 s bound, where 1.5.1 has not been seen to. The live
city's journal on 1.5.1 shows no `wake-closed` failure in the last day. By the
spec, wake orders that still time out on main go to the liaison before any
stage.

### 7. The lane's verdicts: pass

`gc doctor --json --check-timeout 0`, lane on, finished in 771 s and read
`native reads over bd proxy (gen <proxy>, writes via bd CLI)` for `beads-store`
and for `rig:<rig>:beads` of all four rigs. Doctor gave every scope's verdict.
Its three errors are the scratch tree's: no `beads.role` in the scratch home's
git config, and the close sweep and the pin needing a forge.

### 8. Metrics: pass

With `DO_NOT_TRACK=1` and `GC_DISABLE_USAGE_METRICS=1` in every scratch
process's environment, no metrics spool was written anywhere under the scratch
tree, by the supervisors (both builds), their orders, the session's hooks, the
one-shot commands or check 9's city. `.gc/usage.jsonl` is gc's local cost
sink, read by `gc costs`, not the spool. The saved preference was not set for
the scratch homes; the environment alone held it off.

### 9. The counts: pass, one risen count with its cause

Delivery's counts (`weforge-benchmark session create`, then `counts --bead
<its session> --hook --ticks 3`) in city `q`, on main lane off, main lane on
and the release line. No counts had been kept before: the benchmark session's
record calls its readings on an unpatched `gc` not kept counts. So the release
line's, taken beside main's in the same city, are the comparison, and these are
the kept counts from now on. `q`'s lock was set to the live city's core and bd
commit, which both builds serve from their own copies: 1.5.1 could not start a
city main's `gc init` made, since main pins its core and bd packs at its own
embedded commit, which 1.5.1 does not carry and would fetch from GitHub.

| Count | main, lane off | main, lane on | 1.5.1 |
| --- | --- | --- | --- |
| `bd-show` (loads) | 1 | 1 | 1 |
| `mail-check` (loads) | 1 | 1 | 1 |
| `nudge-drain` (loads) | 0 | 0 | 1 |
| `events` (loads) | 1 | 1 | 1 |
| `hook-mail-check-bd` | 4 | 4 | 3 |
| `hook-nudge-drain-bd` | 1 | 1 | 5 |
| `supervisor-bd-per-tick`, over runs | 14.7 to 18.3 | 8.7 to 21.0 | 4.0 to 23.0 |

Every fixed count was the same in every run. `hook-mail-check-bd` rose by one.
Its cause, from a logging bd first on the scratch PATH: on main the mail check
lists open messages once for each identity of the session, its id and its
alias (`bd list --assignee=<identity> --status=open --type=message`), where
1.5.1 lists every open message once (`bd list --status=open --type=message`)
and filters afterwards; both then query the open ephemeral messages. One more
bd process, each list narrowed to its recipient. The nudge drain on main skips
the in-progress molecule and wisp lists 1.5.1 makes on an empty queue. The
supervisor's bd per tick, over three 3 s patrols, did not settle in any build
(orders falling in or out of the window, at nice 19); stage 1's C0 against R1
is the measure that can tell.

### 10. The embedded packs: pass

Each build resolving the scratch city's lock into an empty scratch `GC_HOME`:
under the lock's core and bd commit (`2e643dc2`) the release line serves
content `sha256:b2d4b146c7df43ea2b7d080716cc613ade3bf208ec83d0a26f0101e8ef38b477`
and main serves
`sha256:1895e3b513dedcdacd07429dae7f50d4cf972f5d14671eb5510a7f2b07af167f`, each
under its own content-keyed cache entry, so 1.5.1's entry is never overwritten
(main also writes the same content under its own embedded commit,
`e38ce9cc`). The content changed, so delivery's pin-move steps ran on main in
the scratch city: `gc import install` (8 imports), `gc lint` (ok), and doctor's
`weforge-method:formulas-win` and `weforge-superpowers:formulas-win` (both
pass, 4 rigs). The pack's shadows (`do-work`, `publish`,
`build-from-convoy-base/prepare-review.md`) shadow gascity-packs at its own
pin, which the move leaves unchanged, and still win. For the route audit, 116
files differ between the two embedded trees: core's formulas `mol-do-work`,
`mol-scoped-work` and the polecat formulas, the pool-worker and graph-worker
prompts, the `claim-protocol` fragment, the `gc-agents`, `gc-dispatch` and
`gc-work` skills, the core orders' scripts, and the dolt pack's orders and
checks; main adds the core orders `binding-snapshot`,
`convoy-autoclose-backstop`, `notify-on-claims-resumed` and
`notify-on-claims-stalled`, and drops `wisp-compact`. A formula, step prompt,
check and worker role change, so stage 1's pin move opens the route-audit
task. Doctor's `packv2-import-state` reads the core and bd imports as pinned at
"an older gc release's canonical version; served correctly from the built-in
packs".

### 11. What the pack parses: pass

Each program run by its own command against the scratch city, in both lanes:
`weforge-benchmark ticks` read main's trace by phase (ticks, patrol, and the
orders, `runtime_inventory` and `startup` cycles apart); `weforge-capacity
card` and `card --json` parsed gc's output (all eight keys); `weforge-wake
closed` and `sweep` ran (check 6); `weforge-close sweep --dry-run` read gc's
convoys, parts and sessions and listed what it would remove (529 and 535
lines), its errors being git and forge calls on worktrees and Radicle
repositories the scratch tree does not have; `weforge-bridge` is check 2;
`weforge-pin --check` stopped at the forge for the same reason, and its own gc
calls are judged by exit status, which check 10 ran. Under the full doctor the
pack's six checks all ran and answered in their own form (both
`formulas-win` and `mayor-prompt` ok; `models-current` and `policy` warn on
the scratch home; `left-behind` and `pin-level` stop at the forge). No output
shape failed to parse.

### 12. What main leaves behind: pass

Dolt's schema of each of the five stores (every table's `CREATE`, and the
migrations table) is identical after main's three hours and again after
1.5.1's run, against the untouched restores. The one change main's beads
library made outside the issue rows is a value in each store's `config` table:
`types.custom` gains `op`. bd 1.3.2 and 1.5.1 ran with it; an extra custom type
does not change what they read. `local_metadata`'s dependency-coordination
entries changed as bd keeps them. `packs.lock` was unchanged.

What main wrote in the city's `.gc` and `GC_HOME`, listed with digests before
its first supervisor start and after its last stop, with what 1.5.1 then did:

| What main wrote | What 1.5.1 did |
| --- | --- |
| the event log (`.gc/events.jsonl`, appended), `GC_HOME/events.jsonl`, the supervisor's log | appended to each |
| the reconciler trace (new segments, `head.json`) | wrote `head.json` and its own segment; main's segments left |
| the nudge queue (`.gc/nudges/state.json`, its lock) | read a nudge main queued, delivered it, rewrote the file |
| core order state (`spawn-storm-counts.json`, the new `spawn-storm-seen.json`, jsonl-export's state and git archive, the nudge-on-route and cascade and renudge state files) | wrote the counts and the archive again; left `spawn-storm-seen.json`, which its script does not know, and the other state as main left it |
| the pack's wake state (`wake-closed.json`, `wake-sweep.json`) | wrote `wake-closed.json` again |
| the cost sink (`.gc/usage.jsonl`) | appended to it |
| session-name locks, per-session `nudge-unconfirmed.log`, the session's worktree settings, `settings.json.README`, `controller.lock` | left them |
| `GC_HOME/run/gate-tools/`, `supervisor.lock`, `supervisor.shutdown-complete`, `cities.toml.lock` | left them |
| bundled-pack cache entries keyed by main's content | served its own entry; main's left unread |

Nothing main left stopped 1.5.1 from starting, ticking, delivering or
closing (check 13).

### 13. The way back, rehearsed with work in flight: pass

In flight when main stopped at 07:27:27Z, lane on: the session held a bead it
had claimed, an unread mail sent to it, and orders mid-run (the stop cut off
`reaper` and `cross-rig-deps`; `order-tracking-sweep`, caught running,
finished 2 s before it). A nudge queued just before the stop was injected in
those 2 s, so one was queued with main's own `gc` while main was down, pending
in main's queue. The way back's procedure: the scratch pack cache replaced by
the copy set aside before main's first supervisor start, `packs.lock`'s
gascity bd and core tables restored from that copy, the lane line removed, the
release line put in place, and step 0's pre-start checks run again. 1.5.1
started on the same stores and state and ran the city 1 min 46 s later. Its
first ten ticks all completed, with no fatal exit and no order failure; 57
ticks over 27 minutes, the same. It restarted the session under its same id;
the nudge main queued was injected into the session's pane; the session read
the mail and closed the claimed bead; `cross-rig-deps` and `reaper` each ran
again and completed; `order-tracking-sweep` completed in 20 s.

### 14. The lane reaches the city's processes, and leaves them: pass

With the lane on, `GC_BEADS_PROXIED_NATIVE=1` was in the supervisor's
environment, the session's agent's, every hook the session ran in 90 s (6 of
6, read from `/proc` while they ran) and every order process caught in 240 s
(24 of 24). After the lane was turned off by the way back's procedure, it was
absent from the supervisor's environment, from all 18 order processes caught
in 180 s, from the session's agent (restarted by 1.5.1) and from all 4 hook
runs read.

## Findings beside the checks

- **`order-tracking-sweep` on main.** With the lane off, all 13 of its runs
  hit the order's 5 m timeout; with the lane on, the first did too, then 17 of
  17 completed (16 in 8 to 43 s, one in 4 min 23 s); on 1.5.1 after the way
  back it completed in 20 s. The live city's journal on 1.5.1 shows no such
  failure, and in main's quiet lane-off rerun at the end it did not fail
  either, which points to a backlog in the copied stores that cleared during
  the first hours rather than to the lane. Stage 1's reading counts every
  order's failures beside it.
- **Main's start-up.** The city took about 3 minutes to report running on main
  lane off, 2 min 17 s lane on, and 1 min 46 s on 1.5.1. Main's start-up
  completions sweep converged 407 roots in 9 min 20 s at its first start
  (writing 3,056 completion facts) and in 3 to 5 minutes afterwards, and its
  start-up watchdog logged a goroutine dump at 2 min 30 s, half of
  `start_ready_timeout`, as a diagnostic.
- **The lane's one fallback.** One `proxied_native_head_moved` (site `open`,
  the city store) in 1 h 35 min lane on, while the hand's bd writes moved that
  store's head; the stop rule's line is ten an hour.
- **A claim on main** recording the start on the session bead warns
  `conditional writes unsupported; delivering it anyway` (main's beads library
  over bd 1.3.2), and answers with the newest-created in-progress bead as the
  existing assignment.
- **A fresh `gc init` city on main pins its core and bd packs at main's own
  embedded commit**, which 1.5.1 does not carry: such a city has no way back
  to 1.5.1 without fetching from GitHub. The live city's lock pins the commit
  both builds carry.
- **gc delivers a nudge to a running session** by injecting it into its pane
  (`nudge delivered via provider injection`), 13 to 16 s after it is queued.
- **For the next scratch city:** the tmux shim must read sourced scripts, the
  benchmark and github-mirrors orders join the skip list, a city that the
  bridge publishes needs a hub and a git repository of its own, and every
  process the city starts, its stores' servers among them, runs at nice 19.

## The go or no-go

**No-go for stage 1** while checks 4 and 6 stand failed; the stage waits, and
the Mayor decides with the liaison. Every other check passed.

- **Check 4, lane off:** four hook-pair runs past the 15 s bound, all under the
  hand's own load at nice 19, none in the quiet rerun or with the lane on.
- **Check 6:** two supervisor runs of `wake-closed` past the wake's 20 s
  event read, under the same load, on a read that takes about twice 1.5.1's.
  The spec sends wake orders that still time out on main to the liaison before
  any stage.

What would settle each, for that decision: a comparison of 1.5.1 and main in a
scratch city under the same load, or stage 1's own reading, whose gates are
these two (no more hook timeouts than R0's; `wake-closed` timing out on no
run) at the live city's priority.
