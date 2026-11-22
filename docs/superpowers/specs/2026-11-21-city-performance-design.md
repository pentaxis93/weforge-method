# City performance: the city limited by its tokens, not by its machine

Date: 2026-11-21. Status: approved on 2026-11-21. It was written in an
envoy brainstorm, with the liaison in the operator's chair. The liaison took
each question and each section before the next, answered where the operator's
record answers, and carried to the operator what only they hold. It was
revised from two outside reviews, one by a fresh reader on another model and
one by another provider's model through the operator's hands. What each
changed is recorded on the brainstorm's task. The liaison approved it as
envoy, read whole, under the operator's standing decision of 2026-11-19. The
figures in it are the operator's own. Revised on 2026-11-22 with the figures
the operator set from part 1's full reading: the bead read's and the
coordination wait share's.
Home: weforge-method, with parts in weforge-infra and in the city's own
configuration.
Slug: `city-performance`. It is the city's single priority, ahead of the rest
of the factory release.

## Intent

Under the load of normal work, the city is limited by its machine. It should
be limited by its tokens, meaning the agents' own model work, since almost all
of that work runs off the machine.

On 2026-11-20, on Babbie (10 vCPUs, 31 GiB), a session waited 20 s for a bead
read whose store answered in 0.44 s. The check that runs at every prompt took
105 s and was cut off at its 15 s bound, so it delivered nothing. The
controller's tick took a median 110 s against a 60 s patrol. Meanwhile four of
the ten cores sat idle. The city waits; it does not compute.

The change finds the specific causes, fixes them, tests the fix under load,
and keeps it fixed. This spec is the design of the fixes. It settles where
each fix lives, how each is tested, in what order they are built, and how a
later part is revised when a reading shows the constraint has moved.

## The operator's decisions

All are the operator's, made on 2026-11-20 unless a date is given, and
recorded with their reasons on the factory release's epic or on the
brainstorm's task.

- **One priority, before the release.** Performance comes ahead of everything
  else in the release. The reasons: at the city's recent pace the release is
  weeks away, so days spent here are worth far more than they cost; a city
  this slow has no point; and its first users would have a bad experience.
- **Understand first, then fix.** No fix is built before the design of the
  fixes is approved.
- **The bar is responsiveness at normal load.** Normal load is the Mayor, the
  liaison, a build and two or three hands. Two conditions are fixed: no
  session's per-prompt hook ever times out, and the controller's tick fits
  inside the patrol interval.
- **The bar holds on Babbie and on a reference machine.** The reference
  machine stands for a first user's modest machine. The reason: the release
  promises a factory on a modest machine, and Babbie has quirks a user will
  not have, virtiofs above all.
- **The city fixes it itself.** That includes Gas City's own code where the
  cause is there. Such a fix is carried as the city's own patch, the way the
  city already carries upstream's #7497. Upstream's help is welcome and is not
  waited for. Once the problem is solved, the fix and its findings are shared
  with upstream. Nothing is filed upstream by a session: the city prepares the
  package and the operator files it.
- **The exit.** The work ends when, under normal load, the city is limited by
  its tokens and not by its machine. The operator then looks at what was
  achieved and makes the call.
- **The live city keeps working and its records stay whole.** Experiments
  that change anything run in a scratch city, on the reference machine, or on
  the live city only with the Mayor's leave. Anything that restarts the
  controller, the stores or a standing session goes to the Mayor first.
- **The figures**, set at 23:56Z on [the investigation's
  proposal](../../evidence/2026-11-city-performance-findings.md), are in
  [The figures](#the-figures), with the rule for sampling them, set on
  2026-11-21. The reason: the investigation's experiments show them
  reachable, except the tick's, which has no experiment yet.
- **The reference machine runs upstream's 30 s patrol and 4 dispatches per
  tick**, as a first user's install would. Babbie's 60 s patrol and 8
  dispatches are a workaround for the cost this change removes, and the spec
  names their return to upstream's values as that workaround's retirement.
- **The exit's measure** is each session's time waiting on `gc`, `bd` and
  hooks, plus the wait from a bead's assignment to its claim, as a share of
  the timed run. Its baseline is taken at the next reading, and the operator
  sets its figure from that reading. The spec renders it as the two metrics
  of [the reading](#part-4-the-benchmark): the coordination wait share,
  whose figure the operator sets, and the latency from assignment to claim,
  reported beside it. Both get their baseline at the first reading the
  process ledger attends.
- **The bead read's figure and the exit's**, set on 2026-11-22 from part 1's
  full reading, are in [The figures](#the-figures). The bead read through `gc`
  is held to a `gc` call's figure, and the coordination wait share to 2%. No
  reason beyond that reading is recorded; both hold on it.

## What the investigation found

The full findings are in
[the evidence](../../evidence/2026-11-city-performance-findings.md). Every
reading there is from before the deploy of 2026-11-20. Three causes explain
the coordination time, ranked by measured share:

| Cause | What was measured |
| --- | --- |
| **C1. A `gc` command loads the whole city config many times.** Each piece of `gc` that needs one fact from the config loads all of it, and no load is shared within a process. | `gc bd show` 11 loads, `gc nudge drain` 16, `gc mail check` 35. An in-process memo cut `gc bd show` by 70% and `gc mail check` by 75% (experiment E2). |
| **C2. Each load is paid on virtiofs.** | One load costs 1.89 s on Babbie at normal load and 0.22 s on a local copy: virtiofs is 88% of it (experiment E1). C1 and C2 multiply. |
| **C4. The tick is a chain of bd subprocesses.** The controller asks the store hundreds of questions a tick, each by a new bd process. | 173 to 272 bd processes a tick, one running for 60 to 67% of the tick. Order dispatch is 28 to 40% of the tick and the demand snapshot 41%. |

A third condition lengthens every wait: **C3, host steal**, 15 to 26% of
Babbie's CPU time during the baseline. Its cause is on the host and was not
visible from the guest.

The two fixed conditions both fail today. The per-prompt mail check times out
at its 15 s bound, and 52 of 54 ticks ran over the 60 s patrol.

Two more facts shape the design, from Gas City's source at v1.5.1 and from
the stores:

- The city's stores are in `proxied-server` mode, and upstream's store
  factory refuses its long-lived native store for that mode
  (`internal/beads/factory.go`, `persistedDoltModeRefusal`: "proxied-server
  mode is owned by the bd provider"). The mode is upstream's default for a
  new city. No recorded reason ties the city to it beyond following that
  default.
- In a supervisor-managed city, `gc mail check` never reaches the
  controller's API (`cmd/gc/apiroute.go`, `apiClient`), so the hook always
  takes the local path with its bd calls.

## Goals

- Every one-shot `gc` command the city's sessions and hooks run loads the
  config at most once.
- The per-prompt hook passes with margin, and a timeout is recorded.
- The tick fits inside the patrol.
- A standing benchmark judges the city against the set figures, and catches a
  regression before the operator feels it.
- The fixes reach a first user's install, not only Babbie.
- Each carried fix is on the ledger of departures and prepared for upstream.

## Non-goals

- **Publishing the city's performance as a feature of WeForge.** The operator
  is shaping that separately, for after this change. This change keeps every
  reading's result so that the history exists, and builds nothing that shows
  it.
- **The parked release work.** It resumes when the operator makes the exit
  call.
- **Filing anything upstream.**
- **Adopting a long-lived store connection on the live city.** This change
  tries it in a scratch city. Adopting it changes how the city's records are
  served, and comes to the operator as its own decision with the trial's
  reading.

## How the design was cut

Eight choices shape the design. The liaison settled seven of them as envoy,
each as a rendering of the operator's record, and the operator set the
figures. Each is recorded on the brainstorm's task with its conditions.

| Question | Answer | What was set aside, and why |
| --- | --- | --- |
| How the design is cut | One change with parts. The benchmark gates no part. Each part is read by the benchmark as it lands, and the spec names where the constraint is expected to move next. | A separate change for the tick, or one per home: the exit is one test of the whole city, and the causes interact. |
| The load fix | One shared load per command invocation, in the config layer, then call sites narrowed only where a reading shows a load remaining. | Narrowing the call sites with no cache: `gc` calls its loaders at about 150 sites, the patch would touch many files, and each new upstream call site would bring the cost back. |
| The hook | Trim its store reads inside `gc` and record each timeout. Asking the supervisor is named as the next step. | A hook owned by the pack: it moves a Gas City concern into the pack, the hardest kind of departure to retire. |
| The tick | A step that measures first: a count of config loads per tick, the tick's breakdown, and a trial of the long-lived connection in a scratch city. Then fewer and narrower questions on the bd path, unless the trial's reading sends the choice to the operator. | Adopting the long-lived connection now: it means a change of the stores' mode, and its cost is unknown. Building the bd path's sites before the trial: some would be obsolete on the native store. |
| Steal and the reference machine | Read the host first, then place the reference machine. | A reference VM on the same host at once: if the steal is overcommit, the instrument is compromised from the start. |
| The benchmark | Three layers: counts, a triggered reading, and a watch on signals the city already produces. | A triggered reading alone misses gradual growth. A continual watch that makes its own `gc` calls adds the load this change removes. |
| The figures | Carried to the operator, who set them. | |
| The carried build's home | A patch series in weforge-method, built by the pack's flake. | A fork of Gas City: revisited at the first rebase onto a new upstream release, judged by what that rebase costs. Staying in the operator's machine configuration: a first user would get nothing. |

## Design

### The whole

Today a session is limited by how long a `gc` call takes, which is the number
of config loads times the cost of each. Part 1 removes that first. The
constraint is then expected to move to two places: the store questions inside
the hook, and the tick. On Babbie alone it then moves to what virtiofs and the
host's steal still cost.

Each part is read by the benchmark when it lands. Where a reading shows the
constraint somewhere other than the spec expects, the later part's design is
revised on that reading, and the revision is recorded in this spec. No second
brainstorm is needed for it.

| # | Part | Home | Starts when |
| --- | --- | --- | --- |
| 1 | [Load once](#part-1-load-once) | the carried Gas City build | at once |
| 2 | [The hook](#part-2-the-hook) | the carried Gas City build | at once, beside part 1 |
| 3 | [The tick](#part-3-the-tick) | the carried Gas City build; step 0 in scratch cities | step 0 at once; the sites after it, as step 0 decides |
| 4 | [The benchmark](#part-4-the-benchmark) | the pack | the investigation's script serves from the start, and the layers follow |
| 5 | [Babbie's infrastructure](#part-5-babbies-infrastructure) | weforge-infra, and the city's configuration | the host reading with the after-deploy reading |
| 6 | [The reference machine](#part-6-the-reference-machine) | weforge-infra | after the host reading and the operator's decision on where it stands |
| 7 | [The record and the upstream package](#part-7-the-record-and-the-upstream-package) | the pack | as each patch lands |

The benchmark gates no part. Parts 1 and 2 need nothing else first. Three
things wait on the operator: where the reference machine stands, the host
reading if only the operator can reach the host, and whether the native
store is adopted if step 0's reading calls for that choice.

### The carried build

The pack already builds the `gc` its installs run. `nix/gascity.nix` builds
Gas City v1.5.1 with `nix/gascity-7497.patch` applied, and the flake exports
it. This change's fixes are a patch series beside that file, applied by the
same build, so a first user's install and the reference machine run the same
`gc` as Babbie.

- **One patch per retirement unit.** Upstream may take some fixes and not
  others, and each patch then retires alone. The series is the load, the
  hook, and one for each tick site that
  [step 0](#step-0-what-is-measured-first) keeps: six new patches as
  designed here, with its four candidate sites. Three things are not patches
  of their own. The switch
  that reports a command's load count is part of the load patch. An
  extension of the memo to the supervisor, if step 0's count calls for it,
  is a revision of the load patch. The probe build that takes that count is
  a scratch tool and is not carried.
- **The routine.** The plan sets up a routine that applies the series to a
  checkout of the tag, runs Gas City's own tests there, and regenerates the
  patch files. A patch is developed and rebased in that checkout, never by
  editing the patch file.
- **Where the tests run.** The pack's build runs only a named subset of
  `cmd/gc`'s tests, because about fifty of them fail in the build sandbox
  (`nix/gascity.nix`, its check phase). So Gas City's whole suite runs in the
  routine's checkout, against a recorded baseline of the tests that already
  fail there. Each new patch's own tests are added to the build's subset, so
  that `nix flake check` runs them.
- **The build file's header.** It says the build returns to the release's own
  build at the first release that carries #7497. With a series that is true
  only once every patch has retired, and the header is corrected to say so.
- **One build.** The operator's machine configuration carries a second copy
  of the #7497 patch and build for Babbie. Two copies of a carried patch are
  the drift the ledger exists to prevent. The plan settles it: Babbie takes
  `gc` from the pack's flake, or the plan says why two copies stay and how
  they are kept equal.
- **A fork is revisited at the first rebase** of the series onto a new
  upstream release, judged by what that rebase costs.

A patched `gc` reaches the live city only by a deploy through the Mayor.

### Part 1: load once

One memo of the composed city config, in `internal/config`, behind
`LoadWithIncludesOptions`.

**Which commands it serves, and for how long.** The memo's life is one
command invocation. It is turned on when a command starts and cleared when
that command returns (`runWithRootCommandOptionsAndLifecycle`,
`cmd/gc/main.go`). Two guards keep it from a long-lived process.

- **An entry is not served once it is older than a bound** of 10 seconds,
  which is longer than any command that meets its figure lives. This
  is the guard that fails safe: it holds for a long-lived mode that upstream
  adds later, whatever its name. A list of one-shot commands would not, since
  a flag can make a listed command long-lived, as `--follow` does for
  `gc events` and `--serve` for `gc convoy control`. A list of long-lived
  commands fails open.
- **The entry points known to be long-lived never turn it on**:
  `gc supervisor run`, `gc start`, which runs the controller in its own
  process, `gc convoy control --serve`, which runs in the city today, and the
  following forms of `gc events`. Their loads keep their present semantics
  exactly. The plan lists them from the source, and a test holds the list.

Whether the supervisor is served later is decided in
[part 3's step 0](#step-0-what-is-measured-first).

**One invocation, and concurrency.** The memo is synchronized. A real `gc`
process is one invocation. Gas City's test binaries run many invocations in
one process, some at once, and there one invocation's memo is never served
to another, and one invocation turning the memo on or off never changes
another's. So it is not a package-wide switch that a parallel test can flip
under another. The plan chooses the mechanism, and Gas City's tests pass
under the race detector with the memo on.

**What a caller receives.** Its own deep copy of the config and of the
provenance. Upstream changes a loaded config in place after nearly every
load: `resolveRigPaths` rewrites each rig's path to an absolute one at 47
call sites (`cmd/gc/beads_provider_lifecycle.go`), and
`cmd/gc/cmd_beads_city.go` overwrites a rig's Dolt host and port. A shared
value would hand a later caller the earlier caller's changes. So the memo
keeps a private master and copies it for each caller. A test fails if either
type gains a field, or a kind of field, that the copier does not handle, so
an upstream addition cannot be dropped silently. As a second guard, a verify
switch makes every hit recompute a checksum of the master and fail on any
difference, and the tests run with it on.

**What is memoized, and the key.** A load is memoized only when it reads the
real filesystem and passes no extra includes. Its key is the config's path,
made absolute and cleaned, with the two options that change what is composed
or reported, `allowLegacyOrderLayouts` and `SuppressDeprecatedOrderWarnings`.
The environment is fixed within one invocation, so `GC_HOME` and `HOME` are
not in the key. If the plan finds a caller that changes either in the middle
of a command, they join it.

**What is stored and served.**

- A successful load is stored with a mark of whether it built the revision
  snapshot. A caller that skips the snapshot is served by any entry. A caller
  that asks for it, which is a load with default options, is served only by
  an entry that has it.
- `RepoCacheNonBlocking` is not part of the key. A busy repo cache fails a
  non-blocking load with `ErrRepoCacheBusy`, and errors are never stored. One
  thing can differ in a non-blocking load that succeeds: where a pack
  reference could not be resolved, the provenance carries a wrong path in one
  attribution string kept for a diagnostic, because `compose.go` discards
  that error by design. The composed config is not affected.
- A load with `AllowMissingProviderReferences` is never stored and never
  served from the memo, since its success can hide an error a strict caller
  must see.
- Errors are never stored.

**What invalidates it.**

- **A check on each hit.** The size and modification time of every file the
  load reported as a source (`Provenance.Sources`: `city.toml`, its includes
  and the city's own `pack.toml`), and of `packs.lock`. This is how
  upstream's `hostedCredentialProbeCache` validates.
- **`gc`'s own writes reset it.** These are its config edits, `gc import
  install`, and the refresh of the built-in packs when that refresh writes
  anything (`ensureBuiltinPacksForConfigLoad`). The last matters because the
  load at start-up reads the built-in packs as they are on disk, without the
  refresh, so an entry stored before a refresh that changed them must not
  serve the full load that follows. The plan lists every such write from the
  source.
- **What it cannot see.** A file in `agents/`, `orders/` or a pack edited by
  hand, by something other than `gc`, during the one command's life.

**Upstream's own probe cache.** `hostedCredentialProbeCache` holds one boolean
and loads the whole config to learn it. Its inner load goes through the memo,
so within one command it costs no load of its own. Its code is otherwise left
as upstream wrote it.

**The count it must reach.** At most one real load per command invocation
for the measured commands: `gc bd show`, `gc mail check`, `gc nudge drain`,
`gc events` and `gc hook run`, which reaches none once
[part 2](#part-2-the-hook) lands. Real loads are counted inside
the memo, at each miss, as upstream counts its probe's loads
(`hostedCredentialProbeLoads`). Upstream's `loadCityConfigCalls` sits before
the memo and would not fall, so it is not the counter. If the count shows a
second load remaining in a command, that call site is narrowed. The first
candidate is the load at start-up: `rootCommandSkipsPackDiscovery`
(`cmd/gc/root_argv.go`) already exempts `gc bd` and five other built-in
commands from it, and part 2 adds `hook` to that list.

**The bead read's remaining cost.** The bead read is the tightest figure,
and the memo alone does not show it reachable. Its set median is 0.7 s. A
bare `bd show` read 0.44 s at the baseline, which leaves 0.26 s for
everything `gc` adds. One load off virtiofs is 0.22 s, a margin of 0.04 s,
and that is with one bd process. `gc bd show` starts two bd processes and
eight git processes today, and two bd calls at 0.30 s or more with one load
come to at least 0.82 s. The plan traces the second bd process and the git
children to their callers, and this part removes those a read does not need.
Two things return to the operator if the plan confirms them: that those
processes cannot go, and that the two set figures do not fit together at
their limits, since a bare read at its own limit of 0.5 s and one load come
to 0.72 s. The operator answered both on 2026-11-22, from part 1's full
reading: the bead read through `gc` is held to a `gc` call's figure, a median
of 1 s and a p95 of 2 s, and the bare read stays at 0.5 s
([The figures](#the-figures)).

**If it fails.** A kill switch in the environment turns the memo off. Any
fault inside the memo falls through to a real load.

**Tests.**

- Real loads per command, counted at the memo's misses.
- The storing rules, including that a busy repo cache makes a non-blocking
  load return `ErrRepoCacheBusy` and stores nothing, and that a
  default-options caller is never served an entry without the snapshot.
- A caller that changes its copy changes no other caller's.
- The copier's coverage of every field of both types.
- A command that edits `city.toml` or the city's `pack.toml` and reads it
  back sees the edit.
- `gc import install`, and a built-in refresh that writes, are each followed
  by a load that sees the new packs.
- The long-lived entry points never turn the memo on, and an entry older
  than the bound is not served.
- Two invocations at once in one process do not share a memo, and the tests
  pass under the race detector.
- The verify switch across the tests.
- Experiment E2 repeated at normal load, with the kill switch giving the
  before and the after.

### Part 2: the hook

**The measure.** Both hooks sit in one matcher group of the provider's hook
configuration (`internal/hooks/config/claude.json`), and Claude Code runs a
group's hooks at the same time. So the pair's time is the wall time from the
start of both, run concurrently, to the finish of the later one. That is what
a prompt waits for.

**Its budget, by machine.** The set figure is a p95 of 5 s for the pair. One
prompt runs four `gc` processes: two `gc hook run` wrappers and their two
children. With this part's change the wrappers load nothing, and after part
1 each child makes one load.

- **Off virtiofs**, as on the reference machine, a load is 0.22 s. A hook is
  then one load and its bd calls at 0.3 to 0.6 s each under load. Taking
  four bd calls in each hook as an example, since the plan states the
  number, a hook takes about 1.4 to 2.6 s, and the pair, run together,
  somewhat more than the slower of the two.
- **On Babbie** a load cost 1.89 s at normal load before the deploy, so a
  hook with four bd calls takes about 3.1 to 4.3 s. That is inside the
  figure with little margin, and the margin comes from
  [part 5's held decision](#part-5-babbies-infrastructure) on the city's
  config files.

These are estimates from the investigation's unit costs, not measurements. In
both cases the count of bd calls and the count of loads are what this part is
judged by.

**What changes in `gc`.**

- **The wrapper loads nothing.** `gc hook run` only runs a child under a
  bound, and its own code loads no config (`cmdHookRun`,
  `cmd/gc/cmd_hook.go`). Its one load today is the load every `gc` command
  makes at start-up to discover the packs' commands. So `hook` joins the
  built-in commands that `rootCommandSkipsPackDiscovery`
  (`cmd/gc/root_argv.go`) exempts from that load. `gc hook` and
  `gc hook run` already load what they need themselves. The plan verifies
  that nothing in either reads the discovered pack commands.
- **Identity resolved once.** `GC_SESSION_ID` names the session's bead, so
  one read settles who the hook runs for. The ladder of candidate names stays
  as the fallback for a session whose environment is only partly set. The
  candidate names are also mailbox addresses, so the invariant is that the
  set of recipients the hook reads for is unchanged.
- **The unfiltered ephemeral scans dropped.** Today four calls each fetch
  every ephemeral bead in the store. They are traced to identity resolution
  as a group, not to a line, and upstream already shares one session scan
  across the candidates (`mailIdentitySessionCache`, `cmd/gc/cmd_mail.go`),
  so the trace must show why four remain. The plan traces them to their lines
  first, and only then states the number of bd calls each hook is held to.
- **A timeout leaves an event.** When `gc hook run` hits its bound, it
  records one event on the city's event bus, naming the hook's command, the
  session and the time it ran to. It follows the idiom of upstream's
  `emitQueryFailure` (`cmd/gc/cmd_hook.go`) in its best-effort write, and it
  is an event type of its own. It does not reuse `session.work_query_failed`,
  which the reconciler reads as a signal to escalate. A new type is added to
  `KnownEventTypes` (`internal/events/events.go`) with a registered payload,
  which upstream's coverage test requires, and it reaches the typed event
  stream (`internal/api`). A failure to record changes neither the exit code
  nor how long the hook takes. The hook still fails open, as upstream
  designed it.

**A check the plan makes first.** On a timeout the wrapper already ends its
child's whole process group (`cmd/gc/provider_op_process_unix.go`,
`prepareProviderOpCommand`). The plan checks whether the bd and `gc` client
processes a hook's child starts are in that group. If any outlive the kill,
this part ends them, and a test asserts that no bd or `gc` client process of
the hook survives a timeout. It never ends a store's server or proxy, which
serve every other caller. On the live city today each store's proxy leads a
session and a process group of its own, with its Dolt server in that group,
so the wrapper's kill cannot reach them. A test holds that: a store's proxy
and server are never in a hook's group.

**What is not built.** Run times are not recorded for hooks that finish. That
would add two events per prompt to a log that some commands scan from its
start. The reading times the pair, and the watch needs only the timeouts.

**The next step, if the reading leaves the pair over 5 s.** The hook asks
the supervisor. `supervisorFallthroughAPIClient` already routes a
supervisor-managed city to the supervisor for two other commands, so this
may be smaller than it looks. It touches the reason upstream keeps the local
path, which is the delivery side effects after an injection.

**Tests.**

- bd calls and loads per hook, counted and asserted, with no load in the
  wrapper.
- No bd or `gc` client process of a hook survives its timeout.
- A store's proxy and server are never in a hook's process group.
- Identity resolution, for a full and for a partial environment, with the
  recipient set unchanged.
- A timeout produces exactly one event of the new type with its three fields.
- A failed event write changes nothing else.
- Mail and nudges are still injected and delivered as before.

### Part 3: the tick

No experiment stands behind this part's yield. The memo was measured before
it was designed; the tick's fixes were not. The set figure asks for the tick
to be cut by more than half. So this part begins by measuring, and builds no
site until the measurements say which sites are worth building.

#### Step 0: what is measured first

Step 0 runs in scratch cities, at once, beside parts 1 and 2. It has four
pieces of work.

**The count.** A probe supervisor counts config loads per tick and bd
processes per tick, by caller. The investigation's probe diff is its
starting point. The supervisor resolves the bd binary with a config load for
each bd runner it builds (`cmd/gc/bd_env.go`,
`workspacePinnedBdBinaryOptional`). Part 1's memo does not serve the
supervisor, so extending it there may itself shorten the tick.

**The native-store trial.** A scratch city in `server` mode, holding a copy
of the city's stores so that a tick's reads are of comparable size. It
answers three questions:

1. whether upstream's native store passes its preflight in `server` mode with
   the city's bd and Gas City versions;
2. what a tick costs there, and how much of the bd chain is gone;
3. whether the bridge's push and tidy, the backups and the recovery procedure
   still hold unchanged.

**The tick's breakdown, on the bd path.**

- The demand snapshot is 41% of the tick. It is broken down by its four
  parts, and the sites inside it are named.
- `wisp_gc` runs twice an hour at 46 s. Step 0 says whether it runs inside
  the tick. If it does it is a site, since two such ticks an hour bear on a
  p95.
- Sites inside the tick are ranked by their share of the tick's wall time.
  Callers off the tick, the completion sweep above all, are ranked
  separately, by the contention they add for the same Dolt servers. The two
  are different measures and are not added together.

**`gc events --since 2m`.** It is timed with the memo on, at the event log's
present size, before it is held to the set figure of 1 s. The log was 263 MB
at the baseline. Whether a `--since` read scans it from its start is not
settled: one reading of the source said so, and the same file has a search
for the offset at which a scan can start (`activeScanStart`,
`internal/events/reader.go`). Step 0 finds out by a run.
If the command cannot meet the figure by the memo alone, that goes to the
operator with the figure.

#### What step 0 decides

- **If the trial shows that the native store removes most of the bd chain**,
  its reading goes to the operator before any site is built. Adopting it on
  the live city is the operator's decision, since it changes how the city's
  records are served. Patches the native store would make obsolete are not
  built first. Those are the ones that only save processes. A site that
  narrows what is read may still be needed on the native store, and step 0
  says which.
- **If the count shows that config loads are a material share of the tick**,
  part 1 is revised first: the memo is extended to the supervisor. That
  extension needs validation fit for a long-lived process, and step 0 must
  first show what that validation covers: `agents/`, `orders/`, `formulas/`
  and the packs' contents, as well as the sources a one-shot command checks.
  There an entry stored without the revision snapshot never serves a load
  with default options, since the controller's reload is the long-running
  case that needs the snapshot.
- **If the bd path stays**, the sites below are built in the order of step
  0's ranking.

#### The candidate sites, on the bd path

Each is its own patch, and each has a named invariant that its test holds.
Step 0 may add a site, inside the demand snapshot or `wisp_gc`, or drop one.

| Site | Change | The invariant its test holds |
| --- | --- | --- |
| Order dispatch, in the tick | The gate is already one read per store per tick in v1.5.1 (`entriesForStore`). What remains is per order and per run. Per order: the open-work reads on each open wisp root (`storeOpenDescendantIDs`, `orderWispParentChildren`). Per run: the create, the outcome, the close reason, the close and the read that verifies it, five calls. The per-order reads are shared across a tick, and a run's writes are made in fewer calls. | No order fires twice: the tracking bead is still created first, alone, before the run, and a restart in the middle of a run does not fire it again. A close that bd did not apply is still detected and retried (`CloseRuns`). `close_reason` is still present for a city that validates on close. |
| The blocker lookup, in the tick's demand snapshot (`filterReadyByWorkOutcome`) | Today it fetches every closed bead: 11 to 24 MB and 2.3 s a call. In the main tier it asks for closed beads whose work outcome is blocked, by the metadata filter `bd list` already takes. The ephemeral half is fetched by `bd query`, which filters metadata only after the fetch (`listEphemeral`), so that half stays a full fetch unless bd's query can take the clause. | The ready verdict is identical. The filter returns a superset, so the check in `gc` that fires only on closed and blocked stays. |
| The session-bead snapshot, in the tick | Today it is loaded up to six times a tick. A reload is dropped only where it follows neither a write by the tick nor a phase long enough for another process's writes to matter. The reload after the demand snapshot stays, since that phase averages 49 s. | No decision is made on a snapshot older than a write the tick made before it, nor older than a stated bound. |
| The completion sweep, off the tick (`executionevent.currentStepRows`) | Today it lists each root's steps, closed ones included, in both tiers: 622 list calls in 14 minutes, 19% of the controller's bd time. It reads only roots that have not yet converged, in a query the plan names with its bound. | Every root is still reconciled. No completion fact is emitted twice. Each root's convergence stamp is unchanged. |

The benchmark reads each site as it lands.

#### The reading that decides

After the sites, a timed run at normal load. The set figure is a tick p95 of
at most 75% of the patrol the machine runs: 45 s on Babbie's 60 s, and 22.5 s
on the reference machine's 30 s. If the figure is not met on the bd path, the
trial's reading goes to the operator as its own decision.

#### The scratch cities' safety

A scratch city must not be able to write to the live city's records or to
slow the live city. A copy that syncs back would put a second city's writes
into the live records. Before one starts, the plan checks all of these:

- its `city.toml` is rewritten so that every rig path and store path is
  inside the scratch directory, and it starts with the `BEADS_*` and `GC_*`
  variables of the live city unset;
- its stores' remotes point nowhere live, and the bridge and every push are
  off;
- its stores' backup settings point nowhere live. Each live store's
  `.beads/dolt-backup.json` names the live backup by an absolute path, and a
  copy carries it;
- the copy was taken by Dolt's own clone or backup, not by copying live
  files;
- it has its own `GC_HOME` and its own supervisor, so that it is not in the
  live supervisor's registry and does not hold the lock on the live repo
  cache;
- its Dolt servers listen on ports of their own.

### Part 4: the benchmark

Until the layers are built, the investigation's scripts serve as they stand:
`bin/reading.sh` for the calls, which takes five samples with Babbie's paths
written into it, the tick's durations read from the controller's trace, and
`bin/ledger.py` for the CPU. That is enough to see the effect of parts 1, 2
and 3 as they land. It is not a reading judged against the figures, which
needs layer 2 and its sampling rule. Three layers replace the scripts as they
are built, all in the pack. The fix
can quietly regress in three ways, and each layer catches one:

| What regresses it | When | What catches it |
| --- | --- | --- |
| A Gas City bump adds a config load or a store question | at a version change | the counts, before the deploy |
| The causes interact again at load | at a deploy | the reading |
| The stores and the event log grow | gradually, tied to no deploy | the watch |

**Layer 1, the counts.** Real config loads per command are asserted in each
patch's own tests. At run time they are read by a switch in the carried build
that reports a command's load count when it exits. bd processes per hook and
per tick are read from a ledger of a process's children, as the
investigation's `bin/supkids.py` did. Nothing runs under `strace`.

**Layer 2, the reading.** A pack command that does five things.

- **It checks normal load first**, by reading tmux and by asking the stores
  directly with `bd`, never through `gc`: the Mayor's and the liaison's
  sessions alive, at least one build session with work in progress, and two
  or three hands holding claimed beads. If the load is off that, the run is
  recorded as not judged.
- **It times the set measures**, one call at a time, spaced evenly over the
  run, and reports the median and the p95 against
  [the figures](#the-figures), under [the sampling rule](#the-figures)
  there. Where a measure cannot reach its number of samples in the run, the
  run records the count it reached and that measure is not judged. The
  reading's own active time is kept under its cap and recorded beside its
  figures.
- **It times the hooks as the provider runs them**: the two `--inject`
  commands under their wrappers, started together, under a session identity
  made for the reading that holds no real mail. It never runs as a real
  session's identity, because with `--inject` the mail check archives what it
  injected and the drain empties the session's queued nudges. Without an
  identity the `--inject` forms return at once and would time nothing. The
  plan says whether that identity needs a bead in the live store. If it
  does, the bead is created once, labelled as the benchmark's and kept out
  of the reconciler's work, and a reading creates or changes no other bead.
- **It takes the exit's measure and coordination's CPU** from one process
  ledger, which attributes each short-lived process to its session by
  ancestry and to its class: `gc`, `bd`, Dolt, the supervisor, the pack's
  programs. The exit's measure is rendered as two metrics:
  1. **the coordination wait share**: the sum of the active sessions' wait
     on `gc`, `bd` and hooks, over the sum of those sessions' wall time;
  2. **the latency from assignment to claim**: its median and p95, with the
     number of claims, read from the beads' own timestamps.

  The process ledger is this part's first piece of work. Both metrics get
  their baseline at the first reading it attends. The operator sets the
  first one's figure from it, and the second is reported beside it. The
  operator set the first one's figure on 2026-11-22 at 2%.
- **It records its context and keeps its result.** The context is the load
  average, steal, the event log's size, the `gc` build and the pack's pin,
  which together name the side of each deploy, the machine, and whether a
  person or the order started it. Every result is kept as one
  machine-readable file per reading, in the pack's state directory in the
  city, never overwritten. The readings this spec's claims rest on are also
  committed to `docs/evidence/`: the baseline, each part's landing and the
  exit run. A result holds no store ID.

**The quiet run.** It gives the medians for the no-collapse figure. It is a
run with the Mayor's and the liaison's sessions alive, no build session and
no hand holding claimed work. One is taken per machine per deploy side,
arranged by the Mayor, and reused until the side changes.

**Layer 3, the watch, and the reading's trigger.** One order on a slow clock
does both. The order itself reads only files the city already writes and
makes no `gc` or `bd` call.

- **The watch.** It reads the tick's durations from the controller's trace
  and the hook-timeout events from the event log's tail. A breach is a tick
  p95 over the last hour above 75% of the patrol, or any hook timeout. A
  trace that is missing or cannot be read is a breach too, never a clear: a
  Gas City bump can change that trace's form without notice. A breach is an
  episode: the watch wakes the Mayor once when it begins and once when it
  clears, with the count between. It has cleared after an hour with no hook
  timeout and with the tick's p95 for that hour at or under 75% of the
  patrol. The Mayor tells the liaison, so that the operator hears. The watch
  itself sends nothing to the operator.
- **The trigger.** It checks, from the kept results, whether the current
  deploy side has a judged reading. If it has none and no reading is
  running, it starts the reading, whose own first step is the check of
  normal load. A start that ends at that check has timed nothing, and the
  trigger tries again at its next run. So there is at most one timed run per
  deploy side for the deploy. It also starts one a week between deploys, in
  the same way, so that gradual growth is read, and so is a hook that has
  slowed to between its figure of 5 s and its bound of 15 s, which no
  timeout event would show.

The watch tails the event log across its rotation, so that an event written
just before a rotation is not missed.

**At a Gas City bump.** Layer 1's counts of bd processes, per hook and per
tick, are taken in a scratch city on the new build before it is deployed, as
a named step of the bump. The counts of loads are already in the patches'
tests.

If the watch needs a signal the
city does not produce, that signal is added as part of a fix, as the
hook-timeout event is, and not by polling.

The wake's form is being changed by native-watch. This part is built against
whichever form is on `main` when it is built.

**Tests.**

- The judging, against the baseline's raw files as a fixture that must fail.
- The normal-load and quiet checks, against recorded session lists.
- A breach wakes once when it begins and once when it clears, and a trace
  that cannot be read is a breach.
- A reading off normal load is recorded as not judged.
- The trigger starts no second reading for a deploy side that has one, and
  none while a reading runs.
- The watch misses no event across a rotation of the event log.

### Part 5: Babbie's infrastructure

**The host reading.** A read-only reading on the host while the city runs at
normal load, taken beside the after-deploy reading. It shows what uses the
host's cores: its virtiofs daemon, other guests, overcommit. The plan finds
out whether weforge-infra's own route reaches the host or only the operator
does, and assumes neither. The host is a fair place for the reference machine
if the reading shows both of these:

- four cores that no other guest or daemon shares;
- steal on Babbie under 5% of its CPU time at normal load. The operator set
  the share on 2026-11-21 at 00:23Z. The reason: a first user's own machine
  has close to none. The lowest reading so far, 6 to 9% earlier on
  2026-11-20, fails it, and the baseline read 15 to 26%. So the host
  qualifies only if the deploy or the host reading shows that the steal was
  driven by virtiofs.

Steal is reported beside every figure on every machine.

**Two decisions held for the after-deploy reading.** The deploy of
2026-11-20 moves the stores and the pack cache off virtiofs. Every reading
this spec rests on was taken before it. Each decision has the test that
decides it.

| Decision | The test |
| --- | --- |
| Do the city's own config files (`city.toml`, `agents/`, `orders/`, `formulas/`) leave virtiofs too? | Yes, if what `gc` adds to a bare read on Babbie, of which the one load is the main part, costs more than 0.26 s. That is what the tightest figure leaves for it: the bead read's set median of 0.7 s, less the bare read's 0.44 s. A load off virtiofs is 0.22 s, so the margin is thin even there. With the bead read's figure of 2026-11-22, a median of 1 s, the same rule leaves 0.56 s. |
| Is the round trip that every absolute path pays at the virtiofs mount's root worth removing? | Only if the reading shows it as a counted share of a `gc` call after the files move. |

Also held for that reading: whether the single load is cheap enough on Babbie
as it is, or whether the pack validation inside it needs a stamp that
persists across processes.

**The workaround's retirement.** Babbie's `city.toml` sets a 60 s patrol and
8 dispatches per tick, as a workaround for the tick's cost. Returning Babbie
to upstream's 30 s and 4 retires it. Whether that return is a target of this
change is [open](#open). Until the operator decides, Babbie's tick is judged
against the patrol Babbie runs.

### Part 6: the reference machine

4 vCPUs, 16 GiB, a local SSD with ext4, no virtiofs or network filesystem in
the city's paths, upstream's 30 s patrol and 4 dispatches per tick, and `gc`
from the pack's flake as a first user's install takes it. Where it stands is
the operator's decision on the host reading. Once it is provisioned, the same
reading runs there at the same normal load. Its coordination figure of one
core is provisional until that first reading.

### Part 7: the record and the upstream package

- **The ledger.** Each carried patch is entered on
  [the ledger of departures](../../upstream/departures.md) as it lands, with
  what would retire it. #7497's entry is added too, since the ledger does not
  list it today.
- **An ADR.** The first patch to land adds an architecture decision record:
  the pack carries a patch series against Gas City and builds `gc` from it
  for every install. It records as the pack's decision what the operator
  decided on 2026-11-20 and what `nix/gascity.nix` already does.
- **The upstream package.** It is prepared beside
  [the contributions for upstream](../../upstream/README.md): one entry per
  patch, with its finding and its measurement, shaped for the operator to
  file.

## The figures

Set by the operator on 2026-11-20 at 23:56Z, the steal share on 2026-11-21
at 00:23Z, the sampling rule on 2026-11-21 at 00:53Z, and the bead read's
figure and the coordination wait share's on 2026-11-22, from part 1's full
reading on Babbie. That reading read `gc bd show` at a median of 0.82 s and a
p95 of 1.79 s, a bare `bd show` at 0.25 s and 0.48 s, and the wait share at
0.67%.

**The sampling rule.** A reading is:

- a run of at least 60 minutes at normal load;
- at least 100 samples for each cheap call: `gc version`, `gc bd show`, a
  bare `bd show` and `gc events --since 2m`;
- at least 30 samples for the capacity card and for the hook pair;
- every tick in the run, for the tick;
- the reading's own active time at most 15% of the run, recorded beside its
  figures.

It replaces the operator's first rule, at least 100 timed calls in a run of
at least 30 minutes. The reason: a 30-minute run holds at most 30 ticks on
Babbie, and 600 calls in turn load the machine they measure. What it costs:
a reading takes twice as long, and the p95 for the card and the hooks is
looser, resting on 30 samples and not 100.

| Measure | Figure | On Babbie on 2026-11-20 |
| --- | --- | --- |
| A `gc` call's answer | median ≤ 1 s, p95 ≤ 2 s | 2 to 105 s |
| A bead read through `gc` | median ≤ 1 s, p95 ≤ 2 s, as a `gc` call; a bare `bd show` median ≤ 0.5 s. Set on 2026-11-22; it replaces median ≤ 0.7 s, p95 ≤ 1.5 s | 20.3 s; bare 0.44 s |
| The capacity card, `gc weforge-method capacity` | median ≤ 5 s, p95 ≤ 10 s | 106 s |
| No collapse under load | each median at normal load ≤ 2 times the quiet machine's | `gc version` 2.4 s against 0.22 s off virtiofs |
| The hooks | zero timeouts counted; the pair's p95 ≤ 5 s | every mail check times out at 15 s |
| The tick | p95 ≤ 75% of the patrol interval | median 110 s, p90 168 s, against 60 s |
| Coordination's CPU on Babbie | ≤ 1.5 cores | 3.3 cores |
| Coordination's CPU on the reference machine | ≤ 1 core, provisional until its first reading | not measured |
| The exit's measure: the coordination wait share | ≤ 2%, set on 2026-11-22 | not measured |
| The latency from assignment to claim | reported beside the exit's measure, no figure | not measured |
| Steal that makes the host a fair place for the reference machine | under 5% of Babbie's CPU time at normal load | 15 to 26% |

**What each figure covers.** The findings' proposal listed the hooks'
commands under "a `gc` call's answer" as well as under the hooks' own figure,
and the two cannot both hold: a hook whose pair is held to 5 s is not a call
held to a median of 1 s. The more specific figure governs, so the set
figures are read as follows. The liaison confirmed the reading as envoy, and
the operator was told of it:

- **A `gc` call's answer** covers the commands a session or a pack program
  runs in its work, as the investigation timed them: `gc version`,
  `gc bd show` and `gc events --since 2m`. The last is held to the figure
  only after [step 0](#step-0-what-is-measured-first) has timed it at the
  event log's present size.
- **The hooks' figure** alone covers `gc mail check`, `gc nudge drain` and
  their `gc hook run` wrappers.
- **`gc rig list --json`** is covered by neither. It makes 104 `tmux` calls,
  and store-efficiency's merged fix stops the pack calling it, so nothing in
  normal work runs it. A fix inside `gc` for it is not in this change.

The investigation also proposed a mean tick of 30 s or less. It was not
carried to the operator and is not a figure: it stood for returning Babbie to
a 30 s patrol, which is listed as [open](#open).

## Completion

The change is complete when a timed run at normal load, on Babbie and on the
reference machine, meets every set figure and the exit's measure, with the
two fixed conditions holding. Each machine's tick is judged against the
patrol that machine runs at the time of the run. The operator then looks at
what was achieved and makes the call.

## Open

- **Where the reference machine stands.** The operator's, on the host
  reading.
- **Whether Babbie's return to upstream's patrol and dispatch cap is a target
  of this change or a step after its exit.** Not decided by the operator.
- **The decisions held for the after-deploy reading**, in
  [part 5](#part-5-babbies-infrastructure).
- **Whether the long-lived store connection is adopted**, if the tick's
  reading calls for it. The operator's, with the trial's reading.
- **Whether `gc events --since 2m` can meet the 1 s figure** at the event
  log's size. Step 0 times it, and the figure returns to the operator if it
  cannot.

## Constraints

- **The live city.** Nothing in this change restarts the controller, the
  stores or a standing session without the Mayor being told first, and a
  patched `gc` reaches the live city only by a deploy.
- **The records.** No experiment writes to the live city's stores, hubs,
  remotes or backups.
- **Upstream is the anchor.** Each patch is written in upstream's own idiom,
  touches as little as its fix needs, and is entered on the ledger with what
  retires it.
- **Public text.** The spec, the patches, the readings and the ledger hold no
  credential and no store ID.
- **Every reading names its side of the deploy** and the event log's size,
  since a rotation of that log between two readings would look like a gain.

## Left to the Mayor

- Each deploy that carries a patched `gc`, and telling the liaison before it.
- The work that gives the readings their normal load on Babbie.
- **The reference machine's normal load.** Real sessions there spend the
  city's capacity. Where that load comes from, and when, is the Mayor's to
  arrange once the machine stands.
- The scratch cities of step 0: when they run, so that they do not load the
  machine during a reading.
- The quiet run: one per machine per deploy side, reused until the side
  changes.
- The route to the host for its reading, if it is weforge-infra's.
- Starting the order of the watch and the trigger on the live city.

## Left to the plan

- The routine that applies the series, runs Gas City's tests against a
  recorded baseline and regenerates the patch files.
- The duplicate `gc` build in the operator's machine configuration.
- The list of long-lived entry points that never turn the memo on, and the
  list of `gc`'s own writes that reset it.
- The mechanism that keeps one invocation's memo from another in one
  process.
- Whether anything in `gc hook` or `gc hook run` reads the discovered pack
  commands.
- Whether the reading's identity needs a bead in the live store.
- The copier for the config and the provenance.
- The second bd process and the git children of `gc bd show`, traced to
  their callers.
- Tracing the hook's four ephemeral scans to their lines, and the bd count
  each hook is held to.
- Whether the hook's bd and `gc` grandchildren are in the wrapper's process
  group.
- The step of a Gas City bump that takes the bd counts in a scratch city.
- The form of the hook-timeout event's payload.
- The session identity the reading times the hooks under.
- Whether bd can set a label, set metadata and close in one call, and
  whether `bd query` can take a metadata clause.
- The completion sweep's query and its bound.
- Which of the snapshot's six loads follow a write or a long phase.
- The route to the host for its reading.
- The scratch cities' safety checks, made before each one starts.
- Whether the decision that every install's `gc` is the pack's carried build
  binds another WeForge repository, and so needs a record in weforge-commons.
- Each part's phase bead, derived from the approved plan.

## Found along the way

- **#7497 is not on the ledger of departures.**
  [Part 7](#part-7-the-record-and-the-upstream-package) adds it.
- **The carried patch is built in two places.** The plan settles it.
- **A hook's timeout can lose what the hook already did.** On a timeout the
  wrapper discards the child's output, but `gc mail check --inject` may
  already have archived the mail it was about to inject, and the drain may
  already have emptied the nudges. This is upstream's behaviour today, at
  every timeout. This change removes the timeouts and records any that
  remain; it does not change the order of those steps. The hazard goes into
  the upstream package as a finding.

## What was read in the reference library

Each passage was read in the original, at the depth stated. The author's
advice is kept apart from the design's own judgment, which is in the sections
above.

- **Caching and invalidation, for the load fix.** Sam Newman, *Building
  Microservices*, 2nd ed., 9781492034025, `buildingmicroservices2ndedition.epub`,
  sha256 `b5de62e5`; `OEBPS/ch13.html#ch13-caching`, §Caching read in full,
  from "For Performance" through "Cache Poisoning". Newman's rule is that
  "the ideal number of places to cache is zero" and that caches belong in as
  few places as possible, since nested caches make freshness hard to reason
  about. He describes the conditional GET, which keeps a copy and revalidates
  it by a cheap fingerprint, as the fit where regenerating is the cost.
- **Many small reads of a store, for the tick.** Harry Percival and Bob
  Gregory, *Architecture Patterns with Python*, 978-1-492-05220-3,
  `architecturepatternswithpython.epub`, sha256 `619a2f68`; `OEBPS/ch12.html`,
  read in full: §"Obvious" Alternative 1, §Your Domain Model Is Not Optimized
  for Read Operations, §"Obvious" Alternative 2, §SELECT N+1 and Other
  Performance Considerations, the opening of §Time to Completely Jump the
  Shark, and the wrap-up's table. Not read: the sections on a read model kept
  by event handlers. The authors shape the query to the read first, and reach
  for a separate read model only at the limits of that.
- **The standing benchmark's form.** Neal Ford, Rebecca Parsons, Patrick Kua
  and Pramod Sadalage, *Building Evolutionary Architectures*, 2nd ed.,
  978-1-491-98636-3, `buildingevolutionaryarchitectures2ndedition.epub`,
  sha256 `c5ff5ad9`; `OEBPS/ch02.html#ch02-fitness_functions`, chapter 2 read
  in full except the ArchUnit cycle example. The authors sort a fitness
  function by scope (atomic or holistic) and cadence (triggered or
  continual), and hold that a monitor becomes one only with an objective
  measure and an alarm.
- **Latency and percentiles, for the figures.** Brendan Burns, *Designing
  Distributed Systems*, 2nd ed., 9781098156350,
  `designingdistributedsystems2ndedition.epub`, sha256 `512c3444`;
  `OEBPS/ch02.html#id11` §Latency and `#percentiles` §Percentiles, both read
  in full. Burns holds that a latency measure must be representative of the
  end user's experience and attributable, and that a percentile of single
  requests overstates an experience made of many requests.
- **Nothing found** on a process per query against a held connection. The
  originals were searched for "connection pool", "chatty", "process per
  request" and "persistent connection", and no passage covered it.

## Inputs

- [The investigation's findings](../../evidence/2026-11-city-performance-findings.md).
- Gas City's source at v1.5.1, the version the city runs with #7497.
- The operator's decisions of 2026-11-20 on the factory release's epic and on
  the brainstorm's task, and the change's handover.
- [The ledger of departures](../../upstream/departures.md) and
  [ADR 0033](../../adr/0033-a-session-s-continuity-is-gas-city-s-and-the-city-lists-each-departure-from-upstream-with-its-reason.md).
