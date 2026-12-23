# The harness contract: Claude Code, Codex and Antigravity each behind one adapter: design

Date: 2026-12-11. Slug: `harness-adapter`. Home: weforge-method, the WeForge
pack, with a decision proposed for weforge-commons, two keys in a city's
`capacity.toml`, and a share prepared for upstream Gas City.

Status: written on 2026-12-11 by the hand `harness-adapter`, from an envoy
brainstorm. The liaison sat in the operator's chair, answered from the
operator's record, and approved the design in seven sections. Every answer that
no decision of the operator's covers is in
[Answered from silence](#answered-from-silence). Revised three times the same
day, to three reviews by models of other families; after the second the
liaison cut the design back to its own scope
([The outside reviews](#the-outside-reviews)). Approved by the liaison as envoy
on 2026-12-11 at 17:45 UTC, after the third review and after the operator
decided the one answer that two reviews asked be theirs, on a city run and
their own list of conversations.

## Revision of 2026-12-23: the small form

Where this section and the text below differ, this section holds; the rest is
the record it was cut from. It is written after the elegance gate sent part 1
of ten back to design: its branch adds 5,158 lines under `src/` and 3,425
under `tests/`. The liaison and the Mayor approved it to be built on
2026-12-23, with three changes to the text, which it holds.

### What was asked, and what it is worth

The operator's decision on what counts as done: "a city role is moved to
Antigravity by one line of the city's settings and does its work there with
what the other two harnesses give it: mail into its turns, its skills, the
alert, a capacity meter and a route." And it is moved back. The worth is the
Antigravity subscription's idle capacity while Claude and Codex bind the city.
That earns the line and what a role needs to keep working there, not a layer of
its own.

### What `main` already does

- The line is `provider = "antigravity"` under `[kinds.<kind>]` in
  `capacity.toml`, applied by `gc weforge-method policy apply`. It sets the
  kind's route once the city has that provider and a model at the kind's tier,
  and the same line moves it back. A rig's standing assignment or an open
  proof comes before it. WeForge's city has review and critique on it, and
  reviewers there have been reported to stall.
- No effort is written beside a model whose name carries one.
- Two moves are refused: a kind tied to a provider with no model at its tier,
  and a hand of a kind whose provider has no hand template.
- The release series supplies skills, Gas City's hooks deliver mail at a turn,
  and the card reads Gemini's quota.
- Codex has its hand.

### The needs, and the least that meets each

1. **Before a route moves: can this harness serve this seat, and what is
   missing.** A short table in `weforge-method.harnesses`: each seat shown to
   work or its known gaps, the version, how to check again. On Antigravity a
   build and a hand wait on the wake, and a standing session also lacks
   declared tools and the context advisory. No program: part 1 was to start
   from a seat check of about 600 lines of source and 350 of tests, and such a
   check prints what we write into it. A build moved before the wake is proved
   is not refused, and the table says so.
2. **The card's meter readings, as now.** Nothing.
3. **A new version of a harness: what stopped holding.** `route show` marks a
   proof due when the version it reads differs from the one recorded. Where
   `city.toml` names no command for Antigravity, it runs `antigravity`; the
   program is `agy`, so it warns that it cannot read it. Fix that name. The
   table says what to check again.
4. **A review counts only where another family ran it, read from the run's own
   transcript.** `weforge-method.harnesses` holds the rule and, for agy, the
   command. For a build on Antigravity the Mayor counts it by hand before
   publication: take the build session's conversation id, read its transcript
   and the reviewer's own record, and count the review only if the families
   differ. Print mode gives an id; how to find an interactive session's is
   settled in the trial. The city ties review and critique to Antigravity, so
   for the trial the Mayor picks a reviewer that is not Gemini. Publish
   records the review it is given and refuses none.

### The ten parts

| Part | In the small form |
| --- | --- |
| 1. Interface, Antigravity's city half | The `agy` name and the seat table. Nothing of the branch `harness-adapter-part-1` merges. |
| 3. City keys and effort | One stanza of `city.toml`: Antigravity's `effort` option declared to write no flag, so that an override naming an effort adds none. A bad start can silently take agy's saved default, so the model is read from the run. |
| 5. Antigravity's session half | The one real work. An idle agy session is woken: diagnosed in a scratch city, then patched in the series. For the alert: Gas City projects no tool server for agy, which takes one from a plugin in the session's directory. Try the agent's `overlay_dir`, which copies files there, and patch only if that fails. Neither is sized. |
| A print run leaves the list | A print run of the city's in Antigravity is taken out of the operator's list of conversations once its record is read; its files stay. The step stands beside the command that reads the model. Sessions stay in the list for now. |
| 6. The Antigravity hand | A template on the Claude hand's prompt. The hand command and `weforge-launch` learn agy: map it to `antigravity` and pass the resolved model. As now, a charge with a person stays on Claude, and a hand keeps its provider for its life. |
| 10. Proof | Below. |
| 2, 4, 7, 8, 9 | Not built in this form, open with the operator and unscheduled until they have spoken: the commons record, `prove`, the Claude and Codex adapters, the doctor check, the record of what ran with publish's check. The small form does not wait for them. |

### Proof

- **A build.** The Mayor names the Gemini model at the tier in the city's
  table, changes `implement`'s provider line and applies it. A fresh session,
  in a rig with no standing assignment, builds a real part with mail in a turn,
  its skills, and a nudge that wakes it, and the review counts. The line is
  restored and the next session starts where it did before. `route prove` and
  `route proved` record the pair with its version and the part's proposal.
- **A hand.** One charge alone on Antigravity, and its next back on Claude.
- **The alert.** A session on Antigravity in a scratch city, holding the
  alert's tool, rings a test target.

Each run stays inside a budget stated from Gemini's meter first, none starts
during a circle, and the operator's sign-in goes in no guest.

Nothing changes a reading of the meter or the card, so a city that names no
Antigravity model is read as before.

### What the operator decided that this form does not build

Line counts are of pieces as written on `harness-adapter-part-1`. These are
not struck: they are open with the operator, to whom the liaison takes them.

| Decision | What it was | What this form lacks | What it costs to build |
| --- | --- | --- | --- |
| Principles 1 to 3 | One contract, an adapter for each harness, no special case | Harness names stay in the pack's code, and a fourth harness edits each place | Most of the branch, and parts 2, 4, 7 and 8 |
| Principle 5, with the liaison's choice of use attributed by bead and a daily line for each standing session | Each run reports its model, meter share and how it fared | No record of value by subscription | Part 9; about 970 lines of run and record so far |

Principles 4 and 6 hold.

### What falls

| Decided by | What it was | What is lost | What keeping it costs |
| --- | --- | --- | --- |
| The design, for the operator's decision of 2026-12-10 to use Antigravity's Claude models | That allowance on the card | Its quota is not on the card; the models stay in use | Due with the first route that draws on it |
| Envoy | A line naming what a harness cannot give is refused where written | Beyond the two refusals, a bad move fails or stalls at first use, and is seen | The check and its declarations, about 1,200 lines |
| Envoy | Publish fails a build whose review does not count | Whoever counts the review holds the rule | Part 9 |
| The design | A hand starts on the harness named at its start, else the city's | The kind's line decides | A flag, a default and their checks |

## Intent

A factory runs on the harness its user chooses. A harness is the program that
runs a model as a coding agent: Claude Code, Codex, or Antigravity, whose
command is `agy`. The operator holds harness independence as an architectural
principle of WeForge. Going deep into Claude Code made the work faster, and
left Codex, and Antigravity above all, less well served. This change makes
moving a role from one harness to another one line of a city's settings, with
the role working there as well as where it left.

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
line of the city's table; a hand that works alone starts there by the same
line; and each has what the other two harnesses give it: mail into its turns,
its skills, the alert, a capacity meter and a route. A review counts only where
the run's own record shows a model of another family. The form is the one in
[the revision above](#revision-of-2026-12-23-the-small-form).

## The operator's decisions

Each is recorded on the planning store, on the change's own record, the record
of gemini-harness, which this change replaces, or the operator's standing
decisions.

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
- **Who reviews a piece of work** (2026-12-11, widening the condition of
  2026-12-10 on Gemini builds): every review, of code, a plan, a spec or a
  handover, is done by a model of another family than its author's. A review
  counts as another family's only where the run's own record shows the model
  that ran, not the model requested.
- **A city run in Antigravity is taken out of the operator's own list of
  conversations once its record is written** (2026-12-11); its files stay on
  disk. Reason: the list stays the operator's own, and a run is still
  recoverable from its files. What is given up is finding or resuming a city
  run from Antigravity's list. The liaison first answered this from silence,
  and two reviews asked that the operator decide it.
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
- **What holds where a harness lacks what a role needs.** The line that would
  move the role is refused where it is checked, with the gap named, and the
  role stays where it was: a refusal refuses the move, never the work (the
  decision of 2026-11-28). No form is ever written that a harness would
  replace with another model. Whether a run did what was asked is verified
  after the run, from its own record (the decision of 2026-12-11). The
  liaison first answered "at the line's check and at the start" and corrected
  it after the second review: a check at every start put the pack's own
  machinery into Gas City's lifecycle, which is not this change's to enter.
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
- **Gemini builds become regular routes only when an idle Antigravity session
  is woken by the city, and that is proved.** No watch stands in meanwhile.
- **What belongs to the queue's line.** Recovering a claim held by an idle or
  failed session, any sweep that closes sessions, and any program that
  switches routes on its own are queue management, which the
  workflow-deep-dive line owns. This change builds none of them and gives
  that line what its reviews found ([The boundary](#the-boundary)).

## The boundary

An adapter says what its harness can run, refuses a line it cannot honor, and
records what ran. It assigns no model, starts no recovery, closes no session
and moves no route.

Which model a kind of work takes, the shape of the capacity table, and when
capacity is spent belong to the workflow-deep-dive line, which also holds
model-policy's table and capacity-to-spend. So does what the city does when
work is stranded. This change serves that line: it gives it harnesses that
answer the same questions the same way, the record it steers by, and, as
evidence filed on that line's record, what the two reviews of this design
found about stranded work: that closing a session returns its claim to the
queue at once while killing or suspending one does not; that Gas City's own
backstop for an idle worker holding a claim needs to know when the session was
last active; that a second program closing sessions on a timer would race that
backstop and could end a quiet build or a person's session; that a step
already closed is not reliably run again by opening it; and that a program
choosing a fallback route would have to keep the rule of another family and
would take a judgment Gas City's watch leaves to the Mayor.

## Approaches

Gas City's provider layer already holds a session's mechanics for each
harness: the start, the prime, mail and nudges into a turn, skills, continuity,
readiness and trust. For the sessions it runs on Claude Code and Codex it also
records each model call's model and tokens. It holds no meter, no route, no
sign-in state and no record for Antigravity. The pack holds meters and routes,
and names a harness in about fifteen places of its own, nearly all for Claude
Code and Codex alone.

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
   reverts. The first revision of this design went part of this way, with the
   pack's launcher in front of every session, and the second review showed it
   colliding with how Gas City starts and resumes sessions.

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
has no family or allowance of its own: its leaves have them, and its families
are the set of its leaves' families. A recipe is asked for with each leaf
named, model and effort; one whose leaves are left to the harness's saved
settings is refused. Under this change a recipe is run in print mode only,
which is how the city's reviews use Orchestrator (Neon). A session's model is
a single model, and a route to a recipe waits on the capacity table's shape,
which is the workflow-deep-dive line's.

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
14. The exact start form of a model and effort, or a refusal.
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
output grows only by addition (library record, 8, 10). The program reads and
answers; it changes nothing in a city.

| Verb | It answers | Item |
| --- | --- | --- |
| `version` | The harness's command and its version | 10 |
| `login` | One of four states, below | 11 |
| `models` | Each model: its name as the harness lists it, its display name, family, allowance, the efforts it takes and how an effort is written (a flag, part of the name, or a setting); each recipe with the leaves the adapter knows it to permit | 12 |
| `meters` | Each allowance's windows: what is left, as exactly as the harness gives it; when the harness measured it; which window it is, by its reset; and, where a reading is noisy, each sample taken and their spread | 13 |
| `form` | For a model and an effort: the provider options, arguments and environment that start exactly that; and, for the harness, how its provider is declared | 14 |
| `run` | Runs one prompt in print mode on a model or a recipe, bounded by a timeout, its input closed; answers with the result, what was asked and what ran | 15 |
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

**`run` is how a review by another family is run and shown to count.** A
caller may name the family the run must not be: a run in which a model of that
family ran ends as a refusal, since by the operator's rule it does not count
as that review. A caller asks for read-only that is `enforced`, where the
harness itself stops a write, or accepts `instructed`, where the agent is told
to change nothing and nothing stops it; the adapter declares which it gives
and refuses a run that asks for more. `run` never uses a form of a harness
that leaves no record. Before it starts the harness it writes a pending line
in [the record of what ran](#the-record-of-what-ran), naming who asked, for
which piece, and what was asked; the line is made final from the harness's
own record when the run ends.

Three rules hold in every adapter.

**`form` never emits a form the harness would replace.** It builds a form only
from the models the harness lists, in the way that harness writes a model and
its effort, and refuses anything else with the reason. For Antigravity that
means an effort is part of a single model's name and no effort flag is ever
written. The fault of 2026-12-10, where a route named one model and another
ran, is closed here, at its root.

**What ran is reported from the harness's own record.** `run` and `ran` report
the models that record names, never the request. A run whose record names a
model that was not asked for ends as a refusal that names both, and its answer
is not given as the run's result. For a recipe, each model call is compared
with the leaf whose work it did: a planner's call with the planner asked for,
an executor's with the executor asked for. An executor need not run, and its
model never stands for the planner's. A call whose role the record does not
tell leaves the run unverified. An effort is compared where the harness's
record shows it, and each adapter declares whether it does. The intended action and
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
of each harness's session files, the hand's launcher, the model-list check and
the hand command.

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
configuration requires: an agent that declares a tool server needs item 6; one
with the context advisory switched on needs 7c; one that resumes its
conversation at a wake, or whose formula keeps a step in its predecessor's
conversation, needs 7a; and an agent of a city whose table has the policy's
shape needs item 9. The lists are the pack's data, kept beside the adapters,
and a city does not loosen them. Item 16 is in every list: a seat on a harness
whose record cannot be read can never be verified.

`check` reads the city's resolved configuration and its capacity table and
refuses each line it cannot honor, naming the gap:

- a session on a harness whose adapter declares one of its needs absent;
- a harness that is not `signed-in`;
- a model its harness does not list, or an effort that model does not take;
- an argument, an option or an environment setting that belongs to another
  harness than the line's own, such as Claude Code's Remote Control flag handed
  to `agy`;
- a provider declared so that the controller would write a form `form` would
  refuse;
- an agent started by a command line of its own in place of a provider, which
  stands outside the contract: nothing can say what it runs.

The route tool runs `check` before it writes a route, for that route's seat
and its agents' own needs, from the first part on. The hand command runs it
before it starts a hand. The pack's doctor check runs it on the city's
configuration as it stands. A refused line changes nothing: the role stays on
the route it had, and the hand command names the harnesses that can serve the
seat.

**A gap the city already lives with is declared, not enforced.** Where the
check would refuse a seat that a harness serves in the city on the day the
check is switched on, the pack's data carries a waiver for that harness, seat
and item, with its reason and its date. `check` lists a waived gap in its
answer and does not refuse it, so no gap is silent and no working harness is
taken out of work. A waiver keeps existing work going and does nothing else:
it is never written for a route this change newly enables, and it never makes
an unverified run count as verified. A waiver ends when the gap is closed or
the need is shown not to require the item.

**The absent harness.** An adapter whose harness answers `absent` to `login`
has no meter line, no warning and no check of its own. It is refused only
where a line names it. This is the condition of 2026-11-28, kept in one verb.

### Verification follows the run

A line's check cannot see everything that is finally started: Gas City applies
a session's own overrides and a work bead's one-shot options for model and
effort after the route is resolved, and a plan's task can carry such an
option. This change puts nothing of its own into a session's start. It
verifies afterward, from records that already exist.

**What was asked.** For a piece of work it is the route in force for the
session's role when the session started, which the route tool keeps with its
time, together with any option the piece's bead or the session carried then.
For a hand it is the harness and model the hand command started it on.

**What ran** is the adapter's `ran` over the piece's span.

**A claim can outlast a conversation.** A session that is reset, or woken
fresh, keeps its bead and its work and begins a new conversation, and a
bead's options can be changed while it is claimed. So both are collected over
the whole of the claim: what was asked, for each start within the claim's
span, from the history that the store, Gas City's event log and the route
tool keep of the route, the options and the session; and what ran, from every
conversation the session had over that span, not only its last. A start whose
conversation or whose request cannot be found leaves the run unverified.

**A run is verified, not as asked, or unverified.** It is *verified* when what
was asked is known and every model that ran is the model asked for, with its
effort where the harness's record shows one, in every conversation of the
claim. It is *not as asked* when a model or a shown effort differs in any of
them. It is *unverified* when what was asked is not known, a conversation is
missing, or the harness's record cannot be read. The record's pass tells the
Mayor once of each run that ends not as asked or unverified, with the piece,
what was asked, what ran and what evidence is missing, and tells of a line it
could not write at all. What follows is the Mayor's judgment, as Gas City's
watch has it: programs notice, the Mayor judges.

**A review counts only where the record shows it.** A review is another
family's when its own record shows the models that ran and none of their
families is a family that the records of the reviewed work show. Both sides
must be readable: where the reviewed work's family cannot be read, the review
does not count, since nothing shows the families differ. A mixed-family recipe
therefore cannot review work by either of its families, and this design
relaxes nothing for it; a relaxation would be the operator's.

The rule is held in two places. A print-mode review is held by `run`, which
refuses a run of the family it was told to avoid. A build's reviews are held
by one check that the pack's publish formula gains at its first step, before
anything is pushed or proposed: every review of the part counts. Where one
does not, the step fails its check, and the formula's own handling of a failed
check brings it to the Mayor. That check lands with the record, in part 5,
when all three harnesses have `ran`. From part 2, when a Gemini build becomes
a regular route, until then, the Mayor reads both sides by hand: an
Antigravity side with `ran`, and a Claude Code or Codex side from Gas City's
own record of model calls, which names the model of every call of the
sessions Gas City runs on those two harnesses.

Verification after the run does not stop a wrong model from running to the end
of its piece. It makes sure that the piece is not counted as what it was not,
and that the Mayor knows within minutes of its end.

### The Antigravity adapter

Antigravity is built first. Each item is given by the harness's own means.
"Proved" means the live CLI has shown it, on agy 1.5.20 on the city's host;
"to try" means agy's own documentation describes the means, and a live probe
settles it in a scratch city in the part that first uses it. An item whose
probe fails stays declared absent and the sessions that need it stay refused;
where the proof of done rests on it, the finding returns to the liaison as a
collision.

**A session's half**, on Gas City's builtin `antigravity` provider:

1. *Start.* Proved, with the series' trust flag, which trusts the session's
   own directory for that run. A single model's effort is part of its name, so
   the provider is declared, through Gas City's own option schema and with no
   patch, with an effort option that is accepted and writes no flag. The
   option stays declared because Gas City refuses a whole set of overrides
   when one of them names an option the provider does not have, and would
   then start the session on the harness's default model. An effort that an
   override asks for beside a model whose name carries another is therefore
   not passed to agy; it is part of what was asked, and the run's record shows
   it not as asked. The series' trust flag is left out as soon as a command
   names settings of its own, and the session then waits at agy's trust
   dialog with its hooks unloaded. So `check` refuses a provider or an agent
   on this harness whose arguments name settings, and the probes hold the
   case.
2. *Prime.* Proved: Gas City's hook runs before each model call.
3. *Mail and nudges into a turn.* Proved, by the same hooks.
4. *A nudge opens a turn in an idle session.* Absent until proved. Gas City
   queues a nudge for this harness, and its dispatcher is meant to type it
   into a quiet session; on 2026-12-07 that did not wake a hand, and in the
   week of 2026-12-08 reviewers sat idle holding their steps although Gas City
   has a backstop that types a claim's nudge again. Part 2 establishes why,
   and the fix is a small series patch prepared for upstream. The worker's and
   the hand's seats need this item: no Antigravity route is written for either
   until it is proved, and the proof of done rests on it.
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
   the last activity, and (d) waiting on a prompt: to try, in part 2. (e) Out
   of quota: to try; the meter tells the Mayor of a stopped allowance either
   way.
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
    recipe. agy's listing does not name the planners and executors a recipe
    permits, and agy takes a leaf it does not know without complaint and runs
    its default; so the leaves are the adapter's own table, and a live probe
    on each agy version runs a recipe with a planner and an executor that are
    not the defaults and reads both from the record.
13. The reading the meter takes today, which starts no turn and spends no
    quota, now for both groups, each with its weekly and its five-hour window,
    in agy's own fractions and no longer rounded to whole points. agy answers
    a reading from one of two snapshots at random, about half a weekly point
    apart; the adapter takes more than one sample and reports each, with
    their spread.
14. As the first rule above says.
15. The print-mode form the harnesses skill records: the model or the recipe
    with its leaves named, the timeout with its unit, the input closed. Its
    read-only is `instructed`: agy's plan mode tells the agent to change
    nothing, and nothing stops it. Its output names the conversation and the
    run's tokens, from which `run` writes its line.
16. agy keeps each step's model and tokens in the conversation's own
    transcript, under its state directory, and its model names carry the
    effort. Each step also names the role that spoke, a planner's among
    them, which is what a recipe's comparison reads. A session's
    conversations over a claim are found from the history of the key Gas City
    records for the session, which its hook captures at the first model call
    of each conversation, and from agy's own records for the session's
    directory over that span. A start for which no conversation is found
    leaves the run unverified.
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
taken out of the operator's history once its session has ended and its line in
the record of what ran is final. The operator decided this on 2026-12-11
([The operator's decisions](#the-operators-decisions)): their list of
conversations stays their own. agy's own command removes the entry from the
history and leaves the conversation's files, the transcript among them, where
they were, so what ran can still be read and a run can still be recovered.
What is given up is finding and resuming a city run from agy's own list of
conversations. If a probe finds a way to keep a city run out of the list from
its start, with its files kept as they are, that way serves the same decision
and replaces this one.

What the city learns about agy stays in the harnesses skill's file for it,
which is the adapter's own record: a fact goes there with how it was
established and on which version, as that skill's rule says.

### The Claude Code and Codex adapters

For these two, starting and metering are moved and observing is extended.

**Moved as it is.** What the pack already does for each harness goes behind
the interface unchanged: the meter's two readers become their `meters`; the
route tool's effort forms and the policy fragment's per-harness settings
become their `form`; the hand launcher's flags that name a session and start
Remote Control become Claude Code's own start of a hand; the policy's doors on
an agent's start (Claude Code's agent tool, Codex's spawn), its second-harness
run and its shell guard's list of harness commands are asked of the adapters;
the model-list check asks `models`, and the version reading asks `version`.
Their session half is Gas City's builtins, which already give it, and nothing
in how their sessions start or resume is changed. A move changes where code
lives and not what it does, and the proof is the tests the pack already has
for each of these: they pass unchanged, except where a test names the module
that moved.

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
upstream's own mechanism, allowed under the standing decision of 2026-11-17
and recorded with this reason; the registration of Antigravity in Gas City's
record is prepared for upstream, and when upstream comes to hold all of it the
choice is revisited.

**No special case in either direction.** After part 3 the three adapters stand
behind one interface with the same verbs, and each declares all nineteen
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

A class then holds a single model under such an entry as it does under
`claude` and `codex`. Which class a model sits in, and which work takes it,
stay the table's owner's. The workflow-deep-dive line owns the table's shape;
these keys are additive, and that line may carry them into whatever shape it
gives the table, a recipe's place among them.

**A build's roles.** The line is the one the Mayor already has: the group's
route, set to a model the table holds. The model belongs to an entry, the
entry names its harness, so naming the model moves the harness, and the same
line with the other model moves it back. The route tool writes the provider as
Gas City knows it, `antigravity` and never the table's key, with the adapter's
`form`, after `check` has passed the route. It keeps each route it writes with
its time, which is what a run's verification later reads. No route is written
by hand, so no reading command can erase one. That a reading command writes at
all stays that finding's own fix.

**Another family.** The rule compares families, which `models` gives, where
the tool today compares providers. The route tool refuses a pair of routes
whose families overlap when it is asked to pair them, and the publish
formula's check holds the rule for what actually ran. Neon implementing with
Opus-in-Antigravity reviewing passes; Neon with Neon is refused, whatever the
entries are called.

**A hand.** Gas City gives a session its provider from its template and offers
none per session, and its hooks, its skills directory and its readings follow
the provider's builtin. So the pack declares the hand once per harness, each
on that harness's builtin through the launcher the hand already has, which
asks the adapter for that harness's own way to name the session. Each hand's
template takes its harness's own way of passing a prompt, and each hand's
provider names the harness's real program as the one Gas City looks for, so
that a missing harness is still noticed. A hand starts fresh at every start,
so the launcher never meets a harness's resume form. The session's alias, the
charge, the claim and the close do not change. A session keeps its harness for
its life, so a hand's line is the line that starts it:

```sh
gc weforge-method hand <rig|city> <slug> [--harness <name>]
```

The Antigravity hand is added in part 2 and the Codex hand in part 3, each
with its adapter. Today every hand starts on Claude Code, whatever the city's
own provider is, and the command refuses any other. From part 3, with no
`--harness`, a hand starts on the harness of the city's own provider, the one
its `[workspace]` names. For a city on Claude Code nothing changes; a city on
another harness, which could start no hand before, gets its hands there. The
present template stays as Claude Code's hand, so a session started before the
change is not disturbed. Moving a hand back is starting its next charge on the
other harness. Where a city's table has the policy's shape, the kind's own
line decides, and `--harness` against it is refused as `--kind` against a
phase is.

**The standing sessions.** The Mayor's and the liaison's lines in `city.toml`
are not changed by this change. `check` reads them, and refuses a provider
line that would leave a model, an argument or a need behind on the wrong
harness.

### The record of what ran

Principle 5's record is one file of the city's, kept beside the meter's
readings and, like them, outside git and the planning store. The
workflow-deep-dive line reads it; this change ships no report of its own.

**One line for each run.** A piece is a bead a session claimed: a convoy's
task or step, or a hand's charge. Each attempt at a piece has its own line, so
a worker that spent quota and lost its claim, and the worker that took the
piece up after it, are two lines of one piece. A print-mode run has a line
too, naming the session and the piece that asked for it. A line holds:

- the piece: its bead, its scope, its role or kind, and the part and feature
  above it, from the store's parentage;
- the session, its harness and the harness's version;
- what was asked, as [above](#verification-follows-the-run);
- what ran, from the adapter's `ran` over the run's span: each model with its
  family, its allowance and its tokens by kind, split at each reading of the
  meter that fell inside the span;
- whether the run is verified, not as asked or unverified;
- how it ended: the piece closed, the claim given up, or the session gone.

**A piece's line is rebuilt, never lost.** Everything it holds can be read
again: which session claimed which bead and when, from Gas City's event log
and the store; the route then in force, from the route tool's own record;
what ran, from the harness's record; the readings, from the meter's series.
So a piece's line has no writer that must succeed at one moment. A pass of the
pack's, which reads and never acts on a session, writes each line that is
missing or not yet final, keyed by its bead, session and claim so that it is
written once. A line is final when the run has ended and the harness's record
has been quiet for a short time, since a close inside a tool call comes before
the last usage is written; and it is written within a day of the run's end,
before the city's short-lived records are pruned. Nothing waits on a line, and
a close is never stopped for one. A print-mode run claims no bead, so its
line cannot be rebuilt from a claim: `run` writes it as pending before it
starts the harness, and it is made final from the harness's own record, by
`run` at the run's end or by the pass where `run` did not live to do it.

**Review's verdict.** A verdict is a line of its own that names what it
judged: the piece, the revision that was reviewed, each lane's verdict where
a formula has lanes, the round in which the piece was accepted, and the runs
that reviewed, with whether each counts. A piece is *accepted in the first
round*, *accepted after so many returns*, which is the rounds less one and
never the number of lanes, or *not accepted*. Three states are kept apart from
those: *pending*, not yet judged; *unreviewed*, closed by a formula that
reviews nothing at that step; and *unavailable*, where the store does not hold
what the mapping needs. A hand's charge takes its verdict from the review of
its proposal through the forge contract, which names the head it judged; a
later head has no verdict until it is reviewed. The mapping from the store's
fields is written for each formula the city runs before part 5 is built, and a
formula with no mapping yields *unavailable*, never a guess.

**The standing sessions.** The Mayor and the liaison claim no bead, and a
reading of 2026-12-11 puts them near a third of Claude's tokens. Each standing
session gets one line a day of the same form, its tokens split at the meter's
readings like any other, and no verdict.

**A line holds facts; the share is the reader's estimate.** With several
sessions on one meter at once, no reading gives one run's debit. The store's
written description gives the method and its limits:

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
reads out halved the Mayor's share, and the description says so. The store
holds no price: weighing accepted work against a subscription's price is the
reading line's.

The description of the file is part of the pack's documentation and is a
contract that grows only by addition.

## Tests

1. **The shared cases.** One set of cases for the city's half, run against
   every adapter with stand-in CLIs, in the pack's flake check, as the forge
   contract's tests run against a stand-in `rad`. The set holds the refusals
   as well as the answers: a gap that must be declared, a form that must be
   refused, a run whose record names another model, a recipe with an unnamed
   leaf, a review run by the family it was to avoid. An adapter that fails to
   report a gap fails the test. One suite passing against a stand-in and
   against the real thing is what makes it a contract (library record, 7);
   stated intentions that nothing checks drift and mislead (library record,
   3, 4).
2. **The dispatch test.** It fails where the pack's code outside the adapters
   builds a harness's command line, reads a harness's own files, or decides by
   which harness it is. A harness's name as data is allowed: in packaging, in
   a city's configuration, in the kinds of file the city-move command lists.
3. **The live probes.** Stand-ins cannot show a real harness waking, finding
   its skills or keeping its word on a model, and a vendor's CLI changes
   without notice and runs none of WeForge's tests (library record, 7, 9).
   `prove` starts, in a scratch city, a real session of a seat on one harness
   and checks each item the adapter declares, reading what ran from the
   record. A part that first enables a seat or an item on a harness runs the
   probes for what it enables before any route uses it. Afterward the probes
   run when a harness's version, its adapter or the contract changes, never
   for a change of prompt, inside a budget stated from the meter before they
   start. Their result is the evidence for what the adapter declares, with
   the version it was checked on. A harness whose installed version is not the
   one its adapter was checked on is due the probes; `check` says so and
   refuses nothing for it.

## How it is proven

Done is proved three ways, each reading the model that ran from the record of
what ran, never from the route:

1. **A build group.** One rig's implementation group is routed to an
   Antigravity model by its one line, builds one real part, is reviewed by a
   run of another family that counts, and is routed back by the same line.
2. **A hand.** A hand that works alone is started on Antigravity for one real
   charge and carries it out with mail into its turns, its skills, and a
   nudge that wakes it. Its next charge starts on Claude Code.
3. **The alert.** A session in a scratch city on Antigravity, holding the
   channel's tool and the set of tools it was meant to have, rings a test
   target.

Each runs inside a budget stated from Gemini's meter first, as the Mayor's
rule of 2026-12-08 asks of every city run in agy.

## The parts, in order

Each part lands alone and leaves the city working as it was, and each line it
newly allows comes with its check and its probes.

1. **The interface and Antigravity's city half.** `weforge-harness`, with
   `version`, `login`, `models`, `form` and `declares` for all three
   harnesses, Claude Code's and Codex's forms being their present ones moved,
   so that the route tool writes and checks every route through the adapters;
   Antigravity's `meters`, `run`, `ran` and `channels`; the table's two keys;
   the route tool's check of a route, with its seat's and its agents' needs
   and the waivers for what the city's harnesses do today, and families in
   its pairing. After it the tool can express an Antigravity route and refuses to
   write one for a worker, since item 4 is not yet proved; the meter shows
   both of Antigravity's allowances; and a print-mode review on Antigravity
   is run and shown to count through `run`.
2. **Antigravity's session half.** Why an idle Antigravity session is not
   woken, and the series patch that wakes it, proved by the probes; declared
   tools as a series patch; the items marked to try. With item 4 proved, the
   worker's route on Antigravity is allowed, and the Antigravity hand is added
   with the check of its start.
3. **Claude Code and Codex.** The rest of their adapters moved; `ran` for
   them; the Codex hand, and the hand's default harness; the dispatch test
   switched on.
4. **The check, everywhere.** The doctor check on the city's whole
   configuration.
5. **The record of what ran**, and the publish formula's check that a part's
   reviews count.
6. **The proof of done.**

A Gemini build becomes a regular route in part 2 and not before. Until then
the Mayor's builds on Antigravity are the Mayor's own measures under the
operator's decision of 2026-12-10, outside this change; from part 1 the Mayor
can read what such a build's Antigravity sessions ran with `ran`. Between
part 2 and part 5 the Mayor reads both sides of a Gemini build's review by
hand, as [Verification follows the run](#verification-follows-the-run) says.

## What changes, by repository

- **weforge-method.** The adapters and `weforge-harness`; the capacity
  program's readers, table, routes and pairing; the policy's harness-specific
  code; the hand command, its launcher and the hand declared once per harness;
  the record's pass; one check in the publish formula; the doctor check; two
  patches in the Gas City series; the harnesses skill; the documents below.
- **A city.** Its `capacity.toml` may name `harness` and `allowance`.
  WeForge's own city adds them as above and declares its `antigravity`
  provider with an effort option that writes no flag.
- **weforge-commons.** The decision below.
- **weforge-internal.** Its sign-in watch knows two harnesses and answers
  "unknown" for any other. A finding filed there asks it to read `login`.
- **Upstream Gas City.** Four filings prepared for the Mayor, none filed by
  this change's sessions: the builtin `antigravity` provider writes an effort
  flag beside a model whose name carries its effort, and a set of overrides
  with one unknown option is dropped whole; the wake of an idle Antigravity
  session; the projection of an agent's tool servers for Antigravity; and
  Antigravity's place in Gas City's own record of model calls, with a note
  that nothing durable records what a session was finally started with.

## The records

- **weforge-commons**, beside the forge contract's record, since it binds the
  pack, a city, the packaging of the harnesses and weforge-internal: a session
  runs on the harness its city names, and the factory reaches each harness
  through the harness contract, whose items and verbs the record counts as the
  forge contract's record counts its verbs.
- **The pack.** An ADR for the two halves and `weforge-harness`. It amends the
  capacity record, in which a reader belongs to a provider, and the record of
  the pack's departures from upstream, which gains one with its reason: `ran`
  reads each harness's own record where Gas City holds one of its own for two
  harnesses. The upstream documents, the roadmap, the commands' help and the
  description of the record's file follow.
- **The workflow-deep-dive line.** What the first two reviews found about
  stranded work is filed on that line's record as evidence, as
  [The boundary](#the-boundary) lists it.
- **gemini-harness's open pieces.** Its trial is done by the builder trial of
  2026-12-10 and 11 and by this change's proof. Its store of what the city
  learns about agy closes into the harnesses skill's agy file as the adapter's
  record. Its deploy's re-run of the skills proof becomes a probe.

## Answered from silence

Answers the liaison gave as envoy, and choices the design made, that no
decision, standing decision or principle of the operator's covers. Each gives
what was chosen and what it rests on. One answer first given here, on a city
run and the operator's own list of conversations, the operator has since
decided, and it stands among [their decisions](#the-operators-decisions).

The liaison's answers:

- **Every proof reads the model that ran from the run's own record, never the
  model requested.** On 2026-12-10 review routes named one model and another
  ran; a proof that trusts the request proves nothing. The operator's decision
  of 2026-12-11 has since said the same of every review.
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
  `weforge-forge`; `login`'s four states; the two kinds of read-only; `run`'s
  refusal of a review by the family it was to avoid.
- **A run is verified, not as asked or unverified**, from the route kept with
  its time and the options a bead carried, over every conversation of its
  claim; the Mayor is told of each that ends not as asked or unverified; and a
  review whose reviewed work cannot be read does not count.
- **The publish formula's first step holds the rule of another family for a
  build**, and a failed check goes the way the formula's failed checks go.
- **A recipe names its leaves, runs in print mode only under this change, is
  compared leaf by leaf, and a mixed-family recipe gets no relaxation of the
  review rule.**
- **Antigravity's provider keeps an effort option that writes no flag.**
- **A way to keep a city run out of the operator's list from its start
  replaces the removal afterward**, if a probe finds one that keeps the run's
  files.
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
- **From part 3, with no `--harness`, a hand starts on the harness of the
  city's own provider**, where today it always starts on Claude Code.
- **The record has a line for each run, rebuilt from its sources**, and a
  share is worked out over the intervals between readings, with the host's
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
capabilities with refusal, what was asked beside what ran, and the estimate of
a share are this design's own. The record lists three corrections to the
catalogue.

## The outside reviews

All three were run by the liaison on 2026-12-11, each on a model of another
family than the spec's writer, the model read from the run's own record. Each
finding was checked against the code and the CLIs it cited before it was
taken.

**The first**, on Codex (GPT-6.1 Sol, high), read the spec as first committed
and did not approve: six findings that block, nine to fix, three smaller. The
revision that answered it took all eighteen, and answered four of the blocking
ones by adding machinery: the pack's launcher in front of every session, a
receipt at each start, a sweep that closed an idle worker, and a recovery that
moved routes on its own.

**The second**, on Gemini 4 Neon, read that revision and did not approve: it
found that machinery colliding with Gas City's own lifecycle (a launcher as a
provider's command breaks the standing sessions' arguments and Codex's resume;
a refusal inside a start races the controller; a sweep on a timer fights Gas
City's backstop and could end a quiet build), and six further findings.

**The liaison's re-scope.** After the second review the liaison judged that
the design had drifted out of its scope into the queue's, and cut it back:
refuse at the line's check, verify after the run, make no Gemini build a
regular route before an idle Antigravity session is woken, and leave stranded
work to the workflow-deep-dive line. This revision is that design.

What stands from the first review: the orchestrator as a recipe with named
leaves; a session's needs drawn from its own configuration, item 8 in five
parts, and what ran readable for every seat; `ran` for Claude Code and Codex
named as new work; a line for each run, final only when the harness's record
is quiet; the share worked out over the intervals between readings, with the
host's other use apart and its limits said; the meter's samples and spread
with no figure chosen; a verdict's line naming the revision, the lane and the
round; the two kinds of read-only; a disposition for each channel; `login`'s
four states; the hand's default named as a change; and a test on what code
does in place of a ban on names.

**The third**, on Codex again, read the re-scoped design. It confirmed the
cut, found nothing to bring back into scope, and did not approve on six
findings of observation and order, each with a small fix; all six were taken.
A claim can span several conversations, so what was asked and what ran are
collected over all of them, and a gap leaves the run unverified. A recipe's
calls are compared leaf by leaf, by the role each call played. Part 1 brings
`login` and `declares` for Claude Code and Codex and the waivers for what the
city does today, and both sides of a Gemini build's review have a way to be
read before part 2 allows one. The Mayor is told of a run that ends
unverified as of one not as asked. A print-mode run writes a pending line
before it starts. And `check` refuses settings named on an Antigravity line,
since the trust patch then adds none.

**The approval.** The first two reviews asked that the operator decide whether
a city run leaves their own list of conversations. The operator decided it on
2026-12-11, and the liaison then approved the design as envoy at the revision
that took the third review's findings.

Of the first review, met another way: its finding that the final launch is unchecked is met by
verification after the run, which reads the options a bead carried as part of
what was asked. Its findings that a restored route strands its claim and that
the seam between two parts had no watch are met by building neither a restore
nor a seam, and their substance is filed for the workflow-deep-dive line. Its
finding on settings turning the trust patch off is narrower now that a
session runs a single model, and is met by the refusal the third review asked
for.

Taken from the second review: the effort option stays declared and writes no
flag, since Gas City drops a whole set of overrides for one unknown option;
the check of a build's reviews is named, the publish formula's first step, and
lands when all three harnesses have `ran`; a recipe's leaves are the adapter's
own table, proved by a probe on each version, and a route to a recipe waits on
the table's shape; a session's conversations are found from the key Gas City
records for it, and a print-mode run has a line of its own; both
sides of a review must be readable; each hand takes its harness's own way of
passing a prompt and is added with its adapter, the default changing only in
part 3; the check draws needs from the context advisory and from resumed
conversations and names an agent started outside a provider; and the route
tool checks a route's needs from the first part.

Fallen away with the re-scope, and filed for the workflow-deep-dive line where
they bear on it: the second review's findings on the launcher as a provider's
command, on a refusal inside a start, on the idle worker's sweep, and on
recovery's reopening of a step and choice of a fallback route.

## Non-goals

- Which roles go to Antigravity in the city's routing. That is decided by
  evidence, after this change.
- Which model a kind of work takes, the capacity table's shape, and when
  capacity is spent.
- What the city does with stranded work: recovering a claim, closing a
  session, moving a route on a program's own judgment.
- A check or a program of the pack's inside a session's start.
- Any subscription bought.
- Phone access for an Antigravity session, and a standing session on
  Antigravity.
- The move off Claude's own memory.
- The Gazette's Neon trial.
- The route tool's reading command that writes, and a build's worker reading
  the comments on its step: findings of their own, the second the same on
  every harness.
- A fourth harness.
- One harness contract with an adapter for each, and the record of what ran:
  not built in this form, and open with the operator.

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
- How the `antigravity` provider's effort option is declared so that it writes
  no flag, and where that declaration is written in a city of each table
  shape.
- The names of the hand's templates, with the present one kept working.
- The record's file name, how the route tool keeps a route's time, how long a
  harness's record must be quiet for a line to be final, and how often the
  meter reads.
- For each formula the city runs: the mapping from the store's fields to a
  verdict's line, and which of a part's steps are its reviews.
- Where the history of a session's conversations, of its starts and of a
  bead's options is read from, for each harness, and what counts as a gap in
  it.
- Part 1's reading of agy's state directory for a memory across
  conversations. Part 2's first task: why neither the queued nudge nor Gas
  City's backstop wakes an idle Antigravity session; and the probes of the
  controller's readings, `skills.json`, the plugin for declared tools, the
  global configuration, the hook on an agent's start and agy's own way to
  name a session.
- Which kind of read-only Claude Code's print mode gives.
- The budget of each live probe.

## Left to the Mayor

- Filing the four upstream reports, and the finding in weforge-internal.
- The model a class holds for an Antigravity entry in the city's table, for
  the proof.
- Closing gemini-harness and its open pieces as [The records](#the-records)
  says.
- Between part 2 and part 5, reading that a Gemini build's review ran a model
  of another family: an Antigravity side with `ran`, a Claude Code or Codex
  side from Gas City's own record of model calls.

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
- The three outside reviews, beside them at
  `/var/mnt/scratch/harness-adapter/review-codex.md`, `review-gemini.md` and
  `review-codex-3.md`.
- agy 1.5.20's own documentation of its hooks, tool servers, skills and
  plugins, as installed on the city's host, and the harnesses skill.
- This repository: the forge contract's program and tests, the capacity and
  policy code, the publish formula, the launcher and the hand command, ADRs
  0026, 0027, 0033 and both numbered 0038, and the model-policy spec.
  weforge-commons: ADRs 0020, 0025 and 0027.
- The city: `capacity.toml` and `city.toml` as they stood on 2026-12-11.
