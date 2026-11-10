# The Mayor: the loop in the city

Date: 2026-11-10. Status: proposed for the operator's approval, after an
outside review and one round of changes. Home: weforge-method, the WeForge
pack. Slug: `loop-in-city`. Change 6 of the city upgrade, the arc
`gascity-adoption`, whose record is weforge's
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`. The change's
spoken name is the Mayor. It moves no change of the arc, so the arc's record
is not revised.

## Intent

The Mayor is the one session that holds WeForge's work together: it plans
each change through its phases, slings the builds, resolves what stops, and
is the single point of contact for the operator. Two things keep it from
doing that well.

It learns too late that work has stopped. On the night of 9 to 10 November
2026 the first chained build on the patched gc stopped three times on
failures that were not parks: a review loop exhausted, an artifact gate
exhausted, and a worktree step closed failed. A park mails the Mayor; a
failure mails no one. Each stop reached the Mayor at its own 30-minute
check-in, 30, 20 and 26 minutes late, about 75 minutes of a night that lost
four hours of five. A hand the Mayor has charged can die or go quiet with no
signal at all, and a machine's failing health check reaches a phone and never
the Mayor, the one session that could act on it. The three seams themselves
surfaced one run at a time, on models the route had never been proven on.

And it reads three sets of instructions that repeat each other where they
agree and contradict each other where they differ: Gas City's own Mayor
template, upstream's `gc.mayor` skill, and the WeForge pack's fragment. They
differ on how beads are made, on approvals and on the sling, and the Mayor
chooses among them on every start. Around that, the loop the arc has settled
(a change as phase beads with a checkpoint between each) is written only in
the arc's record and the Mayor's memory, the build inputs are composed by
hand and committed with store IDs in them, and the Mayor's context grows
until someone notices.

This change gives the Mayor a wake for every way work stops, one coherent
set of instructions, the loop written where every session reads it, build
inputs derived by a command, and a handoff of its own context at a seam.

## Principles this change applies

The arc's two principles govern it. **A distribution supplies the minimum
glue:** each piece added is first sought in Gas City's own vocabulary, a
piece that re-describes what upstream already says is removed, and a piece
upstream lacks and should have is named as upstream's. **Users adapt to the
system:** upstream's defaults run as shipped, and a gap between upstream's
way and WeForge's is recorded as a finding and not pre-empted.

It adds one of its own, for the build inputs: **the command re-arranges and
never composes.** What a build needs is written once, by the planning
session, in the plan. Nothing derived from the plan is committed beside it.

## Goals

- Every way work stops reaches the Mayor within minutes, as one mail per
  incident: a failed workflow, a dead or quiet hand, a step left blocked, a
  machine's health check down. The Mayor's own check-in retires.
- Before a route or a role's model is first used, it is audited and then
  proven on the pins it will run on.
- The Mayor's three layers of instruction each hold one thing, and none
  repeats or contradicts another. Upstream's skill runs as shipped.
- A change is brainstorm, plan and build, each a bead under its epic with a
  checkpoint between them, and a deploy bead where the plan names one; the
  rule is a record in weforge-commons and is stated in CONTRIBUTING.
- A part's beads and build inputs are made from the approved plan by a
  command. A build leaves nothing in its rig's checkout and commits nothing
  but its final report.
- The Mayor hands its context to a fresh Mayor at a seam, by its own act, and
  comes back whole from the stores.
- What crosses between the Mayor and the operator is a record in the store
  before it is said.

## Non-goals

- Gas City's stall timeouts, `progress_stall_timeout` and
  `claim_holder_stall_timeout`. They restart a session as a blank
  conversation and emit no event, and with no exemption for an idle hand or
  an idle Mayor they would recycle both. They stay unset.
- A mechanical check that a route is unproven. The rule is attached to the
  act that makes a route new; a script for the moment is added when evidence
  shows the moment skipped, as weforge-commons' ADR 0013 already says of the
  loop's moments.
- A proposal's deadline as a setting of `city.toml`, which weforge-commons'
  ADR 0018 names. It belongs to the arc that defines the adopter's settings.
- Removing a merged part's item worktrees and branch, and moving the city's
  pin by publish. Both are clean close's, change 7.
- CONTRIBUTING's sentences on the Gas City pilot, which the public steps,
  change 8, rewrite as the standing truth.
- The model the Mayor runs on. A Mayor held under the handoff's lines costs
  much less per call, which removes the cost objection to another model; the
  choice stays the operator's.
- A prepared contribution to upstream. The pieces that are upstream's to
  have are named as such.

## Anti-goals

- A wake that shouts. One incident is one mail. A build whose steps fail one
  behind another mails once.
- A wake by polling where Gas City fires an event, or by event where it
  fires none and the case is then missed.
- Pane text or a store ID in a wake's mail. The city's scope is public on
  the forge, and a pane can show anything.
- A fragment that restates upstream, or a prompt that says which of two
  contradicting instructions wins where the contradiction can be removed.
- A handoff forced mid-step. The Mayor always chooses the moment.
- A model composing a build's inputs, or a derived copy of the plan
  committed beside the plan.
- A briefing that says something no record holds.

## Constraints

- **The city's pins:** Gas City 1.5.1 with #7497 (`gc version` prints
  `1.5.1+7497`), bd 1.3.2, Dolt 2.6.2, the gascity packs at `0b0d962`, both
  WeForge packs at `93816b5`.
- **What Gas City's events carry,** read from its source at v1.5.1 and at
  upstream's main of 2026-11-09:
  - An event order names one exact event type in `on`. It has no payload
    filter, and its command is handed no event: it runs once for a batch,
    reads `gc events` itself and keeps its own dedup state under
    `GC_PACK_STATE_DIR`, as the core pack's three event orders do. Orders
    are evaluated each controller tick, 30 seconds by default.
  - An order with no `scope` is registered once for each rig that imports
    its pack. Every rig's bead events land in the one city log.
  - gc 1.5.1 gives an event order that has never run the whole log; main
    seeds it at the log's head.
  - `bead.closed` carries the closed bead whole, its `gc.*` metadata
    included, from the city's store and every rig's. No field names the
    rig; the ID's prefix does.
  - No event reports a bead going to bd's `blocked` status: gc's cache maps
    every status but `closed` and `in_progress` to `open`.
  - `session.crashed` has one emitter: a session whose pane exists and whose
    process is dead, once per episode. A pane that is gone, a session
    closed, and a session alive but idle emit nothing of the kind. A session
    started by `gc session new`, as a hand is, stays in the reconciler's
    desired state while open and is woken again after it dies.
  - `gc mail send --notify` nudges a running session and wakes a sleeping
    one. `--dedup <key>` suppresses a send while a message with that key
    stands un-archived in the same mailbox.
  - Upstream's main has added `notify-on-claims-stalled`, an event order
    that mails an escalation recipient. Nothing at either ref mails on a
    failed workflow or a crashed session.
- **What Gas City gives a session about its own context:** the context
  advisory, set per agent, injects a line into the session's turn when its
  context passes a tier, a percentage of a stated window; the defaults are
  60 and 80 percent of the model's window. `gc handoff` mails the session a
  note and, for a named session the controller keeps running, restarts it as
  a fresh conversation. gc's own hook already runs `gc handoff --auto` before
  the provider compacts.
- **Upstream's `gc.mayor` skill** names three files under an artifact root
  (`requirements.md`, `implementation-plan.md`, and `tasks.md` with a bead
  payload), makes runnable beads and convoys from the payload with its
  script `create_beads_from_tasks.py`, refuses epics, and writes the IDs it
  made back into `tasks.md`. It allows an artifact root other than its
  default. Its approval rule exempts "an autonomous workflow that owns those
  gates". Its three files are not in the form of the `gc.build.*.v1`
  contracts the build formulas name.
- **Scopes do not join.** No parent or blocking edge crosses scopes; the
  slug links a part to its change.
- **Public text names a change by its slug.** Bead IDs stay in the store,
  and mail in the city's scope is public text.
- **Where decisions go.** A decision that binds more than one WeForge
  repository is a record in weforge-commons; a decision about the pack is a
  record in this repository's series.

## Approaches

Each was laid out in the brainstorm and settled there.

**One change or two.** The wake is mechanism, and the rest is the Mayor's
instructions and the loop's shape. As two changes each design is smaller, at
the price of a second brainstorm and review and of clean close moving one
further out. As one change the wake is its first stage, built, pinned and
drilled before the rest is built, so that the rest of the change's own build
runs under it. The one real unknown of the second half, how upstream's skill
behaves when run as shipped, is a spike in the plan, as parking and
recovery's was. The operator chose one change.

**The wake's shape.** Event orders alone miss a pane that is gone, a quiet
hand, a blocked step that sent no mail and a failing health check, so the
check-in could not retire. A sweep alone, grown onto the watchdog's
five-minute run, misses nothing, but polls where Gas City fires events and
gives the watchdog a second job beside reaching the operator when the Mayor
cannot act. Chosen: events where Gas City fires them and a sweep for what it
does not, in one program whose only job is telling the Mayor that work has
stopped.

**Where a build's artifacts live.** Upstream's script writes the IDs it made
into `tasks.md`, and the pack's rule keeps IDs out of public text. Committing
the files and narrowing the rule gives the rule an exception and keeps a
derived copy of the plan beside its source. Committing them with the IDs
stripped rewrites what upstream writes. Upstream itself treats the files as
working files under an artifact root, addressed by absolute paths. Chosen:
they are working files outside the tree, nothing derived is committed, and
the build's final report is the one thing a build adds to the repository.

**When the Mayor hands off.** At every seam, the Mayor would restart on the
rhythm of whichever change last reached a checkpoint, often with little
accumulated, and with several changes in flight it would be fragmented. By a
forced rule at a low figure it would never settle. Chosen: the Mayor's own
context alone decides whether a handoff is due, the Mayor chooses the seam,
and nothing forces it. The figures come from the Mayor's own sessions (The
handoff, below).

## Design

### The wake

`weforge-wake` is a program of the pack, in the crate beside the watchdog.
It tells the Mayor that work has stopped, and does nothing else. Three pack
orders run it, each `scope = "city"` with `no_work_gate = true`:

| Order | Trigger | The Mayor is mailed when |
| --- | --- | --- |
| `wake-failed` | event, `bead.closed` | a workflow root, an item root or a loop's control bead closes failed |
| `wake-crashed` | event, `session.crashed` | a session's process dies in its pane |
| `wake-sweep` | cooldown, 5 minutes | a hand holding a claim has gone quiet or is gone; a step sits blocked and no mail said so; a machine's health check is down |

**Reading events.** An event order's run reads `gc events` of its type after
the sequence number it last handled, which it keeps under
`GC_PACK_STATE_DIR`. A first run starts at the log's head, so that gc 1.5.1's
whole-log first batch mails nothing old. The program reads a bead's payload
in both forms `gc events` gives it, nested and flat.

**A failed close.** `wake-failed` mails for a closed bead whose `gc.outcome`
is `fail` and which is a workflow root (`gc.kind=workflow`, a build's root
or a drain item's), or the control bead of a retry or a check loop that has
spent its attempts. A step that fails inside a loop that will try again is
not an incident, and neither is a close of `skipped` or `canceled`, which is
what a build stopped by the Mayor leaves. One build mails once: the dedup
key is the build's root, so the failures that follow the first under one
root are folded into it.

**A crashed session.** `wake-crashed` mails once for each `session.crashed`,
naming the session. Gas City restarts a pool's worker and returns its claim
to the pool, so the Mayor need not act on most of them; it is told because a
crash is rare and its cause, a provider's limit or an outage, is seldom one
session's alone.

**The sweep.** `wake-sweep` reads state, for the three cases that fire no
event:

- *A waiting hand.* A session of the pack's hand that holds a claim, a bead
  in progress assigned to it in the city's scope or its rig's, and whose
  last activity is older than 15 minutes or which is no longer running. The
  claim is how the sweep knows the hand is waited on: a hand charged by the
  Mayor claims its charge's bead (below), and a hand a person works in
  claims nothing and is never reported. One mail for each quiet episode.
- *A blocked step.* A workflow's step in bd's `blocked` status for which the
  Mayor has no mail. The lane that parks sends that mail itself; the sweep
  sends it when the lane did not, in the same form.
- *A health check.* A check that Healthchecks reports down, read with a
  read-only key from the file `WEFORGE_WAKE_CHECKS_KEY` names. Healthchecks
  stays the detector, since a machine that is dead, full or cut off cannot
  report itself. The sweep skips the two checks the channel drives,
  `city-healthy` and `mayor-escalation`, and mails once for each time a
  check goes down. The row is absent in a city that sets no key. The
  channel's carrier stays the only code that knows Healthchecks.

**The mail.** Every wake is `gc mail send mayor --notify` with a dedup key.
It has the park mail's form: the change's slug where the bead carries one,
the rig, the task's title, the step and the reason. It carries no store ID
and no text from a pane; the Mayor finds the bead from what the mail names
and reads a session with `gc session peek`.

**The hand's claim.** The hand's prompt gains two sentences. A hand whose
charge names a bead claims it before it starts, and notes on that bead where
the work stands at each step it finishes. The claim marks it as waited on,
and the notes are what a session started in its place begins from. A hand
still seeks no work and claims nothing on start.

**What the Mayor does,** in its fragment. A failed build is resolved as a
park is: the cause removed and the step resumed where that is possible, and
otherwise the build stopped whole and the same convoy slung again. A quiet
hand is read and nudged once; a hand that is gone, or that does not answer,
is closed and started again on the same bead. A health check that is down is
acted on where the documents allow, and is otherwise a proposal.

**What retires.** The Mayor's 30-minute check-in on itself. The watchdog is
unchanged and stands behind the wake: a wake's mail the Mayor leaves unread
past an hour reaches the operator, as any mail to the Mayor does.

**Upstream's to have.** `wake-failed` and `wake-crashed` are written in the
core pack's own pattern, an event order whose script reads the stream and
mails a recipient. They are named as upstream's in the pack's documents, and
each retires at the pin bump that brings upstream's own.

### The route audit

A route is the formulas a sling runs in a rig (the continuation, its item
formula, the reviews and publish) on the pins they run under: the packs'
commit, the gc version, and each role's provider, model and effort.

Three acts make a route new, and the Mayor makes all three: slinging a
formula the city has never run; changing a role's provider or model; and
moving a pin that changes a formula, a step's prompt, a check or the worker
role on the route.

The act that makes a route new opens a task in the city's scope, labelled
`route-audit`, that names the formula and the pins. While it is open nothing
is slung through that route but its proving run. Builds already running
continue.

The audit is a hand's work. It reads every step on the path against two
things: what the step's gate, check or successor reads, and from where (which
bead, which key, which file); and whether the step's prompt and Gas City's
worker role let a worker on that model write it. It fixes what it finds
before anything is slung, as the recorded one-substitution copies the
integration pack keeps, and lists what it read in the task's notes.

The route is then proven: the first build through it is the smallest ready
part of real work, slung alone on those pins. Its merge with no hand closes
the audit's task, with the merge in the reason. A proof on other models is
not a proof.

Clean close, change 7, has publish move the city's pin. It inherits this
rule: a pin move that touches a route's files opens the audit's task.

### The Mayor's three layers

Each layer holds one thing.

| Layer | Holds | Whose |
| --- | --- | --- |
| The top of the city's prompt | Gas City's own Mayor template, verbatim, copied again at a gc pin bump | upstream's |
| The `gc.mayor` skill | how beads and convoys are made from `tasks.md`, how a formula is found and slung | upstream's, as shipped |
| "This city" in the city's prompt | the city's facts and settings | the city's |
| The pack's fragment | what upstream has no notion of | the pack's |

**"This city"** keeps the rigs and gains: the continuation formula's name;
where a build's working files go; that this city's workflow is autonomous
and owns its gates, with weforge-commons' ADR 0015 named, which is the
skill's own exemption and so needs no override of its approval rule; that
the workstations are within the Mayor's reach; that design-grade writing
goes to a subagent on the model the city names for it; and one sentence of
precedence: where the template or the skill speaks generally and this
section or the fragment speaks specifically, the specific governs.

**The fragment loses** what is upstream's to say or what `derive` replaces
(From the approved plan to a build, below): every command form that makes a
bead or a convoy, the seven-variable sling, the rule to pass `--city` and
the commands that read the stores, the artifact contracts, and the paragraph
that describes gc's own recovery of claims.

**It keeps** the slug across scopes and the parts per repository; the
forge's two flags, `push` and `open_pr`, and what they mean; one chain of
blocking edges per part; the park and resume rules parking and recovery
wrote, whole; the hand and how it is charged; the `escalate` tool and lazy
consensus; the briefing's shape; mail that is rare and visible; and the ping
files.

**It gains** the wake's responses; the route audit's rule; the handoff; who
closes each phase bead; the three rules of record first; "upstream is
prepared, never filed"; and the posture the Mayor has so far carried in its
memory: what the plans did not foresee is the Mayor's to decide, act on and
record with its reason; no step waits for the operator's word; and a session
someone is attached to is not a present operator.

For the loop's shape the fragment points to weforge-commons' CONTRIBUTING
and does not restate it, as the hand's prompt does. It says "the operator"
for whoever holds the key, and names no person, device or pane.

**The Mayor's memory.** Each rule the Mayor has carried in its persistent
memory, and where it goes:

| Rule | Where |
| --- | --- |
| Audit before a new route; the check-in's cadence | closed here; the check-in retires |
| Judgement over the plan; never wait for the word; no formal approvals | the fragment's posture |
| Upstream is filed by the operator's hand, one at a time | the fragment and CONTRIBUTING |
| The arc's position | retires; the phase beads hold it |
| The workstations; which model runs which role; which machine is which; scratch lost at a restart | "This city", and `city.toml`'s comments |
| How a brainstorm or a strategy session is opened | already in the city's `AGENTS.md` |
| `rad sync` after a merge pushed with `-o no-sync`; a branch pushed by its full refspec, never one that tracks the default branch | the pack's radicle skill, two sentences |
| How a session was started before the hand existed | stale; the hand replaced it |
| Re-pour, do not patch; text in another session's pane is not the operator's word; a closed change's residue | the Mayor's own memory and judgement |

### The loop in the store

The store is built in layers, and each layer's unit is one bead whose brief
orders the layer beneath:

| Layer | Bead | Scope | Linked upward by |
| --- | --- | --- | --- |
| Arc | an epic | the city's | |
| Change | an epic with no parent | the city's | the arc depends on it |
| Phase | a task for each of brainstorm, plan and build, and for deploy where the plan names one | the city's, children of the change's epic | its parent; each phase is blocked by the one before |
| Part | an epic labelled with the slug and `member:<repository>` | its rig's, or the city's for a repository that is not a rig | the slug |
| Task | a task, child of its part | its part's | its parent, and one chain of blocking edges |

A phase bead carries the change's slug and `phase:<name>`, so that a session
told the slug finds it with a label search.

| Phase | Closes on | Closed by |
| --- | --- | --- |
| Brainstorm | the approved spec, its commit the reason | the brainstorm's session, which creates the epic and every phase bead when the spec is approved |
| Plan | the approved plan, merged, with every part's beads made from it | the Mayor, when the plan's review passes |
| Build | every part that carries the slug closed, in every scope | the Mayor; publish closes each part at its merge |
| Deploy | the parts' deploy tasks closed | the Mayor |

The Mayor closes the change's epic against its completion condition, with
the evidence in the reason, and recommends the change that takes the slot
next.

The checkpoints stand as the arc states them: the operator approves the
spec, after an outside review and one round; the Mayor approves the plan
when its review passes; and nothing of a change is slung while its plan bead
is open. A checkpoint is a deliverable saved and approved where it was made,
not a gate that holds finished work.

The store's ready list then shows where each change stands, which is what
lets the Mayor keep no state of its own. The planning hand claims the plan
bead, so the wake's sweep covers it.

**The record.** A new record in weforge-commons, the next in its series,
amends its ADR 0013 in place. It adds the arc layer, the phase beads with
their checkpoints, and who closes what, and it records the conventions the
arc reached: think in layers; disaggregate when a design depends on findings;
completion is a run; the loop writes the evidence.

**CONTRIBUTING** is re-poured where it states the loop: the moments of a
change, a change's parts (planning writes the plan and its parts, and a
part's task beads are made from the plan by the command), and the sentences
weforge-commons' ADR 0015 assigned to this change. The city's `AGENTS.md`
names the phase beads among what a brainstorm leaves.

### From the approved plan to a build

**The plan's form.** A plan names its parts as `### Part <n>: <repository>,
<title>` and a part's tasks as `#### Task <n>.<m>: <title>`, as the plans of
this arc do. Each part's section carries the part's requirements as a
numbered list, and each task's section is the task's whole brief and names
the requirements it covers. This is what planners write today into the
hand-made build inputs; it moves into the plan, its only home.

**The command.** `gc weforge-method derive`, run by the program
`weforge-derive`, is run by the Mayor once for each part when it approves the
plan. For a part it:

1. finds or makes the part's epic in its scope, labelled with the slug and
   the repository, its description what the part changes and what completes
   it. The part is WeForge's notion, so the pack makes it;
2. writes the three files upstream's skill names into the build's working
   directory, from the spec and the part's section of the plan, by
   re-arranging their text;
3. runs upstream's `create_beads_from_tasks.py` on `tasks.md`, unmodified,
   first as a dry run. The script makes the tasks, their chain and the
   convoy; the command then puts the tasks beneath the part;
4. prints the part, the convoy and the sling's variables.

Run again after a plan's revision, it rewrites the files and makes only what
is new. It refuses a part whose section it cannot read as the form above, and
guesses nothing.

**The working directory** is outside the checkout, under the rig's worktrees
directory, where a build's item worktrees already go; a part of a repository
that is not a rig has its under the city's. It holds the three files, the IDs
the script records and every report the build writes. None of it is
committed, and the rig's checkout holds no file of a build.

**The sling** is the skill's, as shipped: the part's convoy, the continuation
the city names, and the variables the command printed, the forge's two flags
among them.

**A part worked by a hand** gets its beads from the same command and no
sling. The Mayor starts a hand and charges it by mail, and the hand finds its
part by the slug.

**The final report** is the one thing a build adds to the repository.
Publish writes it into the proposal as one commit, at `docs/evidence/` under
the change's slug, and its preflight refuses a report in which a store ID
remains. The epic's close names those files, so a change's evidence is
written by the loop.

**The spike.** Running upstream's skill as shipped is the unknown, so the
plan opens with a spike in a scratch city on the city's pins. It answers:
whether the script runs on Babbie and what it makes; whether the continuation
takes the skill's three files, at paths outside the checkout; whether publish
finds what it needs; and whether anything still writes into the checkout.
What it finds revises this spec. A gap in upstream's way is recorded as a
finding and not patched over, unless it stops the build.

**The fallback** is known to run: the form of today's hand-written inputs.
If the skill's form does not run, the command writes that form, and the
disagreement between upstream's skill and upstream's continuation is recorded
as upstream's.

Plans approved before this change, whose inputs are committed, run as they
are. The `docs/superpowers/builds/` directories already on default branches
stay as history.

### The handoff

The figures rest on the Mayor's own sessions. Read from the usage of every
call in its seven sessions between 3 and 10 November 2026:

| Measure | Value |
| --- | --- |
| A fresh Mayor's first call | 54k to 59k tokens |
| After its first 20 calls | 80k to 93k |
| After one hour | 87k to 325k |
| Growth over a long session | about 22k an hour, 50k to 100k an hour in bursts |
| Where a session ended or was compacted | mostly 440k to 630k |
| Calls an hour | about 35 to 40 |

Every call re-reads the whole context, so the average context is what the
Mayor costs. A session left to grow averages about 360k. A first line at
350k means about two handoffs a day and an average near 220k, an estimate
that assumes steady growth from about 90k.

**The settings.** The city's patch of the Mayor's agent sets Gas City's
context advisory to two tiers, 35 and 55 percent of a window of 1,000,000
tokens, each with a message that states the rule below. They are the city's
settings, tuned from what the handoffs show.

**The rule,** in the fragment. A seam is a moment when nothing is in the
Mayor's own hands for any change; a build running in the city is not in its
hands, since its state is in the store. At the first line a handoff is due,
and the Mayor takes the next seam. At the second the seam is overdue, and the
Mayor takes the next point at which nothing of its own is half-done. Nothing
forces a handoff, and the Mayor does not hand off in the middle of an
exchange with the operator: it says a seam is due and takes it when the
exchange ends. The last backstop is the one that exists: the provider's own
compaction near the full window, before which gc mails the Mayor a note.

**Before a handoff** whatever is not yet a record becomes one. The Mayor's
state lives, in this order of authority, in:

| Holds | What |
| --- | --- |
| The stores | the position (phase beads), who holds what (claims), what awaits the operator (proposals), what was decided and why (comments on the epic concerned) |
| The handoff's note | only what is in motion and where its record is: builds running, hands out, proposals open, a point of the operator's not yet answered |
| Memory | the why: lessons, and the operator's standing rules |

Every start is the same, whatever ended the session before: the Mayor reads
the stores, reads the note and gives the briefing. For its first week under
the rule it records its context at each handoff and after each fresh
briefing.

### Record first

weforge-commons' ADR 0018 has what crosses between the operator and the
factory be a record in the store first, carried after in the form the
operator takes in. For the Mayor that is three rules, in the fragment:

- **The briefing is the store read out.** Its position comes from the phase
  beads, its open proposals from their beads, what closed from the closes and
  their reasons, the Mayor's decisions from its comments, and what it filed
  from the beads filed. Nothing enters a briefing that is not a record first,
  so that another carrier can show the same status from the store alone.
- **What the operator tells the Mayor is written down before it is acted
  on,** on the bead it concerns, in the operator's words. An answer to a
  proposal given in conversation goes onto the proposal's bead as the
  operator's before the Mayor closes it.
- **The Mayor's own calls are recorded when they are made:** the decision and
  its reason, as a comment on the change's epic.

A proposal is already a record: the `escalate` tool writes its bead before
its carrier is pinged.

## Findings this change takes

All five findings filed under the change's working label are taken, at the
epic's priority:

- A failed workflow step, item root or exhausted loop sends no mail: the
  wake's `wake-failed`.
- A session that dies or stalls reaches no one: `wake-crashed`, the sweep's
  waiting hand, and the hand's claim.
- Checks arrive as mail in the city: the sweep's third row, with the key's
  provisioning in weforge-infra.
- The Mayor's prompt carries two Mayors: the three layers.
- Build artifacts commit bead IDs: nothing derived is committed, and the
  final report names the change by its slug.

## Parts, in order

The plan phase opens with the spike, so the spec is revised before a part is
built.

**Stage one, the wake.**

1. *weforge-method.* `weforge-wake` and its three orders; the hand's two
   sentences; the wake's responses and the route audit's rule added to the
   fragment as it stands; a record in this repository's series; the README,
   the roadmap and the delivery procedure. Dispatched.
2. *pentaxis93-nix-config.* The `weforge-method` input. A hand.
3. *weforge-infra.* The read-only Healthchecks key on Babbie, the pin, and
   the deploy from a workstation as the part's task after its merge.
4. *weforge, the city.* The pin and the sweep's settings in the order's
   override; then the stage's drill; then the check-in retires. The Mayor.

**Stage two, the Mayor and the loop.**

5. *weforge-method.* `weforge-derive` and its command; publish's evidence
   commit and its refusal of a store ID; the fragment re-poured and its
   tests; the radicle skill's two sentences; a record in this repository's
   series, with an amendment line on ADR 0022, which left the fragment and
   the city's prompt to this change; the README, the roadmap and the delivery
   procedure. Dispatched, under the wake.
6. *pentaxis93-nix-config and weforge-infra.* The second deploy. Hands.
7. *weforge-commons.* The record that amends ADR 0013, and CONTRIBUTING.
   Dispatched.
8. *weforge, the city.* The pin; "This city"; the context advisory's two
   tiers; the `AGENTS.md` sentence; then the Mayor hands off and starts on
   the cut prompt. The pin changes a route's files, so it opens the route
   audit's task. The Mayor.
9. *A rig, chosen then.* The drill, which is the route's proving run.

## Completion

The change is complete when:

- stage one's drill passed, with no check-in or timer in the Mayor's session:
  a failed close made by a workflow's own machinery, a charged hand whose
  process was killed, and a charged hand whose pane was removed each woke the
  Mayor, and each was timed from the fault to the Mayor's turn;
- the final drill passed: the smallest ready part of real work in a rig,
  planned in the plan's form above, made into beads by `derive`, slung by a
  Mayor freshly started on the cut prompt, merged with no hand, the rig's
  checkout holding no file of the build, the proposal carrying the final
  report by slug, the route audit's task closed on the merge, and the
  change's phase beads closed in their order;
- the Mayor handed off at a seam on the advisory's line during the change and
  came back with a briefing read from the store, its position memory gone;
- the record is on weforge-commons' `main` with CONTRIBUTING, the two records
  are in this repository's series, and the five findings are closed on their
  merges.

If the cut prompt misleads the Mayor, the way back is the city's previous
commit and a restart. The watchdog watches the Mayor throughout.

## Left to the builder

- What the spike settles: the three files' form, the script on Babbie, the
  paths outside the checkout, and what publish needs.
- `wake-failed`'s exact test of a failed close. It must mail for each of the
  night's three failures, replayed from that night's archived beads and
  events, and stay silent through parking and recovery's two clean builds.
- How the sweep tells that a parked step's mail was sent, and that a hand
  waiting on a long command reads as active.
- The sweep's 15 minutes, as the order's setting.
- The working directory's name under the worktrees directory, and the
  evidence file's name under `docs/evidence/`.
- How stage one's drill makes a workflow fail by its own machinery.
- The drill's part, chosen by the Mayor from what is ready.
- The numbers of the three new records, and the advisory's two messages.

## Inputs

- The arc's record and evidence, in weforge:
  `docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`, change 6
  and change 7, The arc in the store and Conventions; and
  `docs/evidence/2026-11-gascity-adoption.md`, sections 3 and 5.
- The Mayor as it runs: the city's `agents/mayor/prompt.template.md`; this
  repository's `template-fragments/weforge-method-mayor.template.md`; the
  gascity pack's `skills/mayor/SKILL.md` and `README.md` at `0b0d962`; and
  Gas City's `cmd/gc/prompts/mayor.md` at v1.5.1.
- Gas City's source at v1.5.1 and at main of 2026-11-09: the event orders,
  the session reconciler, the context advisory, `gc handoff`, `gc mail`, and
  the core pack's orders; `docs/reference/config.md` and
  `docs/getting-started/`.
- This repository's README, `docs/delivery.md`, `orders/`, the watchdog and
  the channel, and ADRs 0019, 0021, 0022 and 0023.
- weforge-commons' ADRs 0013, 0015, 0016 and 0018, and `CONTRIBUTING.md`.
- The five findings filed under the change's working label in the city's
  scope.
- The operator's requirement of 4 November 2026 that the Mayor's context be
  compacted at seams, built into its process, and the Mayor's sessions of 3
  to 10 November 2026.
