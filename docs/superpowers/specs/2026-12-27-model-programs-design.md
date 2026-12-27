# The model programs, built again from the need

Slug: model-programs

This replaces `weforge-policy`, `weforge-capacity` and `weforge-launch`. It was
written without opening them, their tests, their help or their specs, by the
operator's decision of 2026-12-27: the new thing takes its size from the need.

## What it is for

The city spends the operator's subscriptions fully and on the right work, with
little of anyone's attention. The Mayor looks at the accounts about 25 times a
day and decides from what is shown what starts next, and on which model. The
program gives the facts and holds a few lines that must never be crossed. The
Mayor judges.

## The design in short

**The table is Gas City's own configuration.** Gas City lets one provider
inherit from another and carry a model, so the table needs no program to turn
it into routes. A model on a harness is a provider, a kind of work is a
provider that points at one of those, and a role is one line that names its
kind.

**One small program, `weforge-models`,** does what Gas City does not: it reads
what is left on each account, moves a kind for a while, starts a run from a
shell on the right model, and holds an account that is used up.

| Part | Lines, about |
| --- | --- |
| The table, `models.toml`, in the city | 95 of TOML |
| The program | 640 of Rust |
| Its tests | 330 |
| Static settings and agent definitions in the pack | 60 |

## The table

`models.toml` stands in the city's repository beside `city.toml`, which
includes it. It is the operator's. It has three sections, shown here in part:

```toml
# 1. Models. A new model is one changed line here.
[providers.heavyweight-claude]
base = "provider:claude"
option_defaults = { model = "claude-opus-5-6", effort = "high" }
[providers.premium-claude]            # the same model, until the operator says otherwise
base = "provider:heavyweight-claude"
[providers.heavyweight-codex]
base = "provider:codex"
option_defaults = { model = "gpt-6.2-sol", effort = "high" }

# 2. Kinds of work, each with its reason.
# Planning works through implementation and verification before a build starts.
[providers.plan]
base = "provider:heavyweight-codex"

# 3. Roles. A role that runs no model has no line.
[patches]
agent = [
  { rig = "*", name = "superpowers.implementer", provider = "implement" },
  { rig = "*", name = "superpowers.code-reviewer", provider = "review" },
]
```

A provider named `<tier>-<harness>` is a model. A provider whose base is one of
those, and which is not itself one, is a kind. That naming is all the program
needs to know of the table, and it reads it through `gc config show`, so it
never interprets the configuration by itself.

- **Ids are written in full.** Gas City 1.5.1 still turns its own short name
  `opus` into an older model.
- **Every session starts on what the table says,** because Gas City builds the
  start command from it. Nothing stands between the table and the start.
- **Only agents that run a model are named.** The control dispatcher gets no
  line, so Gas City goes on keeping it alive during a build.
- **Which model does which work is copied from today's `capacity.toml`,**
  unchanged.

A table that does not parse leaves the running controller on its old
configuration, but every `gc` command that loads the city then fails, as with
any error in `city.toml` today. So a change to the table passes `gc lint .` and
`weforge-models check` before it merges.

## What the Mayor sees

`gc weforge-method models`, with no arguments. The figures here are invented:

```text
23:41Z             left   until                  last 3 h   a run there
Claude   week       62%   Thu 14:00Z, in 3 d       −4       free
         5 hours    80%   01:00Z, in 1 h
Codex    week        0%   Tue 00:00Z, in 1 d        0       WOULD BE PAID   held: plan, deploy
Gemini   NO READING NOW: agy is not signed in
         week       71%   Fri 09:00Z, in 4 d       −1       read 2 h 31 min ago

for now  plan → heavyweight-claude until 2 Jan, since 27 Dec: Codex has no room
ready    (the list of ready work, as it is today)
```

- **It reads at the moment it is asked.** An old figure appears only where the
  live reading failed, with its age and the failure's own words.
- **A window whose renewal has passed shows no figure,** only that it renewed
  and has not been read since. That mistake held reviews back for a night.
- **"A run there" has three values:** `free`; `stops`, where the account is used
  up and no credit is switched on; and `WOULD BE PAID`, where it is used up and
  credit is.
- **"Last 3 h" is a difference of two readings,** not a forecast. There is no
  pace, no projection and no word made from one.
- **Each window the account reports is a line.** No window is configured.

Each reading is appended to one file, `.gc/weforge-models/readings.jsonl`. An
order runs the same command every ten minutes, so that file has no gaps and the
hold below is never older than that.

The ready list was rebuilt lately and is not touched. The command prints it
under the accounts.

## Another model or account, without changing the table

| The Mayor wants | The command |
| --- | --- |
| One hand elsewhere | `gc weforge-method hand <rig> <slug> --on claude --reason "…"`, or `--tier up`, or both |
| A kind elsewhere for some days | `gc weforge-method models for-now plan --on claude --until 2027-01-02 --reason "…"` |
| One build elsewhere | the same with `--rig <rig>`, since a rig runs one build at a time |
| To end it early | `gc weforge-method models for-now plan --end` |

- `--on` names the account and `--tier up` or `down` moves one tier. There is no
  way to name two tiers, and `--reason` is required. Naming only the account is
  no longer dressed as a stronger model.
- **One hand.** The hand command finds the model, and creates the session
  through Gas City's API with the model as an option of that session. Gas City
  keeps the option and uses it at each restart, so a restarted hand needs no new
  move. The choice and its reason are written on the charge bead, and a hand
  made again for that bead takes them from there.
- **A kind for some days.** The command writes a second included file,
  `models-for-now.toml`, which moves the kind's provider, or that rig's roles.
  Gas City loads the candidate before it replaces the file, so a bad one is
  refused and nothing changes. When the date has passed, the next reading takes
  the entry out.
- That file is in the city's Git, empty, and is changed only in the running
  checkout. It has to exist: a missing included file stops the city from
  loading. Restoring the checkout therefore falls back to the table.

## What must never go wrong, and what holds it

| Must hold | What holds it |
| --- | --- |
| No paid run without the operator's yes | The hold, below. The switch at the account itself is the stronger guard, and the look shows when it is on. |
| Sessions start and stay up whatever is wrong with a table or a reading | No program runs between Gas City and a start. A failed reading holds nothing. |
| A session runs on the model it says, or does not start | The table is the start command. A run from a shell is compared with the harness's own record. |
| Another maker reviews | `for-now` and `check` refuse a table in which `implement` and `review` have one maker, for each rig. `run --not-by <maker>` never picks that maker. |
| An old or missing reading says so | The look, above. |
| Claude has something left for the liaison and the Mayor | The hold, with a floor, below. |

### The hold

When a reading shows an account used up, the program suspends in
`models-for-now.toml` every agent whose model draws on it, and lifts that when a
reading shows room. It touches only its own entries, so it never lifts a
suspension that a person set. Gas City keeps the work queued, and a session
already at work goes on. The hand command and `run` refuse a held account and
name the ones with room.

- The standing sessions, the Mayor and the liaison, are never suspended.
- On the account they run on, the hold begins at 5% of the week instead of
  nothing, and at nothing in the last twelve hours before it renews. The 5% is
  the Mayor's to set.
- The Mayor is mailed once when a hold begins and once when it ends.
- **What stays open:** up to ten minutes, and a session already running when its
  account runs out. Closing that would mean stopping sessions at work. Where the
  account has its credit switched off, neither can cost money.

This is the form in which the mend for a used-up account (`wm-4wx5y5`) carries
on. That mend goes ahead by itself and is removed with the old programs.

### The agents a session starts

They are bound by each harness's own settings, which the pack ships:

- **Claude Code.** A definition for each kind names its model by family. An
  agent with no kind runs at the research tier, by one environment variable. A
  deny rule refuses an agent call that names a model by itself, and the two
  built-in agents that ignore that variable. `check` compares each definition
  with the table.
- **Codex.** The setting that hides the choice of a model from the agent tool,
  so an agent runs on its session's own model.
- **Antigravity.** An agent runs on its session's own model by default.

A family name in a definition means Claude Code's newest model of that family.
Between a new release and the city's taking it, an agent could run on another
version than the table's. The city takes a release at once, so this is accepted
for keeping a new model one line.

### A run started from a shell

`gc weforge-method models run <kind> [--on …] [--tier …] [--not-by <maker>] -- <arguments>`
starts the harness in its print mode on the kind's model, and afterwards
compares the model in the harness's own record with the one asked for. It ends
with an error where they differ. That is the proof a review needs, in one place.

With `--not-by` it takes the kind's own account when that has another maker and
room, and otherwise the account in the same tier with the most left. Deny rules
in each harness's settings refuse a print run started any other way.

## Where the city knows a harness

In two places with one name:

1. **How it is started,** its flags, resume and prompt: `[providers.<harness>]`
   in `models.toml`, over Gas City's built-in. This is Gas City's knowledge.
2. **What only we ask of it:** one file, `src/models/harness/<harness>.rs`, with
   five items: read the meter, list the models, the arguments of a print run,
   the model a run's record shows, and the hand's template.

A new harness is one block, one file, one entry in the list of harnesses, and a
hand template if hands are to work on it. `harness-adapter`'s part 11 is fitted
to this: where the wake or the close needs to know something of a harness, it
becomes an item in the same file. Its look over past runs is not needed.

## Two mails that belong here

The order also mails the Mayor once when an account offers a model id it did not
offer before. It compares today's list with the last one and judges nothing.

With the hold's two mails this is all the program sends. `one-watcher` reads no
meter and no model list. It tells when this order keeps failing, as for any
order.

## The Gazette

The design serves it in part. The Gazette runs in its own guest, with roles that
are not kinds of this table, bound in a file compiled into its program. What it
lacks is the answer to "which of these has room". `weforge-models room claude
codex --not-by <maker>` gives it, needs no table and no city, and prints nothing
where no other maker has room.

The Gazette would name a second binding for each role and ask before a shift.
That is a small change in its own repository and is not counted here. The desk
and the readers' editor stay of two makers, since the second asks with
`--not-by` the first. Where only one maker has room the Gazette gets no answer
and does what it does today. Giving up two makers is the operator's.

## Questions for the operator

Neither holds up the building.

**1. A kind for work of judgement.** Of 37 recorded moves, 14 to 16 are work that
`implement` does not fit: judging what can go, finding the cause of a fault,
prose in an accepted voice, one change across several repositories. The other
moves came from the missing account, which this design supplies.

| Option | Gains | Costs |
| --- | --- | --- |
| **Add `judgement`, heavyweight, on Claude** (recommended) | The default fits the work, and no reason is written for the ordinary case | One more kind to choose between |
| Keep a move for each case | No change to the table | The same reason written again each week |
| Raise `implement` a tier | No choice to make | Every build runs on the costlier model |

It is two lines in the table and no code.

**2. The facts of a run (2026-12-10).** I found nobody who asks for them today.
They cost no code: Gas City already records each session's model and tokens
(`gc costs`), and the readings file shows the meter before and after. One gap:
its record shows no run on Gemini in the sample I read, so there only a review's
own record has the model. The decision can stand as it is. It would need code
only if somebody wants Gemini's runs in the same place.

## What is left of declared-wiring

Its points 3, 4 and 5 are met: there are no proofs, no standing set and no
"unproven", and a model's quality shows in real builds.

Points 1 and 2 remain, the wiring and the permissions declared as data and
tested at each pack change. They touch none of these programs. Their first
reason, that a changed comment left every pair unproven, is gone. What is left is
that a build may park where a model reads a prompt's wiring differently. I have
not counted how often that happened. I recommend that the Mayor looks for such a
park on record and, finding none, proposes to the operator that the change ends.

## The change-over

Gas City reloads by itself when an included file changes, and restarts an idle
session whose start command has changed. On 2026-12-23 the pack moved seconds
before its settings. So no step here needs two things to arrive together.

1. **The new stands beside the old.** The program is installed under its new
   name. The table and the empty second file land in the city, included by
   nothing. The new look runs, and the Mayor may use it at once.
2. **The table is proved on paper.** With the two files in place of the old
   fragment, in a copy of the city's configuration, every agent resolves to the
   same harness, model and effort as today. Each difference is explained or
   mended.
3. **The city changes over by one line:** the `include` in `city.toml`. In the
   same patch the Mayor and the liaison keep exactly today's start command, so
   neither restarts. A worker with work finishes first. A hand keeps its session.
4. **The Mayor and the liaison move last,** each by its own line, just before a
   fresh start of its own.
5. **The old goes** when all of this is seen: one session of each kind started
   on the model the table names, by its harness's own record; one hand, one kind
   and one build moved and moved back; a hold begun and lifted, in a scratch
   city; and three days of the Mayor's work from the new look.

**The way back,** until step 5, is the same one line. The old programs, their
fragment and their order stay in place and running until then. While both stand,
only the old one acts on the old fragment and only the new one on the new.

## What is left out

- Forecasts, paces and the words made from them; the mail that an account has
  room for more; statistics of moves. The Mayor decided nothing well by them.
- Proofs of a model, and the audit at each move of the pack.
- The report of which model each session ran on, ended by the operator.
- A record of a model switched inside a session. Nobody asked for it.
- A configured margin, stale time, brainstorm cost or meter cap. No kind runs on
  the capped model now, and its window would show as a line by itself.
- The paid Gemini API's credit as a line. No kind runs there, and its own gate
  guards it. The reading of the present code settles whether someone uses it.

## Size, and why each part is there

| Part | Lines | Why |
| --- | --- | --- |
| `harness/` claude, codex, antigravity | 200 | Three accounts answer in three ways |
| `readings.rs` | 60 | What is left, how old, the last three hours, paid or not |
| `look.rs` | 65 | What the Mayor reads 25 times a day |
| `table.rs` | 60 | Kinds, tiers and models from `gc config show`; one tier up or down |
| `for_now.rs` | 100 | A kind for some days, one build, and the hold |
| `run.rs` | 60 | A run from a shell on the right model, proved, and `room` |
| `check.rs` | 45 | Two makers; definitions match the table |
| `main.rs` | 50 | Arguments and the mails |
| **Program** | **640** | |

The hand command loses what it knows of launching and gains about 20 lines.

The tests, about 330 lines: a recorded answer of each account, a failed one and
a renewed one; what the look prints for each; a move by account, by tier and
past the end of the tiers; a bad candidate refused; an ended date taken out; a
hold begun, lifted, and a person's suspension left alone; the floor and its last
twelve hours; two makers refused; and the model in a run's record that differs.

## How the building is cut

1. **The look.** The harness files, the readings and the page. It is of use on
   its first day and changes nothing.
2. **The table and the paper proof.** `models.toml`, `table.rs`, `check.rs`.
3. **Moves and the hold.** `for_now.rs`, the order and the mails, tried in a
   scratch city.
4. **Starts.** The hand command, `run`, and the settings for the agents a session
   starts.
5. **The change-over,** then the removal of the old programs, their tests, their
   order and their texts, with one ADR in place of those they rested on.

1 and 2 can be built side by side. 3 and 4 follow 2.

## What was tried and what was only read

**Tried** in a throwaway city with the installed Gas City: the table resolves as
written; the second file moves a kind and a role and suspends an agent; an empty
second file loads and a missing one stops the load; a bad one is refused; a
candidate is checked before it is written; role lines work one to a line.

**Read** in Gas City 1.5.1's source, or in each harness's own documentation:
session options are kept and used again at a restart; a bad reload keeps the old
configuration; a suspended agent's session at work goes on; the deny rules and
the settings for agents. Each is tried in the part that builds on it, before
anything rests on it.
