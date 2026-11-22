# City performance: implementation plan

Date: 2026-11-21. Status: planned by a hand the Mayor charged on 2026-11-21,
from the approved spec and the findings beside it, after the source traces
the spec leaves to the plan were run (What the plan established),
revised from its outside review ([The review's round](#the-reviews-round)),
and revised again for the operator's decisions of 2026-11-21 on the bead
read's figure, the figure for `gc events`, the reference machine and the
host reading, each stated where it applies, with its reason where one was
given. Part 3, the new part 8, Decisions 12, 17, 24, 26, 27 and 29, Tasks 4.1
to 4.4 and step 0's safety checks are revised from step 0's record,
`docs/evidence/2026-11-city-performance-step0.md`, cited as "step 0's record".
Slug: `city-performance`.
Home: weforge-method, with parts in weforge-infra and one change beside the
parts in pentaxis93-nix-config.

**Spec:** `docs/superpowers/specs/2026-11-21-city-performance-design.md`
(weforge-method). The findings it rests on are
`docs/evidence/2026-11-city-performance-findings.md`, cited as "the findings".

> **For agentic workers:** parts 1, 2, 3, 4, 7 and 8 are weforge-method rig
> parts, and parts 5 and 6 are weforge-infra rig parts, each built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each, slung
> by the Mayor) from the build inputs `gc weforge-method derive` makes from
> this plan. A task's brief is what its bead carries, with this plan's Global
> Constraints and Decisions. Three pieces of work are not derived parts:
> [the one build](#beside-the-parts-the-one-build), pentaxis93-nix-config's,
> which a hand carries; [step 0](#part-3s-step-0-the-measure-phase), part 3's
> measurements in scratch cities, which a hand carries under the measure
> phase; and [the readings and the exit](#the-phases-and-what-the-mayor-holds),
> which are the Mayor's. Steps use checkbox (`- [ ]`) syntax; each carries
> only its step's title, and the step's instruction follows it.

**Goal:** under normal load the city is limited by its tokens, not by its
machine: every one-shot `gc` command loads the city's config at most once, the
per-prompt hook passes with margin and records a timeout, the controller's
tick fits inside the patrol, a standing benchmark judges the city against the
operator's figures and catches a regression, and the fixes reach a first
user's install as the city's own carried patches, each on the ledger and
prepared for upstream.

**Architecture:** the pack's flake already builds the `gc` every install runs,
Gas City v1.5.1 with #7497. This change makes that one patch a series, with a
routine that applies it to the tag, runs Gas City's own suite against a
recorded baseline and regenerates the patch files, and Babbie takes its `gc`
from that build alone. Part 1 adds a per-invocation memo of the composed
config inside `internal/config`. Part 2 trims the hook's store reads, takes
the wrapper's load away and records each timeout as an event. Part 3 measures
the tick in scratch cities first, then builds the store-query sites the
measurement keeps. Part 4 is the benchmark in the pack: the counts, a timed
reading, and an order that watches the files the city already writes and
starts the reading once per deploy side. Parts 5 and 6 are Babbie's
infrastructure and the reference machine, in weforge-infra, each settled by a
reading first. Part 7 is the upstream package.

**Tech Stack:** Gas City v1.5.1 (Go 1.26.10, `CGO_ENABLED=0`, the release's
own build in `nix/gascity.nix`) with #7497; the patches are Go in upstream's
own idiom. They are upstream's program in its language, which the operator
decided on 2026-11-20 the city fixes itself, so they fall under
weforge-commons ADR 0014's "Programs WeForge runs but does not write" as
patches to that program, never as programs of WeForge's own. The pack's
programs are Rust (edition as `Cargo.toml` sets it) with the crate's existing
dependencies and no new one: `serde`, `serde_json`, `toml`, `clap`, `libc`,
`regex`; `gzip -dc` and `tmux` as child processes, as the channel calls
`curl`. bd 1.3.2 and Dolt 2.6.2 as `nix/beads.nix` pins them; Nix flakes;
NixOS modules in weforge-infra and pentaxis93-nix-config; Radicle 1.10.3.

## The order

The parts are slung in this order, each after the one before it has merged
and been delivered, except where a line says otherwise. Each delivery is the
Mayor's, and every deploy restarts Babbie (weforge-infra's `AGENTS.md`), so
each is a planned restart, gated and announced as native-continuity's
practice has it, with the liaison told before it.

1. **The one build** (pentaxis93-nix-config). Babbie takes `gc` from the
   pack's flake and its own copy of the build and of #7497 is removed. It
   merges before part 1's first deploy and is delivered with it, so that the
   first patched `gc` reaches Babbie from one build.
2. **Part 1, load once**, and **step 0** at once beside it: step 0 runs in
   scratch cities on the build at hand and needs nothing of part 1 except the
   count probe, which it builds itself.
3. **Part 2, the hook**, slung after part 1 merges, where the spec has it
   start at once beside part 1: both change the patch series and
   `nix/gascity.nix`'s test subset, so two convoys at once would conflict at
   every export, and the hook's count of loads assumes the memo. Parts 1 and
   2 may share one deploy.
4. **Part 4, the benchmark**, may be derived now that step 0's record has
   settled the benchmark's session (Decision 17), and slung beside part 1
   or 2: it changes only the pack's own Rust and orders. Its reading needs part 2's hook-timeout event
   for the watch, so the watch's order is started by the Mayor only after
   part 2 is delivered (Task 4.6).
5. **Part 8, the store-independent sites**, is slung after part 2 merges, for
   the same reason part 2 follows part 1, and waits on no reading and on no
   decision of the operator's: its two sites are needed whichever store the
   city keeps (Decision 29).
6. **Part 3, the tick's sites and the load patch's held revision**, is
   derived only after step 0's record has merged and the host phase has taken
   its after-deploy reading, and this plan's part 3 has been revised from
   both, as the spec's "What step 0 decides" orders. Step 0 sends the native
   store to the operator, so part 3 waits for the operator's decision
   (Decision 29). The two sites needed on either path are part 8's.
7. **Part 5, Babbie's infrastructure**, is derived after the host phase's
   reading settles whether it stands (The phases).
8. **Part 6, the reference machine**, on `gylf`
   ([part 6](#part-6-weforge-infra-the-reference-machine)). It waits on no
   reading of Babbie's host, since the machine is not one of its guests.
9. **Part 7, the upstream package**, after the last patch has landed and its
   reading is kept.

**What each delivery needs from the Mayor.**

| Work | Deploy (Babbie restarts) | Pin moves | Other needs |
| --- | --- | --- | --- |
| The one build | yes, with part 1's | no | none beyond the deploy |
| Part 1 | yes: the patched `gc` | yes (`nix/` is in `PROGRAM_PATHS`, so the pin waits for the deploy) | the liaison told first; after it, experiment E2 repeated at normal load with the kill switch (The phases) |
| Step 0 | no | no | when the scratch cities run, so that they never load the machine during a reading; copies of the stores restored from the live backups, which reads them and writes nothing live |
| Part 2 | yes: the patched `gc` (may share part 1's) | yes | the liaison told first |
| Part 3 | yes, per site or batched | yes | the operator's decision on the native store first, which step 0 calls for (Decision 29) |
| Part 8 | yes: the patched `gc` (may share part 2's) | yes | the liaison told first |
| Part 4 (after step 0 settles its session) | yes: the new program `weforge-benchmark`, with the delivery's pentaxis93-nix-config commit also adding it to `modules/weforge-method.nix`'s list of programs | yes | the benchmark's session bead created once in the city's store (Task 4.3), a write to the live store, so the Mayor's leave; the watch started by the city's override (Task 4.6); one quiet run per machine per deploy side; the work that gives each reading its normal load |
| Part 5 | yes: weforge-infra's (the paths' copy runs at Babbie's boot) | no | the host reading, which the operator takes (The phases) |
| Part 6 | the reference machine's install from OVH's rescue, and its first deploy | no | the rescue's root password, which OVH gives the operator, at the install; the city's making in its account and its sessions' credentials; the showing that the city runs there, before its first reading; its normal load, which spends the city's capacity |
| Part 7 | no | no | the operator files; nothing is filed by a session |

## Global Constraints

Every dispatched task carries these in its brief.

- The spec is on weforge-method's `main` at its path. A brief that names a
  passage of it, as "the spec's "Part 1: load once"", means that passage, read
  there whole; the brief and the Decisions win where they are more exact.
  The plan is on `main` beside it: a brief that names "row <n>" means that
  row of [What the plan established](#what-the-plan-established), and
  "Decision <n>" that entry of [Decisions this plan makes](#decisions-this-plan-makes).
- **No test freezes approved text** (the operator's decision of 2026-11-19).
  No new or changed test compares prose with a stored copy or asserts a
  sentence or phrase of a help file, a record, the ledger, the ADR, a README
  or a mail. Tests of the machinery that carries text are wanted: that a help
  file exists for each command form a program parses, that a record is found
  by its title, that a mail or a result file carries a fact (a measure's
  name, a count, a deploy side) where a reader finds it.
- **The live city is untouched by every task.** No test, step or verification
  runs `gc`, `bd`, `dolt`, `curl` or a pack program against the city on
  Babbie, its stores or its supervisor, or edits its `city.toml`, except the
  read-only measurements a Verify paragraph names and the acts a task marks as
  the Mayor's. Gas City's tests run in the routine's checkout; the pack's
  tests use the test double and temporary directories; a scratch city is used
  only where a task names one, and only after the safety checks of
  [step 0](#the-scratch-cities-safety-checks) pass.
- **A patch is developed in the routine's checkout, never in its file.** Each
  patch is one commit there, in upstream's idiom, touching as little as its
  fix needs; `nix/gascity-series.sh export` writes the patch files from the
  commits. A patch file is never edited by hand.
- **Gas City's whole suite** runs in the routine's checkout against
  `nix/gascity-test-baseline.txt` (`nix/gascity-series.sh test`), never during
  a reading (ask the Mayor whether one runs), under `nice -n 19` with `-p 3`,
  started detached (`setsid -f nohup ... > <log> 2>&1 < /dev/null`) since a
  tool call ends after ten minutes, and read from the log's end. `free -m`
  first; stop below 2 GiB available.
- **Nothing private, no store IDs.** Every commit message, patch, fixture,
  result file, bead comment and mail is public: it names the change by its
  slug, `city-performance`, never by a store ID, names no host path of the
  operator's home beyond what the repository already names, and holds nothing
  of the operator's own record. A result file holds no store ID.
- **Every rule is given with its reason,** in the style of the text it joins,
  written with the pack's documentation skill (`weforge-method.documentation`)
  from the spec's declarations and this plan's, and nothing beyond them. No
  em-dashes in any text.
- **One reader of each signal.** The tick's durations are read only by
  `benchmark::trace` (Decision 21); the event log's tail only by
  `benchmark::events` (Decision 22); a reading's result only through
  `benchmark::result` (Decision 19); a Gas City load's count only through the
  memo's counter (Decision 5).
- Pack tests follow `tests/wake.rs`'s style: a program runs by its binary
  with the test double linked as `gc` and `bd`, answering from a fixture keyed
  `["<program>", [<args>]]`. Gas City tests follow the file they join. A new
  or changed test is seen failing before its code changes.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`; this change writes one (Task 1.1), and a test finds it by its
  title, so that a renumbering at integration changes no test (ADR 0001).
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows; a patch's commit in the routine's checkout has
  an upstream-style subject (`config: share one composed load per command`).
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/city-performance/target`. Go runs locally
  from the pack's own Go (`nix shell .#gascity-go`, Task 1.1). One Nix command
  at a time. `nix flake check` is started detached and read from its log.
- Each task ends with its named tests passing; a Rust task also with `cargo
  clippy --all-targets -- -D warnings` and `cargo fmt --check`; a Go task also
  with `gofmt -l` empty on the files it touched and `go vet` on their
  packages. A part's last task runs `nix flake check`, weforge-method's
  `Checks:` line.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep their
  words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before it
  alone.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **A caller never sees another's changes.** Every hit hands out a copy; no
   code path returns the master; the verify switch is on in the suite
   (Tasks 1.2, 1.3).
2. **The memo never outlives its command.** No long-lived entry point begins
   it, an entry older than 10 s is never served, and the supervisor and the
   controller load exactly as upstream wrote it (Tasks 1.3, 1.5).
3. **A write `gc` makes is seen by its next load,** including the built-in
   refresh that writes and `.gc/site.toml` (Task 1.4).
4. **The hook reads for the same recipients.** The fast path is taken only
   where the ladder would have found the same one session, and the ladder
   stays for every other case (Tasks 2.2, 2.3).
5. **A hook's timeout ends its clients and never a store's server,** a bd's
   own timeout ends only its own group, and the event never changes the exit
   code (Tasks 2.4, 2.5).
6. **A site keeps its invariant,** each named in the spec's table or in its
   task, and its test holds it (parts 3 and 8).
7. **The reading never runs as a real session,** creates or changes no bead
   but its own, and keeps its own time under its cap (Tasks 4.2 to 4.4).
8. **A trace that cannot be read is a breach,** never a clear (Task 4.5).
9. **A scratch city cannot reach the live city:** every safety check runs
   before it starts, and a task cannot pass without them (step 0).

---

## What the plan established

The spec leaves twenty items to the plan ("Left to the plan"). The table
splits its list of entry points from its list of writes, and its last item,
each part's phase bead, is in [The phases](#the-phases-and-what-the-mayor-holds).
Each was
settled by reading Gas City's source at v1.5.1 with #7497, the investigation's
raw traces, bd 1.3.2 in a scratch store, and the repositories named. Paths in
Gas City are relative to its checkout; line numbers are at that version.

| # | The spec's question | The answer |
| --- | --- | --- |
| 1 | The routine that applies the series | `nix/gascity-series.sh`, glue over `git`, `go test -json`, `jq` and `comm`, reading the one list of patches in `nix/gascity-series.txt` (Decision 1, Task 1.1). |
| 2 | The duplicate `gc` build | pentaxis93-nix-config builds the same file and a byte-identical #7497 patch (`modules/gascity/packages.nix`, differing only in exporting `src`). It already takes the pack's flake as its `weforge-method` input, and the flake exports `gc-unwrapped`. Babbie takes that; the copy is removed ([the one build](#beside-the-parts-the-one-build)). |
| 3 | The long-lived entry points | `supervisor run`; `start --foreground` and `--controller`; `convoy control --serve` and `--follow`; `events --follow` and `--watch`; `session logs -f`; `supervisor logs -f`; `trace tail`; `bd show --watch`; `nudge poll`; `session attach` (Decision 4). The 10 s bound covers waiters (`prompt --wait`, `stop`, `maintenance --wait`) and a plain `gc start`, which can pass 10 s. |
| 4 | `gc`'s own writes that reset the memo | Every write funnels through: the site-binding writers (`internal/config/site_binding.go`), `configedit.Editor.write`, `writeCityConfigForEditFS` (`cmd/gc/cmd_agent.go:258`), `writeCityPackManifest`, `packman.WriteLockfile`, `SyncLock`, `InstallLocked` and `EnsureRepoInCache`, `EnsureBuiltinRuntimeAssets` past its fast path, the `configedit` agent and formula writers, and the raw writes at `doctor_provider_catalog.go:210` and `cmd_init.go:2275` (Decision 6). |
| 5 | The mechanism that keeps one invocation's memo from another | One slot, taken by compare-and-swap in `runWithRootCommandOptionsAndLifecycle`; a second taker marks it contested and nobody is served until it empties (Decision 3). No context reaches the 181 loader call sites, and `run` already saves and restores package globals, so it is not re-entrant today. |
| 6 | Whether `gc hook` or `gc hook run` reads the discovered pack commands | Neither. `cmdHookRun` loads nothing and runs `os.Executable()` as a fresh child; `hook` is a built-in, which packs cannot shadow (`coreCommandNames`). Adding `hook` to `rootCommandSkipsPackDiscovery` removes only the wrapper's advisory load. |
| 7 | Whether the reading's identity needs a bead in the live store | Yes. Without a session bead the `--inject` forms either fail resolution after walking the whole ladder and read no mailbox, or, for a name that matches a configured named session, read or materialize a real one; and the scans' cost scales with the live store's wisps (Decision 17). |
| 8 | The copier | Both types hold only bool, numbers, strings, maps, pointers, slices and structs (79 struct types walked); no interface, func, channel, mutex or time; eight unexported fields, two of them scalars on `Agent` and the rest in `Provenance` and its revision snapshot (Decision 2). |
| 9 | `gc bd show`'s second bd process and git children | The first bd is upstream's by-ID front door, which probes the bead's residence because the city has a class binding (`maybeRouteBdByID`, `cmd/gc/cmd_bd_by_id.go:1066`); upstream decides ownership by residence for every subject by design. The second is the passthrough. Of the eight git processes, two are each bd's own `rev-parse` and six are the pack validation inside the load (`validateLockedRemoteCache`), once per process. None goes without departing from upstream's residence rule, so the bead read's figure is set from part 1's first reading (Decision 9). |
| 10 | The hook's four ephemeral scans, and each hook's bd count | Mail check calls 5, 7, 12 and 14 of its 16: `bd query ephemeral=true --limit 0`, from `beadmail.Provider.recipientRoutes` resolving each recipient through `session.Store.ResolveMailboxAddress`, uncached and once per recipient, with the metadata filter applied after the fetch (`listEphemeral`, `internal/beads/bdstore.go:2974`). Upstream's `mailIdentitySessionCache` serves another layer. Held to: mail check 3 bd calls, nudge drain 1 with an empty queue, the wrapper none (Decision 11). |
| 11 | Whether the hook's grandchildren are in the wrapper's process group | No. On Linux every bd sets its own process group and `Pdeathsig: SIGKILL` (`internal/beads/exec_timeout_linux.go:26`), so the group kill reaches a bd only through its parent's death, and bd's own children not at all. bd's timeout kills its own group (`killCommandTree`), so bd cannot join the hook's. A managed Dolt that a hook's recovery path starts leads its own group (`dolt_start_managed.go:1189`) (Decision 13). |
| 12 | The step of a Gas City bump that takes the bd counts | Task 4.1's `weforge-benchmark counts`, run in a scratch city on the new build, named in `docs/delivery.md`'s bump procedure. |
| 13 | The hook-timeout event's payload | `hook.timed_out`, payload `command`, `session_id`, `timeout_s` (Decision 14). |
| 14 | The session identity the reading times the hooks under | A session bead of the benchmark's own whose `state` is one the reconciler does not know, with an alias that matches no configured agent or named session, proved in step 0's scratch city (Decision 17). |
| 15 | Whether bd can label, set metadata and close in one call; whether `bd query` takes a metadata clause | One `bd update <id> --add-label L --metadata '{...}' -s closed` labels, merges the metadata and closes, but cannot set `close_reason`, which only `bd close --reason` and `bd batch`'s `close` set. `bd close --json` echoes the closed status and its reason. `bd query` has no metadata field. `bd list --include-ephemeral --metadata-field k=v` filters both tiers in an embedded store, but step 0 found that in proxied-server mode `bd list --include-ephemeral` returns no ephemeral row at all, so neither command filters the ephemeral tier by metadata in the city's mode. |
| 16 | The completion sweep's query and its bound | Two queries: every root not closed, and closed roots closed within 24 hours (`bd list --all --closed-after`); the unbounded list stays at a start-up sweep and once a day (Decision 25). |
| 17 | Which of the snapshot's loads follow a write or a long phase | Eight loads a tick, not six (`cmd/gc/city_runtime.go`): the initial, after the reap and after the drain-ack (each only after a write), after the demand phase (long), after the sync, after a soft reload, the undesired sweep's, and after the reconcile. Two can go: after the sync when it wrote nothing, and after the reconcile, whose carrier upstream already keeps current (`WriteBackReconcileInfos`). Together four bd calls a tick (Decision 26). |
| 18 | The route to the host | weforge-infra's route to a shell on `metal-1` is the operator's admin login, as its tools use from the workstations. Babbie's own key to the host is admitted only as `restrict,command="nix-daemon --stdio"` (`os/hypervisor/guests.nix`), so no session on Babbie can take the reading. The operator takes it, with the liaison, and the Mayor is given no route to the host (The phases). |
| 19 | The scratch cities' safety checks | [Step 0's checks](#the-scratch-cities-safety-checks), each a command whose output a task records, with three the spec did not list: the city's own tmux socket, no agent session able to start, and `.gc/site.toml`; and a ninth that step 0 added, for copied session beads, tmux and bd's metrics. |
| 20 | Whether the carried build binds another WeForge repository | It does, and the record is already proposed: weforge-commons ADR 0025, Proposed and passing by lazy consensus under its ADR 0016, has the definition's pinned set be the whole factory, Gas City among it, built by one flake with one lock. This change applies it, and the pack's ADR cites it with its status. No second record is proposed; if ADR 0025 is withdrawn, the pack's ADR goes to weforge-commons as a proposal of its own. |

Four facts the traces and the review turned up that the spec does not hold:

- **The supervisor's runner can resolve the bd binary with a config load for
  each bd call, and again on a retry** (`cmd/gc/bd_env.go:1636`, through
  `workspacePinnedBdBinaryOptional`, `:150`). Step 0's count found that it
  does so only where the environment is not already pinned: the supervisor
  makes 3 loads a tick, 2 of them this resolution in order dispatch
  (Decision 24).
- **`wisp_gc` runs inside the tick** (`cmd/gc/city_runtime.go:1472`), so its
  runs bear on the tick's p95, and it is a site, as the spec names it in that
  case. Step 0 read it once an hour at 37 to 66 s on the live city, purging
  nothing (Task 3.6).
- **`gc events --since 2m` reads the whole active event log twice** at a 2
  minute window: a backward walk that stops only at 501 matches or the file's
  start, then a forward scan (`cmd/gc/cmd_events.go:1103`,
  `internal/events/reader.go:595`). `activeScanStart` serves only `--seq`
  reads, which are what the pack's own programs use. Step 0 confirmed it and
  found three of Gas City's core orders running the `--since` form in normal
  work; at 250 MB one call spends 9.7 s in the supervisor's reader, which the
  memo cannot change, so the reader is a site (Decision 27, Task 8.2).
- **The memo's validation needs four more inputs than the spec lists:**
  `.gc/site.toml`, which every load reads and `gc rig add` and `gc init`
  write; `implicit-import.toml` where present; the absence of a
  `packs.lock` or a city `pack.toml` that does not exist; and each file's
  inode and change time beside its size and modification time, since an
  atomic rename on a coarse clock can keep both (Decision 6).

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief
can carry them. Each has its reason.

### The carried build

1. **The series and its routine.** The patches sit beside the #7497 patch as
   `nix/gascity-<name>.patch`, in the order `nix/gascity-series.txt` lists
   their names, one a line, `7497` first. `nix/gascity.nix` reads that file
   for `patches`, so the order has one source. `nix/gascity-series.sh` is the
   routine: `checkout <dir>` unpacks the tag's source from the flake
   (`nix build --no-link --print-out-paths .#gc-unwrapped.src`), makes it a
   git repository with the tag's tree as its first commit, and applies each
   patch as its own commit with `git am`; `test <dir>` runs `go test -json
   -count=1 -p 3 ./...` there, takes the names of the failing tests with `jq`,
   and compares them with `nix/gascity-test-baseline.txt` by `comm`, failing on
   any test that fails and is not in the baseline; `export <dir>` writes each
   commit after the tag to the patch file its position names, with `git
   format-patch --no-signature --zero-commit --no-numbered --full-index`,
   since the abbreviated hashes on its `index` lines would otherwise vary with
   the repository's size and git's version, so that an export
   of an unchanged commit changes no byte. #7497's file is converted to that
   form once, by Task 1.1, since today it is a plain diff under a prose
   header, which `git am` refuses. It decides nothing of its own; the
   comparison is `comm`'s. That keeps it glue, which weforge-commons ADR 0014
   allows in shell. The baseline is recorded once by Task 1.1, at v1.5.1 with
   #7497, in the routine's checkout, and changes only in a task that says why.
2. **The version names the series.** `gc version` reports `1.5.1+` and the
   series' names joined by `.`, as `1.5.1+7497.load-once.hook`, computed in
   `nix/gascity.nix` from the series file. Dots keep it one semver build
   metadata, which upstream's `productmetrics.classifyBuild` parses strictly
   (`internal/productmetrics/release.go:125`); a second `+` would make it a
   development build. A patch revised after it was
   first delivered takes a revision suffix in its name (`load-once-2`, since a dot separates names). So
   each deploy side has its own version, which the benchmark records. The
   flake's check that names `1.5.1+7497` reads the version from the build.
3. **One slot for the memo.** `config.BeginLoadMemo() (end func())` takes the
   package's one slot with an `atomic.Pointer` compare-and-swap from nil.
   `runWithRootCommandOptionsAndLifecycle` calls it beside its save and restore
   of the package globals (`cmd/gc/main.go:181`) and defers `end`. A second
   `Begin` while the slot is held marks the slot's memo contested and returns
   an `end` that does nothing; a contested memo serves no load and stores
   none until its owner's `end` empties the slot. The spec asks that one
   invocation's memo is never served to another, which this holds, and that
   one invocation turning the memo on or off never changes another's. Without
   an identity per call that second rule cannot hold literally: Go has no
   goroutine-local value, and no context reaches the loaders. This plan reads
   it as the spec's own reason gives it, "not a package-wide switch that a
   parallel test can flip under another": a second invocation can only make
   the first one's memo stop serving, which is slower and never wrong. A real
   `gc` process is one invocation, and `run` already races on its globals when
   two run at once, so the contested case is reached only by tests.
4. **The long-lived entry points** are named in one function,
   `memoNeverBegins(args []string) bool`, beside `rootCommandSkipsPackDiscovery`
   in `cmd/gc/root_argv.go`, and a table test holds the list of row 3 above.
   The age bound of 10 s is the guard that fails safe for every other form.
5. **The count.** The memo counts real loads at each miss in an
   `atomic.Int64`, as `hostedCredentialProbeLoads` does
   (`cmd/gc/bd_env.go:785`). `GC_LOAD_COUNT=1` makes a command print one line
   to standard error at exit, `gc: config loads: <n>`, through the root's
   lifecycle; Task 4.1 reads it.
6. **Validation and resets.** A hit is served only when every file in the
   entry's validation set has the size, modification time, change time and
   inode it had at the store, and every file recorded absent is still absent.
   The set is the load's `Provenance.Sources`, `packs.lock`, `.gc/site.toml`
   and `implicit-import.toml`. `config.ResetLoadMemo()` is called by every
   writer of row 4 after it writes, so that a write the stat check could miss
   (the built-in refresh writes the cache, which is not in the set) is seen.
   `EnsureBuiltinRuntimeAssets` resets only when it got past its fast path.
7. **What is stored.** No caller changes `GC_HOME` or `HOME` in the middle
   of a command: the only non-test environment writes are `BEADS_ACTOR` at
   the supervisor's start, `GC_BOOTSTRAP` in the doctor (restored, and its
   bootstrap's write of `implicit-import.toml` is in the validation set), the
   native store's `BEADS_DOLT_*` projection (restored) and telemetry's
   variables. So neither joins the key. Only a load from the real filesystem
   (`usesOSFS`, `cmd/gc/embed_builtin_packs.go`) with no extra includes and
   without `AllowMissingProviderReferences`; never an error. The key is the
   cleaned absolute path and the two options of the spec. An entry records
   whether it built the revision snapshot; a load with default options is
   served only by an entry that has it.
8. **The kill switch and the fault path.** `GC_NO_LOAD_MEMO=1` keeps the slot
   empty. A panic or error inside the memo's own code (the copy, the stat) is
   recovered and falls through to a real load. `GC_LOAD_MEMO_VERIFY=1` makes
   every hit recompute a SHA-256 of the master's canonical JSON form and fail
   the command on any difference from the one taken at store; the suite runs
   with it on through `TestMain` in `internal/config` and `cmd/gc`.
9. **The bead read.** The front door's probe and the passthrough's read are
   both kept: removing the probe departs from upstream's rule that ownership is
   decided by residence, and the city has a class binding. With the memo, `gc
   bd show` is one load, two bd processes and eight git processes. At the
   baseline's unit costs that is 0.22 s and two reads of 0.30 to 0.44 s,
   about 0.9 to 1.1 s at the median, which the spec's set median of 0.7 s
   cannot hold. So the bead read's figure is set from part 1's first reading
   and not held at 0.7 s, and Gas City's residence rule is kept: the
   operator's decision of 2026-11-21, for the reason that meeting 0.7 s
   would mean departing from a deliberate upstream design, and upstream is
   the anchor. That reading's median and p95 of `gc bd show` at normal load
   ([The phases](#the-phases-and-what-the-mayor-holds)) become the measure's
   median and p95, as read and with no margin added, since the figure states
   what the kept design costs, and a later rise past it is a regression the
   reading and No collapse catch. The hand the Mayor names for that
   reading's record writes them into `figures.toml` (Decision 16) in the
   same change, dated by the reading, or into Task 4.4's brief where part 4
   has not landed, and the operator is told through the liaison. The bare
   `bd show`'s 0.5 s stays. It is a departure from the spec's table of
   figures, and it answers the spec's open question of whether the bead
   read's figure stands. Task 1.6's record is unchanged by it: the trace of
   these processes and their cost against the spec's 0.7 s is the evidence
   the decision rests on. The six git processes of the pack validation go
   only with the stamp that is held for the after-deploy reading (Task 3.1).
   On 2026-11-22 the operator set the figure from part 1's full reading
   (`gc bd show` at 0.82 s and 1.79 s) at a `gc` call's own, a median of 1 s
   and a p95 of 2 s, in place of the reading's numbers, and the bare read's
   median of 0.5 s stays; `figures.toml` judges it.

### The hook

10. **The wrapper loads nothing.** `hook` joins
    `rootCommandSkipsPackDiscovery`. `mail` and `nudge` do not: their one load
    after part 1 is the shared one, and a pack command under either name
    would stop resolving.
11. **Identity once, by the session's own bead.** In `gc mail check`, where
    `GC_SESSION_ID` names a session bead that has no alias history and whose
    alias equals `GC_ALIAS` when that is set, the recipient routes are that
    bead's own (`session.RecipientRoutesFromInfo`,
    `internal/session/address_directory.go:208`), the bead read once is
    reused for the addresses, and the messages are read once for all routes
    through a new `beadmail.Provider.CheckRoutes(routes)`. That is three bd
    calls: the bead's `show`, the messages' `list`, and their filtered wisp
    `query`. In every other case the ladder runs as today. The set of routes
    read is the same, because today's recipients are all addresses of that one
    session; the case where it would not be, a history alias another live
    session now owns, keeps the ladder. In `gc nudge drain`, where
    `GC_SESSION_ID` and `GC_ALIAS` are both set and the bead named by the ID
    carries that alias, the target is that bead, read once and reused; that is
    one bd call with an empty queue. Otherwise the alias is tried first, as
    today.
12. **The unfiltered scans go with the ladder's use.** The fast path makes
    none. A scan still made on the fallback ladder stays as it is: step 0
    found that no bd 1.3.2 command filters the ephemeral tier by metadata in
    proxied-server mode, so the site that would have narrowed it is dropped
    (step 0's record, section 3).
13. **Ending a hook's clients.** bd keeps its own process group, since its
    own timeout kills that group and would otherwise kill the hook's child
    with it. `exec.CommandContext` runs the child's `Cancel`, today's group
    kill from `prepareProviderOpCommand`, inside `Run` the moment the deadline
    passes, so the read must happen there: `cmdHookRun` wraps `Cancel` so
    that it first reads, from `/proc`, every descendant of its child, then
    kills the child's group as today, then kills each process it read by its
    own PID, never by group. It kills by PID because bd's wrapper script can
    leave a store's server in bd's own group (its fallback start,
    `nohup sh -c '... exec dolt sql-server ...' &`,
    `examples/bd/assets/scripts/gc-beads-bd.sh`), so a kill of bd's group
    would end the server. The read skips, with everything below it, a process
    that leads its own session (a store's proxy), a process whose argv is city
    infrastructure (`proctable.IsCityInfrastructureArgv`, read from
    `/proc/<pid>/cmdline`: gc's managed Dolt scope watchdog, which production
    starts by default and which leads a group but no session, and bd's
    `db-proxy-child`), and a process named `dolt` (the server). Ending the
    watchdog or the proxy takes the city's store down, so none is ever read,
    and a test holds that with the watchdog on. bd's own children, which
    `Pdeathsig` does not reach, are read as descendants and ended by PID. The
    rule is a denylist, so a store process of a kind none of these names would
    be ended; the live city has no other.
14. **The event.** `events.HookTimedOut = "hook.timed_out"`, beside
    `hook.claim.reclaimed_stale`, in `KnownEventTypes`, with
    `HookTimedOutPayload{Command string "command"; SessionID string
    "session_id,omitempty"; TimeoutSeconds int "timeout_s"}` registered in
    `internal/api/event_payloads.go`. `Subject` is the command, `Actor` is
    `eventActor()`. The write follows `emitQueryFailure`: the city is found by
    `resolveCityForDiscovery()`, which reads no config, and the record is made
    under a bound of 250 ms in a goroutine the wrapper waits for no longer than
    that, so a failed or slow write changes neither the exit code nor more than
    that bound of the hook's time. (`resolveCity()` is not used: with `GC_CITY`
    set and `GC_RIG` unset, as for every city-scoped session, it composes the
    whole city to look for the rig the directory is in, and that load is the
    cost that times a hook out. The discovery resolver is the same chain in
    advisory mode and skips the load; the event needs only the city's path.)
    The generated schema files are regenerated by upstream's `make spec-ci`;
    the dashboard's generated client and bundle are regenerated only if a Go
    test or the build compares them, and otherwise left, with the upstream
    package's entry saying that upstream's `make dashboard-ci` regenerates
    them.

### The benchmark

15. **One program.** `weforge-benchmark`, `src/bin/benchmark.rs` over
    `src/benchmark.rs` and `src/benchmark/`, with the subcommands `counts`,
    `reading`, `ledger` and `watch`. The command `gc weforge-method reading`
    runs `weforge-benchmark reading`; the order `benchmark` runs
    `weforge-benchmark watch`. It joins `docs/delivery.md`'s list of programs
    and pentaxis93-nix-config's comment that lists them.
16. **The figures are data.** `assets/benchmark/figures.toml` holds each set
    figure with its date, and the sampling rule; the exit measure's figure is
    absent until the operator sets it, and a measure without a figure is
    reported and not judged; so is the bead read until part 1's first
    reading sets its figure (Decision 9). A change of a figure is a change of
    that file and never of code. The spec's steal share of 5% is not in it:
    it judged whether `metal-1` was a fair place for the reference machine,
    which stands elsewhere (part 6), and steal is reported beside every
    figure on every machine. Both absent figures were set on 2026-11-22 and
    are in the file; the wait share's took a statistic of its own,
    `share_max`, read from the ledger as `cores_max` is.
17. **The benchmark's session is a session bead in a state of its own.** The
    spec asks for one bead made once and kept out of the reconciler's work.
    Upstream's controller starts a manual session whose template names a
    configured agent (`ComputeAwakeSet`, `cmd/gc/compute_awake_set.go:306`),
    and closes any session bead that is neither running nor wanted as
    orphaned (`cmd/gc/session_reconciler.go:2532`); without a session bead
    the `--inject` forms do not take their real path (row 7). Every mailbox
    resolver requires a session bead (type `session`, or the `gc:session`
    label on an untyped bead), and the reconciler lists exactly those. But
    the reconciler skips a bead whose `state` is not one it knows, before the
    orphan close and the start path, and stamps it once
    (`unknown_state_first_seen`, `unknown_state_value`,
    `unknown_state_escalated_at`); the resolvers never read `state`. So the
    benchmark's session is a bead of type `session` with the label
    `gc:session`, priority 1, no `template` and no `manual_session`, whose
    metadata holds the alias `benchmark` as `alias` and `session_name`, the
    state `benchmark-fixture`, and the three stamps already set with that
    state, so that the reconciler writes nothing to it. Step 0 proved it in a
    fresh scratch city (step 0's record, section 5): it stayed byte-identical
    over 30 ticks and a supervisor restart, was never started, and made the
    mail check resolve it and read its routes and messages, and the nudge
    drain resolve it and read its step queries. The two other candidates
    failed: a bead that is not a session bead never resolves, and the
    hooks' explicit-target forms resolve through the same session beads. The
    alias `benchmark` must match no configured agent or named session, and the
    bead is given no work. Priority 1 keeps it out of the reaper's close of
    beads untouched for 720 hours, which takes priorities above 1; a
    standalone `gc start` that reconciles without the supervisor would close
    it, and a reading that finds it closed refuses. It holds the spec's rules:
    it is made once, by the Mayor, in the city's store; it holds no mail; it
    is never a real session's identity; a reading reads it for `gc bd show`
    and `bd show`, creates or changes no other bead, and refuses when it is
    gone, never making a second. Its ID is kept in the pack's state
    directory, never in a result. It rests on an upstream behaviour, not on a
    patch, so a Gas City bump that changes the unknown-state guard is caught
    by Task 4.3's scratch proof, which `docs/delivery.md`'s bump step runs
    with the counts.
18. **The schedule.** A reading runs at least 60 minutes and until every
    measure has its minimum count, to a ceiling of 150 minutes; at the
    spec's figures the samples need about 620 s of active time with four cheap
    calls, and about 720 s with `gc events --since` as the fifth (Decision
    27), more than 15% of 60 minutes, so a run of 60 minutes alone could never
    be judged near its figures. Its samples are
    interleaved in a fixed rotation (the five cheap calls, then the card and
    the hook pair every third round), one call at a time, at evenly spaced
    starts. Before each call it compares its active time so far with 15% of
    the elapsed run, and skips the call if the call's last duration would take
    it over; each measure's count is recorded, and a measure short of its
    minimum (100 or 30) is not judged.
19. **The result.** One JSON file per reading,
    `<pack state>/benchmark/readings/<UTC start>.json`, never overwritten,
    holding the context (load average, steal, the event log's size, `gc
    version`'s line, the pack's pin, the deploy side, the machine, who started
    it), each measure's count, median, p95 and verdict, the ledger's figures,
    the active time, and whether the run was judged. `benchmark::result` alone
    writes and reads it.
20. **The deploy side** is the pair of `gc version`'s first line and the
    pack's pin in `packs.lock`, so a deploy that changes either is a new side.
21. **The tick's durations** are the cycle records of upstream's session
    reconciler trace, which writes them in its baseline mode without being
    armed (`.gc/runtime/session-reconciler-trace/segments/`). Task 4.5 shows
    on a scratch city that they are written unarmed before the watch relies
    on it; a segment that is missing, unreadable, or holds no cycle record in
    the last hour is a breach.
22. **The event log's tail** is read by sequence: the watch keeps the last
    `seq` it read, reads `events.jsonl` from the offset it reached while the
    file's inode is unchanged, and after a rotation first reads the archive
    whose name's sequence window holds the next `seq`
    (`events.jsonl.archive-<ts>-seq-<first>-<last>.gz`) through `gzip -dc`.
    A rotation renames the log to `events.jsonl.rotating-<ts>-seq-<a>-<b>`
    before it compresses it (`internal/events/rotation_archive.go:63`), so
    where no archive yet holds the next `seq` the watch reads that file. Where
    the cursor is older than the oldest archive kept, the gap is a breach of
    its own, told once, and the watch starts again at the log's head.
23. **The watch tells by native-watch's form.** The spec's watch wakes the
    Mayor once at a breach's start and once at its clear, and says it is built
    against whichever form is on `main`. On `main` today a watcher's mail
    carries one stable key for its condition and is sent at each run while the
    condition holds and no mail with that key is open (native-watch part 1).
    So the breach is mailed with the key `weforge.benchmark.breach` while it
    holds, by the wake's sending path, and the clear once, with the count of
    runs it held, keyed `weforge.benchmark.clear.<start>`. The watch's reads
    make no `gc` or `bd` call; a send does, and while a breach holds each run
    makes one send, which `gc`'s dedup suppresses while the mail is open. That
    is one `gc` call every 15 minutes during a breach, the exception the watch
    exists to tell.

### The tick

24. **The supervisor's loads.** Step 0's count found the supervisor making 3
    config loads a tick (step 0's record, section 1): 2 of them resolve the bd
    binary for the orders' exec environment in order dispatch, about 3.8 s of
    an ordinary tick of about 30 s, and its other bd calls take the binary
    from an environment already pinned. On the bd path the loads are a small
    share of the tick; on the native store the two resolutions remain, about
    4 s of a tick of about 8 s, both timed on the scratch layout, which runs
    longer than the live one. That is the spec's case of loads being a
    material share of the tick, whose remedy the spec names as extending the
    memo to the supervisor. This plan departs from that remedy: part 1 is not
    revised, and Task 8.1 narrows the one call site instead, for the reason
    that the material loads are all of one value, which a cache of that value
    serves with no copier and no validation fit for a long-lived process,
    while the memo would hand the supervisor's reload the whole config. The
    departure goes to the operator with the native store (What goes to the
    operator). The resolved pin is kept by the inputs it depends on: the
    `[workspace.env]` table of the composed config, whose sources are
    validated as Decision 6 validates a load's, the expanded values of
    `BD_BIN` and `PATH` and of every ambient variable the table's values
    reference, since `workspacePinnedBdBinaryOptional` expands them
    (`expandEnvMap`), and an executable check of the path at each hit; an
    error is never kept.
    That keeps one value, not the whole config, so no caller can be handed
    another's changes, and it needs none of the copier. The 34 loads a tick
    that the orders' one-shot `gc` processes make are each process's own, and
    part 1's memo is what removes them.
25. **The completion sweep** reads, in two queries, every workflow root that
    is not closed (`--status open,in_progress,blocked,deferred`) and the
    closed ones closed in the last 24 hours (`--all --closed-after`), since
    bd joins the two filters by AND and one query of both returns nothing; which covers more than two of its
    hourly sweeps since the emit and stamp passes are separate. The unbounded
    list stays at a start-up sweep and once a day, so a closed root whose stamp
    write failed is still healed. Facts are deduplicated by journal key, which
    does not depend on which roots are read.
26. **The snapshot's reloads are left as they are.** The site would have
    used the sync's snapshot in place of a reload when the sync wrote nothing,
    and the reconcile's carrier in place of the last reload. Step 0 read the
    live trace: the session-snapshot loads cost nothing measurable there,
    since the caching store serves them, so the site saves nothing and is
    dropped (step 0's record, section 3).
27. **`gc events` under the 1 s figure.** The operator decided on
    2026-11-21 that the figure for a `gc` call's answer covers `gc events` in
    the `--seq` form the pack's programs use (`src/wake.rs`), unless step 0
    found normal work using `--since`, for the reason that the figure exists
    for the responsiveness of normal work. Step 0 found it: three of Gas
    City's core orders run `gc events --type <t> --since <window>` on every
    matching event, about 59 times an hour on the live city (step 0's record,
    section 4). So, by that decision's own condition, the figure covers that
    form too, and the reading times `gc events --type bead.updated --since 2m`,
    the form `nudge-on-route` runs, beside `gc events --seq`. Near the event
    log's rotation size one such call spends 9.7 s in the supervisor's
    reader, which the memo does not touch, so the reader's fix is part 8's
    Task 8.2.
28. **A run's bookkeeping in three calls.** The tracking bead is created
    first and alone, as today. After the run, one `bd update` labels the
    outcome and merges the run's metadata, and one `bd close --reason` closes
    it; its `--json` echo shows whether bd applied the close, and the reading
    that verifies it runs only on the retry path. Two calls, with the close in
    the update, would leave `close_reason` empty, which a city that validates
    on close refuses.
29. **The native store goes to the operator before any site is built.** On
    copies of the city's five stores, the native store took the supervisor
    from 174 bd processes a tick to 1 and the demand snapshot from 12.2 s to
    1.0 s (step 0's record, section 2), which is the spec's case of the
    native store removing most of the bd chain. Adopting it is the operator's
    decision, since it changes how the city's records are served: in
    `server` mode Gas City 1.5.1 runs one managed Dolt server for the city
    with every rig's database in the city's data directory, the pack's bridge
    refuses such scopes, and the stores' held paths and recovery change. The
    Mayor carries it to the operator with the trial's reading. Part 3 waits
    for that decision. Part 8 does not: its two sites stay needed on either
    path, the supervisor's bd binary, whose two loads are about half the
    native store's tick, and the event log's reader, which no store change
    touches. If the operator keeps the bd path, part 3 is built
    as it stands, with Tasks 3.2 and 3.3 kept only on the reading its lead
    names. If the operator adopts the native store, its adoption is a
    change of its own, designed from the trial, and part 3 is revised before
    it is derived: the sites that only save bd processes on the tick's path
    go, and each remaining site is kept only where a reading on the native
    store shows its cost.

---

## Parts, in order

### Part 1: weforge-method, load once

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.7 in order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge. It changes `nix/`, so its delivery is a
deploy of the patched `gc` (Babbie restarts) before the pin moves, with the
one build merged before it. The part is done when its merge is on `main`: the
series with its routine, baseline and record, the memo with its copier,
validation, resets, bound, switches and count, the long-lived list, the bead
read's trace recorded, and the patch on the ledger.

**Requirements**

1. The pack carries Gas City's fixes as a patch series its flake builds,
   ordered by one list, with a routine that applies the series to the tag,
   runs Gas City's suite against a recorded baseline and regenerates the patch
   files, and with the decision recorded as an ADR and #7497 on the ledger.
2. Within one command invocation the composed city config is loaded at most
   once for the measured commands, by a memo in `internal/config` that one
   invocation's slot alone serves, never past 10 s, with a kill switch, a
   fault path to a real load and a count of real loads.
3. Each caller receives its own deep copy of the config and the provenance; a
   test fails when either type gains a field or a kind the copier does not
   handle; a verify switch runs across the suites.
4. A hit is served only while its validation set is unchanged, and every
   write `gc` makes resets the memo.
5. No long-lived entry point begins the memo, and a test holds the list.
6. `gc bd show`'s processes are traced to their callers and the trace
   recorded.
7. The patch is on the ledger with what retires it, its tests are in the
   build's subset, and the build file's header says when the build returns to
   the release's own.

#### Task 1.1: the series, its routine and its record

**Covers:** 1

**Files:**
- Create: `nix/gascity-series.txt`, `nix/gascity-series.sh`,
  `nix/gascity-test-baseline.txt`, `docs/adr/<next>-the-pack-carries-a-patch-series-against-gas-city-and-builds-every-install-s-gc-from-it.md`
- Modify: `nix/gascity.nix`, `flake.nix`, `docs/upstream/departures.md`
- Test: `tests/pack.rs` (the series' machinery)

Decisions 1 and 2. `nix/gascity.nix` reads the series file for `patches` and
the version, exports `go` beside `gc` and `src`, and its header says the build
returns to the release's own only once every patch in the series has retired.
The flake exports `packages.gascity-go` and computes the check's expected `gc
version` from the build's version. The ADR records, as the pack's decision,
that the pack carries a patch series against Gas City and builds every
install's `gc` from it: what the operator decided on 2026-11-20, what
`nix/gascity.nix` already does, and that weforge-commons ADR 0025 is the
cross-repository decision it applies; a fork is revisited at the series' first
rebase onto a new upstream release, judged by what that rebase costs. The
ledger gains #7497's row: Gas City built with #7497, the pack, the reason the
build file gives, and retired by the first release that carries it.

- [ ] **Step 1: Write the failing tests.**
  In `tests/pack.rs`: `the_series_names_each_patch_file_once` (every line of
  `nix/gascity-series.txt` names a file `nix/gascity-<name>.patch` that
  exists, and no such file is unlisted), `the_series_starts_with_7497`, and
  `the_adr_is_found_by_its_title` (a record whose title line names the patch
  series exists under `docs/adr/`).
- [ ] **Step 2: Run them and see them fail.**
  `cargo test --test pack`.
- [ ] **Step 3: Write the series file, the routine and the build's changes.**
  The routine's three subcommands exactly as Decision 1 gives them, with
  `set -eu`, its usage on a wrong call, and `nix shell .#gascity-go` for Go.
- [ ] **Step 4: Convert #7497's patch to the series' form, once.**
  `nix/gascity-7497.patch` is a plain diff under a prose header, which `git
  am` refuses. Apply it in a fresh checkout with `git apply`, commit it with
  its header's prose as the commit message, the subject `workflows: keep
  expanded latches out of worker claims and demand (#7497)`, and export it.
  The export rewrites that file once, in this task; `nix build
  .#gc-unwrapped` before and after gives the same output path's contents,
  which shows the code is unchanged.
- [ ] **Step 5: Record the baseline.**
  `nix/gascity-series.sh checkout /var/mnt/scratch/city-performance/series`,
  then the whole suite there detached, then write the failing tests' names,
  sorted, to `nix/gascity-test-baseline.txt` with a first comment line naming
  the version and the date.
- [ ] **Step 6: Show the routine round-trips.**
  `nix/gascity-series.sh export` on the fresh checkout leaves `git status`
  clean in this repository.
- [ ] **Step 7: Write the ADR and the ledger's row.**
- [ ] **Step 8: Run the tests and see them pass.**

Verify: `cargo test --test pack` passes; `nix build .#gc-unwrapped` builds and
`result/bin/gc version` prints `1.5.1+7497`, its `gc` binary identical to
the one built before the conversion; `nix/gascity-series.sh test`
passes on the fresh checkout; an export after a checkout changes no file.

#### Task 1.2: the copier

**Covers:** 3

**Files:**
- Create: `internal/config/load_memo_copy.go`,
  `internal/config/load_memo_copy_test.go` (in the routine's checkout)

Row 8. Written before the memo, so that no hit is ever served by a shallow
copy: callers change their config in place (`resolveRigPaths`, the Dolt host
and port), and a shared value would fail tests outside the baseline.
`copyCity(dst, src *City)` is `*dst = *src`, which carries the unexported
scalars of `Agent`, then a reflection deep copy of every exported field: maps,
slices and pointers made new, structs walked. `copyProvenance` is written by
hand for its eight fields, copying `sourceContents`' byte slices and the
revision snapshot's maps. `checksumCity` is a SHA-256 of the canonical JSON
form of both, for Task 1.3's verify switch. The coverage test walks both type
graphs by reflection and fails on any kind outside bool, the integer and
float kinds, string, map, pointer, slice and struct, and on any unexported
field not on its allow-list (`Agent.source`, `Agent.layout`,
`Provenance.sourceContents`, `Provenance.revisionSnapshot` and the
snapshot's fields), as `TestAgentCloneIsDeep` guards `Agent.Clone`. The
load patch's commit, `gascity-load-once.patch`, starts here and is added to
the series file after `7497`.

- [ ] **Step 1: Write the failing tests.**
  `TestCopierCoversEveryFieldKind`, `TestCopyCityIsDeep` (every map, slice
  and pointer reachable from a fully populated `City` fixture has a different
  address in the copy, and the copy is `reflect.DeepEqual` to the source), and
  `TestCopyProvenanceIsDeep`.
- [ ] **Step 2: Run them and see them fail.**
  `go test ./internal/config -run 'Copier|Copy'`, in the routine's checkout.
- [ ] **Step 3: Write the copier and the checksum.**
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Commit in the checkout, add the patch to the series file and
  export.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 1.3: the memo

**Covers:** 2

**Files:**
- Create: `internal/config/load_memo.go`, `internal/config/load_memo_test.go`,
  `cmd/gc/load_memo_cmd_test.go`
- Modify: `internal/config/compose.go` (`LoadWithIncludesOptions` consults the
  memo), `cmd/gc/main.go` (`runWithRootCommandOptionsAndLifecycle` begins and
  ends it; the count's line at exit), the `TestMain` of `internal/config` and
  of `cmd/gc` (or a new `main_test.go` where a package has none)

Decisions 3, 5, 7 and 8. The memo holds, per key, the master config and
provenance, whether the snapshot was built, the validation set's stats (this
task stores the sources' size and modification time; Task 1.4 completes the
set), and the time stored. A lookup older than 10 s is a miss. Every hit is
served through Task 1.2's copier. `internal/config` cannot import `usesOSFS`
from package `main`, so the memo has its own test of the real filesystem,
the same check, and `cmd/gc`'s copy is left as it is.

- [ ] **Step 1: Write the failing tests.**
  In `internal/config/load_memo_test.go`: `TestLoadMemoServesOneLoadPerBegin`
  (three loads of one city within a `Begin` make one miss),
  `TestLoadMemoOffWithoutBegin`, `TestLoadMemoStoresNoError`,
  `TestLoadMemoBusyRepoCacheStoresNothing` (a non-blocking load against a held
  repo-cache lock returns `ErrRepoCacheBusy` and the next load is a miss),
  `TestLoadMemoDefaultOptionsNeedTheSnapshot` (an entry stored without the
  revision snapshot does not serve a default-options load),
  `TestLoadMemoNeverStoresAllowMissingProviderReferences`,
  `TestLoadMemoSkipsExtraIncludesAndNonOSFS`, `TestLoadMemoAgeBound` (a
  clock seam set 11 s on makes a miss), `TestLoadMemoKillSwitch`,
  `TestLoadMemoFaultFallsThrough` (a copier seam that panics yields a real
  load and no error), `TestCallerMutationIsPrivate` (the first caller runs
  `resolveRigPaths` on its copy and overwrites a rig's Dolt host and port; the
  second caller's copy holds the original values),
  `TestVerifySwitchCatchesAMutatedMaster` (a seam that mutates the master
  after the store makes the next hit fail under `GC_LOAD_MEMO_VERIFY=1`), and
  `TestLoadMemoContestedServesNobody` and `TestLoadMemoTwoBeginsUnderRace`
  (two goroutines each `Begin`, load and `end`; neither is served the other's
  entry; run with `-race`). In `cmd/gc/load_memo_cmd_test.go`:
  `TestMeasuredCommandsLoadOnce`, running `gc bd show`, `gc mail check`, `gc
  nudge drain` and `gc events --since 2m` against a test city with the count
  read from the counter, each at most 1.
- [ ] **Step 2: Run them and see them fail.**
  `go test ./internal/config -run 'LoadMemo|CallerMutation|VerifySwitch'` and
  `go test ./cmd/gc -run MeasuredCommandsLoadOnce`, in the routine's checkout.
- [ ] **Step 3: Write the memo, its hooks in the root's lifecycle and the
  `TestMain`s that set `GC_LOAD_MEMO_VERIFY=1`.**
- [ ] **Step 4: Run them and see them pass,** and `CGO_ENABLED=1 go test
  -race ./internal/config -run LoadMemo` in a shell with `gcc`.
- [ ] **Step 5: Amend the load patch's commit and export.**

Verify: the named tests pass, the race run passes, and `nix build
.#gc-unwrapped` reports `1.5.1+7497.load-once`. The whole suite runs from
Task 1.4 on, once the validation set and the resets are in: before them, a
test that writes and loads again in one invocation could be served its
earlier load.

#### Task 1.4: validation and resets

**Covers:** 4

**Files:**
- Modify: `internal/config/load_memo.go`, and each writer of row 4 (one
  `config.ResetLoadMemo()` call after its write)
- Test: `internal/config/load_memo_test.go`, `cmd/gc/load_memo_cmd_test.go`

Decision 6. The validation set and its absences are recorded at store and
checked at each hit. Each writer of row 4 is found again by `grep` in the
checkout before it is changed, and the list in the commit message names each
by function.

- [ ] **Step 1: Write the failing tests.**
  `TestLoadMemoSeesEachSourceChange` (for each of `city.toml`, an include,
  the city's `pack.toml`, `packs.lock`, `.gc/site.toml`: a change of size, a
  same-size rewrite with a new modification time, and an atomic rename that
  keeps both, each make a miss), `TestLoadMemoSeesACreatedFile` (a
  `packs.lock` that was absent at store and exists now makes a miss), and in
  `cmd/gc`: `TestEditThenReadBackSeesTheEdit` (an in-process command that
  edits `city.toml` through `configedit` and loads again sees the edit; the
  same for the city's `pack.toml`), `TestImportInstallIsSeenByTheNextLoad`,
  `TestBuiltinRefreshThatWritesIsSeen`, and `TestRigAddIsSeen` (the
  site binding written by `gc rig add` is in its second load).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the validation and the resets.**
- [ ] **Step 4: Run them and see them pass,** then the whole suite by the
  routine with `GC_LOAD_MEMO_VERIFY=1` set.
- [ ] **Step 5: Amend the load patch's commit and export.**

Verify: the named tests pass and the routine, with the verify switch on,
shows no failure outside the baseline.

#### Task 1.5: the long-lived entry points

**Covers:** 5

**Files:**
- Modify: `cmd/gc/root_argv.go` (`memoNeverBegins`), `cmd/gc/main.go`
- Test: `cmd/gc/root_argv_test.go`, `cmd/gc/load_memo_cmd_test.go`

Decision 4 and row 3. The list is matched on the argv as
`rootCommandOptionsForArgs` already reads it, so that a flag after a
subcommand (`gc events --type x --follow`) is found.

- [ ] **Step 1: Write the failing tests.**
  A table in `root_argv_test.go`, `TestMemoNeverBeginsForLongLivedForms`,
  with each form of row 3 true and `bd show`, `mail check`, `events --since
  2m`, `hook run` and `version` false; and `TestSupervisorLoadsAsUpstream`
  (the supervisor's run path with a load counter seam makes one real load per
  call, the memo's slot empty throughout).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the list and its use.**
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Amend the load patch's commit and export.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 1.6: the bead read's processes, recorded

**Covers:** 6

**Files:**
- Create: `docs/superpowers/builds/city-performance-plan/bead-read.md`

Decision 9 and row 9. The record states, with the source's lines, the two bd
processes and the eight git processes of `gc bd show`, which stay and why, and
the cost they leave against the set figure, from the baseline's unit costs. It
is the evidence the operator's question rests on; this task changes no code.
The counts are the investigation's (`raw/r0-strace-paths-gc-bd-show.txt`
and `raw/r0-probe-loads-bd-show.txt` in its scratch directory), and the memo
changes none of them but the loads; each process is traced again to its line
in the routine's checkout with the load patch applied.

- [ ] **Step 1: Trace each process to its caller in the checkout.**
- [ ] **Step 2: Write the record.**

Verify: the record exists, names every process with its caller, and holds no
store ID.

#### Task 1.7: the ledger and the build's subset

**Covers:** 7

**Files:**
- Modify: `docs/upstream/departures.md`, `nix/gascity.nix` (the check
  phase's subset)

The ledger's row: the per-invocation memo of the composed config, the pack's
carried build, the reason (each piece of `gc` loads the whole config and no
load is shared, the findings' C1), and retired by an upstream release that
shares a command's loads, or takes this patch. The check phase runs the memo's
and the copier's tests by name in `internal/config` and the command tests in
`cmd/gc` by `-run 'LoadMemo|MeasuredCommands|MemoNeverBegins|EditThenReadBack|ImportInstallIsSeen|BuiltinRefreshThatWrites|RigAddIsSeen|SupervisorLoadsAsUpstream'`.

- [ ] **Step 1: Write the ledger's row and the subset.**
- [ ] **Step 2: Run `nix flake check` detached and read its end.**

Verify: `nix flake check` passes.

### Part 2: weforge-method, the hook

Repository weforge-method, rig `weforge-method`. Built by the dispatched path,
one convoy over Tasks 2.1 to 2.6 in order, slung after part 1 merges. It
changes `nix/`, so its delivery is a deploy of the patched `gc` before the pin
moves; it may share part 1's. The part is done when its merge is on `main`:
the wrapper's load gone, identity resolved once in both hooks, the hook's
clients ended at a timeout, the timeout event, and the patch on the ledger.

**Requirements**

1. `gc hook run` makes no config load.
2. `gc mail check` resolves its session once from `GC_SESSION_ID` where that
   finds the same one session the ladder would, and makes three bd calls
   there; the ladder stays for every other case, and the set of routes read
   is unchanged.
3. `gc nudge drain` resolves its target once where `GC_SESSION_ID` and
   `GC_ALIAS` name the same session, with one bd call on an empty queue.
4. No bd or `gc` client process of a hook, nor a child of one, survives its
   timeout, and a store's proxy or server is never ended by it.
5. A timeout records one `hook.timed_out` event with its three fields, and a
   failed record changes nothing else.
6. Mail and nudges are still injected and delivered as before; the patch is
   on the ledger and its tests in the build's subset.

#### Task 2.1: the wrapper loads nothing

**Covers:** 1

**Files:**
- Modify: `cmd/gc/root_argv.go` (in the routine's checkout)
- Test: `cmd/gc/root_argv_test.go`, `cmd/gc/cmd_hook_test.go`

Decision 10 and row 6. The hook patch is a new commit after the load patch,
`gascity-hook.patch`, added to the series file.

- [ ] **Step 1: Write the failing tests.**
  `hook` added true to the table of `rootCommandSkipsPackDiscovery`'s test,
  and `TestHookRunMakesNoLoad` (a `gc hook run --timeout 5s -- version` with
  the load counter read makes zero loads in the wrapper).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Add `hook` to the list.**
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Commit in the checkout and export.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 2.2: the mail check's identity, once

**Covers:** 2

**Files:**
- Modify: `cmd/gc/cmd_mail.go` (`doMailCheckFallback`'s target resolution),
  `internal/mail/beadmail/beadmail.go` (`CheckRoutes`)
- Test: `cmd/gc/cmd_mail_test.go`, `internal/mail/beadmail/beadmail_test.go`

Decision 11 and row 10. The fast path is taken only under its three
conditions; each condition that fails is a test that the ladder ran.

- [ ] **Step 1: Write the failing tests.**
  With a counting bd fake as the existing mail tests use:
  `TestMailCheckFullEnvironmentResolvesOnce` (three bd calls, no
  `ephemeral=true --limit 0` scan), `TestMailCheckPartialEnvironmentKeepsTheLadder`
  (no `GC_SESSION_ID`; the ladder's calls as today),
  `TestMailCheckAliasMismatchKeepsTheLadder`,
  `TestMailCheckAliasHistoryKeepsTheLadder`,
  `TestMailCheckRoutesAreUnchanged` (for a session with alias, session name
  and ID, the routes read by the fast path equal the union the ladder reads),
  and `TestMailCheckInjectStillInjectsAndArchives`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the fast path and `CheckRoutes`.**
- [ ] **Step 4: Run them and see them pass,** with the mail tests whole.
- [ ] **Step 5: Amend the hook patch's commit and export.**

Verify: the named tests and `go test ./cmd/gc -run Mail` pass, and the
routine shows no failure outside the baseline.

#### Task 2.3: the nudge drain's target, once

**Covers:** 3

**Files:**
- Modify: `cmd/gc/cmd_nudge.go` (`resolveNudgeTarget` and its caller at the
  drain)
- Test: `cmd/gc/cmd_nudge_test.go`

Decision 11.

- [ ] **Step 1: Write the failing tests.**
  `TestNudgeDrainFullEnvironmentReadsOnce` (one bd call with an empty
  queue), `TestNudgeDrainMismatchTriesTheAliasFirst`, and
  `TestNudgeDrainInjectStillDelivers` (a queued nudge is injected and the
  queue emptied as before).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the fast path.**
- [ ] **Step 4: Run them and see them pass,** with the nudge tests whole.
- [ ] **Step 5: Amend the hook patch's commit and export.**

Verify: the named tests and `go test ./cmd/gc -run Nudge` pass, and the
routine shows no failure outside the baseline.

#### Task 2.4: a timeout ends the hook's clients

**Covers:** 4

**Files:**
- Create: `cmd/gc/hook_descendants_linux.go`, `cmd/gc/hook_descendants_other.go`
  (a stub that reads nothing)
- Modify: `cmd/gc/cmd_hook.go` (a wrapper around the child's `Cancel`)
- Test: `cmd/gc/cmd_hook_timeout_test.go`

Decision 13 and row 11. The test runs `gc hook run --timeout 1s -- <child>`
where the child is a test helper that starts a fake `bd` on the test's `PATH`
through upstream's bd runner (so in its own group, with `Pdeathsig`), which
itself starts a sleeping child and sleeps, and a fake `dolt` on the
test's `PATH` started through the managed-start path, which leads its own
group; after the timeout it reads `/proc` for every process the helper
recorded. No real `dolt` runs, so the test passes in the build's sandbox.

- [ ] **Step 1: Write the failing tests.**
  `TestHookTimeoutLeavesNoClient` (no fake bd, no child of it and no `gc`
  process the hook started is alive 3 s after the timeout),
  `TestHookTimeoutNeverReachesAStoreServer` (the fake server, and a fake
  proxy that leads its own session, are alive after the timeout), and
  `TestBdTimeoutKillsOnlyItsGroup` (a bd that times out inside a hook's child
  leaves the child running).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the descendants' read and the kill.**
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Amend the hook patch's commit and export.**

Verify: the three tests pass, and the routine shows no failure outside the
baseline.

#### Task 2.5: the timeout's event

**Covers:** 5

**Files:**
- Modify: `internal/events/events.go`, `internal/events/payloads.go`,
  `internal/api/event_payloads.go`, `cmd/gc/cmd_hook.go`, and the files `make
  spec-ci` regenerates
- Test: `cmd/gc/cmd_hook_test.go`, `internal/api/event_payloads_test.go`

Decision 14 and row 13. The event is written in `cmdHookRun`'s deadline
branch only, after the child's group is killed.

- [ ] **Step 1: Write the failing tests.**
  `TestHookTimeoutRecordsOneEvent` (one `hook.timed_out` in the city's
  `events.jsonl` with `command`, `session_id` and `timeout_s`),
  `TestHookTimeoutEventWriteFailureChangesNothing` (an unwritable
  `events.jsonl`: the exit code is the timeout exit code, and the time the
  record adds, read through a clock seam around the wait for it, is at most
  250 ms), a record that does not return (a FIFO `events.jsonl` with no reader:
  exit code the timeout's, the wait the whole bound and no more than a small
  allowance over it), a timed-out hook makes no real config load with `GC_RIG`
  unset and still records the event, `TestHookFinishedRecordsNoEvent`, and the
  payload's JSON test; `TestEveryKnownEventTypeHasRegisteredPayload` then
  passes.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the type, the payload, its registration and the emit;
  run `make spec-ci`,** which installs its generator from the network and
  exits 1 by design after it regenerates; the regenerated files are then in
  `git diff`, and a second run exits 0.
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Amend the hook patch's commit and export.**

Verify: the named tests pass, `go test ./internal/api ./internal/events`
passes, and the routine shows no failure outside the baseline.

#### Task 2.6: the ledger and the build's subset

**Covers:** 6

**Files:**
- Modify: `docs/upstream/departures.md`, `nix/gascity.nix`

The ledger's row: the hook's wrapper and identity once, and the timeout's
event, the pack's carried build, the reason (the findings' fixed condition 1:
every mail check timed out), and retired by an upstream release that resolves
a hook's session once and records a timeout, or takes this patch. The check
phase adds `-run 'HookRun|HookTimeout|BdTimeoutKills|MailCheck|NudgeDrain'`
in `cmd/gc` and the payload test in `internal/api`. Task 2.4's tests use a
fake `dolt` and so run in the sandbox; the check phase already selects any
test named `Hook`, so a hook test that needs a real Dolt goes in its
`-skip` and runs only by the routine.

- [ ] **Step 1: Write the row and the subset.**
- [ ] **Step 2: Run `nix flake check` detached and read its end.**

Verify: `nix flake check` passes, and `nix build .#gc-unwrapped` reports
`1.5.1+7497.load-once.hook`.

### Part 3: weforge-method, the tick's sites and the load patch's held revision

Repository weforge-method, rig `weforge-method`. Derived only after
[step 0](#part-3s-step-0-the-measure-phase) has merged its record, the host
phase has taken its after-deploy reading, and the operator has decided on the
native store, which step 0 sends them (Decision 29). This part is revised from
step 0's record: Tasks 3.2 to 3.8 are the store path's sites in its ranking,
inside the tick by their share of the live tick's wall time and then off it by
the bd time they add beside the tick. The demand snapshot's two sites, Tasks
3.2 and 3.3, are ranked provisionally and are derived only where a reading of
the live tick attributes the snapshot's unlabelled remainder to the readiness
calls they change: upstream's bd trace (`GC_BD_TRACE_JSON`), set on the live
supervisor at a restart the Mayor plans, names each bd call's callers, and
without such a reading the two tasks are removed before the part is derived,
and the part's later tasks, their Covers lines and the citations of their
numbers renumbered with them.
The site that would have passed metadata to bd for the ephemeral tier and the
snapshot's reloads are dropped (Decisions 12 and 26), and the two sites needed
on either store path are part 8's. Task 3.1 revises the load patch, as the
spec has such a change be, and stands only where the host phase's test holds.
Built by the dispatched path, one convoy over the part's tasks in order. Each
site is its own patch and its own retirement unit. Its delivery is a deploy of
the patched `gc`, per site or batched as the Mayor chooses, before the pin
moves; the benchmark reads each as it lands. The part is done when its merge
is on `main` with each kept task and its ledger row.

**Requirements**

1. Where the host phase's test shows the single load too costly on Babbie
   with the pack validation a counted share of it, the pack validation is
   skipped while a stamp shows nothing it validates has changed.
2. The demand snapshot's blocker lookup asks the main tier for closed beads
   whose work outcome is blocked, and the ready verdict is identical.
3. A demand snapshot rebuilt after its fingerprint reads each routed-demand
   leg's ready rows once, a snapshot is reused exactly when it is today, and
   the desired state is unchanged.
4. The retention watchdog deletes closed order-tracking rows in one batch
   after one membership check each, with no row deleted while it has an open
   member and nothing else of the sweep changed.
5. A due order's open-work gate is answered from the tick's own scan where
   that scan holds the answer.
6. `wisp_gc` runs off the tick in a single-flight lane, with its purge rules
   unchanged and its closed roots listed once a run.
7. The completion sweep reads only roots that can still need it, every root
   is still reconciled, and no completion fact is emitted twice.
8. An order run's bookkeeping takes three bd calls, with the tracking bead
   still created first and alone, an unapplied close still detected and
   retried, and `close_reason` present.
9. Each change is on the ledger, and its tests are in the build's subset.

#### Task 3.1: the pack validation's stamp

**Covers:** 1, 9

**Files:**
- Modify: `internal/config/pack_include.go` (`validateLockedRemoteCache`)
  (in the routine's checkout)
- Test: `internal/config/pack_include_stamp_test.go`

Where the test holds, the six git processes and the pack cache's stats of
`validateLockedRemoteCache` (`internal/config/pack_include.go`) are skipped when a
stamp file under the city's `.gc/cache/` records, for the same `packs.lock`
content hash and the same size, modification time and inode of each locked
checkout's `HEAD` and index, that the last validation passed; any difference
validates again and rewrites the stamp. The stamp cannot see an edit by hand
to a tracked file in a cache checkout, which `git status --porcelain`
(`internal/config/pack_include.go:583`) catches today: the cache is `gc`'s
own, and an edit there by something else is what the memo also cannot see
(the spec's "What it cannot see"). That is a departure from upstream's guard,
stated on the ledger's row with its reason. It revises the load patch, after
Task 8.1's revision.

- [ ] **Step 1: Write the failing tests in the routine's checkout.**
  `TestValidationStampSkipsAnUnchangedCache` and
  `TestValidationStampRevalidatesAChangedCheckout`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write the stamp.**
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Amend the load patch's commit, rename it in the series file,
  export, and update its ledger row and the subset.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 3.2: the blocker lookup, filtered

**Covers:** 2, 9

**Files:**
- Modify: `internal/beads/bdstore.go` (`filterReadyByWorkOutcome`)
- Test: `internal/beads/bdstore_ready_test.go`

The first site by step 0's ranking, which is provisional: the blocker lookup
runs inside the demand snapshot's readiness calls, in 1.4 of their 3.5 a tick
(`BdStore.Ready`, `internal/beads/bdstore.go:3266`), and those calls are the
measured part of the 22.9 s of the live snapshot that the trace leaves outside
its four named parts (step 0's record, section 3). The task is derived only
where a reading of the live tick attributes that remainder to these calls. The `ListQuery` of the main tier gains
`Metadata: {"gc.work_outcome": "blocked"}`, which `bd list --metadata-field`
filters in proxied-server mode. The ephemeral half stays the full fetch it is
today, since step 0 found that no bd 1.3.2 command filters the ephemeral tier
by metadata in that mode. The check in `gc` that acts only on closed and
blocked beads stays, since the filter returns a superset. Patch
`gascity-blocker-lookup`.

- [ ] **Step 1: Write the failing tests.**
  `TestBlockerLookupAsksForBlockedOnly` (the main tier's argv carries the
  metadata filter; the ephemeral tier's is unchanged) and
  `TestReadyVerdictIsIdentical` (for a fixture of ready rows with closed
  blockers of each outcome, in both tiers, the verdict equals today's).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `-run Ready` whole.
- [ ] **Step 5: Commit, export, and write its ledger row and subset.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 3.3: the demand fingerprint's reads, shared with the build

**Covers:** 3, 9

**Files:**
- Modify: `cmd/gc/city_runtime.go` (`loadDemandSnapshot`,
  `readyDemandSnapshotFingerprint`), `cmd/gc/build_desired_state.go` (the
  build takes the assigned-work ready cache it is handed)
- Test: `cmd/gc/demand_snapshot_budget_test.go`

A site step 0 added, inside the demand snapshot, second in its provisional
ranking and derived only on the reading Task 3.2 names. On an event-backed patrol
tick that nothing else forces to rebuild, `loadDemandSnapshot`
(`cmd/gc/city_runtime.go:3744`) reads one `ReadyLive` over both tiers for each
leg of the routed-work plan, hashes the rows, and rebuilds the snapshot when
the hash differs from the cached one. When it rebuilds, `buildDesiredState`
reads the same legs again through a fresh ready cache
(`cmd/gc/build_desired_state.go:880`), so every leg is read twice on a refresh
tick; step 0 counted 3.5 such reads a tick at about 0.5 s on the tick's own
stack. The fingerprint walk fills the assigned-work ready cache, one live
snapshot a leg, and hands it to the build as its `assignedReadyCache`. A reuse
tick reads exactly what it reads today. Patch `gascity-demand-fingerprint`.

The invariant: a snapshot is reused only where a live ready read over exactly
the routed-demand legs would hash the same, and a leg's stable error still
hashes stably; and a rebuilt snapshot's desired state is the one today's code
builds. Before it writes the change, the task shows from the source that no
write by the tick falls between the fingerprint walk and the build's
assigned-work pass, as the build's own rule that a snapshot never spans a
demand-phase write (`build_desired_state.go:873`) requires, and maps each
fingerprint leg onto the cache's per-store keys; a leg whose shape the cache
does not share, or a tick that writes between the two, is read by the build as
today.

- [ ] **Step 1: Write the failing tests.**
  With `countingReadyStore`: `TestDemandSnapshotRefreshReadsEachLegOnce`,
  `TestDemandSnapshotRefreshAfterFingerprintMismatchReadsEachLegOnce` and
  `TestDemandSnapshotRefreshBuildsTheSameDesiredState` (over fixture stores,
  the desired state with the shared cache equals today's); the
  existing `TestDemandFingerprintTracksTheBindingTheProbeReads`,
  `TestDemandFingerprintIssuesZeroLedgerReadsOnASplitCity`,
  `TestCityRuntimeReadyDemandFingerprintLogsStableStoreError` and
  `TestCityRuntimeDemandSnapshotPokeDoesNotScanReadyFingerprint` stay.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `-run 'Demand|Fingerprint'`
  whole.
- [ ] **Step 5: Commit, export, and write its ledger row and subset.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 3.4: the retention watchdog's deletes, batched

**Covers:** 4, 9

**Files:**
- Modify: `cmd/gc/order_dispatch.go` (`sweepClosedOrderTrackingRetentionBounded`)
- Test: `cmd/gc/order_dispatch_test.go`

A site step 0 added, inside order dispatch. Every 15 minutes the watchdog
(`runOrderTrackingRetentionWatchdog`, `cmd/gc/city_runtime.go:1690`) deletes
up to 100 closed order-tracking rows past the city's retention, each through
`deleteWorkflowBead`: about 9 bd calls a row, the guard's membership list over
both tiers, its tree walk and its read, then two dependency reads, the read
before delete and the delete (step 0's record, section 3). The live
supervisor deletes 5 to 24 rows a run, so one tick in each 15 minutes carries
about 45 to 220 bd calls. The order-tracking sweep, which the
`order-tracking-sweep` order runs every five minutes as `gc order
sweep-tracking`, deletes through the same per-row path
(`sweepClosedOrderTrackingRetentionAcrossStores`, `cmd/gc/cmd_order.go:1907`):
step 0 counted 24 deletes and 32 guard walks a tick there, so the change
applies to both callers of that path. A tracking bead gets no parent, no dependency and no
`gc.root_bead_id` reference from the code that makes it (`CreateRun`,
`internal/orders/store.go:287`), so the sweep collects the eligible rows up to
the budget, runs for each only the guard's membership check (the first list of
`storeOpenDescendantIDs`, `cmd/gc/order_dispatch.go:2614`), logs and skips each
refused row without counting it against the budget, as it does today, and
deletes the rest in one `DeleteBatch` (`internal/beads/bdstore.go:2781`, one
`bd delete --force` for each 256 rows, which removes the edges in both
directions), falling back to today's path on `ErrBatchDeleteUnsupported`
(`internal/beads/batch_delete.go:39`). Upstream's own batch path,
`deleteWorkflowBeadsBatch` (`cmd/gc/cmd_convoy_dispatch.go:2554`), is not used,
since its guard over the whole set aborts the batch at one refusal. The guard's tree walk, which
finds steps linked to a root by parent alone, is not run for these rows, since
nothing makes a tracking bead a parent; that narrows upstream's guard for this
one sweep, and the ledger's row states it with that reason. Patch
`gascity-retention-batch`.

The invariant: no row is deleted while it has an open member, other than the
nudge and mail chores the guard already exempts; a refused row is kept, named in
the log and not counted; the budget of 100, the 15-minute interval, the
retention age, the newest ten kept and `BulkDeleteSafe` are unchanged; each
deleted row has exactly one `bead.deleted` event, which may carry only its id
where the row was not cached, as `DeleteBatch` does today; and a partial batch
failure reports only the rows deleted.

- [ ] **Step 1: Write the failing tests.**
  `TestSweepClosedOrderTrackingRetentionBoundedUsesBatchDelete` (bd calls per
  row, from the fake bd's argv), `TestSweepClosedOrderTrackingRetentionBoundedSkipsRefusedRootWithoutAbortingBatch`,
  `TestSweepClosedOrderTrackingRetentionBoundedEmitsDeletedEventPerRow` and
  `TestSweepClosedOrderTrackingRetentionBoundedPartialBatchFailureCountsCommittedOnly`;
  the existing retention tests stay.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `-run 'Retention|Tracking'`
  whole.
- [ ] **Step 5: Commit, export, and write its ledger row and subset.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 3.5: the open-work gate from the tick's scan

**Covers:** 5, 9

**Files:**
- Modify: `cmd/gc/order_dispatch.go` (`entriesForStore`, `hasOpenWork`,
  `wispRootHasOpenWork`)
- Test: `cmd/gc/order_dispatch_test.go`

Step 0 found the gate's reads in the tick's dispatch: the order cursor's lists
and the gate's scan, about 8 bd calls a tick. The tick's one scan per store already holds every non-closed bead; it also
keeps a map from `gc.root_bead_id` to its non-closed members, and
`storeOpenDescendantIDs`'s first question is answered from it with no bd call
where it has a member. Where it has none, the walk runs live as today. No
cross-tick cache is kept. Patch `gascity-order-gate`. The spec's table names
order dispatch as one site; this plan makes the gate and the runs' bookkeeping
two patches (Task 3.8), since each retires alone: the gate is in the tick and
the bookkeeping in the run's goroutine, and upstream may take either.

- [ ] **Step 1: Write the failing tests.**
  `TestOpenWorkGateHitMakesNoBdCall`, `TestOpenWorkGateMissWalksLive`, and
  `TestNoOrderFiresTwice` (a due order with open work is not dispatched; one
  without is, once, across two ticks).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `-run Order` whole.
- [ ] **Step 5: Commit, export, and write its ledger row and subset.**

Verify: the named tests and `go test ./cmd/gc -run Order` pass, and the
routine shows no failure outside the baseline.

#### Task 3.6: `wisp_gc` off the tick

**Covers:** 6, 9

**Files:**
- Modify: `cmd/gc/city_runtime.go` (the tick's `wisp_gc` phase), `cmd/gc/wisp_gc.go`
- Create: `cmd/gc/wisp_gc_lane.go`
- Test: `cmd/gc/wisp_gc_test.go`, `cmd/gc/city_runtime_test.go`

The spec's conditional site, which step 0 confirmed: `wisp_gc` runs on the
tick's own goroutine (`cmd/gc/city_runtime.go:1472`), once an hour at the
city's interval, and took 37 to 66 s in each live run while purging nothing
(step 0's record, section 3). In the scratch city's run its bd calls were the
orphan reap's (`reapOrphanedClosedWisps`: a children list pair and a
dependency read for each aged orphan, 74 of its 133 calls), the repair of
closed roots' generated members (`closeGeneratedMembersForClosedRoots`, 38)
and the roots' listing (8). The repair walks every closed root, young ones included, which
upstream holds deliberately (`TestWispGCClosesGeneratedMembersOnlyForTerminalRoots`),
so the patch keeps every arm and moves the run off the tick: `runGC` runs in a
single-flight background lane after the completion lane's model
(`cmd/gc/completions_lane.go`), started by the tick when due as today, and the
closed roots are listed once a run, again only where `closeAbandonedRoots`
closed something. Patch `gascity-wisp-gc-lane`.

The invariant: nothing whose creation is within the TTL is deleted; no open
descendant is left stranded; only the four root classes in the graph-class
store are touched; and the lane never overlaps itself.

- [ ] **Step 1: Write the failing tests.**
  `TestCityRuntimeTickDoesNotRunWispGCInline`, `TestWispGCLaneIsSingleFlight`,
  `TestWispGC_ListsClosedRootsOnceWhenNothingAbandoned` and
  `TestWispGC_RelistsAfterAbandonedRootClosed`; the existing purge, strand
  and terminal-root tests stay.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `-run WispGC` whole.
- [ ] **Step 5: Commit, export, and write its ledger row and subset.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 3.7: the completion sweep's roots

**Covers:** 7, 9

**Files:**
- Modify: `internal/executionevent/projector.go` (`ensureStoreRoots`),
  `internal/beads/bdstore.go` (`ListQuery.ClosedAfter` in `listViaBDList`),
  `cmd/gc/completions_lane.go` (the daily full sweep)
- Test: `internal/executionevent/projector_test.go`

Decision 25. The first site off the tick by step 0's ranking: about 29 s of bd
time a tick beside the tick on the same servers (step 0's record, section 3).
Patch `gascity-completion-roots`.

- [ ] **Step 1: Write the failing tests.**
  `TestSweepReadsUnclosedAndRecentRoots` (two argvs: the status list, and
  `--all --closed-after` 24 hours back), `TestStartupAndDailySweepsReadEveryRoot`,
  `TestEveryRootIsReconciled` (over a fixture of roots in every state and a
  simulated day of sweeps, each root is visited at least once),
  `TestNoFactEmittedTwice`, and `TestConvergenceStampIsUnchanged`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `internal/executionevent` whole.
- [ ] **Step 5: Commit, export, and write its ledger row and subset.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 3.8: a run's bookkeeping in three calls

**Covers:** 8, 9

**Files:**
- Modify: `internal/orders/store.go` (`SetOutcome`),
  `internal/orders/store_reads.go` (`CloseRuns`),
  `internal/beads/bdstore.go` (the close's echo)
- Test: `internal/orders/store_test.go`

Decision 28. Off the tick, second: about 4 s of bd time a tick (step 0's
record, section 3). Patch `gascity-order-runs`.

- [ ] **Step 1: Write the failing tests.**
  `TestRunBookkeepingMakesThreeCalls`, `TestTrackingBeadIsCreatedFirstAndAlone`
  (the create precedes the run and is its own call),
  `TestRestartMidRunDoesNotFireAgain`, `TestUnappliedCloseIsRetried` (a fake
  bd whose close echo shows `open` makes the retry path read and close
  again), and `TestCloseReasonIsPresent`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `internal/orders` whole.
- [ ] **Step 5: Commit, export, write its ledger row and subset, and run `nix
  flake check` detached.**

Verify: the named tests pass, the routine shows no failure outside the
baseline, and `nix flake check` passes.

### Part 4: weforge-method, the benchmark

Repository weforge-method, rig `weforge-method`. Step 0's record has settled
the benchmark's session, and Decision 17 and Task 4.3 are revised from it. Built by the dispatched path, one convoy over Tasks 4.1 to
4.6 in order. It
adds a program, so its delivery is a deploy of the programs before the pin
moves; the Mayor then makes the benchmark's session bead (Task 4.3) and starts
the watch (Task 4.6) after part 2 is delivered. The part is done when its
merge is on `main`: the counts, the reading with its process ledger, the
benchmark's session, the result files, and the watch with its trigger.

**Requirements**

1. A command's config loads and the bd processes a hook and a tick start are
   counted without `strace`, and a Gas City bump takes them in a scratch city
   before it is deployed.
2. The process ledger attributes each short-lived process to its session and
   class, and gives the coordination wait share, coordination's CPU, and the
   latency from assignment to claim.
3. The reading runs under the benchmark's own session, never a real one's,
   and creates or changes no bead but that one.
4. A reading checks normal load first, times the set measures under the
   sampling rule, keeps its own time under its cap, judges against the
   figures, and keeps one result file per reading, never overwritten.
5. The watch reads only files the city writes, tells a breach and its clear
   by the wake's form, and treats an unreadable trace as a breach.
6. The trigger starts at most one timed run per deploy side, none while one
   runs, and one a week between deploys.

#### Task 4.1: the counts

**Covers:** 1

**Files:**
- Create: `src/benchmark.rs`, `src/benchmark/counts.rs`,
  `src/bin/benchmark.rs`, `tests/benchmark_counts.rs`
- Modify: `Cargo.toml` (the `weforge-benchmark` binary), `src/lib.rs`,
  `docs/delivery.md` (the program in the list, and the bump's step)

Decisions 5, 15 and row 12. `weforge-benchmark counts --city <dir> [--hook]
[--ticks <n>]` runs the measured commands once each with `GC_LOAD_COUNT=1`
and reads their load lines; with `--hook` it runs the pair under the
benchmark's session (Task 4.3) and counts the bd processes each hook's tree
starts by the ledger's ancestry (Task 4.2); with `--ticks` it counts the
supervisor's bd children over that many ticks. It prints one line per count,
`<what> <n>`. `docs/delivery.md` gains, under a Gas City bump, the step: run
`weforge-benchmark counts --hook --ticks 3` in a scratch city on the new build
before it is deployed, and compare with the last kept counts; in the same
scratch city, repeat Task 4.3's proof of the benchmark's session, since that
identity rests on the reconciler skipping a state it does not know (Decision
17).

- [ ] **Step 1: Write the failing tests.**
  With the double as `gc`, answering with a load line:
  `the_load_count_is_read_from_each_command`, `a_command_without_a_line_is_reported_unknown`,
  and `the_help_exists_for_each_form`.
- [ ] **Step 2: Run them and see them fail.**
  `cargo test --test benchmark_counts`.
- [ ] **Step 3: Write the program's frame and its counts.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test benchmark_counts` passes, and clippy and fmt pass.

#### Task 4.2: the process ledger

**Covers:** 2

**Files:**
- Create: `src/benchmark/ledger.rs`, `tests/benchmark_ledger.rs`,
  `tests/fixtures/benchmark/proc/` (a recorded `/proc` tree, made by hand,
  holding no store ID)

The investigation's `bin/ledger.py` method, in Rust, reading a `/proc` root
the test can point elsewhere: a poll every 100 ms keeps each process's class,
first and last sighting, and CPU. A process's session is the tmux pane whose
shell is its nearest such ancestor (from `tmux -L <socket> list-panes -a -F
'#{pane_pid} #{session_name}'`, the socket the city's `[session] socket`
names or, without it, the city's workspace name, as Gas City defaults it,
`cmd/gc/providers.go:87`), and its class is `gc`, `bd`, `dolt`, the
supervisor (`gc supervisor run`), the pack's programs (`weforge-*`), or other.
**The coordination wait share** is, over the active sessions (those holding a
claimed bead during the run), the summed union of the intervals in which a
`gc`, `bd` or hook process whose nearest ancestor of another class is the
session's agent was alive, over the summed wall time of those sessions.
Processes shorter than one poll are missed, which the result states.
**Coordination's CPU** is the CPU of the five coordination classes over the
run, in cores. **The latency from assignment to claim** is, for each bead
claimed in the run, the time from the first commit in which it is open and
routed (`gc.routed_to` set) or assigned, to its `started_at`, read after the
run per store from Dolt's `dolt_history_issues` table through `bd sql`; its
median, p95 and count. `bd history --json` cannot serve: step 0 found that its
versions carry no metadata, no assignee and no start time, while
`dolt_history_issues` carries each commit's status, assignee and metadata in
proxied-server mode (step 0's record, section 3). Gas City routes by metadata
and `bd update --claim` sets the assignee and the status in one write, so the
assignee alone would make the latency zero. Dolt's commit batching in
proxied-server mode can merge versions, which makes a latency read this way a
lower bound, and the result says so. `dolt_history_issues` holds the main tier
only, so a claim of an ephemeral bead is not read; the result counts the claims
it could not read and says so.

- [ ] **Step 1: Write the failing tests.**
  `a_process_is_attributed_to_its_session_by_ancestry`,
  `a_gc_started_by_a_gc_is_not_counted_twice_in_the_wait`,
  `the_wait_share_is_the_union_over_wall_time`,
  `coordination_cpu_counts_the_five_classes`, and
  `the_claim_latency_runs_from_routing_to_the_claim` (the double answers the
  `bd sql` query of `dolt_history_issues`, with a commit that routes the bead
  before the one that claims it, and `bd show --json`).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test benchmark_ledger` passes, and clippy and fmt pass.

#### Task 4.3: the benchmark's session

**Covers:** 3

**Files:**
- Create: `src/benchmark/session.rs`, `tests/benchmark_session.rs`,
  `docs/superpowers/builds/city-performance-plan/benchmark-session.md`

Decision 17 and row 7, as step 0's record settled them (section 5).
`weforge-benchmark session create --city <dir>` makes the bead once, in the
city's store, through `bd create -t session --labels gc:session --priority 1`
with the metadata Decision 17 names (the alias `benchmark` as `alias` and
`session_name`, the state `benchmark-fixture`, `unknown_state_value` set to
that state, and `unknown_state_first_seen` and `unknown_state_escalated_at`
both set to the creation time, since the reconciler writes nothing only when
all three are present), and keeps its ID in `<pack state>/benchmark/session`;
a second call with the file present does nothing. `session env` prints the
variables a hook pair runs under: `GC_SESSION_ID` naming the bead,
`GC_ALIAS=benchmark` and `GC_SESSION_NAME=benchmark`. A reading checks before
it runs that the bead is open and that its state is still `benchmark-fixture`,
and refuses otherwise. The record states what the scratch proof showed, and
that a Gas City bump repeats Step 5 beside the counts, since the identity
rests on the reconciler skipping a state it does not know.

- [ ] **Step 1: Write the failing tests.**
  `the_session_is_made_once`,
  `its_alias_matches_no_configured_agent` (a fixture city whose config names
  an agent `benchmark` makes the command refuse),
  `the_env_names_the_bead_and_the_alias`, `the_bead_is_made_in_a_state_of_its_own`
  (the double records the `bd create` argv: type `session`, the label
  `gc:session`, priority 1, no `template`, the stamps preset), and
  `a_gone_bead_is_refused_and_not_remade` (closed, or in another state).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Prove it in a scratch city.**
  A fresh `gc init` scratch city, which holds no copy of a store, with the
  safety checks 2 and 5 to 9: `session create`, then twenty ticks, then the
  supervisor stopped, its tmux server killed and the supervisor started
  again, then ten more ticks; the bead is unchanged and open (`bd show
  --json` before and after, `updated_at` included), and no tmux session or
  pane starts for it. This repeats step 0's proof on the program's own
  command. Each hook's child run directly under `session env` resolves the
  bead (the mail check prints no "no mail identity resolved"); where part 2
  has landed in the build at hand, a hook pair under `session env` makes the
  bd calls part 2 holds them to. Write the record.

Verify: `cargo test --test benchmark_session` passes, clippy and fmt pass, and
the record holds the scratch proof's readings with no store ID.

#### Task 4.4: the reading

**Covers:** 4

**Files:**
- Create: `src/benchmark/reading.rs`, `src/benchmark/result.rs`,
  `src/benchmark/figures.rs`, `assets/benchmark/figures.toml`,
  `commands/reading/help.md`, `commands/reading/run.sh`,
  `tests/benchmark_reading.rs`, `tests/fixtures/benchmark/r0/` (the baseline's
  raw readings, transcribed to the result's form)

Decisions 16, 18, 19 and 20. `weforge-benchmark reading [--minutes <at least 60>]
[--quiet] [--by <person|order>]` takes a lock in `<pack state>/benchmark/`
(a reading that finds it held exits at once, saying so), checks the load,
schedules and times the measures, runs the ledger beside them, and writes its
result. **Normal load** is read from the city's session beads by `bd` in the
city's store and from `tmux -L <socket> list-sessions` (the socket as Task 4.2 finds it),
never through `gc`: the Mayor's
and the liaison's sessions alive, at least one pool worker session with a
claimed bead, and two or three hands with claimed beads; **the quiet run** is
the Mayor and the liaison alive and no worker or hand with claimed work. A run
off its load is written as not judged. The cheap calls are `gc version`, `gc
bd show <the benchmark's bead>`, `bd show <the benchmark's bead>` and `gc
events --seq` with `gc events --type bead.updated --since 2m` beside it, the
form step 0's record found normal work using (Decision 27); then `gc
weforge-method capacity`; the hook pair is the
two `--inject` commands under `gc hook run --timeout 15s --timeout-exit-code
0`, started together under `session env`, timed from the first start to the
later finish, a timeout counted where the event appears or the wall reaches
15 s. **No collapse** compares each median with the newest quiet run's on the
same machine and side; without one it is not judged. The result's context
reads steal from `/proc/stat` over each sample's window.

- [ ] **Step 1: Write the failing tests.**
  `the_baseline_fails_its_figures` (the `r0` fixture judged against
  `figures.toml` fails every figure it has a sample for),
  `a_run_off_normal_load_is_not_judged`, `the_quiet_check_reads_a_recorded_session_list`,
  `a_measure_short_of_its_count_is_not_judged`,
  `the_active_time_stays_under_its_cap` (with a clock seam and slow doubles,
  no call starts that would pass 15%), `the_hooks_run_under_the_benchmark_session`
  (the double records `GC_SESSION_ID` naming the kept bead and never another),
  `a_result_is_never_overwritten`, `a_result_holds_no_store_id` (no string in
  the file matches the stores' ID pattern), `a_held_lock_ends_a_second_reading`,
  and `the_help_exists`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `cargo test --test benchmark_reading` passes, and clippy and fmt pass.

#### Task 4.5: the watch

**Covers:** 5

**Files:**
- Create: `src/benchmark/watch.rs`, `src/benchmark/trace.rs`,
  `src/benchmark/events.rs`, `tests/benchmark_watch.rs`,
  `tests/fixtures/benchmark/trace/`, `tests/fixtures/benchmark/events/`

Decisions 21, 22 and 23. `weforge-benchmark watch` reads the last hour's
cycle records, takes the tick's p95 against 75% of the patrol `city.toml`
sets (upstream's 30 s where it sets none), reads the event log's tail for
`hook.timed_out`, and keeps its state (the cursor, whether a breach holds,
since when, and the runs it held) in `<pack state>/benchmark/watch.json`. A
breach is mailed to the Mayor by the wake's sending path, and its clear once,
after an hour with no timeout and the hour's p95 at or under the line. It
declares its outcome through `outcome::declare`.

- [ ] **Step 1: Write the failing tests.**
  `a_breach_is_told_with_one_key_while_it_holds`,
  `a_clear_is_told_once_with_the_count`, `an_unreadable_trace_is_a_breach`,
  `an_empty_hour_of_trace_is_a_breach`, `a_hook_timeout_is_a_breach`,
  `no_event_is_missed_across_a_rotation` (a fixture log rotated between two
  runs, with an event just before the rotation, found in the archive, and
  again found in the `.rotating-` file before it is compressed),
  `a_cursor_older_than_every_archive_is_a_breach`, and
  `the_watch_makes_no_gc_or_bd_call_without_a_send` (the double records no
  call on a clear hour).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Show the trace is written unarmed.**
  In a fresh `gc init` scratch city, which holds no copy of a store, with the
  safety checks 2 and 5 to 9, read that cycle records appear in the trace's segments over three ticks with no
  `gc trace start`; record it in the benchmark session's record.

Verify: `cargo test --test benchmark_watch` passes, clippy and fmt pass, and
the record holds the scratch reading.

#### Task 4.6: the trigger and the order

**Covers:** 6

**Files:**
- Create: `orders/benchmark.toml`, `src/benchmark/trigger.rs`,
  `tests/benchmark_trigger.rs`
- Modify: `src/benchmark/watch.rs`, `tests/order.rs` (the order is listed),
  `docs/roadmap.md` (the benchmark as a capability)

The order runs `weforge-benchmark watch` every 15 minutes with a 2-minute
timeout, and does nothing unless the city's override sets
`WEFORGE_BENCHMARK=on`, so that the Mayor starts it on the live city by that
override, after part 2's delivery. After the watch, the trigger reads the kept
results: where the current deploy side has no judged reading, or the newest
judged reading is seven days old, and the reading's lock is free, it starts
`weforge-benchmark reading --by order` detached (`setsid`), so that the
order's run ends within its timeout. A reading that ends at its load check
timed nothing, and the trigger tries again at its next run.

- [ ] **Step 1: Write the failing tests.**
  `no_second_reading_for_a_judged_side`, `none_while_a_reading_runs`,
  `a_new_side_starts_one`, `a_week_old_reading_starts_one`,
  `a_reading_off_its_load_is_tried_again`, and `the_order_is_off_without_the_override`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** and `nix flake check`
  detached.

Verify: `cargo test` passes whole, clippy and fmt pass, and `nix flake check`
passes.

### Part 5: weforge-infra, Babbie's infrastructure

Repository weforge-infra, rig `weforge-infra`. Derived only after the host
phase's after-deploy reading has settled the spec's first held decision (The
phases): if the one load that `gc` adds to a bare read on Babbie costs
0.26 s or less, the part is not derived, and the reading's result is recorded
on the epic. The spec's test weighs everything `gc` adds, of which it takes
the load to be the main part, against the 0.26 s that the bead read's median
of 0.7 s left beside the bare read's 0.44 s. With Gas City's residence rule
kept (Decision 9), the residence probe's second bd process and its git
children are in what `gc` adds wherever the files are, and they alone pass
0.26 s; the bead read's figure, set from a reading of the kept design, no
longer leaves a line of its own. So the test weighs the one load, the part a
file's place moves, against the spec's 0.26 s, the line it drew for a load
off virtiofs at 0.22 s. The load's cost is read as Task 3.1's test reads the
validation's, with the count probe's timer around `LoadWithIncludesOptions`.
That reading of the test is this plan's, not the operator's, and a departure
from the spec's wording, made so that the test still asks what the spec
asked of it; it goes to the operator with the after-deploy reading, who may
correct it. The
spec's second held decision, the mount root's round trip, is not designed by
the spec: where its test holds, this plan is revised with a task for it before
the part is derived. The third, the pack validation's stamp, is a change of
the load patch and so weforge-method's (Task 3.1). Built by the dispatched
path. Its delivery is the Mayor's deploy of `metal-1` (Babbie restarts), whose
boot copies the moved paths before the operator's user manager starts. The
part is done when its merge is on `main`.

**Requirements**

1. The city's own config directories leave virtiofs, no held path is ever
   an ancestor of another, and what the move takes off the backed-up
   filesystem is kept or recorded as not needed.

#### Task 5.1: the city's config directories off virtiofs

**Covers:** 1

**Files:**
- Modify: `os/guest/babbie/default.nix` (its `pentaxis93.localPaths`),
  `os/checks.nix` (the policy check of the paths and of the backup's
  exclusions), `docs/operations.md`

The city's own config is `city.toml` and `pack.toml` at its root and
`agents/`, `orders/` and `formulas/` beside them. `pentaxis93.localPaths`
holds directories, and its copy first removes whatever is at the path's local
target (`modules/local-paths.sh` in pentaxis93-nix-config, `rm -rf
"$target"`), so a path may never be an ancestor of one already held: holding
the city's directory whole would erase the live city store's Dolt data, which
is held at a path inside it. So the three directories are held, each its own
entry, and the two files at the root stay on virtiofs. After part 1 a command
reads each of the two once, a few round trips against a load's thousands,
which the after-deploy reading's share shows. The three directories are in
the city's Radicle repository, so the move takes nothing off the backed-up
filesystem that is not kept there; the backup's exclusion is recorded as the
off-virtiofs change recorded its own. The first boot leaves
`agents.held-locally/`, `orders.held-locally/` and `formulas.held-locally/`
in the city's tree; the city's `.gitignore` gains them, a change of the
city's own repository that is the Mayor's, before the deploy. Leaving the
two root files on virtiofs narrows the spec's held decision, which named
`city.toml` with the directories; it is a departure, made because the module
holds directories and a load after part 1 reads each file once. The part is
derived only if the after-deploy reading, with the probe's count of the
round trips still paid on virtiofs, shows the three directories as the share
that crosses the 0.26 s line.

- [ ] **Step 1: Write the failing checks.**
  In `os/checks.nix`, the guest's policy expects the city's `agents`,
  `orders` and `formulas` directories in `localPaths`, and a new check
  `local-paths-not-nested` expects that no entry of `localPaths` is an
  ancestor or a descendant of another. The boot's copy itself, in
  pentaxis93-nix-config's `local-paths.sh`, refuses a path nested either way
  with one already held on disk ([the one build](#beside-the-parts-the-one-build));
  that is a change of pentaxis93-nix-config, carried with the one build's hand or
  its own, and merged before this part's deploy.
- [ ] **Step 2: Run them and see them fail.**
  `tests/run --check guest-babbie`.
- [ ] **Step 3: Write the paths, the backup's line and the operations text.**
- [ ] **Step 4: Run them and see them pass.**

Verify: `tests/run --check guest-babbie` passes, and the nesting check fails
when a test fixture adds `${home}/cities/weforge` beside the city's
`.beads/dolt` entry.

### Part 6: weforge-infra, the reference machine

Repository weforge-infra, rig `weforge-infra`. The reference machine is the
city's own OVH VPS that is not in use, compute-1's twin: the operator's
decision of 2026-11-21, for the reason that a VPS of that class, about $20 a
month, is the least a first user would run in the cloud, which is what the
reference machine stands for. It is not `metal-1` and not a newly rented
machine, and `compute-1` stays the compute pool's. It is a VM itself, which
does not matter, since the city runs on it directly. weforge-infra's records
name it `gylf` (`docs/operations.md`, The compute pool): 4 vCPU, 8 GB of
memory, a 75 GB drive and one public IPv4, sitting in OVH's rescue mode with
its tailnet device deleted; the seed guest's plan records its address,
`57.131.33.144`, and its rescue hostname, `vps-89f3262b`
(`docs/superpowers/plans/2026-10-21-seed-guest.md`).

`gylf` is reinstalled as the reference machine: the operator's decision of
2026-11-21, for which they gave no reason of their own; the case it was
chosen with was that it is the twin they named, that nothing live depends on
it, and that 8 GB is nearer the least cloud machine a first user would run
than the spec's 16 GiB, so that a finding that the install does not fit is
one a first user needs. The reinstall ends its use as the IPv6 vantage for
`verify --ipv6-from` (`docs/prerequisites.md`) and its reserve as the compute
pool's second box, and nothing is to keep the vantage: a later `verify`
takes another vantage, such as a server made for the run. It destroys the
former Babbie data that the foundation's design records on it
(`docs/superpowers/specs/2026-10-03-weforge-infra-foundation-design.md`).

Built by the dispatched path. Its delivery is the Mayor's: the install from OVH's rescue, whose root password OVH gives the
operator and the operator gives for the install, the first deploy, and the
city's making in its account (Task 6.2). The machine is used only if it can
run the city's install, which the operator's decision makes the condition:
before its first reading the Mayor shows that the city's supervisor runs
there, that its ticks complete, and that a session starts and claims work,
and where it cannot, that goes to the operator with what failed. Its normal
load is the Mayor's to arrange (Left to the Mayor). The part is done when its
merge is on `main`; its first reading is the reference phase's.

Three departures from the spec's part 6 follow from the operator's decision.
The machine's size is the VPS's own, 4 vCPUs and 8 GB, half the 16 GiB the
spec named, and the reference figures are that machine's; whether the city's
install fits in 8 GB at normal load is for its first reading to show, which
records memory and swap use beside its figures. Its disk is the VPS's own
block device under ext4, and what backs that device is OVH's, as for any
first user of its class. Its vCPUs are shared, and their steal is part of
what a first user meets, so the spec's test of a fair host (four unshared
cores and steal on Babbie under 5%) no longer decides where it stands, and
steal is reported beside every figure on it, as on every machine.
Coordination's CPU figure of one core stays provisional until its first
reading.

**Requirements**

1. The reference machine is declared as `compute-1` is, from its own facts,
   with one drive holding an ext4 root and swap, and no virtiofs or network
   filesystem among its file systems.
2. After the install, no private key survives on its drive outside its live
   files, proved as `compute-1`'s was.
3. Its city is installed in an account of its own as a first user's install
   takes it, with `gc` from the pack's flake, upstream's 30 s patrol and 4
   dispatches per tick, every path it reads and writes on the root's ext4.
4. The records name it as the reference machine, and no longer as the IPv6
   vantage or the compute pool's second box.

#### Task 6.1: the host and its drive

**Covers:** 1, 4

**Files:**
- Create: `os/host/reference-1/default.nix`, `os/host/reference-1/disk.nix`,
  `tests/reference-policy.nix`
- Modify: `machines.toml` (`[host.reference-1]`), `flake.nix` (the host's
  `nixosConfigurations`, its install configuration and the policy check, as
  `compute-1`'s), `docs/operations.md` (the reference machine's section, and
  the compute pool's line on `gylf`), `docs/prerequisites.md` (the IPv6
  vantage), `AGENTS.md` (its lines on `gylf`)
- Test: `tests/reference-policy.nix`

The host is named by its role, as `compute-1` is: `reference-1`. Its
`default.nix` composes the mixins `compute-1` takes (base, admin, ssh, sops,
the tailnet for administration, the health ping) and none of the pool's.
Its `disk.nix` is a copy of `compute-1`'s that reads `host."reference-1"`'s
facts: BIOS boot, the EFI system partition, 4 GiB of swap and an ext4 root,
found by partition label, with rescue's names for the drive in the install
configuration and the installed system's in the host's own. Its
`machines.toml` entry holds `provider = "ovh"`, the address and the rescue
hostname above, and `by_id` and `rescue_by_id` as `compute-1`'s, since the
VPS is the same configuration; the install reads rescue's hostname and
drive listing and refuses on a difference, which is corrected and committed
as `docs/recovery.md` has it. A comment names the VPS as `gylf`. The toplevel
check and the deploy node are not added here: they read `secrets.yaml` and
the committed host key, which the install's preparation writes, so they come
with the delivery, as `compute-1`'s did (its plan's ruling 19). The records'
lines that name `gylf` as the vantage or the pool's second box say that it
is the reference machine, and that a later `verify --ipv6-from` needs
another vantage.

- [ ] **Step 1: Write the failing check.**
  `tests/reference-policy.nix`, over the host's and the install
  configuration's evaluations as `tests/compute-policy.nix` takes
  `compute-1`'s: the facts in `machines.toml`, one drive with an ext4 root
  and a swap partition, and no file system of type `virtiofs`, `nfs`,
  `nfs4`, `cifs`, `9p` or `fuse` among its `fileSystems`.
- [ ] **Step 2: Run it and see it fail.**
- [ ] **Step 3: Write the host, its drive, its facts and the records' lines.**
- [ ] **Step 4: Run it and see it pass.**

Verify: the repository's checks pass, the policy check among them, and the
install configuration evaluates.

#### Task 6.2: the city's account and the install's procedure

**Covers:** 2, 3

**Files:**
- Create: `os/host/reference-1/city.nix`
- Modify: `os/host/reference-1/default.nix`, `flake.nix` (the input
  `weforge-method`, the pack's flake), `tests/reference-policy.nix`,
  `docs/recovery.md` (the reference machine's install)
- Test: `tests/reference-policy.nix`

The city runs in an account of its own, `city`, whose home is on the root and
whose user manager lingers, so that the supervisor runs without a login; no
other account holds anything of the city's. The account's packages are the
pack's flake's, as a first user's install takes them (weforge-commons ADR
0019 and ADR 0025): its `gc`, in the wrapped form that sets the factory's own
supervisor unit, `bd`, `dolt`, the package `weforge-method` with the pack's
programs, and the provider CLIs it exports. The city itself is not declared:
a first user makes it, so the Mayor makes it at the delivery, in the
account's home, with `gc init` from the template and the pack imported by
`gc import install`, and no patrol or dispatch setting of its own, so that
upstream's 30 s and 4 hold. The credentials its sessions need are given by
the Mayor at the delivery and are never in the repository. The procedure in
`docs/recovery.md` is `compute-1`'s (The compute box is lost) with the
reference machine's names, and adds, after the first deploy, the toplevel
check and the deploy node, then the proof that the drive's former contents
are gone, as `compute-1`'s was (`docs/evidence/2026-10-compute-pool.md`, The
seed key copy): the swap, the free space and the reserved clusters
overwritten with zeros, then every private key header counted on the raw
partitions and in the gaps, against the same headers in the live files. The
install's record goes to weforge-infra's `docs/evidence/`.

- [ ] **Step 1: Write the failing check.**
  The policy check expects the account, its home on the root, its lingering,
  and its profile's `gc version` equal to the pack's build's.
- [ ] **Step 2: Run it and see it fail.**
- [ ] **Step 3: Write the account, the input and the procedure.**
- [ ] **Step 4: Run it and see it pass.**

Verify: the repository's checks pass, the policy check among them.

### Part 7: weforge-method, the upstream package

Repository weforge-method, rig `weforge-method`. Built by the dispatched path
after the last patch has landed and its reading is kept. Nothing is
delivered; the operator files. The part is done when its merge is on `main`.

**Requirements**

1. Each carried patch has one entry beside the contributions for upstream,
   with its finding, its measurement and the issue's or pull request's text,
   shaped for the operator to file.
2. The hazard of a hook's timeout, which can lose what the hook already did,
   is an entry as a finding.

#### Task 7.1: the entries

**Covers:** 1, 2

**Files:**
- Create: `docs/upstream/<n>-gascity-<name>.md`, one per patch in the series
  after `7497`, and one for the timeout's hazard
- Modify: `docs/upstream/README.md` (the entries' table)

Each entry in the README's form: the failure on upstream's own test
scaffolding (the patch's own tests), the patch, the text to carry it, and a
review by a session that wrote none of it, whose result sets the entry's
state. The measurement is the kept reading of the patch's landing, from
`docs/evidence/`. The README's filing rule stands: one contribution open at a
time to Gas City, patches before issues, and here the operator files.

- [ ] **Step 1: Write each entry.**
- [ ] **Step 2: Have each reviewed by a session that wrote none of it.**

Verify: each patch in `nix/gascity-series.txt` after `7497` has one entry,
the hazard has one, and no entry holds a store ID or a credential.

### Part 8: weforge-method, the store-independent sites

Repository weforge-method, rig `weforge-method`. The two sites step 0 found
needed on either store path, so that neither waits on the operator's decision
on the native store (Decision 29): the supervisor's bd binary, whose two
config loads a tick remain on the native store as about half its tick (Decision
24), and the event log's reader that `gc events --since` takes (Decision 27).
Slung after part 2 merges, since it changes the patch series and
`nix/gascity.nix`'s test subset as parts 1 and 2 do, and before part 3, whose
load patch revision follows Task 8.1's. Built by the dispatched path, one
convoy over Tasks 8.1 and 8.2 in order. Its delivery is a deploy of the
patched `gc` before the pin moves, which may share part 2's. The part is done
when its merge is on `main` with both tasks and their ledger rows.

**Requirements**

1. The supervisor keeps the resolved bd binary by the inputs it depends on
   and loads no config for it.
2. A `gc events --since` read stops at its window and returns exactly the
   events it returns today.
3. Each change is on the ledger, and its tests are in the build's subset.

#### Task 8.1: the supervisor's bd binary, kept by its inputs

**Covers:** 1, 3

**Files:**
- Modify: `cmd/gc/bd_env.go` (`workspacePinnedBdBinaryOptional`,
  `workspacePinnedBdBinary`, `applyWorkspacePinnedBdBinary`), and
  `internal/config/load_memo.go` (an exported helper that returns a load's
  validation set and checks its stats, which the miss path keeps from the
  provenance that `loadCityConfigWithoutBuiltinPackRefresh` otherwise
  discards) (in the routine's checkout)
- Test: `cmd/gc/bd_env_pin_cache_test.go`

Decision 24. The resolved path is kept in a process-wide cache keyed by the
city's path, validated at each hit by the stats of the last load's validation
set (Decision 6), the ambient `BD_BIN` and `PATH`, and an executable check of
the kept path, after `hostedCredentialProbeCache`'s pattern. It serves both
resolvers, `workspacePinnedBdBinaryOptional` and `workspacePinnedBdBinary`
(`cmd/gc/bd_env.go:118`). A miss loads the config as today. It revises the
load patch (`load-once-2`).

- [ ] **Step 1: Write the failing tests.**
  `TestBdPinIsResolvedOncePerInputs` (a hundred bd runs in one process make
  one config load, through either resolver), `TestBdPinFollowsAChangedWorkspaceEnv`
  (a changed `[workspace.env]` table in `city.toml`),
  `TestBdPinFollowsAChangedPath`, and `TestBdPinRechecksTheBinary` (a kept
  path made non-executable makes a miss).
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass.**
- [ ] **Step 5: Amend the load patch's commit, rename it in the series file,
  export, and update its ledger row and the subset.**

Verify: the named tests pass and the routine shows no failure outside the
baseline.

#### Task 8.2: `gc events --since` reads only its window

**Covers:** 2, 3

**Files:**
- Modify: `internal/events/reader.go` (`readFilteredTailFromFile`),
  `internal/api/huma_handlers_events.go` (`fetchEventPageAscending`)
- Test: `internal/events/reader_test.go`, `internal/api/huma_handlers_events_test.go`

A site step 0 added, needed on either store path, since it reads the
supervisor's event log, not a store (Decisions 27 and 29). Three of
Gas City's core orders run `gc events --type <t> --since <window>` about 59
times an hour on the live city; through the supervisor's API each call walks
the active log backward to its start, short of 501 matches, and then reads it
whole again forward from offset 0 (`internal/events/reader.go:595`,
`internal/api/huma_handlers_events.go:163`, `activeScanStart` at
`reader.go:170`). At 250 MB, under the 256 MiB rotation size, that is 9.7 s
in the reader for one call (step 0's record, section 4). The backward walk
stops once it reads an event older than `Since` by more than a slack, and
`fetchEventPageAscending` returns what the walk found without the forward
read when the walk stopped there, inside the active file. `Record` fills an
event's `Ts` only when the caller left it zero
(`internal/events/recorder.go:307`), so events can be appended out of time
order: the task finds the callers that set `Ts` themselves, sets the slack to
bound their skew, ten minutes where nothing bounds it, and names both in the
commit message. A walk that reaches the file's start, a window that reaches
into a `.rotating-` file, and a `--seq` read take today's path. The local read
`gc events` makes without a supervisor is held to the same rule where it uses
the same reader. Patch `gascity-events-since`.

The invariant: a `--since` read returns exactly the events today's read
returns, in the same order, for any log whose timestamps are out of order by
less than the slack, including a window that spans a rotation in flight.

- [ ] **Step 1: Write the failing tests.**
  `TestSinceReadStopsAtTheWindow` (on a fixture log of many events before the
  window, the reader reads a bounded number of bytes, through a reader seam),
  `TestSinceReadMatchesTheFullScan` (over fixtures with events out of order
  within the slack, an empty window and a window larger than the log, the
  result equals today's), `TestSinceReadAcrossARotationInFlight`, and in
  `internal/api` `TestEventListSinceSkipsTheForwardScan`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Write it.**
- [ ] **Step 4: Run them and see them pass,** with `internal/events` and
  `go test ./internal/api -run Event` whole.
- [ ] **Step 5: Commit, export, write its ledger row and subset, and run `nix
  flake check` detached.**

Verify: the named tests pass, the routine shows no failure outside the
baseline, and `nix flake check` passes.

## Beside the parts: the one build

pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`, public, default
branch `main`. Not a rig: the Mayor charges a hand with this section by the
planning moment's form, the hand working alone in a worktree of that
repository, before part 1's first deploy; its merge is delivered with that
deploy.

Babbie takes `gc` from the pack's flake, which pentaxis93-nix-config already
takes as its `weforge-method` input, and the second copy of the build and of
the #7497 patch is removed, since two copies of a carried patch are the drift
the ledger exists to prevent. The pack's flake exports the unwrapped build as
`gc-unwrapped`; the wrapped `gc` sets the factory's own supervisor unit and is
not Babbie's.

- `modules/gascity.nix` gains an option `pentaxis93.gascity.package` and
  takes `gc` from it in place of `./gascity/packages.nix`.
- `modules/weforge-method.nix` sets it to
  `inputs.weforge-method.packages.${system}.gc-unwrapped`.
- `modules/gascity/packages.nix` and `modules/gascity/gascity-7497.patch` are
  removed, and the README's and `AGENTS.md`'s lines that describe them say
  that Babbie's `gc` is the pack's carried build.
- The flake's `gascity-pins` check compares `gc version` with the build's
  own version, in place of the literal `1.5.1+7497`.
- `modules/local-paths.sh` refuses a path in either direction of nesting:
  one that has an ancestor already held on disk (a `<ancestor>.held-locally`
  beside it), and one that has a `*.held-locally` beneath it or whose local
  target already holds another path's copy, with a test of each direction in
  the module's check, since the copy removes its local target before it copies
  and a path under a held ancestor would erase what that ancestor holds. It
  is needed only before part 5's deploy, and it rides with this change.

Verify: the repository's checks pass, and the built system's `gc version`
equals `nix build <weforge-method>#gc-unwrapped`'s.

## Part 3's step 0: the measure phase

The measure phase's work, carried by a hand the Mayor charges, working alone
in weforge-method, in scratch cities under
`/var/mnt/scratch/city-performance/step0/`, at the times the Mayor gives so
that no scratch city loads the machine during a reading. Its outcome is a
record merged to weforge-method,
`docs/evidence/2026-11-city-performance-step0.md`, and a revision of this
plan's part 3 (and of part 1 where the count calls for it) from it, by the
spec's "What step 0 decides".

### The scratch cities' safety checks

A scratch city does not start until each of these has been run and its
output kept in the step's notes; a task that names a scratch city cannot pass
without them.

1. **Its paths are its own.** Its `city.toml`, its `.gc/site.toml`, where
   the live city keeps its rig paths and its `workspace_name` (which also
   names the default tmux socket, `cmd/gc/providers.go:87`), and every
   store's `.beads/` files, its own and its rigs', are rewritten so that every
   rig path and store path is under the scratch directory and its workspace
   name is its own. `grep -rIl "$HOME/" <scratch>`, over every text file under
   the scratch directory, prints nothing but the scratch directory's own
   paths; a wider `grep -rIoE '(^|[^A-Za-z0-9_.])/(var|home|srv|mnt)/[^ "]*'
   <scratch> | grep -v "^[^:]*:<scratch>"` shows no absolute path outside
   the scratch directory; `find
   <scratch> -type l -exec readlink -f {} +` shows no link that resolves
   outside it (the live city's `.gc/worktrees` is a link to the hands'
   worktrees, so a copy of the city's directory would carry one); and `grep -n
   workspace_name <scratch>/.gc/site.toml` shows a name that is not the live
   city's.
2. **Its environment is its own.** It is started from `env -u` of every
   variable `env | grep -E '^(BEADS|GC|BD)_'` lists, with `GC_HOME` set to
   `<scratch>/gchome`, and with `HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and
   `TMPDIR` inside the scratch directory; that `grep` in the starting shell
   prints only that `GC_HOME`. `__NIXOS_SET_ENVIRONMENT_DONE=1` is set, since
   on NixOS a shell the supervisor starts otherwise reads the system's
   environment again, putting the system's `gc` first on its `PATH` and
   setting `GC_SUPERVISOR_SYSTEMD_UNIT` to the live supervisor's unit (step
   0's record). The same `grep` run through `bash -c` from the starting
   environment prints only `GC_HOME`.
3. **Its stores reach nothing live.** In each store, `dolt remote -v` prints
   nothing or only paths under the scratch directory, and `dolt backup -v`
   likewise; every copied `.beads/dolt-backup.json` is removed or rewritten
   (`grep -rl "$HOME" <scratch>/*/.beads/dolt-backup.json` prints nothing);
   its `city.toml` skips every order that its work does not need: `bridge`,
   `dolt-remotes-patrol`, `pin` (which reads the checkout the pack is imported
   from) and `capacity-meter` (which reaches the operator's account) among
   them, and `gc --city <scratch> order list` with its `GC_HOME` shows no
   other pack order enabled.
4. **Its copies were taken by Dolt.** Each store is restored with `dolt
   backup restore` from the live store's newest backup, which reads that
   backup and writes nothing live; no file of a live store is copied.
5. **It has its own supervisor.** `GC_HOME=<scratch>/gchome gc supervisor
   status` names only the scratch city, and `grep -c <scratch> $HOME/.gc/*.toml`
   prints 0 for every file after it starts.
6. **Its servers have their own ports.** Each scratch Dolt server's port,
   read from its config, is absent from `ss -ltn` before it starts.
7. **Its tmux socket is its own, and no agent can start.** Its `city.toml`
   names a tmux socket of its own, every agent it declares is suspended or
   has no pool, and `tmux -L <its socket> list-sessions` shows no agent
   session after three ticks. Without this a scratch city would spend the
   city's capacity or reach the live tmux server.
8. **It is quiet beside the live city.** Its supervisor runs under `nice -n
   19`; `free -m` shows 2 GiB available before it starts.
9. **No copied bead can act on a live path, and no session can be made.**
   Found by step 0, whose first scratch city reached the live liaison's
   directory through a copied session bead (step 0's record): a copied
   store carries the live sessions' beads with their commands and work
   directories, and work assigned to them wakes them whatever their agents'
   settings. So, in a city holding store copies, every live path inside a
   copied bead's text (every text column of `issues` and `wisps`, its
   metadata among them) is rewritten into the scratch directory and every
   copied session bead is closed in the copy, and a query of each store shows
   no bead naming a path under the operator's home or the worktrees' root and
   no open session bead. Step 0's own guard covered the `metadata` column
   alone; the wider rule is for the next city. In every scratch
   city, a `tmux` on its `PATH` refuses to create a session, window or pane
   (`tmux -L <test socket> new-session` fails), and `bd metrics status` in
   its home reads off, since bd sends usage metrics by default and the live
   setting is off. A fresh `gc init` city chooses its store's port itself, so
   check 6 reads that port from its config before the supervisor starts; a
   city in `server` mode gets one managed Dolt server whose port gc chooses,
   read from the city's `.gc/runtime/packs/dolt/` before a restart.

### Its work

Done on 2026-11-21: its record is `docs/evidence/2026-11-city-performance-step0.md`,
and this plan's parts 3 and 8, Decisions 12, 17, 24, 26, 27 and 29 and Tasks
4.1 to 4.4 are revised from it. Two items ran otherwise than charged, as the
record states: item 4 timed `gc events --since` on the build at hand, since
part 1's memo was not yet built, on a 250 MB log built from the live log's
last archive beside the live log's own size; item 5's scratch city passed
checks 2 and 5 to 9; item 2's stores were served by the one managed Dolt
server that `server` mode makes, not one server each; and item 3 ranked the
tick's sites by the live city's own trace, read as files, beside the scratch
probe. Item 3's read of the ephemeral tier's metadata filter is the dropped
site's, not today's Task 3.3. The items as they were charged:

1. **The count.** A probe build, not carried: the routine's checkout with a
   probe commit that counts `LoadWithIncludesOptions` by caller
   (`runtime.Callers`, as the investigation's probe diff did) and bd runs by
   caller at the runner (`cmd/gc/bd_env.go:1636`), reset at
   `CityRuntime.tick`'s entry and printed at its end with the phase, and off
   the tick tagged by goroutine's loop. Run for twenty ticks in a scratch
   city holding copies of all five stores. The record gives loads per tick by
   caller (the bd binary's resolution separately, Decision 24) and bd
   processes per tick by caller.
2. **The native-store trial.** A second scratch city whose stores'
   `.beads/metadata.json` set `dolt_mode: server` with their own Dolt
   servers, and nothing set to force the fallback. It answers the spec's three
   questions; for the first, the controller's log shows each store's preflight
   verdict, and the record says which stores, the control-plane stores among
   them, stay on bd (`store_rollout.go:75`).
3. **The breakdown.** On the bd path, the demand snapshot by its four parts
   and their sites; `wisp_gc`'s cost inside the tick and its sites; the
   sites inside the tick ranked by share of the tick's wall time; the callers
   off it, the completion sweep first, ranked by the bd time they add to the
   same servers. Each of part 3's candidate sites, the ephemeral tier's
   metadata filter among them, is
   kept, dropped or ranked, and any site found inside the demand snapshot or
   `wisp_gc` is described with its invariant for the plan's revision. Task
   3.3's flag and filter are read in a proxied-server scratch store.
4. **`gc events --since` in normal work.** Whether any session or program in
   normal work runs `gc events` with `--since` (Decision 27), read from what
   directs and runs that work: the pack's programs, commands, orders and
   formulas, the city's agents, orders and formulas, Gas City's own prompts,
   formulas and hooks at the build at hand, and the investigation's process
   traces. The record names each use found, or says that none was, and
   where none was, the item ends there. Where one is found, the form it uses
   is timed twenty times on the patched build with
   the memo on, in a scratch city whose supervisor is running, since in such
   a city the command is answered through the supervisor's API
   (`cmd/gc/cmd_events.go:586`, `internal/api/huma_handlers_events.go`), with
   that city's event log a copy of the live log at its present size (copied
   with `cp` while the live one is not rotating; it is not a store); the
   source reading of the backward walk is confirmed or corrected, the API's
   reader named, and the reader's fix written as a site for the revision of
   part 3.
5. **The benchmark's session** (Decision 17). In a fresh `gc init` scratch
   city, with the safety checks 2 and 5 to 8, each candidate is made and run
   for twenty ticks, then across a supervisor started with no tmux server, and
   a hook pair is timed under it with the bd calls counted. The record names
   the candidate that stayed untouched, was never started and made the hooks
   do their real work, or says that none did.

Verify: each safety check's output is in the notes; the record is merged and
names the benchmark's identity, or says that no candidate held, with Decision
17 and Task 4.3 revised from it and merged before part 4 is derived; the
plan's part 3 is revised from it and the revision merged before part 3 is
derived; where the trial shows the native store removing most of the bd
chain, the trial's reading has gone to the Mayor for the operator before any
site is derived.

## The phases and what the Mayor holds

**The phase beads under the epic, and the part each is.**

| Phase | This plan |
| --- | --- |
| `phase:build` | [The one build](#beside-the-parts-the-one-build), parts 1, 2, 4, 8, 3 and 7, in the order above, each derived and slung by the Mayor |
| `phase:measure` | [Part 3's step 0](#part-3s-step-0-the-measure-phase), a hand's |
| `phase:host` | The host reading and the after-deploy reading's decisions, below; then part 5 is derived |
| `phase:reference` | Part 6, on `gylf`; its first reading |
| `phase:exit` | The spec's "Completion": a timed run at normal load on both machines, every figure and the exit's measure met, the two fixed conditions holding; the operator's call |

**The host reading.** Read-only, on `metal-1`, at normal load on Babbie,
beside the after-deploy reading: per process, the host's CPU over 60 s split
into each guest's vCPU threads, each `virtiofsd` and the host's own work
(`top -b -H -d 5 -n 12` and `/proc/<pid>/task/*/stat`), the vCPU grants against
the twelve threads, and steal inside Babbie over the same minute. The
operator takes it, with the liaison, after the deploy, by this procedure: the
operator's decision of 2026-11-21, for which no reason was given. The liaison
passes its output to the Mayor, who names a hand to commit it to
weforge-infra's `docs/evidence/`, as for any record. The route is the
operator's admin login (row 18), and the Mayor is given none. The reading
shows what Babbie's steal comes from, which the figures on Babbie are read
beside; it no longer judges `metal-1` as a place for the reference machine,
which stands elsewhere (part 6).

**The after-deploy reading's tests.** With part 1 delivered, the reading (the
investigation's `bin/reading.sh` until part 4 is delivered) is taken at normal
load. It is part 1's first reading, whose `gc bd show` sets the bead read's
figure (Decision 9). Each held decision is settled by the spec's test: part 5
stands if the one load that `gc` adds to a bare read on Babbie costs more
than 0.26 s ([part 5](#part-5-weforge-infra-babbies-infrastructure)); the mount
root's round trip is designed by a revision of this plan if it is a counted
share of a `gc` call after the files move; part 3's Task 3.1 stands if the
single load on Babbie is too costly and the pack validation is a counted share
of it, read with the count probe's timer around `validateLockedRemoteCache`.

**Experiment E2's repeat.** After part 1's deploy, the Mayor or a hand it
names runs, read-only, five alternating pairs of `gc bd show <any closed
bead>` and `gc mail check`, each with and without `GC_NO_LOAD_MEMO=1`, at
normal load, with `GC_LOAD_COUNT=1`, and records the times and counts on the
epic without the bead's ID.

**Readings kept in the repository.** The readings the spec's claims rest on
are committed to weforge-method's `docs/evidence/`, each from its kept result
file and holding no store ID: the baseline the process ledger first attends,
each part's landing, and the exit run. The Mayor names a hand for each, as
for any record.

**When a reading moves the plan.** Where part 2's landing leaves the hook
pair's p95 over 5 s, the spec's next step, the hook asking the supervisor, is
designed by a revision of this plan's part 2 before anything is built. Where
the timed run after part 3's sites misses the tick's figure on the bd path,
the native-store trial's reading goes to the operator as its own decision, as
the spec's "The reading that decides" has it.

**What goes to the operator, through the liaison.** Each is put as positions
with their trade-offs and a recommendation.

- **For part 6**, at the install, the rescue's root password OVH mails to
  the operator; and where the city cannot run on `gylf`, what failed.
- **This plan's reading of part 5's test**, with the after-deploy reading:
  the one load weighed against 0.26 s, since the bead read's figure no longer
  leaves a line of its own ([part 5](#part-5-weforge-infra-babbies-infrastructure)).
- **The native store**, which step 0's trial calls for (Decision 29), with
  the trial's reading.
- **The supervisor's loads narrowed at their call site** in place of the
  spec's extension of the memo (Decision 24), with the native store, where
  those loads are a material share of the tick.
- **Whether Babbie's return to upstream's patrol and dispatch cap is a target**
  of this change, still open.
- **The exit measure's figure**, from the first reading the process ledger
  attends. The operator set it on 2026-11-22 at 2%.

**Left to the Mayor, as the spec lists it, and where each falls here.**

| The spec's line | Where it falls |
| --- | --- |
| Each deploy that carries a patched `gc`, and telling the liaison before it | Parts 1, 2, 8 and 3 (The order's table) |
| The work that gives the readings their normal load on Babbie | E2's repeat, the after-deploy reading, each reading part 4's trigger starts, and the exit |
| The reference machine's normal load | Part 6's first reading and the exit |
| The scratch cities of step 0: when they run | Step 0; Tasks 4.3 and 4.5 use fresh scratch cities with no copy of a store, which load the machine little |
| The quiet run, one per machine per deploy side | Task 4.4's quiet runs |
| The route to the host for its reading, if it is weforge-infra's | Not weforge-infra's: the operator takes the host reading, with the liaison, and the Mayor has no route (row 18) |
| Starting the order of the watch and the trigger on the live city | Task 4.6's override, after part 2's delivery |

## The review's round

One review on Opus, by a fresh reader given the spec, the findings, this
plan, its charge, a plan of the same form, derive's parser and the
repositories it touches, with read-only access to Gas City's source and the
investigation's traces. It returned twenty-one findings, four of them
blocking. Each was checked against the source, the host's configuration or a
scratch store before it was taken. Twenty were taken; the remark that
`phase:build` is new was not, since that phase bead is already on the epic.
The weightiest:

1. **Holding the city's directory whole would have erased the live city
   store.** `local-paths.sh` removes a path's local target before it copies,
   and the city's `.beads/dolt` is already held inside that target. Task 5.1
   now holds the three config directories each alone, the two root files stay,
   and a new check refuses any held path that is an ancestor of another.
2. **The scratch cities' paths are in `.gc/site.toml`,** not only in
   `city.toml`, and its workspace name sets the default tmux socket. Check 1
   now covers it and greps every file under the scratch directory; check 3
   skips every pack order the work does not need.
3. **#7497's patch is not in `git am`'s form,** so the routine could not have
   applied it. Task 1.1 converts it once, keeping its prose as the commit
   message.
4. **bd cannot join the hook's group,** since its own timeout kills its group;
   and the file the plan named is not compiled on Linux. The wrapper now reads
   its child's descendants from `/proc` before it kills, and ends each by PID,
   never a session leader, city infrastructure or the store's server
   (Decision 13).
5. **The completion sweep's query** is two queries, since bd joins status and
   `--closed-after` by AND (Decision 25).
6. **The claim's latency** runs from the bead's routing, since a claim sets
   the assignee and the status in one write (Task 4.2).
7. **The benchmark's bead** was a manual session, which upstream's reap after
   a boot spares; a reading that finds it gone refuses. Step 0 later
   replaced it with a session bead in a state of its own (Decision 17).
8. **The host lacks the memory** for a 16 GiB guest, as well as the cores.
9. **The bd binary's inputs** are the config's `[workspace.env]` table, not a
   file, and two resolvers need the cache (Task 8.1, Decision 24).
10. **The version** keeps one semver build metadata, dot-separated, which
    upstream's release classifier parses (Decision 2).

The others: the copier moved ahead of the memo so that no hit is served a
shallow copy (Tasks 1.2, 1.3); the stamp's blind spot stated as a departure
(Task 3.1); the event log's `.rotating-` file and a cursor older than every
archive (Decision 22); the city's tmux socket (Tasks 4.2, 4.4); a reading
that runs until its counts are reached (Decision 18); ADR 0025's status
stated (row 20); fresh scratch cities for the two proofs a convoy runs
(Tasks 4.3, 4.5); part 6's completion left to its merge; `gc events` timed
through a supervisor (step 0); and smaller corrections of files, the
generator's exit and the order dispatch's two patches.

The revision went back to the same reviewer, who found two fixes that did not
hold and five new points; all were taken. Upstream's controller either starts
or closes any session bead, so no lasting bead for the benchmark can be made
as the spec words it: step 0 now proves an identity first, and part 4 is
derived after (Decision 17). The hook's descendants are read inside the
child's `Cancel`, before the kill (Decision 13). The whole suite runs from
Task 1.4, once the memo's validation is whole; the scratch checks catch links
and absolute paths outside `$HOME`; the boot's copy refuses a path under a
held ancestor, and the city's config directories move only if the reading
counts them; the export writes full hashes; and Task 8.1 keeps the sources
the supervisor's loader discards. A last confirmation found no blocking
finding; its two small gaps were taken: the boot's guard refuses nesting in
both directions, and step 0's Verify asks for the identity's record.

Step 0's revision went to its own outside review, on Sonnet, by a fresh
reader given the record, this plan and the raw readings, and then to a second
reader for the corrected revision. Every finding was taken: the two sites
needed on either store path became part 8, since a part derives whole; the
demand snapshot's sites were ranked provisionally; the native store's
start-up prune was compared with the bd path's; the supervisor's loads were
named a departure; and the order-tracking sweep's deletes were found beside
the watchdog's.
