# gc-main-lane: the city runs a Gas City built from upstream main, with the proxied-native lane on

Date: 2026-11-22. Status: approved on 2026-11-22 by the liaison as envoy,
read whole, under the operator's standing decision of 2026-11-19. It was written in an envoy brainstorm, with the liaison in the
operator's chair: the liaison took each question and each section before the
next, answered as envoy where the operator's decisions answer, and carried to
the operator what only they hold. Each answer is recorded on the brainstorm's
task. It was then reviewed by the outside eye, a fresh reader on another
provider's model, and by a second reader on Claude Opus; what each changed is
recorded on the brainstorm's task.
Outcome: stage 1 failed its gate, the city went back to 1.5.1 on 2026-11-25,
and stage 2 was not taken; the move was not made
([the record](../../evidence/2026-11-gc-main-lane-readings.md)).
Home: weforge-method, with one change in pentaxis93-nix-config.
Slug: `gc-main-lane`. A change of its own in city-performance's arc.

The timed reading this design judges by left the repository with
city-performance, as did the watch's rule for lane fallbacks. Both are in history
at commit `e51473bd` ([the record](../../evidence/2026-12-city-performance-end.md)).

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
| Where the read-divergence fix lives | A patch of the city's own, with a conformance test; the Mayor posts it upstream as a pull request. The liaison, from the operator's decision of 2026-11-20. | Waiting for upstream's fix: an unknown date. The update time alone: the lane would still change what the city reads. |
| How usage metrics are held off | The opt-out in the supervisor's unit and the machine's environment, and the saved preference set to disabled. The environment's part is the liaison's default; the preference is the operator's. | The environment alone: a `gc` run without that environment would collect. The preference alone: a reset state directory turns it back on unseen. |
| The supervisor's heap fault on Go 1.27.4 (#9156) | Go on with a stop rule; any fault seen is reported on #9156. The liaison, within option 1. | A build without Green Tea: a form upstream does not ship, kept as the first response. Waiting for Go 1.28: months on an unproven lead. |
| How the move is staged | Two stages on one build: main with the lane off, then the lane on. The liaison, from the decisions of 2026-11-20 to understand first and to understand the cause. | One stage: main's hazards and the lane's would arrive together and could not be told apart. A standing canary city: spends capacity and loads Babbie during the readings. |
| #7835 | Carried until upstream merges it. The liaison: upstream's own ready fix, which upstream names as the lane's condition. | Leaving it: the trial's test of #9173 was inconclusive, and one-shot commands could stop a zombie proxy's server. |
| The version's name | A pre-release of the patch release after main's newest tag. The liaison asked that nothing comparing gc's version flip; nothing compares it with a floor. | A pre-release of 1.5.1: it sorts below 1.5.1. |
| Stops, and what the move achieved | The stage gates are the design's. A stop at either stage comes to the operator through the liaison, with its cause and what it would take to go forward. What the move achieved is a finding, not a gate. The liaison, from the decisions of 2026-11-20 that set no figure in advance. | Gating the move on R2 against R0: a figure set in advance, which the operator declined for the arc. |
| Three conflicting rebases in a row | They reopen the fork question, which comes to the operator through the liaison with the recorded costs, since a fork is theirs. The liaison. | |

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
  a default-on rollout; main has the same switch, and counts a pre-release as
  a canary, also official. The account's saved preference reads enabled, and
  the live supervisor's environment carries neither opt-out. Nothing shows
  anything sent: the spool holds nothing newer than 2026-11-05, and no upload
  ever succeeded. The Mayor was told on 2026-11-22.
- **#9156's second half is a main-move hazard.** Another city's supervisor,
  on a build with Go 1.27.4 and the lane on, died seven times in four days
  with `fatal error: found pointer to free object`. Its reporter's lead is a
  Go runtime fault fixed only for Go 1.28, unproven. Main requires Go 1.27.4.
  Babbie's supervisor, on Go 1.26.10 with the lane off, has logged no such
  fault since 1 November. Both toolchains run the Green Tea collector by
  default (`internal/buildcfg`), so that clean record is of 1.26.10's runtime
  and the lane-off code, not of another collector.
- **The divergence is wider than the trial saw.** Besides the update time,
  P2 and the metadata sender, `beadFromNativeIssue` does not truncate
  `CreatedAt` to seconds as BdStore's `toBead` does, and sets no `IsBlocked`,
  which upstream fills for a caching store
  (`enrichReadyProjectionForCache`) and which demand's stale-stamp check and
  the awake bridge read. An earlier draft pull request upstream, #6693, sets
  `UpdatedAt` at full precision, where `toBead` truncates it. (Corrected on
  2026-11-22 from the plan's cold review of the upstream drafts: `Ref` and
  `Needs` are absent from bd's JSON too, and `ParentID`'s two rules give the
  same result.)
- **`spawn-storm-detect` also reads the update time** the lane drops, beside
  rejecting `gc ready --unassigned`'s output on main in both lanes.
- **The wake orders do not read by `--since`.** `weforge-wake` reads with
  `gc events --watch --after <seq>`, so #6063's rewrite of the `--since`
  reader is not shown to cover them.
- **The benchmark cannot tell the stages apart as it stands.** Its deploy side
  is `gc version`'s first line with the pack's pin, which a lane change does
  not touch; its tick is every cycle in the reconciler's trace, and on main
  the trace also holds the orders lane's and pokes' cycles; and a reading
  keeps no count of bd processes.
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
- `native-reads`, new: the read-divergence fix. It makes the native
  conversion return the same `Bead` as BdStore's for every field, those the
  trial saw and those found here, and its conformance test reads one set of
  fixtures through both leaves and compares the whole `Bead`: molecule steps,
  blocked beads, wisps, closed beads, P2 beads and messages whose sender is in
  their metadata.
- `7835`, new: upstream's pull request, carried until it merges.
- A fix for `spawn-storm-detect`, if the proving finds its cause in Gas City's
  code.

**The version.** At each rebase the base is the patch release after main's
newest reachable tag, so `gc version` reports, today,
`1.5.2-main.<commit date>+<series>`, such as
`1.5.2-main.20261122+load-once.native-reads.7835`, with main's commit in the
commit field. It sorts above the last release and below the next. Nothing
compares the version with a floor, so the order is for readers.

**The routine.** `nix/gascity-series.sh` keeps its three verbs, taking the
source from the flake as it already does. At each new base the suite runs on
main without the series and on main with it.

- The series must add no failure to main's own.
- Main's own failures are compared with the previous qualified base's. Each
  new one is investigated and either entered in the baseline, one line with
  its reason (an environment the routine lacks, a test that fails at random),
  or it fails the rebase.
- A named set of tests must pass whatever the baseline says: the build's
  subset in `nix/gascity.nix`, and the packages of claims, hooks, demand,
  mail, orders, sessions, the proxied and native stores and the event log.
- The build's subset is checked at each rebase, since upstream renames tests,
  and each new patch's tests join it.

**The weekly rebase.** Once a week the series is rebased onto main's newest
commit, run through the routine, built, and proved in a scratch city by
[the proving](#the-proving)'s weekly form; then it is a delivery like any
other, the Mayor's. The weekly rebase starts only after stage 2 has its
judged reading.

- A week is not delivered when its rebase conflicts beyond what the patches'
  own intent settles, fails the routine, or fails a check of the proving.
- A week is not delivered, and goes to the operator through the liaison, when
  it raises main's bd floor (`deps.env`) or the beads library's version, or
  when its proving finds a change to the stores' schema: each touches the
  stores the way back reads. A week that changes only the Go version is a
  delivery like any other, since 1.5.1's closure is kept by its GC root,
  unless its proving finds that it changes something the way back reads.
- A week not delivered leaves the city on its build. The failure is recorded
  on a bead, and an upstream fault goes to the Mayor's filing. Two skipped in
  a row go to the liaison.
- Each week's cost (conflicts, patches reworked, hours) is recorded on its
  bead. Three conflicting rebases in a row reopen the fork question, which
  comes to the operator through the liaison with the recorded costs.
- Babbie restarts at each weekly deploy. Its sessions survive, since the
  supervisor's unit kills only itself and preserves sessions on its signal;
  the Mayor plans the restart as native-continuity's practice has it.

**How long it follows main.** Weekly, until the operator decides otherwise.
When a tagged release carries the lane and every patch the city carries,
whether to return to releases goes to the operator then.

**The release.** It ships a weekly build Babbie has run, in the configuration
Babbie runs, after that build has run on Babbie for at least seven days with
no stop rule firing. Installs take the lane through the factory's wrapper,
which sets `GC_BEADS_PROXIED_NATIVE=1` by default once stage 2 has passed, as
it already sets the metrics opt-out. Qualifying the release is the release
epic's.

### Keeping readings, deploys and lane changes apart

A reading judges one configuration. Four things change the configuration: a
deploy, a lane change, a move of the pack's pin, and the start-up sweep that
follows a restart. So they are kept apart by one rule, which the plan writes
into `docs/delivery.md`:

- **The side names the configuration.** The benchmark's deploy side becomes
  `gc version`'s first line, the pack's pin, and the lane as the supervisor's
  environment file sets it. A reading records the side at its start and at
  its end; a reading whose side changed is kept, marked not judged.
- **A change suspends the trigger.** Before a deploy or a lane change, the
  Mayor suspends the benchmark's order and confirms that no reading holds the
  lock, reading the lock over ssh where the deploy runs from Oreb or Mani. The
  order is resumed once the change has settled: the supervisor is up, its
  start-up completion sweep has ended, and `gc weforge-method pin --check`
  prints `level:`. Its next run then takes the new side's reading.
- **An emergency does not wait.** A stop rule's action ends a running reading,
  which is kept, marked not judged.
- The heavy work of a rebase (the suite, the build, the scratch city) and
  weforge-infra's VM tests on metal-1 never run while a reading runs. The
  Mayor schedules them, and chooses the rebase's day so that its deploy does
  not fall on the week's other readings, such as gylf's.

### The proving

Before each live stage, and in its weekly form before each weekly delivery,
the build is proved in a scratch city on Babbie, built by step 0's scripts from
copies of the five stores restored from the live backups, with its own
`GC_HOME`, supervisor, ports and remotes. Each check has a pass condition, and
a stage waits until each passes. The Mayor schedules the proving outside
readings.

**Its safety contract.** Step 0's safety checks hold, adapted in three named
ways and no others: one new session may start, made for the proving and
bounded by a pool of one, while every copied session stays closed; the bridge
publishes only to a hub inside the scratch tree; and the variables the proving
sets are named in its notes (the lane, the metrics opt-out, the scratch
`GC_HOME`), with every live `BEADS_*` and `GC_*` variable unset as before.
Raw artifacts (traces, readbacks, listings, logs) stay in the scratch tree.

1. **Reads agree** (the first condition's test). With no supervisor running,
   `gc ready --json`, `gc mail inbox --json`, `gc session list --json`,
   `gc convoy list --json` and `gc order list --json`, lane on and lane off,
   agree field by field for each id, over stores that hold every case of
   `native-reads`' fixtures, and the lane's verdicts show each scope served
   natively.
2. **The bridge** (the third condition). The bridge's sync runs to the scratch
   hub with the lane on while the supervisor runs; its push and tidy succeed,
   and its mode check still sees `proxied-server`.
3. **A write beside the supervisor** (the fourth condition). With the
   supervisor running and the lane on, and the scope's verdict showing it
   served natively, a bd process outside `gc` changes a bead's title, its
   status, a metadata key and its priority to 2. The supervisor's long-lived
   handle, read through its API every 5 s, shows each change within one
   patrol interval, and over the three patrol intervals after it never shows
   the old value. The same holds the other way: a write through `gc`, read
   back by bd.
4. **A live session.** The proving's session claims a small bead, works it and
   closes it. Mail and a nudge reach it, and its hook pair runs inside its
   bound. A second case starts two in-progress molecules, and the newer is
   picked: this is the decision that read the missing update time.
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
7. **The lane's verdicts.** Each scope's admission verdict is read, from
   `gc doctor` or, where doctor does not finish within its bound, from the
   supervisor's own log of its opens; a doctor that does not finish is also
   traced and filed. The check passes only when every scope's verdict is read.
8. **Metrics.** With Babbie's environment and the saved preference disabled,
   no `gc` process writes to the metrics spool over the whole proving: the
   supervisor, its orders, and the proving session's hooks.
9. **The counts.** [Delivery](../../delivery.md)'s step for a Gas City bump:
   the benchmark's counts in a scratch city on the new build, compared with the
   last kept counts.
10. **The embedded packs.** Main serves its embedded core and bd packs whatever
    commit the lock pins, and writes them under the cache entry for the lock's
    1.5.1 commit, so a binary can change the city's formulas and orders with no
    pin moving. The proving records the digest of each embedded pack's
    content, and when it changed since the last qualified build it runs
    delivery's steps for a pin move as if the pin had moved: `gc lint`, `gc
    import install` and the two `formulas-win` checks in a scratch copy, the
    re-read of the pack's shadows and copies, and the route audit.
11. **What the pack parses.** The pack's programs that read `gc`'s output run
    against the build: the close sweep, the wake, the bridge, the pin, the
    capacity card, the benchmark and the doctor checks. A changed output shape
    fails the check.
12. **What main leaves behind.** Every write main makes outside the stores'
    rows is inventoried, by a listing with digests, before and after, of
    `GC_HOME` and the city's `.gc`: the session and supervisor state, the pack
    cache, the event log's form and the order cursors. Each change is named
    with whether 1.5.1 reads it. Dolt's schema diff of each store must be
    empty.
13. **The way back, rehearsed with work in flight.** With the proving's
    session holding a claimed bead, an unread mail and a queued nudge, and an
    order mid-run, main is stopped; the saved cache entries and the gascity
    core and bd entries of `packs.lock` are restored, and
    1.5.1+7497.load-once is started on the same scratch stores and state. It
    runs ten clean ticks, the session's bead, mail and nudge are delivered and
    closed, and the order's run completes or is retried once.
14. **The lane reaches the city's processes, and leaves them.** With the lane
    on, the supervisor's orders, the proving session and its hooks carry the
    variable; after the lane is turned off by the way back's procedure, none
    does.

**The weekly form.** Checks 1, 3, 8 to 13, and the others where the week's
diff touches what they test, each judged on the diff's files.

### The two live stages

**Where the lane is set.** The lane is `GC_BEADS_PROXIED_NATIVE=1`. It is set
on the supervisor's unit through an optional environment file, which stage 1's
delivery adds to the unit in pentaxis93-nix-config. Turning the lane on or off
is one line in that file and a supervisor restart, with no rebuild and no
deploy. The variable reaches what the supervisor starts, its sessions among
them through gc's passthrough of `GC_` variables. A `gc` run from outside the
city, such as the operator's own shell, may run without it. Once reads agree,
the two paths return the same beads, and every write goes through bd in both,
so a mix is safe. The metrics opt-out goes into the same unit as fixed
settings (`DO_NOT_TRACK=1`, `GC_DISABLE_USAGE_METRICS=1`), and into the
machine's environment.

**Standing sessions.** Babbie's tmux servers outlive a supervisor restart, so
a session already running keeps the environment it had. After every lane
change, on or off, the live sessions' environment is checked, and where it
does not match the file, the plan sets it through gc's own session
environment, never by restarting a standing session without the Mayor. A lane
change is complete only when that check passes; until then a stop is not
complete, and the Mayor finishes it.

**The stop rules.** One table governs both stages and every week after them.
A rule is watched continuously by the benchmark's watch, from the files the
city writes (the controller's trace and the supervisor's journal), and fires
to the Mayor, who acts on it at once; the action then comes to the operator
through the liaison with its cause and what it would take to go forward
again.

| Rule | Line | Action at stage 1 | Action at stage 2 and after |
| --- | --- | --- | --- |
| The supervisor's fatal exits | two in any 24 hours, three in any 7 days, or any that loses a session; a single one is recorded and reported, and a heap fault is reported on #9156 | back to 1.5.1 | the lane off; if exits go on with it off, back to the last build that ran clean, or to 1.5.1 |
| The tick's liveness | no tick cycle completes in three patrol intervals | back to 1.5.1 | the lane off |
| Sessions | a session that cannot claim, receive mail or a nudge, or run its hooks within their bound | back to 1.5.1 | the lane off |
| Reads | any bead read seen to differ between the lanes | | the lane off |
| The lane's fallbacks | `head_moved` and other fallbacks to the bd path, from the supervisor's journal, more than ten in any hour, or a scope served by bd for an hour | | the lane off |
| Metrics | anything written to the metrics spool | the lane's state kept; the opt-out mended at once | the same |
| A failed or missing reading | a stage's reading that fails its gate | back to 1.5.1 | the lane off |

A reading that cannot be judged (off normal load, its side changed) is no
failure: the stage waits, and the Mayor arranges another. At either stage the
forward path offered to the operator after a heap fault includes a build
without Green Tea (`GOEXPERIMENT=nogreenteagc`), a departure on the ledger.

**Stage 1: main, the lane off.**

- Before it: part 1's reading has ended; the proving has passed; the pack
  cache entries main writes (check 10) and the gascity core and bd entries of
  `packs.lock` are copied aside; 1.5.1+7497.load-once's closure is kept by a
  GC root on Babbie, and its system generation recorded; the bd counts of the
  live city on 1.5.1 are taken (C0, under [the readings](#the-readings)); the
  saved usage preference is set to disabled with gc's own opt-out.
- The delivery: the change merges in weforge-method; pentaxis93-nix-config
  takes it with the unit's environment file and the metrics settings; the
  Mayor deploys it (Babbie restarts), telling the liaison first. The pin
  follows as delivery has it.

**Stage 2: the lane on.** It begins once stage 1's reading is judged and
passes: the line goes into the file, the Mayor restarts the supervisor, and
the standing sessions' check follows.

**The way back.**

- From stage 2 to stage 1: remove the line, restart the supervisor, and clear
  the variable from the standing sessions by the same check.
- From stage 1 to 1.5.1: a revert change in weforge-method, putting
  `nix/gascity.nix` and the series back as they stand today, delivered as
  usual. If it cannot wait for a merge, the Mayor first deploys
  1.5.1+7497.load-once's kept system generation, and the revert follows so
  that the pin and the build agree again. Before the 1.5.1 supervisor starts,
  the saved pack-cache entries and the gascity core and bd entries of
  `packs.lock` are put back, and the lane's line is removed. The WeForge
  pack's own pin is not moved back: its programs are unchanged by the move.
- From a weekly build to the week before: the same revert of `nix/`, to the
  previous week's series, delivered the same way.
- Checks 12 and 13 are what make each of these a way back, and they run every
  week, so the return to 1.5.1 is rehearsed against each build the city runs.

### The readings

**The instrument.** Each reading is the pack's benchmark
(`weforge-benchmark reading`), at normal load, under city-performance's
sampling rule: at least 60 minutes, every tick, at least 100 samples of each
cheap call and 30 of the capacity card and the hook pair. The plan changes the
benchmark in three ways before R1:

- its deploy side names the lane, as above;
- its tick is the controller's tick cycles, of whatever trigger, read by
  their phase in the trace, with the patrol-only figure and the mix of other
  cycles recorded beside it (the liaison's reading as envoy on 2026-11-22,
  since patrol cycles alone come minutes apart on main and poke ticks do the
  same work); on main the
  orders lane runs off the tick, so each reading also reports the orders
  lane's passes, their count and time, beside the tick;
- it records the supervisor's bd processes per minute over the run, reads
  and writes apart by the bd verb in each process's arguments (`list`, `show`,
  `query`, `dep list` are reads; `create`, `update`, `close`, `delete` and the
  rest are writes), from the process ledger it already keeps. A count per
  minute, not per tick, since the live tick runs past its patrol.

**The readings.**

- **R0, the baseline**: part 1's reading on 1.5.1+7497.load-once, reused for
  its timed measures. It holds no bd counts, so **C0**, a count of the live
  supervisor's bd processes by the benchmark's ledger over 60 minutes at
  normal load, is taken on 1.5.1 before stage 1, with the Mayor's leave. It
  reads `/proc` only. R0's tick includes order dispatch, which 1.5.1 runs on
  the tick; the comparison with R1's tick says so.
- **R1**: stage 1, main with the lane off.
- **R2**: stage 2, the lane on.

Beside each reading the move records: the wake orders' runs and timeouts;
`spawn-storm-detect`'s runs and failures; every order's failures; the
supervisor's fatal exits; `head_moved` and other fallbacks, and #9206's
by-id forks; and whether the metrics spool was written.

**Stage 1 passes, against R0 and C0,** when:

- every timed measure's median is at most 1.2 times R0's, and the hooks have
  no more timeouts than R0's;
- the tick's median is at most R0's tick median;
- the supervisor's bd processes per minute are at most C0's;
- `wake-crashed` and `wake-closed` time out on no run;
- `spawn-storm-detect` fails on no run;
- no stop rule fired over the reading, and the spool stays unwritten.

**Stage 2 passes, against R1,** when:

- the supervisor's bd reads per minute are at most a tenth of R1's, and all
  its bd processes per minute at most a third of R1's (in the trial, reads
  fell to none on the tick and all processes from 164 a tick to 22);
- the tick's median is at most 60% of R1's, and its p95 at most R1's;
  the trial's tick work fell to 44%, and live sessions add work the trial had
  none of, hence the margin;
- every other timed measure's median is at most 1.2 times R1's, and the hook
  pair's p95 at most R1's;
- the read-only comparison on the live stores, run once during the reading
  with the Mayor's leave, of check 1's commands, lane on and lane off, agrees
  for every id whose update time, as bd reads it, is the same in both runs;
- `wake-crashed`, `wake-closed` and `spawn-storm-detect` fail on no run, and
  the spool stays unwritten;
- no stop rule fired over the reading. A single fatal exit fails the stage's
  reading, though by itself it is no stop. `head_moved` fallbacks and #9206's
  forks are counted and reported.

**What the move achieved** is a finding for the report, not a gate: R2
against R0 and C0, the tick's median and the supervisor's bd
processes per minute. The design expects the median at most half of R0's
tick and the bd processes at most a fifth of C0's. If both stages pass and R2
falls short of either, the city stays on the move and the shortfall goes to
the operator with the record. city-performance's own bar, the tick's p95
within 75% of the patrol, is reported beside it as the arc's.

**Each weekly delivery** takes the benchmark's triggered reading of its new
side, judged twice: against the previous side by the 1.2-times rule, and
against R2 itself, the fixed reference, by the same rule, with the bd counts
at most 1.2 times R2's. A week that fails either is turned back to the
previous week's build by its revert, and recorded.

**The report.** R1 and R2 are committed to `docs/evidence/` as one record,
with what each stop rule saw, and reported to the liaison for the operator.
The record holds aggregates and examples chosen for it: counts, times and
verdicts, and no bead's content. Before it is committed it passes the pack's
`weforge-evidence-check` and a reading for store IDs, private paths, command
arguments and record text. The same holds for each upstream filing.

### The records

- **ADR 0035, amending ADR 0034.** ADR 0034 has the series built against a
  release's tag and returning to a release's own build once every patch
  retires. ADR 0035 has it built against a commit of upstream main, rebased
  weekly, with the return to releases the operator's when a release carries
  the lane and every patch. ADR 0034 revisits a fork at the series' first
  rebase onto a new upstream release, judged by its cost. Main is the series'
  first new base, so this rebase stands for that one. ADR 0035 records its
  cost and keeps the series, since a fork would be a repository to deliver for
  the same patches, and names the weekly rebases' cost as the measure from now
  on: three conflicting rebases in a row reopen the question, for the
  operator.
- **weforge-commons.** Its ADR 0025 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) puts
  Gas City in the definition's pinned set, and says a release is a tag on a
  revision Babbie has run. A pinned main commit stays a pin, and the release
  ships the configuration Babbie runs, so this change cites ADR 0025 and
  proposes no new record there.
- **[The ledger of departures](../../upstream/departures.md).** #7497's row
  retires. The load memo's row stays, rebased. New rows: `native-reads`,
  retired by upstream's fix of #9385; `7835`, retired by its merge; a
  `spawn-storm-detect` fix, if one is carried; and the build itself, Gas City
  built from upstream main rather than a release, for the operator's reasons
  of 2026-11-21 and 2026-11-22, retired by the operator's choice to return to
  releases.
- **city-performance's plan.** The first part of this change's plan revises
  city-performance's plan (in history at commit `e51473bd`, with its spec) by the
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
  each deploy. The live city is only read: C0 and the comparison during R2,
  each with the Mayor's leave.
- **The readings stay apart**, by [the rule above](#keeping-readings-deploys-and-lane-changes-apart),
  and nothing heavy runs on Babbie before part 1's reading has ended.
- **Nothing outward.** Usage metrics stay off. Nothing is filed upstream by a
  session.
- **Public text** holds nothing private: no credential, no store ID, nothing of
  the operator's own record, and raw artifacts stay in the scratch tree.

## Left to the Mayor

- When each stage opens, each restart and each deploy, telling the liaison
  before each, and suspending and resuming the benchmark's order around each.
- The proving's scratch cities, and the weekly rebase's day and heavy work,
  outside readings.
- C0, and the read-only comparison on the live stores during R2.
- Setting the saved usage preference to disabled before stage 1.
- Each upstream filing the plan prepares.

## Left to the plan

- The main commit that stage 1 takes: the newest commit at the plan's first
  rebase that passes the proving.
- The cause of `spawn-storm-detect`'s rejection, and where its fix lives.
- The environment file's path and form in the unit, and the way a standing
  session's environment is set.
- The benchmark's three changes, and the watch's added rules.
- The scratch hub for the bridge, the bead for the write-beside check, and
  the fixtures that cover `native-reads`' cases.
- How the event log of the live log's size is had for check 6, inside the
  scratch tree.
- The named tests that must pass whatever the baseline says.
- The weekly rebase's procedure, its bead and the record of its cost, and the
  lines it writes into `docs/delivery.md`.
- city-performance's plan, revised.

## Non-goals

- When it opens, which is the Mayor's.
- Upstream's fixes of #9206's forks and #9156's demotions.
- The wake-up nudge fault, filed as lost-wakeup-alarm and
  acknowledged-crossings; the move is judged neither by it nor so as to hide
  it.
- Qualifying the factory release, which is the release epic's.

## Inputs

- The handover, revised 2026-11-21.
- [The trial's record](../../evidence/2026-11-city-performance-proxied-native.md),
  its "What breaks" and "Limits".
- city-performance's spec and plan, parts 1, 3 and 8 (in history at commit
  `e51473bd`).
- [The ledger of departures](../../upstream/departures.md), ADR 0034,
  [delivery](../../delivery.md), and weforge-commons ADR 0025.
- Upstream #9385, #9206, #9156, #9173 with #7835, #9091 and #6063, read on
  2026-11-22; main at `e3a0d1b31` (2026-11-22T00:05Z); the trial's source at
  `9ba0ebde1`.
