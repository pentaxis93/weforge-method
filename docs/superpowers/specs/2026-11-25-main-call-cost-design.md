# main-call-cost: why upstream main ran the city slower than 1.5.1

Date: 2026-11-25, revised 2026-11-26. Status: approved by the liaison as
the operator's envoy on 2026-11-26 at 17:03Z, under the operator's standing
decision, after one revision from the operator's outside review. It was written in an envoy brainstorm, with the
liaison in the operator's chair. The liaison took each question and each
section before the next, and approved every section. It answered as envoy
where the operator's decisions answer, and would have carried to the operator
anything only they hold; nothing needed carrying. The operator then reviewed
the spec from outside, and the liaison triaged that review as envoy; this
revision takes what it took. Each answer is recorded on the brainstorm's
task.
Home: weforge-method, beside gc-main-lane's records.
Slug: `main-call-cost`. The follow-up of gc-main-lane's stage 1.

## Intent

gc-main-lane's stage 1 ran the live city on a build of upstream Gas City main
with the city's series, and its gate failed twice: in R1 and in the repeat that
the operator allowed as its last reading
([gc-main-lane's design](2026-11-22-gc-main-lane-design.md#the-readings)). On
main, the per-call probes ran 1.4 to 2.4 times R0's medians, the tick's median
rose from 37.2 s to 47 and 48 s, and the supervisor made 283 to 292 bd processes
a minute against C0's 217. The core order `nudge-on-route` timed out on about
one run in four, where on 1.5.1 it never failed. A routed step waited 15 minutes
for a session. A claim closed a finished build skipped, twice. The city went
back to 1.5.1 on 2026-11-25.

Both readings ran on a busy host, at 11.5% and 13.2% steal against R0's 4.5%,
and with more claims than R0. Even bare `bd show`, which does not run `gc`,
read 1.72 times R0's in the repeat. So the readings cannot say how much of the
gap is main's and how much the host's.

This change finds each cause on a quiet machine, with main against 1.5.1, and
reports it where its fix belongs. It fixes nothing. Its output is a short
record for the operator of what main costs on a quiet machine and what each fix
would take, with the upstream reports prepared.

## The operator's decisions

- **Find the causes before any fresh stage 1** (2026-11-25 01:28Z, on
  gc-main-lane's epic). The operator opened the work that follows stage 1's
  failure: where main's extra per-call cost comes from (the binary's start,
  load-once, the event reads), and why main's `nudge-on-route` times out. The
  liaison's condition, taken with the decision: the measurements are taken on
  a quiet machine. The operator gave no reason beyond the choice.
- **The change's shape** (2026-11-25 03:36Z, on gc-main-lane's epic). The slug
  is `main-call-cost`. It also covers the step that waited 15 minutes for a
  session and the late claim that falsely failed a build's drain. Find and
  report only: each cause is named and reported, upstream or as a finding, and
  every fix becomes its own change. The reason, the liaison's, which the
  operator chose: the operator sees the causes before any code changes, and a
  fix that proves to be upstream's does not sit half-built in the city's
  series. An envoy brainstorm, with the spec held for the operator's outside
  review. A fresh stage 1, with its own reading, stays a separate decision of
  the operator's.
- Standing: upstream filings are posted by the Mayor without the operator
  reading them first, and anything out of the ordinary goes to the operator
  (2026-11-16). Usage metrics stay off (2026-11-22).

## How the design was cut

Each answer below is the liaison's as envoy, from the operator's record.

| Question | Answer | What was set aside, and why |
| --- | --- | --- |
| Where the quiet machine is | Babbie itself, the live city running on 1.5.1, the builds alternated call by call, CPU time beside wall time, steal gated per window. Three conditions: the 5% steal bound is the design's own, cited from the operator's figure of 2026-11-21 for its reason (a first user's own machine has close to no steal), and is not the operator's decision on this change; if no window passes, the hand brings that back to the liaison and does not stop; a cause a scratch city cannot produce is reported as such, not as absent. | Babbie with the live supervisor stopped: separation the design already has, bought with an outage nothing authorizes. Another machine: off the virtiofs paths stage 1 failed on, and the reference machine still waits on the operator's confirmation. |
| Which main is measured | The stage 1 commit, `ffd9f6b0c`, with the series as stage 1 ran it. Each cause is checked against upstream main's newest commit before its report is prepared. Where upstream has already fixed a cause, the record says so with the commit, and the cause is a finding for the operator, not an upstream report. | Newest main: it measures a build the city never ran and could lose the cause. Rebasing the series is the weekly rebase's work, which starts only once stage 2 is judged. Both: a second subject the brief does not ask for, in scarce windows. |
| The approach | Cause by cause, cheapest evidence first: read the code and name a hypothesis, take the narrowest measurement that tests it, and reproduce it in a scratch city only where it needs city-like load. A full replay is held back for any share left unexplained. Conditions: the record ends with the whole, measure by measure (see [The whole](#the-whole)); and where a cause is a change of behaviour rather than a cost, its report says whether upstream's rule is wrong (an upstream report) or the city's formulas meet a rule they must now follow (a finding for the operator and the Mayor). | Replay first: it imitates a live load a scratch city only approximates, at hours of windows. Profile first: it sees one cause of the four. |
| Section 1, the ground | As below, with one addition: none of the hand's heavy work runs while the benchmark times a reading of the live city. | |
| Section 2, the causes | As below, with two additions: each suspect the operator named for the per-call cost gets its own verdict; and if a terminal convoy is meant to end its workflows, the finding lists every formula in the city's packs that it reaches. | |
| Sections 3 and 4 | As below, as written. | |
| Section 5, the phases | As below, with one wording fix: nothing outward is posted by this change's hands, since the Mayor is a session too and posts the drafts. | |
| The liaison's whole reading | Two fixes: bare `bd show`'s live gap splits three ways, the host, the store server's load and `bd` itself, and the record attributes it so; and the reference machine's row says it waits on the operator. | |
| The operator's outside review, as the liaison triaged it (2026-11-26) | Taken, each placed below: windows gated on the guest's load as well as steal, with the scratch patrol stretched and CPU time the primary measure; the unexplained share a residual after shares estimated on their own, in log ratios; a real hour of events for cause 3; at most two scratch cities at once; a profile and a stock city behind any cost report, and upstream's intent read for cause 5; the inputs' beads, ledgers, traces and unit named; the probe set listed once, without the hook pair; the mended tmux shim; and the build's two phases, with the replay gate replaced. | Pairing builds at the same time within a round: on a quiet machine they would contend with each other, and calls alternated in a rotated order measure each build alone. |

## The first question: why the readings disagree

gc-main-lane's comparison of 24 November
([its record](../../evidence/2026-11-gc-main-lane-compare.md)) found main no
worse than 1.5.1 under one load. Stage 1 found it slower. The two do not
disagree, because they measured different things.

The comparison timed two measures, the session's hook pair and the wake's
event read, with the two builds side by side at nice 19 under load. On both,
main came out level: its faster server offset its slower client, whose start
was already 24% slower on `events --seq` at the comparison's lighter level.
Stage 1 held on those same two measures, as the comparison predicted: the hook
pair at 0.89 and 1.07 times R0's, `events --since` at 0.39 and 0.47 times. It
failed on measures the comparison never took: `gc version`, `gc bd show`,
`events --seq`, the tick and the bd counts. And it took them at different hours
from R0, at two and a half to three times R0's steal, with more claims.

So the comparison's method holds, and its finding stands for what it measured.
It had no quiet level and no per-call measures. The build confirms this
reading rather than assuming it: the quiet windows time `events --since`, the
comparison's event read, beside stage 1's measures, and from `events --seq` the
record says whether main's quiet client start matches the comparison's 24%,
and why if it does not. The comparison's hook pair is not timed again: it
needs a running session, which the windows forbid, and stage 1 held on it.

## Design

### The builds

The per-call cost is measured on four builds, two by two: v1.5.1 and main at
`ffd9f6b0c`, each bare, and each with the patches the city carried on it
(`1.5.1+7497.load-once.hook`, and stage 1's
`1.5.2-main.20261123+load-once.hook.native-reads.7835.spawn-storm`). The
city's 1.5.1 carries `load-once` too, so bare main against the city's 1.5.1
would mix upstream's change with the memo's. With four builds, upstream's
share is bare against bare, and the series' share is what each line's patches
change. Each build comes from weforge-method's `nix/` at the commit that built
it; the two bare ones come from the same expression without its patches.

The builds are timed a pair at a time, and no more than two scratch cities
run at once. The patched pair, the two builds the city ran, comes first: every
cause is read on it. The bare pair follows, for each probe on which main
regressed in the patched pair. No upstream report on a cost is drafted until
bare main has been timed against bare 1.5.1 on that probe.

### The ground

Babbie, with the live city on 1.5.1 untouched. Nothing deploys a main binary,
and nothing points the live supervisor at one.

The scratch cities live under one tree, `/var/mnt/scratch/main-call-cost/`, all
made from one restore of the live backups. Each has its own `GC_HOME`, ports
and tmux socket. The comparison's safety contract holds whole:

- every scratch process runs at nice 19;
- `benchmark` and `github-mirrors` are on the skip list;
- providers run only scripted sessions, which run no model;
- every copied session bead is closed in the copy;
- step 0's tmux shim is the proving's mended one, which reads a script that
  `tmux source-file` loads as it reads its arguments, so that main's way of
  starting a session meets it;
- step 0's pre-start and post-start checks run, the shim's probe of the
  script form among them;
- nothing reaches the live `GC_HOME`: every `gc`, even `gc version`, runs with
  a scratch `GC_HOME`, since the proving's `gc version` from a bare shell wrote
  into the live one;
- no `gc`, `bd` or `dolt` command runs against the live city, apart from the
  hand's notes on its bead, its mail, and a read-only `gc bd show` of the
  inputs' beads: gc-main-lane's epic and owner-merge's epic, with their
  comments.

The live city's files are only read, and each by a path named here, relative
to the city's root:

- its backups and its config;
- its event log, `.gc/events.jsonl`;
- stage 1's two reading files, with their ledgers, under
  `.gc/runtime/packs/weforge-method/benchmark/readings/`: R1's, started
  2026-11-24T19:31:49Z, and the repeat's, started 2026-11-24T22:41:52Z;
- the reconciler's trace for the main boot, under
  `.gc/runtime/session-reconciler-trace/segments/2026/11/24/` and `25/`, and
  the control dispatcher's trace logs beside it in `.gc/runtime/`;
- the supervisor's journal, from the user unit `gascity.service`
  (`journalctl --user -u gascity.service`).

### The windows

A window is a run of probe rounds. It counts when two things hold over it,
read from `/proc/stat` and `/proc/loadavg`:

- Babbie's steal is under 5%;
- the guest has room for a nice-19 probe: its busy share, less the probes'
  own CPU time, is under 60% of its ten CPUs, and its one-minute load is
  under 8. The live city runs at nice 0 and 53 to 71% busy, above the probes,
  so a window without room would time the live city's work, not the build.

Both bounds are the design's own. The steal bound is cited from the operator's
figure of 2026-11-21, set for another question: a first user's own machine has
close to no steal. The busy bound leaves four CPUs idle on the average, and the
load bound two.

The per-call probes run while the scratch cities are idle: their start-up
sweep is over, their orders are held and no session runs. An idle city's
patrol still reads its stores, about 164 `bd` processes a tick on the copies
of the five, so the scratch cities' `patrol_interval` is stretched past a
window's length while the probes run, and set back to the live city's 60 s
only for cause 2's idle tick, which is timed in gated windows of its own.
The trace shows whether a cycle ran inside a window; a window with one is not
counted.

Each round runs every probe on both builds of the pair, one call at a time, in
an order rotated from round to round, so that each build is measured alone.
Pairing the builds at the same moment was considered and set aside: on a
quiet machine the two would contend with each other. Each call records its
CPU time (user and system), its wall time and its config loads
(`GC_LOAD_COUNT`). For the per-call cost, CPU time is the primary measure,
since the host's other work moves it least, and wall time is read beside it.

A window that fails the gate stays in the raw logs and is not counted. If no
window passes in the span the plan sets, the hand brings that to the liaison:
stopping the city or using another machine would then be the operator's
choice. No window starts while a benchmark reading of the live city is being
timed. None of the hand's heavy work (the nix builds of `gc`, the scratch
restores, any test suite) runs while one is timed; when a reading is due is the
Mayor's to say, and the hand asks. In gc-main-lane's build the OOM killer took
a suite compile on Babbie, and the benchmark is on again for a reading of the
city on 1.5.1.

### The causes

The build runs in two phases, cheapest first.

The first phase needs no scratch city. It copies into the scratch tree the
journal of the main boot (2026-11-24 18:25Z to 2026-11-25 04:33Z), the live
event log's span over stage 1, stage 1's two reading files and the
reconciler's trace for those days, so that the live record cannot age out
under the work; the journal is kept for 14 days. Then it reads the two lines'
code for each cause, times `gc version` on the four builds in gated windows
(it loads no city, so it needs none), reads the live ledgers and traces for
causes 2 and 4, and reads upstream's intent for cause 5 and the city's
formulas for its list.

The second phase runs the scratch pairs, as [the builds](#the-builds) order
them, in the gated windows.

The probe set, named once here, which every scratch window times whole:
`gc version`, `gc bd show`, `gc events --seq`, `gc events --since`, the
capacity card, and bare `bd show`, which runs no `gc`.

**1. The per-call cost.** Stage 1's repeat read `gc version` at 1.99 times R0,
`gc bd show` at 1.67, `events --seq` at 2.38 and the capacity card at 1.50.
The operator named three suspects, and each gets its own verdict in the record,
by name: a share of the cost, or "not it".

- *The binary's start*: Go's runtime and package init, read with
  `GODEBUG=inittrace=1` on a command that loads nothing.
- *load-once*: whether the memo covers a probe on one line and not the other,
  read with `GC_LOAD_COUNT`; and the config's composition, since the
  comparison counted main reading its built-in packs' files more often, read
  with syscall counts.
- *The event reads*: each probe's own requests to the supervisor, timed apart
  from the client's start.

Bare `bd show` is the control. If a quiet window shows it level across the
builds' cities, `bd` itself is unchanged; that alone does not make stage 1's
1.72 times on it the host's. In the live city it read the same store server
that main's supervisor pressed with 283 to 292 `bd` processes a minute
against C0's 217, so its live gap splits three ways: the host, the store
server's load, and `bd` itself. The store server's share is timed in scratch:
bare `bd show` while scripted `bd` calls press the scratch store at 217 and
at 290 a minute. Whether that load is main's or the work's follows cause 2's
split of the counts. The host's share is what remains of bare `bd show`'s live
gap once the store server's share and `bd`'s own are taken out.

Where a probe regresses, the report rests on two more readings. A Go CPU
profile (pprof) of the probe on each build of the pair says where its time
goes; the plan sets how the profile is taken. And the probe is timed again in
a stock `gc init` city on each bare build, made offline from the build's own
embedded packs, so that the report reproduces without the city's packs. If a
stock city cannot be made without fetching, that check is reported as not
taken. Cause 1 is read wholly in idle scratch cities, in the gated
windows.

**2. The tick and the bd counts.** The brief names them under no cause, but
the whole needs them. The hypotheses: the city's work (39 and 44 claims in
stage 1's readings against R0's 28, and per claim main used fewer bd
processes); main's orders lane, which runs off the tick; and per-call cost
inside the tick. The evidence: stage 1's own ledgers and traces, from the
reading files and the reconciler's trace named in [the ground](#the-ground),
read by verb, per claim and by phase; and each build's tick in an idle
scratch city, the tick's cost with no work. Where: the idle tick in scratch.
The work's share comes only from the live readings, so the record reports it
as read from them, not reproduced.

**3. `nudge-on-route`'s timeouts.** The hypothesis: core's script changed
between the two lines. v1.5.1's reads `gc events --type bead.updated --since
2m`. Main's reads every event type over the last hour, passes it through `jq`
three times, and writes its high-water mark and its dedup state only at the
end, so a run killed at the 5-minute bound writes neither. Main's `gc events
--since` on a log of about 167 MB adds to it. The evidence: the main boot's
journal, with each run's time and output, and the live log's event rate. Then,
in a scratch city holding the log's copy, the order run by hand and timed:
each script on each binary, which separates the script from the binary. A
days-old copy gives `gc events --since 1h` nothing to read, so before each run
the copy's timestamps are shifted by one constant, which puts the busiest hour
of stage 1's span in the hour before the run; sequence numbers stay as they
were, and the script's mark and dedup state are reset between runs. Then
again with scripted bead updates at the live rate. Where: the log's size and
the event rate both come by copy and script. The controller's other orders
running beside it do not; if the timeouts appear only with them, the record
reports that as the live condition they need.

**4. The 15-minute session wait.** owner-merge part 4's Task 4.6 spec-review
step waited ready and unclaimed from 23:26Z to 23:41Z on 2026-11-24, while
`nudge-on-route` failed every run. The hypotheses: the step waited on a wake
that the failing runs did not give; or on the controller's pool demand,
delayed by a slow tick or by the orders lane. The evidence comes first from
the live record, the copied journal and trace, tick by tick over that span:
when the step became ready, what the controller did, and when a session was
asked for and started. Where: in
scratch only if the record names a mechanism a scripted pool session can show,
as the proving's did. Otherwise the record reports it as seen once live, with
the mechanism the record supports, or as unexplained.

**5. The late claim.** Twice, owner-merge part 4's build was closed skipped
with the reason `hook --claim: input convoy work already terminal; nothing to
do`, once failing its drain and once ending it without delivery. The
hypothesis: main's `gc hook --claim` closes skipped every open bead under a
workflow root whose input convoy is terminal (`skipDoneWorkflow` in
`cmd/gc/cmd_hook_claim.go`, absent from v1.5.1). Part 4's convoy closed by
itself when its seven tasks closed, while review and publish were still to
run. So the claim may not have been late at all. The evidence:

- both lines' code, and upstream's intent for the rule, read from the
  commit, the pull request or the issue that brought `skipDoneWorkflow` in;
- the two events in the live log: who closed the convoy and when, and which
  claim closed the root;
- whether each claim followed a nudge, which tests the Mayor's guess that the
  late claim shares `nudge-on-route`'s cause.

Where: wholly in scratch, with no model. A small workflow whose input convoy
closes before its last step, claimed by `gc hook --claim` on each build, should
skip on main and not on 1.5.1. owner-merge part 4's re-sling on 1.5.1 is the
Mayor's build, and it is read only as it stands.

Where its fix belongs: if upstream means a terminal convoy to end its
workflows, the city's formulas must keep a build's convoy open to its end. That
is a finding for the operator and the Mayor. It names every formula in the
city's packs whose input convoy can close before its last step, read from the
formulas with nothing run, since only the whole list says what a fresh stage 1
on main would break. If the rule should look at the workflow's own open steps,
the fix is upstream's, and it gets an upstream report.

### The whole

The record ends with one table, a row for each of stage 1's failed measures:
each timed probe, the tick's median, and the supervisor's bd processes per
minute. Each row gives:

- R0, R1 and the repeat, as judged;
- the quiet ratio, main against 1.5.1 in the gated windows: what main costs on
  a quiet machine, in CPU time and in wall time;
- that cost split into upstream's share (bare main against bare 1.5.1, where
  the bare pair was timed) and the series' share (what each line's patches
  change), and, for the per-call probes, across the three suspects by name;
- the host's share, estimated on its own from bare `bd show`, as cause 1's
  control gives it, for the timed measures;
- the store server's share, from the scratch timing under scripted `bd` load,
  for the measures that read the store;
- the work's share, estimated on its own from the claims (R0's 28, stage 1's
  39 and 44) and the ledgers' per-claim figures, for the tick and the counts;
- the residual: what the measured gap holds beyond the shares above. It is the
  share left unexplained, given with its sign. It is not defined as the rest
  of the gap, which would make it zero by construction.

The shares are added in log ratios, since the host scales a cost by a factor
rather than adding to it: the log of stage 1's ratio to R0 is the sum of the
shares' logs and the residual. Each share is also given as a difference of
medians, in seconds or in processes per minute, with the paired differences
and their counts beside it, as the comparison gave them.

Any residual is reported as it stands. The replay runs only where a named
hypothesis for a residual needs city-like load to test it, and the record
says, for each measure, whether it ran and what it found. It is the smallest
replay that can show the measure: the patched pair's two scratch cities, from
one restore, under scripted load, in gated windows and never during a live
reading.

### The check against newest main

Before a report is prepared, each cause found on `ffd9f6b0c` is checked
against upstream main's newest commit: by reading the code, and by one more
timing where that is cheap. A cause upstream has already fixed is recorded
with the commit that fixed it, and it becomes a finding for the operator, not
an upstream report: it tells them what a fresh stage 1 on newer main would and
would not meet.

### The record

One record, `docs/evidence/2026-11-main-call-cost.md` in weforge-method,
merged through a Radicle patch like any change. It is text only, so the pin
moves and nothing is deployed.

It opens with a page the operator can read alone, before any method:

- what main costs on a quiet machine, a line for each group of measures: the
  per-call probes, the tick and the bd counts;
- each cause in a short paragraph: what it is, its share of stage 1's gap,
  where its fix belongs (upstream, the city's series or the city's packs), and
  what the fix would take: roughly its size, whether it is a patch the city
  would carry or upstream's to make, and what test would show it;
- the three suspects' verdicts, by name;
- what a fresh stage 1 on main would still meet, cause by cause, after the
  check against newest main;
- the share left unexplained, and whether the replay ran.

The table, the windows, the builds and the method follow, as the ground for
anyone who checks it.

### The reports and the findings

Each cause whose fix is upstream's gets a draft ready to post, at the end of
the record, written for upstream's tracker: what was seen, the build and
commit, how to reproduce it without the city, and the measurement. For each,
the record says whether it is a new issue or a comment on an existing one,
found by searching upstream's tracker read-only. The hand posts nothing. The
Mayor posts each under the operator's standing decision on upstream filings.

A cause whose fix is the city's (a series patch, a pack's formula, or the
formula list of cause 5) is a finding for the operator and the Mayor. Each
comes with a proposed change: a slug, its home and its size, for the Mayor and
the operator to open as a change of its own. This change opens none of them.

When the record's patch is open, the hand mails the Mayor: the patch, the
drafts to post, the proposed changes and the opening page, for the liaison to
carry to the operator.

### Phases

Brainstorm, plan and build, with no deploy.

- **The plan**, in this repository, turns the design into tasks.
- **The build** is the measurement, the record and the drafts, by a hand
  working alone in weforge-method, in the two phases that
  [the causes](#the-causes) set out. It ends when the record's patch is open
  and the close mail is sent. The record merges by ship like any text change.

## Constraints

- **The live city stays on 1.5.1 and is only read.** Nothing this change does
  moves it to main, even for a reading.
- **Find and report only.** No fix is made here, whether upstream's, the
  series' or a pack's.
- **Nothing outward.** Nothing outward is posted by this change's hands; the
  Mayor posts the drafts under the standing decision. Usage metrics stay off
  in every scratch city, as in the live one.
- **The city's readings come first.** No window and no heavy work while a
  benchmark reading of the live city is timed.
- **Public text holds nothing private.** The record and the drafts hold
  aggregates and chosen examples: counts, times, verdicts, code paths and
  upstream commits. They hold no bead's content, no store ID, no private path
  and no credential. Before the patch opens, both pass
  `weforge-evidence-check` and a reading for those. Raw logs stay in the
  scratch tree.

## Left to the Mayor

- When the build starts, and when its heavy work may run around the city's
  readings.
- Posting each draft.
- Opening, with the operator, any change the findings propose.

## Left to the plan

- The order of the work within each phase.
- The nix expressions for the two bare builds.
- The probe and window scripts, and how long windows are given to pass before
  the hand comes back to the liaison.
- How the CPU profile is taken, and the scripted `bd` load on the scratch
  store.
- The shift of the event log's copy, and the routing load for
  `nudge-on-route`.
- The small workflow for the late claim.
- The reading of the city's formulas for cause 5's list.

## Non-goals

- The way back to 1.5.1, which is done.
- Stage 2.
- Any fix, whether upstream's, the series' or a pack's.
- When the city tries main again, and a fresh stage 1, which stay the
  operator's separate decisions.
- owner-merge part 4's re-sling, which is the Mayor's and is only read.
- The benchmark's own changes, and the reference machine.

## Inputs

- [gc-main-lane's design](2026-11-22-gc-main-lane-design.md): the readings,
  their gates and the safety contract.
- [gc-main-lane's proving](../../evidence/2026-11-gc-main-lane-proving.md) and
  [its comparison](../../evidence/2026-11-gc-main-lane-compare.md).
- gc-main-lane's epic in the city's planning store: stage 1's verdicts (R1 at
  2026-11-24 22:07Z, the repeat at 2026-11-25 01:25Z), the findings of
  19:07Z, 23:42Z and 01:07Z, and the operator's decisions of 2026-11-25.
- owner-merge's epic: part 4's two skipped builds (2026-11-25 01:07Z and
  03:22Z).
- The live city's record, read at the paths [the ground](#the-ground) names:
  stage 1's reading files and ledgers, the reconciler's trace, the event log
  and the supervisor's journal.
- Upstream Gas City at v1.5.1 (`4f698fe2`) and at main `ffd9f6b0c` with the
  series.
