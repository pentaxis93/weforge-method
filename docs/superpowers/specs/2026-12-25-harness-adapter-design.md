# The harness layer: one short contract, one file for each harness

Date: 2026-12-25

Slug: harness-adapter

Home: weforge-method

Status: derived in the city on 2026-12-25 by the feature's hand, on Claude Opus
5.6 (`claude-opus-5-6`), from the brainstorm's bead of 2026-12-24 and its charge
of 2026-12-25. The operator was not in the session.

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
with its own test of the name:

- A provider on a harness outside Claude Code and Codex is refused by
  `policy run` and by the hand command, and the look at what a session ran
  cannot read it. Antigravity is such a harness today.
- A provider of another company's models running inside Claude Code or Codex is
  refused altogether. `policy apply` compares the provider's name with the
  harness it rests on, finds them different, and restores the old routes.
- A city that drops Claude cannot start a hand for a person, since that hand is
  put on `claude` by name.

So taking on a harness means finding fifteen places, and nothing says when they
have all been found.

**The smallest change that solves it.** Put what the pack knows of a harness in
one file, one file to a harness, and have those places ask it. Let the table say
which harness a provider runs on. That is this design, with one addition: the
operator also decided that each run reports its model, its share of the meter,
and how it fared, and this is met in the least form that answers.

**What it costs to keep.** About 350 lines of new source and 300 of new tests,
by estimate, while about 1,000 lines of present source move and keep what they
do. After that, one file for each harness is kept level with that harness's
releases, which the pack already does in scattered places. The layer has no
program, order, state, or schema of its own. It lives as long as the pack drives
harnesses. A harness's file goes when WeForge leaves the harness.

**Taken for granted**, for the review and the approver to correct:

- Gas City stays the layer under the pack, and a session's own mechanics (its
  start, prompts, mail, skills, and wake) stay there.
- Being free to move means that a move is cheap and its extent is known. It
  does not mean that every harness does everything.
- The measure of the layer is what a person edits to take a harness on or to
  leave it, and not how alike the harnesses become.

## Decided and proposed

### Decided by the operator before this session

- **The principles stand, and the layer is built now, designed again from the
  need and much smaller** (2026-12-24 18:02Z). Reason: this is WeForge's
  sovereignty. Without the layer WeForge can be bound to one giant provider, or
  to a small number of them; with it, WeForge is freer to move. The other
  options put were to let the layer go for now and keep the aim, and to drop
  the aim.
- **Principles 1 to 3** (agreed 2026-12-08): one harness contract, with each
  harness behind its own adapter; each adapter native to its harness, with no
  common denominator; the harnesses parallel, with no special case in either
  direction. Reason: harness independence is a principle of WeForge's
  architecture.
- **Principle 4** (agreed with them): the adapter builds on Gas City's provider
  layer wherever the contract already lives there, and what belongs upstream
  goes upstream. No reason is recorded apart from that of the principles.
- **Principle 5** (2026-12-10): every harness reports, for every run, at least
  the model, the share of its meter spent, and how the work fared in review.
  Reason: to measure the value each subscription gives, so that capacity can be
  shifted among them where it pays.
- **Principle 6** (2026-12-10): a harness is not one vendor. Another company's
  models can run inside Claude Code or Codex. Bringing one in is not part of
  this change, and the contract leaves room for it. Reason: a later way to more
  capacity is to add economical subscriptions.
- **A review is by a model of another family than its author's**, and counts
  only where the run's own record shows the model that ran (2026-12-11).
  Reason: a mind of another family checks what one family made.
- **A user with no Gemini account sees nothing fail and nothing nag**
  (2026-11-28). No reason is recorded with it in the sources read.

### Decided for the operator by the liaison, open to their correction

- Making the three harnesses interchangeable meets half of the reason. The
  other half is what it costs to take on a harness or a provider outside the
  three, and to leave one (2026-12-24).
- Principle 5 is met in its least form (2026-12-24).
- "Now" means without waiting for a fourth harness, and not ahead of the
  private city's road, which the operator has put first (2026-12-24).
- What fell on 2026-12-23 stays fallen: the refusal where a line is written,
  publish's check of a review, and a harness named at a hand's start.

### Proposed by this design

1. The contract is ten items, each with a caller that exists today.
2. Each harness is one source file that answers those items. A harness may
   leave an item out, and the command that needed it says so by name.
3. A provider whose harness has no file still takes routed work through Gas City
   alone.
4. Two optional keys in the capacity table: `harness` and `allowance`.
5. The commands a person or session uses do not change. There is no
   `weforge-harness` program.
6. `policy look` reports a run on every harness that keeps a record, and
   writes one line on how a piece of work fared.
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
| 1 | The program's name | the version read, the launcher, `policy run` | moves | moves | `agy` |
| 2 | The start: arguments and environment for a model, an effort, and the research floor, fresh or resumed | the routes fragment, the launcher, `policy run` | moves | moves | new |
| 3 | The arguments a run may not carry, since they would change the model or effort | `policy run` | moves | moves | new |
| 4 | Whether a command line starts a session | the shell hook | moves | moves | new |
| 5 | The hook events of its agent tool, with the fields for kind, model, and effort | the admission hook | moves | moves | none |
| 6 | What a session ran, from the harness's own record | `policy look` | moves | moves | new |
| 7 | The meter readers it provides, by the names the table uses | the meter, the card | moves | moves | moves |
| 8 | Whether a run now would be paid for beyond the subscription | `policy room`, `policy run`, the hand command, the card | none | moves | none |
| 9 | Newer models than the table's | the `models-current` check | moves | moves | none |
| 10 | Its hand: the template, the arguments that name it, and whether a person can reach it away from the terminal | the hand command, the launcher | moves, reachable | moves | from the small form's hand |

"Moves" means that the code exists and changes place, not behavior. "None" means
that the harness offers nothing for the item or that nothing has needed it.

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
such as "kimi has no hand". Nothing checks ahead of time. The operator's design
of 2026-12-23 let that check fall, and a first failed start is seen at once and
costs minutes.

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

Three places follow from the key:

- `policy apply` and the policy check compare the harness the configuration
  gives an agent with the harness the table gives the model's provider, and no
  longer with the provider's name.
- A provider that the city's own file declares, on a harness whose start carries
  an environment or arguments, gets them from the fragment as a patch of that
  provider. Gas City merges a patch's environment into the provider's own. So
  the agents its sessions start are held to the provider's own research tier.
- Gas City tells a session its harness's family and not its provider. The same
  patch therefore gives the session the provider's name, and `policy run` gives
  it to what it starts. The admission hook reads that name first, and Gas City's
  where it is absent, as it is for every provider named as its harness.

A table without the keys reads as it did, with one exception: WeForge's own
table needs the line `allowance = "gemini"`. The program of today ignores a key
it does not know there, so the line goes in first and nothing has to be timed.

### What a move costs afterwards

This is the design's measure. Each row is everything a person edits.

| The move | What is edited |
| --- | --- |
| A kind of work, from one harness to another | One line of the table, as now |
| Another company's models inside a harness the pack knows | The provider in `city.toml`; in the table, its entry with `harness` and its models |
| A harness that Gas City knows and the pack does not, for routed work | The provider in `city.toml`; in the table, its entry and its models. No code |
| The same harness, for reviews, hands, meters, and records | One file in `src/harness/`, one line in the list, and only the items wanted; for a hand, its agent's directory and provider as the pack has them for Codex |
| Leaving a harness | Its lines in the table and `city.toml`. Later, its file, its line in the list, and its hand's directory |

A harness that Gas City does not know either needs Gas City's half first. That
is work upstream or in the pack's patch series, and this layer does not shorten
it.

Where a harness's start in Gas City has no effort option, or names the effort in
the model, the city declares an effort option that writes no flag, as the small
form does for Antigravity. That is configuration, and not a case in the pack.

### Leaving Claude

Three things put a session on Claude by name, and each becomes a question to the
contract:

- **A hand for a person** goes to the kind's provider where a person can reach
  its harness away from the terminal. Otherwise it goes to a provider of the
  table whose harness can be reached so, the launch provider first and then by
  name. Today that is always Claude, so nothing changes. Where the table has no
  such provider, the hand starts on the kind's own, and the command says that it
  can be reached only from a terminal.
- **An open hand whose charge comes to name a person** is refused, as now,
  only where the table has a harness that can be reached away from the terminal
  and the hand is not on it.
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
  at all. The quota reading, `models`, and the other subcommands pass.
- **The record** is the conversation's transcript, whose steps name their model.
  Turns are read from it as from the others'.

The skill's text on running a review through `agy` changes to match.

### What each run reports

The operator asked for three facts about each run. The pack holds most of them
already. The policy's file records what each run was asked to use, the meter's
file holds an hourly reading for each allowance, and `policy look` reads which
model ran. What is missing is Antigravity's record, the meter beside a run, and
how the work fared.

`policy look` gains two things:

- **It reports the meter.** For the session it looks at, it adds the weekly
  reading of the provider's allowance last taken before the session's first turn
  and first taken after its last. It gives the two readings and no share, since
  runs side by side draw on one meter. Where a reading is missing or the window
  reset between them, it says so.
- **It writes one line, when asked to**, with `--work <bead> --fared
  <first|again>`: the piece of work, the session, the provider, the model that
  ran, the two readings, and how the work fared. `first` means that the first
  review accepted the piece with nothing to change, and `again` means that it
  went back at least once. The line goes in the policy's own file, which keeps
  eight weeks.

Two steps write it, each at the moment a review's verdict is final and by the
session that holds it: the dispatched build's publish, for each session that
wrote the part, and a hand's own delivery. A line that cannot be written is
said, and stops nothing.

A session is looked at by its alias or its harness's key, as now. A run that left
no line of its start in the policy's file, such as a print run in Antigravity,
is looked at by its conversation's id with `--provider`. The look then reports
what ran and compares it with nothing. That one command replaces the skill's
separate way of reading a reviewer's model on each harness.

**Why this is the least form.** The aim is accepted work for each subscription,
weighed against its price. Counting the lines by provider gives the accepted
work and how much of it came back. The meter's file gives what the week took.
Nothing smaller holds how the work fared, since a build's returns are not on the
proposal it publishes. No pass gathers it, no session is charged with counting,
and no report ships with this change: the Mayor or the liaison reads the file
when they weigh the subscriptions.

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
| The pass, the record of what ran, and the line for each standing session | The line above, in a file that exists |
| A key for a model's family | See Non-goals |

## Tests

1. **What moves is unchanged.** The present tests of the policy, launcher,
   meter, card, models, routes, and hands pass as they are, except where one
   names a module that moved or a table that needs `allowance`.
2. **A provider inside a known harness.** With a table and configuration that
   hold a made-up provider on Claude Code: `policy apply` writes its routes and
   its patch, `policy run` starts `claude` on that provider's model, and an agent
   its session starts is admitted at that provider's research tier. The same
   with one on Codex, for the first two.
3. **A harness with no file.** Its routes are written and applied. `policy run`,
   the hand command, and the look each name what it lacks. The card, the meter,
   and the doctor's checks say nothing of it beyond what they say today of a
   provider with no reader.
4. **A city without Claude.** A hand for a person starts on the kind's provider,
   and the command says how it can be reached.
5. **Antigravity.** The start holds no effort beside a model that carries one;
   the refused arguments are refused; the hook passes `agy models` and the quota
   reading and refuses a prompt; the look reads the models from the transcript
   fixture the repository already has.
6. **The line.** `look` with `--work` writes the facts it printed; without it,
   it writes nothing; two readings on either side of a reset give none.
7. **Names stay in their files.** One test walks `src/` outside `src/harness/`
   and fails on a harness's name, as the list of harnesses gives it, in a quoted
   string of code that runs. Two places are named in the test with their
   reasons: the city move and the packet's selector (Non-goals). It reads the
   list, so a new harness is covered on the day it is added. It is worth its
   keep because names came to stand in fifteen files with nobody meaning them to,
   and a new one breaks nothing until someone tries to move.

No test may freeze the list of items, the wording of a refusal, or the text of
the skill.

After delivery, one live proof: a small real review is run by `policy run review`
on each of the three harnesses in turn, and `policy look` reads back the model
each used. Each waits for its subscription to have room. The proofs of a build
and a hand on Antigravity are the small form's, and are not repeated.

## The records

- **An ADR in weforge-method**: the pack's half of the harness contract is one
  file for each harness behind a list of items its own commands use, with no
  program; a provider names its harness and its allowance; a harness without a
  file takes routed work through Gas City alone. It amends
  [ADR 0052](../../adr/0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-and-refused-at-the-harness-s-doors.md),
  which says that a third harness has no door. Its number is taken when it is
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

The first order is less work. It is open now, since those tasks wait for the wake
and the layer does not.

**The parts and tasks that waited for this design**, by the numbers of the plan
of 2026-12-11:

| | With this design |
| --- | --- |
| Part 2, the commons record | Merged already as ADR 0050; amended by part 3 here |
| Part 4, `prove`: tasks 4.1, 4.2, and 4.3, and its delivery | Done without, and closes |
| Task 7.1, the two meters moved | Needed; planned again in part 2 here |
| Task 7.2, `ran` for Claude Code and Codex | Closes; the readers that exist move with part 2 |
| Task 7.3, `run` and `channels` | Closes; `policy run` exists, and `channels` is done without |
| Task 7.4, the policy's doors and the launcher's forms | Needed; planned again in part 2 here |
| Task 7.5, the Codex hand and a hand's default harness | Closes; the Codex hand is shipped, and the default fell on 2026-12-23 |
| Task 7.6, the dispatch test and the documents | Needed; planned again in part 2 here |
| Part 7's delivery | Needed, as part 4 here |
| Part 8, the doctor check: task 8.1 and its delivery | Done without, and closes |
| Part 9, the record of what ran: tasks 9.1, 9.2, and 9.3, and its delivery | Closes; the look's line meets principle 5, and publish's check stays fallen |
| Task 10.3, Claude Code's and Codex's probes | Done without, and closes |
| The finding on weforge-internal's sign-in watch | Stops waiting. No `login` comes. If Antigravity's sign-in is to be watched, that watch gains a case of its own, as it has for the other two |

Nothing of the first form's code is kept. Its transcript fixtures are already on
`main`.

## Completion

- A harness's name decides nothing in the pack outside its own file, except in
  the two places the test names.
- The tests above pass, and the present ones pass as test 1 says.
- The five rows of "What a move costs afterwards" are true of the delivered
  pack, and the harnesses skill gives them to whoever takes a harness on.
- `policy look` has read back the model of one real review on each of the three
  harnesses.
- One dispatched build and one hand's delivery have each written how their work
  fared.
- The new source outside moved code is within 450 lines and the new tests within
  400. Beyond either, the part goes back to its design, since the operator's
  condition was that this be much smaller.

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
5. **How work fared is one word for each session that wrote a piece**, `first`
   or `again`. A count of rounds says more and would have to be kept through
   every round.
6. **The meter is given as two readings and no share.** The operator asked for
   the share of the meter a run spent. With runs side by side a share for each
   cannot be read from any harness's meter, and dividing the points would give a
   figure nobody measured. The week's points against the week's accepted pieces
   answer the reason they gave.
7. **The reviewing runs write no line.** The aim is accepted work, and what
   reviews take is in the week's points.
8. **The ceiling of 450 and 400 lines** is the designer's reading of "much
   smaller". The gate's estimate for the first part of the first design alone was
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

- **Item 6 of Answered from silence is the nearest to your own words.** You
  asked on 2026-12-10 for the share of its meter that each run spent. This gives
  the meter before and after each run and the week's total, and not a share.
- Nothing is waiting on you.

## Unverified repository claims (for the plan)

- How the publish step finds the sessions that wrote a part's tasks, and their
  harness's keys.
- Where the conversation id of an interactive Antigravity session can be read.
  The small form's trial settles it. Until it does, the look at such a session
  needs the id given by hand.
- That no agent-tool hook exists in Antigravity 1.5.20. The pack's ADR 0052 says
  that a third harness has none, and it was not tried again.
- That the estimates of lines hold. They were made by reading the code that
  moves, and not by writing it.

## Mid-session asks

None

## Left to the plan

- The interface's types, and whether an item is a function or a value.
- The name of the variable that carries a provider's name to its sessions.
- How the tasks are cut, and where the moves are separated from the changes so
  that a reviewer can see each alone.
- The wording in the publish step and the delivery skill.
- The form in which commons ADR 0050 is amended, by that repository's own rules.
