# The harness layer: one short contract, one file for each harness

Date: 2026-12-25

Slug: harness-adapter

Home: weforge-method

Status: derived in the city on 2026-12-25 by the feature's hand, on Claude Opus
5.6 (`claude-opus-5-6`), from the brainstorm's bead of 2026-12-24 and its charge
of 2026-12-25. The operator was not in the session. Reviewed twice on 2026-12-25
by Gemini 4 Neon (`gemini-4-neon-high`) and revised to its findings the same
day.
Approved by the liaison on 2026-12-25 at
`6b8733f68b861e8817d575d82d5f1234500dbe44`.

Sources read: weforge-method at `c39e5462`; weforge-commons at `b412daea`; Gas
City 1.5.1 at `4f698fe2`; the first form's code at `ed68c7c2`, which never
merged, as evidence of what the need cost the first time; and WeForge's
`capacity.toml` and `city.toml` as they stood on 2026-12-25. Claims these do not
establish are marked unverified.

This design replaces everything in
[the design of 2026-12-11](2026-12-11-harness-adapter-design.md) except its
section "Revision of 2026-12-23: the small form", which is being built and goes
on as it is.

## Intent

WeForge's work runs on models that a few large companies sell, each through its
own coding agent: Claude Code, Codex, and Antigravity. The program that runs a
model as an agent is a harness. If WeForge's own code only works with the
harnesses it has today, then those companies decide where WeForge can go. The
operator wants WeForge free to move: to shift work between the harnesses it has,
to take on one it does not have, and to leave one.

**What moving costs today.** Routing is already free of names. A line of the
city's table moves a kind of work to any provider that Gas City can start, and
Gas City 1.5.1 installs its hooks for fourteen harness families. The pack is
what binds. It decides by a harness's name in fifteen of its source files, each
with its own test of the name, and two more list the harnesses' meter readers
and the directories they leave in a worktree:

- A provider on a harness outside Claude Code and Codex is refused by `policy
  run` and by the hand command, and the look at what a session ran cannot read
  it. Antigravity is such a harness today.
- A provider of another company's models running inside Claude Code or Codex is
  refused altogether. `policy apply` compares the provider's name with the
  harness it rests on, finds them different, and restores the old routes.
- A city that drops Claude cannot start a hand for a person, since that hand is
  put on `claude` by name.

So taking on a harness means finding all of these, and nothing says when they
have all been found.

**The smallest change that solves it.** Put what the pack knows of a harness in
one file, one file to a harness, and have those places ask it. Let the table say
which harness a provider runs on. That is this design, with one addition: the
operator also decided that each run reports its model, its share of the meter,
and how it fared, and this is met in the least form that answers: one key that
joins records the city already keeps.

**What it costs to keep.** The source grows by about 400 lines, as the plan
counted it, and the tests by about 300, an estimate nothing has checked yet,
while about 1,000 lines of present source move and keep what they do. After that, one file for each harness is kept level with that harness's
releases, which the pack already does in scattered places. The layer has no
program, order, state, or schema of its own. It lives as long as the pack drives
harnesses. A harness's file goes when WeForge leaves the harness.

**Taken for granted**, for the review and the approver to correct:

- Gas City stays the layer under the pack, and a session's own mechanics (its
  start, prompts, mail, skills, and wake) stay there.
- Being free to move means that a move is cheap and its extent is known. It does
  not mean that every harness does everything.
- The measure of the layer is what a person edits to take a harness on or to
  leave it, and not how alike the harnesses become.

## Decided and proposed

### Decided by the operator before this session

- **The principles stand, and the layer is built now, designed again from the
  need and much smaller** (2026-12-24 18:02Z). Reason: this is WeForge's
  sovereignty. Without the layer WeForge can be bound to one giant provider, or
  to a small number of them; with it, WeForge is freer to move. The other
  options put were to let the layer go for now and keep the aim, and to drop the
  aim. "Much smaller" was put against the first part of the first design as
  built, about 8,600 lines with its tests.
- **Principles 1 to 3** (agreed 2026-12-08): one harness contract, with each
  harness behind its own adapter; each adapter native to its harness, with no
  common denominator; the harnesses parallel, with no special case in either
  direction. Reason: harness independence is a principle of WeForge's
  architecture.
- **Principle 4** (agreed with them): the adapter builds on Gas City's provider
  layer wherever the contract already lives there, and what belongs upstream
  goes upstream. No reason is recorded apart from that of the principles.
- **Principle 5** (2026-12-10): every harness reports, for every run, at least
  the model, the share of its meter spent, and how the work fared in review,
  meaning whether it passed the first time or came back. Reason: to measure
  roughly the value each subscription gives, so that capacity can be shifted
  among them where it pays.
- **Principle 6** (2026-12-10): a harness is not one vendor. Another company's
  models can run inside Claude Code or Codex. Bringing one in is not part of
  this change, and the contract leaves room for it. Reason: a later way to more
  capacity is to add economical subscriptions.
- **A review is by a model of another family than its author's**, and counts
  only where the run's own record shows the model that ran (2026-12-11). Reason:
  a mind of another family checks what one family made.
- **A user with no Gemini account sees nothing fail and nothing nag**
  (2026-11-28). No reason is recorded with it in the sources read.

### Decided for the operator by the liaison, open to their correction

- Making the three harnesses interchangeable meets half of the reason. The other
  half is what it costs to take on a harness or a provider outside the three,
  and to leave one (2026-12-24).
- Principle 5 is met in its least form (2026-12-24).
- "Now" means without waiting for a fourth harness, and not ahead of the private
  city's road, which the operator has put first (2026-12-24).
- What fell on 2026-12-23 stays fallen: the refusal where a line is written,
  publish's check of a review, and a harness named at a hand's start.

### Proposed by this design

1. The contract is ten items, each with a caller that exists today.
2. Each harness is one source file that answers those items. A harness may leave
   an item out, and the command that needed it says so by name.
3. A provider whose harness has no file still takes routed work through Gas City
   alone.
4. Two optional keys in the capacity table: `harness` and `allowance`.
5. The commands a person or session uses do not change. There is no
   `weforge-harness` program.
6. `policy look` reports a run on every harness that keeps a record, with the
   most of the meter it can have spent, and finds it from the session that the
   store names beside the work. How the work fared stays where it is recorded.
7. One test keeps harness names out of the rest of the pack.

## Design

### The contract

The contract has two halves, as before. The first is Gas City's: what a session
needs from its harness while it runs. Nothing here touches it, and the small
form's wake is a patch to it.

The second is the pack's, and it is this list. An item is here because a command
of the pack asks for it today. Nothing is listed because a harness happens to
offer it.

| | Item | Who asks | Claude Code | Codex | Antigravity |
| --- | --- | --- | --- | --- | --- |
| 1 | The program's name, and the directories it leaves in a worktree | the version read, the launcher, `policy run`; the hand command and the closes | moves | moves | `agy`; moves |
| 2 | The start: arguments and environment for a model, an effort, and the research floor, fresh or resumed | the routes fragment, the launcher, `policy run` | moves | moves | new |
| 3 | The arguments a run may not carry, since they would change the model or effort | `policy run` | moves | moves | new |
| 4 | Whether a command line starts a session | the shell hook | moves | moves | new |
| 5 | What its hooks tell the admission hook: a session's start, and each start of an agent or workflow, with the fields, efforts, and short names it uses | the admission hook | moves | moves | a session's start: new; the rest not used |
| 6 | What a session ran, from the harness's own record | `policy look` | moves | moves | new |
| 7 | The meter readers it provides, by the names the table uses | the meter, the card | moves | moves | moves |
| 8 | Whether a run now would be paid for beyond the subscription | `policy room`, `policy run`, the hand command, the card | none | moves | none |
| 9 | Newer models than the table's | the `models-current` check | moves | moves | none |
| 10 | Its hand: the template, the arguments that name it, and whether a person can reach it away from the terminal | the hand command, the launcher | moves, reachable | moves | from the small form's hand |

"Moves" means that the code exists and changes place, not behavior. "None" means
that the harness offers nothing for the item or that nothing has needed it. One
place needs no item: the note a route proof makes on Codex's command override is
asked instead of every provider in the proof.

The items are what callers use and not the union of what harnesses offer
(library record, 1). The contract is one Rust interface inside the pack's
library, in `src/harness/`: a file for the contract with the list of harnesses,
and one file each for Claude Code, Codex, and Antigravity. An item left out has
a default answer of "none" in the interface, so a new harness's file holds only
what that harness has. The exact types are the plan's.

**Why it is not a program.** The forge contract is a program because prompts and
formulas call its verbs. No session needs a harness's verb: it needs a run
started, a route written, or a run read back, and `policy`, `route`, `capacity`,
and `hand` already do those. A program beside them would be a second door to the
same acts.

**What is said when an item is missing.** The command that needed it fails or
answers "unread" as it does now, naming the provider and what its harness lacks,
such as "kimi has no hand". Nothing checks ahead of time. The small form of
2026-12-23, which the liaison and the Mayor approved, let that check fall, and a
first failed start is seen at once and costs minutes.

### The two keys

A provider in the table is something the city can route work to. Two optional
keys say what it rests on:

```toml
[providers.antigravity]
reader = "none"
allowance = "gemini"

[providers.example]
reader = "none"
harness = "claude"
```

- **`harness`** names the harness the provider runs on, by Gas City's name for
  its family. Without the key, it is the provider's own name.
- **`allowance`** names the provider whose meter the work draws on. Without the
  key, it is the provider's own name. It replaces the one pairing written into
  the code, by which Antigravity's work draws on Gemini's meter.

The pack takes everything about how to run a provider from its harness, and
everything about which model to run from the provider's own entries in the
classes. This is where one company's models inside another's harness fit.

Four things follow from the key:

- `policy apply` and the policy check compare the harness the configuration
  gives an agent with the harness the table gives the model's provider, and no
  longer with the provider's name. Where two providers list one model, either
  satisfies the check.
- A provider that the city's own file declares, on a harness whose start carries
  an environment or arguments, gets them from the fragment as a patch of that
  provider, so that the agents its sessions start are held to the provider's own
  research tier. Gas City merges a patch's environment into the provider's own,
  but a patch's appended arguments replace the provider's. The fragment
  therefore writes the arguments the city's file appends first, and its own
  after them.
- `policy run` starts such a provider with the command, arguments, and
  environment that the city's own files give it, and the policy's after them. It
  reads the files without the fragment, whose arguments it would otherwise pass
  twice, and takes the harness's command where they name none. These are what
  lead the harness to the other company, and a start by the harness's bare name
  would lose them without a word.
- Gas City tells a session its harness's family and not its provider. So the
  fragment gives every provider for which the table names another harness its
  own name, in the environment of its patch, whatever else its harness's start
  carries, and `policy run` gives it to what it starts. The admission hook reads
  that name first, and Gas City's where it is absent, as it is for every
  provider named as its harness.

A table without the keys reads as it did, with one exception: WeForge's own
table needs the line `allowance = "gemini"`. The program of today ignores a key
it does not know there, so the line goes in first and nothing has to be timed.

### What a move costs afterwards

This is the design's measure. Each row is everything a person edits.

| The move | What is edited |
| --- | --- |
| A kind of work, from one harness to another | One line of the table, as now |
| Another company's models inside a harness the pack knows, for routed work and reviews | The provider in `city.toml`; in the table, its entry with `harness` and its models, one of them at the research tier. A hand stays with the provider named as the harness |
| A harness that Gas City knows and the pack does not, for routed work | The provider in `city.toml`; in the table, its entry and its models. No code. Until it has a file, the sweep keeps its worktrees and says which untracked directory it found |
| The same harness, for reviews, hands, meters, and records | One file in `src/harness/`, one line in the list, and only the items wanted; for a hand, its agent's directory and its provider in `pack.toml`, as Codex has them; for a session's start to be recorded, its hook file |
| Leaving a harness | Its lines in the table and `city.toml`. Later, its file, its line in the list, its hand's directory together with the hand's provider in `pack.toml`, and its files under `overlay/` and `factory/` |

A new city offered on the harness also needs its two files under `factory/`, as
Claude Code and Codex have.

A harness that Gas City does not know either needs Gas City's half first. That
is work upstream or in the pack's patch series, and this layer does not shorten
it.

Gas City's entries differ in what they declare. Where one has no option for the
model or the effort, names the effort in the model, or runs a program of another
name than its own, the city's provider declares what is missing, as the small
form does for Antigravity with an effort option that writes no flag. That is
configuration, and not a case in the pack.

### Leaving Claude

Three things put a session on Claude by name, and each becomes a question to the
contract:

- **A hand for a person** goes to the kind's provider where a person can reach
  its harness away from the terminal. Otherwise it goes to a provider of the
  table whose harness can be reached so, the launch provider first and then by
  name. Today that is always Claude, so nothing changes. Where the table has no
  such provider, the hand starts on the kind's own, and the command says that it
  can be reached only from a terminal.
- **An open hand whose charge comes to name a person** is refused, as now, only
  where the table has a harness that can be reached away from the terminal and
  the hand is not on it.
- **A hand's stale record** is passed over for a harness whose hand can start on
  Gas City's defaults, and refused for the others. This is a fact of the
  harness's hand, and part of item 10.

A hand is still one for each harness, on the provider named as the harness. A
kind tied to another provider on that harness has no hand, and the command says
so.

### Antigravity's file

Its new items are short, since the pack's skill already records each fact:

- **The start** gives the model alone where the model's name carries its effort,
  and never an effort beside it.
- **`policy run review --provider antigravity`** therefore works as it does for
  the other two, and refuses `--model`, `--effort`, and `--settings`, whose
  value can name a model.
- **The shell hook** sends a direct start of `agy` to `policy run`, as it does
  for the other two. A start is a command with a prompt, or with no subcommand
  at all. The one prompt that passes is `/usage`, which is the quota reading and
  starts no turn. `models` and the other subcommands pass.
- **A session's start** is recorded from Antigravity's own `SessionStart` hook,
  which runs once when a conversation begins and not when it is taken up again.
  Its message carries the conversation's id and the model. It runs for a
  subagent's conversation too, where the message holds no input from outside,
  and that one writes no line. The pack ships the hook in the same file as Gas
  City's own, `.agents/hooks.json`, under a group name of its own, since Gas City
  merges the two files by those names. This is what lets a look find an
  Antigravity session by the city's id for it.
- **Its hook before each tool is not used.** Antigravity 1.5.20 has one, and it
  runs for the agent tool and for the shell. A call of its agent tool names no
  model, and the agent runs on its parent's, so there is nothing to refuse. A
  door on its shell would stop a session there from starting another harness
  without the policy, which nobody has seen, and which `policy look` would show;
  it would cost a hook before every shell command. The Mayor decided this on
  2026-12-25. If the case is met, the door is one small task.
- **The record** is the conversation's transcript, whose steps name their model.
  Turns are read from it as from the others'.

The skill's text on running a review through `agy` changes to match.

### What each run reports

The operator asked for three facts about each run: the model, its share of the
meter, and how the work fared. The city already records nearly all of this, in
three places that nothing joins:

- **How the work fared** is in the planning store for a dispatched build. Each
  step names the session that did it and its attempt, and each review step its
  verdict, so a part that passed the first time is one whose first attempt was
  approved. Both the sessions that wrote and those that reviewed are there. For
  a hand it is on the forge: the patch's revisions, and the review that accepted
  one.
- **The model that ran** is in the harness's own record, which `policy look`
  reads.
- **The meter** is in the hourly readings.

Three small changes join them:

- **The line written at a session's start gains the city's id for the session.**
  The store names a session by that id, and the harness's record by another. Gas
  City's own record of a session holds both, for every harness, but deletes it
  within days of the session's close, and a subscription is weighed over weeks.
- **`policy look` takes that id**, beside the alias and the harness's key it
  takes now, and works on every harness that keeps a record. So from any step in
  the store, one command gives the model that did it.
- **`policy look` reports the meter.** It takes the weekly reading of the
  provider's allowance last taken before the session's first turn and first
  taken after its last, and gives the difference as the most the run can have
  spent, with the two times. Runs side by side draw on one meter, so it is an
  upper estimate, and is called that. It is worked out when asked, so the later
  reading exists within the hour of a run's end. Until then, and where a reading
  is missing or the window reset between the two, the look says so.

A print run in Antigravity leaves no line of its session, and is looked at by
its conversation's id with `--provider`. The look then reports what ran and the
meter, and compares the model with nothing. This replaces the skill's separate
way of reading a reviewer's model on each harness.

**Why this is the least form.** The aim is the accepted work each subscription
gives in a week, roughly, weighed against its price. The store and the forge
give the accepted work and what came back, the one new key gives the
subscription that did it, and the readings give what the week took. No line is
written about how work fared, no step of a workflow changes, no pass gathers
anything, and no report ships: the Mayor or the liaison asks when they weigh the
subscriptions. The lines are kept eight weeks, as the readings are, which is the
time in which the join can be made.

### What this design does without

The first design had these, and each is left out for its own reason.

| Left out | Reason |
| --- | --- |
| The program `weforge-harness` and its eleven verbs | The pack's commands already do the acts |
| The seat check, its needs, its waivers, and its doctor check | A failed start shows itself; the small form's table in the skill says what each seat is known to have |
| `declares` and the contract's nineteen numbered items | An item left out of a harness's file is the declaration |
| `prove` and its live probes | `route prove` already keeps a pair's proof and marks it due when a harness's version changes |
| `login` | Its one caller was another repository's watch, which already asks each harness itself |
| `channels` | Nothing reads it |
| Recipes, a model with a planner and an executor | The city's table names single models |
| The pass, the record of what ran, and the line for each standing session | The facts are recorded where they arise; one key joins them |
| A key for a model's family | See Non-goals |

## Tests

1. **What moves is unchanged.** The present tests of the policy, launcher,
   meter, card, models, routes, and hands pass as they are, except where one
   names a module that moved or a table that needs `allowance`.
2. **A provider inside a known harness.** With a table and configuration that
   hold a made-up provider on Claude Code, with a variable of its own: `policy
   apply` writes its routes and its patch, `policy run` starts it on its own
   model with that variable, and an agent its session starts is admitted at that
   provider's research tier. The same with one on Codex that appends an argument
   of its own, which the patch and the run both keep, for the first two.
3. **A harness with no file.** Its routes are written and applied. `policy run`,
   the hand command, and the look each name what it lacks. The card, the meter,
   and the doctor's checks say nothing of it beyond what they say today of a
   provider with no reader.
4. **A city without Claude.** A hand for a person starts on the kind's provider,
   and the command says how it can be reached.
5. **Antigravity.** The start holds no effort beside a model that carries one;
   the refused arguments are refused; the shell hook passes `agy models` and the
   quota reading and refuses any other prompt; a conversation's start
   writes one line and a subagent's none; the look reads the models from the
   transcript fixtures. Those stand among the first plan's build records, which
   go when the feature closes, so the tests take copies.
6. **The join.** A look by the city's id for a session finds its record, on each
   harness. It gives the difference of the two readings, and none where one is
   missing or a reset lies between them.
7. **Names stay in their files.** One test walks `src/` outside `src/harness/`
   and fails on a harness's name, as the list of harnesses gives it, in a quoted
   string of code that runs. Two places are named in the test with their
   reasons: the city move and the packet's selector (Non-goals). A name inside a
   longer one, such as a variable's or a credential file's, is not a match. It
   reads the list, so a new harness is covered on the day it is added. It is
   worth its keep because names came to stand in fifteen files with nobody
   meaning them to, and a new one breaks nothing until someone tries to move.

No test may freeze the list of items, the wording of a refusal, or the text of
the skill.

After delivery, one live proof: a small real review is run by `policy run
review` on each of the three harnesses in turn, and `policy look` reads back the
model each used. Each waits for its subscription to have room. The proofs of a
build and a hand on Antigravity are the small form's, and are not repeated.

## The records

- **An ADR in weforge-method**: the pack's half of the harness contract is one
  file for each harness behind a list of items its own commands use, with no
  program; a provider names its harness and its allowance; a harness without a
  file takes routed work through Gas City alone. It amends
  [ADR 0052](../../adr/0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-and-refused-at-the-harness-s-doors.md),
  which says that a third harness has no hook. Antigravity has one before every
  tool, and the ADR says that the pack does not use it for this, and why. Its number is taken when it is
  written.
- **weforge-commons ADR 0050** is proposed, and describes the first design. It
  is amended to this one. What stands: a session runs on the harness its city
  names and keeps it for its life, the three words harness, allowance, and
  family, the session's half in Gas City, and a review counted by its record.
  What goes: the nineteen items, the program and its verbs, the refusal where a
  line is written, the waivers, and the three results of verification.
- `skills/harnesses/`, the help of `policy` and `hand`, the paragraph of
  `docs/reference.md` on the capacity table, and `docs/roadmap.md` are brought
  level. The two keys are written where the factory's template shows the
  table's form.

## The parts, in order

1. **weforge, the city's repository: one line.** `allowance = "gemini"` under
   `[providers.antigravity]` in `capacity.toml`. It waits on nothing.
2. **weforge-method: the layer.** The contract, the three files, the two keys,
   the look's additions, the tests, the ADR, and the texts. It waits on nothing
   to be built, and on part 1 to be delivered.
3. **weforge-commons: the amendment of ADR 0050.** It waits on part 2's merge.
4. **The delivery and the live proof.** It waits on parts 1 and 2.

**Beside the small form.** Neither waits for the other. Both touch the launcher,
the hand command, the fragment, and the version read, so whichever merges second
is brought onto the first:

- Where the layer merges first, the small form's Antigravity hand becomes its
  agent, its provider, and item 10 of Antigravity's file, and its fix of the
  command name is already made by item 1. The plan's tasks 6.1, 6.2, and 1.1 are
  then cut to that.
- Where the small form merges first, the layer moves what it added.

The first order is less work. It is open now, since those tasks wait for the
wake and the layer does not.

**The parts and tasks that waited for this design**, by the numbers of the plan
of 2026-12-11:

| | With this design |
| --- | --- |
| Part 2, the commons record | Merged already as ADR 0050; amended by part 3 here |
| Part 4, `prove`: tasks 4.1, 4.2, and 4.3, and its delivery | Done without, and closes |
| Task 7.1, the two meters moved | Needed; planned again in part 2 here, as a move alone |
| Task 7.2, `ran` for Claude Code and Codex | Closes; no such verb is built. The records `policy look` reads today move in part 2 here |
| Task 7.3, `run` and `channels` | Closes; `policy run` exists, and `channels` is done without |
| Task 7.4, the policy's doors and the launcher's forms | Needed; planned again in part 2 here |
| Task 7.5, the Codex hand and a hand's default harness | Closes; the Codex hand is shipped, and the default fell on 2026-12-23 |
| Task 7.6, the dispatch test and the documents | Needed; planned again in part 2 here |
| Part 7's delivery | Needed, as part 4 here |
| Part 8, the doctor check: task 8.1 and its delivery | Done without, and closes |
| Part 9, the record of what ran: tasks 9.1, 9.2, and 9.3, and its delivery | Closes; the look and its one key meet principle 5, and publish's check stays fallen |
| Task 10.3, Claude Code's and Codex's probes | Done without, and closes |
| The finding on another repository's sign-in watch | Stops waiting, since no `login` comes. A third harness is a case for that watch to add |

Tasks 1.2 to 1.9, 3.2, 5.4, 5.5, 10.2, and 10.7 of that plan fell with the small
form on 2026-12-23 and do not come back here. Of them, two left something that
somebody still does: a first review that counts is this design's live proof, and
a defect found in Gas City goes upstream as any other does, by principle 4.

Nothing of the first form's code is kept.

## Completion

- A harness's name decides nothing in the pack outside its own file, except in
  the two places the test names.
- The tests above pass, and the present ones pass as test 1 says.
- The five rows of "What a move costs afterwards" are true of the delivered
  pack, and the harnesses skill gives them to whoever takes a harness on.
- `policy look` has read back the model of one real review on each of the three
  harnesses.
- From one dispatched build's steps in the store, `policy look` has given the
  model and the meter of the session that wrote a part and of the one that
  reviewed it.
- The layer's own changes grow the source by no more than 450 lines and the tests
  by no more than 400, neither counting blank lines. Beyond either, the part goes
  back to its design, since the operator's condition was that this be much
  smaller.

  The measure was changed after its result was known. As approved, this bound was
  on "the new source outside moved code", which counts lines written, and the
  plan's count of those was about 685. On 2026-12-25 the liaison, asked by the
  Mayor, answered that growth is counted, for the source and the tests alike, and
  that both numbers stay. Its reason: the bound stands for the operator's
  condition, put against about 8,600 lines with tests, which either count meets
  many times over; growth is what is kept; and whether the layer is the smallest
  form was the elegance gate's question, which the plan has been through. The
  measure is not changed a second time.

## The outside review

**First review**, 2026-12-25, by Gemini 4 Neon (`gemini-4-neon-high`, as every
step of the run's own record shows). It read weforge-method at `06230a23`,
weforge-commons at `b412daea`, Gas City at `4f698fe2`, the city's settings, and
the host's configuration. Verdict: approvable after revision, with the shape
passing the elegance gate. Five findings were blocking, four should-fix, and one
minor.

| Finding | Resolution |
| --- | --- |
| 1. Another company's provider would lose its own environment and arguments, and needs a research model | Taken: `policy run` carries them, the patch keeps them, the check accepts either provider of a model, and the table of moves says what is needed |
| 2. The table of moves left out the directories a harness leaves, the hand's provider, the factory's files, and what some of Gas City's entries lack | Taken: item 1 holds the directories, and the rows and the text after them say the rest. A harness with no file keeps its worktrees until it has one, as the review allowed |
| 3. The line on how work fared could not hold its later reading or find its sessions | Taken another way: the line is gone. The store already names each step's session, attempt, and verdict, so one id on an existing line joins them, and the meter is read when asked |
| 4. Principle 5 was narrowed without the operator: no share, no reviewing runs, and a wrong reason on rounds | Taken another way: every run is covered, reviewing runs with them, and the share is given as an upper estimate. That leaves no departure to put as a question. How close the estimate is stands under For the operator |
| 5. The route proof's note on Codex, the count of files, and all that the admission hook reads | Taken: the note is asked of every provider, item 5 names the rest, and the two files that list names are stated beside the fifteen that decide by one |
| 6. The transcript fixtures are not on `main` | Taken another way: they are, among the first plan's build records and not among the tests' fixtures. The tests take copies |
| 7. Three records of decisions | The small form is given to the liaison and the Mayor, and the comparison with 8,600 lines is added. Declined for the reason of principle 6, which the feature's epic records in those terms, and for the estimate of 600 and 350 lines, which the gate's verdict gives for the whole of the first part |
| 8. Tasks missing from the account of the old plan | Taken: they fell with the small form, and the text now says so |
| 9. Two choices missing from Answered from silence, and the quota reading that is itself a prompt | Taken. The choice of file went with the line, and how long the join can be made is listed in its place |
| 10. Another repository's watch described too closely | Taken |

**Second review**, 2026-12-25, by the same model, as every step of its own run's
record shows, of the revision at `d98f7d0b` against the same repositories. It
was asked for because the revision met principle 5 in a way the first review had
not proposed. Verdict: approvable after revision, with nothing blocking. It
found the first review's findings resolved and its declined parts rightly
declined, and held that the upper estimate of the meter's share is a fair
reading of the operator's words that need not wait on them.

| Finding | Resolution |
| --- | --- |
| 1. Should-fix: how Antigravity's hook file merges, where its hook finds the conversation's id, and how often it writes | Taken |
| 2. Should-fix: a provider's name must reach its sessions whatever its harness's start carries, and `policy run` should read the city's files and not the resolved configuration | Taken, and the open claim it settles is removed |
| 3. Minor: two phrasings, on the gate's estimate and on the week's total | Taken |

## Answered from silence

By the designer, on 2026-12-25:

1. **The layer has no program of its own.** The forge contract's form was the
   operator's example. What it shares with this is one contract and an adapter
   for each, which are kept. Its program has no caller here.
2. **A harness with no file is let through for routed work**, and refused only
   by the command that needs what is missing. Refusing it outright would make
   the pack's list the limit on where WeForge can go.
3. **`agy` started directly from a session's shell is refused** and sent to
   `policy run`, as the other two are. Leaving it out would be a special case.
   It touches sessions of a city with a policy, and not the operator's own use.
4. **A hand for a person, in a city with no harness that a phone can reach,
   starts anyway** and says so. Refusing it would tie WeForge to Claude.
5. **The share of the meter is given as the most a run can have spent**, from
   the readings on either side of it. No harness's meter tells one run from
   another beside it. The first design divided each movement among runs by their
   tokens, which needed a pass over every session on the host and was itself an
   upper estimate.
6. **How work fared is read from the store and the forge, and is not copied to
   the run.** They record it already, for each attempt and each review, and a
   copy would need a writer at the right moment on every path.
7. **The join can be made for eight weeks**, as long as the policy's lines and
   the readings are kept. A subscription is weighed by the week.
8. **A hand is one for each harness**, on the provider named as the harness, as
   now. A hand for another company's provider would need a template and a
   provider in the pack for each, and nothing has asked for one.
9. **A provider inside a harness must have a model at the research tier**, since
   that tier is the floor for the agents its sessions start. `policy apply`
   refuses the table without one and says so.
10. **The ceiling of 450 and 400 lines** is the designer's reading of "much
   smaller". How it is counted was settled later, under Completion. The gate's estimate of a small form of the first part alone was
   about 600 and 350.

## Non-goals

- **Taking on a fourth harness or another company's provider.** The tests use
  made-up ones.
- **A key for a model's family.** `policy room` takes a provider's allowance for
  its family, which is true of every provider the table has. It stops being true
  when one family is reached through two allowances, as Claude's models inside
  Antigravity would be. The key comes with the first such entry. Until then a
  review still counts only by the model its record shows.
- **The city move**, which renames a city and carries the paths that each
  harness's files hold. It names those files because they are what it edits. A
  harness it does not know keeps its old paths, and loses the thread of its
  conversations in a renamed city and nothing else.
- **The packet's selector**, which runs only on Claude because that is the one
  harness whose confinement to reading has been verified. Without Claude, a
  packet is cut by hand.
- **Standing sessions on another harness.** The Mayor's and the liaison's lines
  are in the city's own file.
- **A report on the value of each subscription**, any price, and any change to
  which model a kind of work takes.
- **Gas City's half**: the wake, declared tools, and whatever another harness
  lacks there.

## Constraints

- The small form goes on, and this neither delays nor rebuilds it.
- What Claude Code's and Codex's sessions are given at a start, and what the
  meter writes, stay byte for byte the same.
- A city with no `capacity.toml`, and one whose table names no Antigravity
  provider, are read as before.
- No credential, and no text of a prompt or answer, reaches an error, a record,
  or a test.
- The live city is untouched by the build, and no test runs a real harness.

## Library

The library was consulted for one need: when a third party's tool is worth
putting behind a boundary of one's own, and how thick that boundary should be, to
decide the form of the layer. The record holds the passages, at
pentaxis93-library: `citations/weforge-method/2026-12-25-harness-adapter-design.md`.
The design takes from them that a boundary holds what its owner uses and no
more, since each layer has its upkeep (library record, 1); that it is there to
make a tool easy to replace, and not to predict the next one (library record,
2); that a tool is judged also by how it would be left (library record, 3); and
that no one supplier's product should be what the rest is built around (library
record, 4). The record lists no correction to the catalogue.

## For the operator

- **Item 5 of Answered from silence is the nearest to your own words.** You
  asked on 2026-12-10 for the share of its meter that each run spent. This gives
  the most a run can have spent, which is close when few runs share a meter and
  loose when many do. The runs' figures overlap and do not add up to the week,
  whose total the readings themselves give. A closer share would divide the
  meter by tokens and cost several hundred lines more.
- Nothing is waiting on you.

## Repository claims the plan checked

Settled by the plan's hand on 2026-12-25, by live runs of Antigravity 1.5.20 and
by the source:

- **That Antigravity runs the pack's own hook beside Gas City's: true.** Every
  group of the merged file ran. It has a hook for a session's start as well,
  which this design had said it lacks; Antigravity's file, above, is corrected.
- **That Antigravity has no hook on its agent tool: false.** It has one before
  every tool. The Mayor kept the layer as approved, for the reason given under
  Antigravity's file, and the pack's ADR 0052 is corrected with the layer.
- **That the estimates of lines hold: not as they stood.** The source grows by
  about 400 lines and not 350, by a count of the new lines written out, and the
  bound's measure was changed, as Completion says. The tests were not written
  out. The plan's section on size gives the count and how it is taken.

## Mid-session asks

None

## Left to the plan

- The interface's types, and whether an item is a function or a value.
- The name of the variable that carries a provider's name to its sessions.
- How the tasks are cut, and where the moves are separated from the changes so
  that a reviewer can see each alone.
- The form in which commons ADR 0050 is amended, by that repository's own rules.
