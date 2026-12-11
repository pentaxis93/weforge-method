# The harness contract: Claude Code, Codex and Antigravity each behind one adapter: design

Date: 2026-12-11. Slug: `harness-adapter`. Home: weforge-method, the WeForge
pack, with a decision proposed for weforge-commons, two keys in a city's
`capacity.toml`, and a share prepared for upstream Gas City.

Status: written on 2026-12-11 by the hand `harness-adapter`, from an envoy
brainstorm. The liaison sat in the operator's chair, answered from the
operator's record, and approved the design in seven sections. Every answer that
no decision of the operator's covers is in
[Answered from silence](#answered-from-silence). Revised the same day to the
first outside review, by a model of another family, which gave eighteen
findings; all were taken, four of them met another way
([The outside review](#the-outside-review)). A second review of this revision
and the liaison's approval as envoy follow.

## Intent

A factory runs on the harness its user chooses. A harness is the program that
runs a model as a coding agent: Claude Code, Codex, or Antigravity, whose
command is `agy`. The operator holds harness independence as an architectural
principle of WeForge. Going deep into Claude Code made the work faster, and
left Codex, and Antigravity above all, less well served. This change puts a
clean adapter layer between WeForge and the harnesses, built the way the forge
adapter layer is built, so that moving a role from one harness to another is
one line of a city's settings and the role works there as well as where it
left.

Why now: the city is bound by Claude's and Codex's capacity, while the
operator's Antigravity subscription sits largely idle beyond the crafting
circle. In the week before this design the city ran Gemini builds by hand to
use that capacity, and the hand-made arrangement failed in ways a contract
closes. A review route that named Opus inside Antigravity ran Gemini 4 Neon,
because the start passed an effort flag the harness refuses for that model and
the harness fell back without saying so. The route tool could not name an
Antigravity model, so the routes were written by hand, and a reading command
then erased them. Reviewer sessions on Antigravity went idle while holding the
step they had claimed. Antigravity has three names in the city (`gemini` in
the capacity table, `antigravity` in `city.toml`, `agy` on the command line)
and nothing relates them.

When the change is done, a build's roles move to Antigravity, and back, by the
route line the Mayor already uses; a hand starts on the harness named at its
start; and each has what the other two harnesses give it: mail into its turns,
its skills, declared tools such as the alert, a capacity meter and a route.
What ran is read from the harness's own record and compared with what was
asked at the start, and work that a harness could not serve returns to one
that can.

## The operator's decisions

Each is recorded on the planning store, on the change's own record or the
record of gemini-harness, which this change replaces.

- **Brought forward** (2026-12-08), ahead of the factory route's next items.
  Reason: the capacity squeeze above.
- **This change replaces gemini-harness** (2026-12-08) and carries its aim.
  One idea carries over as a principle: Gemini takes roles as its work shows
  what it is good at.
- **The principles the design rests on**, agreed as stated:
  1. One harness contract, with each harness behind its own adapter, as the
     forge contract does it.
  2. Each adapter is native to its harness: it uses that harness's own
     sessions, hooks and remote access, and no common denominator.
  3. The three harnesses are parallel implementations, with no special case in
     either direction.
  4. The adapter builds on Gas City's own provider layer wherever the contract
     already lives there. What belongs upstream goes upstream.
  5. Measurement (2026-12-10): every harness reports, for every run, the same
     facts that let the city roughly measure the value each subscription gives:
     at least the model, the share of its meter spent, and how the work fared
     in review. The aim is accepted work per week weighed against each
     subscription's price, so that capacity can be shifted where it pays.
  6. A harness is not one vendor (2026-12-10). Antigravity already serves
     Claude models, and other companies' models can run inside Claude Code or
     Codex through compatible connections. Bringing such a provider in is a
     future avenue; the contract leaves room for it.
- **What counts as done** (2026-12-08): a city role is moved to Antigravity by
  one line of the city's settings and does its work there with what the other
  two harnesses give it: mail into its turns, its skills, the alert, a capacity
  meter and a route. Matching Claude Code's phone access is not part of done.
  Reason: the aim now is capacity, which means hands, and phone access for an
  Antigravity session is a problem of its own.
- **A user with no Gemini account sees nothing fail and nothing nag**,
  wherever the harness ships (2026-11-28).
- **A Gemini build is reviewed by a model of another family** (2026-12-10).
- **Standing decisions that shape the design**: upstream Gas City's own
  mechanism is the default, and a departure needs a recorded reason
  (2026-11-17); the city follows Gas City's releases with a small patch series
  that shrinks as its fixes go upstream (2026-12-10); nothing parks ready work
  or idles capacity (2026-11-28); everything the city runs in Antigravity names
  its model and never depends on the host's saved default (2026-12-07 and
  after); convention is the default, and a departure names it (2026-12-10).

## What the envoy answered from the record

- **Which role proves done.** Two roles and one tool: a rig's build group and
  a hand that works alone are each moved to Antigravity for one real piece of
  work and moved back, and the alert is proved apart, from a session in a
  scratch city. The operator named hands as the aim, so a group alone cannot
  prove done; the alert is held only by roles this change does not move.
- **What holds where a harness lacks what a role needs.** The move is refused,
  with the gap named, where the line is checked and at the start. No model or
  effort is ever substituted. A refusal refuses the move, never the work: the
  role stays on, or goes to, a harness that can serve it (the decision of
  2026-11-28).
- **The unit the measurement records.** The piece of work, a bead a session
  claimed and closed. Parts and features are the sums, by the store's
  parentage. The record is one store that the operator's work line on the
  queue, the model configuration and when to spend capacity reads
  (workflow-deep-dive, decided 2026-12-10).
- **Where the contract lives.** Two layers under one contract: a session's
  mechanics stay in Gas City's provider layer, and everything else is one
  program of the pack ([Approaches](#approaches)).
- **The check is never switched on so as to take a working harness out of work
  it does now.** Where it would refuse a seat that Claude Code or Codex serves
  today, it stays off for that seat on that harness until the gap is closed or
  the need is shown not to require it.

## The boundary

An adapter says what its harness can run, starts exactly what it is told, and
records what ran. It assigns no model. Which model a kind of work takes, the
shape of the capacity table, and when capacity is spent belong to the
workflow-deep-dive line, which also holds model-policy's table and
capacity-to-spend. This change serves that line: it gives it harnesses that
answer the same questions the same way, and the record it steers by.

## Approaches

Gas City's provider layer already holds a session's mechanics for each
harness: the start, the prime, mail and nudges into a turn, skills, continuity,
readiness and trust. For the sessions it runs on Claude Code and Codex it also
records each model call's model and tokens. It holds no meter, no route, no
sign-in state, no record for Antigravity, and nothing that says what a session
was finally started with. The pack holds meters and routes, and names a
harness in about fifteen places of its own, nearly all for Claude Code and
Codex alone.

1. **Two layers under one contract. Chosen.** The contract is one record. A
   session's mechanics stay in Gas City's provider layer, each harness on Gas
   City's builtin, and where a builtin falls short the fix is a small patch in
   the pack's series, prepared for upstream. Everything that layer does not
   hold is one program of the pack with an adapter per harness. This is
   principle 4 read exactly, with principle 1, and it keeps the series small.
   Its cost is that the contract spans two codebases, so its conformance is
   checked two ways ([Tests](#tests)).
2. **All upstream.** The contract is Gas City's provider layer, and meters,
   model lists and run records are proposed there. One layer, wholly native;
   but the series grows long where the operator wants it small, and meters,
   routes and the value record are WeForge's own concepts with no home
   upstream.
3. **All in the pack.** Each harness is wrapped by the pack's own launcher and
   hooks, and Gas City sees one plain provider. One codebase; but it rebuilds
   what upstream already has, which the standing decision of 2026-11-17
   reverts.

The convention for this problem is ports and adapters, with the port owned by
its consumer and kept small (library record, 3); the first approach follows it.

## Design

### Three words where the city has one

"Provider" means three things in the city today, and Antigravity shows them
apart.

- A **harness** is the program that runs a model as an agent. The contract
  uses Gas City's own names: `claude`, `codex`, `antigravity`.
- An **allowance** is a quota that a subscription meters on its own: Claude's
  week, with Fable's cap inside it; Codex's week; Antigravity's Gemini group;
  Antigravity's Claude-and-GPT group. An allowance is reached through one
  harness's sign-in.
- A **family** is who made a model. It is what "reviewed by a model of another
  family" compares. Opus run inside Antigravity is another family than Neon on
  the same harness.

Every model a city can run has all three: the harness that runs it, the
allowance it draws on, and its family. A provider of another company brought
into a harness later is a new model entry with its own allowance and family,
and needs no new adapter. This is the room principle 6 asks for.

**A recipe is not one model.** Antigravity's orchestrators run two models in
one turn, a planner and an executor, each with its own effort, and the two may
be of different families. The contract calls such an entry a recipe. A recipe
has no family or allowance of its own: its leaves have them. A recipe is asked
for with each leaf named, model and effort; one whose leaves are left to the
harness's saved settings is refused. Its families are the set of its leaves'
families.

### The contract

The contract is the list of what a harness gives. It has nineteen items in two
halves. The adapter is where a harness's own model of sessions, hooks and
quotas is translated into this list, so that nothing outside the adapter
learns the harness's terms (library record, 1). The list holds what WeForge's
callers use and no more (library record, 6).

**A session's half**, kept in Gas City's provider layer:

1. A start on exactly the model and effort named, with the role's prompt,
   unattended, with no dialog a person must answer.
2. The prime, at a start and after a resume.
3. Mail and nudges reach the session's next turn with no command of its own.
4. A nudge opens a turn in an idle session.
5. The city's and the pack's skills are found.
6. A tool the city declares for an agent is callable in its session. The alert
   is such a tool.
7. Continuity, in three parts: (a) resume and handoff; (b) a hook before the
   harness compacts a conversation; (c) Gas City's context advisory, which
   tells a long-lived session that a handoff is due.
8. The controller can tell a session's state, in five parts, each declared and
   tested on its own: (a) ready; (b) busy; (c) idle, with when it was last
   active; (d) waiting on a prompt; (e) out of quota.
9. A hook sees an agent the session starts of its own, and can answer the
   call.

**The city's half**, in the pack's program:

10. The harness's command and version.
11. The sign-in's state, and when it lapses where the harness tells it.
12. The models and recipes offered, each model with its allowance, its family,
    and how its effort is written.
13. The meters of each allowance.
14. The exact start form of a model and effort, or of a recipe, or a refusal.
15. A print-mode run, bounded and unattended.
16. What ran: each model with its tokens, from the harness's own record.
17. What the adapter declares of each item of this list: native, met by a
    named other means, or absent.
18. The harness's own channels: what reaches a session that the city did not
    give it. Its sign-in, its own memory, its saved settings and default
    model, its global skills and configuration, its conversation history, a
    process of its own that keeps running. The adapter names each, where it
    lives, and whether a city session is kept from it, and how, or
    deliberately inherits it, and what follows. Every adapter must declare
    this item in full: a channel the city never gave a session is how private
    matter leaks, and how a saved default moved the city's model without
    anyone meaning it (2026-12-06).
19. Remote access, as the harness itself offers it.

Item 18 answers the handover's open question on memory: the contract names a
harness's own memory as a channel each adapter declares, and unifies nothing.
The move of every agent off Claude's own memory stays its own change. Item 19
is declared by each adapter and required of no role by this change.

### `weforge-harness`

The program is built as `weforge-forge` is: `weforge-harness <verb> --harness
<name>`, also run as `gc weforge-method harness`. It prints one line of JSON.
Exit 0 is a result, 1 is `{"error": …}`, and 3 is `{"refused": …}` with the
reason. One adapter per harness, one module each behind one interface, chosen
by the name. A caller reads the fields it needs and ignores the rest, and the
output grows only by addition (library record, 8, 10).

| Verb | It answers | Item |
| --- | --- | --- |
| `version` | The harness's command and its version | 10 |
| `login` | One of four states, below | 11 |
| `models` | Each model: its name as the harness lists it, its display name, family, allowance, the efforts it takes and how an effort is written (a flag, part of the name, or a setting); each recipe with the leaves it permits | 12 |
| `meters` | Each allowance's windows: what is left, as exactly as the harness gives it; when the harness measured it; which window it is, by its reset; and, where a reading is noisy, each sample taken and their spread | 13 |
| `form` | For a model and an effort, or a recipe with its leaves: the provider options, arguments, settings and environment that start exactly that; and, for the harness, how its provider is declared | 14 |
| `run` | Runs one prompt in print mode, bounded by a timeout, its input closed; answers with the result, what was asked and what ran | 15 |
| `ran` | For a session or a harness's own conversation, over a span of time: each model that ran, with its family, allowance and tokens by kind; and, for the host, every such use the harness's records hold | 16 |
| `declares` | The adapter's word on each of the nineteen items, with the harness version each was checked on | 17 |
| `channels` | The harness's own channels, each with its disposition, and what the inherited ones hold on this host | 18 |
| `check` | Each line of the city's configuration that cannot be honored, with its gap | below |
| `prove` | The live probes of the session's half ([Tests](#tests)) | — |

**`login` tells four states.** `signed-in` means a call that generates
nothing has just shown the sign-in to work, or showed it within a short time
the adapter states. `configured` means credentials are stored and nothing has
verified them. `signed-out` and `absent`, where the harness is not installed
or was never signed in, complete the four. A stored credential is not a
working sign-in: a route is written only to a harness that is `signed-in`.

**`run` tells how its read-only is kept.** A caller asks for `enforced`, where
the harness itself stops a write, or accepts `instructed`, where the agent is
told to change nothing and nothing stops it. The adapter declares which it
gives and refuses a run that asks for more.

Three rules hold in every adapter.

**`form` never emits a form the harness would replace.** It builds a form only
from the models and recipes the harness lists, in the way that harness writes
them, and refuses anything else with the reason. For Antigravity that means an
effort is part of a single model's name, a recipe's leaves are written in its
settings, and no effort flag is ever written. The fault of 2026-12-10, where a
route named one model and another ran, is closed here, at its root.

**What ran is compared with what was asked at the start.** `run` and `ran`
report the models the harness's own record names. A run whose record names a
model that was not asked for ends as a refusal that names both, and its answer
is not given as the run's result. For a recipe, every model that ran must be
one of the leaves asked for. An effort is compared where the harness's record
shows it, and each adapter declares whether it does. The intended action and
the action taken are both data, so a caller can compare them (library record,
4).

**`meters` reports what was measured and chooses nothing.** It keeps the
harness's own precision, each sample and its time. Which figure is safe to
admit work against is a capacity policy, and belongs to the workflow-deep-dive
line.

Every place in the pack that now decides by which harness it is, builds a
harness's command line or reads a harness's own files calls the adapter
instead: the meter's readers, the route tool, the policy's fragment, its doors
on an agent's start, its second-harness run and its shell guard, the readers
of each harness's session files, the launcher, the model-list check and the
hand command.

### The start, its receipt, and what is verified

Checking a route when it is written does not check what is finally started.
Gas City applies a session's own overrides and a work bead's one-shot options
for model and effort after the route is resolved, and it keeps no record of
the command line it then runs. A plan's task can carry such an option today.

So every session the city starts on a harness goes through the pack's
launcher, which that harness's provider names as its command. This is Gas
City's own key for a provider's program, and the hand's provider uses it
today. The launcher is given the final command line, after every override,
and at each start it does five things in order:

1. It asks the adapter to read the model, effort and settings in that command
   line and to verify them as `form` would.
2. Where an override cannot be honored, it refuses the override: the session
   starts on its route's own checked form, and the refusal is kept on the
   receipt and told to the Mayor. Where the route's own form cannot be
   honored, it starts nothing, keeps the refusal, and
   [recovery](#recovery-work-returns-to-a-harness-that-can-serve-it) moves the
   role.
3. It composes the harness's settings into one object. For Antigravity these
   are the trust of the session's exact directory, which the series' patch
   leaves out as soon as a command names settings of its own, and a recipe's
   leaves. A test holds the two together.
4. It writes the **receipt**: the session, its alias, the harness and its
   version, the effective request (model and effort, or a recipe with its
   leaves), any refusal, and the time. Receipts are one file of the city's,
   beside the meter's readings, one line for each start.
5. It replaces itself with the harness, having written nothing to the
   session's terminal.

If the launcher cannot ask, because the table cannot be read or the adapter
fails, the session starts as Gas City composed it and its receipt says
`unchecked`. A launcher that stopped every start in a city would be the worse
failure.

**An execution is verified, not as asked, or unverified.** An execution is one
session's work over a span: a piece's attempt, or a print-mode run. It is
*verified* when its start's receipt is checked and every model that `ran`
shows over its span is the model the receipt names, or one of its recipe's
leaves. It is *not as asked* when a model differs. It is *unverified* when
its receipt is unchecked or missing, or the harness's record cannot be read.
The comparison is always with the receipt, never with the role's present
route: a route changes while its earlier sessions run on, and a short run is
long over when anything looks.

**A review counts only when its execution is verified.** The rule that a build
is reviewed by a model of another family is kept at the part's gate, before
the merge: each review of the part must be a verified execution whose families
share none with the executions it reviewed. A mixed-family recipe therefore
cannot review work by either of its families, and this design relaxes nothing
for it; a relaxation would be the operator's. A review that is not as asked or
unverified is void, and recovery has it done again. The wake's sweep makes the
same comparison for running and lately ended sessions, so that the gate seldom
finds anything.

Until part 3 puts the launcher in front of Claude Code and Codex, their starts
have no receipt and their executions are unverified, as they are today. That
is declared by a waiver, below, and the gate's rule applies to a route this
change newly enables from the day it is enabled.

### What a seat needs, and the check

A line can be checked only against a stated need. The pack names the seats a
session sits in and lists, for each, the contract's items it must have:

| Seat | Who sits in it | Needs |
| --- | --- | --- |
| Worker | A role of a build, started by the controller | 1, 2, 3, 4, 5, 8a to 8d, 16 |
| Hand | A hand, alone or with a person | 1, 2, 3, 4, 5, 7a, 8a to 8d, 16 |
| Standing | The Mayor and the liaison | 1 to 6, 7a, 7c, 8a to 8d, 16 |
| Run | A print-mode run | 15, 16 |

A session's needs are its seat's list together with what its own resolved
configuration requires: an agent that declares a tool server needs item 6,
whatever its seat, and an agent of a city whose table has the policy's shape
needs item 9. The lists are the pack's data, kept beside the adapters, and a
city does not loosen them. Item 16 is in every list: a seat on a harness whose
record cannot be read can never be verified.

`check` reads the city's resolved configuration and its capacity table and
refuses each line it cannot honor, naming the gap:

- a session on a harness whose adapter declares one of its needs absent;
- a harness that is not `signed-in`;
- a model its harness does not list, an effort that model does not take, or a
  recipe whose leaves are not all named;
- an argument, an option or an environment setting that belongs to another
  harness than the line's own, such as Claude Code's Remote Control flag handed
  to `agy`;
- a provider declared so that the controller would write a form `form` would
  refuse, such as an effort flag on Antigravity, or one whose sessions do not
  start through the launcher.

The route tool runs `check` before it writes a route, the hand command before
it starts a hand, and the pack's doctor check on the city's configuration as it
stands. A refused route leaves the role on the route it had.

**A gap the city already lives with is declared, not enforced.** Where the
check would refuse a seat that a harness serves in the city on the day the
check is switched on, the pack's data carries a waiver for that harness, seat
and item, with its reason and its date. `check` lists a waived gap in its
answer and does not refuse it, so no gap is silent and no working harness is
taken out of work. A waiver keeps existing work going and does nothing else:
it is never written for a route this change newly enables, and it never makes
an unverified execution count as verified. A waiver ends when the gap is
closed or the need is shown not to require the item.

**The absent harness.** An adapter whose harness answers `absent` to `login`
has no meter line, no warning and no check of its own. It is refused only
where a line names it. This is the condition of 2026-11-28, kept in one verb.

### Recovery: work returns to a harness that can serve it

A refusal refuses the move, never the work. Three things call for recovery: a
start the launcher refused, an execution found not as asked or unverified
where it must be verified, and a worker that sits idle holding a claim. The
pack has one procedure for all three, run by the launcher's refusal, the
sweep and the gate, and it rests on Gas City's own means:

1. **The evidence is kept.** The receipt, the harness's record and the
   execution's line in [the record of what ran](#the-record-of-what-ran) stay,
   with what it cost.
2. **The session is closed.** Closing a session releases its claim at once:
   Gas City sets the bead open and unassigned again, still routed to its role,
   so the role's next worker claims it at its own start, which needs no wake.
3. **A void result is done again.** A step that a not-as-asked or unverified
   execution had closed is opened again, unassigned, so that the formula runs
   it again; its earlier result is not counted.
4. **The role goes to a route that can serve it.** Where the fault was the
   route (a refused start, or a run not as asked), the role moves to a route
   that passes `check` now and whose allowance is not stopped: the route it
   left, where that passes, and otherwise another of its group's standing
   routes. A worker that only stalled keeps its route, and a second stall on
   the same step moves the role. The move is written to the routes' state.
5. **The Mayor is told**, each time, with the step and the cause. Where no
   route passes, the telling is all there is: that is the one case in which
   work waits, as it does when every allowance is spent.

A refused hand start leaves the charge as it was, writes the refusal on the
charge's bead, and names to the caller the harnesses that can serve the seat;
the sweep's case for a charged hand that has not started carries the reason to
the Mayor.

**The idle worker.** Gas City has a backstop of its own for a pool's worker
that holds one claim and has been quiet: it sends the claim's nudge again by
typing it into the session's pane, three times, and then recycles the
session. It needs to know when the session was last active. Whether that
reached the Antigravity reviewers that sat idle in the week of 2026-12-08 is
the first thing part 1 establishes. Until item 4 is proved for a harness, the
sweep adds a bound of its own for workers on it: one that is alive, idle and
holding a claim for fifteen minutes, which Gas City's backstop has not
recycled, is recovered by steps 2 and 5. The sweep is an order of the city's
that runs every five minutes, and no session's turn has to open for it.

### The Antigravity adapter

Antigravity is built first. Each item is given by the harness's own means.
"Proved" means the live CLI has shown it, on agy 1.5.20 on the city's host;
"to try" means agy's own documentation describes the means, and a live probe
settles it in a scratch city in the part that first uses it. An item whose
probe fails stays declared absent and the sessions that need it stay refused;
where the proof of done rests on it, the finding returns to the liaison as a
collision.

**A session's half**, on Gas City's builtin `antigravity` provider, started
through the launcher:

1. *Start.* Proved, with the series' trust flag, which trusts the session's
   own directory for that run. The provider is declared with no effort flag,
   through Gas City's own option schema and with no patch, and the launcher
   composes the settings.
2. *Prime.* Proved: Gas City's hook runs before each model call.
3. *Mail and nudges into a turn.* Proved, by the same hooks.
4. *A nudge opens a turn in an idle session.* Absent until shown. Gas City
   queues a nudge for this harness, and its dispatcher is meant to type it
   into a quiet session; on 2026-12-07 that did not wake a hand. Part 2
   establishes why, and the fix is a small series patch prepared for
   upstream. The hand's seat needs this item, and the proof of done rests on
   it. For the worker's seat the adapter declares the item met by another
   means: Gas City's backstop and the idle worker's bound above, which end in
   a fresh worker that claims the step at its own start.
5. *Skills.* Proved, by the series' two patches: Antigravity's skills
   directory, and copies in a session's directory, since agy does not follow a
   link that leaves the workspace. To try: agy's own `skills.json`, which
   declares a skill path outside the workspace; if it serves, it replaces the
   copies and that patch shrinks.
6. *Declared tools.* Absent: Gas City projects an agent's tool servers for
   Claude Code and Codex and not for this harness. agy's own form is a plugin
   in the session's directory that carries the server's configuration. A small
   series patch writes it, to try. The alert's proof rests on it.
7. *Continuity.* (a) Resume and handoff: proved. (b) A hook before compaction:
   absent, agy has none. (c) The context advisory: absent, it does not reach
   this harness.
8. *The controller's reading.* (a) Ready and (b) busy: proved. (c) Idle, with
   the last activity, and (d) waiting on a prompt: to try, in part 1, since
   the idle worker's bound reads them. (e) Out of quota: to try; the meter
   tells the Mayor of a stopped allowance either way.
9. *A hook on an agent's start.* agy documents a hook before each tool that
   can refuse or rewrite the call. To try, and wired when the policy is
   switched on.

Since the standing seat needs 6 and 7c, the Mayor and the liaison are refused
on Antigravity under this change. With phone access, these are what a liaison
on Gemini 4 Neon still waits on.

**The city's half:**

10. `agy --version`.
11. The meter's reading doubles as the verifying call: it generates nothing,
    and answers with an authentication error where the sign-in does not work.
    The sign-in file's presence alone is `configured`. agy does not tell its
    lapse, and the adapter declares so.
12. agy's own listing of models, which starts no conversation. The adapter
    adds each model's family and allowance: Gemini models draw on the Gemini
    group, Claude and GPT models on the other. An orchestrator is listed as a
    recipe, with the planners and executors it permits.
13. The reading the meter takes today, which starts no turn and spends no
    quota, now for both groups, each with its weekly and its five-hour window,
    in agy's own fractions and no longer rounded to whole points. agy answers
    a reading from one of two snapshots at random, about half a weekly point
    apart; the adapter takes more than one sample and reports each, with
    their spread.
14. As the first rule above says.
15. The print-mode form the harnesses skill records: the model named, the
    timeout with its unit, the input closed. Its read-only is `instructed`:
    agy's plan mode tells the agent to change nothing, and nothing stops it.
16. agy keeps each step's model and tokens in the conversation's own
    transcript, under its state directory. `ran` reads it there, and its
    slugs carry the effort.
17. What this section says of each item, with agy 1.5.20 as the version
    checked on.
18. Each channel with its disposition:
    - *The sign-in.* Inherited, since the city has no other. A run that
      refreshed the token and could not save it left the host signed out on
      2026-12-07. Every agy the city starts, a session, a run or a reading,
      is therefore started with the setting that saves a refreshed token to
      the sign-in's file, which the meter's reading already uses and which
      left the sign-in whole in its proof.
    - *The saved default model and an orchestrator's saved leaves.* Excluded:
      every form names its model, and a recipe names its leaves.
    - *The global configuration directory*, through which skills, plugins and
      tool servers reach every session on the host. To try whether a session
      can be started without it. agy's documentation says a global tool
      server applies to all sessions, so the likely answer is inherited. Then
      the rule is the one the operator set on 2026-11-29 for the craft's
      skills: what a city session must not see is not kept in a harness's
      global configuration on a city's host. `channels` reports what that
      directory holds, and the live probe compares the tools and skills a
      session actually has with the set it was meant to have, not only that
      the alert is there.
    - *The always-running daemon*, which holds plugins' connections until it
      is restarted. A city session is an agy of its own in a terminal and
      does not run on the daemon.
    - *The operator's conversation history*, below.
    - *A memory across conversations.* Whether agy keeps one is established
      in part 1 by reading its state directory, and declared either way.
19. agy has its own remote access, the daemon's browser view. Declared. Its
    flag replaces a start's prompt with its own first input, so a session that
    is given a prompt is not started with it.

**A city run and the operator's history.** A conversation the city started is
taken out of the operator's history once its session has ended and its lines
in the record of what ran are final. agy's own command removes the entry from
the history and leaves the conversation's files, the transcript among them,
where they were, so what ran can still be read and a run can still be
recovered. What is given up is finding a city run in agy's own list of
conversations. A print-mode run's conversation is taken out when the run's
line is final. If a probe finds a way to keep a city run out of the history
from its start, that way replaces this one.

What the city learns about agy stays in the harnesses skill's file for it,
which is the adapter's own record: a fact goes there with how it was
established and on which version, as that skill's rule says.

### The Claude Code and Codex adapters

For these two, starting and metering are moved and observing is extended.

**Moved as it is.** What the pack already does for each harness goes behind
the interface unchanged: the meter's two readers become their `meters`; the
route tool's effort forms and the policy fragment's per-harness settings
become their `form`; the launcher's flags that name a session and start Remote
Control become Claude Code's own start; the policy's doors on an agent's start
(Claude Code's agent tool, Codex's spawn), its second-harness run and its
shell guard's list of harness commands are asked of the adapters; the
model-list check asks `models`, and the version reading asks `version`. Their
session half is Gas City's builtins, which already give it. A move changes
where code lives and not what it does, and the proof is the tests the pack
already has for each of these: they pass unchanged, except where a test names
the module that moved.

**Extended.** The pack's present readers of each harness's session files tell
a turn's model and hold no tokens, and Codex's reads a turn's context, which
is written before a model call completes. They cannot become `ran` by moving.
`ran` for these two is new work: completed model calls only, their tokens by
kind (input, output, cache read, cache written), cumulative counters read as
differences, a call counted once, an agent a session started counted with its
session, and a reading that takes up where its last one ended and never walks
a harness's whole session tree for one lookup.

**Gas City's own record is the cross-check.** Gas City keeps each model
call's model and tokens for the sessions it runs on these two harnesses.
`ran` does not read from it, because one reader must count both a session's
use and the host's other use for a share's arithmetic to hold, and Gas City's
record holds neither a print-mode run, nor a session Gas City did not start,
nor Antigravity. The live probes compare `ran` with Gas City's record for a
session both saw, and a difference is a finding. This is a departure from
upstream's own mechanism, recorded with this reason; the registration of
Antigravity in Gas City's record is prepared for upstream, and if upstream
comes to hold all of it the adapters' readers narrow.

**No special case in either direction.** After part 3 the three adapters stand
behind one interface with the same verbs, each harness's sessions start
through the launcher with a receipt, and each adapter declares all nineteen
items, its gaps as Antigravity's are declared. Known ones: Gas City wakes an
idle Claude Code session live and queues the nudge for Codex, as for
Antigravity; Codex may let a hook refuse an agent's start without changing it;
neither tells its sign-in's lapse in one plain way. Each harness's own
channels are declared with their dispositions: Claude Code's own memory, which
the liaison's start already turns off by an environment setting, its saved
settings and its global skills and agents; Codex's saved configuration and its
own session files. Where the shared cases of [Tests](#tests) find a difference
in what these two harnesses do, it is recorded as a finding before anything is
changed. The harnesses skill gains a file for Claude Code when the first fact
is written there.

Putting the launcher in front of a harness changes its provider's declaration,
and the controller may restart a session whose declaration changed. For Claude
Code and Codex the Mayor chooses the seam at which that is done.

### The lines that move a role

**The capacity table's two keys.** A provider's entry in `capacity.toml` may
name its `harness` and its `allowance`, the adapter's name for one of that
harness's quotas. An entry that names neither is its own harness with its one
allowance, so a table written before this change reads as it did. An entry's
existing `reader` key is still read, each reader's name implying its harness;
an entry whose two keys disagree is refused. In WeForge's own city the
`gemini` entry gains `harness = "antigravity"` and keeps its name, so its
readings carry on, and Antigravity's Claude-and-GPT group becomes a second
entry on the same harness with its own meter line, under a name the city
chooses:

```toml
[providers.gemini]
harness = "antigravity"
allowance = "gemini"

[providers.antigravity-3p]
harness = "antigravity"
allowance = "3p"
```

A class then holds a model under such an entry as it does under `claude` and
`codex`. Which class a model sits in, and which work takes it, stay the
table's owner's. The workflow-deep-dive line owns the table's shape; these
keys are additive, and that line may carry them into whatever shape it gives
the table.

**A build's roles.** The line is the one the Mayor already has: the group's
route, set to a model the table holds. The model belongs to an entry, the
entry names its harness, so naming the model moves the harness, and the same
line with the other model moves it back. The route tool writes the provider as
Gas City knows it, `antigravity` and never the table's key, with the adapter's
`form`. No route is written by hand, so no reading command can erase one. That
a reading command writes at all stays that finding's own fix.

**Another family.** The rule compares families, which `models` gives, where
the tool today compares providers. The route tool refuses a pair of routes
whose families overlap when it is asked to pair them, and the part's gate
holds the rule for what actually ran. Neon implementing with
Opus-in-Antigravity reviewing passes; Neon with Neon is refused, whatever the
entries are called.

**A hand.** Gas City gives a session its provider from its template and offers
none per session, and its hooks, its skills directory and its readings follow
the provider's builtin. So the pack declares the hand once per harness, each
on that harness's builtin through the launcher, which asks the adapter for
that harness's own way to name the session and for its start form. The
session's alias, the charge, the claim and the close do not change. A session
keeps its harness for its life, so a hand's line is the line that starts it:

```sh
gc weforge-method hand <rig|city> <slug> [--harness <name>]
```

Today every hand starts on Claude Code, whatever the city's own provider is,
and the command refuses any other. With no `--harness` a hand now starts on
the harness of the city's own provider, the one its `[workspace]` names. For a
city on Claude Code nothing changes; a city on another harness, which could
start no hand before, gets its hands there. The present template stays as
Claude Code's hand, so a session started before the change is not disturbed.
Moving a hand back is starting its next charge on the other harness. Where a
city's table has the policy's shape, the kind's own line decides, and
`--harness` against it is refused as `--kind` against a phase is.

**The standing sessions.** The Mayor's and the liaison's lines in `city.toml`
are not changed by this change. `check` reads them, and refuses a provider
line that would leave a model, an argument or a need behind on the wrong
harness.

### The record of what ran

Principle 5's record is one file of the city's, kept beside the meter's
readings and the receipts and, like them, outside git and the planning store.
The workflow-deep-dive line reads it; this change ships no report of its own.

**One line for each execution.** A piece is a bead a session claimed: a
convoy's task or step, or a hand's charge. Each attempt at a piece is an
execution and has its own line, so a worker that spent quota and crashed, and
the worker that replaced it, are two lines of one piece. A print-mode run is
an execution too, and its line names the session and the piece that asked for
it. A line holds:

- the piece: its bead, its scope, its role or kind, and the part and feature
  above it, from the store's parentage;
- the session, its harness and the harness's version;
- what was asked, from the start's receipt;
- what ran, from the adapter's `ran` over the execution's span: each model
  with its family, its allowance and its tokens by kind, split at each reading
  of the meter that fell inside the span;
- whether the execution is verified, not as asked or unverified;
- how it ended: closed, released, recovered, or the session gone.

**A line is rebuilt, never lost.** Everything a line holds can be read again:
which session claimed which bead and when, from Gas City's event log and the
store; what was asked, from the receipts; what ran, from the harness's record;
the readings, from the meter's series. So a line has no writer that must
succeed at one moment. A pass of the sweep writes each line that is missing or
not yet final, keyed by its bead, session and claim so that it is written
once. A line is final when the execution has ended and the harness's record
has been quiet for a short time, since a close inside a tool call comes before
the last usage is written. Nothing waits on a line, and a close is never
stopped for one.

**Review's verdict.** A verdict is a line of its own that names what it
judged: the piece, the revision that was reviewed, each lane's verdict where
a formula has lanes, the round in which the piece was accepted, and the
executions that reviewed, which must be verified for the verdict to count. A
piece is *accepted in the first round*, *accepted after so many returns*,
which is the rounds less one and never the number of lanes, or *not
accepted*. Three states are kept apart from those: *pending*, not yet judged;
*unreviewed*, closed by a formula that reviews nothing at that step; and
*unavailable*, where the store does not hold what the mapping needs. A hand's
charge takes its verdict from the review of its proposal through the forge
contract, which names the head it judged; a later head has no verdict until
it is reviewed. The mapping from the store's fields is written for each
formula the city runs before part 5 is built, and a formula with no mapping
yields *unavailable*, never a guess.

**The standing sessions.** The Mayor and the liaison claim no bead, and a
reading of 2026-12-11 puts them near a third of Claude's tokens. Each standing
session gets one line a day of the same form, its tokens split at the meter's
readings like any other, and no verdict.

**A line holds facts; the share is the reader's estimate.** With several
sessions on one meter at once, no reading gives one execution's debit. The
store's written description gives the method and its limits:

- Work is divided over the intervals between two successive readings of an
  allowance in the same window. An interval's movement is divided among
  everything the host's records show on that allowance in that interval, by
  tokens: the lines' own, and, from `ran` for the host, the use no line
  explains, such as the operator's own sessions and the crafting circle.
- The host's other use keeps its share under its own name. It is never spread
  over the pieces.
- Use of the same account from another machine is seen by no record on the
  host, so every share is an upper estimate and says so.
- A share is *unavailable* where a window's reset falls inside the interval,
  where the movement is within the spread of the meter's samples, or where a
  record could not be read.

Tokens are a rough weight: in the reading of the burn by role, leaving cache
reads out halved the Mayor's share, and the description says so.
The store holds no price: weighing accepted work against a subscription's
price is the reading line's.

The description of the file is part of the pack's documentation and is a
contract that grows only by addition.

## Tests

1. **The shared cases.** One set of cases for the city's half, run against
   every adapter with stand-in CLIs, in the pack's flake check, as the forge
   contract's tests run against a stand-in `rad`. The set holds the refusals
   as well as the answers: a gap that must be declared, a form that must be
   refused, a run whose record names another model, a recipe with an
   unpinned leaf, a launch whose override cannot be honored. An adapter that
   fails to report a gap fails the test. One suite passing against a stand-in
   and against the real thing is what makes it a contract (library record,
   7); stated intentions that nothing checks drift and mislead (library
   record, 3, 4).
2. **The dispatch test.** It fails where the pack's code outside the adapters
   builds a harness's command line, reads a harness's own files, or decides by
   which harness it is. A harness's name as data is allowed: in packaging, in
   a city's configuration, in the kinds of file the city-move command lists.
3. **The live probes.** Stand-ins cannot show a real harness waking, finding
   its skills or keeping its word on a model, and a vendor's CLI changes
   without notice and runs none of WeForge's tests (library record, 7, 9).
   `prove` starts, in a scratch city, a real session of a seat on one harness
   and checks each item the adapter declares, reading what ran from the
   record. It also proves recovery: a start made wrong on purpose is
   recovered, and its work completes on another route. A part that first
   enables a seat or an item on a harness runs the probes for what it enables
   before any route uses it. Afterward the probes run when a harness's
   version, its adapter or the contract changes, never for a change of
   prompt, inside a budget stated from the meter before they start. Their
   result is the evidence for what the adapter declares, with the version it
   was checked on. A harness whose installed version is not the one its
   adapter was checked on is due the probes; `check` says so and refuses
   nothing for it.

## How it is proven

Done is proved three ways, each reading the model that ran from the record of
what ran, never from the route:

1. **A build group.** One rig's implementation group is routed to an
   Antigravity model by its one line, builds one real part, is reviewed by a
   verified execution of another family, and is routed back by the same line.
2. **A hand.** A hand that works alone is started on Antigravity for one real
   charge and carries it out with mail into its turns, its skills, and a
   nudge that wakes it. Its next charge starts on Claude Code.
3. **The alert.** A session in a scratch city on Antigravity, holding the
   channel's tool and the set of tools it was meant to have, rings a test
   target.

Each runs inside a budget stated from Gemini's meter first, as the Mayor's
rule of 2026-12-08 asks of every city run in agy.

## The parts, in order

Each part lands alone, and each start path it enables lands with its own
checks and probes.

1. **Antigravity's worker, regular and safe.** The interface and
   `weforge-harness`, with `version`, `models` and `form` for all three
   harnesses, Claude Code's and Codex's being their present forms moved, so
   that the route tool can write every route through `form`. Antigravity's
   whole city half. The table's two keys, the route tool's check of a route,
   and families in the review rule. The launcher in front of Antigravity's
   sessions, with receipts. Verification, the gate's rule for routes this
   change enables, recovery, and the sweep's bound for the idle worker. The
   probes of the worker's seat on Antigravity. The city's Gemini builds then
   need nothing written by hand, the effort fault is closed, and a stalled or
   wrongly started worker's step returns to the queue with no one watching a
   pane.
2. **Antigravity's hand and its tools.** Waking and declared tools as series
   patches, the remaining items marked to try, the hand per harness with the
   check of its start, and their probes.
3. **Claude Code and Codex.** The rest of their adapters moved; `ran` for
   them; the launcher and receipts for their sessions; the dispatch test
   switched on.
4. **The check, everywhere.** The seats' needs with what a configuration
   requires, the doctor check, and the waivers.
5. **The record of what ran.**
6. **The proof of done.**

Capacity comes first in this order. The first Gemini build under part 1 runs
only after a review route of another family has been seen to run as named,
from its receipt and its record.

## What changes, by repository

- **weforge-method.** The adapters and `weforge-harness`; the launcher in
  front of every session, the receipts and recovery; the capacity program's
  readers, table, routes and review rule; the gate's rule; the policy's
  harness-specific code; the hand command and the hand declared once per
  harness; the wake's sweep; the record's pass; the doctor check; two patches
  in the Gas City series; the harnesses skill; the documents below.
- **A city.** Its `capacity.toml` may name `harness` and `allowance`.
  WeForge's own city adds them as above, declares its `antigravity` provider
  with no effort flag, and names the launcher as each harness's command, part
  by part.
- **weforge-commons.** The decision below.
- **weforge-internal.** Its sign-in watch knows two harnesses and answers
  "unknown" for any other. A finding filed there asks it to read `login`.
- **Upstream Gas City.** Four filings prepared for the Mayor, none filed by
  this change's sessions: the builtin `antigravity` provider writes an effort
  flag beside a model whose name carries its effort; the wake of an idle
  Antigravity session; the projection of an agent's tool servers for
  Antigravity; and Antigravity's place in Gas City's own record of model
  calls, with a note that nothing durable records what a session was finally
  started with.

## The records

- **weforge-commons**, beside the forge contract's record, since it binds the
  pack, a city, the packaging of the harnesses and weforge-internal: a session
  runs on the harness its city names, and the factory reaches each harness
  through the harness contract, whose items and verbs the record counts as the
  forge contract's record counts its verbs.
- **The pack.** An ADR for the two halves and `weforge-harness`. It amends the
  capacity record, in which a reader belongs to a provider, and the record of
  the pack's departures from upstream, which gains two with their reasons:
  the launcher stands in front of every session, since Gas City keeps no
  record of a session's final start and offers no check before it; and `ran`
  reads each harness's own record where Gas City holds one of its own for two
  harnesses. The upstream documents, the roadmap, the commands' help and the
  descriptions of the two files follow.
- **gemini-harness's open pieces.** Its trial is done by the builder trial of
  2026-12-10 and 11 and by this change's proof. Its store of what the city
  learns about agy closes into the harnesses skill's agy file as the adapter's
  record. Its deploy's re-run of the skills proof becomes a probe.

## Answered from silence

Answers the liaison gave as envoy, and choices the design made, that no
decision, standing decision or principle of the operator's covers. Each gives
what was chosen and what it rests on.

The liaison's answers:

- **Every proof reads the model that ran from the run's own record, never the
  model requested.** On 2026-12-10 review routes named one model and another
  ran; a proof that trusts the request proves nothing.
- **A city run's conversation is taken out of the operator's history after its
  record is final**, unless agy can keep it out from the start. The history is
  the operator's own, and the city already cleans up after its experiments
  this way. agy's command removes the entry and leaves the conversation's
  files, so what ran stays readable and a run stays recoverable. What is given
  up: a city run is no longer found in agy's own list of conversations.
- **A session keeps its harness for its life, and a hand's line is its
  start.** No settings key moves every hand at once: brainstorms run on Fable
  by the operator's rule, and such a key would move them too.
- **Each standing session gets one line a day in the record of what ran**, and
  what no line explains keeps its own share. The Mayor and the liaison burn
  near a third of Claude's tokens and claim no bead; without their lines a
  meter's movement would be laid on the pieces.
- **The record holds no price, and this change ships no report.** Weighing
  accepted work against a subscription's price is where the steering is
  designed, in the workflow-deep-dive line.

The design's own choices:

- **The contract's nineteen items and their two halves**, with item 7's three
  parts and item 8's five.
- **The program's eleven verbs and their names**, and its form after
  `weforge-forge`; `login`'s four states; the two kinds of read-only.
- **The launcher stands in front of every session, and writes a receipt.** It
  is the one place that sees what is finally started. A start it cannot check
  goes ahead and is marked unchecked.
- **An execution is verified, not as asked or unverified, and a review counts
  only when verified.** The gate before the merge holds the rule of another
  family for what actually ran.
- **A recipe names its leaves, and a mixed-family recipe gets no relaxation of
  the review rule.**
- **Recovery's five steps**, the order in which a role is given another route,
  and the fifteen minutes after which an idle worker holding a claim is
  recovered.
- **The four seats and each one's needs**, with what a session's own
  configuration adds. The standing seat needs declared tools and the context
  advisory, because the Mayor and the liaison use both today. Remote access is
  in no seat's list.
- **A waiver is the pack's data, dated and with its reason**; it keeps existing
  work going and verifies nothing.
- **`ran` reads each harness's own record, with Gas City's as the
  cross-check.** One reader has to count a session's use and the host's other
  use alike.
- **The names of the allowances** (`gemini`, `3p`, after agy's own), and the
  two keys' names. The old `reader` key stays readable.
- **With no `--harness`, a hand starts on the harness of the city's own
  provider**, where today it always starts on Claude Code.
- **The record has a line for each execution, rebuilt from its sources**, and
  a share is worked out over the intervals between readings, with the host's
  other use kept apart.
- **The probes refuse nothing for a harness version they have not seen.** The
  pack pins each harness's version, so a new one arrives by a change that can
  run them.
- **The order of the parts.**

## Library

The need: how one contract is drawn over several third-party tools of unequal
capability, so that each adapter stays native, callers swap one tool for
another by configuration, and gaps and silent substitutions are visible; to
decide what the contract's interface holds, what stays adapter-specific, how
adapters are tested for conformance, and how what ran is recorded.

**Citations.** A delegated reader read passages of several books at the depth
of a decision. The record holds them:
`pentaxis93-library: citations/weforge-method/2026-12-11-harness-adapter-design.md`.
The library supports the shape: translation belongs in the adapter, and the
contract is a small language shaped by its callers (library record, 1, 2); the
port is owned by its consumer and kept minimal (library record, 3); one
interface over unlike components is what lets one tool operate them all
(library record, 5); a contract holds what callers need to know and no more
(library record, 6); one suite runs against a stand-in and the real
implementation, and an untrusted third party gets a separate, slower check
(library record, 7, 9); a contract grows by addition and its reader tolerates
what it does not know (library record, 8, 10); and an option to swap is paid
for in complexity, so the shared surface stays thin (library record, 11). The
library held nothing on a capability a tool lacks, on recording which model
served a request, or on dividing a shared quota among consumers. The declared
capabilities with refusal, the receipt and what ran, and the estimate of a
share are this design's own. The record lists three corrections to the
catalogue.

## The outside review

The first review was run by the liaison on 2026-12-11, on a model of another
family than the spec's writer (Codex, GPT-6.1 Sol at high effort, read from
the run's own header), against the spec as first committed. Its verdict was
not to approve. It gave six findings that block, nine to fix and three
smaller ones. Each was checked against the code and the CLIs it cited before
it was taken. All eighteen were taken; four were met another way than the
review proposed.

Taken as proposed:

- The final launch was unchecked: Gas City applies a work bead's options
  after a route is resolved. Now the launcher checks every start
  ([The start](#the-start-its-receipt-and-what-is-verified)).
- The sweep compared a session with its role's present route. Now every
  comparison is with the start's receipt, and a review is verified before it
  counts.
- A restored route left its claimed work where it was. Now recovery closes
  the session, which releases the claim, and a void result is done again.
- An orchestrator is not one model. Now it is a recipe with named leaves.
- The seats could not express a role's own needs, and bundled the
  controller's five readings. Now a session's configuration adds to its
  seat's list, item 8 has five parts, and what ran must be readable for every
  seat.
- The seam between the first two parts rested on a watch nobody was bound to
  keep. Now the idle worker's bound and recovery land in part 1, with the
  forms of all three harnesses.
- Model settings turned the trust patch off. Now the launcher composes one
  settings object.
- The present readers hold no tokens. Now `ran` for Claude Code and Codex is
  named as new work, with what it must count.
- A review's verdict needs the revision judged, the lane and the round. Now
  the verdict's line names them, and three states stand apart from rejected.
- Plan mode is an instruction, not a sandbox. Now `run` tells which kind of
  read-only it gives.
- Item 18 listed channels without saying what becomes of each. Now each has a
  disposition, and the probe compares a session's whole tool set with the one
  intended.
- A stored credential is not a sign-in. Now `login` tells `configured` from
  `signed-in`.
- "As now" was false for a hand's default harness. Now it is named as a
  change.
- A ban on harness names would catch names used as data. Now the test is on
  what the code does.

Met another way:

- *A queue of failed record writes.* Every line can be read again from its
  sources, so the sweep rebuilds a missing or unfinished line; no second
  queue is kept.
- *A share that keeps an unknown remainder.* A remainder cannot be told from
  tokens alone. The host's other use is read from the harness's records and
  keeps its own share, and use from another machine is named as the limit
  that makes every share an upper estimate.
- *The meter's cautious figure.* The adapter reports each sample and the
  spread and chooses nothing; a figure to admit work against is the
  workflow-deep-dive line's policy.
- *Reusing Gas City's record of model calls.* It is the cross-check, for the
  reason given under the two adapters.

## Non-goals

- Which roles go to Antigravity in the city's routing. That is decided by
  evidence, after this change.
- Which model a kind of work takes, the capacity table's shape, and when
  capacity is spent.
- Any subscription bought.
- Phone access for an Antigravity session, and a standing session on
  Antigravity.
- The move off Claude's own memory.
- The Gazette's Neon trial.
- The route tool's reading command that writes, and a build's worker reading
  the comments on its step: findings of their own, the second the same on
  every harness.
- A fourth harness. The contract leaves room for one, and none is built.

## Constraints

- **The circle.** No city run in agy goes without a stated budget read from
  the meter, and until the circle's reserve is set the city keeps the circle
  supplied (2026-12-10). While the circle's use of the quota is being measured,
  no run of this change in agy starts during a circle.
- **The live city keeps working.** A trial that changes anything runs in a
  scratch city or on copies. The saved settings of a harness on the city's
  host are the operator's, and no run changes them. A change that restarts a
  standing session is the Mayor's to place.
- **The operator's Antigravity sign-in is placed in no guest** (2026-12-08),
  so no proof runs on the Gazette.
- **Nothing is filed upstream by this change's sessions.**

## Left to the plan

- The interface's exact signatures and each verb's fields; the stand-in CLIs.
- Where the `antigravity` provider's declaration and each harness's launcher
  line are written in a city of each table shape.
- The names of the hand's templates, with the present one kept working.
- The receipts' and the record's file names, how long a harness's record must
  be quiet for a line to be final, and how often the meter reads.
- For each formula the city runs: the mapping from the store's fields to a
  verdict's line, and the call that opens a closed step again.
- Part 1's first tasks: whether Gas City's backstop reaches an idle
  Antigravity worker, and the controller's readings of idle and of a waiting
  prompt there. Part 2's: why the queued nudge does not wake an idle hand,
  and the probes of `skills.json`, the plugin for declared tools, the global
  configuration, the hook on an agent's start, the reading of a spent quota
  and agy's own way to name a session.
- Which kind of read-only Claude Code's print mode gives.
- The budget of each live probe.

## Left to the Mayor

- Filing the four upstream reports, and the finding in weforge-internal.
- The model a class holds for an Antigravity entry in the city's table, for
  the proof.
- Closing gemini-harness and its open pieces as [The records](#the-records)
  says.
- The seam at which Claude Code's and Codex's sessions first start through
  the launcher.

## Inputs

- The liaison's handover of 2026-12-08 and the brainstorm's exchange with the
  liaison of 2026-12-11, whose answers and whose record of the operator's
  decisions this spec states.
- The reports of 2026-12-11 on the city's burn by role and on the Gemini
  builder trial, on the city's host at
  `/var/mnt/scratch/burn-by-role/burn-by-role.md` and `gemini-trial.md`.
- Three surveys of 2026-12-11, on the city's host under
  `/var/mnt/scratch/harness-adapter/surveys/`: Gas City's provider layer at
  release 1.5.1 with the pack's series; every place the pack and the city
  treat a harness specially, with the forge contract's shape; and how Gas
  City releases a claim, records model calls and starts a session.
- The first outside review and its brief, beside them at
  `/var/mnt/scratch/harness-adapter/review-codex.md`.
- agy 1.5.20's own documentation of its hooks, tool servers, skills and
  plugins, as installed on the city's host, and the harnesses skill.
- This repository: the forge contract's program and tests, the capacity and
  policy code, the launcher and the hand command, ADRs 0026, 0027, 0033 and
  0038 (the routes fragment), and the model-policy spec. weforge-commons: ADRs
  0020, 0025 and 0027.
- The city: `capacity.toml` and `city.toml` as they stood on 2026-12-11.
