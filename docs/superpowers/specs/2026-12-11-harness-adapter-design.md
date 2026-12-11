# The harness contract: Claude Code, Codex and Antigravity each behind one adapter: design

Date: 2026-12-11. Slug: `harness-adapter`. Home: weforge-method, the WeForge
pack, with a decision proposed for weforge-commons, two keys in a city's
`capacity.toml`, and a share prepared for upstream Gas City.

Status: written on 2026-12-11 by the hand `harness-adapter`, from an envoy
brainstorm. The liaison sat in the operator's chair, answered from the
operator's record, and approved the design in seven sections. Every answer that
no decision of the operator's covers is in
[Answered from silence](#answered-from-silence). The outside review by a model
of another family, and the liaison's approval as envoy, follow.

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
step they had claimed, since a nudge does not open a turn there. Antigravity
has three names in the city (`gemini` in the capacity table, `antigravity` in
`city.toml`, `agy` on the command line) and nothing relates them.

When the change is done, a build's roles move to Antigravity, and back, by the
route line the Mayor already uses; a hand starts on the harness named at its
start; and each has what the other two harnesses give it: mail into its turns,
its skills, declared tools such as the alert, a capacity meter and a route.
What ran is read from the harness's own record, never from what was asked.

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
- **The unit the measurement records.** One record for each piece of work, a
  bead a session claimed and closed. Parts and features are the sums, by the
  store's parentage. The record is one store that the operator's work line on
  the queue, the model configuration and when to spend capacity reads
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
readiness and trust. It holds no meter, no route, no record of what ran and no
sign-in state. The pack holds those, and names a harness in about fifteen
places of its own, nearly all for Claude Code and Codex alone.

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
8. The controller can tell a session ready, busy, idle, waiting on a prompt,
   and out of quota.
9. A hook sees an agent the session starts of its own, and can answer the
   call.

**The city's half**, in the pack's program:

10. The harness's command and version.
11. The sign-in's state, and when it lapses where the harness tells it.
12. The models offered, each with its allowance, its family, and how its
    effort is written.
13. The meters of each allowance.
14. The exact start form of a model and effort, or a refusal.
15. A print-mode run, bounded and unattended.
16. What ran: each model with its tokens, from the harness's own record.
17. What the adapter declares of each item of this list: native, met by a
    named other means, or absent.
18. The harness's own channels: what reaches a session that the city did not
    give it. Its own memory, its saved settings and default model, its global
    skills and configuration, its conversation history, a process of its own
    that keeps running. The adapter names each, where it lives, and how a city
    session is kept from it. Every adapter must declare this item in full: a
    channel the city never gave a session is how private matter leaks, and how
    a saved default moved the city's model without anyone meaning it
    (2026-12-06).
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
| `login` | `signed-in`, with the lapse where the harness tells it; `signed-out`; or `absent`, where the harness is not installed or was never signed in | 11 |
| `models` | Each model: its name as the harness lists it, its display name, family, allowance, the efforts it takes and how an effort is written (a flag, part of the name, or a setting) | 12 |
| `meters` | Each allowance's windows: how much is left and when it resets | 13 |
| `form` | For a model and an effort: the provider options, arguments and environment that start exactly that; and, for the harness, how its provider is declared | 14 |
| `run` | Runs one prompt in print mode, bounded by a timeout, read-only where asked, its input closed; answers with the result, what was asked and what ran | 15 |
| `ran` | For a session or a harness's own conversation, over a span of time: each model that ran, with its family, allowance and tokens | 16 |
| `declares` | The adapter's word on each of the nineteen items, with the harness version each was checked on | 17 |
| `channels` | The harness's own channels | 18 |
| `check` | Each line of the city's configuration that cannot be honored, with its gap | below |
| `prove` | The live run of the session's half ([Tests](#tests)) | — |

Two rules hold in every adapter.

**`form` never emits a form the harness would replace.** It builds a form only
from the models the harness lists, in the way that harness writes a model and
its effort, and refuses anything else with the reason. For Antigravity that
means an effort is part of a single model's name, an orchestrator takes none,
and no effort flag is ever written. The fault of 2026-12-10, where a route
named one model and another ran, is closed here, at its root.

**`run` and `ran` report the model the harness's own record names.** A run
whose record names another model than was asked ends as a refusal that names
both, and its answer is not given as the run's result. The intended action and
the action taken are both data, so a caller can compare them (library record,
4).

Every place in the pack that now branches on a harness's name calls the
adapter instead: the meter's readers, the route tool, the policy's fragment,
its doors on an agent's start, its second-harness run and its shell guard, the
readers of each harness's session files, the launcher, the model-list check and
the hand command. A test fails a harness's name anywhere in the pack's code
outside the adapters.

### What a seat needs, and the check

A line can be checked only against a stated need. The pack names the seats a
session sits in and lists, for each, the contract's items it must have:

| Seat | Who sits in it | Needs |
| --- | --- | --- |
| Worker | A role of a build, started by the controller | 1, 2, 3, 4, 5, 8 |
| Hand | A hand, alone or with a person | 1, 2, 3, 4, 5, 7a, 8 |
| Standing | The Mayor and the liaison | 1 to 6, 7a, 7c, 8 |
| Run | A print-mode run | 15, 16 |

The lists are the pack's data, kept beside the adapters, and a city does not
loosen them. Item 9 is in no seat's list under this change: it is needed where
a city's table has the policy's shape, and the policy's switch-on is the
workflow-deep-dive line's.

`check` reads the city's resolved configuration and its capacity table and
refuses each line it cannot honor, naming the gap:

- a seat on a harness whose adapter declares one of its needs absent;
- a model its harness does not list, or an effort that model does not take;
- an argument, an option or an environment setting that belongs to another
  harness than the line's own, such as Claude Code's Remote Control flag handed
  to `agy`;
- a provider declared so that the controller would write a form `form` would
  refuse, such as an effort flag on Antigravity.

The route tool runs `check` before it writes a route, the hand command before
it starts a hand, and the pack's doctor check on the city's configuration as it
stands.

**A refusal refuses the move, never the work.** A refused route leaves the
role on the route it had. The hand command, refusing, names the harnesses that
can serve that seat. The controller starts a worker itself, so a worker's form
is verified when its route is written and not at its start; behind that, the
wake's sweep compares what each running session's record says ran with what
its route names. A session found on another model is told to the Mayor once.
Where it is a worker, its role returns to the route it left, which the routes'
state keeps.

**A gap the city already lives with is declared, not enforced.** Where the
check would refuse a seat that a harness serves in the city today, the pack's
data carries a waiver for that harness, seat and item, with its reason and its
date. `check` lists a waived gap in its answer and does not refuse it, so no
gap is silent and no working harness is taken out of work. Codex's queued wake
for the worker's seat is the likely first waiver. A waiver ends when the gap is
closed or the need is shown not to require the item.

**The absent harness.** An adapter whose harness answers `absent` to `login`
has no meter line, no warning and no check of its own. It is refused only
where a line names it. This is the condition of 2026-11-28, kept in one verb.

### The Antigravity adapter

Antigravity is built first. Each item is given by the harness's own means.
"Proved" means the live CLI has shown it, on agy 1.5.20 on the city's host;
"to try" means agy's own documentation describes the means, and part 2's first
task settles it in a scratch city. An item whose trial fails stays declared
absent and the seats that need it stay refused; where the proof of done rests
on it, the finding returns to the liaison as a collision.

**A session's half**, on Gas City's builtin `antigravity` provider:

1. *Start.* Proved, with the series' trust flag, which trusts the session's
   own directory for that run. The provider is declared with no effort flag,
   through Gas City's own option schema and with no patch.
2. *Prime.* Proved: Gas City's hook runs before each model call.
3. *Mail and nudges into a turn.* Proved, by the same hooks.
4. *A nudge opens a turn in an idle session.* Absent. Gas City queues the
   nudge, and its dispatcher is meant to type it into a quiet session; on
   2026-12-07 that did not wake one. Part 2 first establishes why, and the fix
   is a small series patch prepared for upstream. The worker's and the hand's
   seats need this item, and the proof of done rests on it.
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
8. *The controller's reading.* Ready and busy: proved. Whether a spent quota
   is read as such: to try; the meter tells the Mayor of a stopped allowance
   either way.
9. *A hook on an agent's start.* agy documents a hook before each tool that
   can refuse or rewrite the call. To try, and wired when the policy is
   switched on.

Since the standing seat needs 6 and 7c, the Mayor and the liaison are refused
on Antigravity under this change. With phone access, these are what a liaison
on Gemini 4 Neon still waits on.

**The city's half:**

10. `agy --version`.
11. The sign-in file's presence. agy does not tell its lapse, and the adapter
    declares so. The file is shared with the operator's own sessions, and a
    run that refreshed the token and could not save it left the host signed
    out on 2026-12-07. Every agy the city starts, a session, a run or a
    reading, is therefore started with the setting that saves a refreshed
    token to that file, which the meter's reading already uses and which left
    the sign-in whole in its proof.
12. agy's own listing of models, which starts no conversation. The adapter
    adds each model's family and allowance: Gemini models draw on the Gemini
    group, Claude and GPT models on the other.
13. The reading the meter takes today, which starts no turn and spends no
    quota, now for both groups, each with its weekly and its five-hour window.
    agy answers a reading from one of two snapshots at random, about half a
    weekly point apart; the adapter reads more than once and gives the lower
    remaining figure, so that a reading does not move with nothing spent.
14. As the first rule above says. An orchestrator's planner and executor are
    written by its settings.
15. The print-mode form the harnesses skill records: the model named, the
    timeout with its unit, the input closed, plan mode for a read-only run.
16. agy keeps each step's model and tokens in the conversation's own
    transcript, under its state directory. `ran` reads it there.
17. What this section says of each item, with agy 1.5.20 as the version
    checked on.
18. The sign-in itself, as item 11 says; the saved settings and their default
    model, which is why every form names its model; the global configuration
    directory, through which skills,
    plugins and tool servers reach every session on the host; the operator's
    conversation history, in which every run is saved; and the always-running
    daemon, which holds plugins' connections. Whether agy keeps a memory
    across conversations is established in part 2 by reading its state
    directory, and declared either way.
19. agy has its own remote access, the daemon's browser view. Declared. Its
    flag replaces a start's prompt with its own first input, so a session that
    is given a prompt is not started with it.

**A city run and the operator's history.** A conversation the city started is
taken out of the operator's history once its session has ended and its lines
in [the record of what ran](#the-record-of-what-ran) are written; agy's own
command removes it and leaves the transcript the record was read from. A
print-mode run's conversation is taken out when the run's result has been
given. If part 2 finds a way to keep a city run out of the history from its
start, that way replaces this one.

What the city learns about agy stays in the harnesses skill's file for it,
which is the adapter's own record: a fact goes there with how it was
established and on which version, as that skill's rule says.

### The Claude Code and Codex adapters

Nothing new is built for these two. Each adapter is made by moving what the
pack already does for its harness behind the interface, as it is:

- the meter's two readers become their `meters`;
- the route tool's effort forms and the policy fragment's per-harness settings
  become their `form`;
- the launcher's flags that name a session and start Remote Control become
  Claude Code's own start;
- the policy's doors on an agent's start (Claude Code's agent tool, Codex's
  spawn), its second-harness run and its shell guard's list of harness
  commands are asked of the adapters;
- the readers of each harness's own session files become `ran`;
- the model-list check asks `models`, and the version reading asks `version`.

Their session half is Gas City's builtins, which already give it.

**Nothing regresses.** A move changes where code lives and not what it does.
The proof is the tests the pack already has for each of these: they pass
unchanged, except where a test names the module that moved. Where the shared
cases of [Tests](#tests) find a difference in what these two harnesses do, it
is recorded as a finding before anything is changed.

**No special case in either direction.** After the move the three adapters
stand behind one interface with the same verbs. Each declares all nineteen
items, its gaps as Antigravity's are declared. Known ones: Gas City wakes an
idle Claude Code session live and queues the nudge for Codex, as for
Antigravity; Codex may let a hook refuse an agent's start without changing it;
neither tells its sign-in's lapse in one plain way. Each harness's own channels
are declared too: Claude Code's own memory, which the liaison's start already
turns off by an environment setting, its saved settings and its global skills
and agents; Codex's saved configuration and its own session files. The
harnesses skill gains a file for Claude Code when the first fact is written
there.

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

**Another family.** The rule that a build is reviewed by a model of another
family compares families, which `models` gives, where the tool today compares
providers. Neon implementing with Opus-in-Antigravity reviewing passes; Neon
with Neon is refused, whatever the entries are called.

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

With no `--harness` a hand starts on the harness of the city's own provider,
the one its `[workspace]` names, as now. Moving a
hand back is starting its next charge on the other harness. Where a city's
table has the policy's shape, the kind's own line decides, and `--harness`
against it is refused as `--kind` against a phase is.

**The standing sessions.** The Mayor's and the liaison's lines in `city.toml`
are not changed by this change. `check` reads them, and refuses a provider
line that would leave a model, an argument or a need behind on the wrong
harness.

### The record of what ran

Principle 5's record is one file of the city's, kept beside the meter's
readings and, like them, outside git and the planning store. The
workflow-deep-dive line reads it; this change ships no report of its own.

**One line per piece.** A piece is a bead a session claimed and closed: a
convoy's task or step, or a hand's charge. Its line is written when it closes
and holds:

- the piece: its bead, its scope, its role or kind, and the part and feature
  above it, from the store's parentage;
- the session, its harness and the harness's version;
- what was asked: the model and the effort;
- what ran, from the adapter's `ran` over the piece's span: each model with
  its family, its allowance and its tokens;
- the readings of each allowance drawn on, nearest the claim and at the close.

**Review's verdict.** The store already holds it as data: a task's review loop
records its verdict and the round it was reached in. When a piece that
implemented is judged, one more line is written for it: accepted in the first
round, accepted after so many returns, or not accepted. A piece that reviewed
is kept as what it cost and carries no verdict of its own. A hand's charge
takes its verdict from the review of its proposal, through the forge contract.

**The standing sessions.** The Mayor and the liaison claim no bead, and a
reading of 2026-12-11 puts them near a third of Claude's tokens. Each standing
session gets one line a day of the same form, with its tokens and no verdict,
so that a meter's whole movement can be divided honestly. What no line
explains, such as the operator's own sessions and the crafting circle, stays
unexplained and is not spread over the pieces.

**A line holds facts; the share is the reader's estimate.** With several
sessions on one meter at once, no reading gives one piece's debit. The reader
of the store works a piece's share out: the meter's movement over the piece's
span, divided among the lines on that allowance in that span by their tokens.
The store's written description gives this method and says it is an estimate.
The store holds no price: weighing accepted work against a subscription's
price is the reading line's.

**Writing it.** An order of the pack that already hears a bead's close writes
the piece's line. Nothing waits on it: a line that cannot be written is told
to the Mayor once and never stops a close. A reading of an allowance is reused
while it is a few minutes old, so a build's many closes do not each call a
harness. The description of the file is part of the pack's documentation and
is a contract that grows only by addition.

## Tests

1. **The shared cases.** One set of cases for the city's half, run against
   every adapter with stand-in CLIs, in the pack's flake check, as the forge
   contract's tests run against a stand-in `rad`. The set holds the refusals
   as well as the answers: a gap that must be declared, a form that must be
   refused, a run whose record names another model. An adapter that fails to
   report a gap fails the test. One suite passing against a stand-in and
   against the real thing is what makes it a contract (library record, 7);
   stated intentions that nothing checks drift and mislead (library record,
   3, 4).
2. **The name test.** It fails a harness's name anywhere in the pack's code
   outside the adapters.
3. **The live run.** Stand-ins cannot show a real harness waking, finding its
   skills or keeping its word on a model, and a vendor's CLI changes without
   notice and runs none of WeForge's tests (library record, 7, 9). `prove`
   starts, in a scratch city, a real session of each seat on one harness and
   checks each item the adapter declares, reading what ran from the record. It
   runs when a harness's version, its adapter or the contract changes, never
   for a change of prompt, inside a budget stated from the meter before it
   starts. Its result is the evidence for what the adapter declares, with the
   version it was checked on. A harness whose installed version is not the one
   its adapter was checked on is due a live run; `check` says so and refuses
   nothing for it.

The moved Claude Code and Codex code keeps its present tests, as
[above](#the-claude-code-and-codex-adapters).

## How it is proven

Done is proved three ways, each reading the model that ran from the record of
what ran, never from the route:

1. **A build group.** One rig's implementation group is routed to an
   Antigravity model by its one line, builds one real part, is reviewed by a
   model of another family, and is routed back by the same line.
2. **A hand.** A hand that works alone is started on Antigravity for one real
   charge and carries it out with mail into its turns, its skills, and a
   nudge that wakes it. Its next charge starts on Claude Code.
3. **The alert.** A session in a scratch city on Antigravity, holding the
   channel's tool, rings a test target.

Each runs inside a budget stated from Gemini's meter first, as the Mayor's
rule of 2026-12-08 asks of every city run in agy.

## The parts, in order

Each part lands alone.

1. The interface, `weforge-harness`, and Antigravity's city half; the table's
   two keys; the route tool writing through `form`; families in the review
   rule. The city's Gemini builds then need nothing written by hand, and the
   effort fault is closed.
2. Antigravity's session half: waking and declared tools as series patches,
   the items marked to try, and the hand per harness.
3. Claude Code's and Codex's adapters, moved; the name test switched on.
4. The seats' needs, `check`, the doctor check, and the sweep's case for a
   session on another model than its route.
5. The record of what ran.
6. `prove`, then the proof of done.

Capacity comes first in this order.

**The seam between parts 1 and 2.** Part 1 makes the city's Gemini builds
regular routes, while the wake comes in part 2 and the check in part 4.
Between part 1 and part 2 a Gemini build runs with the gap declared, and the
Mayor's watch of the workers' panes stands in for the wake, as it did in the
week of 2026-12-08. The first such build runs only after a review route of
another family has been seen to run as named, from the run's own record.

## What changes, by repository

- **weforge-method.** The adapters and `weforge-harness`; the capacity
  program's readers, table, routes and review rule; the policy's
  harness-specific code; the launcher and the hand command; the hand declared
  once per harness; the wake's sweep; the order that writes the record; the
  doctor check; two patches in the Gas City series; the harnesses skill; the
  documents below.
- **A city.** Its `capacity.toml` may name `harness` and `allowance`. WeForge's
  own city adds them as above, and declares its `antigravity` provider with no
  effort flag.
- **weforge-commons.** The decision below.
- **weforge-internal.** Its sign-in watch knows two harnesses and answers
  "unknown" for any other. A finding filed there asks it to read `login`.
- **Upstream Gas City.** Three filings prepared for the Mayor, none filed by
  this change's sessions: the builtin `antigravity` provider writes an effort
  flag beside a model whose name carries its effort; the wake of an idle
  Antigravity session; the projection of an agent's tool servers for
  Antigravity.

## The records

- **weforge-commons**, beside the forge contract's record, since it binds the
  pack, a city, the packaging of the harnesses and weforge-internal: a session
  runs on the harness its city names, and the factory reaches each harness
  through the harness contract, whose items and verbs the record counts as the
  forge contract's record counts its verbs.
- **The pack.** An ADR for the two halves and `weforge-harness`. It amends the
  capacity record, in which a reader belongs to a provider, and the record of
  the pack's departures from upstream, in which the launcher is the hand's
  alone. The upstream documents, the roadmap, the commands' help and the
  record file's description follow.
- **gemini-harness's open pieces.** Its trial is done by the builder trial of
  2026-12-10 and 11 and by this change's proof. Its store of what the city
  learns about agy closes into the harnesses skill's agy file as the adapter's
  record. Its deploy's re-run of the skills proof becomes a case of `prove`.

## Answered from silence

Answers the liaison gave as envoy, and choices the design made, that no
decision, standing decision or principle of the operator's covers. Each gives
what was chosen and what it rests on.

The liaison's answers:

- **Every proof reads the model that ran from the run's own record, never the
  model requested.** On 2026-12-10 review routes named one model and another
  ran; a proof that trusts the request proves nothing.
- **A city run's conversation is taken out of the operator's history after its
  record is read**, unless agy can keep it out from the start. The history is
  the operator's own, and the city already cleans up after its experiments
  this way.
- **A session keeps its harness for its life, and a hand's line is its
  start.** No settings key moves every hand at once: brainstorms run on Fable
  by the operator's rule, and such a key would move them too.
- **Each standing session gets one line a day in the record of what ran**, and
  what no line explains stays unexplained. The Mayor and the liaison burn near
  a third of Claude's tokens and claim no bead; without their lines a meter's
  movement would be laid on the pieces.
- **The record holds no price, and this change ships no report.** Weighing
  accepted work against a subscription's price is where the steering is
  designed, in the workflow-deep-dive line.

The design's own choices:

- **The contract's nineteen items and their two halves**, and item 7's three
  parts.
- **The program's eleven verbs and their names**, and its form after
  `weforge-forge`.
- **The four seats and each one's needs.** The standing seat needs declared
  tools and the context advisory, because the Mayor and the liaison use both
  today. Remote access is in no seat's list.
- **A waiver is the pack's data, dated and with its reason**, and `check`
  lists it.
- **A worker found on another model than its route returns its role to the
  route it left.** It is the backstop behind `form`, and it keeps the work
  moving.
- **The names of the allowances** (`gemini`, `3p`, after agy's own), and the
  two keys' names. The old `reader` key stays readable.
- **Antigravity's meter gives the lower of several reads.** agy answers from
  one of two snapshots at random; the lower remaining figure is the cautious
  one.
- **The hand is declared once per harness.** Gas City offers no provider per
  session.
- **The record is one file beside the meter's readings**, written at a close
  by an order, with a reading reused while a few minutes old.
- **`prove` refuses nothing for a harness version it has not seen.** The pack
  pins each harness's version, so a new one arrives by a change that can run
  the live run.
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
(library record, 5); a contract
holds what callers need to know and no more (library record, 6); one suite
runs against a stand-in and the real implementation, and an untrusted third
party gets a separate, slower check (library record, 7, 9); a contract grows
by addition and its reader tolerates what it does not know (library record, 8,
10); and an option to swap is paid for in complexity, so the shared surface
stays thin (library record, 11). The library held nothing on a capability a
tool lacks, on recording which model served a request, or on dividing a shared
quota among consumers. The declared capabilities with refusal, the asked and
ran pair, and the estimate of a share are this design's own. The record lists
three corrections to the catalogue.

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
  host are the operator's, and no run changes them.
- **The operator's Antigravity sign-in is placed in no guest** (2026-12-08),
  so no proof runs on the Gazette.
- **Nothing is filed upstream by this change's sessions.**

## Left to the plan

- The interface's exact signatures and each verb's fields; the stand-in CLIs.
- Where the `antigravity` provider's declaration is written in a city of each
  table shape.
- The names of the hand's templates, with the present one kept working.
- The order that writes the record, the file's name, how long a reading is
  reused, and how often the meter reads.
- The exact fields the store gives for a review's verdict, for each formula
  the city runs.
- Part 2's first task: why the queued nudge does not wake an idle Antigravity
  session; and the trials of `skills.json`, the plugin for declared tools, the
  hook on an agent's start, the reading of a spent quota, agy's memory across
  conversations, and agy's own way to name a session.
- The budget of each live run.

## Left to the Mayor

- Filing the three upstream reports, and the finding in weforge-internal.
- The model a class holds for an Antigravity entry in the city's table, for
  the proof.
- Closing gemini-harness and its open pieces as [The records](#the-records)
  says.
- The watch of the panes across the seam between parts 1 and 2.

## Inputs

- The liaison's handover of 2026-12-08 and the brainstorm's exchange with the
  liaison of 2026-12-11, whose answers and whose record of the operator's
  decisions this spec states.
- The reports of 2026-12-11 on the city's burn by role and on the Gemini
  builder trial, on the city's host at
  `/var/mnt/scratch/burn-by-role/burn-by-role.md` and `gemini-trial.md`.
- Two surveys of 2026-12-11, on the city's host under
  `/var/mnt/scratch/harness-adapter/surveys/`: Gas City's provider layer at
  release 1.5.1 with the pack's series, and every place the pack and the city
  treat a harness specially, with the forge contract's shape.
- agy 1.5.20's own documentation of its hooks, tool servers, skills and
  plugins, as installed on the city's host, and the harnesses skill.
- This repository: the forge contract's program and tests, the capacity and
  policy code, the launcher and the hand command, ADRs 0026, 0027, 0033 and
  0038 (the routes fragment), and the model-policy spec. weforge-commons: ADRs
  0020, 0025 and 0027.
- The city: `capacity.toml` and `city.toml` as they stood on 2026-12-11.
