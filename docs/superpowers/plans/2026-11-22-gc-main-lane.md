# gc-main-lane: implementation plan

Date: 2026-11-22. Status: planned by a hand the Mayor charged on 2026-11-22,
from the approved spec, after the source traces the spec leaves to the plan
were run ([What the plan established](#what-the-plan-established)), and revised
from its two reviews ([The review's round](#the-reviews-round)).
Outcome: built through Task 5.3. Stage 1 failed its gate, the city went back
to 1.5.1 on 2026-11-25, and Tasks 5.4 and 5.5 and Part 6 were not run
([the record](../../evidence/2026-11-gc-main-lane-readings.md)).
Slug: `gc-main-lane`.
Home: weforge-method, with one part in pentaxis93-nix-config and one part in
the city's scope.

**Spec:** `docs/superpowers/specs/2026-11-22-gc-main-lane-design.md` (weforge-method), cited as "the spec".

> **For agentic workers:** parts 1, 2, 3 and 6 are weforge-method rig parts,
> each built by the dispatched path (`superpowers-build-from-convoy` over one
> convoy each, slung by the Mayor) from the build inputs
> `gc weforge-method derive` makes from this plan. derive carries each task's
> section as its bead's brief, without its `- [ ]` lines, and names this
> plan's path in the build's requirements: a dispatched agent reads this
> plan's Global Constraints and every Decision its brief names, here, before
> it starts. Part 4 is pentaxis93-nix-config's, which is not a rig, so a hand
> carries it. Part 5 is the Mayor's, in the city's scope. [The
> proving](#beside-the-parts-the-proving) is not a derived part: a hand
> carries it under the proving phase. Steps use checkbox (`- [ ]`) syntax;
> each checkbox line is a one-line title, and its instruction follows it on
> lines of its own, so that it survives in the brief.

**Goal:** the city runs a `gc` built from upstream main with the
proxied-native lane on, every bd write path and every store's stored mode
unchanged, reversible to 1.5.1+7497.load-once at each step; it follows main by
a weekly rebase; and the move is judged by readings that can tell its two
stages apart.

**Architecture:** the pack's flake already builds the `gc` every install runs
(`nix/gascity.nix`, ADR 0034). This change adds a second build line beside
it: upstream main at one commit, with its own series (the load memo rebased,
the read-divergence fix, upstream's #7835) and its own baseline, while the
release line, 1.5.1 with #7497 and the load memo, stays as it is. One file,
`nix/gascity-line.txt`, names the line the flake exports as `gc-unwrapped`, so
the main build merges and is tested without reaching any machine, stage 1 is
a one-word change to that file, and the way back is its revert. Before stage
1, the pack's benchmark learns to name the lane in its deploy side, to tell
the tick from the orders lane's cycles, and to count the supervisor's bd reads
and writes per minute; its watch gains the spec's stop rules, each its own
episode. A hand proves the main build in a scratch city by the spec's fourteen
checks. Then the Mayor moves the live city in two stages: the line to main
with the lane off, then the lane on by one line in the supervisor's
environment file.

**Tech Stack:** Gas City at upstream main (Go 1.27.4, `CGO_ENABLED=0`, the
release's own build form in `nix/gascity.nix`; main links the beads library at
v1.3.4 and pins bd 1.3.4 in its `deps.env`, with a floor of 1.3.0, while the
city keeps bd 1.3.2, the pairing the trial ran), and Gas City v1.5.1 on the
release line as today. The patches are Go in upstream's own idiom, under
weforge-commons ADR 0014's "Programs WeForge runs but does not write". The
pack's programs are Rust (edition as `Cargo.toml` sets it) with the crate's
existing dependencies and no new one. bd 1.3.2 and Dolt 2.6.2 as
`nix/beads.nix` pins them; Nix flakes; NixOS modules in pentaxis93-nix-config;
systemd user units; Radicle 1.10.3.

## The order

The parts are slung in this order, each after the one before it has merged
and been delivered, except where a line says otherwise. Each delivery is the
Mayor's, and every deploy restarts Babbie, so each is a planned restart, gated
and announced as native-continuity's practice has it, with the liaison told
before it, and under delivery's "Readings, deploys and lane changes" once
Task 2.6 has written it.

1. **Part 1, city-performance's plan revised.** Text only; its delivery is
   the pin's move. It merges first, so that city-performance's part 3 is never
   derived from its old form.
2. **Part 2, the benchmark for the move**, slung once the Mayor has mailed that
   city-performance part 1's full reading has ended, since its convoy runs
   `nix flake check` and its deploy restarts Babbie and changes every deploy
   side. Its deploy is on 1.5.1+7497.load-once. The reading the benchmark's
   trigger then takes of the new side, on 1.5.1, is C0 (Task 5.1).
3. **Part 3, the main line**, slung once part 2 has merged. It adds the main
   build beside the release build and leaves `nix/gascity-line.txt` at
   `release`, so its merge and its deploy change no machine's `gc`; the deploy
   lets the pin move.
4. **Part 4, the unit's settings** (pentaxis93-nix-config), carried by a hand
   beside part 3. Task 4.1's patch is reviewed and held; it merges with stage
   1's deploy (Task 5.2).
5. **The proving**, a hand's, on part 3's merged main build and Task 4.1's
   settings, at the times the Mayor gives.
6. **Part 5, the move** (the Mayor's), in its tasks' order: before stage 1,
   stage 1, its reading, stage 2, its reading, the record.
7. **Part 6, after the move**, slung once Task 5.5 has judged stage 2 passed:
   the factory's wrapper sets the lane for installs, the weekly rebase's
   reminder order, and the weekly rebase begins.
8. **city-performance's part 3**, derived from its revised plan (part 1) only
   after Task 5.5 has judged stage 2 passed.

**What each delivery needs from the Mayor.**

| Work | Deploy (Babbie restarts) | Pin moves | Other needs |
| --- | --- | --- | --- |
| Part 1 | no | yes, by itself | none |
| Part 2 | yes: the pack's programs | yes, after the deploy | sling and deploy after part 1's full reading has ended |
| Part 3 | yes: `nix/` changes, though `gc` is unchanged | yes, after the deploy | none beyond the deploy |
| Part 4 | with stage 1's deploy | no | a hand charged with it |
| The proving | no | no | when its scratch cities run, outside readings; copies of the stores from the live backups |
| Part 5 | stage 1's deploy; stage 2 is a supervisor restart | at stage 1 | the live comparison, read-only, with the Mayor's leave; the saved usage preference set to disabled |
| Part 6 | yes: `nix/` changes | yes, after the deploy | the first weekly rebase's day |

## Global Constraints

Every dispatched task carries these in its brief, by reading them here.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "The proving"", means that
  passage, read there whole; the brief and the Decisions win where they are
  more exact. A brief that names "Decision <n>" means that entry of
  [Decisions this plan makes](#decisions-this-plan-makes). A brief carries
  the facts of [What the plan established](#what-the-plan-established) that it
  needs in its own words.
- **No test freezes approved text** (the operator's decision of 2026-11-19).
  No new or changed test compares prose with a stored copy or asserts a
  sentence of a help file, a record, the ledger, the ADR, a README or a mail.
  Tests of the machinery that carries text are wanted: that a result file
  carries a fact (a side, a count, a lane) where a reader finds it, that a
  record is found by its title.
- **The live city is untouched by every task.** No test, step or verification
  runs `gc`, `bd`, `dolt` or a pack program against the city on Babbie, its
  stores or its supervisor, or edits its `city.toml`, except the read-only
  measurements a Verify paragraph names and the acts a task marks as the
  Mayor's. Gas City's tests run in the routine's checkout; the pack's tests use
  the test double and temporary directories; a scratch city is used only where
  a task names one, and only after step 0's safety checks pass, as the spec's
  "Its safety contract" adapts them.
- **Nothing heavy during a reading.** Gas City's suite, a Nix build of `gc`,
  `nix flake check`, a scratch city and weforge-infra's VM tests on metal-1
  run only when no reading runs (ask the Mayor), under `nice -n 19`, started
  detached (`setsid -f nohup ... > <log> 2>&1 < /dev/null`) since a tool call
  ends after ten minutes, and read from the log's end. `free -m` first; stop
  below 2 GiB available. One Nix command at a time.
- **A patch is developed in the routine's checkout, never in its file.** Each
  patch is one commit there, in upstream's idiom, touching as little as its
  fix needs; `nix/gascity-series.sh export` writes the patch files from the
  commits. A patch file is never edited by hand.
- **Nothing private, no store IDs.** Every commit message, patch, fixture,
  result file, bead comment and mail is public: it names the change by its
  slug, `gc-main-lane`, never by a store ID, names no host path of the
  operator's home beyond what the repository already names, and holds nothing
  of the operator's own record. Raw artifacts (traces, readbacks, listings,
  logs) stay in the scratch tree; a committed record holds aggregates and
  chosen examples and passes `weforge-evidence-check` before it is committed.
- **Nothing outward.** No session files anything upstream; an upstream filing
  is drafted under `docs/upstream/` for the Mayor to post. No `gc` process a
  task starts runs without `DO_NOT_TRACK=1` and `GC_DISABLE_USAGE_METRICS=1`.
- **Every rule is given with its reason,** in the style of the text it joins,
  written with the pack's documentation skill (`weforge-method.documentation`)
  from the spec's declarations and this plan's, and nothing beyond them. No
  em-dashes in any text.
- **One reader of each signal.** The tick's durations are read only by
  `benchmark::trace`; the event log's tail only by `benchmark::events`; a
  reading's result only through `benchmark::result`; the supervisor's journal
  only by the new `benchmark::journal` (Decision 9); the deploy side only by
  `reading::deploy_side`.
- Pack tests follow `tests/benchmark_watch.rs`'s and `tests/wake.rs`'s style:
  a program runs by its binary with the test double linked as `gc`, `bd` and,
  where a task needs it, `journalctl`, answering from a fixture keyed
  `["<program>", [<args>]]`, and `/proc` is a recorded tree under a temporary
  directory. Gas City tests follow the file they join. A new or changed test is
  seen failing before its code changes.
- A decision about the pack is a record in `docs/adr/`; this change writes
  one (Task 3.2), and a test finds it by its title.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows; a patch's commit in the routine's checkout has
  an upstream-style subject (`beads: return the same Bead from native and bd reads`).
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/gc-main-lane/target`. Go runs from the
  pack's own Go (`nix shell .#gascity-go-main` for the main line).
- Each task ends with its named tests passing; a Rust task also with `cargo
  clippy --all-targets -- -D warnings` and `cargo fmt --check`; a Go task also
  with `gofmt -l` empty on the files it touched and `go vet` on their
  packages. A part's last task runs `nix flake check`, weforge-method's
  `Checks:` line.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep their
  words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before it
  alone. A part's deploy tasks carry the label `deploy`.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **A reading judges one configuration.** The side names the lane; a reading
   whose side changed between its start and its end is not judged; the
   trigger asks the side again after a supervisor restart (Task 2.2).
2. **The tick is the tick's.** Only `tick` cycles enter the tick's figures on
   a trace that names phases, a trace in an older form is read as before, and
   the orders lane is reported beside the tick with its time (Task 2.1).
3. **A stop rule is heard.** Each rule is its own episode with its own key, so
   a stop that begins while another breach holds still wakes the Mayor; a
   journal that cannot be read is a breach, never a clear (Task 2.4).
4. **Native and bd reads return the same `Bead`,** for every field, in the
   fixtures' every case (Task 3.3).
5. **A new base cannot hide an upstream regression:** each new failure of
   main's own is justified in the baseline or fails the rebase, and no entry
   of the must-pass list matches a baseline line (Task 3.1).
6. **The line file is the only switch.** Part 3's merge changes no machine's
   `gc`; stage 1 is the line file alone; the way back is its revert (Tasks
   3.2, 5.2).
7. **A scratch city cannot reach the live city:** every safety check runs
   before it starts (the proving, Task 3.5).

---

## What the plan established

Each row is a trace the spec leaves to the plan or a fact the plan rests on,
read on 2026-11-22 in weforge-method at `8d8b1483`, upstream main's source at
`9ba0ebde1` (the trial's checkout under
`/var/mnt/scratch/city-performance/proxied-native/upstream`), the live city's
trace and journal read-only, and upstream's repository through `gh`.

| # | What | Where it was read |
| --- | --- | --- |
| 1 | Every `cycle_result` record of the controller's trace, on 1.5.1 and on main, carries `fields.phase` and, for a tick, `fields.trigger`. On the live city on 1.5.1 the cycles are `tick` (trigger `patrol` or `poke`), `startup` and `shutdown`; on main they are also `orders` and `runtime_inventory`, and a tick's trigger may be `startup-poke`. In the trial's lane-on run there were 35 `orders` cycles, 33 poke ticks and 8 patrol ticks; patrol ticks came as far as 274 s apart, and poke ticks took 20 to 66 s against patrol's 28 to 75 s. `benchmark::trace` reads every `cycle_result` as a tick. | live trace; `run-b/session-reconciler-trace`; `src/benchmark/trace.rs` |
| 2 | The deploy side is `side_of(gc version's first line, pack pin)` in `src/benchmark/reading.rs`, and the trigger caches it keyed to the `gc` binary's resolved path, size and modification time and the pin (`src/benchmark/trigger.rs`, `deploy_side`). A lane change touches neither. | `reading.rs:945`, `trigger.rs:173` |
| 3 | The ledger classifies a process by its program and keeps no argument (`ledger.rs`, `classify`, `Process`); `supervisor_bd_children` counts the supervisor's direct `bd` children. It reads each supervisor's `GC_HOME` from `/proc/<pid>/environ` (`home_of`). `LedgerFigures` holds no bd count. `counts` requires `--bead` and runs the measured `gc` commands first. | `src/benchmark/ledger.rs`, `result.rs`, `counts.rs` |
| 4 | The watch's order runs every 15 minutes (`orders/benchmark.toml`); its reasons are `TickOverLine`, `TraceUnreadable`, `TraceEmpty`, `HookTimeouts`, `EventLogUnreadable` and `EventGap`; a breach is one episode held in one `Holding` and mailed under one key, which gc's dedup suppresses while that mail is open. The live tick is over its line nearly all the time. | `src/benchmark/watch.rs` |
| 5 | Babbie's supervisor writes to the journal only (`GC_SUPERVISOR_LOG_TEE=0`), so its exits and warnings are read from `journalctl --user -u gascity`. The unit is a user unit, `Restart=always`, `KillMode=process`, `restartIfChanged = false`; Babbie restarts at each deploy. A Go fatal error writes `fatal error: ...` and then the process exits with status 2. | pentaxis93-nix-config `modules/gascity.nix`; the live journal |
| 6 | Only two lane verdicts reach the log, `proxied_native_head_moved` and `proxied_native_post_open_unobserved`; every other verdict is deliberately quiet (`internal/beads/proxied_incident_log.go`). A logged line reads `<date> <time> WARN proxied_native_head_moved site=open ...`. | upstream main; the trial's `run-b/supervisor.log` |
| 7 | Both Go 1.26.10 and Go 1.27.4 set `GreenTeaGC: true` by default. | each toolchain's `src/internal/buildcfg/exp.go` |
| 8 | `beadFromNativeIssue` (`internal/beads/native_dolt_store.go:3384`) sets no `UpdatedAt` or `IsBlocked`, returns nil priority for P2 (`nativePriorityFromIssue`, `:3434`), takes `From` from `issue.Sender` alone, and does not truncate `CreatedAt`. BdStore's `toBead` (`internal/beads/bdstore.go:1251`) truncates `CreatedAt` and `UpdatedAt` to seconds, keeps `priority: 2`, and falls back to `metadata["from"]`. Neither has `Ref` or `Needs` from bd's JSON, and their `ParentID` rules give the same result. `NativeDoltStore.enrichReadyProjectionForCache` (`internal/beads/native_dolt_store_ready_projection.go:67`) fills `IsBlocked` for a caching store. Draft pull request #6693 sets `UpdatedAt` at full precision. Upstream's `internal/beads/beadstest/` holds the stores' conformance cases, `ready_parity_conformance.go` among them. | upstream main; `gh pr view 6693` |
| 9 | The trial's `spawn-storm-detect` failed 6 times in the lane-off run and 8 in the lane-on run with "gc ready --unassigned did not answer a JSON array", although the output shown begins with `[{`; on the live city on 1.5.1 it has not failed since 2026-11-21. Main's script is a rewrite of 1.5.1's: it reads `gc ready --unassigned --json`, keeps a second file of each bead's `updated_at`, and checks the output with `jq -e 'type == "array"'`. The trial's PATH held jq. | both supervisor logs; both scripts |
| 10 | Upstream's highest `vX.Y.Z` tag is `v1.5.1` (2026-10-24), but it is not an ancestor of main: `git tag --merged` on main tops out at `v1.4.2`, and `edge` is reachable. Main's `go.mod` requires `go 1.27.4`; no Go 1.28 is released. Main moved 13 commits between `9ba0ebde1` and `e3a0d1b31` (2026-11-22T00:05Z). | `gh api`; upstream's clone |
| 11 | #7835 is an open pull request, with its own tests (`TestZombieLadderLeavesTheRecoverToALongLivedOwner`, a case of `TestProxiedReopenEscalationLadder`). #9385 has no pull request. | `gh` |
| 12 | `requires_gc` is copied but never enforced, and no pack sets it; the semver comparisons in main's source are the formula compiler's capability, bd against the beads library, the import service's pack versions and the metrics code. | upstream main |
| 13 | The metrics code counts a strict semver with build metadata as a release and one with a pre-release as a canary, both official; the upload address is compiled in and the rollout is default-on. The live supervisor's environment carries neither opt-out, and the account's saved preference reads enabled. Filed in the city's scope on 2026-11-22. | `internal/productmetrics/`; `/proc/<pid>/environ` |
| 14 | A reading holds a lock file in the pack's state directory for as long as it runs (`reading.rs`, `Lock`), and the trigger starts none while the lock names a live process. A reading writes its result once, when its schedule has finished. | `src/benchmark/reading.rs`, `trigger.rs` |
| 15 | `weforge-wake` reads events with `gc events --watch --type <t> --after <seq> --timeout 5s` (`src/wake.rs:1132`), not with `--since`. | `src/wake.rs` |
| 16 | `nix/packs.nix` copies the core and bd packs from `gascity.gc.src`, so installs take their embedded packs from the same source as `gc`. The flake exports `gc-unwrapped = gascity.gc` and `gascity-go = gascity.go`, and its check compares `gc version` with `${gascity.gc.version}`. The benchmark's command line is parsed in `src/bin/benchmark.rs`. | `flake.nix`, `nix/packs.nix` |
| 17 | `tmux set-environment` changes only what tmux gives the processes it starts later; a hook is a child of the running agent, which keeps the environment it started with. gc passes its `GC_` variables into a session it starts. | tmux's manual; upstream `cmd/gc/cmd_start.go` |
| 18 | The routine's `test` compares failure lines with the baseline's non-comment lines exactly, by `comm`. | `nix/gascity-series.sh` |
| 19 | The completion sweep writes each root's convergence stamp alone, `graphStore.SetMetadata(root.ID, beadmeta.CompletionFactsConvergedMetadataKey, ...)` in `applyConvergenceStamp` (`internal/executionevent/projector.go:1180`), best-effort; BdStore's `UpdateAll(ids, UpdateOpts{Metadata: ...})` sets the same metadata on many beads in one `bd update`. | upstream main |

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief
can carry them. Each has its reason.

### The benchmark

1. **The tick is a `tick` cycle.** A `cycle_result` record counts as a tick
   when its `fields.phase` is `tick`, whatever its trigger. A record with no
   `fields.phase` counts as today, since an older trace form names none. Every
   other cycle is counted by its phase into a mix kept with its count and its
   summed and median duration, and the orders lane is reported from it. The
   patrol-only median and its count are reported beside the tick. The watch's
   line, the stall rule and the reading's tick all read it. Reason: row 1; on
   main the orders lane and the inventory write cycles of their own, which the
   spec means to exclude, while patrol ticks alone are too sparse for a p95.
   This reads the spec's "its tick is the controller's patrol cycles alone" by
   its intent; the liaison confirmed this reading as envoy on 2026-11-22.
2. **The lane is read from the supervisor.** The side becomes
   `<gc version's first line> | <pin> | lane=<on|off|unknown>`, where the lane
   is the supervisor's own `GC_BEADS_PROXIED_NATIVE` from
   `/proc/<pid>/environ`: `on` for `1`, `off` for anything else or its absence,
   and `unknown` when no supervisor of the city's `GC_HOME` is seen or its
   environment cannot be read. The trigger's cache key gains the supervisor's
   pid and start time, so that a restart asks the side again. Reason: the
   supervisor's environment is what the lane is; the ledger already reads it
   (row 3).
3. **A reading records its side twice, and can be stopped.** At its start and
   at its end; a run whose two sides differ is kept `judged: false` with the
   note "the deploy side changed during the run". A reading that receives
   SIGTERM writes what it has, `judged: false` with the note "stopped", and
   releases its lock; `weforge-benchmark reading --stop --city <c>` sends it,
   to the process the lock names. Reason: the spec's rules that a reading
   whose side changed is not judged and that an emergency does not wait
   (row 14: today a reading writes only at its end).
4. **bd processes are counted per minute, in three kinds.** The ledger keeps,
   for a `bd` process, its verb: the first word of its arguments that is not a
   flag, a value or a path, and for `dep` and `config` the second word too.
   Reads are `list`, `show`, `query`, `ready`, `search`, `count`, `stats`,
   `blocked`, `version`, `dep list`, `dep tree`, `config get` and `config
   list`; `sql` is its own kind, since it can read or write; every other verb
   is a write. A reading reports the supervisor's direct bd children per
   minute over its run, each kind, and the `show` and `query` reads apart,
   since #9206's walks are those. Reason: the live tick runs past its patrol,
   so a count per tick has no stable unit there (the spec's "The
   instrument"); the ledger's 100 ms poll misses the shortest processes, so
   each figure is a lower bound, the same for C0, R1 and R2.
5. **`counts --minutes <n>` reads `/proc` alone.** With `--minutes`, `--bead`
   is not needed and no `gc` or `bd` runs: it polls the ledger for `n`
   minutes and prints the rates of Decision 4. Reason: the spec's C0 "reads
   `/proc` only"; it is kept for a count beside a reading, since C0 itself is
   the triggered reading after part 2's deploy.
6. **A reading reports the orders' failures and the wake's timeouts.** From
   the journal over its run: each `gc: order exec <name> failed` line counted
   by the order's name, and `wake-crashed`'s and `wake-closed`'s among them
   apart. Reason: the spec's gates need them, and the journal is where the
   supervisor writes them.

### The stop rules

7. **Each stop rule is its own episode.** The watch keeps a `Holding` per
   rule beside the performance breach's, and mails each under its own key,
   `weforge.benchmark.stop.<rule>.<since>`, once at its start and once at its
   clear, so that a stop that begins while the tick is over its line still
   wakes the Mayor. Reason: row 4.
8. **The rules the watch carries.**
   - `supervisor-exits`: from the journal, each `gascity.service: Main
     process exited` with a non-zero status or a signal is one exit; a
     `fatal error:` line written by the same process before it is attached to
     that exit, not counted. A stop at two in 24 hours or three in seven days.
     A single exit is mailed under its own key as a report, not a stop. A
     watchdog's SIGTERM counts as an exit; a stop the Mayor plans is marked
     beforehand with `weforge-benchmark watch --planned-restart <minutes>`,
     which keeps exits in that window out of the count. A `fatal error: found
     pointer to free object` names #9156 in the mail.
   - `tick-stalled`: no `tick` cycle, of any trigger, in three patrol
     intervals.
   - `lane-fallbacks`: more than ten lines in the last hour whose message
     holds `proxied_native_head_moved` or `proxied_native_post_open_unobserved`
     anywhere (row 6); and the supervisor's bd reads per minute, sampled over
     one minute at each run by the ledger, above the line set in
     `assets/benchmark/figures.toml` (`lane_bd_reads_per_minute`): before R2,
     half of R1's reads per minute, which the Mayor writes there at Task 5.4;
     after R2, twice R2's, written at Task 5.5. This is the spec's "a scope
     served by bd" by the effect a scope served by bd has: reads come back
     to bd. The hourly history is kept in the watch's state.
   - `metrics-spooled`: a file under `~/.gc/product-usage/queue` or
     `inflight` modified since the watch's last run.
   - `journal-unreadable`: the journal could not be read; a breach, never a
     clear.
   Reads that differ between the lanes and a session that cannot work are seen
   by readings and people, not by the watch. Reason: the spec's table,
   watched continuously from what the city writes.
9. **The watch reads the journal, the spool and `/proc`, and makes no `gc` or
   `bd` call.** `journalctl --user -u gascity -o json --since <the last run's
   time> --no-pager`, one call a run, parsed by `src/benchmark/journal.rs`
   alone; the spool by `stat`; one minute of the ledger. Reason: the watch's
   rule that it adds none of the load the city's work measures; the ledger's
   minute is its one cost, read-only.

### The main line

10. **Two lines, one switch.** The release line stays where it is:
    `nix/gascity-series.txt`, its patches and `nix/gascity-test-baseline.txt`.
    The main line is a directory, `nix/gascity-main/`, holding `base.json`,
    `series.txt`, its patches `gascity-<name>.patch`, `test-baseline.txt` and
    `must-pass.txt`. `nix/gascity.nix` takes `line` (`"release"` or
    `"main"`) and builds that line. `nix/gascity-line.txt` holds one word,
    the line the flake exports as `gc-unwrapped`, `gascity-go` and the packs'
    source; the flake also exports `gc-unwrapped-release`,
    `gc-unwrapped-main`, `gascity-go-release` and `gascity-go-main`. The
    routine takes `--line main` (its default is the line file's). Reason:
    the main build merges, is tested and is proved without reaching any
    machine; stage 1 is one word, and the way back its revert (spec's "The
    way back"), with no rebuild of the release line from scratch.
11. **The base is four values and a time.** `nix/gascity-main/base.json`
    holds `rev`, `hash`, `commitTime` (RFC 3339, UTC), `commitDate`
    (`YYYYMMDD` of it) and `nextPatch`: the patch release after the highest
    `vX.Y.Z` tag upstream holds, by semver, whether or not it is an ancestor
    of main (row 10), so `1.5.2` while that tag is `v1.5.1`. The version is
    `${nextPatch}-main.${commitDate}+${series joined by .}`, and the ldflags
    take `rev` and `commitTime`. `nix/gascity-series.sh base <commit>` prints
    the five values for a commit, from a temporary clone, for a person to
    write into the file; it decides nothing. Reason: the weekly rebase
    changes these values and nothing else of the build.
12. **The baseline is main's, justified line by line, and matched exactly.**
    A baseline line is `<package import path> <test name>`, then optionally
    two spaces and `# <reason>`; the routine strips from `  #` to the line's
    end before comparing. `base-test <dir>` runs the suite on the checkout's
    `series-base` commit (main without the series) and prints each failure the
    baseline lacks, exiting 1 when there is one; each is investigated, and
    either entered with its reason or it fails the rebase. A must-pass entry
    is `<package import path>`, meaning every test of that package and its
    build, or `<package import path> <test name>`, meaning that test and its
    subtests. `test <dir>` fails on a failure an entry matches, whatever the
    baseline holds, and on a baseline line an entry matches. The comparison is
    a verb of its own, `judge <log>`, which reads `go test -json` output, so
    that tests feed it fixtures. The must-pass list: the packages
    `internal/config`, `internal/orders`, `internal/events`, `internal/mail`,
    `internal/hooks` and `internal/session`; and, by name, the build's subset
    in `nix/gascity.nix`, `native-reads`' and `7835`'s tests, and the
    `internal/beads` tests whose names begin `TestProxied`, `TestNative` or
    `TestZombie`. Reason: the spec's "The routine"; row 18.
13. **The main series is `load-once`, `native-reads`, `7835`,** with a
    `spawn-storm` patch after them if Task 3.5 finds the cause in Gas City's
    code. #7497 is not in it, since main carries #7497. `load-once` keeps its
    name, since it is the same patch on a new base.
14. **`native-reads` makes the native read agree with BdStore's.** It sets
    `UpdatedAt` from the issue, truncated to seconds as `toBead` does, taking
    #6693's change with credit; truncates `CreatedAt` likewise; returns P2 as
    2, which bd 1.3.2's JSON carries and BdStore returns, changing the
    upstream tests that assert the native path's nil, each named in the
    commit message; and falls back to `metadata["from"]`. Its test is a
    conformance case in `internal/beads/beadstest/`, following
    `ready_parity_conformance.go`'s route, which reads one store through both
    stores; the task reads that file first and uses its setup. The case
    compares the whole `Bead` per id over a bead at each priority from P0 to
    P4, a molecule root with steps, a wisp, a closed bead with its reason, a
    deferred bead and a message whose sender is only in its metadata.
    `IsBlocked` is compared after the caching store's enrichment, with nil and
    false treated as the same, since the conversion cannot set it alone (row
    8). A second case fails when `Bead` gains a field every fixture leaves at
    its zero value through both stores. The test file joins
    `internal/beads/BUILD.bazel` by `make bazel-sync`. Reason: row 8; the
    spec's "The source".
15. **`7835` is upstream's pull request as one commit.** Its diff is taken
    from `gh pr diff 7835 -R gastownhall/gascity`, applied in the checkout,
    and committed with the pull request's title as its subject.

### The move

16. **The lane's file.** The unit gains
    `EnvironmentFile=-%h/.config/gascity/lane.env`. The file holds
    `GC_BEADS_PROXIED_NATIVE=1` when the lane is on, and is absent or empty
    when it is off. Nix does not write it. Reason: a lane change is one line
    and a restart, with no rebuild; the leading `-` lets the unit start
    without it.
17. **Standing sessions take the lane at their next start.** A session the
    supervisor starts receives the supervisor's `GC_` variables (row 17); one
    already running keeps the environment its agent started with, and nothing
    changes that for its hooks. So after a lane change the Mayor reads each
    standing session's agent's environment from `/proc/<pid>/environ`, by the
    ledger's mapping of panes to sessions, and records which carry it.
    - After the lane goes on, R2 begins only once the Mayor's and the
      liaison's sessions have started again since the change, by their own
      fresh starts at the next seam; hands and builds take it as they start.
      R2 records each session's lane.
    - After the lane goes off for a stop, the Mayor restarts every standing
      session that carries it, at once, by native-continuity's practice,
      since mixed reads are what such a stop is about.
    Reason: row 17; the spec's "Standing sessions" asks that a lane change be
    complete before it counts.
18. **The metrics opt-out is in three places.** `DO_NOT_TRACK=1` and
    `GC_DISABLE_USAGE_METRICS=1` in the unit's `Environment` and in
    `environment.variables`, and the saved preference set to disabled by
    `gc`'s own opt-out (the Mayor's, Task 5.1). Reason: the operator's
    decision of 2026-11-22.
19. **What the way back keeps.** At Task 5.1 the Mayor runs `nix-store
    --add-root /nix/var/nix/gcroots/per-user/pentaxis93/gc-main-lane-system -r
    /nix/var/nix/profiles/system` (the current system's closure, 1.5.1's `gc`
    in it), records the generation's number, and copies aside with `cp -a`,
    under `/var/mnt/scratch/gc-main-lane/way-back/`, each pack-cache entry the
    proving's check 10 lists for the core and bd packs and the two
    `[packs."https://github.com/gastownhall/gascity/tree/main/..."]` tables of
    `packs.lock`. Reason: the spec's way back deploys the kept generation if
    the revert cannot wait, and restores those entries alone, not the WeForge
    pack's pin.
20. **One proving serves both stages while the build is the same.** The
    proving runs each check in both lanes, so a stage 2 on the build stage 1
    took needs no second proving; a new build is proved by the weekly form
    before it reaches the city. Reason: the spec's "Before each live stage"
    is about the build a stage runs.

### The upstream filings

21. **Two documents, by `docs/upstream/README.md`'s form,** are drafted with
    this plan: `docs/upstream/gascity-native-reads.md` (a comment on #9385
    now, the pull request after Task 3.3) and
    `docs/upstream/gascity-proxied-native-trial.md` (three comments, on #9206,
    #9156 and #9173). Each has had its cold review, and is entered in the
    README's table. A comment on #9156 for a heap fault the city sees, and a
    document for `spawn-storm-detect` if Task 3.5 finds an upstream cause, are
    written when they arise, in the same form.

---

## Parts, in order

### Part 1: weforge-method, city-performance's plan revised

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Task 1.1, `superpowers-build-from-convoy`,
`nix flake check` at publish's preflight, publish merging through the forge.
Text only, so its delivery is the pin's move alone. The part is done when its
merge is on `main`. A dispatched agent reads this plan's Global Constraints
first.

**Requirements**

1. city-performance's plan says, where its part 3, its part 8 and its order
   stand, what the operator decided on 2026-11-21 and what gc-main-lane does
   with them: part 3 shrinks to its Task 3.1 and its write sites, with a new
   site for the completion sweep's stamps, each rebuilt on the main series and
   derived only after gc-main-lane's stage 2 is judged; part 8 is dropped; the
   readings of gc-main-lane time what part 8 would have fixed.

#### Task 1.1: part 3 shrunk, part 8 dropped, the order revised

**Covers:** 1

**Files:**
- Modify: `docs/superpowers/plans/2026-11-21-city-performance.md`

The operator chose, on 2026-11-21, to move the city to a Gas City built from
upstream main with the proxied-native lane on, because it attacks the
bottleneck at its root with upstream's own code; on that build the tick's
reads are served natively, and main carries the fixes of part 8 (#9091 and
#6063). This task writes that into city-performance's plan, as follows.

- The status line gains one sentence naming this revision, its date and that
  decision with its reason.
- Part 3's opening says it is derived only after gc-main-lane's stage 2 is
  judged (gc-main-lane's plan, Task 5.5), on the main series
  (`nix/gascity-main/`), and that its Tasks 3.2, 3.3, 3.5 and 3.7 are
  removed, since their reads are native on main with the lane on (the
  trial's record, "What the figures say for part 3").
- Task 3.1 (the pack validation's stamp) loses its dependency on Task 8.1's
  revision of the load patch: it revises `load-once` on the main line
  directly. Tasks 3.4, 3.6 and 3.8 keep their briefs, each now patching the
  main line's checkout (`nix/gascity-series.sh checkout --line main`).
- A new task after 3.8, "the completion sweep's stamps": in
  `internal/executionevent/projector.go`, `applyConvergenceStamp` writes each
  root's `gc.completion_facts_converged` stamp alone through
  `graphStore.SetMetadata` (16 bd processes a tick in the trial). The sweep
  collects, per store, the roots it would stamp and the roots it would clear,
  and writes each set in one `UpdateAll(ids, UpdateOpts{Metadata: {key:
  value}})` where the store offers it (a type assertion, as upstream does for
  batch deletes), falling back to today's per-root write on an error. The
  invariant: each root's stamp ends as it would today; a failed batch heals
  at the next sweep as a failed single write does; no fact is emitted twice.
  Its tests: `TestConvergenceStampsAreBatchedPerStore` (a fake store records
  one `UpdateAll` for three converged roots), `TestConvergenceClearsAreBatched`,
  `TestStampBatchFallsBackOnError`, and the existing convergence tests
  unchanged. Patch `gascity-completion-stamps`.
- The removed tasks are taken out and the rest renumbered 3.1 to 3.5, in the
  order 3.1, 3.4, 3.6, 3.8 and the new task. Part 3's Requirements are
  rewritten to those five, numbered 1 to 5, with a requirement for the new
  task and the ledger's requirement last, and every `**Covers:**` line and
  every citation of a task's or requirement's number in the plan follows.
- Part 8 is replaced by one paragraph: dropped by the operator's decision of
  2026-11-21, since main carries #9091 and #6063, and gc-main-lane's readings
  time both.
- The order and the delivery table drop part 8, and say part 3 follows
  gc-main-lane's stage 2. Decision 29 gains one sentence naming the
  operator's choice of the proxied-native lane on 2026-11-21.

- [ ] **Step 1: Write the revision.**
- [ ] **Step 2: Check every citation.**
  Run `grep -n 'Task 3\.[2-9]\|Task 8\.\|part 8\|Part 8' docs/superpowers/plans/2026-11-21-city-performance.md`
  and read each line: only renumbered or revised references remain.
- [ ] **Step 3: Check the part's form.**
  Part 3 keeps derive's form (`commands/derive/help.md`): its heading
  `### Part 3: weforge-method, ...`, then its prose, `**Requirements**` and
  its numbered requirements, and `#### Task 3.<m>: ...` numbered from 3.1,
  each with `**Covers:**` and a `Verify:` paragraph.

Verify: Step 2's grep shows no stale reference; part 3 keeps derive's form;
`nix flake check` passes.

### Part 2: weforge-method, the benchmark for the move

Repository weforge-method, rig `weforge-method`. Built by the dispatched
path: one convoy over Tasks 2.1 to 2.6 in order, slung once the Mayor has
mailed that city-performance part 1's full reading has ended. It changes the
pack's Rust alone, so its delivery is a deploy of the pack's programs before
the pin moves, on 1.5.1+7497.load-once. The part is done when its merge is on
`main` with each task's tests. A dispatched agent reads this plan's Global
Constraints and Decisions 1 to 9 first.

**Requirements**

1. The tick's figures, in the watch and in a reading, are the `tick` cycles
   on a trace that names phases, and every cycle on one that does not; a
   reading reports the other phases' cycles with their time, and the
   patrol-only figure, beside them; a command prints the tick's figures over
   a named span.
2. The deploy side names the lane the supervisor runs; the trigger asks the
   side again after a supervisor restart; a reading whose side changed during
   its run is not judged; a reading can be stopped and keeps what it had.
3. A reading reports the supervisor's bd processes per minute by kind; a
   command reports the same over a span from `/proc` alone.
4. A reading reports the orders' failures by name and the wake orders'
   timeouts.
5. The watch carries the spec's stop rules that the city's own records show,
   each its own episode, with an unreadable journal a breach.
6. The reading's and the watch's help, and delivery, say what changed, and
   delivery holds the rule that keeps readings, deploys and lane changes
   apart.

#### Task 2.1: the tick's cycles

**Covers:** 1

**Files:**
- Modify: `src/benchmark/trace.rs`, `src/benchmark/reading.rs`,
  `src/benchmark/result.rs`, `src/bin/benchmark.rs` (the `ticks` subcommand)
- Test: `tests/benchmark_watch.rs`, `tests/benchmark_reading.rs`,
  `tests/benchmark_ticks.rs` (new)

Decision 1. The controller's trace writes a `cycle_result` record for every
cycle, with `fields.phase` (`tick`, `orders`, `runtime_inventory`, `startup`,
`shutdown`) and, for a tick, `fields.trigger` (`patrol`, `poke`,
`startup-poke`); 1.5.1's trace writes the same fields. `trace::cycles_between`
returns `Cycles { tick: Vec<f64>, patrol: Vec<f64>, mix: BTreeMap<String,
Phase> }`, where `Phase { count, seconds, durations }` is kept per phase other
than `tick`; `trace::cycles` keeps its signature for the watch and returns
`tick`. The reading's result gains `tick_patrol_median`, `tick_patrol_count`
and `cycle_mix` (each phase's count, summed seconds and median) beside its
tick figures. `weforge-benchmark ticks --city <c> --from <rfc3339> --to
<rfc3339>` prints `tick <n> median <s> p95 <s>`, `patrol <n> median <s>` and
one `phase <name> <n> <summed s> <median s>` line each, sorted, and exits 1 on
an unreadable trace.

- [ ] **Step 1: Write the failing tests.**
  `a_trace_that_names_phases_counts_tick_cycles_alone` (a fixture with
  `tick/patrol`, `tick/poke`, `orders` and `startup` cycles: both tick kinds
  in the figures, the rest in the mix with their seconds),
  `a_trace_without_phases_counts_every_cycle`,
  `the_patrol_figure_is_reported_beside_the_tick`,
  `the_watch_judges_the_tick_p95`,
  `ticks_prints_the_tick_patrol_and_phases`,
  `ticks_refuses_an_unreadable_trace`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**
  `cargo test --test benchmark_watch --test benchmark_reading --test benchmark_ticks`.
- [ ] **Step 5: Commit.**

Verify: the named tests pass; `weforge-benchmark ticks` on a copy of the
trial's trace (`/var/mnt/scratch/city-performance/proxied-native/run-b/session-reconciler-trace`)
in a temporary city prints 42 tick cycles and an `orders` phase of 35 over
the run's window.

#### Task 2.2: the lane in the side, and a reading that can be stopped

**Covers:** 2

**Files:**
- Modify: `src/benchmark/ledger.rs` (read one variable of a process's
  environment), `src/benchmark/reading.rs` (`deploy_side`, `side_of`,
  `start_context`, the run's end, SIGTERM), `src/benchmark/result.rs`
  (`Context`), `src/benchmark/trigger.rs` (the cache key),
  `src/bin/benchmark.rs` (`reading --stop`)
- Test: `tests/benchmark_reading.rs`, `tests/benchmark_trigger.rs`

Decisions 2 and 3. `Context` gains `lane: String` and `deploy_side_end:
Option<String>`. `reading::deploy_side(env, city, root)` finds the supervisor
of the city's `GC_HOME` under the `/proc` root and reads its
`GC_BEADS_PROXIED_NATIVE`. The trigger's `key` adds the supervisor's pid and
start time from the same root. A run whose end side differs from its start is
kept `judged: false` with the note of Decision 3. A reading installs a SIGTERM
handler that ends its schedule, writes its result `judged: false` with the
note "stopped", and releases its lock; `reading --stop` reads the lock's pid
and sends SIGTERM, and exits 0 when no reading runs.

- [ ] **Step 1: Write the failing tests.**
  `the_side_names_the_lane_on`, `the_side_names_the_lane_off_when_unset`,
  `the_side_is_unknown_without_a_supervisor`,
  `a_restarted_supervisor_makes_the_trigger_ask_again` (same binary and pin,
  a new supervisor start time: the side is asked again, and a new side has no
  judged reading, so one is started),
  `a_side_changed_during_a_run_is_not_judged`,
  `a_stopped_reading_keeps_its_result_not_judged`,
  `stop_without_a_reading_does_nothing`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**
  `cargo test --test benchmark_reading --test benchmark_trigger`.
- [ ] **Step 5: Commit.**

Verify: the named tests pass; an old result file without `lane` still reads
(`serde(default)`), and its side, which lacks `lane=`, matches no new side.

#### Task 2.3: bd per minute, by kind

**Covers:** 3

**Files:**
- Modify: `src/benchmark/ledger.rs` (`classify`, `Process`, a count by kind),
  `src/benchmark/result.rs` (`LedgerFigures`), `src/benchmark/reading.rs`,
  `src/benchmark/counts.rs` (`--minutes`), `src/bin/benchmark.rs`
- Test: `tests/benchmark_ledger.rs`, `tests/benchmark_counts.rs`

Decisions 4 and 5. `Process` gains `verb: Option<String>` for a `bd`.
`Ledger::supervisor_bd_by_kind(home) -> BdKinds { reads, writes, sql,
show_query }` counts the supervisor's direct `bd` children. `LedgerFigures`
gains the four rates per minute over the ledger's span. `weforge-benchmark
counts --city <c> --minutes <n>` needs no `--bead`, runs no `gc` or `bd`,
polls for `n` minutes and prints `supervisor-bd-<kind>-per-minute <x>` for
each kind, refusing as `--ticks` does when the supervisor's environment cannot
be read.

- [ ] **Step 1: Write the failing tests.**
  `a_bd_verb_is_its_first_word`, `dep_list_is_a_read_and_dep_add_a_write`,
  `sql_is_its_own_kind`,
  `the_supervisors_bd_children_are_counted_by_kind` (a recorded tree with a
  `bd list`, a `bd show`, a `bd update`, a `bd close` and a `bd sql` under the
  supervisor, and a `bd list` under a session: two reads, two writes, one
  sql), `a_reading_reports_bd_per_minute`,
  `counts_minutes_needs_no_bead_and_calls_nothing` (the double logs no call),
  `counts_minutes_prints_each_rate`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**
  `cargo test --test benchmark_ledger --test benchmark_counts --test benchmark_reading`.
- [ ] **Step 5: Commit.**

Verify: the named tests pass.

#### Task 2.4: the journal, and the watch's stop rules

**Covers:** 4, 5

**Files:**
- Create: `src/benchmark/journal.rs`
- Modify: `src/benchmark/watch.rs` (a `Holding` per rule, the rules, the
  state's history), `src/benchmark/reading.rs` (the orders' failures),
  `src/benchmark/result.rs`, `src/bin/benchmark.rs`
  (`watch --planned-restart`), `assets/benchmark/figures.toml`
  (`lane_bd_reads_per_minute`, unset)
- Test: `tests/benchmark_journal.rs` (new), `tests/benchmark_watch.rs`,
  `tests/benchmark_reading.rs`

Decisions 6 to 9. Babbie's supervisor writes only to the journal, as the
user unit `gascity.service`; a Go fatal error writes `fatal error: ...` and
then exits with status 2; the lane logs only `proxied_native_head_moved` and
`proxied_native_post_open_unobserved`, inside a line such as `2026/11/21
16:11:44 WARN proxied_native_head_moved site=open ...`; a failed order logs
`gc: order exec <name> failed: ...`. `journal::read(env, since) ->
Result<Journal, String>` runs `journalctl --user -u gascity -o json --since
<since> --no-pager` and returns `exits: Vec<Exit { at, status, fatal:
Option<String> }>`, `fallbacks: Vec<Utc>` and `order_failures: Vec<(Utc,
String)>`. The watch keeps a `Holding` per rule and the history its rules
need (exits over seven days, fallbacks over an hour, planned windows), mails
each rule under its own key, and treats a journal error as
`journal-unreadable`. The reading reports `order_failures` by name over its
run, with the wake orders' apart.

- [ ] **Step 1: Write the failing tests.**
  In `tests/benchmark_journal.rs`: `an_exit_with_a_status_is_counted`,
  `a_clean_stop_is_not_an_exit`, `a_fatal_exit_counts_once` (the line and
  the exit are one exit, with the text attached),
  `a_fallback_token_is_found_inside_the_message`,
  `an_order_failure_is_read_by_name`. In `tests/benchmark_watch.rs`:
  `one_exit_is_reported_not_stopped`, `two_exits_in_a_day_stop`,
  `three_exits_in_a_week_stop_across_runs`,
  `a_planned_restart_is_not_counted`,
  `a_stop_rule_wakes_while_the_tick_breach_holds`,
  `no_tick_in_three_intervals_stops`, `poke_ticks_keep_the_tick_alive`,
  `ten_fallbacks_do_not_stop_and_eleven_do`,
  `bd_reads_over_the_line_stop`, `an_unset_line_is_not_judged`,
  `a_file_in_the_spool_stops`, `an_unreadable_journal_is_a_breach`,
  `a_heap_fault_names_9156_in_the_mail`. In `tests/benchmark_reading.rs`:
  `a_reading_reports_order_failures_by_name`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**
  `cargo test --test benchmark_journal --test benchmark_watch --test benchmark_reading`.
- [ ] **Step 5: Commit.**

Verify: the named tests pass; the existing watch tests pass unchanged.

#### Task 2.5: the texts

**Covers:** 6

**Files:**
- Modify: `commands/reading/help.md`, the help of `weforge-benchmark watch`,
  `ticks` and `counts` where `src/bin/benchmark.rs` keeps them

The reading's help says what the side is made of, that a side changed during
a run is not judged, `--stop`, the tick's cycles and the mix, the patrol
figure, the bd rates by kind and the orders' failures. The watch's help lists
its rules, `--planned-restart`, and `lane_bd_reads_per_minute`. The help of
`ticks` and `counts --minutes` is written beside the others.

- [ ] **Step 1: Write the texts.**

Verify: every new subcommand and flag has its help.

#### Task 2.6: delivery's rule

**Covers:** 6

**Files:**
- Modify: `docs/delivery.md`

`docs/delivery.md` gains a section, "Readings, deploys and lane changes",
from the spec's "Keeping readings, deploys and lane changes apart":
before a deploy or a lane change the Mayor suspends the benchmark's order,
runs `weforge-benchmark watch --planned-restart <minutes>`, and confirms that
no reading holds the lock (over ssh where the deploy runs from Oreb or Mani);
the order is resumed once the supervisor is up, its start-up completion sweep
has ended and `gc weforge-method pin --check` prints `level:`; a stop rule's
action stops a running reading with `weforge-benchmark reading --stop`, and
the reading is kept as not judged; the heavy work of a rebase (the suite, the
build, a scratch city) and weforge-infra's VM tests on metal-1 never run while
a reading runs; and the Mayor chooses a rebase's day so that its deploy does
not fall on the week's other readings.

- [ ] **Step 1: Write the section.**
- [ ] **Step 2: Run `nix flake check`.**
  Started detached and read from its log.

Verify: `nix flake check` passes.

### Part 3: weforge-method, the main line

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 3.1 to 3.6 in order, slung once part 2 has merged, at a
time the Mayor gives, since its suite and builds load the machine. It merges
through the forge as usual. It leaves `nix/gascity-line.txt` at `release`, so
its delivery changes no machine's `gc`: the deploy lets the pin move. The
part is done when its merge is on `main` with every task's tests. A
dispatched agent reads this plan's Global Constraints and Decisions 10 to 15
first.

**Requirements**

1. The routine can record main's own failures at a new base, compares failure
   lines with the baseline by one exact rule, and fails a run on any failure a
   must-pass entry matches.
2. A second build line, upstream main at one commit, beside the release line;
   one file names the line the flake exports as `gc-unwrapped`, at `release`;
   the main line's version is a pre-release of the next patch; its baseline
   is main's, each line with its reason; the ADR and the ledger say so.
3. The native read returns the same `Bead` as BdStore's for every field, held
   by a conformance case over fixtures of every case, and prepared for
   upstream.
4. Upstream's #7835 is carried as one patch on the main line with its own
   tests in the build's subset.
5. `spawn-storm-detect` runs clean on the main build in both lanes, its cause
   found and fixed where it lives.
6. The weekly rebase's procedure is written in delivery.

#### Task 3.1: the routine for a new base

**Covers:** 1

**Files:**
- Modify: `nix/gascity-series.sh` (`--line`, `base`, `base-test`, `judge`, the
  must-pass rule in `test`)
- Create: `tests/fixtures/gascity-series/` (`go test -json` logs for
  `judge`)
- Test: `tests/pack.rs`

Decisions 10 to 12. Today `test` compares failing tests' lines with the
baseline's non-comment lines exactly, by `comm`, and knows no must-pass list.
`--line main` makes the routine read `nix/gascity-main/` and build
`.#gc-unwrapped-main`'s source; without it, the line is `nix/gascity-line.txt`'s.
`base <commit>` clones upstream into a temporary directory, prints `rev`, the
NAR `hash` (from `nix flake prefetch github:gastownhall/gascity/<commit>
--json`), `commitTime`, `commitDate` and `nextPatch` (the patch after the
highest `vX.Y.Z` tag by semver), and removes the clone. `judge <log>` reads a
`go test -json` log and applies Decision 12's rules, printing each failure the
baseline lacks and each must-pass violation, exiting 1 on either. `base-test
<dir>` runs the suite on `series-base` in a worktree beside `<dir>` and judges
it with no must-pass rule. `test <dir>` runs the suite and judges it with the
rule.

- [ ] **Step 1: Write the failing tests.**
  `judge_passes_a_log_whose_failures_are_all_in_the_baseline`,
  `judge_strips_a_reason_before_comparing`,
  `judge_fails_a_failure_the_baseline_lacks`,
  `judge_fails_a_must_pass_test_that_failed_though_in_the_baseline`,
  `judge_fails_a_must_pass_package_that_did_not_build`,
  `judge_matches_a_subtest_to_its_test_entry`,
  `judge_fails_a_baseline_line_a_must_pass_entry_matches`,
  `the_routine_knows_line_base_base_test_and_judge` (its usage names each).
  Each runs `nix/gascity-series.sh judge` on a fixture log with fixture lists.
- [ ] **Step 2: Run them and see them fail.**
  `cargo test --test pack`.
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**
  `cargo test --test pack`.
- [ ] **Step 5: Commit.**

Verify: `cargo test --test pack` passes; `nix/gascity-series.sh base
e3a0d1b31` prints the five values, `nextPatch` `1.5.2` (it reads upstream and
writes nothing here).

#### Task 3.2: the main line

**Covers:** 2

**Files:**
- Create: `nix/gascity-line.txt` (`release`), `nix/gascity-main/base.json`,
  `nix/gascity-main/series.txt`, `nix/gascity-main/gascity-load-once.patch`
  (by export), `nix/gascity-main/test-baseline.txt`,
  `nix/gascity-main/must-pass.txt`,
  `docs/adr/<next>-the-pack-builds-gas-city-from-upstream-main-rebased-weekly.md`
- Modify: `nix/gascity.nix` (the `line` argument), `flake.nix` (the line
  file, the new outputs, the packs' source, the version check),
  `docs/upstream/departures.md`
- Test: `tests/pack.rs`

Decisions 10, 11 and 13. The base is the newest main commit on the day the
task runs (`base` prints its values). `nix/gascity.nix`, for `line = "main"`,
reads `nix/gascity-main/base.json` and `series.txt`, fetches by `rev` and
`hash`, takes Go 1.27.4 by URL and SHA-256 from go.dev as it takes 1.26.10
today, computes the version of Decision 11, and sets the ldflags'
`main.commit` and `main.date` from `rev` and `commitTime`; for `line =
"release"` it builds exactly as today. Its header says there are two lines
and why. `vendorHash` for the main line is set from the build's own mismatch
message. The main line's test subset is the release line's, checked against
main's tests by name, with a renamed test renamed. `flake.nix` reads
`nix/gascity-line.txt` for `gc-unwrapped`, `gascity-go` and the packs' source
(`nix/packs.nix`'s `gascitySource`), and exports both lines by name; its
version check reads the selected line's version. The must-pass list is
Decision 12's. The baseline is recorded at the new base by `base-test`, each
line with its reason. The ADR amends ADR 0034 as the spec's "The records"
says, names the two lines and the switch, records that main raises the beads
library to v1.3.4 and its own bd pin to 1.3.4 while the city keeps bd 1.3.2,
as the trial ran it, and records this rebase's cost (the conflicts met, the
patches reworked, the hours) as the fork question's first measure. The
ledger gains a row for the main line itself, as the spec's "The records"
gives it; #7497's row stays while the release line carries it, with a
sentence that the main line does not need it.

- [ ] **Step 1: Write the failing tests.**
  `the_line_file_names_release_or_main`,
  `the_base_file_names_a_rev_a_hash_a_time_a_date_and_a_patch`,
  `the_main_series_names_each_patch_file_once`,
  `the_main_series_does_not_name_7497`,
  `each_main_baseline_line_has_a_reason`,
  `the_adr_on_main_is_found_by_its_title`.
- [ ] **Step 2: Run them and see them fail.**
  `cargo test --test pack`.
- [ ] **Step 3: Write the line file, the base file and the build's changes.**
- [ ] **Step 4: Rebase `load-once` onto the new base.**
  Run `nix/gascity-series.sh checkout --line main /var/mnt/scratch/gc-main-lane/series`
  with `series.txt` naming `load-once` and the release line's patch copied in
  as `nix/gascity-main/gascity-load-once.patch`. Where `git am` stops on a
  conflict, resolve it in the checkout, keep the patch's intent and its
  tests, run `git am --continue`, and export with `--line main`.
- [ ] **Step 5: Record main's baseline.**
  Run `nix/gascity-series.sh base-test --line main /var/mnt/scratch/gc-main-lane/series`
  detached; investigate each failure it prints; write each line with its
  reason.
- [ ] **Step 6: Run the routine's test on the main line.**
  `nix/gascity-series.sh test --line main /var/mnt/scratch/gc-main-lane/series`,
  detached.
- [ ] **Step 7: Write the ADR and the ledger's row.**
- [ ] **Step 8: Run the tests and see them pass.**
  `cargo test --test pack`.

Verify: `cargo test --test pack` passes; `nix build .#gc-unwrapped-main`
builds and its `gc version` prints `1.5.2-main.<date>+load-once`; `nix build
.#gc-unwrapped` is byte-identical to before the task; the routine's test on
the main line passes on a fresh checkout; an export after a checkout changes
no file.

#### Task 3.3: `native-reads`

**Covers:** 3

**Files:**
- Modify (in the main line's checkout): `internal/beads/native_dolt_store.go`
  (`beadFromNativeIssue`, `nativePriorityFromIssue`), the upstream tests that
  assert the native path's nil P2, `internal/beads/BUILD.bazel` (by
  `make bazel-sync`)
- Test (in the main line's checkout): a new conformance case in
  `internal/beads/beadstest/` and its test file
- Modify: `nix/gascity-main/series.txt`,
  `nix/gascity-main/gascity-native-reads.patch` (by export),
  `nix/gascity.nix` (the main line's subset),
  `nix/gascity-main/must-pass.txt`, `docs/upstream/departures.md`,
  `docs/upstream/gascity-native-reads.md`, `docs/upstream/README.md`

Decision 14. The native conversion, `beadFromNativeIssue`, sets no
`UpdatedAt` or `IsBlocked`, reads P2 as nil, takes the sender from its column
alone, and keeps `CreatedAt` unrounded; BdStore's `toBead` rounds both times
to seconds, keeps P2, and falls back to `metadata["from"]`; upstream's draft
#6693 sets `UpdatedAt`; `enrichReadyProjectionForCache` fills `IsBlocked` for
a caching store. The patch's subject is `beads: return the same Bead from
native and bd reads (#9385)`, and its message credits #6693. The upstream
document's section 2 is completed with the reproduction (the case failing on
the base), the patch, and the pull request's text, and put to a cold review by
a session that wrote none of it; the review's result sets its state in the
README's table. The ledger's row: `native-reads`, the pack, the reason, and
retired by upstream's fix of #9385.

- [ ] **Step 1: Read `ready_parity_conformance.go` and its test, and write the failing case.**
  The case reads one store through both stores and compares the whole `Bead`
  per id, as Decision 14 says, and a second case fails on a field every
  fixture leaves zero.
- [ ] **Step 2: Run them and see them fail.**
  `go test ./internal/beads/... -run <the cases' names>`.
- [ ] **Step 3: Write the fix.**
- [ ] **Step 4: Run them, and `./internal/beads/...` whole, and see them pass.**
- [ ] **Step 5: Commit, export, and add the cases to the subset and the must-pass list.**
  Run `make bazel-sync` before the commit.
- [ ] **Step 6: Complete the upstream document and put it to its cold review.**
- [ ] **Step 7: Write the ledger's row.**

Verify: the cases pass; the routine's test on the main line passes; `nix build
.#gc-unwrapped-main` builds with the new subset.

#### Task 3.4: `7835`

**Covers:** 4

**Files:**
- Modify (in the main line's checkout): the files #7835's diff changes
- Modify: `nix/gascity-main/series.txt`,
  `nix/gascity-main/gascity-7835.patch` (by export), `nix/gascity.nix` (the
  main line's subset), `nix/gascity-main/must-pass.txt`,
  `docs/upstream/departures.md`

Decision 15. #7835 makes only a long-lived open spend the admission ladder's
recover rung, a `bd dolt stop`, so that a one-shot command on a zombie proxy
cannot stop its server (#9173); its tests are
`TestZombieLadderLeavesTheRecoverToALongLivedOwner` and a case of
`TestProxiedReopenEscalationLadder`. Where its diff does not apply to the
base, the task resolves it in the checkout, keeping its tests, and names the
resolution in the commit message. The ledger's row: `7835`, the pack, the
reason, retired by #7835's merge.

- [ ] **Step 1: Apply #7835's diff in the checkout and commit it.**
- [ ] **Step 2: Run its tests and `./internal/beads/...`, and see them pass.**
  Also the `cmd/gc` tests its diff names.
- [ ] **Step 3: Export, and add its tests to the subset and the must-pass list.**
- [ ] **Step 4: Write the ledger's row.**

Verify: #7835's named tests pass in the checkout and in the main line's
subset; the routine's test on the main line passes.

#### Task 3.5: `spawn-storm-detect` on main

**Covers:** 5

**Files:**
- Where the cause is in Gas City's code: the embedded core pack's
  `assets/scripts/spawn-storm-detect.sh` or the command it reads, in the main
  line's checkout; `nix/gascity-main/series.txt`,
  `nix/gascity-main/gascity-spawn-storm.patch` (by export),
  `docs/upstream/departures.md`, a new `docs/upstream/gascity-spawn-storm.md`
- Where it is the city's: none here; the cause and the fix are recorded for
  the Mayor, since the city's files are not this repository's

In the trial, on main in both lanes, the order failed with "gc ready
--unassigned did not answer a JSON array", though the output began with
`[{`; on 1.5.1 the live city's order has not failed. Main's script is a
rewrite of 1.5.1's: it reads `gc ready --unassigned --json`, keeps a second
file of each bead's `updated_at`, and checks the output with `jq -e 'type ==
"array"'`. In a scratch city made with `gc init` on `.#gc-unwrapped-main`,
holding no copy of a store, with its own `GC_HOME`, supervisor and ports,
after step 0's safety checks: create beads at P2 and at other priorities, one
with `metadata.recovered`, run `gc ready --unassigned --json` lane on and lane
off, and run the order's script as the supervisor runs it, with the order's
environment (`gc order show spawn-storm-detect`). The cause is the first
difference that explains the message: the output's form, its size, its
encoding, an environment the order's PATH lacks, or the script's check. The
fix lives where the cause is.

- [ ] **Step 1: Make the scratch city and run the safety checks.**
- [ ] **Step 2: Reproduce the rejection.**
- [ ] **Step 3: Find the cause and write the fix where it lives.**
  With a test in the file it joins where the fix is Gas City's.
- [ ] **Step 4: Show the order runs clean in both lanes.**
  Its seen file holds the beads' real `updated_at` values with the lane on.
- [ ] **Step 5: Commit, export where it is a patch, and write the ledger's row and the upstream document.**
- [ ] **Step 6: Remove the scratch city.**

Verify: the order exits 0 twice in each lane in the scratch city; its seen
file's times match `bd show --json`'s `updated_at` for each bead; the
routine's test passes where a patch was added.

#### Task 3.6: the weekly rebase's procedure

**Covers:** 6

**Files:**
- Modify: `docs/delivery.md`

`docs/delivery.md`'s section on a Gas City bump gains "The weekly rebase", as
the spec's "The weekly rebase" gives it:

- once a week, after the move's stage 2 has its judged reading, on the day the
  Mayor chooses;
- `base` for the newest main commit, the base file written, `checkout --line
  main`, conflicts resolved in the checkout, `base-test` and each new failure
  justified or the week refused, `test`, the build;
- the proving's weekly form (checks 1, 3, 8 to 13, and the others where the
  week's diff touches what they test);
- the delivery, under "Readings, deploys and lane changes";
- the week's reading judged twice: against the previous side by the
  1.2-times rule for every timed measure, and against R2 by the same rule,
  with each bd rate at most 1.2 times R2's; a week that fails either is
  turned back by the revert of `nix/gascity-main/` to the week before,
  delivered the same way;
- a week is refused, and goes to the operator through the liaison, when it
  raises `deps.env`'s bd floor or the beads library's version in `go.mod`,
  or when the proving finds a schema change; a week that changes only the Go
  version is delivered as usual unless its proving finds that it changes what
  the way back reads;
- a refused week is recorded on a bead labelled `gc-main-lane`, and an
  upstream fault goes to the Mayor's filing; two refused in a row go to the
  liaison;
- each week's bead records its cost; three conflicting rebases in a row go to
  the operator through the liaison with the costs.

- [ ] **Step 1: Write the section.**
- [ ] **Step 2: Run `nix flake check`.**
  Started detached and read from its log.

Verify: `nix flake check` passes.

### Part 4: pentaxis93-nix-config, the unit's settings

pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`, public, default
branch `main`. Not a rig: the Mayor charges a hand with this part by the
planning moment's form, the hand working alone in a worktree of that
repository, beside part 3. Task 4.1's patch is opened, reviewed and held; it
merges and is delivered with stage 1's deploy (Task 5.2), so that the lane's
file and the main build reach Babbie together. The part is done when Task 5.2
has delivered it.

**Requirements**

1. The supervisor's unit reads an optional environment file for the lane.
2. The metrics opt-out is in the unit's environment and the machine's.
3. The weforge-method input takes stage 1's commit.

#### Task 4.1: the lane's file and the metrics opt-out

**Covers:** 1, 2

**Files:**
- Modify: `modules/gascity.nix`

Decisions 16 and 18. `serviceConfig.EnvironmentFile =
"-%h/.config/gascity/lane.env"`, with a comment that says what the file
holds, that it is absent with the lane off, and that the lane is changed by
the file and a restart, never by a deploy. `serviceConfig.Environment` gains
`DO_NOT_TRACK=1` and `GC_DISABLE_USAGE_METRICS=1`, and `environment.variables`
the same, each with the operator's decision of 2026-11-22 as its reason.
Where the city-scope fix for the metrics opt-out already merged these, the
task keeps theirs and adds only the file.

- [ ] **Step 1: Write the module's change.**
- [ ] **Step 2: Run the repository's checks.**

Verify: the repository's checks pass, and Babbie's built system's
`gascity.service` user unit holds the `EnvironmentFile` and both variables.

#### Task 4.2: the input at stage 1

**Covers:** 3

**Files:**
- Modify: `flake.nix`, `flake.lock`

At Task 5.2, the `weforge-method` input's `rev` is set to the commit that
sets `nix/gascity-line.txt` to `main`, and the lock updated, as delivery's
step 1 has it; Task 4.1's patch is rebased onto it.

- [ ] **Step 1: Set the input and update the lock.**
- [ ] **Step 2: Run the repository's checks.**

Verify: the repository's checks pass, and the built system's `gc version`
equals `nix build <weforge-method at that commit>#gc-unwrapped`'s.

## Beside the parts: the proving

Carried by a hand the Mayor charges, working alone in weforge-method, in
scratch cities under `/var/mnt/scratch/gc-main-lane/proving/`, at the times
the Mayor gives, so that no scratch city loads the machine during a reading.
It runs on `.#gc-unwrapped-main` at part 3's merge (and Task 3.5's patch where
one was added), with Task 4.1's settings as the scratch supervisor's
environment. Its outcome is a record merged to weforge-method,
`docs/evidence/2026-11-gc-main-lane-proving.md`, with each check's result,
and the go or no-go for stage 1 mailed to the Mayor.

**Its safety contract** is the spec's: step 0's scripts and checks
(`/var/mnt/scratch/city-performance/proxied-native/bin/`), adapted in the
spec's three ways and no others, each check's output kept in the hand's
notes before its city starts.

**Its checks** are the spec's fourteen, each run with the pass condition the
spec gives it, and each in both lanes where the lane bears on it (Decision
20). The plan fixes what the spec leaves to it:

- Check 1 runs on copies holding every case of Decision 14's fixtures: the
  hand finds a bead of each case in the copies, and where a case has none,
  creates one in the copy with `bd` and says so. `IsBlocked` is compared with
  nil and false as the same.
- Check 2's hub is `/var/mnt/scratch/gc-main-lane/proving/hub`, a bare
  directory each scratch store's remote names by a `file://` URL.
- Check 3's bead is one the hand creates in the city store's copy for the
  check; the scope's verdict is read as check 7 reads it.
- Check 6's event log is the live log's size, made by copying the live
  `events.jsonl` into the scratch tree with `cp --reflink=auto`; it stays
  there and is removed with the city.
- Check 7 reads every scope's verdict from `gc doctor`, given as long as it
  takes in the scratch city; if doctor cannot give it, the proving stops and
  the Mayor takes it to the liaison.
- Check 11 runs each named program by its own command against the scratch
  city, comparing its output's form with its tests' fixtures.
- Checks 12 and 13 name, among what main leaves behind, what the beads
  library v1.3.4 writes to stores that bd 1.3.2 and 1.5.1 then read.
- Check 14 reads the proving session's agent's environment and a hook's from
  `/proc/<pid>/environ`, after a lane change and after the session's next
  start (Decision 17).

**The weekly form**, which Task 3.6's procedure names, is checks 1, 3, 8 to
13, and the others where the week's diff touches what they test, judged on
the diff's files.

If any check fails, the proving names it, the stage waits, and the Mayor
decides with the liaison whether the plan is revised.

---

### Part 5: the city, the move

The city's scope, the Mayor's. Not derived: the Mayor makes this part's epic
as a child of the change's epic, labelled `gc-main-lane` and `member:weforge`,
with its tasks as children chained in plan order, Tasks 5.2 and 5.4 also
labelled `deploy`. Each task is the Mayor's, with the hand it names for a
record. The part is done when Task 5.6's record is merged and reported.

**Requirements**

1. Before stage 1, the city's way back is secured and its baseline counted.
2. Stage 1 sets the line to main with the lane off, and its reading is
   judged.
3. Stage 2 turns the lane on, and its reading is judged with the live
   comparison.
4. The record of R1 and R2 is committed and reported to the liaison for the
   operator.

#### Task 5.1: before stage 1

**Covers:** 1

Decisions 5, 18 and 19. Once the proving has passed: R0's tick figures by
`weforge-benchmark ticks` over R0's window; C0, the judged reading the
benchmark's trigger took of part 2's new side on 1.5.1, its bd rates read
from its result (where it was not judged, the Mayor arranges another, or
takes `weforge-benchmark counts --city ~/cities/weforge --minutes 60` at
normal load with no reading running); the system's closure rooted and its
generation's number; the cache entries and the two lock tables copied aside;
the saved usage preference set to disabled by `gc`'s own opt-out. Each is
recorded on the epic without a store ID.

Verify: the epic holds R0's tick median and p95 and patrol figure, C0's
rates, the generation's number, the copy's listing and the preference's new
state.

#### Task 5.2: stage 1

**Covers:** 2

Labelled `deploy`. Under delivery's "Readings, deploys and lane changes":
the benchmark's order suspended, the planned restart marked, and the lock
read; the liaison told; a change in weforge-method that sets
`nix/gascity-line.txt` to `main`, made by a hand the Mayor names and merged;
part 4's Task 4.2 made and both pentaxis93-nix-config patches merged; the
deploy, run from Oreb or Mani as delivery's step 2 has it; the pin left to
move by itself; the order resumed once the supervisor is up, its start-up
sweep has ended and the pin is level. A stop rule from here on is acted on by
the spec's table.

Verify: `readlink /proc/<the supervisor's pid>/exe` names the main build's
store path and its `gc version` prints `1.5.2-main.<date>+...`; the
supervisor's environment has no `GC_BEADS_PROXIED_NATIVE` and has both
metrics variables; `gc weforge-method pin --check` prints `level:`.

#### Task 5.3: stage 1's reading

**Covers:** 2

R1, started by the benchmark's trigger on the new side. The Mayor judges it
by the spec's "Stage 1 passes, against R0 and C0", reading the tick by
Decision 1, and records each line's result on the epic. A failing gate takes
the city back to 1.5.1 by the spec's way back (the line file's revert), and
the return goes to the operator through the liaison with its cause and what
it would take to go forward. A reading that cannot be judged is arranged
again.

Verify: the epic holds R1's side, each gate's result, and the verdict.

#### Task 5.4: stage 2

**Covers:** 3

Labelled `deploy`. Under delivery's "Readings, deploys and lane changes": the
order suspended, the planned restart marked, and the lock read; the liaison
told; `lane_bd_reads_per_minute` in `assets/benchmark/figures.toml` set to
half of R1's reads per minute, by a change a hand the Mayor names merges
first; `GC_BEADS_PROXIED_NATIVE=1` written to `~/.config/gascity/lane.env`;
`systemctl --user restart gascity.service`; each standing session's lane
read by Decision 17; the order resumed once the supervisor is up and its
start-up sweep has ended. The Mayor's and the liaison's sessions start again
at their next seam; R2 waits for both.

Verify: the supervisor's environment holds `GC_BEADS_PROXIED_NATIVE=1`; the
benchmark's side reads `lane=on`; the epic records each standing session's
lane.

#### Task 5.5: stage 2's reading

**Covers:** 3

R2, started by the trigger once the Mayor's and the liaison's sessions carry
the lane. During it, once, with the Mayor's leave, the live comparison: the
proving's check 1 commands run read-only against the live city, lane on and
lane off, compared per id over the ids whose `updated_at`, as bd reads them,
is the same in both runs. The Mayor judges R2 by the spec's "Stage 2 passes,
against R1", reading the tick by Decision 1, and then sets
`lane_bd_reads_per_minute` to twice R2's reads per minute. A failing gate
turns the lane off by the way back, restarts every standing session that
carries it (Decision 17), and comes to the liaison for the operator.

Verify: the epic holds R2's side, each session's lane, each gate's result,
the comparison's count of ids compared and differing, and the verdict.

#### Task 5.6: the record

**Covers:** 4

A hand the Mayor names commits `docs/evidence/2026-11-gc-main-lane.md` to
weforge-method from R1's and R2's kept results, C0 and R0's tick figures:
each gate's result, what each stop rule saw, the bd rates by kind, the cycle
mix with the orders lane's time, the orders' failures, the fallbacks and
#9206's `show` and `query` reads, and the spec's "What the move achieved"
with R2 against R0 and C0. It holds aggregates and chosen examples, passes
`weforge-evidence-check`, and is read for store IDs, private paths, command
arguments and record text before it is committed. The Mayor reports it to the
liaison for the operator.

Verify: the record is merged; the liaison has the report.

### Part 6: weforge-method, after the move

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 6.1 and 6.2 in order, slung once Task 5.5 has judged
stage 2 passed. It changes `nix/` and the pack's orders, so its delivery is a
deploy before the pin moves. With it the weekly rebase begins. A dispatched
agent reads this plan's Global Constraints first.

**Requirements**

1. Installs take the lane through the factory's wrapper by default, as
   Babbie runs it, and an explicit setting in the account still wins.
2. An order reminds the Mayor each week that the rebase is due.

#### Task 6.1: the wrapper's lane

**Covers:** 1

**Files:**
- Modify: `nix/gc-wrapper.sh`
- Test: `tests/pack.rs`

The wrapper gains `: "${GC_BEADS_PROXIED_NATIVE=1}"` beside its other
defaults, and exports it, with a comment naming stage 2's verdict and that
the release ships the configuration Babbie runs (weforge-commons ADR 0025).
Its test runs the built wrapper with a fake binary that prints its
environment.

- [ ] **Step 1: Write the failing tests.**
  `the_wrapper_sets_the_lane_by_default` and
  `an_explicit_empty_lane_in_the_account_wins`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**

Verify: the named tests pass.

#### Task 6.2: the weekly rebase's reminder

**Covers:** 2

**Files:**
- Create: `orders/gascity-rebase.toml`
- Test: `tests/pack.rs`

A city-scope order on a cooldown of seven days, `no_work_gate = true`, whose
`exec` mails the Mayor, `gc mail send mayor --notify -s "The weekly Gas City
rebase is due"`, with a body naming delivery's "The weekly rebase", and does
nothing else. Like the benchmark's order, it does nothing until the city
turns it on by an override in `city.toml`, which the Mayor sets once after
this part's delivery.

- [ ] **Step 1: Write the failing test.**
  `the_rebase_order_runs_weekly_and_only_mails`.
- [ ] **Step 2: Run it and see it fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run it and see it pass, and run `nix flake check`.**
  `nix flake check` started detached and read from its log.

Verify: the named tests and `nix flake check` pass.

## The beads

The Mayor makes the parts' beads at each sling: parts 1, 2, 3 and 6 with
`gc weforge-method derive docs/superpowers/plans/2026-11-22-gc-main-lane.md
--part <n> --city ~/cities/weforge` in weforge-method's scope, each an epic
labelled `gc-main-lane` and `member:weforge-method` at the change's priority,
its tasks chained in plan order. Part 4 is a hand's, by the planning moment's
form, in pentaxis93-nix-config. Part 5 is the Mayor's in the city's scope, as
its section says. The proving is a hand's under the proving phase. This
planning session makes none of them, by its charge.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 | part 1 merged; the Mayor's mail that city-performance part 1's full reading has ended |
| 3 | part 2 merged |
| 4 | this plan merged; Task 4.1 runs beside part 3, Task 4.2 at Task 5.2 |
| The proving | part 3 merged; Task 4.1's patch reviewed |
| 5 | the proving passed (5.1 to 5.6 chained) |
| 6 | Task 5.5's verdict that stage 2 passed |
| city-performance's part 3 | Task 5.5's verdict that stage 2 passed |

## The phases and what the Mayor holds

| Phase | This plan |
| --- | --- |
| `phase:plan` | this plan, its reviews and its merge |
| `phase:build` | parts 1, 2, 3 and 4 |
| `phase:prove` | the proving |
| `phase:deploy` | part 5, Tasks 5.1 to 5.5 |
| `phase:report` | Task 5.6 |
| `phase:after` | part 6, and the weekly rebase from then on |

**What goes to the operator, through the liaison.** Each put as positions
with their trade-offs and a recommendation.

- A stop at either stage, with its cause and what it would take to go
  forward.
- A week refused for bd's floor, the beads library or the schema.
- Three conflicting rebases in a row, with their costs.
- R2 short of the spec's expectation, with the record.
- When a tagged release carries the lane and every patch: whether to return
  to releases, and whether the release line then goes.

**Left to the Mayor, as the spec lists it, and where each falls here.**

| The spec's line | Where it falls |
| --- | --- |
| When each stage opens, each restart and deploy, telling the liaison, and the benchmark's order around each | Tasks 5.2 and 5.4, under delivery's new section (Task 2.6) |
| The proving's scratch cities, and the weekly rebase's day and heavy work | The proving; Task 3.6's procedure; Task 6.2's reminder |
| C0, and the live comparison during R2 | Tasks 5.1 and 5.5 |
| The saved usage preference set to disabled | Task 5.1 |
| Each upstream filing | The two documents of Decision 21, and those Tasks 3.3 and 3.5 complete |

## The review's round

Two reviews of the first draft, each by a fresh reader: the outside eye, a
Codex reader (12 findings), and a Claude reader on Opus 5.5 (17 findings).
A third, cold reader on Opus 5.5 reviewed the two upstream drafts.

What changed, in the order of their weight:

- **Part 3's held merge could not be done:** publish has no form that opens a
  patch without merging, and derive's rollout says publish merges. The main
  build now sits beside the release build as a second line, merged normally,
  and stage 1 is a one-word change to `nix/gascity-line.txt` (Decision 10).
  Both readers.
- **derive refused the plan:** the spec's path was on the line after
  `**Spec:**`, and the spec had no `## Non-goals`. The path is on its line,
  and the spec's "Not this change's" heading is now "Non-goals", its text
  unchanged. The outside eye.
- **The briefs:** derive drops `- [ ]` lines and carries no Global
  Constraints. Each checkbox is now a one-line title with its instruction
  below; the agentic note and each part's prose say to read the Global
  Constraints and named Decisions here; and the facts a brief rests on are
  carried in it rather than cited by row. Both readers.
- **The stop rules were swallowed by one episode:** each rule is now its own,
  with its own key (Decision 7). Both readers.
- **The stall rule would have fired on a healthy city,** since patrol ticks
  come minutes apart on main: the tick is now every `tick` cycle, the patrol
  figure is reported beside it, and the liaison confirmed this reading of the
  spec as envoy (Decision 1). The Opus reader.
- **A fatal error would have counted twice,** and planned restarts were not
  told from crashes (Decision 8). Both readers.
- **The lane's fallbacks are mostly not logged:** only two verdicts reach the
  log, inside the message. The rule now matches those tokens and watches the
  supervisor's bd reads per minute as the effect of a scope served by bd
  (Decision 8). Both readers.
- **tmux cannot reach a running agent's hooks:** standing sessions now take
  the lane at their next start, R2 waits for the Mayor's and the liaison's,
  and a stop restarts the sessions that carry it (Decision 17). Both readers.
- **The version rule would have given 1.4.3,** since v1.5.1 is not an
  ancestor of main: `nextPatch` follows the highest tag by semver, and the
  base records the commit's time for the ldflags (Decision 11). The Opus
  reader.
- **The baseline's reasons would have broken `comm`,** and the must-pass
  list's matching was undefined: Decision 12 defines both, `judge` tests them
  on fixtures, and the missing packages joined the list. Both readers.
- **A reading could not be stopped and kept;** SIGTERM and `--stop` now keep
  it (Decision 3). The outside eye.
- **C0** would have needed a bead and run `gc` against the city: it is the
  triggered reading after part 2's deploy, and `--minutes` reads `/proc`
  alone (Decision 5). Part 2 now waits for part 1's reading to end. Both
  readers.
- **Missing records:** the orders lane's time, the orders' failures and the
  wake's timeouts, #9206's reads, the weekly double judgment, the fourth rule
  of delivery's section, and a driver for the weekly cadence (Task 6.2). Both
  readers.
- **`native-reads`' test** was under-specified and named fields bd's JSON
  does not carry: it now follows upstream's own conformance route, compares
  `IsBlocked` after enrichment, and starts from #6693 (Decision 14). The Opus
  reader and the cold reader.
- **The way back rooted too little:** the whole system closure is rooted
  (Decision 19). Stage 1's Verify reads the running binary. The Opus reader.
- **The move's own raise** of the beads library and of main's bd pin is named
  in the Tech Stack, the ADR and the proving; the liaison confirmed it as the
  move's own step, covered by checks 12 and 13. The Opus reader.
- **city-performance's revision** is now specified whole: the requirements
  and Covers renumbered, Task 3.1's dependency on the dropped Task 8.1
  removed, and the new stamp task's function, batch call, invariant and tests
  named. Both readers.

Set aside: a renderer change to derive so that it carries the Global
Constraints itself (the outside eye's first remedy). The plan of the same form
before it relies on each brief pointing to the plan, and a change to derive is
its own change.

The cold reader's changes to the upstream drafts are applied: the comment on
#9385 no longer names `Ref`, `Needs` or `ParentID`, credits #6693, corrects
the issue's line number and promises no pull request; the three comments are
corrected where the trial's raw files read otherwise.
