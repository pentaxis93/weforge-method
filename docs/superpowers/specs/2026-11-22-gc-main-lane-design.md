# gc-main-lane: the city runs a Gas City built from upstream main, with the proxied-native lane on

Date: 2026-11-22. Status: draft, for the outside eye's review. It was written
in an envoy brainstorm, with the liaison in the operator's chair: the liaison
took each question and each section before the next, answered as envoy where
the operator's decisions answer, and carried to the operator what only they
hold. Each answer is recorded on the brainstorm's task.
Home: weforge-method, with one change in pentaxis93-nix-config.
Slug: `gc-main-lane`. A change of its own in city-performance's arc.

## Intent

The city's controller spends most of its tick asking its stores questions, one
`bd` process for each. On copies of the city's five stores, upstream main's
proxied-native lane served those reads natively over bd's own proxy, with
every store left in `proxied-server` mode: the supervisor's bd processes fell
from 164 a tick to 22, all of them writes, and an ordinary tick's own work
from a median of 19.5 s to 8.5 s
([the trial's record](../../evidence/2026-11-city-performance-proxied-native.md)).
The live tick runs a median of 82.7 s against its 60 s patrol.

This change moves the city's `gc` to a build of upstream main with that lane
on. It keeps every bd write path and every store's stored mode as they are. It
is reversible: the city can return to the build it runs now,
1.5.1+7497.load-once, with whatever main leaves behind put right.

## The operator's decisions

- **Move to main with the lane on, as a change of its own** (2026-11-21,
  option 1 of the proposal). Reason: it attacks the bottleneck at its root,
  and does it with upstream's own code, helping upstream finish the lane
  rather than carrying the city's own. Four conditions, each met in this
  change: the read divergence (upstream #9385) fixed before the lane is on;
  the carried series rebased onto main; the bridge run on the new build; a
  write made beside a running supervisor read back through its long-lived
  handle. city-performance's part 3 shrinks to its write sites and 3.1, and
  part 8 is dropped.
- **The factory release ships the main build too** (2026-11-21). That
  upstream has not released the code is no bar to the city releasing it,
  provided the city has tested it.
- **The city's gc follows main by a weekly rebase** (2026-11-22). The series is
  rebased onto upstream main on a cadence, weekly, and deployed after the same
  tests. Reason: to stay current with upstream and not fall behind it.
- **Usage metrics stay off for now** (2026-11-22): both the environment's
  opt-out and the saved preference set to disabled. No reason was given beyond
  "for now".
- From 2026-11-20, still standing: the city fixes Gas City's code itself where
  the cause is there, carries the fix as its own patch, does not wait on
  upstream, and shares the fix; understand first, then fix; no figure is set
  in advance for the arc's exit, and the operator makes the call on what was
  achieved.

## How the design was cut

The liaison answered as envoy, from the operator's decisions, where they
answer; what they did not, the operator decided.

| Question | Answer | What was set aside, and why |
| --- | --- | --- |
| How the city's gc follows main | Weekly rebase (the operator's). | A pin moved only on a named trigger: stable, but the city falls behind main. Following main at every deploy: least stable. |
| Where the read-divergence fix lives | A patch of the city's own, all three fields, with a conformance test; the Mayor posts it upstream as a pull request. The liaison, from the operator's decision of 2026-11-20. | Waiting for upstream's fix: an unknown date. The update time alone: the lane would still change what the city reads for P2 beads and for those messages' senders. |
| How usage metrics are held off | The opt-out in the supervisor's unit and the machine's environment, and the saved preference set to disabled. The environment's part is the liaison's default; the preference is the operator's. | The environment alone: a `gc` run without that environment would collect. The preference alone: a reset state directory turns it back on unseen. |
| The supervisor's heap fault on Go 1.27.4 (#9156) | Go on with a stop rule; any fault seen is reported on #9156. The liaison, within option 1. | A build without Green Tea: a form upstream does not ship, kept as the first response. Waiting for Go 1.28: months on an unproven lead. |
| How the move is staged | Two stages on one build: main with the lane off, then the lane on. The liaison, from the decisions of 2026-11-20 to understand first and to understand the cause. | One stage: main's hazards and the lane's would arrive together and could not be told apart. A standing canary city: spends capacity and loads Babbie during the readings. |
| #7835 | Carried until upstream merges it. The liaison: upstream's own ready fix, which upstream names as the lane's condition. | Leaving it: the trial's test of #9173 was inconclusive, and one-shot commands could stop a zombie proxy's server. |
| The version's name | `1.5.2-main.<commit date>+<series>`. The liaison asked that nothing comparing gc's version flip; nothing compares it with a floor. | `1.5.1-main.<date>`: a pre-release of 1.5.1 sorts below 1.5.1. |
| The stop rules and what the move achieved | The stage gates are the design's. A stop at either stage comes to the operator through the liaison with its cause and what it would take to go forward. What the move achieved is a finding, not a gate. The liaison, from the decisions of 2026-11-20 that set no figure in advance. | Gating the move on R2 against R0: a figure set in advance, which the operator declined for the arc. |

## What the trial left, and what was found here

The trial ran main at `9ba0ebde1` in two scratch cities with no live session.
Its "What breaks" and "Limits" are the starting point. Beside them, this
design found:

- **The build already has one home.** Babbie takes `gc` from the pack's flake
  (`gc-unwrapped`), since city-performance's one build. The handover's line
  that pentaxis93-nix-config builds the patch predates it.
- **Usage metrics rest on less than the move assumed.** The build Babbie runs
  counts as an official release to gc's metrics code (its version is strict
  semver with build metadata), with upstream's upload address compiled in and
  a default-on rollout; main has the same switch. The account's saved
  preference reads enabled, and the live supervisor's environment carries
  neither opt-out. Nothing shows anything sent: the spool holds nothing newer
  than 2026-11-05, and no upload ever succeeded. The Mayor was told on
  2026-11-22.
- **#9156's second half is a main-move hazard.** Another city's supervisor,
  on a build with Go 1.27.4 and the lane on, died seven times in four days
  with `fatal error: found pointer to free object`. Its reporter's lead is a
  Go runtime fault fixed only for Go 1.28, unproven. Main requires Go 1.27.4.
  Babbie's supervisor, on Go 1.26.10 with the lane off, has logged no such
  fault since 1 November.
- **`spawn-storm-detect` also reads the update time** the lane drops, beside
  rejecting `gc ready --unassigned`'s output on main in both lanes.
- **The wake orders do not read by `--since`.** `weforge-wake` reads with
  `gc events --watch --after <seq>`, so #6063's rewrite of the `--since`
  reader is not shown to cover them.
- **Nothing compares gc's own version with a floor.** In main's source the
  semver comparisons are the formula compiler's capability, bd's against the
  beads library, the import service's pack versions and the metrics code; the
  pack's `requires_gc` field is copied and never enforced, and no pack sets
  it.

## Design

### The build and its weekly rebase

**Home.** The build stays where Babbie's `gc` is built today:
weforge-method's `nix/gascity.nix`, exported as `gc-unwrapped`, which
pentaxis93-nix-config takes. Installs take the same build through the
factory's wrapper. There is no second copy.

**The source.** `nix/gascity.nix` fetches upstream main at one commit, by rev
and hash, in place of the v1.5.1 tag, and builds it as today: Go 1.27.4,
which main's `go.mod` requires; `CGO_ENABLED=0`, static, `-trimpath`; the
release's ldflags with main's commit and its commit time. The series file
lists the patches applied on top:

- `7497` retires, since main carries #7497.
- `load-once`, the load memo, is rebased.
- `native-reads`, new: the read-divergence fix.
- `7835`, new: upstream's pull request, carried until it merges.
- A fix for `spawn-storm-detect`, if the proving finds its cause in Gas City's
  code.

**The version.** `gc version` reports `1.5.2-main.<commit date>+<series>`,
such as `1.5.2-main.20261122+load-once.native-reads.7835`, with main's commit
in the commit field. A pre-release of the next patch release sorts above
1.5.1 and below any later release, which is the sense of code past 1.5.1;
nothing compares the version with a floor, so the order is for readers. The
metrics code counts a pre-release as a canary, an official build, so the
opt-out below is what holds metrics off. Each deploy side names itself for
the benchmark.

**The routine.** `nix/gascity-series.sh` keeps its three verbs, taking the
source from the flake as it already does. The test baseline is recorded again
at each new base, on main without the series, and the series must add no
failure to it. The build's named test subset is checked at each rebase, since
upstream renames tests, and each new patch's tests join it.

**The weekly rebase.** Once a week the series is rebased onto main's newest
commit, run through the routine's whole suite, built, and proved in a scratch
city by the short form of [the proving](#the-proving); then it is a delivery
like any other, the Mayor's. The weekly rebase starts only after stage 2 has
its judged reading.

- A week whose rebase conflicts, fails a test outside the baseline, or fails a
  check of the proving is not delivered. The city stays on its build, the
  failure is recorded on a bead, and an upstream fault goes to the Mayor's
  filing.
- A skipped week is recorded; two skipped in a row go to the liaison.
- Each week's cost (conflicts, patches reworked, hours) is recorded on its
  bead.

**Out of the way of a reading.** The rebase's heavy work (the suite, the
build, the scratch city) and weforge-infra's VM tests on metal-1 never run
while a reading runs; the Mayor schedules them, as for step 0's cities. The
deploy waits while a reading is in progress: a reading holds the benchmark's
lock file in the pack's state directory for as long as it runs, and the
delivery checks it first. A deploy opens a new deploy side, so the
benchmark's trigger takes that side's reading by itself. The Mayor chooses
the rebase's day so that its deploy does not fall on the week's other
readings, such as gylf's.

**How long it follows main.** Weekly, until the operator decides otherwise.
When a tagged release carries the lane and every patch the city carries,
whether to return to releases goes to the operator then.

**The release.** It ships the weekly build that it qualifies.

### The proving

Before each live stage, and in a short form before each weekly delivery, the
build is proved in a scratch city on Babbie by step 0's scripts and its safety
checks: copies of the five stores restored from the live backups, its own
`GC_HOME`, supervisor, ports and remotes. Each check has a pass condition, and
a stage waits until each passes. The Mayor schedules the proving outside
readings.

1. **Reads agree** (the first condition's test). `gc ready`, `gc mail inbox`,
   `gc session list`, `gc convoy list` and `gc order list`, lane on and lane
   off, on the same stores with no supervisor running, print the same bytes.
   `native-reads`' conformance test holds the same in the suite.
2. **The bridge** (the third condition). Each scratch store's remote points to
   a scratch hub, a directory in the scratch tree. The bridge's sync runs with
   the lane on while the supervisor runs; its push and tidy succeed, and its
   mode check still sees `proxied-server`.
3. **A write beside the supervisor** (the fourth condition). With the
   supervisor running and the lane on, a bd process outside `gc` changes a
   bead's title, its status, a metadata key and its priority to 2. The
   supervisor's long-lived handle, read through its API, shows each change
   within one patrol interval and never shows the old value again. The same
   holds the other way: a write through `gc`, read back by bd.
4. **A live session.** One pool admits one real session, which claims a small
   bead, works it and closes it. Mail and a nudge reach it, and its hook pair
   runs inside its bound. A second case starts two in-progress molecules, and
   the newer is picked: this is the decision that read the missing update
   time.
5. **`spawn-storm-detect`.** The proving finds why it rejects
   `gc ready --unassigned`'s output on main. It is core-pack code embedded in
   `gc`: a fix in Gas City's code is carried in the series and prepared for
   upstream; a fix in the city's own configuration is made there. It passes
   when the order runs clean in both lanes and its ledger reads real update
   times.
6. **The wake orders.** `wake-crashed` and `wake-closed` run against an event
   log of the live log's size, and pass with no timeout over ten runs each. If
   they still time out on main, that collides with the operator's decision to
   drop part 8, and it goes to the liaison before any stage.
7. **`gc doctor`** finishes within its bound on the scratch city, or its cause
   is traced and filed. The lane's per-scope verdicts are read from it.
8. **Metrics.** With Babbie's environment and the saved preference disabled,
   no `gc` process on the build writes to the metrics spool, over the whole
   proving.
9. **The counts.** [Delivery](../../delivery.md)'s step for a Gas City bump:
   the benchmark's counts in a scratch city on the new build, compared with the
   last kept counts.
10. **The pack cache.** Main serves its embedded core and bd packs whatever
    commit the lock pins, and writes them under the cache entry for the lock's
    1.5.1 commit. The proving records which entries main writes.
11. **What main leaves behind.** A listing before and after of `GC_HOME` and
    the city's `.gc`, and Dolt's schema diff of each store. A schema change that
    1.5.1 cannot read fails the proving.
12. **The way back, rehearsed.** Main is stopped, the saved cache entries are
    restored, and 1.5.1+7497.load-once is started on the same scratch stores
    and state. It runs ten clean ticks.
13. **The lane reaches the city's processes.** With the lane on, the
    supervisor's orders, its sessions and their hooks carry the variable.

The short form before a weekly delivery is checks 1, 3, 8 and 9, and the
others where the week's diff touches what they test.

### The two live stages

**Where the lane is set.** The lane is `GC_BEADS_PROXIED_NATIVE=1`. It is set
on the supervisor's unit through an optional environment file, which stage 1's
delivery adds to the unit in pentaxis93-nix-config. Turning the lane on or off
is one line in that file and a supervisor restart, with no rebuild and no
deploy. Every process the supervisor starts inherits it. A `gc` run from
outside the city, such as the operator's own shell, may run without it: once
reads agree, the two paths return the same beads, and every write goes
through bd in both, so a mix is safe. The metrics opt-out goes into the same
unit as fixed settings (`DO_NOT_TRACK=1`, `GC_DISABLE_USAGE_METRICS=1`), and
into the machine's environment.

Babbie's tmux servers outlive a supervisor restart, so a session already
running when the lane is turned on may keep its old environment, and its
hooks would read by the bd path. That is safe once reads agree, but it would
understate the gain. So stage 2's restart is followed by a check of the live
sessions' environment. Where they lack the variable, the plan sets it through
gc's own session environment, never by restarting a standing session without
the Mayor.

**Stage 1: main, the lane off.**

- Before it: part 1's reading has ended; the proving has passed; the pack
  cache entries main writes (check 10) and `packs.lock` are copied aside; the
  system generation to return to is recorded; the saved usage preference is
  set to disabled with gc's own opt-out.
- The delivery: the change merges in weforge-method; pentaxis93-nix-config
  takes it with the unit's environment file and the metrics settings; the
  Mayor deploys it (Babbie restarts), telling the liaison first. The pin
  follows as delivery has it.
- Its stop rules: more than one fatal exit of the supervisor in any 24 hours,
  or any exit that loses a session; a session that cannot claim, receive mail
  or a nudge, or run its hooks within their bound; a failure of stage 1 by its
  reading. Each takes the city back to 1.5.1. The Mayor acts on it at once, and
  the return then comes to the operator through the liaison, with its cause
  and what it would take to go forward again, since it undoes option 1 and the
  weekly following of main.

**Stage 2: the lane on.**

- It begins once stage 1's reading is judged and passes: the line goes into
  the file, and the Mayor restarts the supervisor.
- A single fatal exit of the supervisor is recorded and reported, and is not
  a stop.
- Its stop rules: more than one fatal exit in any 24 hours, or any that loses
  a session; any bead read seen to differ between the lanes; a storm of
  `head_moved` fallbacks (#9156), meaning more bd processes a tick than stage
  1 had, averaged over any hour. Each turns the lane off and comes to the
  liaison for the operator. If fatal
  exits go on with the lane off, stage 1's rule takes the city back to 1.5.1.
  A build without Green Tea (`GOEXPERIMENT=nogreenteagc`) is the first
  response to a heap fault, as a departure on the ledger. Every heap fault the
  city sees is reported on #9156 with what the city learned.

**The way back.**

- From stage 2 to stage 1: remove the line and restart the supervisor.
- From stage 1 to 1.5.1: a revert change in weforge-method, putting
  `nix/gascity.nix` and the series back as they stand today, delivered as
  usual. If it cannot wait for a merge, the Mayor first deploys the previous
  system generation, and the revert follows so that the pin and the build
  agree again. Before the 1.5.1 supervisor starts, the saved pack-cache
  entries and `packs.lock` are put back, and the lane's line is removed.
  Checks 11 and 12 are what make this a way back.

### The readings

Three readings, each by the pack's benchmark (`weforge-benchmark reading`),
at normal load, under city-performance's sampling rule: at least 60 minutes,
every tick, at least 100 samples of each cheap call and 30 of the capacity
card and the hook pair.

- **R0, the baseline**: part 1's reading on 1.5.1+7497.load-once, reused.
- **R1**: stage 1, main with the lane off.
- **R2**: stage 2, the lane on.

Beside each reading the move records: the supervisor's bd processes a tick,
reads and writes apart (the benchmark's counts and upstream's bd trace); the
wake orders' runs and timeouts; `spawn-storm-detect`'s runs and failures;
every order's failures; the supervisor's fatal exits; `head_moved` fallbacks
and #9206's by-id forks; and whether the metrics spool was written.

**Stage 1 passes, against R0,** when:

- every timed measure's median is at most 1.2 times R0's, and the hooks have
  no more timeouts than R0's;
- the tick's median is at most R0's;
- the supervisor's bd processes a tick are at most R0's;
- `wake-crashed` and `wake-closed` time out on no run;
- `spawn-storm-detect` fails on no run;
- the supervisor has no fatal exit, every session works, and the spool stays
  unwritten.

**Stage 2 passes, against R1,** when:

- the supervisor's bd reads average at most 3 a tick, and all its bd
  processes at most 30 a tick (the trial had 22, all writes);
- the tick's median is at most 60% of R1's, and its p95 at most R1's. The
  trial's tick work fell to 44%; live sessions add work the trial had none
  of, hence the margin;
- every other timed measure's median is at most 1.2 times R1's, and the hook
  pair's p95 at most R1's;
- one read-only comparison on the live stores, run once during the reading
  with the Mayor's leave, of check 1's commands, lane on and lane off, shows
  no difference;
- no fatal exit, by stage 2's rule. `head_moved` fallbacks and #9206's forks
  are counted and reported, with no figure, since they are upstream's to fix.

**What the move achieved** is a finding for the report, not a gate: R2
against R0, the tick's median and the supervisor's bd processes a tick. The
design expects the tick's median at most half of R0's and the bd processes a
tick at most a fifth. If both stages pass and R2 falls short of either, the
city stays on the move and the shortfall goes to the operator with the
record. city-performance's own bar, the tick's p95 within 75% of the patrol,
is reported beside it as the arc's.

**Each weekly delivery** takes the benchmark's triggered reading of its new
deploy side, judged against the previous side by the 1.2-times rule and the
counts. A week that fails it is turned back to the previous week's build and
recorded.

**The report.** R1 and R2 are committed to `docs/evidence/` as one record,
with what each stop rule saw, and reported to the liaison for the operator.

### The records

- **ADR 0035, amending ADR 0034.** ADR 0034 has the series built against a
  release's tag and returning to a release's own build once every patch
  retires. ADR 0035 has it built against a commit of upstream main, rebased
  weekly, with the return to releases the operator's when a release carries
  the lane and every patch. ADR 0034 says a fork is revisited at the series'
  first rebase, judged by its cost; this is that rebase. ADR 0035 records its
  cost and keeps the series, since a fork would be a repository to deliver for
  the same patches. Three weeks of conflicting rebases in a row reopen the
  question, and it comes to the operator through the liaison with the
  recorded costs, since a fork is theirs.
- **weforge-commons.** Its ADR 0025 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) puts
  Gas City in the definition's pinned set, and says a release is a tag on a
  revision Babbie has run. A pinned main commit stays a pin, so this change
  cites ADR 0025 and proposes no new record there.
- **[The ledger of departures](../../upstream/departures.md).** #7497's row
  retires. The load memo's row stays, rebased. New rows: `native-reads`,
  retired by upstream's fix of #9385; `7835`, retired by its merge; a
  `spawn-storm-detect` fix, if one is carried; and the build itself, Gas City
  built from upstream main rather than a release, for the operator's reasons
  of 2026-11-21 and 2026-11-22, retired by the operator's choice to return to
  releases.
- **city-performance's plan.** The first part of this change's plan revises
  [city-performance's plan](../plans/2026-11-21-city-performance.md) by the
  operator's decision of 2026-11-21. Part 3 shrinks to Task 3.1 and its write
  sites, Tasks 3.4, 3.6 and 3.8, with a new site for the completion sweep's
  metadata stamps; each is rebuilt on the main series and derived only after
  stage 2 is judged. Part 8 is dropped, and R1 and R2 time what it would have
  fixed, #9091's pin and #6063's reader, through the counts and the
  `gc events` measures.
- **Upstream.** Nothing is filed by a session. The plan prepares the
  `native-reads` patch as a pull request for #9385, anything found on
  `spawn-storm-detect`, a comment on #9156 for any heap fault the city sees,
  and the three comments drafted in the trial's record (#9206, #9156, #9173).
  The Mayor posts each, under the operator's standing decision on upstream
  filings.

## Constraints

- **The live city keeps working.** Every experiment runs in a scratch city or
  on copies of the stores. Anything that restarts the controller, a store or a
  standing session goes to the Mayor first, and the liaison is told before
  each deploy.
- **The readings stay apart.** No heavy build, suite, benchmark or
  weforge-infra VM test runs on Babbie while a reading runs, nor before part
  1's reading has ended.
- **Nothing outward.** Usage metrics stay off. Nothing is filed upstream by a
  session.
- **Public text** holds nothing private: no credential, no store ID, nothing of
  the operator's own record.

## Left to the Mayor

- When each stage opens, each restart and each deploy, and telling the
  liaison before each.
- The proving's scratch cities, and the weekly rebase's day and heavy work,
  outside readings.
- The read-only comparison on the live stores during R2.
- Setting the saved usage preference to disabled before stage 1.
- Each upstream filing the plan prepares.

## Left to the plan

- The main commit that stage 1 takes: the newest commit at the plan's first
  rebase that passes the proving.
- The cause of `spawn-storm-detect`'s rejection, and where its fix lives.
- The environment file's path and form in the unit, and the way a live
  session's environment is given the lane.
- The scratch hub for the bridge, and the bead for the write-beside check.
- How the event log of the live log's size is had for check 6 without copying
  anything private out of the scratch tree.
- The weekly rebase's procedure, its bead and the record of its cost.
- city-performance's plan, revised.

## Not this change's

- When it opens, which is the Mayor's.
- Upstream's fixes of #9206's forks and #9156's demotions.
- The wake-up nudge fault, filed as lost-wakeup-alarm and
  acknowledged-crossings; the move is judged neither by it nor so as to hide
  it.

## Inputs

- The handover, revised 2026-11-21.
- [The trial's record](../../evidence/2026-11-city-performance-proxied-native.md),
  its "What breaks" and "Limits".
- [city-performance's spec](2026-11-21-city-performance-design.md) and
  [plan](../plans/2026-11-21-city-performance.md), parts 1, 3 and 8.
- [The ledger of departures](../../upstream/departures.md), ADR 0034, and
  weforge-commons ADR 0025.
- Upstream #9385, #9206, #9156, #9173 with #7835, #9091 and #6063, read on
  2026-11-22; main at `e3a0d1b31` (2026-11-22T00:05Z).
