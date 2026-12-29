# The model programs, built again from the need

Slug: model-programs

This replaces `weforge-policy`, `weforge-capacity` and `weforge-launch`: about
13,300 lines of Rust, 16,300 of tests and 870 of help. By the operator's
decision of 2026-12-27 the new thing takes its size from the need, so it was
designed and first reviewed before any of those was opened.
[The review](2026-12-27-model-programs-design-review.md) stands beside it with
its answers. The present programs were then read for what the need had left
unsaid, and [what they taught](#what-the-present-programs-taught) is named
below.

## What it is for

The city spends the operator's subscriptions fully and on the right work, with
little of anyone's attention. The Mayor looks at the accounts about 25 times a
day and decides from what is shown what starts next, and on which model. The
program gives the facts and holds a few lines that must never be crossed. The
Mayor judges.

## The design in short

**One table says which model does which work.** It is a short file of our own,
`models.toml`, in the city's repository.

**One program, `weforge-models`, does four things.** It shows what is left on
each account. It writes the table into Gas City's configuration, one line for
each role. It moves a kind of work for some days, with a reason. It starts a run
from a shell on the right model.

**Nothing stands between Gas City and a session's start.** Gas City builds each
start command from the lines written for it. If the program breaks, or the table
does, sessions go on starting from the last good lines.

| Part | Lines, about |
| --- | --- |
| The table, in the city | 75 of TOML |
| The program | 1,500 of Rust |
| Its tests | 480 |
| Hand templates, the order and one settings file, in the pack | 50 |

## The table

It is the operator's. In part:

```toml
effort = "high"                       # for every model that takes one

[models.claude]                       # a new model is one changed line here
premium      = "claude-opus-5-6"
heavyweight  = "claude-opus-5-6"
middleweight = "claude-sonnet-5-6"
lightweight  = "claude-haiku-5-5"
[models.codex]
heavyweight  = "gpt-6.2-sol"

[start]                               # an agent that no kind lists
tier = "heavyweight"
on = "claude"
effort = { codex = "medium" }         # Codex's own agent, as today

[kinds.plan]
tier = "heavyweight"
on = "codex"
why = "Planning works through implementation and verification before a build starts."

[kinds.implement]
tier = "middleweight"
on = "claude"
roles = ["superpowers.implementer", "gc.implementation-worker"]
why = "…"
```

- The tiers are fixed in the program, lightest first: `lightweight`,
  `middleweight`, `heavyweight`, `premium`.
- A kind without `on` runs on its session's own harness, or, started from a
  shell, on the account with the most left. Research is the one such kind.
- Which model does which work is copied unchanged from today's table, with the
  comments that say why.
- A Gemini model's name carries its effort, so none is written beside it.

### How it reaches Gas City

`weforge-models refresh` writes `.gc/weforge-models/in-force.toml`, which
`city.toml` includes. The file holds the table, the moves of the day and the
holds together:

```toml
[providers.claude]
base = "builtin:claude"
option_defaults = { model = "claude-opus-5-6", effort = "high" }

[patches]
agent = [
  { rig = "*", name = "superpowers.implementer", provider = "claude", option_defaults = { model = "claude-sonnet-5-6", effort = "high" } },
]
```

1. It takes a lock, so that two never write at once, and reads the table, the
   moves and the last readings. A table it cannot read whole, or that breaks a
   rule below, is refused, and the file stays as it was.
2. It asks Gas City for the agents, in a shadow of the city: a temporary
   directory of links beside the city's, whose `city.toml` includes the provider
   lines alone. So a city that does not load can still be mended. It has a `.gc`
   of its own, for what Gas City writes, and the next run removes what a killed
   one left.
3. It works out each agent's model and whether it is held, and writes one line
   for a role that is alike in every rig, or a line for each rig where they
   differ. An agent that no kind lists, and each harness's own agent, gets a line
   from `[start]`.
4. It loads the result in the same shadow and compares what Gas City resolves for
   each agent with what was written. Only then does it replace the file, by a
   rename.
5. It asks Gas City for a soft reload, which accepts the change in every open
   session, and asks again until one is answered or its time is out. The next
   refresh then asks once more. No session restarts because the table changed.

The control dispatcher runs no model and gets no line. A role that the table
names and no pack has is printed by the look.

Two small gaps stay open. Where someone edits a watched file of the city in the
seconds between the rename and the answer, Gas City reloads by itself, and an
idle session may restart. And a sleeping session that Gas City starts on demand
is passed over by the soft reload; the city has none.

An order runs the refresh every ten minutes, and `for-now` runs it at once. The
pack's pin runs it before a move with `--next <scratch city>`, which leaves out
every role the new pack no longer has, since a line for a missing agent stops the
whole city from loading. It runs it again right after the move, or after a move
that failed. A role that only the new pack has starts as `[start]` says for the
seconds between. A change to the table passes `refresh --check` before it merges,
which writes nothing.

## What the Mayor sees

`gc weforge-method models`, with no arguments. The figures here are invented:

```text
23:41Z             left   until                  last 3 h   a run there
Claude   week       62%   Thu 14:00Z, in 3 d       −4       free
         5 hours    80%   01:00Z, in 1 h
Codex    week        0%   Tue 00:00Z, in 1 d        0       WOULD BE PAID   held: 9 roles
Gemini   NO READING NOW: is not signed in
         week       71%   Fri 09:00Z, in 4 d       −1       read 2 h 31 min ago

for now  plan → claude until 2 Jan, since 27 Dec: Codex has no room
machine  load 9 of 24 cores · 61 GiB of 128 free · a Nix build is running
Next …   (the work that can start, the stages and what runs, as today)
```

- **It reads at the moment it is asked.** An old figure appears only where the
  live reading failed, with its age and the failure's kind.
- **A window whose renewal has passed shows no figure,** only that it renewed
  and has not been read since. That mistake held reviews back for a night.
- **"A run there"** is `free`, `stops` where the account is used up and its
  credit is off, `WOULD BE PAID` where it is on, and `used up, credit not known`
  where the account does not say. Codex says when ordinary use has ended, and
  the city takes that as paid, as it does today. What Claude and Gemini say of
  their credit is found out in part 1.
- **"Last 3 h" is a difference of two readings.** There is no forecast, no pace
  and no word made from one.
- **Each window an account reports is a line.** No window is configured.
- **It needs neither the table nor Gas City** to print the accounts.
- `--json` gives the same, with each account's `room` and `read_at`. An account
  that could not be read has no `room`. A reader outside the city, as
  `one-watcher`, reads this or the newest line of the readings file, which has
  the same form.

*Room* means one thing throughout: the least that is left over an account's
live windows that limit the run in question, above its floor. A window that the
account itself scopes to a model is shown with that model's name and counts for
a run on that model alone. agy's second group, for models the city does not run
there, is not read. An account not read within the hour has no known room.

Each reading is a line of `.gc/weforge-models/readings.jsonl`, kept for eight
weeks. The part of the page from `Next` down, with the rule for ready work, is
kept as it stands and moves out of `src/capacity/` unchanged.

## Another model or account, without changing the table

| The Mayor wants | The command |
| --- | --- |
| One hand elsewhere | `gc weforge-method hand <rig> <slug> --on claude --reason "…"`, or `--tier up`, or both |
| A kind elsewhere for some days | `gc weforge-method models for-now plan --on claude --until 2027-01-02 --reason "…"` |
| One build elsewhere | the same with `--rig <rig>`, since a rig runs one build at a time |
| To end it early | `gc weforge-method models for-now plan --end` |

- `--on` names the account, `--tier up` or `down` moves one tier, and `--reason`
  is required with either, everywhere. A move is always counted from the table,
  so two of them never add up. One tier from its table is the bound of every
  kind.
- **One hand.** The hand command takes the kind from the bead's phase, or from
  `--kind`. It creates the session through Gas City's API from the hand template
  of the harness, with the model, the effort and the session's name as options.
  Gas City refuses an option it does not know, keeps the rest, and uses them at
  every restart. The choice and its reason go on the charge bead as a comment.
- **A hand with a person runs on Claude,** whatever its kind's account, because
  only Claude Code can be reached from the operator's phone. A hand that works
  alone, by its charge, takes its kind's account. Where a charge comes to need a
  person while its hand is on another harness, the command says to close that hand
  and start it again.
- **A kind for some days** is an entry in `.gc/weforge-models/for-now.toml`. The
  first refresh after its date takes it out.
- A move onto an account that is held is refused.

A single piece of pool work that is no hand has no command of its own. It is
moved with its rig.

## What must never go wrong, and what holds it

| Must hold | What holds it |
| --- | --- |
| No paid run without the operator's yes | The credit switch at the account. Behind it, [the hold](#the-hold). |
| Running sessions stay up, and starts go on, whatever is wrong with a table or a reading | A bad table is refused and the last good lines stand. A failed reading changes no hold. |
| A session runs on the model it says | Its start command is made from its line. A shell's run is compared with the harness's own record. |
| A run outside what its kind takes is refused at the start | `hand` and `run` take a kind and at most one tier. Gas City takes the model from the line alone. |
| Another maker reviews | [Two makers](#two-makers). |
| An old or missing reading says so | The look. |
| Claude has something left for the liaison and the Mayor | The hold's floor. |

### The hold

When a reading shows an account used up, the refresh writes `suspended = true`
on the line of every pool agent that would run there, in the rigs where it would,
those that no kind lists among them. It leaves it out again when a reading shows
room or the account's renewal has passed. Gas City keeps the work queued, and a
session at work goes on. `hand`, `run` and `for-now` read the account themselves,
refuse one that is used up, and name those with room.

- **Never held:** the Mayor and the liaison, and every hand. A hand that waits
  would be ended by it.
- **The floor.** On the account the Mayor and the liaison run on, the hold begins
  at 5% of any window instead of nothing, and at nothing in the last twelve hours
  of the week. The 5% is a constant in the program.
- The Mayor is mailed once when a hold begins and once when it ends.

**Left open,** since closing it costs more than it saves: up to ten minutes
between readings; a session already at work when its account runs out; a hand
that wakes, or a session someone starts by hand; the Mayor and the liaison
themselves; and an account that runs out while it cannot be read. Where the
account's credit is switched off, none of these costs money. So the switch is the
guard, and the hold keeps work from piling up behind it.

This is the form in which the mend for a used-up account, which goes ahead by
itself, is carried on.

### Two makers

- The refresh refuses a table or a move by which `implement` and `review` have
  one maker in any rig.
- While a build runs in a rig, `for-now` refuses a move, or its `--end`, that
  would give the review to the maker that has been implementing there: the code
  already written is that maker's.
- `run review` and `run critique` need `--not-by <maker>`, never pick that maker,
  and refuse when no other has room.

**Left open:** a change that a hand wrote, where whoever asks for its review names
its maker; and a move of both kinds at once whose date passes in the middle of a
build.

### The agents a session starts

Each harness's own settings bind them, and the refresh writes those from the
same table:

- **Claude Code.** The kinds are passed as its agent definitions (`--agents`),
  each with its model and effort, and an agent of no kind runs at the research
  tier (`CLAUDE_CODE_SUBAGENT_MODEL` and `CLAUDE_CODE_SUBAGENT_EFFORT`). A
  definition of someone else's that says only `opus`, `sonnet` or `haiku` gets
  the table's model of that name (`ANTHROPIC_DEFAULT_OPUS_MODEL` and its two
  fellows). Three
  deny rules in the pack's Claude settings refuse a call that names a model by
  itself, `Agent(model:*)`, and the two built-in agents that ignore that
  variable, `Agent(Explore)` and `Agent(Plan)`. A fork runs on its session's own
  model.
- **Codex.** `agents.default_subagent_model` and
  `agents.default_subagent_reasoning_effort` give the research tier, and
  `features.multi_agent_v2.expose_spawn_agent_model_overrides = false` takes the choice of a model away.
- **Antigravity.** An agent runs on its session's own model. That is how agy
  works by default, and nothing is written.

The faster tier and the second, advising model stay switched off as today, in the
same provider lines: `CLAUDE_CODE_DISABLE_FAST_MODE`,
`CLAUDE_CODE_DISABLE_ADVISOR_TOOL` and Codex's `features.fast_mode = false`.

### A run started from a shell

`gc weforge-method models run <kind> [--on …] [--tier …] [--reason …] [--not-by <maker>] -- <arguments>`
starts the harness in its print mode on the kind's model. When the run has ended
it reads the model in the harness's own record, prints it with the reason of a
move, and fails where that is another model or there is no record. The reason is
kept nowhere else. That is the proof a review needs, in one
place, for all three harnesses. It comes after the run: nothing can show earlier
which model answered.

With `--not-by` it takes the kind's own account where that is another maker with
room, and otherwise the account with the most room at that tier.

A print run started directly through a session's shell tool is refused. Claude
Code uses Bash deny rules. Codex and Antigravity use their pre-tool hooks to
recognize the print commands and point to `models run`. The guards guide the
city's sessions on the paths their harnesses expose. A person's shell can start
a harness directly, and such a run carries no proof for a review.

## Where the city knows a harness

In one place: `src/harness/`, one file for each, with these items.

| Item | Claude Code | Codex | Antigravity |
| --- | --- | --- | --- |
| Read the meter | its usage address, with its own sign-in | `account/rateLimits/read` of its app-server | `agy -p /usage` |
| Would a run be paid | part 1 finds out | the same answer, once ordinary use has ended | part 1 finds out |
| List the models | its models address | `model/list` of its app-server | `agy models` |
| Its provider lines | agents, options, switches | the same | none |
| The arguments of a print run, and the model its record shows | yes | yes | yes |
| Its hand template, and whether a phone reaches it | yes, yes | yes, no | yes, no |

None of these runs an agent or spends an allowance. A failure is one of a few
fixed kinds and never carries the harness's own words, which could hold a
credential.

A new harness is one file, one entry in the list, its models in the table, and a
hand template if hands are to work on it. This is the layer that
`harness-adapter`'s part 11 was to make by moving the old code, so that part has
nothing left to move. What its later parts need of a harness, such as agy's
command name or the wake's channel, is one more item here.

## One more mail

The refresh mails the Mayor once when an account offers a model it did not offer
before. It compares today's list with the last and judges nothing. With the two
mails of the hold, this is all the program sends. `one-watcher` tells when the
order keeps failing, as for any order.

## What the present programs taught

**Taken,** each for the need it serves:

| What | Need |
| --- | --- |
| Gas City makes an agent of every provider, at the city and in each rig | Smallness. The first draft made each model and kind a provider. Tried with the city's own roles, that gave 365 agents for 213 and made each `gc` call almost half dearer. Hence a table of our own. |
| The file lies under `.gc`, which Gas City does not watch, and is loaded by a soft reload | Sessions stay up when the table changes |
| A line for an agent that is gone stops the city from loading | Sessions start whatever is wrong. Hence the shadow, and `--next` before a pack moves. |
| A hand with a person runs on Claude | The operator reaches it |
| A hand's kind comes from its bead's phase | Every session starts on what the table says |
| A build keeps its makers while it runs | Another maker reviews |
| Codex says itself when ordinary use has ended | No paid run |
| A provider that `city.toml` also declares silently loses its model | Every session starts on what the table says. Hence the comparison in the shadow. |
| How each meter is asked; agy with its sign-in kept in its file and its log sent nowhere | A true reading that leaves the operator's own sign-in alone |
| The lines on the machine, on what runs and on the stages | The Mayor decides what starts next, and the briefing gives them |

**Left behind,** with the need it does not serve or what holds it instead:

- The proofs of a model on a kind, `route prove` and its fellows: ended by the
  operator. A model's quality shows in real builds.
- `policy look`, its log of every start and agent, and the hooks that write it:
  the report of what ran has ended, and a review proves itself.
- The hook that decides each agent call and shell command: each harness's own
  settings do it.
- `policy moves` and the marks on beads: nobody decided by the statistics.
- `policy move`, for the Mayor's next agent alone, and `policy resolve`: a session
  that needs one agent a tier higher uses `run` with `--tier`, and the look shows
  the table.
- `route assign`'s choice of an account for each build: the Mayor makes it from
  the look.
- The launcher in front of each hand and its record of hands: Gas City keeps a
  session's options.
- Forecasts, words made from them, `brainstorm_cost`, and one meter declared
  within another: decisions made by them were poor, and each window is a line.
- `stale_hours`, the doctor's two checks and the hand edit of the file: the
  refresh is the one writer and runs again within ten minutes.
- Who may move what: the reason is on record, and the look shows every move that
  stands.
- The paid Gemini API's line and its mail: no kind runs there. Its own gate
  refuses, and `weforge-gemini status` prints its figures. The caller who meets
  the refusal tells the Mayor, by one changed sentence in that harness's text.

## Size, and why each part is there

| Part | Lines | Why |
| --- | --- | --- |
| `harness/` claude, codex, antigravity | 270 | Three accounts answer in three ways |
| `table.rs` | 220 | Read, refuse, resolve a kind, one tier up or down |
| `in_force.rs` | 590 | The lines, the shadow, the comparison, the soft reload |
| `for_now.rs` | 75 | A kind for some days, one build, two makers |
| `hold.rs` | 45 | Who is held, the floor, the end |
| `readings.rs` | 70 | What is left, how old, the last three hours, room |
| `look.rs` | 115 | What the Mayor reads 25 times a day, the machine among it |
| `run.rs` | 70 | A run from a shell on the right model, proved |
| `main.rs` | 70 | Arguments and the three mails |
| **Program** | **1,500** | |

`table.rs` and `in_force.rs` are as built, the other rows estimates still: no
draft had tried these two, and refusing a wrong result takes a shadow of the
city, Gas City's verdict and a check of every agent.

The rule for ready work, the reading of the stores that the wake and other
programs share, and the page below `Next` are about 1,000 lines that stay and are
not counted. The hand command loses more than it gains.

The tests, about 480 lines: each account's recorded answer, a failed one and a
renewed one; what the look prints for each; a bad table that changes nothing; a
role that is gone; a move by account, by tier and past the last tier; an ended
date; a hold begun, lifted, kept through a failed reading, never on a hand, and not on a
rig that is moved elsewhere;
the floor and its last twelve hours; two makers, with and without a build
running; and a run whose record shows another model, or none.

## The change-over

The old programs read `capacity.toml` and write their own file. The new one reads
`models.toml` and writes its own. **Which of the two wrote the file in force is
the one switch,** and its first line says it.

1. **The new comes beside the old.** The pack gains the program. The hand command
   and the pack's pin each ask who wrote the file in force, and act as today while
   it is the old. `models.toml` lands in the city. The Mayor may use the new look
   at once, and no order runs yet.
2. **The table is proved on paper.** `refresh --check --against` the city's
   present configuration prints each agent whose harness, model or effort would
   change. Each difference is explained or mended.
3. **The include moves, with nothing in it changed.** First a soft reload takes in
   whatever change is still waiting. Then the present file is copied to the new
   place and `city.toml` names that place. Gas City reloads by itself, finds every
   agent the same to the letter, and disturbs no session.
4. **`refresh` writes the file.** The soft reload accepts the new lines in every
   open session. New sessions start on them. The old hourly order is switched
   off and the new one on. Steps 3 and 4 are one sitting, with no move and no
   change of the pack between them.
5. **The texts and the deny rules follow** in the pack's next version, once a
   session of each harness has started as the table says. The old hook goes in
   that same version and not before: it guards Claude's agent calls and shell
   commands until then, by the old table, which says the same.
6. **The old goes** when all this is seen: one session of each kind the pool runs
   and one hand on each harness, each on its model by the harness's own record;
   one kind, one build and one hand moved and moved back; a hold begun and lifted
   in a scratch city; the last hand of the old templates closed; and three days
   of the Mayor's work from the new look.

**The way back,** until step 6, is three small acts. Copy the old program's file
over the file in force and ask for a soft reload: the city now runs as before.
Then point the `include` at the old place again, where the same text stands, so
that the old program's next write is read. Switch the two orders back. After step
5 the pack's version goes back as well. A change to the table in those days is
made in both files.

Hands that are open when this happens keep their old template, launcher and
record until they close. New hands use new templates, `hand-on-claude`,
`hand-on-codex` and `hand-on-antigravity`, so no open hand ever sees its template
change.

## How the building is cut

1. **The look.** The harness files, the readings and the page. It is of use on
   its first day and changes nothing.
2. **The table and its lines.** `table.rs`, `in_force.rs` and `--check`, with the
   paper proof.
3. **Moves and the hold,** with the order and the mails, tried in a scratch city.
4. **Starts.** `run`, the hand command with its templates, and the agents a
   session starts.
5. **The change-over,** steps 1 to 5, with the texts.
6. **The removal** of the old programs, their tests, help, orders, checks and
   records, with one ADR in their place.

Parts 1 and 2 can be built side by side. 3 and 4 follow 2, and 4 needs 1 as well.

## What was tried and what was only read

**Tried** with the installed Gas City 1.5.1 on a private copy of the city's
configuration, where nothing can start. The table was rendered by a script of 40
lines. All 213 agents loaded, none was added, and each resolved to today's
harness, model and effort but for three groups. The control dispatchers get
nothing, as decided. Antigravity's own agent needs its role in the table. One rig
has a review moved to another account today, which would be a move of that rig.
Also tried: a hold on every rig also stops a rig that was moved elsewhere, hence the
lines by rig; a line for a missing agent stops the load; the shadow of links loads
and lists the agents; `suspended` on a role's line holds it in every rig; the
agent definitions pass through the provider's arguments.

**Read** in Gas City's source or a harness's own documentation, and to be tried
in the part that builds on it: a soft reload accepts the change in open sessions;
an unchanged configuration under a new include disturbs none; a session's options
are refused when unknown, kept, and used at a restart; the deny rules; Codex's
two settings; and the credit switch in Claude's and Gemini's answers. One gap is
known: when Gas City's own list of options changes, a session restarted after it
starts without the option it no longer knows, with only a warning in the log.

---

## Answers for the Mayor

What follows is not for whoever builds this.

### The Gazette

The design serves it in part. The Gazette is WeForge's publication. It runs in
its own guest, with roles of its own bound to models inside its program, and two
of them, the desk and the readers' editor, have to stay of two makers. What it
lacks when an account is used up is the answer to which of the others has room.
`weforge-models --json` gives that, and needs neither a table nor a city.

The Gazette would name a second binding for each role and ask before a shift. That
is a small change in its own repository. Where only one maker has room it does
what it does today. Giving up two makers for good is the operator's.

### Questions for the operator

Neither holds up the building.

**1. A kind for work of judgement.** Of 37 recorded moves, 14 to 16 are work that
`implement` does not fit: judging what can go, finding the cause of a fault,
prose in an accepted voice, one change across several repositories. The other
moves came from an account without room, or were the same hands started again,
and this design answers both.

| Option | Gains | Costs |
| --- | --- | --- |
| **Add `judgement`, heavyweight, on Claude** (recommended) | The default fits the work, and no reason is written for the ordinary case | One more kind to choose between |
| Keep a move for each case | No change to the table | The same reason written again each week |
| Raise `implement` a tier | No choice to make | Every build runs on the costlier model |

It is four lines in the table and no code.

**2. The facts of a run, from the decision of 2026-12-10.** I found nobody who
asks for them today. They cost no code: Gas City records each session's model and
tokens (`gc costs`), and the readings file shows the meter before and after. One
gap: the sample I read shows no run on Gemini, so there only a review's own proof
has the model. The decision can stand as it is. It would need code only if
somebody wants Gemini's runs in the same place.

### What is left of declared-wiring

Its points 3, 4 and 5 are met: there are no proofs, no standing set and no
"unproven", and a model's quality shows in real builds.

Points 1 and 2 remain, the wiring and the permissions declared as data and tested
at each pack change. They touch none of these programs. Their first reason, that
a changed comment left every pair unproven, is gone. What is left is that a build
may park where a model reads a prompt's wiring differently. I have not counted
how often that happened. I recommend that the Mayor looks for such a park on
record and, finding none, proposes to the operator that the change ends.
