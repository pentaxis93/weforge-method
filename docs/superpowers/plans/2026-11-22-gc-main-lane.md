# gc-main-lane: implementation plan

Date: 2026-11-22. Status: planned by a hand the Mayor charged on 2026-11-22,
from the approved spec, after the source traces the spec leaves to the plan
were run ([What the plan established](#what-the-plan-established)), and revised
from its two reviews ([The review's round](#the-reviews-round)).
Slug: `gc-main-lane`.
Home: weforge-method, with one part in pentaxis93-nix-config and one part in
the city's scope.

**Spec:** `docs/superpowers/specs/2026-11-22-gc-main-lane-design.md`
(weforge-method), cited as "the spec".

> **For agentic workers:** parts 1, 2, 3 and 6 are weforge-method rig parts,
> each built by the dispatched path (`superpowers-build-from-convoy` over one
> convoy each, slung by the Mayor) from the build inputs
> `gc weforge-method derive` makes from this plan. A task's brief is what its
> bead carries, with this plan's Global Constraints and Decisions. Part 4 is
> pentaxis93-nix-config's, which is not a rig, so a hand carries it. Part 5 is
> the Mayor's, in the city's scope. [The proving](#beside-the-parts-the-proving)
> is not a derived part: a hand carries it under the proving phase. Steps use
> checkbox (`- [ ]`) syntax; each carries only its step's title, and the
> step's instruction follows it.

**Goal:** the city runs a `gc` built from upstream main with the
proxied-native lane on, every bd write path and every store's stored mode
unchanged, reversible to 1.5.1+7497.load-once at each step; it follows main by
a weekly rebase; and the move is judged by readings that can tell its two
stages apart.

**Architecture:** the pack's flake already builds the `gc` every install runs
(`nix/gascity.nix`, ADR 0034). This change moves that build's base from the
v1.5.1 tag to a commit of upstream main, rebases the series onto it with two
new patches (the read-divergence fix and upstream's #7835), and extends the
routine so that a new base cannot hide an upstream regression. Before the
build reaches the city, the pack's benchmark learns to name the lane in its
deploy side, to time patrol cycles alone and to count the supervisor's bd
reads and writes per minute, and its watch gains the spec's stop rules. A hand
proves the build in a scratch city by the spec's fourteen checks. Then the
Mayor moves the live city in two stages: main with the lane off, then the lane
on by one line in the supervisor's environment file.

**Tech Stack:** Gas City at upstream main (Go 1.27.4, `CGO_ENABLED=0`, the
release's own build form in `nix/gascity.nix`); the patches are Go in
upstream's own idiom, under weforge-commons ADR 0014's "Programs WeForge runs
but does not write"; the pack's programs are Rust (edition as `Cargo.toml`
sets it) with the crate's existing dependencies and no new one; bd 1.3.2 and
Dolt 2.6.2 as `nix/beads.nix` pins them; Nix flakes; NixOS modules in
pentaxis93-nix-config; systemd user units; Radicle 1.10.3.

## The order

The parts are slung in this order, each after the one before it has merged,
except where a line says otherwise. Each delivery is the Mayor's, and every
deploy restarts Babbie, so each is a planned restart, gated and announced as
native-continuity's practice has it, with the liaison told before it.

1. **Part 1, city-performance's plan revised.** Text only; no deploy. It
   merges first, so that city-performance's part 3 is never derived from its
   old form.
2. **Part 2, the benchmark for the move.** It changes the pack's Rust alone,
   so it is delivered on 1.5.1+7497.load-once like any program change, before
   C0 is taken (Task 5.1), since C0 needs its count of reads and writes.
3. **Part 3, the build on main**, slung once part 2 has merged and the Mayor
   has mailed that city-performance part 1's full reading has ended. It is
   built and published as a patch but **not merged** by its convoy: its merge
   is stage 1 (Task 5.2), after the proving has passed on its head. A merged
   change under `nix/` holds the pack's pin until a deploy takes it
   (`PROGRAM_PATHS`), and this one may only be deployed as stage 1.
4. **Part 4, the unit's settings** (pentaxis93-nix-config), carried by a hand
   beside part 3. Its merge is delivered with stage 1's deploy.
5. **The proving**, a hand's, on part 3's published head and part 4's settings,
   once both are ready, at the times the Mayor gives.
6. **Part 5, the move** (the Mayor's), in its tasks' order: before stage 1,
   stage 1, its reading, stage 2, its reading, the record.
7. **Part 6, after the move**, slung once Task 5.5 has judged stage 2 passed:
   the factory's wrapper sets the lane for installs, and the weekly rebase
   begins.
8. **city-performance's part 3**, derived from its revised plan (part 1) only
   after Task 5.5 has judged stage 2 passed.

**What each delivery needs from the Mayor.**

| Work | Deploy (Babbie restarts) | Pin moves | Other needs |
| --- | --- | --- | --- |
| Part 1 | no | yes, by itself | none |
| Part 2 | yes: the pack's programs | yes, after the deploy | none beyond the deploy |
| Part 3 | yes, as stage 1 (Task 5.2) | yes, after stage 1's deploy | its merge held until the proving passes; the forge's flags that open its patch without merging it |
| Part 4 | with stage 1's deploy | no | a hand charged with it |
| The proving | no | no | when its scratch cities run, outside readings; copies of the stores from the live backups |
| Part 5 | stage 1's deploy; stage 2 is a supervisor restart | at stage 1 | C0 and the live comparison, both read-only, with the Mayor's leave; the saved usage preference set to disabled |
| Part 6 | yes: `nix/` changes | yes, after the deploy | the first weekly rebase's day |

## Global Constraints

Every dispatched task carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "The proving"", means that
  passage, read there whole; the brief and the Decisions win where they are
  more exact. A brief that names "row <n>" means that row of
  [What the plan established](#what-the-plan-established), and "Decision <n>"
  that entry of [Decisions this plan makes](#decisions-this-plan-makes).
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
  only by the new `benchmark::journal` (Decision 8); the deploy side only by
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
  pack's own Go (`nix shell .#gascity-go`).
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
2. **The tick is the patrol's.** Only patrol cycles enter the tick's figures
   on a trace that names triggers, and a trace in 1.5.1's form is read as
   before (Task 2.1).
3. **A stop rule fires, and a trace or journal that cannot be read is a
   breach,** never a clear (Task 2.4).
4. **Native and bd reads return the same `Bead`,** for every field, in the
   fixtures' every case (Task 3.3).
5. **A new base cannot hide an upstream regression:** each new failure of
   main's own is justified in the baseline or fails the rebase, and no test in
   the must-pass list is ever in the baseline (Task 3.1).
6. **The way back stays reachable:** the proving's checks 12 and 13 run every
   week, and a week that raises bd's floor or the beads library, or changes
   the schema, is not delivered (Tasks 3.6 and the proving).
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
| 1 | Every `cycle_result` record of the controller's trace, on 1.5.1 and on main, carries `fields.phase` and, for a tick, `fields.trigger`. On the live city on 1.5.1 the cycles are `tick` (with trigger `patrol` or `poke`), `startup` and `shutdown`; on main they are also `orders` and `runtime_inventory`, and a tick's trigger may be `startup-poke`. In the trial's lane-on run there were 35 `orders` cycles, 33 poke ticks and 8 patrol ticks. `benchmark::trace` reads every `cycle_result` as a tick. | live trace, 2026-11-22; `run-b/session-reconciler-trace`; `src/benchmark/trace.rs` |
| 2 | The deploy side is `side_of(gc version's first line, pack pin)` in `src/benchmark/reading.rs`, and the trigger caches it keyed to the `gc` binary's resolved path, size and modification time and the pin (`src/benchmark/trigger.rs`, `deploy_side`). A lane change touches neither. | `reading.rs:945`, `trigger.rs:173` |
| 3 | The ledger classifies a process by its program and keeps no argument (`ledger.rs`, `classify`, `Process`); `supervisor_bd_children` counts the supervisor's direct `bd` children. It reads each supervisor's `GC_HOME` from `/proc/<pid>/environ` (`home_of`), so it can read another variable the same way. `LedgerFigures` holds no bd count. | `src/benchmark/ledger.rs`, `result.rs` |
| 4 | The watch's order runs every 15 minutes (`orders/benchmark.toml`), its reasons are `TickOverLine`, `TraceUnreadable`, `TraceEmpty`, `HookTimeouts`, `EventLogUnreadable` and `EventGap`, and a breach is one episode, woken once at its start and once at its clear. | `src/benchmark/watch.rs` |
| 5 | Babbie's supervisor writes to the journal only (`GC_SUPERVISOR_LOG_TEE=0`, `StandardOutput=journal`), so its restarts, exit statuses, `fatal error:` lines and `proxied_native_*` warnings are read from `journalctl --user -u gascity`. The unit is `gascity.service`, a user unit, `Restart=always`, `KillMode=process`. | pentaxis93-nix-config `modules/gascity.nix`; the live journal |
| 6 | Babbie's supervisor logged no `found pointer to free object` since 2026-11-01; its last unplanned exit was `status=1/FAILURE` at 2026-11-20T06:07Z. | the live journal |
| 7 | Both Go 1.26.10 and Go 1.27.4 set `GreenTeaGC: true` by default. | each toolchain's `src/internal/buildcfg/exp.go` |
| 8 | `beadFromNativeIssue` (`internal/beads/native_dolt_store.go:3384`) sets no `UpdatedAt`, `Ref`, `Needs` or `IsBlocked`; returns nil priority for P2 (`nativePriorityFromIssue`, `:3434`); takes `From` from `issue.Sender` alone; takes `ParentID` from the first parent-child dependency; and does not truncate `CreatedAt`. BdStore's `toBead` (`internal/beads/bdstore.go:1252`) truncates `CreatedAt` to seconds, sets `Ref`, `Needs` and `IsBlocked`, keeps `priority: 2`, falls back to `metadata["from"]`, and takes `ParentID` from the issue's parent field before a dependency whose `IssueID` is the bead's. | upstream main `9ba0ebde1` |
| 9 | The trial's `spawn-storm-detect` failed 6 times in the lane-off run and 8 in the lane-on run with "gc ready --unassigned did not answer a JSON array", although the output shown begins with `[{`; on the live city on 1.5.1 it has not failed since 2026-11-21. Main's script is a rewrite of 1.5.1's: it reads `gc ready --unassigned --json`, keeps a second file of each bead's `updated_at`, and checks the output with `jq -e 'type == "array"'`. The trial's PATH held jq. The cause was not established by reading. | both supervisor logs; both scripts |
| 10 | Upstream main's newest reachable tag is not a release (`edge`); the newest release is `v1.5.1` (2026-10-24). Main's `go.mod` requires `go 1.27.4`; no Go 1.28 is released. Main moved 13 commits between `9ba0ebde1` and `e3a0d1b31` (2026-11-22T00:05Z). | `gh api`; main's `go.mod` |
| 11 | #7835 is open, a pull request from a fork, with its own tests (`TestZombieLadderLeavesTheRecoverToALongLivedOwner`, a case of `TestProxiedReopenEscalationLadder`). #9385 has no pull request. | `gh` |
| 12 | `requires_gc` is copied but never enforced, and no pack sets it; the only semver comparisons in main's source are the formula compiler's capability, bd against the beads library, the import service's pack versions and the metrics code. | upstream main's source |
| 13 | The metrics code counts a strict semver with build metadata as a release and one with a pre-release as a canary, both official; the upload address is compiled in and the rollout is default-on. The live supervisor's environment carries neither opt-out, and the account's saved preference reads enabled. Filed in the city's scope on 2026-11-22. | `internal/productmetrics/release.go`, `service.go`; `/proc/<pid>/environ`; `~/.gc/product-usage/config.toml` |
| 14 | The benchmark's reading holds a lock file in the pack's state directory for as long as it runs (`reading.rs`, `Lock`), and the trigger starts none while the lock names a live process. | `src/benchmark/reading.rs`, `trigger.rs` |
| 15 | `weforge-wake` reads events with `gc events --watch --type <t> --after <seq> --timeout 5s` (`src/wake.rs:1132`), not with `--since`. | `src/wake.rs` |
| 16 | `nix/packs.nix` copies the core and bd packs from `gascity.gc.src`, so installs take their embedded packs from the same source as `gc`. | `nix/packs.nix` |

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief
can carry them. Each has its reason.

### The benchmark

1. **The tick is a patrol cycle.** A `cycle_result` record counts as a tick
   when its `fields.phase` is `tick` and its `fields.trigger` is `patrol`.
   A record with no `fields.phase` at all counts as today, since an older
   trace form names neither. Every other cycle is counted by its phase and
   trigger into a mix the reading reports beside the tick. The watch's line
   and the reading's tick both read it, since both judge the patrol. Reason:
   on main, order dispatch and pokes write cycles of their own (row 1), and
   their many short cycles would lower the median by themselves.
2. **The lane is read from the supervisor.** The side becomes
   `<gc version's first line> | <pin> | lane=<on|off|unknown>`, where the lane
   is the supervisor's own `GC_BEADS_PROXIED_NATIVE` from
   `/proc/<pid>/environ`, `on` for `1` and `off` for anything else or its
   absence, and `unknown` when no supervisor of the city's `GC_HOME` is seen
   or its environment cannot be read. Reason: the supervisor's environment is
   what the lane is, whatever a file says, and the ledger already reads it
   (row 3). The trigger's cache key gains the supervisor's pid and start time,
   so that a restart asks the side again.
3. **A reading records its side twice.** At its start and at its end; a run
   whose two sides differ is kept with `judged: false` and the note "the
   deploy side changed during the run". Reason: the spec's rule that a
   reading whose side changed is not judged.
4. **bd processes are counted per minute, reads and writes apart.** The ledger
   keeps, for a `bd` process, the first word of its arguments that is not a
   flag, a value or a path (its verb). Reads are `list`, `show`, `query`,
   `ready`, `search`, `count`, `stats` and `dep` followed by `list` or
   `tree`; every other verb is a write. A reading reports the supervisor's
   direct bd children per minute over its run, both kinds, in
   `LedgerFigures`. `weforge-benchmark counts --minutes <n>` reports the same
   over a span on its own, read-only, for C0. Reason: the live tick runs past
   its patrol, so a count per tick has no stable unit there (the spec's "The
   instrument"); the ledger's 100 ms poll misses the shortest processes, so
   each figure is a lower bound, the same for C0, R1 and R2.
5. **R0's patrol median is read from the kept trace.**
   `weforge-benchmark ticks --city <c> --from <ts> --to <ts>` prints the
   patrol cycles' count, median and p95 and the mix, read by `benchmark::trace`
   alone. The Mayor runs it once over R0's window (Task 5.1), since R0 was
   taken before Decision 1. Reason: the spec's stage 1 gate compares the
   patrol cycle with R0's tick, and R0's own figure counted every cycle.

### The stop rules

6. **The watch carries the spec's table.** Four new reasons, each a breach of
   the watch's existing episode, woken to the Mayor once at its start and once
   at its clear:
   - `SupervisorExits { last_24h, last_7d }`: from the journal, each
     `gascity.service: Main process exited` with a non-zero status or a
     signal, and each `fatal error:` line, counted; a breach at two in 24 hours
     or three in seven days. A single exit is a breach of its own kind,
     `SupervisorExit`, reported and cleared at the next quiet hour, so that
     the Mayor hears of every one. A `fatal error: found pointer to free
     object` names #9156 in the mail.
   - `TickStalled { since }`: no patrol cycle in three patrol intervals.
   - `LaneFallbacks { last_hour }`: more than ten journal lines beginning
     `proxied_native_` that report a fallback (`head_moved`, `declined`,
     `backend_unreachable`) in the last hour.
   - `MetricsSpooled`: a file under `~/.gc/product-usage/queue` or
     `inflight` modified since the watch's last run.
   A journal that cannot be read is a breach (`JournalUnreadable`), never a
   clear. Reads that differ between the lanes and a session that cannot work
   are seen by readings and people, not by the watch, so they are not
   reasons. Reason: the spec's table, watched "continuously by the
   benchmark's watch, from the files the city writes"; the rules that need a
   comparison or a person stay with Tasks 5.3 and 5.5.
7. **The watch reads the journal and the spool, and makes no `gc` or `bd`
   call.** `journalctl --user -u gascity -o json --since <the last run's
   time> --no-pager`, one call a run; the spool by `stat` alone. Reason: the
   watch's existing rule, that it adds none of the load the city's work
   measures.
8. **One reader of the journal.** `src/benchmark/journal.rs` parses
   `journalctl`'s JSON lines into exits, fatal errors and fallbacks, and
   nothing else reads them.

### The build on main

9. **The base is pinned by four values in one file.** `nix/gascity-base.json`
   holds `rev`, `hash`, `commitDate` (`YYYYMMDD`, UTC) and `nextPatch` (the
   patch release after main's newest reachable release tag, `1.5.2` while
   that is `v1.5.1`). `nix/gascity.nix` reads it with `builtins.fromJSON`,
   fetches by `rev` and `hash`, and computes the version
   `${nextPatch}-main.${commitDate}+${series joined by .}`.
   `nix/gascity-series.sh base <commit>` prints the four values for a commit,
   from a temporary clone, for a person to write into the file; it decides
   nothing. Reason: the weekly rebase changes these four values and nothing
   else of the build, so they have one home, and a tag that is not a release
   (`edge`, row 10) is not a base.
10. **The baseline is main's, justified line by line.**
    `nix/gascity-series.sh base-test <dir>` runs the suite on the checkout's
    `series-base` commit (main without the series) and prints each failing
    test that the baseline does not hold. Each is investigated, and either
    entered in `nix/gascity-test-baseline.txt` as `<package> <test>  # <reason>`
    or it fails the rebase. `nix/gascity-series.sh test <dir>` keeps its rule
    (no failure outside the baseline) and adds one: a failing test named in
    `nix/gascity-must-pass.txt` fails the run whatever the baseline holds, and
    a line in both files fails it too. The must-pass list is the build's
    subset in `nix/gascity.nix`, `native-reads`' and `7835`'s tests, and the
    packages `./internal/config`, `./internal/orders`, `./internal/events`,
    `./internal/beads/...` (excluding the tests the baseline already names at
    1.5.1 for an environment the routine lacks) and the `cmd/gc` tests the
    build's subset selects. Reason: the spec's "The routine".
11. **#7497 retires, and the series is `load-once`, `native-reads`, `7835`**,
    with a `spawn-storm` patch after them if Task 3.5 finds the cause in Gas
    City's code. `load-once` keeps its name across the move, since it is the
    same patch on a new base; a revision after its first delivery on main
    takes a suffix as ADR 0034's routine has it.
12. **`native-reads` makes the native conversion agree with `toBead`.** It
    sets `UpdatedAt`, `Ref`, `Needs` and `IsBlocked` from the issue as
    `toBead` does, returns P2 as 2, falls back to `metadata["from"]`, takes
    `ParentID` by `toBead`'s rule, and truncates `CreatedAt` to seconds. Its
    test, `TestNativeAndBdStoreReturnTheSameBead`, reads one fixture set
    through `beadFromNativeIssue` and through `toBead`, from the same issue
    rows, and compares the whole `Bead` with `reflect.DeepEqual`, over: a P0
    to P4 bead each, a molecule root with steps, a blocked bead, a wisp, a
    closed bead with a close reason, a deferred bead, and a message whose
    sender is only in its metadata. A second test,
    `TestBeadFieldsAreAllCompared`, fails when `Bead` gains a field the first
    test's fixtures leave at its zero value in both, so that a later field is
    not compared silently. Reason: row 8; the spec's "The source".
13. **`7835` is upstream's pull request as one commit.** Its diff is taken
    from the pull request's head (`gh pr diff 7835 -R gastownhall/gascity`),
    applied in the checkout, and committed with the pull request's title as
    its subject and its body's first paragraph as its message. Reason: it is
    upstream's own code, carried until it merges.
14. **The version is a pre-release of the next patch.** As Decision 9
    computes it. The flake's check that names the version reads it from the
    build, as it already does.

### The move

15. **The lane's file.** The unit gains
    `EnvironmentFile=-%h/.config/gascity/lane.env`. The file holds
    `GC_BEADS_PROXIED_NATIVE=1` when the lane is on, and is absent or empty
    when it is off. Nix does not write it. Reason: a lane change is one line
    and a restart, with no rebuild (the spec's "Where the lane is set"), and
    the leading `-` lets the unit start without it.
16. **A standing session's environment is set by tmux.** After a lane change,
    for each live session of the city, `tmux -L <the city's socket>
    show-environment -t <session> GC_BEADS_PROXIED_NATIVE` is compared with
    the file, and where it differs, `tmux -L <socket> set-environment -t
    <session> GC_BEADS_PROXIED_NATIVE 1` (or `-u` to unset). A new pane or
    hook process of that session then inherits it. The Mayor runs it; no
    session is restarted. Reason: the spec's "Standing sessions"; a hook runs
    as a new process of its session, which takes the session's environment.
    The proving's check 14 shows whether a hook takes it this way; if it does
    not, the proving says so and Task 5.4 waits for the plan's revision.
17. **The metrics opt-out is in three places.** `DO_NOT_TRACK=1` and
    `GC_DISABLE_USAGE_METRICS=1` in the unit's `Environment` and in
    `environment.variables`, and the saved preference set to disabled by
    `gc`'s own opt-out command (the Mayor's, Task 5.1). Reason: the
    operator's decision of 2026-11-22.
18. **1.5.1's closure is kept by a GC root.** At Task 5.1 the Mayor runs
    `nix-store --add-root /nix/var/nix/gcroots/per-user/pentaxis93/gascity-1.5.1 -r <the current gc's store path>`
    and records the current system generation's number. Reason: the spec's
    way back deploys the kept generation if the revert cannot wait.
19. **The pack cache's copy.** At Task 5.1 the Mayor copies aside, with
    `cp -a`, each cache entry the proving's check 10 lists for the core and bd
    packs and the two `[packs."https://github.com/gastownhall/gascity/tree/main/..."]`
    tables of `packs.lock`, under `/var/mnt/scratch/gc-main-lane/way-back/`.
    Reason: the spec's way back restores those alone, and not the WeForge
    pack's pin.

### The upstream filings

20. **Two documents, by `docs/upstream/README.md`'s form.**
    `docs/upstream/gascity-native-reads.md` carries the comment on #9385 that
    the divergence is wider than reported, now, and the pull request for
    `native-reads` once Task 3.3 has its reproduction and patch.
    `docs/upstream/gascity-proxied-native-trial.md` carries the three comments
    the trial drafted (#9206, #9156, #9173), with their reproduction as the
    trial's record gives it. Each is entered in the README's table. A comment
    on #9156 for a heap fault the city sees, and a document for
    `spawn-storm-detect` if Task 3.5 finds an upstream cause, are written when
    they arise, in the same form. Reason: the charge, and the README's bar.

---

## Parts, in order

### Part 1: weforge-method, city-performance's plan revised

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Task 1.1, `superpowers-build-from-convoy`,
`nix flake check` at publish's preflight, publish merging through the forge.
Text only, so its delivery is the pin's move alone. The part is done when its
merge is on `main`.

**Requirements**

1. city-performance's plan says, where its part 3, its part 8 and its order
   stand, what the operator decided on 2026-11-21 and what gc-main-lane's spec
   does with them: part 3 shrinks to Task 3.1 and its write sites (Tasks 3.4,
   3.6 and 3.8) with a new site for the completion sweep's metadata stamps,
   each rebuilt on the main series and derived only after gc-main-lane's stage
   2 is judged; part 8 is dropped; the readings of gc-main-lane time what part
   8 would have fixed.

#### Task 1.1: part 3 shrunk, part 8 dropped, the order revised

**Covers:** 1

**Files:**
- Modify: `docs/superpowers/plans/2026-11-21-city-performance.md`

The plan's status line gains one sentence naming this revision, its date and
the operator's decision of 2026-11-21 on the proxied-native proposal, with its
reason (it attacks the bottleneck at its root, with upstream's own code). Part
3's opening says it is derived only after gc-main-lane's stage 2 is judged
(gc-main-lane's plan, Task 5.5), on the main series, and that Tasks 3.2, 3.3,
3.5 and 3.7 are removed: their reads are native on main with the lane on (the
trial's record, "What the figures say for part 3"). Tasks 3.1, 3.4, 3.6 and
3.8 keep their briefs, each now patching the main series' checkout; a new
task after 3.8, the completion sweep's stamps, says the sweep's per-root
`gc.completion_facts_converged` writes (16 bd processes a tick in the trial)
are batched where bd takes several in one call, its invariant that each
root's stamp is unchanged, and its tests named by the task that builds it.
The removed tasks are taken out and the rest renumbered 3.1 to 3.5, with
every citation of their numbers. Part 8 is replaced by one paragraph: dropped
by the operator's decision of 2026-11-21, since main carries #9091 and #6063,
and gc-main-lane's readings time both. The order and the delivery table drop
part 8 and say part 3 follows gc-main-lane. Decision 29 gains one sentence
naming the operator's choice of the proxied-native lane on 2026-11-21.

- [ ] **Step 1: Write the revision.**
- [ ] **Step 2: Check every citation.**
  `grep -n 'Task 3\.[2-9]\|Task 8\.\|part 8\|Part 8' docs/superpowers/plans/2026-11-21-city-performance.md`
  shows only renumbered or revised references.
- [ ] **Step 3: Check the part's form.**
  Its headings keep derive's form (`commands/derive/help.md`): `### Part 3:
  weforge-method, ...`, then its prose, `**Requirements**`, and
  `#### Task 3.<m>: ...` numbered consecutively from 3.1, each with
  `**Covers:**` and a `Verify:` paragraph.

Verify: the grep of Step 2 shows no stale reference; the part's headings keep
derive's form; `nix flake check` passes.

### Part 2: weforge-method, the benchmark for the move

Repository weforge-method, rig `weforge-method`. Built by the dispatched
path: one convoy over Tasks 2.1 to 2.5 in order. It changes the pack's Rust
alone, so its delivery is a deploy of the pack's programs before the pin
moves, on 1.5.1+7497.load-once. The part is done when its merge is on `main`
with each task's tests.

**Requirements**

1. The tick's figures, in the watch and in a reading, are the patrol's cycles
   alone on a trace that names triggers, and as today on one that does not;
   a reading reports the mix of other cycles beside them; a command prints
   the patrol's figures over a named span.
2. The deploy side names the lane the supervisor runs; the trigger asks the
   side again after a supervisor restart; a reading whose side changed during
   its run is not judged.
3. A reading reports the supervisor's bd processes per minute, reads and
   writes apart; a command reports the same over a span on its own.
4. The watch carries the spec's stop rules that files can show: the
   supervisor's exits, the tick's liveness, the lane's fallbacks and the
   metrics spool, with an unreadable journal a breach.
5. The reading's help, the watch's help and delivery say what changed, and
   delivery holds the rule that keeps readings, deploys and lane changes
   apart.

#### Task 2.1: the patrol's cycles

**Covers:** 1

**Files:**
- Modify: `src/benchmark/trace.rs`, `src/benchmark/reading.rs`,
  `src/benchmark/result.rs`, `src/benchmark.rs` (the `ticks` subcommand)
- Test: `tests/benchmark_watch.rs`, `tests/benchmark_reading.rs`,
  `tests/benchmark_ticks.rs` (new)

Decisions 1 and 5. `trace::cycles_between` returns a `Cycles { patrol:
Vec<f64>, mix: BTreeMap<String, usize> }`, where `mix` is keyed
`<phase>/<trigger>` (`orders/`, `tick/poke`); `trace::cycles` keeps its
signature for the watch and returns `patrol`. The reading's result gains
`tick_mix` beside its tick figures. `weforge-benchmark ticks --city <c>
--from <rfc3339> --to <rfc3339>` prints `patrol <n> median <s> p95 <s>` and
one `mix <key> <n>` line each, sorted, and exits 1 on an unreadable trace.

- [ ] **Step 1: Write the failing tests.**
  `a_trace_that_names_triggers_counts_patrol_ticks_alone` (fixture with
  `tick/patrol`, `tick/poke`, `orders`, `startup` cycles: only patrol in the
  figures, the rest in the mix), `a_trace_without_phases_counts_every_cycle`
  (1.5.1's older form), `the_watch_judges_the_patrol_p95`,
  `ticks_prints_the_patrol_figures_and_the_mix`,
  `ticks_refuses_an_unreadable_trace`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `cargo test --test
  benchmark_watch --test benchmark_reading --test benchmark_ticks`.
- [ ] **Step 5: Commit.**

Verify: the named tests pass; `weforge-benchmark ticks` on the trial's kept
trace (`/var/mnt/scratch/city-performance/proxied-native/run-b/session-reconciler-trace`,
copied into a temporary city) prints 8 patrol cycles over the run's window.

#### Task 2.2: the lane in the side

**Covers:** 2

**Files:**
- Modify: `src/benchmark/ledger.rs` (read one variable of a process's
  environment), `src/benchmark/reading.rs` (`deploy_side`, `side_of`,
  `start_context`, the end of a run), `src/benchmark/result.rs` (`Context`),
  `src/benchmark/trigger.rs` (the cache key)
- Test: `tests/benchmark_reading.rs`, `tests/benchmark_trigger.rs`

Decisions 2 and 3. `Context` gains `lane: String` and `deploy_side_end:
Option<String>`. `reading::deploy_side(env, city, root)` reads the supervisor
of the city's `GC_HOME` from the `/proc` root and its
`GC_BEADS_PROXIED_NATIVE`. The trigger's `key` adds the supervisor's pid and
start time from the same root. A run whose end side differs from its start is
kept `judged: false` with the note of Decision 3.

- [ ] **Step 1: Write the failing tests.**
  `the_side_names_the_lane_on`, `the_side_names_the_lane_off_when_unset`,
  `the_side_is_unknown_without_a_supervisor`,
  `a_restarted_supervisor_makes_the_trigger_ask_again` (same binary and pin,
  new supervisor start time: the side is asked and a new side has no judged
  reading, so one is started), `a_side_changed_during_a_run_is_not_judged`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `cargo test --test
  benchmark_reading --test benchmark_trigger`.
- [ ] **Step 5: Commit.**

Verify: the named tests pass; an old result file without `lane` still reads
(`serde(default)`), and its side, which lacks `lane=`, matches no new side.

#### Task 2.3: bd per minute, reads and writes

**Covers:** 3

**Files:**
- Modify: `src/benchmark/ledger.rs` (`classify`, `Process`, a count by kind),
  `src/benchmark/result.rs` (`LedgerFigures`), `src/benchmark/reading.rs`,
  `src/benchmark/counts.rs` (`--minutes`)
- Test: `tests/benchmark_ledger.rs`, `tests/benchmark_counts.rs`

Decision 4. `Process` gains `verb: Option<String>` for a `bd`.
`Ledger::supervisor_bd_by_kind(home) -> (usize, usize)` counts reads and
writes among the supervisor's direct `bd` children. `LedgerFigures` gains
`supervisor_bd_reads_per_minute` and `supervisor_bd_writes_per_minute`, over
the ledger's span. `weforge-benchmark counts --city <c> --minutes <n>` polls
for `n` minutes and prints `supervisor-bd-reads-per-minute <x>` and
`supervisor-bd-writes-per-minute <x>`, read-only, refusing as `--ticks` does
when the supervisor's environment cannot be read.

- [ ] **Step 1: Write the failing tests.**
  `a_bd_verb_is_its_first_word`, `dep_list_is_a_read_and_dep_add_a_write`,
  `the_supervisors_bd_children_are_counted_by_kind` (a recorded tree with a
  `bd list`, a `bd show`, a `bd update` and a `bd close` under the
  supervisor, and a `bd list` under a session: two reads, two writes),
  `a_reading_reports_bd_per_minute`, `counts_minutes_prints_both_rates`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `cargo test --test
  benchmark_ledger --test benchmark_counts --test benchmark_reading`.
- [ ] **Step 5: Commit.**

Verify: the named tests pass.

#### Task 2.4: the watch's stop rules

**Covers:** 4

**Files:**
- Create: `src/benchmark/journal.rs`
- Modify: `src/benchmark/watch.rs` (`Reason`, `reasons`, the state's last run
  time), `src/benchmark.rs`
- Test: `tests/benchmark_watch.rs`, `tests/benchmark_journal.rs` (new)

Decisions 6, 7 and 8. `journal::read(env, since) -> Result<Journal, String>`
runs `journalctl --user -u gascity -o json --since <since> --no-pager` and
returns `exits: Vec<Utc>`, `fatal: Vec<(Utc, String)>` and `fallbacks:
Vec<Utc>`. The watch keeps the times of exits over seven days in its state, so
that a rule over seven days survives its runs. `reasons` adds the four reasons
and `JournalUnreadable`. The tick's liveness reads `trace::cycles` over three
patrol intervals.

- [ ] **Step 1: Write the failing tests.**
  In `tests/benchmark_journal.rs`: `an_exit_with_a_status_is_counted`,
  `a_clean_stop_is_not_an_exit` (status 0, the unit's planned stop),
  `a_fatal_error_line_is_kept_with_its_text`,
  `a_fallback_line_is_counted`. In `tests/benchmark_watch.rs`:
  `one_exit_is_reported`, `two_exits_in_a_day_breach`,
  `three_exits_in_a_week_breach_across_runs`,
  `no_patrol_in_three_intervals_breaches`,
  `ten_fallbacks_do_not_breach_and_eleven_do`,
  `a_file_in_the_spool_breaches`, `an_unreadable_journal_is_a_breach`,
  `a_heap_fault_names_9156_in_the_mail`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `cargo test --test
  benchmark_watch --test benchmark_journal`.
- [ ] **Step 5: Commit.**

Verify: the named tests pass; the existing watch tests pass unchanged.

#### Task 2.5: the texts, and delivery's rule

**Covers:** 5

**Files:**
- Modify: `commands/reading/help.md`, the watch's help where the benchmark's
  command help lives, `docs/delivery.md`

The reading's help says what the side is made of, that a side changed during a
run is not judged, the tick's patrol cycles and mix, and the bd rates. The
watch's help lists its reasons. `docs/delivery.md` gains a section, "Readings,
deploys and lane changes", with the spec's rule as its text: before a deploy
or a lane change the Mayor suspends the benchmark's order and confirms that no
reading holds the lock (over ssh where the deploy runs from Oreb or Mani); the
order is resumed once the supervisor is up, its start-up completion sweep has
ended and `gc weforge-method pin --check` prints `level:`; a stop rule's
action ends a running reading, which is kept as not judged. The help of
`ticks` and `counts --minutes` is written beside the others.

- [ ] **Step 1: Write the texts.**
- [ ] **Step 2: Run `nix flake check` detached and read its log.**

Verify: every new subcommand and flag has its help; `nix flake check` passes.

### Part 3: weforge-method, the build on main

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 3.1 to 3.6 in order, slung after part 2 has merged and
the Mayor has mailed that city-performance part 1's full reading has ended,
since its suite and builds load the machine. Its publish opens the patch and
does **not** merge it: the Mayor merges it as stage 1 (Task 5.2), after the
proving has passed on its head. The part is done when its patch is open with
every task's tests passing, the proving has passed on its head, and Task 5.2
has merged it.

**Requirements**

1. The routine can record main's own failures at a new base, compare them
   with the baseline, and fail a run on any test in a must-pass list.
2. The build takes upstream main at one commit, named in one file with its
   hash, commit date and next patch release; #7497 retires; `load-once` is
   rebased; the version is a pre-release of the next patch; the baseline is
   main's, each new line with its reason; the ADR and the ledger say so.
3. The native conversion returns the same `Bead` as BdStore's for every
   field, held by a test over fixtures of every case, and prepared for
   upstream.
4. Upstream's #7835 is carried as one patch with its own tests in the build's
   subset.
5. `spawn-storm-detect` runs clean on the build in both lanes, its cause
   found and fixed where it lives.
6. The weekly rebase's procedure is written in delivery, and every new
   patch's tests are in the build's subset.

#### Task 3.1: the routine for a new base

**Covers:** 1

**Files:**
- Create: `nix/gascity-must-pass.txt`
- Modify: `nix/gascity-series.sh` (`base`, `base-test`, the must-pass rule in
  `test`)
- Test: `tests/pack.rs`

Decisions 9 and 10. `base <commit>` clones upstream into a temporary
directory, prints `rev`, the NAR `hash` (`nix flake prefetch
github:gastownhall/gascity/<commit> --json | jq -r .hash`), `commitDate` and
`nextPatch`, and removes the clone. `base-test <dir>` checks out
`series-base` in a worktree beside `<dir>`, runs the suite there as `test`
does, and prints each failure the baseline lacks, exiting 1 when there is
one. `test <dir>` fails on a failing test named in the must-pass list, and on
a line in both files.

- [ ] **Step 1: Write the failing tests.**
  `the_must_pass_list_and_the_baseline_share_no_line`,
  `each_baseline_line_after_the_header_has_a_reason` (a `#` after the test's
  name), `the_routine_knows_base_and_base_test` (its usage names both).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `cargo test --test pack`.
- [ ] **Step 5: Commit.**

Verify: `cargo test --test pack` passes; `nix/gascity-series.sh base
e3a0d1b31` prints the four values (it reads upstream, writes nothing here).

#### Task 3.2: the build on main

**Covers:** 2

**Files:**
- Create: `nix/gascity-base.json`,
  `docs/adr/<next>-the-pack-builds-gas-city-from-upstream-main-rebased-weekly.md`
- Modify: `nix/gascity.nix`, `nix/gascity-series.txt`,
  `nix/gascity-load-once.patch` (by export), `nix/gascity-test-baseline.txt`,
  `flake.nix` (only where the version check needs it),
  `docs/upstream/departures.md`
- Delete: `nix/gascity-7497.patch`
- Test: `tests/pack.rs`

Decisions 9, 11 and 14. The commit is the newest main commit on the day the
task runs (`base` prints it). `nix/gascity.nix` takes Go 1.27.4 as it takes
1.26.10 today, by URL and SHA-256 from go.dev; its header says the series is
built against a commit of upstream main, rebased weekly (the operator's
decision of 2026-11-22), and that the return to releases is the operator's
when a release carries the lane and every patch. `vendorHash` is set from
the build's own mismatch message. The series file is `load-once`. The
baseline is recorded at the new base by `base-test`, every line with its
reason. The build's test subset is checked against main's tests by name, and
a renamed test is renamed in the subset. The ADR amends ADR 0034 as the
spec's "The records" says, and records this rebase's cost (the conflicts met,
the patches reworked, the hours) as the fork question's first measure. The
ledger: #7497's row is removed, with the reason in the commit message (main
carries it); a row for the build itself, as the spec's "The records" gives
it; the load memo's row unchanged.

- [ ] **Step 1: Write the failing tests.**
  `the_base_file_names_a_rev_a_hash_a_date_and_a_patch`,
  `the_series_no_longer_names_7497`,
  `the_adr_on_main_is_found_by_its_title`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the base file and the build's changes.**
- [ ] **Step 4: Rebase `load-once` in the checkout.**
  `nix/gascity-series.sh checkout /var/mnt/scratch/gc-main-lane/series` on
  the new base fails at `load-once` where it conflicts; resolve in the
  checkout, keep the patch's intent and its tests, `git am --continue`, and
  export.
- [ ] **Step 5: Record main's baseline.**
  `nix/gascity-series.sh base-test /var/mnt/scratch/gc-main-lane/series`
  detached; investigate each new failure; write each line with its reason.
- [ ] **Step 6: Run the routine's test.**
  `nix/gascity-series.sh test /var/mnt/scratch/gc-main-lane/series`
  detached.
- [ ] **Step 7: Write the ADR and the ledger.**
- [ ] **Step 8: Run the tests and see them pass.**

Verify: `cargo test --test pack` passes; `nix build .#gc-unwrapped` builds and
`result/bin/gc version` prints `1.5.2-main.<date>+load-once`; the routine's
test passes on a fresh checkout; an export after a checkout changes no file.

#### Task 3.3: `native-reads`

**Covers:** 3

**Files:**
- Modify (in the routine's checkout): `internal/beads/native_dolt_store.go`
  (`beadFromNativeIssue`, `nativePriorityFromIssue`)
- Test (in the routine's checkout): `internal/beads/native_bead_conformance_test.go`
- Modify: `nix/gascity-series.txt`, `nix/gascity-native-reads.patch` (by
  export), `nix/gascity.nix` (the subset), `nix/gascity-must-pass.txt`,
  `docs/upstream/departures.md`, `docs/upstream/gascity-native-reads.md`

Decision 12. The patch's subject is `beads: return the same Bead from native
and bd reads (#9385)`. Upstream tests that assert the old nil P2 from the
native path are changed to the new value, each named in the commit message.
The upstream document gains its reproduction (the new test failing on the
base), its patch, the pull request's text, and is put to a cold review by a
session that wrote none of it; the review's result sets its state in the
README's table. The ledger's row: `native-reads`, the pack, the reason, and
retired by upstream's fix of #9385.

- [ ] **Step 1: Write the failing tests in the checkout.**
  `TestNativeAndBdStoreReturnTheSameBead` and `TestBeadFieldsAreAllCompared`.
- [ ] **Step 2: Run them and see them fail.**
  `go test ./internal/beads -run 'TestNativeAndBdStoreReturnTheSameBead|TestBeadFieldsAreAllCompared'`.
- [ ] **Step 3: Write the fix.**
- [ ] **Step 4: Run them and `./internal/beads/...` whole and see them pass.**
- [ ] **Step 5: Commit, export, and add the tests to the subset and the
  must-pass list.**
- [ ] **Step 6: Complete the upstream document and put it to its cold
  review.**
- [ ] **Step 7: Write the ledger's row.**

Verify: the named tests pass; the routine's test passes; `nix build
.#gc-unwrapped` builds with the new subset.

#### Task 3.4: `7835`

**Covers:** 4

**Files:**
- Modify (in the routine's checkout): the files #7835's diff changes
- Modify: `nix/gascity-series.txt`, `nix/gascity-7835.patch` (by export),
  `nix/gascity.nix` (the subset), `nix/gascity-must-pass.txt`,
  `docs/upstream/departures.md`

Decision 13. Where #7835's diff does not apply to the base, the task resolves
it in the checkout, keeping its tests, and names the resolution in the commit
message. The ledger's row: `7835`, the pack, upstream's one-shot opens
spending the recover rung (#9173), retired by #7835's merge.

- [ ] **Step 1: Apply #7835's diff in the checkout and commit it.**
- [ ] **Step 2: Run its tests and `./internal/beads/...` and the `cmd/gc`
  tests its diff names, and see them pass.**
- [ ] **Step 3: Export, and add its tests to the subset and the must-pass
  list.**
- [ ] **Step 4: Write the ledger's row.**

Verify: #7835's named tests pass in the checkout and in the build's subset;
the routine's test passes.

#### Task 3.5: `spawn-storm-detect` on main

**Covers:** 5

**Files:**
- Where the cause is in Gas City's code: modify the embedded core pack's
  script or the command it reads in the routine's checkout, and
  `nix/gascity-series.txt`, `nix/gascity-spawn-storm.patch` (by export),
  `docs/upstream/departures.md`, a new `docs/upstream/gascity-spawn-storm.md`
- Where it is the city's: the file of the city's configuration that holds
  it, recorded for the Mayor, since the city's files are not this
  repository's

Row 9. In a scratch city made with `gc init` on the build, holding no copy of
a store, with its own `GC_HOME`, supervisor and ports, after step 0's safety
checks: create beads at P2 and at other priorities, one with
`metadata.recovered`, run `gc ready --unassigned --json` lane on and lane off,
and run the order's script as the supervisor runs it, with the order's
environment (`gc order show spawn-storm-detect`). The cause is the first
difference that explains the message: the output's form, its size, its
encoding, an environment the order's PATH lacks, or the script's check. The
fix lives where the cause is. An upstream fault is written up in the
README's form for the Mayor to post.

- [ ] **Step 1: Make the scratch city and run the safety checks.**
- [ ] **Step 2: Reproduce the rejection.**
- [ ] **Step 3: Find the cause and write the fix where it lives,** with a test
  in the file it joins where the fix is Gas City's.
- [ ] **Step 4: Show the order runs clean in both lanes,** and that its seen
  file holds the beads' real `updated_at` values with the lane on.
- [ ] **Step 5: Commit, export where it is a patch, and write the ledger's row
  and the upstream document.**
- [ ] **Step 6: Remove the scratch city.**

Verify: the order exits 0 twice in each lane in the scratch city; its seen
file's times match `bd show --json`'s `updated_at` for each bead; the
routine's test passes where a patch was added.

#### Task 3.6: the weekly rebase's procedure

**Covers:** 6

**Files:**
- Modify: `docs/delivery.md`, `nix/gascity.nix` (the subset, if a task above
  left a test out)

`docs/delivery.md`'s section on a Gas City bump gains "The weekly rebase", as
the spec's "The weekly rebase" gives it: once a week, after the move's stage 2
has its judged reading; `base` for the newest main commit; the base file
written; `checkout`; conflicts resolved in the checkout; `base-test` and each
new failure justified or the week refused; `test`; the build; the proving's
weekly form; the delivery, under "Readings, deploys and lane changes". The
week is refused, and goes to the operator through the liaison, when it raises
`deps.env`'s bd floor or the beads library's version in `go.mod`, or when the
proving finds a schema change; a week that changes only the Go version is
delivered as usual unless its proving finds that it changes what the way back
reads. A refused week is recorded on a bead labelled `gc-main-lane`; two in a
row go to the liaison. Each week's bead records the cost; three conflicting
rebases in a row go to the operator through the liaison with the costs. A
week that fails its reading is turned back by the revert of `nix/` to the
week before, delivered the same way.

- [ ] **Step 1: Write the section.**
- [ ] **Step 2: Run `nix flake check` detached and read its log.**

Verify: `nix flake check` passes.

### Part 4: pentaxis93-nix-config, the unit's settings

pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`, public, default
branch `main`. Not a rig: the Mayor charges a hand with this part by the
planning moment's form, the hand working alone in a worktree of that
repository, beside part 3. Its merge is delivered with stage 1's deploy
(Task 5.2), and not before, so that the lane's file and the main build reach
Babbie together. The part is done when its patch is open and reviewed, and
Task 5.2 has merged and delivered it.

**Requirements**

1. The supervisor's unit reads an optional environment file for the lane.
2. The metrics opt-out is in the unit's environment and the machine's.
3. The weforge-method input names part 3's merge at stage 1.

#### Task 4.1: the lane's file and the metrics opt-out

**Covers:** 1, 2

**Files:**
- Modify: `modules/gascity.nix`

Decisions 15 and 17. `serviceConfig.EnvironmentFile =
"-%h/.config/gascity/lane.env"`, with a comment that says what the file holds,
that it is absent with the lane off, and that the lane is changed by the file
and a restart, never by a deploy. `serviceConfig.Environment` gains
`DO_NOT_TRACK=1` and `GC_DISABLE_USAGE_METRICS=1`, and
`environment.variables` the same, each with the operator's decision of
2026-11-22 as its reason. Where the city-scope fix for the metrics opt-out
already merged these, the task keeps theirs and adds only the file.

- [ ] **Step 1: Write the module's change.**
- [ ] **Step 2: Run the repository's checks.**

Verify: the repository's checks pass, and Babbie's built system's
`gascity.service` user unit holds the `EnvironmentFile` and both variables.

#### Task 4.2: the input at stage 1

**Covers:** 3

**Files:**
- Modify: `flake.nix`, `flake.lock`

At Task 5.2, the `weforge-method` input's `rev` is set to part 3's merge and
the lock updated, as delivery's step 1 has it.

- [ ] **Step 1: Set the input and update the lock.**
- [ ] **Step 2: Run the repository's checks.**

Verify: the repository's checks pass, and the built system's `gc version`
equals `nix build <weforge-method at the merge>#gc-unwrapped`'s.

## Beside the parts: the proving

Carried by a hand the Mayor charges, working alone in weforge-method, in
scratch cities under `/var/mnt/scratch/gc-main-lane/proving/`, at the times
the Mayor gives, so that no scratch city loads the machine during a reading.
It runs on part 3's published head and with part 4's settings as the scratch
supervisor's environment. Its outcome is a record merged to weforge-method,
`docs/evidence/2026-11-gc-main-lane-proving.md`, with each check's result,
and the go or no-go for stage 1 mailed to the Mayor.

**Its safety contract** is the spec's: step 0's scripts and checks
(`/var/mnt/scratch/city-performance/proxied-native/bin/`), adapted in the
spec's three ways and no others, each check's output kept in the hand's
notes before its city starts.

**Its checks** are the spec's fourteen, each run with the pass condition the
spec gives it. The plan fixes what the spec leaves to it:

- Check 1 runs on copies holding every case of Decision 12's fixtures: the
  hand finds a bead of each case in the copies, and where a case has none,
  creates one in the copy with `bd` and says so.
- Check 2's hub is `/var/mnt/scratch/gc-main-lane/proving/hub`, a bare
  directory each scratch store's remote names by a `file://` URL.
- Check 3's bead is one the hand creates in the city store's copy for the
  check.
- Check 6's event log is the live log's size, made by copying the live
  `events.jsonl` into the scratch tree with `cp --reflink=auto`, which stays
  there and is removed with the city.
- Check 11 runs each named program by its own command against the scratch
  city, comparing its output's form with its tests' fixtures.
- Check 14 uses Decision 16's procedure for the proving's session, and records
  whether a hook started after `set-environment` carries the variable.

**The weekly form**, which Task 3.6's procedure names, is checks 1, 3, 8 to 13,
and the others where the week's diff touches what they test, judged on the
diff's files.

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
2. Stage 1 delivers main with the lane off, and its reading is judged.
3. Stage 2 turns the lane on, and its reading is judged with the live
   comparison.
4. The record of R1 and R2 is committed and reported to the liaison for the
   operator.

#### Task 5.1: before stage 1

**Covers:** 1

Decisions 5, 17, 18 and 19. Once the proving has passed and part 1's reading
has ended: R0's patrol figures by `weforge-benchmark ticks` over R0's window;
C0 by `weforge-benchmark counts --city ~/cities/weforge --minutes 60` at
normal load, read-only, with no reading running; the GC root and the
generation's number; the cache entries and the two lock tables copied aside;
the saved usage preference set to disabled by `gc`'s own opt-out. Each is
recorded on the epic without a store ID.

Verify: the epic holds R0's patrol median and p95, C0's two rates, the
generation's number, the copy's listing and the preference's new state.

#### Task 5.2: stage 1

**Covers:** 2

Labelled `deploy`. Under delivery's "Readings, deploys and lane changes":
the benchmark's order suspended and the lock read; the liaison told; part 3's
patch merged; part 4's Task 4.2 made and both merged; the deploy, run from
Oreb or Mani as delivery's step 2 has it; the pin left to move by itself; the
order resumed once the supervisor is up, its start-up sweep has ended and the
pin is level. A stop rule from here on is acted on by the spec's table.

Verify: `gc version` on Babbie prints `1.5.2-main.<date>+...`; the
supervisor's environment has no `GC_BEADS_PROXIED_NATIVE` and has both
metrics variables; `gc weforge-method pin --check` prints `level:`.

#### Task 5.3: stage 1's reading

**Covers:** 2

R1, started by the benchmark's trigger on the new side. The Mayor judges it by
the spec's "Stage 1 passes, against R0 and C0" and records each line's result
on the epic. A failing gate takes the city back to 1.5.1 by the spec's way
back, and the return goes to the operator through the liaison with its cause
and what it would take to go forward. A reading that cannot be judged is
arranged again.

Verify: the epic holds R1's side, each gate's result, and the verdict.

#### Task 5.4: stage 2

**Covers:** 3

Labelled `deploy`. Under delivery's "Readings, deploys and lane changes": the
order suspended and the lock read; the liaison told; `GC_BEADS_PROXIED_NATIVE=1`
written to `~/.config/gascity/lane.env`; `systemctl --user restart
gascity.service`; Decision 16's procedure for every standing session; the
order resumed once the supervisor is up and its start-up sweep has ended.

Verify: the supervisor's environment holds `GC_BEADS_PROXIED_NATIVE=1`; every
standing session's environment matches; the benchmark's side reads
`lane=on`.

#### Task 5.5: stage 2's reading

**Covers:** 3

R2, started by the trigger on the new side. During it, once, with the
Mayor's leave, the live comparison: the proving's check 1 commands run
read-only against the live city, lane on and lane off, compared per id over
the ids whose `updated_at`, as bd reads them, is the same in both runs. The
Mayor judges R2 by the spec's "Stage 2 passes, against R1". A failing gate
turns the lane off by the way back and comes to the liaison for the operator.

Verify: the epic holds R2's side, each gate's result, the comparison's count
of ids compared and differing, and the verdict.

#### Task 5.6: the record

**Covers:** 4

A hand the Mayor names commits `docs/evidence/2026-11-gc-main-lane.md` to
weforge-method from R1's and R2's kept results, C0 and R0's patrol figures:
each gate's result, what each stop rule saw, the counts, the trigger mix, the
fallbacks and #9206's forks, and the spec's "What the move achieved" with R2
against R0 and C0. It holds aggregates and chosen examples, passes
`weforge-evidence-check`, and is read for store IDs, private paths, command
arguments and record text before it is committed. The Mayor reports it to the
liaison for the operator.

Verify: the record is merged; the liaison has the report.

### Part 6: weforge-method, after the move

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Task 6.1, slung once Task 5.5 has judged stage 2 passed. It
changes `nix/`, so its delivery is a deploy before the pin moves. With it the
weekly rebase begins, on the day the Mayor chooses.

**Requirements**

1. Installs take the lane through the factory's wrapper by default, as
   Babbie runs it, and an explicit setting in the account still wins.

#### Task 6.1: the wrapper's lane

**Covers:** 1

**Files:**
- Modify: `nix/gc-wrapper.sh`
- Test: `tests/pack.rs`

The wrapper gains `: "${GC_BEADS_PROXIED_NATIVE=1}"` beside its other
defaults, and exports it, with a comment naming stage 2's verdict and that the
release ships the configuration Babbie runs (weforge-commons ADR 0025). Its
test runs the built wrapper with a fake binary that prints its environment.

- [ ] **Step 1: Write the failing tests.**
  `the_wrapper_sets_the_lane_by_default` and
  `an_explicit_empty_lane_in_the_account_wins`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass, and run `nix flake check`
  detached.**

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
| 2 | part 1 merged |
| 3 | part 2 merged; the Mayor's mail that city-performance part 1's full reading has ended |
| 4 | this plan merged; runs beside part 3 |
| The proving | part 3's patch open with its tasks done; part 4's patch open |
| 6 | the proving passed (5.1 to 5.6 chained) |
| 7 | Task 5.5's verdict that stage 2 passed |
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
  to releases.

**Left to the Mayor, as the spec lists it, and where each falls here.**

| The spec's line | Where it falls |
| --- | --- |
| When each stage opens, each restart and deploy, telling the liaison, and the benchmark's order around each | Tasks 5.2 and 5.4, under delivery's new section (Task 2.5) |
| The proving's scratch cities, and the weekly rebase's day and heavy work | The proving; part 6 |
| C0, and the live comparison during R2 | Tasks 5.1 and 5.5 |
| The saved usage preference set to disabled | Task 5.1 |
| Each upstream filing | The two documents of Decision 20, and those Tasks 3.3 and 3.5 complete |

## The review's round

Filled in after the plan's two reviews.
