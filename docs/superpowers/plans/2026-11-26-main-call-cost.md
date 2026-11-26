# main-call-cost: implementation plan

Date: 2026-11-26. Status: planned by the hand the Mayor charged on
2026-11-26, from the approved spec, after the reads the spec leaves to the
plan ([What the plan established](#what-the-plan-established)), and revised
from its outside review ([The review's round](#the-reviews-round)).
Slug: `main-call-cost`.
Home: weforge-method, one part.

**Spec:** `docs/superpowers/specs/2026-11-25-main-call-cost-design.md` (weforge-method), cited as "the spec".

> **For agentic workers:** part 1 is a weforge-method rig part, in the form
> `gc weforge-method derive` reads, so that the Mayor can make its beads. Its
> tasks are measurements, a record and drafts, not code for the city, and the
> spec gives them to one hand working alone ("Phases"): the windows, the
> questions to the Mayor before each heavy run and the scratch cities need one
> session that holds them in order. The Mayor charges a hand with the part's
> tasks; the convoy is not slung to the pool. derive carries each task's
> section as its bead's brief, without its `- [ ]` lines: the hand reads this
> plan's Global Constraints and every Decision its brief names, here, before
> it starts a task. Each checkbox line is a one-line title, and its
> instruction follows it on lines of its own, so that it survives in the
> brief.

**Goal:** a record, `docs/evidence/2026-11-main-call-cost.md`, that says what
upstream Gas City main costs the city on a quiet machine, cause by cause, how
much of stage 1's gap from 1.5.1 each cause explains, and where each fix
belongs, with the upstream reports drafted for the Mayor to post and the
city's fixes proposed as changes.

**Architecture:** the work runs in two phases (the spec's "The causes"). The
first needs no scratch city: it copies the live record aside, reads both
lines' code, builds the four `gc` binaries, times `gc version` on them, reads
stage 1's ledgers, traces and journal for causes 2, 3 and 4, and reads cause
5's intent and the city's formulas. A logger of the machine's CPU counters
runs from the first task to the last timing, so that the second phase begins
knowing when windows pass. The second phase adapts the comparison's scripts
and proves them on a fixture, then runs scratch cities two at a time, the
patched pair first, then the bare pair for each probe that regresses. One
harness times every call. The record decomposes each failed measure in log
ratios (Decision 12), with bare `bd show` as the calibration row.

**Tech Stack:** Gas City v1.5.1 (`4f698fe2`, Go 1.26.10) and upstream main
at `ffd9f6b0c` (Go 1.27.4), each bare and with the city's series, built from
weforge-method's `nix/gascity.nix`; bd 1.3.2 and Dolt 2.6.2 as
`nix/beads.nix` pins them; tmux 3.6a; Python 3 for the harness and the
analysis, run with `-I`, standard library only; `strace` from the
supervisor's tool directory; Go's own `pprof` through the Go toolchain the
flake exports (`.#gascity-go-main`, `.#gascity-go-release`); Radicle for the
record's patch.

## The order

The tasks run in their numbers' order, each after the one before it. The
logger of Task 1.1 runs from Task 1.1 until Task 1.13 has taken its last
timing, the replay's among them. Tasks 1.1 to 1.6 are the first phase and start no scratch city; Tasks
1.7 to 1.12 are the second; Task 1.13 checks newest main, decides the replay
and decomposes; Tasks 1.14 and 1.15 write and open the record.

Every heavy run is the Mayor's to place (Global Constraints), and the hand
asks before each one. [What the Mayor places](#what-the-mayor-places) lists
them with their rough lengths.

**Stops.** Each deadline of Decision 4 that passes, a safety check that
fails (Decision 15), and Task 1.6's verdict below its bound stop the work
where it stands. A stop runs the teardown of Decision 15 at once, writes the
bead's note, and brings the figures to the liaison; nothing resumes until the
liaison answers.

## Global Constraints

Every task carries these, by reading them here.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "The windows"", means that
  passage, read there whole; the brief and the Decisions win where they are
  more exact. A brief that names "Decision <n>" means that entry of
  [Decisions this plan makes](#decisions-this-plan-makes).
- **The live city is only read.** No `gc`, `bd` or `dolt` command runs
  against the live city, its stores or its supervisor, apart from the hand's
  notes on its bead, its mail, and a read-only `gc bd show` of gc-main-lane's
  epic and owner-merge's epic with their comments. Its files are read only at
  the paths the spec's "The ground" names, and copied with
  `cp --reflink=auto` before they are read at length. Nothing deploys a main
  binary or points the live supervisor at one.
- **Every scratch command runs through `bin/in`** (Decision 3), even `gc
  version`, since the proving's `gc version` from a bare shell wrote into the
  live `GC_HOME`. `bin/in` puts the scratch city's own `bin/` first on `PATH`,
  so that a child's `gc`, `bd` and `tmux` are the city's, and refuses to run
  if any of the three resolves elsewhere.
- **The comparison's safety contract holds whole** for every scratch city
  (the spec's "The ground"), checked by Decision 15's checks, which fail
  closed: a check that does not pass stops the start.
- **At most two scratch cities run at once.** A pair is torn down by Decision
  15 before the next pair starts.
- **Nothing heavy during a reading, and the Mayor places each heavy run.** A
  Nix build of `gc` (which runs its line's declared check phase on the remote
  builder), a scratch restore, a scratch city's start, `nix flake check` and
  the replay run only when no benchmark reading of the live city is being
  timed, and the hand asks the Mayor before each, by mail, naming the run and
  its rough length. No probe window starts while a reading is timed. A heavy
  run is started detached (`setsid -f nohup ... > <log> 2>&1 < /dev/null`),
  since a tool call ends after ten minutes, and read from its log's end;
  `free -m` first, and stop below 2 GiB available. One Nix command at a time.
- **Nothing outward.** Nothing is posted, filed or commented upstream by the
  hand. Upstream's repository and tracker are read only: a clone, `gh` reads.
  The drafts go in the record for the Mayor to post under the operator's
  standing decision of 2026-11-16.
- **Public text holds nothing private.** The record, the drafts, every
  commit message, bead note and mail name the change by its slug, never by a
  store ID; name no host path of the operator's home beyond what the
  repository already names; hold no bead's content and nothing of the
  operator's own record. Raw logs, traces, profiles and listings stay under
  `/var/mnt/scratch/main-call-cost/`. The record holds aggregates and chosen
  examples and passes `weforge-evidence-check` before it is committed.
- **Find and report only.** No fix is made, to upstream, the series or a
  pack. The scratch-only profiling patch of Decision 2 is a measuring tool,
  never carried, and is quoted in the record's method.
- **Every figure is reproducible from the scratch tree.** Each counted figure
  in the record comes from a script under `/var/mnt/scratch/main-call-cost/bin/`
  run on the raw logs there, and the record names the script.
- **A failed call is kept, never counted.** A call that exits nonzero or
  times out stays in the logs with its output and enters no median; each
  figure gives its count of failed calls beside it.
- **Every rule is given with its reason,** in the style of the repository's
  records, written with the pack's documentation skill
  (`weforge-method.documentation`). No em-dashes in any text.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows.
- The hand writes a note on its bead at the end of each task: what was done,
  the figures it produced, and what comes next.

## Review Focus

What the spec implies that no check catches by itself; each line is the
reviewer's of the task that owns it.

1. **The two builds of a pair are measured alone.** One call at a time, the
   order rotated each round; never both at the same moment (Task 1.9).
2. **A window counts only on its gate,** computed from the CPU counters at
   its own boundaries, and a per-call window with a patrol cycle inside it is
   not counted (Decision 4, Tasks 1.9, 1.10).
3. **The residual is a residual.** Each share is estimated from its own
   evidence before the residual is computed; the calibration row is named as
   such, and no other row's share is set from the gap it explains (Task
   1.13).
4. **The suspects are answered by name**, each with a share, "not it" or
   "inconclusive", and the three clocks kept apart (Tasks 1.9, 1.13).
5. **Bare against bare stands behind every upstream cost report** (Tasks
   1.12, 1.14).
6. **The formula list is whole**: every formula in the city's packs that
   takes an input convoy is read, and each is listed as reached or not, with
   the step that shows it (Task 1.5).
7. **Nothing reaches the live city**: Decision 15's checks pass before every
   scratch start, and `bin/in` refuses a wrong path (Tasks 1.7, 1.8).

---

## What the plan established

Each row is a fact the plan rests on, read on 2026-11-26 in weforge-method at
the spec's commit `7ff4a30a` (rebased onto `main` at `443200f3` as `10edce45`,
with no change to `nix/`, `flake.nix` or `flake.lock`), in the scratch
checkouts named, and from the live city's files, read only.

| # | What | Where it was read |
| --- | --- | --- |
| 1 | The branch's `.#gc-unwrapped-main` evaluates to stage 1's own derivation, `9r4iqmjr...-gascity-1.5.2-main.20261123+load-once.hook.native-reads.7835.spawn-storm.drv`, the one the comparison built: no file of its build changed between stage 1's commit `66547cf8` and the branch. Its output is no longer in the store, so it is built again. | `nix eval .#gc-unwrapped-main.drvPath`; `git diff 66547cf8 HEAD -- nix/ flake.nix flake.lock` |
| 2 | The live supervisor runs `/nix/store/n7xsy840...-gascity-1.5.1+7497.load-once.hook/bin/gc` (the benchmark's deploy side). The branch's `.#gc-unwrapped-release` is `/nix/store/cnhjm2s5...-gascity-1.5.1+7497.load-once.hook`, of the same version and size, whose binary's content differs; the live one has no deriver recorded. | `.gc/runtime/packs/weforge-method/benchmark/trigger.json`; `sha256sum` of both |
| 3 | `nix/gascity.nix` builds each line with `patches` from its series and a `checkPhase` that runs the series' own `go test` selections. The series' patches touch no `go.mod` or `go.sum`. `gc version` reads the line's base and the series' names. Main's base is `ffd9f6b0cb6871483508735248cad3d83a44f69e` (`nix/gascity-main/base.json`). `gc`'s Nix builds run on the remote builder `/etc/nix/machines` names, so Babbie carries their copying and evaluation, not their compile. | `nix/gascity.nix`; the comparison's `build-main.log` |
| 4 | `GC_LOAD_COUNT=1`, which prints an invocation's real config loads to standard error at exit, and `GC_NO_LOAD_MEMO=1`, which keeps the memo empty, come from the `load-once` patch alone: the bare builds have neither. | `nix/gascity-load-once.patch`, `nix/gascity-main/gascity-load-once.patch` |
| 5 | Neither line has a CPU-profile hook in `gc`. Both lines' `cmd/gc/main.go` read `func main() { os.Exit(mainExitCode(os.Args[1:], os.Stdout, os.Stderr)) }`. | `/var/mnt/scratch/gascity-src/gascity` (v1.5.1), `/var/mnt/scratch/gc-main-lane/series` (main with the series) |
| 6 | The benchmark's probes are `gc --city <c> version`, `gc --city <c> bd show <bead> --json`, `bd show <bead> --json` in the city's store, `gc --city <c> events --seq`, `gc --city <c> events --type bead.updated --since 2m` and `gc --city <c> weforge-method capacity`, the capacity card every third round. | `src/benchmark/reading.rs` |
| 7 | Stage 1's two reading files are `.gc/runtime/packs/weforge-method/benchmark/readings/2026-11-24T19:31:49Z.json` (R1, tick median 46.5 s) and `2026-11-24T22:41:52Z.json` (the repeat, 48.0 s). Each holds `measures` (count, median, p95 per probe) and `ledger` (claims, claim latency, supervisor bd reads, writes, SQL and show queries per minute, coordination CPU, wait share). The same directory holds a reading every 15 to 20 minutes on 1.5.1 from 2026-11-22 to 2026-11-24 18:25Z and from 2026-11-25 04:51Z on, each with its ledger. | the directory's files |
| 8 | The reconciler's trace keeps every day since 2026-11-03 under `.gc/runtime/session-reconciler-trace/segments/2026/11/<dd>/`. The supervisor's journal, from the user unit `gascity.service`, reaches back to 2026-11-13 and holds 96.8 MB. The live event log, `.gc/events.jsonl`, is 206 MB and begins at seq 505113 on 2026-11-21; it rotated on 2026-11-14 and 2026-11-21, so the main boot's span may be archived as `events.jsonl.archive-<date>-seq-<a>-<b>.gz` by the time it is copied. | `ls`; `journalctl --user --disk-usage`; the log's first line |
| 9 | v1.5.1's `nudge-on-route.sh` reads `gc events --type bead.updated --since "$LOOKBACK"`. Main's reads `gc events --since "$WINDOW"`, every type, with `WINDOW` from `GC_NUDGE_ON_ROUTE_WINDOW` or `GC_NUDGE_ON_ROUTE_LOOKBACK`, default `1h`; it passes the read through `jq` for the newest seq, the oldest seq and the pairs, runs `jq` twice per pair against the dedup state, and writes its high-water mark (`nudge-on-route-seq`) and its state (`nudge-on-route-state.json`) only after the loop over the pairs. A pair's nudge first lists the target's active sessions with `gc session list`. Both orders are `trigger = "event"`, `on = "bead.updated"`. | both lines' `internal/bootstrap/packs/core/` |
| 10 | Main's `skipDoneWorkflow` (`cmd/gc/cmd_hook_claim.go:2536`) closes a workflow root and every open or in-progress step under it with `gc.outcome=skipped` and the close reason `hook --claim: input convoy work already terminal; nothing to do`. It is called from `cmd/gc/hook_claim_input_purge.go:314` and `cmd/gc/claim_class_route.go:846`, and `internal/sourceworkflow/sourceworkflow.go:79` names it. v1.5.1 has none of it. The series checkout holds main as one flattened commit ("Gas City, the base tree"), so upstream's history for the rule is read from a clone. | the series checkout; the v1.5.1 checkout |
| 11 | The comparison's scripts are under `/var/mnt/scratch/gc-main-lane/compare/bin/`. `in` runs a command in a city's own environment with the city's `bin/` first on `PATH`; `mkcity.sh` builds a city at `<tree>/<name>/{city,src,gchome,home,run,tmux,tmp,bin}` from the live config and restored stores; `restore.sh` restores the five stores' newest backups into an existing `<tree>/restore/`; `checks-pre.sh` and `checks-post.sh` print their checks' output and do not fail on a failed check. `analyze.py` reads the comparison's own logs. The proving's mended tmux shim is `/var/mnt/scratch/gc-main-lane/proving/bin/tmux-shim.sh`. A restore took about two minutes. | the scripts; their `restore.log` |
| 12 | The live city's `city.toml` sets `patrol_interval = "60s"`; Gas City's default is 30 s. | `city.toml`; upstream `internal/config/config.go` |
| 13 | Babbie has ten CPUs and 32 GB. At 17:30Z on 2026-11-26 a ten-second sample read 15.0% steal, 32.5% busy and a load of 13.7, which the spec's gate refuses. `/var/mnt/scratch` has 17 GB free. | `/proc/stat`, `/proc/loadavg`, `free -m`, `df -h` |
| 14 | The benchmark's reading of the current side is judged (2026-11-26T03:10:27Z), so its trigger starts no new reading for a week unless the side changes; a metal-1 deploy that would change it is held. weforge-infra's `tests/run` on metal-1 raises Babbie's steal to 30 to 50% while it runs, and github-mirrors part 2's workers run it at times. | the Mayor's charge |

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every task
can carry them. Each has its reason.

### 1. The four builds and where each comes from

All under `B=/var/mnt/scratch/main-call-cost/builds`, each with its binary at
`$B/<name>/bin/gc`:

| Name | Build | From |
| --- | --- | --- |
| `release-city` | `1.5.1+7497.load-once.hook`, as the city runs it | the live binary of row 2, copied to `$B/release-city/bin/gc` |
| `main-stage1` | `1.5.2-main.20261123+load-once.hook.native-reads.7835.spawn-storm` | `nix build .#gc-unwrapped-main -o $B/main-stage1` in the clean worktree (row 1) |
| `release-bare` | `1.5.1+bare` | `nix build --impure -o $B/release-bare --expr 'import /var/mnt/scratch/main-call-cost/bin/bare.nix { repo = /var/mnt/scratch/main-call-cost/src; line = "release"; }'` |
| `main-bare` | `1.5.2-main.20261123+bare` | the same with `line = "main"` and `-o $B/main-bare` |

The branch's release output is copied too, to `$B/release-branch/bin/gc`, to
be timed beside `release-city` (Task 1.3).

The city's 1.5.1 is the binary the live city runs, not the branch's release
output, because the spec measures "1.5.1 as the city runs it" and row 2 shows
the two differ in content. Task 1.3 says whether they are level. The patched
release's profiling build (Decision 2) is necessarily from the branch's
expression, and the record says so beside its profile.

`/var/mnt/scratch/main-call-cost/src` is a clean worktree of the branch at the
spec's commit, made with `git worktree add`, so that the flake reads a
committed tree. `bin/bare.nix` is the same expression without its patches, as
the spec's "The builds" asks. It skips the check phase, since the series'
tests are what it runs and the bare tree has none of them, and it renames the
version so that `gc version` tells a bare binary from a patched one. Its
`base` argument builds another main commit for Decision 13, with every stamp
of the binary's identity (the version, `main.commit`, `main.date` and the
metrics tag) moved to that commit:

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

Task 1.3 checks each built binary's `gc version` line against the table
before anything is timed on it.

### 2. The CPU profile

A profiling build adds one scratch-only patch, `bin/cpuprofile.patch`, to the
build it profiles, and nothing else. It is made in a throwaway copy of each
line's tree with `git diff`, and quoted in the record's method. It changes
`cmd/gc/main.go` alone, the same on both lines:

```go
import "runtime/pprof" // added to the import block

func main() {
	os.Exit(func() int {
		if path := os.Getenv("GC_CPUPROFILE"); path != "" {
			if f, err := os.Create(path); err == nil {
				if pprof.StartCPUProfile(f) == nil {
					defer func() { pprof.StopCPUProfile(); _ = f.Close() }()
				}
			}
		}
		return mainExitCode(os.Args[1:], os.Stdout, os.Stderr)
	}())
}
```

The profile starts in `main`, after package initialization, so it does not
see the binary's start; that suspect is read by `inittrace` alone (Decision
11). The bare profiling builds are `bin/bare.nix` with
`extraPatches = [ ./cpuprofile.patch ]` and `suffix = "bare-prof"`; the
patched ones are the line's own build with the patch appended, built by the
same file with `keepSeries = true`, `extraPatches = [ ./cpuprofile.patch ]`
and `suffix = "series-prof"`. A profiling binary is a
client only: it calls the pair's running city, whose supervisor stays on its
own build. A short call yields few samples at pprof's 100 Hz, so each probe's
profile is 200 calls' files merged by `go tool pprof -top -nodecount=40
<files>`. Profiles are taken outside the counted windows, since the profiler
costs time of its own, but under the gate. Bare `bd show` is not `gc`: if it
regresses, it is not profiled, and the record says so.

### 3. The scratch tree and its environment

Everything lives under `T=/var/mnt/scratch/main-call-cost`, in the
comparison's layout so that its scripts carry over:

```text
bin/        this plan's scripts, and the comparison's as Task 1.7 adapts them
builds/     the builds of Decision 1, and the profiling ones
copies/     the live record's copies (Task 1.1)
restore/    the stores' restore (restore.sh's tree)
a/, b/      the pair that runs, each {city,src,gchome,home,run,tmux,tmp,bin}
stock-a/, stock-b/  the stock cities of Task 1.12
none/       the environment for a call with no city (gc version)
logs/       raw logs: the gate logger, the harness, every heavy run
logs/calls/ one stdout and one stderr file per call
notes/      the safety checks' outputs and the hand's working notes
src/        the clean worktree of Decision 1
upstream/   a read-only clone of upstream Gas City
```

`bin/in <name> <command...>` is the comparison's `in`, its tree changed to
`$T` and its tool directory to the supervisor's current one (read from the
live unit's `PATH` at Task 1.7, never hard-coded): it runs in `$T/<name>/city`
under `nice -n 19 ionice -c3 env -i` with `PATH=$T/<name>/bin:<tools>`,
`HOME`, `GC_HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` all under
`$T/<name>`, and `DO_NOT_TRACK=1 GC_DISABLE_USAGE_METRICS=1`. It adds one
thing the comparison's lacked: before `exec`, it resolves `gc`, `bd` and
`tmux` on that `PATH` and refuses to run, exit 3, unless each is
`$T/<name>/bin/<tool>`. Each city's `bin/` holds its build's `gc` (a copy),
the bd logger shim and the mended tmux shim. `none` is a city directory with
no city: `$T/none/{bin,gchome,home,run,tmux,tmp}` and an empty `city/`.

### 4. The gate, the logger and the windows

`bin/gate.py` writes, every 10 s, one JSON line to `logs/gate.jsonl`: the
time and the raw cumulative counters of `/proc/stat`'s `cpu` line (user,
nice, system, idle, iowait, irq, softirq, steal) and `/proc/loadavg`'s
one-minute load. Raw counters, not shares, so that any span's figures come
exactly from the samples at its two ends. It starts in Task 1.1 at nice 19.

At a window's start and end, `bin/rounds.py` also reads the same counters and
the utime and stime of every long-lived scratch process (each supervisor, its
stores' Dolt servers, the logger), found by `pgrep -f $T/`. A window's
figures, over its own span: steal over all CPU time; busy (user, nice,
system, irq, softirq) less the CPU the window's calls spent (the harness) and
the long-lived scratch processes spent (the difference of their counters),
over the ten CPUs; and the highest one-minute load among the logger's samples
inside it. A window whose span has a gap of more than 20 s between logger
samples is refused as incomplete.

There are two kinds of window, each with its own rule:

- A **per-call window** passes when steal is under 5%, the busy figure is
  under 60%, and no load sample is 8 or more (the spec's "The windows"), and
  the trace shows no cycle of either city inside it. Ten rounds.
- A **tick window** passes on the same three figures; its cycles are what it
  measures, so the cycle rule does not apply. Twenty minutes, and six per
  condition, so that the bootstrap over windows has windows to resample.

A round runs the probe set once on each build of the pair, one call at a time,
in an order rotated each round: round `r` takes the sorted list of (probe,
build) pairs and starts at offset `r` modulo its length. The capacity card
runs in rounds 0, 3, 6 and 9 of a window, as the benchmark runs it every
third round, since it costs six seconds a call.

A window opens only when `bin/window.py --ready` finds that the last ten
minutes of `logs/gate.jsonl` pass the host's part of the rules (steal, busy
uncorrected, load), so that windows are spent where they can count. The
logger cannot see the scratch processes' share or the trace, so readiness is
the host's alone and stricter than acceptance; the cycle rule and the
correction for the scratch processes apply only when a window is accepted, by
its kind. A pair's per-call measurement needs thirty
counted windows: 300 calls of each probe on each build, and 120 of the
capacity card. The deadlines, each from the first window attempt of its task:
72 hours for the patched pair's per-call windows (Task 1.9), 72 hours for its
tick windows and script runs (Task 1.10), 48 hours for the bare pair and 24
hours for the stock cities (Task 1.12), 24 hours for newest main (Task 1.13),
and for the replay the length the hand gives when it asks the Mayor to place
it. A deadline that passes is a stop.

### 5. The harness

`bin/probe.py` runs one call and writes one JSON line to `logs/calls.jsonl`.
It is the only timer of every per-call figure.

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

`wait4`'s usage counts the call and every child it waited for, so `gc bd
show`'s `bd` is inside its CPU time. The harness is its call's subreaper, so
every descendant that is orphaned, even one that left the process group, is
its child, and it watches both the group and its children: it returns only
once the leader is reaped, the group is empty and no child is left. A
descendant that outlives its leader by a second makes the call a stray, and
a leader past its timeout makes it timed out; either way the group and every
child get SIGTERM, then SIGKILL once, five seconds later. If anything is
still left five seconds after that, the call is unkillable: the harness
exits, the window stops, and the city's teardown (Decision 15) runs. The timeouts are 60 s for a
probe, 120 s for the capacity card, and 300 s for a run of `nudge-on-route`.
`load_prefix` is the `load-once` patch's exact load line, read in Task 1.2. A
call is counted only with exit 0, no timeout, no stray and nothing
unkillable. The client's CPU (user and
system), the supervisor's CPU and the wall time are three separate figures
and are never added together.

### 6. The patrol in a per-call window

While per-call probes run, each scratch city's `city.toml` sets
`patrol_interval = "6h"`, past any window, and the city is restarted once to
take it. For cause 2's idle tick it is set back to `"60s"`, the live city's,
and the city restarted again. The trace is read at each window's end for any
cycle inside it.

### 7. The store server's share

`bin/bd-load.py <city> <rate> <mix>` drives the scratch stores with `bd`
calls at a steady total rate a minute, with Poisson arrivals and at most four
at once, at nice 19, in the mix of kinds the ledger gives, from C0's ledger
for the baseline and from the repeat's for stage 1's load. The ledger's
counts overlap: its show and query count is a part of its reads
(`src/benchmark/ledger.rs`). The load uses disjoint buckets: other reads
(reads less show and query), show and query, writes, and SQL, with any
further overlap Task 1.2 finds in the classifier subtracted the same way.
Other reads are `bd list --json` over the copy's beads, show and query are
`bd show <id> --json`, writes are `bd update <id> --set-metadata
main-call-cost.load=<n>` on beads the hand creates in the copy for the load,
and SQL is the `bd` form the classifier counts as SQL. The calls are spread
over the five stores in the proportions Task 1.4 reads from the trace and
journal for each kind; where those do not give them, equally, and the record
says so. It logs every call, and its achieved total rate and each bucket's
rate are checked against the target over each window, within 5%, or the
window is not counted.

Each timed probe that reads the store (`gc bd show`, `bd show`, the capacity
card) is timed under each load, 50 calls per probe per load in gated per-call
windows, on the `main-stage1` city of the patched pair: Decision 12 takes
main's quiet cost first and the conditions after it, on the build stage 1
ran. The store server's share of a probe is the log ratio of its medians
under the two loads. It is a share of timed measures only: a slower store
server does not make more processes, so no store share is applied to the bd
counts. For the tick, `main-stage1`'s idle tick is taken under each load in
a tick window (Task 1.10), and its log ratio is the tick's store share.

### 8. The event log's copy and nudge-on-route's timing

Task 1.2 first reads from both lines' code whether `gc events --since`, with
a supervisor running, reads the event log's file or the supervisor's memory,
and which command emits a `bead.updated` event that carries `gc.routed_to`
in a scratch city.

`bin/shift-events.py <copy> <out> <end>` writes a copy of the log as it stood
at stage 1's busiest hour (from `copies/events-to-stage1-end.jsonl`): it finds
the hour, within the main boot's span, with the most events, moves every
`ts` by one constant so that the hour ends at `<end>`, drops every event after
it, keeps every `seq`, and writes beside it the count of events in each
second of the hour. The log is replaced only while the scratch supervisor is
stopped; then the supervisor is started. `<end>` is set past the moment the
supervisor will answer, from the restart's time measured in Task 1.8.

A run is accepted only when all of these hold, checked by `bin/anchor.py`
from the harness's start time and the per-second counts:

- the run is invoked at or after `<end>`, so that no event of the copy lies
  in its future;
- it is invoked at most 10 s after `<end>`;
- the events its script's lookback misses are under 1% of the lookback's
  events. With `d` the invocation's delay after `<end>`, a lookback of `L`
  (one hour for main's script, two minutes for v1.5.1's) reaches back to
  `<end> - L + d`, so it misses the events in the first `d` seconds of the
  span `[<end> - L, <end>]`;
- before the run, the supervisor serves the copy: `gc events --seq` gives
  the copy's last `seq`;
- after the run, one read with the run's own lookback (`gc events --since
  <L>`, with `--type bead.updated` for v1.5.1's script) gives the first and
  last `ts` and the count that the copy holds for that read's moment, within
  1%. This read comes after the timed run, so that it does not warm what the
  run reads.

A run that fails any is discarded and its shift redone. The record gives
each accepted run's delay and the events its lookback held.

The timing: for each script (v1.5.1's, main's) on each build of the patched
pair, ten runs by hand through `bin/probe.py` with the order's own
environment, each after a fresh shift, with the script's
`nudge-on-route-seq` and `nudge-on-route-state.json` removed first, each run
over five minutes killed and counted as a timeout, as the order's bound
would. Then the same with the routing load: `bin/route-load.py` emits, by
Task 1.2's command, routed updates at the live rate of Task 1.4, over
distinct beads it creates in the copy, with targets drawn from the copied
hour's distribution of `gc.routed_to`, and one scripted session running for
each target pool, so that a nudge takes the live path of finding an active
session. Its achieved rate is checked against the target within 5%. A
timeout that does not appear in scratch is reported as not reproduced, with
the live conditions the scratch lacked named (the controller's other orders,
the hands); it is not reported as absent.

### 9. The late claim's reproduction

In the patched pair's two cities, with no model: a one-task convoy is made in
the scratch city's rig store, and the city's own build formula,
`superpowers-build-from-convoy`, is slung over it as the Mayor slung owner-merge
part 4's, with `push=false` and `open_pr=false`. The convoy's one task is
closed with `bd close`, which closes the convoy as part 4's closed. The next
ready step of the build is then claimed with `gc hook --claim` as its pool's
alias. On main, by the hypothesis, the root and its open steps close skipped
with row 10's reason; on 1.5.1 the claim takes the step. Each claim's output,
the root's and steps' states after it, and the events between are kept.

### 10. The formula audit

Every formula in the city's packs is read: weforge-method's own
(`formulas/`, `methodologies/superpowers/formulas/`), the core and bd packs
main embeds, and the gascity-packs pin the flake names. For each that takes
an input convoy (`convoy` among its vars, or a step that reads one), the list
says whether its convoy can close before its last step, and names the step
that runs after the convoy's work is done. Nothing is run.

### 11. The suspects' evidence

Three clocks are kept apart: the client's CPU, the supervisor's CPU, and wall
time. Each suspect's evidence is read on its own clock, and nothing is
summed across clocks.

- *The binary's start*: `GODEBUG=inittrace=1`'s per-package init times on 50
  `gc version` calls per build, which load nothing. These are elapsed times
  of package init, a part of the start and not its CPU. The record reports
  them as qualitative evidence of where the start goes, beside `gc version`'s
  own client CPU on each build, which is the start's quantified figure; init
  time is never subtracted from CPU.
- *load-once*: on the patched builds, `GC_LOAD_COUNT` per probe, and a
  controlled comparison: each probe's client CPU with the memo and with
  `GC_NO_LOAD_MEMO=1`, 50 calls each. Where the two runs' load counts differ,
  the CPU difference over the load difference is the cost of one load on that
  line for that probe; where they do not (as for `gc version`, which loads
  nothing), the probe's load cost is "unidentifiable" and no figure is made.
  On all four builds, `strace -f -e trace=openat -o <file>` on 20 calls per
  probe, kept whole, gives the files each composition opens and how often,
  by path.
- *The event reads*: for the two `events` probes, the supervisor's CPU over
  each call from the harness, on its own clock, and the request's wall time
  from the scratch supervisor's API log lines (`api: GET ... <duration>`).

For a probe whose load cost is identified, the loads' share of the line
difference in client CPU is the cost of one load times the difference in the
lines' load counts, on the CPU clock; the rest is "other, the start
included", with its size. For a probe whose load cost is unidentifiable, the
whole client CPU difference is "other, the start included". Each suspect's
figure has its own 95% interval, from a bootstrap of its own calls, in its
own units: CPU seconds for the loads, supervisor CPU seconds and request
wall seconds for the event reads, elapsed init seconds for the start.

**The verdicts.** A probe's line difference is the median, over its rounds,
of the paired log ratio `ln(main / release)` of the two builds' calls in the
same round. Its 95% interval is a block bootstrap over windows: 2000
resamples of the counted windows with replacement. A probe regresses when the
interval lies above zero in client CPU or in wall time. A suspect is "not it"
for a probe when its own difference's interval lies inside ±5% of 1.5.1's
median (a quarter of the gate's 1.2 margin); a share when it lies above that;
"inconclusive" otherwise, reported as such.

### 12. The decomposition

Three kinds of row, each with its inputs, units and estimator. `S` is the
repeat's figure (and again R1's); `R` is the baseline's. Every term is a log
ratio, with the difference of medians in the row's units beside it. Each
term's 2000 bootstrap draws come from its own experiment (resampled by
window, or by reading for the live fits); draws of terms from the same
experiment are paired draw by draw, and of different experiments drawn
independently; the residual's 95% interval is taken over the summed draws.
The live medians `S` and `R` are taken as fixed, which the record states.

**A timed probe** (seconds a call; `R` is R0's median):

- the gap `G = ln(S / R)`;
- main's quiet share `Q`, Decision 11's line difference in wall time on the
  patched pair, client CPU beside it; upstream's part `Qu`, the same on the
  bare pair where it was timed, and the series' part `Q - Qu`;
- the store server's share `T`, Decision 7's, for the probes that read the
  store;
- the host's share `H` (below);
- the work's share `W` from the live fit (below), where it is shown;
- the residual `U = G - Q - T - H - W`.

**The tick** (seconds a tick; `R` is R0's median):

- `G = ln(S / R)`;
- `Q = ln` of the median idle tick of `main-stage1` over that of
  `release-city`, from Task 1.10's tick windows with no load; `Qu` where the
  bare pair's ticks were taken;
- `T = ln` of `main-stage1`'s median idle tick under the repeat's load over
  under C0's (Decision 7);
- `H` as below, and `W` from the live fit;
- `U = G - Q - T - H - W`.

**The supervisor's bd processes a minute** (`R` is C0's figure, the ledger's
reads, writes and SQL summed as disjoint buckets per Decision 7):

- `G = ln(S / R)`;
- `Q = ln` of the idle bd processes a minute of `main-stage1` over those of
  `release-city`, counted by each city's bd logger shim over Task 1.10's tick
  windows with no load and divided by the windows' minutes;
- `W` from the live fit; no host or store share, since neither makes more
  processes;
- `U = G - Q - W`.

**The host's share** comes from bare `bd show`, as the spec prescribes:
`H = ln(S_bd / R_bd) - T_bd - B`, with `B` bare `bd show`'s own `Q` across the
pair. It is applied to every other timed measure. Its interval comes from
`T_bd`'s and `B`'s draws. **The calibration row:** bare `bd show`'s own
residual is zero by construction, since its gap sets `H`; the record names it
as the calibration row and gives no residual for it. Applying its host
factor to the other measures assumes that the host scales them alike, and
the record states the assumption.

**The work's share** is estimated from the live readings on 1.5.1 alone, not
from the gap. Over every reading file of row 7 on 1.5.1, each with its
active span (`active_seconds`), the fit is `m = a + k c + h s`, with `m` the
row's figure, `c` the reading's claims an hour of its active span, and `s`
its steal over that span, so that host load is not taken for work. `k`'s and
`h`'s intervals come from a moving-block bootstrap over the readings in time
order, blocks of four, since neighbouring readings share conditions. Then
`W = ln((a + k c1 + h s0) / (a + k c0 + h s0))`, with `c0` and `s0` the
baseline's and `c1` the stage 1 reading's claims an hour: the claims alone
move. The work's share is "not shown", and left in the residual, where `k`'s
interval contains zero, where either prediction is not positive, or where
`c` and `s` are too closely tied over the readings to be told apart
(correlation above 0.8 in absolute value), which the record names as "not
identifiable".

### 13. The check against newest main

Upstream's newest main is fetched into `upstream/` in Task 1.13. For each
cause the code it rests on is read at that commit. Where a cause is a cost,
and newest main's `go.mod` still asks for Go 1.27.4, one bare build of it is
added by `bin/bare.nix` with `base` set to the commit (its `rev`, `hash`,
`commitTime`, `commitDate`), first with the fake vendor hash and then with the
hash its mismatch message gives, both attempts one placed run, and its `gc
version` and stamped commit checked against `base`; it is timed in ten counted windows beside
`main-bare`, in a pair restored for it. If the toolchain changed, newest main
is read only, and the record says so. The hand asks the Mayor before the
build.

### 14. The record's layout

`docs/evidence/2026-11-main-call-cost.md`, in this order: the opening page
the spec's "The record" lists; the table of Decision 12, a row per measure,
the calibration row marked; each cause's section; the windows (counted and
refused, with their gate figures); the builds and their `gc version` lines;
the method, quoting `bin/bare.nix`, `bin/cpuprofile.patch`, the harness and
the decomposition's formulas; the safety contract's checks; the findings with
their proposed changes; and the upstream drafts, each under its own heading,
marked as a new issue or a comment on an existing one.

### 15. The safety checks and the teardown

`bin/preflight.sh <name>` and `bin/postflight.sh <name>` run every check of
the comparison's `checks-pre.sh` and `checks-post.sh`, each printing `PASS` or
`FAIL` with its evidence, and exit nonzero if any check failed. The checks,
each with its expected result:

- through `bin/in`, `gc`, `bd` and `tmux` resolve to the city's own `bin/`;
- the city's config, stores, `gchome` and links name no path outside `$T`
  but the tool directory and `/nix/store`, as the comparison's check 1 reads
  them;
- no `BEADS_*`, `GC_*` or `BD_*` variable reaches a command but those
  `bin/in` sets;
- every store's remotes and backups are empty;
- the skip list holds `benchmark` and `github-mirrors`, every order is held,
  and the city's providers are scripted;
- no session bead copied from the live city is open; every open session
  bead in the copy is one the hand created, listed in `notes/sessions.txt`
  with its scripted provider, and every such session's processes pass the
  checks below;
- the supervisor's and Dolt servers' ports are free before the start (`ss
  -ltn`), and after it are bound only by the city's own processes;
- after the start: every process whose command line or working directory is
  under `$T/<name>` runs at nice 19, and its `/proc/<pid>/environ` names
  `GC_HOME=$T/<name>/gchome` and no path under the live city or the live
  `GC_HOME`;
- the tmux shim's probe refuses a session other than the city's own, in the
  argument form and the sourced-script form.

A city starts only after `preflight.sh` exits 0, and keeps running only while
`postflight.sh` exits 0, run after its start and at the end of each task that
uses it.

**The teardown,** at the end of a pair's use and at every stop: each city's
supervisor stopped by `bin/in <name> gc supervisor stop`, then its Dolt
servers and tmux server; `pgrep -f $T/<name>` empty, or the remaining
processes killed by pid with their names noted; the city's directory kept for
its logs. It runs whether or not the task found anything.

---

## Parts, in order

### Part 1: weforge-method, main-call-cost's measurement and record

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method`. Carried by one hand the Mayor
charges, working alone, in a worktree of the slug's branch, with its scratch
tree at `/var/mnt/scratch/main-call-cost/`. Its outcome is one record and its
Radicle patch. The part is done when the record's patch is open and the close
mail is sent; the record merges by ship like any text change. The hand reads
this plan's Global Constraints first, and the Decisions each task names.

**Requirements**

1. The live record stage 1 left is copied aside before it can age out, and
   only read.
2. Each cause's hypothesis is tested against both lines' code before it is
   measured.
3. The four builds are built from weforge-method's own expression, and the
   city's 1.5.1 is the binary the live city runs.
4. The machine's CPU counters are logged from the first task to the last
   timing, and no window counts that fails its rule.
5. Stage 1's ledgers, traces and journal answer what they can for causes 2, 3
   and 4 before any scratch city runs.
6. Cause 5's intent is read from upstream's own history, and every formula in
   the city's packs that takes an input convoy is listed as reached or not.
7. The scripts are adapted and proved before any scratch city starts, and the
   scratch cities run two at a time under safety checks that fail closed.
8. The per-call cost is measured on the patched pair in counted windows, and
   each of the operator's three suspects gets its verdict.
9. The idle tick and nudge-on-route's timings separate the script from the
   binary and the cost from the load.
10. The late claim is reproduced with no model, and its fix is placed.
11. Every probe that regresses is timed bare against bare and in a stock
    city where one can be made, and profiled where it is a `gc` probe.
12. Each cause is checked against upstream's newest main, and the replay is
    decided for each residual.
13. The record decomposes each failed measure into shares estimated on their
    own and a residual, with the calibration row named, and opens with the
    page the operator reads alone.
14. The record and its drafts pass the evidence check, its patch is open, and
    the Mayor has the close mail.

#### Task 1.1: the scratch tree, the copies and the logger

**Covers:** 1, 4

Decisions 3 and 4. Before anything else: the tree of Decision 3, the gate
logger started, and the live record copied, so that the journal's 14 days and
the event log's rotation cannot take it. The copies are light (reads and
reflink copies of a few hundred megabytes), not heavy runs.

- [ ] **Step 1: Make the tree.**
  `T=/var/mnt/scratch/main-call-cost; mkdir -p $T/{bin,builds,copies,restore,none,logs/calls,notes,upstream}`.
- [ ] **Step 2: Write and start the logger.**
  Write `$T/bin/gate.py` as Decision 4 says, then start it detached:
  `setsid -f nohup nice -n 19 python3 -I $T/bin/gate.py $T/logs/gate.jsonl > $T/logs/gate.out 2>&1 < /dev/null`.
  After a minute, `tail -2 $T/logs/gate.jsonl` shows two samples with the
  nine counters and the load.
- [ ] **Step 3: Copy the journal of the main boot.**
  `journalctl --user -u gascity.service --since 2026-11-24T18:00Z --until 2026-11-25T05:00Z -o short-iso-precise > $T/copies/journal-main-boot.txt`,
  and `head -1` and `tail -1` of it show the span.
- [ ] **Step 4: Copy the event log's span.**
  Copy the live `.gc/events.jsonl` and any archive whose seq range reaches
  2026-11-24T18:00Z to 2026-11-25T05:00Z, with `cp --reflink=auto`, into
  `$T/copies/`, and write `$T/copies/events-stage1.jsonl` holding the events
  of that span in seq order, and `$T/copies/events-to-stage1-end.jsonl`
  holding every event up to its end (the log as it stood, for Decision 8).
- [ ] **Step 5: Copy the readings and the trace.**
  Copy every reading file of row 7's directory, and the trace's
  `segments/2026/11/22/` to `25/` with the control dispatcher's trace logs,
  into `$T/copies/`. Find R0's and C0's files by the start times
  gc-main-lane's epic gives for them.
- [ ] **Step 6: The city-free scripts, proved.**
  Write `bin/in` (Decision 3, with its `none` mode), `bin/probe.py`
  (Decision 5), `bin/rounds.py` and `bin/window.py` (Decision 4),
  `bin/analyze-calls.py` (Decision 11's medians, paired log ratios and block
  bootstrap over `logs/calls.jsonl`) and `bin/ledgers.py` (Task 1.4). Prove
  them on a fixture city `$T/fixture/` whose `bin/gc` is a shell script that
  sleeps a set time, burns a set CPU, prints the load line and exits with a
  set code: `in` refuses a `PATH` with a foreign `gc`; `probe.py` records
  user and system CPU within 10% of the burn, a timeout kills the group, a
  nonzero exit is kept and marked, a fixture whose parent exits at once
  while its child ignores SIGTERM is marked a stray and leaves no process,
  and so is one whose child calls `setsid` to leave the group;
  `rounds.py` rotates the order; `window.py` refuses a window with a 30 s
  logger gap, accepts a tick window with cycles in a fixture trace and
  refuses a per-call window with one; `analyze-calls.py` gives a zero
  difference on two identical fixture builds and a known one on two that
  differ; `ledgers.py` reproduces R1's and the repeat's figures as their
  files give them. Copy the comparison's `cycles.py` and `textcols.py`,
  which read a trace and need no city, and check that `cycles.py` gives the
  phases of one copied day of the trace.
- [ ] **Step 7: Note it.**
  The bead's note gives each copy's span, size and line count, which reading
  files are R0, C0, R1 and the repeat, and each fixture result.

Verify: `logs/gate.jsonl` grows a line every ten seconds; each copy exists
with the span Step 7's note gives; each fixture result of Step 6 is in
`notes/` and matches its expectation; `pgrep -af main-call-cost` shows only
the logger.

#### Task 1.2: the code, both lines

**Covers:** 2

Rows 4, 5, 9 and 10; Decisions 5, 7, 8 and 11. Each hypothesis of the spec's
"The causes" is read in both lines' code before it is measured, and a reading
that refutes one is reported as such.

- [ ] **Step 1: Clone upstream, read only.**
  `git clone --filter=blob:none https://github.com/gastownhall/gascity $T/upstream/gascity`,
  and check that `git -C $T/upstream/gascity rev-parse ffd9f6b0c v1.5.1` resolves both.
- [ ] **Step 2: The per-call suspects.**
  At both commits, read what `gc version`, `gc bd show`, `gc events --seq`
  and `gc events --since` do before their own work: package init, the
  config's composition and the built-in packs it reads, and each request to
  the supervisor. Read the `load-once` patch's load line and set Decision 5's
  `load_prefix` to its exact form.
- [ ] **Step 3: The event read and the routed event.**
  Read whether `gc events --since`, with a supervisor running, reads the log
  file or the supervisor's memory, and how `--type` narrows it on each line;
  and which command, in a scratch city, emits a `bead.updated` event whose
  bead carries `gc.routed_to` (Decision 8).
- [ ] **Step 4: The ledger's kinds.**
  Read in `src/benchmark/ledger.rs` how the ledger tells a `bd` process's
  kind (read, write, SQL, show query) and which counts overlap, and set
  `bin/bd-load.py`'s disjoint buckets and a command for each that the
  classifier counts as that kind (Decision 7).
- [ ] **Step 5: nudge-on-route.**
  Confirm row 9 against `ffd9f6b0c` in the clone, and read where the order's
  five-minute bound is set and what the controller does when a run reaches it.
- [ ] **Step 6: The late claim.**
  Read `skipDoneWorkflow`'s callers and the verdict that reaches them
  (`workflowInputDone`), and say when a root's input convoy counts as
  terminal.
- [ ] **Step 7: Upstream's intent.**
  `git -C $T/upstream/gascity log -S skipDoneWorkflow --format='%H %ad %s'`
  and the same with `-S hookSkipDoneWorkflowCloseReason`, then the pull
  request and any issue each commit names, read with `gh pr view` and `gh
  issue view`. Write down what the rule is for, in upstream's words, with the
  commit and the pull request.
- [ ] **Step 8: Note it.**
  The bead's note says, per cause, whether the code holds the hypothesis, and
  names the files and lines.

Verify: the note answers Steps 2 to 7, each with a file and line or a commit
and pull request; `load_prefix` and `bd-load.py`'s commands are set.

#### Task 1.3: the builds, and `gc version` with no city

**Covers:** 3, 8

Decisions 1, 3, 4 and 11. Three Nix builds, each a heavy run the Mayor
places, then the one probe that needs no city. The live binary is copied, not
built.

- [ ] **Step 1: The clean worktree.**
  `git worktree add $T/src <the spec's commit>`.
- [ ] **Step 2: The city's 1.5.1.**
  Copy row 2's live binary to `$T/builds/release-city/bin/gc` and the branch's
  release output to `$T/builds/release-branch/bin/gc`, and keep both binaries'
  `sha256sum`.
- [ ] **Step 3: Ask the Mayor, then build `main-stage1`.**
  In `$T/src`: `nix build .#gc-unwrapped-main -o $T/builds/main-stage1`,
  detached, logged to `$T/logs/build-main-stage1.log`. Its drv path matches
  row 1.
- [ ] **Step 4: Ask the Mayor, then build the bare pair.**
  Write `$T/bin/bare.nix` as Decision 1 gives it. Build `release-bare` and
  then `main-bare` by Decision 1's commands, one at a time, each detached and
  logged.
- [ ] **Step 5: The no-city environment, and each build's version.**
  Make `$T/none` as Decision 3 says. For each build, copy its `gc` into
  `$T/none/bin/gc` and run `$T/bin/in none gc version`: the five lines match
  Decision 1's table.
- [ ] **Step 6: Time `gc version` with no city.**
  In counted per-call windows (Decision 4; no city, so the cycle rule is
  void), 300 calls per build through `bin/probe.py`, the binary swapped into
  `$T/none/bin/gc` per call by the round runner, on all four builds and on
  `release-branch`; and `GODEBUG=inittrace=1` on 50 more per build, outside
  the counted windows. Windows that have not passed by Task 1.6 leave this
  step open, to finish beside Task 1.9 if Task 1.6 goes on.
- [ ] **Step 7: Note it.**
  The note gives each build's store path and version line, the five medians
  in client CPU and wall time, and whether `release-city` and
  `release-branch` are level by Decision 11's verdicts.

Verify: four builds whose `gc version` lines are Decision 1's; 300 counted
`gc version` calls per build in `logs/calls.jsonl`, or the step's remainder
named; the note answers whether the two 1.5.1 binaries are level.

#### Task 1.4: the live ledgers, traces and journal

**Covers:** 5

Decisions 8 and 12. Causes 2, 3 and 4 read from the copies of Task 1.1,
before any scratch city.

- [ ] **Step 1: The tick and the counts.**
  From the copied reading files and trace: for R0, C0, R1 and the repeat, the
  tick's median and p95, the patrol ticks apart from poke ticks and from the
  orders lane's cycles, by phase; the supervisor's bd reads, writes, SQL and
  show queries per minute; and each per claim. `bin/ledgers.py` reads them,
  with the comparison's `cycles.py` for the trace's phases. For Decision 7,
  each kind's split over the five stores, where the trace or the journal
  gives it.
- [ ] **Step 2: The work's fit.**
  `bin/ledgers.py --fit` fits Decision 12's `m = a + k c + h s` (claims an
  hour of each reading's active span, and its steal) for every row over every
  reading on 1.5.1, and gives `a`, `k`, `h`, their moving-block intervals,
  the correlation of `c` with `s`, and the readings' count.
- [ ] **Step 3: nudge-on-route's runs.**
  From `copies/journal-main-boot.txt`, every run of the order: its start, its
  length or its timeout, its output, and whether a timed-out run was followed
  by one that read the same events again. From `copies/events-stage1.jsonl`,
  the event rate a minute, the routed `bead.updated` and `bead.created`
  events a minute and their targets' distribution (Decision 8's live rate),
  and the number of events in the busiest hour.
- [ ] **Step 4: The 15-minute wait.**
  Over 2026-11-24 23:20Z to 23:45Z, tick by tick from the trace and the
  journal: when owner-merge part 4's spec-review step became ready, what each
  tick did, when pool demand asked for a session, when one started, and which
  nudge-on-route runs fell in the span. Read owner-merge's epic with a
  read-only `gc bd show` for the step's own record.
- [ ] **Step 5: The late claim's events.**
  From the event log's copy: who closed part 4's convoy and when, which claim
  closed the root each time (2026-11-25 01:07Z and 03:22Z), and whether each
  claim followed a nudge.
- [ ] **Step 6: Note it.**
  The note gives each figure, and for cause 4 the mechanism the record
  supports or "unexplained".

Verify: the note holds the tick and count figures for the four readings, the
work's fit, nudge-on-route's runs with their lengths and timeouts, cause 4's
span tick by tick, and cause 5's two events; each figure names the script
that made it.

#### Task 1.5: cause 5's intent and the formula list

**Covers:** 6

Decision 10. With Task 1.2's reading of upstream's intent, the list of every
formula in the city's packs that takes an input convoy.

- [ ] **Step 1: Find the formulas.**
  List every formula file of the city's packs as Decision 10 names them, and
  mark those that take an input convoy.
- [ ] **Step 2: Read each.**
  For each marked formula: whether its convoy can close before its last step,
  and the step that runs after the convoy's work is done.
- [ ] **Step 3: Place the fix.**
  From upstream's intent (Task 1.2, Step 7): if a terminal convoy is meant to
  end its workflows, the fix is the city's formulas', a finding; if the rule
  should look at the workflow's own open steps, the fix is upstream's, a
  draft. Write which, with the reason.
- [ ] **Step 4: Note it.**
  The note gives the list, each formula reached or not with its step, and
  the fix's place.

Verify: every formula file of the city's packs is in Step 1's listing; each
marked one has a verdict and a step; the fix's place is given with upstream's
words for the rule.

#### Task 1.6: the windows' verdict

**Covers:** 4

Decision 4. After the logger's first 24 hours, before any scratch city.

- [ ] **Step 1: Read the logger's day.**
  `bin/window.py --summary $T/logs/gate.jsonl` gives the hours in which the
  last ten minutes passed the per-call rule, and their total.
- [ ] **Step 2: Decide.**
  Two hours or more of passing time: go on to Task 1.7, and say to the Mayor
  which hours passed, so that it can place the second phase there. Less: a
  stop, since stopping the city or using another machine is then the
  operator's choice (the spec's "The windows").
- [ ] **Step 3: Note it.**

Verify: the note gives the day's passing hours and the decision.

#### Task 1.7: the city scripts adapted and proved

**Covers:** 7

Decisions 3, 7, 8 and 15; row 11. The comparison's city scripts carry over
only after each is adapted and proved on a fixture, since they were written
for another tree and another question. The city-free scripts were proved in
Task 1.1.

- [ ] **Step 1: Copy the comparison's scripts.**
  Copy from `/var/mnt/scratch/gc-main-lane/compare/bin/`: `in`, `mkcity.sh`,
  `restore.sh`, `start.sh`, `guard.sh`, `guard2.sh`, `checks-pre.sh`,
  `checks-post.sh`, `ticks.sh`, and every helper
  they call, found by `grep -o '\$STEP/bin/[a-z0-9_.-]*\|\$I\b'` in each;
  and the proving's `tmux-shim.sh`.
- [ ] **Step 2: Adapt the layout.**
  Change every tree path to `$T`, the tool directory to the live unit's
  current one, and `mkcity.sh`'s build argument to Decision 1's names under
  `$T/builds`. `restore.sh` restores into `$T/restore`, which Task 1.1 made;
  `mkcity.sh` then builds `a` and `b` from it.
- [ ] **Step 3: Merge `in`.**
  Bring the comparison's `in` into Task 1.1's `bin/in`, keeping its path
  check.
- [ ] **Step 4: Make the checks fail closed.**
  Write `preflight.sh` and `postflight.sh` from `checks-pre.sh` and
  `checks-post.sh` with Decision 15's checks, each printing `PASS` or
  `FAIL`, and the script exiting nonzero if any failed.
- [ ] **Step 5: Write the city scripts.**
  `bd-load.py` (Decision 7), `shift-events.py`, `anchor.py` and
  `route-load.py` (Decision 8), `decompose.py` (Decision 12). The
  comparison's `analyze.py` is not used.
- [ ] **Step 6: Prove each on a fixture.**
  On Task 1.1's fixture city, with `bin/tmux` and `bin/bd` the shims:
  `preflight.sh` exits nonzero on a planted foreign path, on a planted open
  port and on an open copied session bead, and zero on a session listed in
  `notes/sessions.txt`; `bd-load.py` hits each bucket's rate within 5% on the
  `bd` shim; `shift-events.py` ends the busiest hour at the `<end>` it is
  given, with no later event, and `anchor.py` refuses a run invoked before
  `<end>` and one invoked 15 s after; `decompose.py` returns a known residual
  on fixture terms and marks the calibration row. The restart time of a
  scratch supervisor, for Decision 8's `<end>`, is measured on the first
  city in Task 1.8 and recorded.
- [ ] **Step 7: Note it.**

Verify: each script of Step 5 exists; each fixture result of Step 6 is in
`notes/` and matches its expectation.

#### Task 1.8: the patched pair's cities

**Covers:** 7

Decisions 3, 6 and 15. Two scratch cities from one restore of the live
backups, `a` on `release-city` and `b` on `main-stage1`. A restore and each
city's start are heavy runs the Mayor places.

- [ ] **Step 1: Ask the Mayor, then restore.**
  `restore.sh`, logged, then `mkcity.sh a` and `mkcity.sh b` with their own
  ports.
- [ ] **Step 2: Set the contract.**
  In each copy: `benchmark` and `github-mirrors` on the skip list, every
  copied session bead closed, scripted providers only, usage metrics off,
  `patrol_interval = "6h"`, every order held.
- [ ] **Step 3: Preflight.**
  `preflight.sh a` and `preflight.sh b`, outputs kept in `notes/`. A nonzero
  exit is a stop.
- [ ] **Step 4: Start, and postflight.**
  Start each city's supervisor on its build, timing from the start to its
  first answer for Decision 8's `<end>`; `postflight.sh` for each; keep the
  outputs. Wait until the start-up sweep is over, which the trace shows
  as the last start-up cycle.
- [ ] **Step 5: Note it.**

Verify: both cities run on their builds (`bin/in a gc version`, `bin/in b gc
version`); `preflight.sh` and `postflight.sh` exited 0 for each, with their
outputs in `notes/`.

#### Task 1.9: the per-call cost on the patched pair

**Covers:** 8, 11

Decisions 2, 4, 5, 7 and 11. The probe set (the spec's "The causes") in
counted windows on the two cities, then the suspects' evidence, the store
server's share, and the patched pair's profiles while its cities run.

- [ ] **Step 1: Run thirty counted windows.**
  `bin/rounds.py` windows until thirty pass `bin/window.py --check`, within
  Decision 4's 72 hours; never during a benchmark reading.
- [ ] **Step 2: The suspects.**
  Decision 11's evidence: `inittrace` on 50 `gc version` calls per city; the
  memo's controlled comparison on 50 calls per probe each way; `strace -f -e
  trace=openat` on 20 calls per probe per city, kept whole; and the scratch
  supervisors' API log lines for the two `events` probes. All in gated
  per-call windows, outside the counted ones.
- [ ] **Step 3: The store server's share.**
  Decision 7: on city `b`, `main-stage1`'s, each store-reading probe 50 times
  under C0's load and 50 times under the repeat's, `bd-load.py`'s achieved
  total and bucket rates checked per window.
- [ ] **Step 4: Compute, and name the regressions.**
  `bin/analyze-calls.py` gives, per probe and build, the medians of client
  CPU and wall time, the paired log ratios and their intervals, the loads,
  and the suspects' verdicts. The note names each probe that regresses by
  Decision 11's rule, in client CPU or wall time. It also gives the spec's
  first question its confirmation: `events --seq`'s quiet line difference
  against the comparison's 24%, and `events --since`'s against stage 1's 0.39
  and 0.47.
- [ ] **Step 5: Ask the Mayor, then profile the patched pair.**
  For each regressing `gc` probe: Decision 2's profiling builds of
  `main-stage1` and of the release line, one Nix command at a time; then 200
  calls per probe per build with `GC_CPUPROFILE`, as clients of the running
  cities, outside the counted windows and under the gate; `go tool pprof
  -top -nodecount=40` on each set, kept in `logs/`.
- [ ] **Step 6: Note it.**

Verify: thirty counted windows, each with its gate figures; 300 counted calls
per probe per build and 120 of the capacity card; the suspects' readings, the
store server's two loads with their achieved rates, and a profile per
regressing `gc` probe per build; the regressions named.

#### Task 1.10: the idle tick and nudge-on-route on the patched pair

**Covers:** 9

Decisions 4, 6, 7 and 8.

- [ ] **Step 1: The idle tick.**
  Set each city's `patrol_interval` back to `"60s"` and restart each;
  six tick windows per city with no load, and six on `main-stage1`'s city
  under each of Decision 7's two loads, each opened by `window.py --ready`
  and accepted by the tick rule; from each city's trace, the tick's median,
  p95 and bd processes a tick. Set it back to `"6h"` and restart.
- [ ] **Step 2: Time the scripts.**
  Decision 8's ten accepted runs for each script on each build, each after a
  fresh shift with the mark and state removed, in gated windows, within
  Decision 4's 72 hours.
- [ ] **Step 3: With the routing load.**
  The same with `bin/route-load.py` at Task 1.4's live rate, its scripted
  target sessions running and listed in `notes/sessions.txt`, its achieved
  rate checked.
- [ ] **Step 4: Note it.**
  The note gives the idle tick per build and load, and per script and build
  the runs' median, p95 and timeouts, without the load and with it; and,
  where a timeout seen live does not appear, that it was not reproduced and
  which live conditions the scratch lacked.

Verify: the tick windows' figures; forty timed runs without the load and
forty with it, each with its length and exit; the routing load's achieved
rate.

#### Task 1.11: the late claim reproduced, and the pair torn down

**Covers:** 10

Decisions 9 and 15; Task 1.5's placing of the fix. Cause 4 is reproduced here
too only if Task 1.4 named a mechanism a scripted pool session can show.

- [ ] **Step 1: The convoy and the build.**
  In each city: Decision 9's one-task convoy, the build formula slung over
  it, its task closed.
- [ ] **Step 2: Claim.**
  The next ready step claimed with `gc hook --claim` as its pool's alias;
  keep the claim's output and the root's and steps' states after it.
- [ ] **Step 3: Cause 4, if a mechanism was named.**
  Its scripted reproduction as Task 1.4's mechanism gives it; otherwise
  nothing, and the record reports cause 4 from the live record alone.
- [ ] **Step 4: Tear down.**
  `postflight.sh` for each city, then Decision 15's teardown.
- [ ] **Step 5: Note it.**

Verify: on main the root and its open steps closed skipped with row 10's
reason, and on 1.5.1 the step was claimed, or the note says what happened
instead; `pgrep -f $T/a` and `pgrep -f $T/b` are empty.

#### Task 1.12: the bare pair, its profiles and the stock cities

**Covers:** 11

Decisions 2, 4, 5 and 15. For the probes Task 1.9 named as regressing. If
none regressed, Steps 1 to 5 are skipped and the note says so; Step 6 runs
either way.

- [ ] **Step 1: Ask the Mayor, then the bare pair's cities.**
  `a` and `b` rebuilt by Task 1.8's steps on `release-bare` and `main-bare`.
- [ ] **Step 2: Thirty counted windows,**
  of the regressing probes alone, as Task 1.9's Step 1 runs them, within
  Decision 4's 48 hours.
- [ ] **Step 3: Ask the Mayor, then profile the bare pair.**
  Decision 2's bare profiling builds, then 200 calls per regressing `gc`
  probe per build as clients of the running cities, as Task 1.9's Step 5.
  Then the bare pair's teardown.
- [ ] **Step 4: The stock cities' preflight.**
  `unshare -rn true` shows whether a user namespace without a network can be
  made; if not, the stock check is "not taken: no namespace". Read `gc init
  --help` on each bare build for its non-interactive arguments.
- [ ] **Step 5: The stock cities.**
  On each bare build, `gc init` non-interactively into `stock-a` and
  `stock-b`, inside `unshare -rn`, from the build's own embedded packs; if
  init needs to fetch, the check is "not taken: init fetches". Each city gets
  `bin/in`'s environment, one bead made with `bd create` for the probes, the
  safety contract and `preflight.sh`; then its supervisor is started and
  `postflight.sh` run. The regressing probes are timed there in ten counted
  windows each, within Decision 4's 24 hours. The capacity card is the pack's
  own command and has no stock form; it is reported as "not available in a
  stock city". Then the stock cities' teardown.
- [ ] **Step 6: Note it, and check that nothing is left.**
  `pgrep -f /var/mnt/scratch/main-call-cost/` shows only the logger.

Verify: bare-against-bare figures for each regressing probe and a profile
for each regressing `gc` probe, or the note's "none regressed"; the stock cities' figures or "not taken" with
its own reason; no scratch process but the logger.

#### Task 1.13: newest main, the replay's decision, and the decomposition

**Covers:** 12, 13

Decisions 12 and 13; the spec's "The whole".

- [ ] **Step 1: Newest main.**
  `git -C $T/upstream/gascity fetch` and record the commit. Read each cause's
  code there. For a cost, if Decision 13's condition holds, ask the Mayor,
  build, and time it in a pair restored for it, with its preflight,
  postflight and teardown.
- [ ] **Step 2: Fixed upstream.**
  For each cause upstream has fixed since `ffd9f6b0c`, the fixing commit, and
  the cause moves from a draft to a finding.
- [ ] **Step 3: The decomposition.**
  `bin/decompose.py` computes Decision 12's terms for each failed measure,
  for R1 and the repeat, with the calibration row marked.
- [ ] **Step 4: The replay's decision.**
  For each measure with a residual: whether a named hypothesis explains it
  that only city-like load can test. If one does, the smallest replay that
  can show it (the spec's "The whole"), its length, and the Mayor asked to
  place it; if the Mayor places it, it runs in gated windows within the
  length given, under Decision 15 with its teardown, and its result enters
  the decomposition, which Step 3 then computes again. If none does, the
  residual stands as it is, and the note says why the replay did not run.
- [ ] **Step 5: Stop the logger.**
  The last timing is taken; stop `gate.py`, and `pgrep -f
  /var/mnt/scratch/main-call-cost/` is empty.
- [ ] **Step 6: Note it.**

Verify: each cause has its newest-main verdict with the commit read; each
failed measure has every term of Decision 12 that applies and its residual,
in log ratios and in differences of medians; each residual has its replay
decision with its reason.

#### Task 1.14: the record and the drafts

**Covers:** 13, 14

Decision 14; the spec's "The record" and "The reports and the findings".

- [ ] **Step 1: Write the record.**
  `docs/evidence/2026-11-main-call-cost.md` in Decision 14's order, with the
  documentation skill. It answers the spec's first question from Task 1.9's
  confirmation: whether main's quiet client start matches the comparison's
  24%, and why if it does not.
- [ ] **Step 2: The drafts.**
  For each cause whose fix is upstream's: a draft at the record's end, with
  what was seen, the build and commit, how to reproduce it without the city
  (the stock city's figures where taken), and the measurement. Search
  upstream's tracker read-only (`gh search issues --repo gastownhall/gascity`)
  and mark each a new issue or a comment on the one found.
- [ ] **Step 3: The findings.**
  For each cause whose fix is the city's: a finding with its proposed change,
  a slug, its home and its size. Cause 5's formula list goes with its
  finding.
- [ ] **Step 4: Check it.**
  `weforge-evidence-check docs/evidence/2026-11-main-call-cost.md`, and a
  reading for store IDs, bead content, private paths and credentials.
- [ ] **Step 5: Commit.**

Verify: the record opens with the page the operator reads alone; every
figure in it names its script; the evidence check passes; the commit is on
the slug's branch.

#### Task 1.15: the patch and the close mail

**Covers:** 14

- [ ] **Step 1: Ask the Mayor, then `nix flake check`.**
- [ ] **Step 2: Open the patch.**
  Push the branch and open the record's Radicle patch, with the Radicle skill.
- [ ] **Step 3: The close mail.**
  To the Mayor: the patch, the drafts to post, the proposed changes and the
  opening page, for the liaison to carry to the operator.

Verify: `nix flake check` passed; the patch is open; the mail is sent.

---

## The beads

The Mayor makes the part's beads with `gc weforge-method derive
docs/superpowers/plans/2026-11-26-main-call-cost.md --part 1 --city
~/cities/weforge` in weforge-method's scope: an epic labelled `main-call-cost`
and `member:weforge-method` at the change's priority, its tasks chained in plan
order. The Mayor charges a hand with the part rather than slinging the
convoy, as the agentic note says. This planning session makes none of them.

## What the Mayor places

Each heavy run, with its rough length. The hand asks before each, and runs it
only when no benchmark reading of the live city is timed and, so that the
windows can pass, not while metal-1's `tests/run` raises Babbie's steal.

| Task | Run | Rough length |
| --- | --- | --- |
| 1.3 | `main-stage1`, a Nix build of `gc` with its line's declared check phase (the series' `go test` selections), on the remote builder | 20 to 40 minutes |
| 1.3 | `release-bare` and `main-bare`, two Nix builds with no check phase | 10 to 20 minutes each |
| 1.3, 1.9 | per-call windows: probes at nice 19, one call at a time | 30 counted windows a pair, about 5 minutes each, over hours as the gate allows; deadline 72 hours |
| 1.8 | the patched pair's restore and starts | 5 to 10 minutes, then the cities idle at nice 19 until Task 1.11 ends |
| 1.9 | up to two profiling builds of the patched pair | 10 to 20 minutes each |
| 1.10 | twenty-four tick windows of twenty minutes (four conditions, six each), and nudge-on-route's 80 runs of up to 5 minutes | 10 to 16 hours of gated time |
| 1.12 | the bare pair's restore and starts, its windows (deadline 48 hours), up to two profiling builds | 5 to 10 minutes; hours; 10 to 20 minutes each |
| 1.12 | two stock cities' init, starts and windows (deadline 24 hours) | 1 to 3 hours |
| 1.13 | at most one bare build of newest main, and a pair restored for it | 10 to 20 minutes, then 1 to 2 hours of windows |
| 1.13 | the replay, only if a named hypothesis needs it | asked for with its length when named |
| 1.15 | `nix flake check` | 15 to 30 minutes |

No further Go test suite runs beyond the patched build's declared check
phase. The logger runs throughout, reading two files every ten seconds.

**What the Mayor has in place before charging the hand:** the part's beads by
derive; the hand's charge; the answer, standing for the part, of how the hand
learns that a benchmark reading or metal-1's `tests/run` is due (a mail
before each, or a schedule); and 10 GB free on `/var/mnt/scratch` for the
copies, two cities and the builds' outputs.

## The phases

| Phase | This plan |
| --- | --- |
| `phase:plan` | this plan, its review and its merge |
| `phase:build` | part 1, Tasks 1.1 to 1.15 |

No deploy: the record is text, so its merge moves the pin and nothing is
deployed.

## The review's round

One outside review of the first draft (`b5292dea`), by a Codex reader on the
other provider, read-only: 18 findings, 17 defects and one confirmation that
derive's form holds. All 17 were taken. What changed, in the order of their
weight:

- **The scratch environment could reach the wrong binaries:** `bin/in` now
  puts the city's `bin/` first on `PATH` and refuses to run unless `gc`,
  `bd` and `tmux` resolve there (Decision 3).
- **The inherited checks did not fail closed,** and one compared the live
  `GC_HOME`'s listing, which changes on its own: Decision 15's checks print
  `PASS` or `FAIL` and exit nonzero, and the live check reads the scratch
  processes' environments instead.
- **The control's residual was zero by construction:** bare `bd show` is now
  named as the calibration row, and the host factor's transfer is stated as
  an assumption with its spread (Decision 12).
- **The work's share mixed a live baseline with a scratch idle figure and
  units:** it is now a fit over the live readings on 1.5.1 alone, with each
  measure's baseline named (R0 for times, C0 for counts), and "not shown"
  where the fit does not show it (Decision 12).
- **The store load was one bead's reads, applied to counts:** it is now the
  ledger's mix of kinds at its rates, its achieved rate checked, each
  store-reading probe and the tick timed under it, and no store share applied
  to process counts (Decision 7).
- **The suspects' split mixed clocks:** client CPU, supervisor CPU and wall
  time are kept apart; `inittrace` is reported as partial start evidence; the
  load's cost comes from a controlled comparison with the memo off; `strace`
  keeps paths (Decision 11).
- **The comparison's scripts could not carry over unchanged:** Task 1.7 now
  adapts them, writes the new ones, and proves each on a fixture.
- **The harness lost evidence and could hang:** it keeps every call's output,
  user and system CPU, start and end, and kills a call's process group at its
  timeout; failed calls are kept and never counted (Decision 5).
- **The event shift put the hour in the future:** the hour now ends at the
  run's invocation, the log is replaced only with the supervisor stopped, and
  the served head is checked before the run (Decision 8).
- **The routing load did not define its work:** it names the emitting
  command, distinct beads, the targets' distribution and scripted target
  sessions, checks its rate, and a timeout not seen in scratch is "not
  reproduced" with the missing conditions named (Decision 8).
- **One window rule could not serve the idle tick:** per-call and tick
  windows now have their own rules, from raw counters at each window's
  boundaries, with a gap rule (Decision 4).
- **The counts and verdicts were inconsistent:** the capacity card's 120
  calls are stated, the paired estimate and block bootstrap are defined,
  "inconclusive" is distinct from "not it", and a wall-time regression also
  triggers the follow-up (Decisions 4, 11).
- **The patched pair's profiles came after its cities stopped:** they are
  now taken in Task 1.9 while its cities run, as clients; bare `bd show` is
  not profiled; the profile's blindness to init is stated (Decision 2).
- **The stock cities lacked their fixtures:** a namespace preflight, `gc
  init`'s non-interactive arguments, a bead, the safety contract, and the
  capacity card reported as unavailable there (Task 1.12).
- **Literal commands and paths:** `git -C`, a `none` mode, binaries at
  `bin/gc`, absolute output links, and a `base` argument for newest main's
  build (Decisions 1, 3, 13).
- **The last timings and the replay had no lifecycle:** the teardown runs
  whether or not a task found anything, the logger runs to the last timing,
  and Task 1.13 decides the replay for each residual.
- **"No Go test suite runs"** now says that the patched build still runs its
  line's declared check phase.

**The patch's review** of the revised plan, a second Codex reader on the
final range, rejected it with eleven findings, each where the first round's
fix stopped short; all were taken:

- the harness now watches the call's process group to the end, marks a group
  that outlives its leader as a stray, and is proved on a fixture whose child
  ignores SIGTERM (Decision 5);
- the work's fit uses claims an hour of each reading's active span, with the
  span's steal as a second regressor and a moving-block bootstrap, and gives
  "not shown" or "not identifiable" where the evidence does (Decision 12);
- the store load's buckets are disjoint, since the ledger's show and query
  count is a part of its reads (Decision 7);
- each kind of row has its inputs, units and estimator, with processes a
  minute counted by the shims over the tick windows, the tick's store share
  taken on `main-stage1`, and the residual's interval from paired bootstrap
  draws (Decision 12);
- the start's init times are qualitative and never subtracted from CPU, and
  a probe whose load count does not change has an unidentifiable load cost
  (Decision 11);
- a nudge-on-route run is accepted only when invoked at or after the
  anchor, within 10 s, with under 1% of its lookback missed and the copy's
  head served (Decision 8);
- the logger stops after the replay, and every phase has a deadline
  (Decision 4, Task 1.13);
- readiness is the host's alone, and the cycle rule applies only to a
  per-call window's acceptance (Decision 4);
- the session check tells copied live sessions from the scratch-created
  scripted ones (Decision 15);
- the city-free scripts are written and proved in Task 1.1, before their
  first use;
- a newest-main build moves every identity stamp to its commit and starts
  from the fake vendor hash (Decisions 1, 13).

A read-only check of those eleven found seven closed and four short, and
three small defects besides; all were put right: the harness became its
call's subreaper with one SIGKILL and a final deadline, Task 1.4's fit
follows Decision 12, the anchor's two-minute rule counts what the lookback
misses and a read after the run checks the served interval, `cycles.py` is
copied in Task 1.1, the tick windows are six per condition so that the
bootstrap can resample them, and the restart time and the windows' count
read the same everywhere.
