# One watcher and one small alarm

Date: 2026-12-27

Slug: one-watcher

Home: weforge-method

Status: derived in the city by the hand one-watcher, on Claude Opus 5.6
(`claude-opus-5-6`), from the operator's decision of 2026-12-27 12:46Z and the
Mayor's charge of the same day. Not yet reviewed.

Sources: weforge-method at `90f68e1c`; the city's event log from 23 to 27
December; its mail from 20 December; the machine and its tmux server on 27
December. Figures below come from these unless another source is named.

## What it is for

The Mayor and the liaison sleep between events. If nothing wakes them, the
city stands still and nobody notices. If too much wakes them, the letter that
matters lies among those that do not.

Four programs do this today: the wake, the watchdog, the benchmark's watch and
the liaison's own small watch. Each new worry got its own watcher, and they
overlap. The operator decided that two take their place:

- **The watcher** (`weforge-watch`) wakes the Mayor or the liaison when
  something needs them.
- **The alarm** (`weforge-alarm`) stands apart from it and acts when the Mayor,
  the liaison or the watcher has stopped.

It is good when every waking is news to the one it wakes, each thing is told
once and again only when it has changed, a session that waits is known to be
waiting, and someone new can read each program in one sitting.

## What the present four taught

- **Repetition is now the largest cost.** From 24 to 27 December the Mayor was
  told 182 times that work could start. Those were 40 different facts.
- **Quiet is not stopped.** Before 24 December, 360 letters in five days said a
  hand was quiet. All nine the Mayor wrote down were hands waiting for a test.
- **A watcher can be blind while its record looks healthy.** In November the
  wake fell behind in the event log and reported nothing for more than a day.
- **The alarm of today is not apart.** The watchdog is an order of the same
  controller, asks the same store, and reads the wake's own state file.
- **They are heavy.** Together they run for about 690 seconds of every hour.

## The line between the two

The watcher judges the city's work. The alarm judges the three things the
watcher cannot: the Mayor, the liaison and the watcher.

| | Watcher | Alarm |
| --- | --- | --- |
| Started by | Gas City, an order every 5 minutes | systemd, a user timer every 2 minutes |
| Reads | the stores, the session list, the event log | the event log's file, tmux |
| Tells | the Mayor or the liaison, by mail | the other of the two by mail, then the operator's phone |
| Acts | delivers, reminds of and passes proposals | nudges the two; restarts the Mayor |
| Installed by | the pack | the host's configuration, at its own version |

The alarm imports nothing from the rest of the crate, so that a fault in a
shared reader cannot blind both. It needs neither the store, the supervisor nor
the controller to judge. It does need `gc` to nudge, mail and restart. Where
`gc` fails it, it rings the phone, which needs only `curl`. What the two still
share is the machine and the event log's file. The outside check covers both: it
pages when no ping comes.

## The watcher

One order, `watch`, every five minutes. A run has four steps: read, judge, tell,
keep. No step of one case waits on another case.

### What it reads

Each once, one after another, so that the controller is not slowed by many
programs asking at the same moment:

1. the event log from where the last run stopped;
2. the session list and the open session records;
3. the open beads of every scope;
4. the open mail;
5. the harness's own word on each session's state;
6. the small rest: prompts that wait, Healthchecks, disks, the liaison's due
   items, the messages of the operator's other projects.

**When a run counts.** A run completes when it has read 1 to 4 and its letters
are sent. The session list must hold the Mayor or the liaison, and the city's
beads must not be empty, since in this city an empty answer is a failed read.
Any other input that cannot be read for three runs in a row is told to the
Mayor once. The phone is not rung for it, because the Mayor can mend it.

### What it tells

"To" is the Mayor unless it says otherwise.

| What | When it is told | From |
| --- | --- | --- |
| A build ended | It merged, closed unmerged or failed. One end is one line, whatever closes beneath it | event log |
| Work can start | A piece's last wait is met and nobody has it | beads |
| Nothing starts | Work is ready, an account has room, and no working session has started for 3 hours | event log, beads, `models --json` |
| Work no list shows | A bead or feature is set aside and names no wait that can end, or has parts with no recorded order | beads |
| A step is blocked | No open mail of its own lane says so | beads, mail |
| A piece lost its session | Its session is gone for two runs, or suspended, and the piece is neither settled nor waiting on anything named | beads, sessions |
| A session stopped | See below | harness, beads |
| A session cannot start | Quarantined, held for a rate limit, stopped on a provider's error, or failing to start twice | session records |
| Pool work is stranded | No running worker and a run-out lease, at two runs | beads, sessions |
| A prompt waits | To the liaison where a person works in the session or it is the Mayor's | supervisor |
| A hand cannot be read | It has no charge's record | beads |
| A person's hand has no session | It waits on its owner, who needs the session to answer in | beads, sessions |
| A hand waits on the liaison | For 2 hours, with or without a session | beads |
| A date came | A dated bead of any scope, or a proposal's lapse | beads |
| An item's date came | To the liaison | the liaison's store |
| The operator answered | A comment on a proposal, or its close, by anyone but the Mayor | beads |
| A proposal passed | Its deadline went by in silence | beads |
| A check is down | Any check but the alarm's own and the proposals' | Healthchecks |
| A disk fills | 70 percent, on each path the city's settings name | the disk |
| An order keeps failing | Three failures in a row, outside ten minutes after a controller start | event log |
| The supervisor died | systemd restarted it by itself, which a planned restart does not count as | systemd |
| The controller is slow | An order due every 2 minutes ran 2 minutes late or worse at the 95th percentile of the last hour, at two runs | event log |
| Mail no session will take | To an address no open session answers | mail |
| Another project wrote | To the liaison. See below | a private file |

**A session stopped.** A session that holds work is told of in one of two cases:

- its harness has called it idle for 15 minutes, and it waits on no prompt and
  on nothing the store records;
- its harness has called it busy, or waiting on a command, without a change for
  4 hours. 99 of 100 turns end within 2 hours and 47 minutes.

Claude Code writes that state itself, in a file for each process:
`busy` in a turn, `shell` while a command it started runs, `idle` otherwise. So
a hand that waits for a test is known to be waiting, and nothing is guessed from
silence. The state is read through the harness's own file of the harness layer.
A harness that gives none, such as Codex, falls back to Gas City's last activity
with a limit of one hour. The key of the notice holds the time the state began,
so a second stop is a second piece of news.

Unread mail alone tells of nothing. A session waiting on a long check may leave
mail unread, and the note a session writes itself at a compaction is no mail
from anyone. A session that is idle, holds work and has mail is already told of.

**Another project wrote.** The place is read from a private file that only the
program opens. The letter says only that there is something new. No name, place
or word of a message stands in a mail, a log, an error or the kept state, which
holds a count and a digest. New means new since the liaison last marked it read.
Several at once make one call. Unread for 6 hours, it is told once more. The
liaison's own answers are not news. If the place cannot be read for an hour, the
liaison is told once. The look is made at every third run. This part goes when
each project has its own door.

### Told once, and nothing lost

A thing found has a key: what it is, what it concerns, and whatever counts as a
change of it, such as the date that came. The watcher tells a key the first time
it finds it. It then stays silent while the thing stands. It forgets the key
once the thing has not been found for an hour, so that a disk which hovers at 70
percent is one piece of news. What a run could not judge is neither told nor
forgotten.

[ADR 0068](../../adr/0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md)
named everything again every six hours, because a letter that was read can be
lost at a restart or a compaction before it is acted on. That reason holds. The
remedy moves to where the loss happens: **when the Mayor or the liaison starts,
or its context is compacted, its start hook prints what stands for it.** The
same list is there at any time as `gc weforge-method watch`. A thing that
happened and does not stand, such as a merged build, stays in the list for a
day.

- A letter not yet read is still unread mail, and the alarm sees to it that it
  gets a turn.
- A letter is kept until it is sent, under a key that keeps `gc` from writing it
  twice. A run cut short is finished by the next.
- If the watcher's kept state is lost, everything that stands is told once more,
  in one letter.

One run sends at most one letter to each reader. The letter names features and
aliases and no store ID, as public text here must. The list gives the bead IDs.
That is how the Mayor gets the bead to hand to the program that clears a piece.

### Proposals

The watcher already reads every open bead, proposals among them, so it is also
their clock. It keeps the rules of today, on the metadata of today:

- a proposal that nobody has delivered or answered goes to the operator's phone
  once it is 15 minutes old, or at once where no liaison runs. The bead is read
  again just before the send;
- a proposal that waits is brought to mind every 72 hours, and any other once,
  at two thirds of its time;
- where the city's settings let silence pass a proposal, it passes at its
  deadline, unless an answer the Mayor has not yet acknowledged stands on it.

The rendering stays in the channel's code. Comments are read only when a bead's
count of them has changed.

## The alarm

A timer of the account's systemd starts it every two minutes. It reads the end of
the event log's file, asks tmux for two panes, and keeps a few times in a file of
its own.

**What it takes as a sign of life.** For the Mayor and the liaison: an event in
the log whose actor is that session. For the watcher: `order.completed` of its
order. For the controller: any event at all.

**A turn is owed** from the oldest mail another sender sent to the session since
its last act. The log holds both, with sender, reader and time.

| When | What the alarm does |
| --- | --- |
| A turn is owed for 2 minutes and the pane is still | nudges, once for that mail |
| It is owed for 15 minutes and the pane is still | tells the other of the two by mail. The Mayor it also restarts, once for that mail |
| It is owed for 45 minutes, whatever the pane shows | rings the phone |
| Its pane has moved at every look for 60 minutes with no act: stuck inside a turn | rings the phone |
| tmux has no such session for 15 minutes | rings the phone |
| The watcher has completed no run for 20 minutes | rings the phone |
| The watcher completes, but the last event it says it read is 20 minutes behind the log | rings the phone: it is blind |
| The log has had no event for 10 minutes: the controller has stopped | rings the phone |

A pane is still when it shows what it showed at the last look. A running turn
redraws its pane within seconds. A nudge changes the pane once, so nothing has to
work out which activity was only the echo of a nudge.

The Mayor is not restarted while a prompt waits in its session, while the
supervisor cannot say whether one does, or while someone has pressed a key at a
terminal attached to it in the last 15 minutes. The phone still rings at 45.

**The phone.** Each run pings the outside check: a success, or a failure with
one plain sentence for each reason, when the reason has stood for two runs. A
run that cannot save its state fails too. If the alarm itself stops, no ping
comes and the outside check pages after its grace. The unit names the ping's
file, not `weforge.toml`, so a settings file that does not parse cannot silence
it.

**Tested against the record.** Over 4.8 days the Mayor was sent 1,854 mails and
the liaison 510. Their longest time to the next act was 26 and 39 minutes. The
rule of 45 minutes would not have rung once. The longest silence inside one of
the Mayor's turns was 28 minutes, and the log was never silent for 3 minutes.

**What it does not see at once.** A turn that ends in an error, with no mail
waiting, looks like rest. The next mail finds it and the nudge at 2 minutes sets
it going. The longest wait for a next mail was 1.3 hours for the Mayor and 3.4
for the liaison.

## Where each thing on the lists has its place

**The Mayor's list**

| Must never go unnoticed | Place |
| --- | --- |
| Something ended and nobody took up what follows | Watcher: a build ended; work can start; nothing starts; a piece lost its session |
| Ready work where no list shows it | Watcher: work no list shows |
| A session holding work stopped for no reason | Watcher: a session stopped |
| A date has come | Watcher: a date came |
| A disk is filling, or a guard of the machine is down | Watcher: a disk fills; a check is down |
| The operator has answered | Watcher: the operator answered |
| The Mayor or the liaison is stuck | Alarm |
| The watcher has stopped | Alarm |

**The liaison's list**

| Must never go unnoticed | Place |
| --- | --- |
| Something the operator said or answered that nobody took up | Watcher: the operator answered; another project wrote; an item's date came. What they say in conversation the liaison captures as an item, and an item's date brings it back |
| A question to the operator that never arrived | Watcher: a proposal nobody delivered goes to the phone |
| The Mayor or the liaison stopped in the middle of a turn | Alarm |
| Something public that should have gone out and did not | Watcher. What goes out on a timer has an outside check or is an order: a check is down, an order keeps failing. What goes out once has a bead with a date: a date came |
| Either program has stopped | Alarm for the watcher; the outside check for the alarm |
| Being woken when mail arrives | Alarm: the nudge at 2 minutes |
| Being woken when a date on its list comes | Watcher: an item's date came |

One limit stands plainly: a one-time publication whose bead has no date and that
fails without an error is not noticed. Giving it a date is the rule that covers
it.

## What the four do that neither list names

| Today | Where it goes |
| --- | --- |
| Starting the hand of a Wheel entry | An order of its own, `wheel-entry`, every 15 minutes, with its code moved as it is. It is an act and no watch. If it fails three times the watcher says so |
| The clock of the proposals | The watcher |
| Telling of an order that keeps failing | The watcher; for the watcher's own order, the alarm |
| A newer release of a model, and the hourly look at the meters | The model programs' design holds both, agreed with its hand on 27 December. This design reads whether an account has room and nothing else of the accounts |
| A credit pool that refuses calls | The model programs too, as an account that is used up. Put to that hand with this design |
| `gc weforge-method prompt` | Stays, as a command with its own file. The watcher uses its reading of who owns a prompt |
| `gc weforge-method lost` | Becomes `gc weforge-method watch`, which lists all that stands with its bead IDs |

**What this design lets go.** Each is a question to the Mayor, who can keep it:

1. *The run of `gc doctor` every 30 minutes.* From 20 to 27 December it sent 14
   letters: 4 on the scratch share, which the watcher keeps, and 10 that an order
   was not firing on time. Orders that matter are covered by their own failing,
   by the outside checks, and by the watcher telling of a slow controller.
2. *A letter for each hook that timed out.* There were 294 in 4.8 days. A slow
   controller is told of instead.
3. *The benchmark's stop rules*: the count of supervisor exits, the usage files
   in the spool, and the mark of a planned restart. The work they guarded has
   ended. A supervisor that died is still told of.
4. *Setting the watchdog's and the wake's limits.* The city sets each to its
   default. They become constants with their reasons beside them.

The liaison lets go of three of its own: the calls for idle machines, for the
host's memory and load, and the hourly look round. It said so on 27 December.

## The six gaps

| Gap | Does the watcher need it, and why |
| --- | --- |
| 1. Nine of thirteen cases can fail without the watchdog noticing | Partly. The four reads that everything rests on decide whether a run counts. Any other goes to the Mayor after three runs. Ringing the operator for those would wake them for what the Mayor can mend |
| 2. A lasting 404 from the supervisor makes the orders skip quietly | Yes, and it ends: a run that skips is not a completed run, and the alarm counts only those |
| 3. A `weforge.toml` that does not parse | Yes: a broken file would silently stop proposals from passing. The watcher tells the Mayor once and goes on with the cautious defaults. The alarm's ping does not depend on the file |
| 4. A stopped liaison with no unread mail | The alarm notices a missing session after 15 minutes and a stuck turn after 60. Otherwise the next mail finds it, at a cost of at most some hours in which nobody had written to it |
| 5. A hand that waits on the liaison and has no session | Yes, by the liaison's own word: such a hand is a sign that the liaison is stuck. Told after 2 hours |
| 6. Disks other than scratch | Yes, because it costs one line in the settings for each path. The host's own check at 80 percent stays the guard |

## What it carries of acknowledged-crossings

The operator's change asks that every crossing between sessions is acknowledged
and every wait has an end. This design notices. It does not make a protocol.

**Carried**

- Every mail to the Mayor or the liaison gets a turn within a bound: 2, 15 and 45
  minutes. These two are where most crossings end.
- A wait on the liaison has a bound of 2 hours.
- A wait that names nothing is told, and a wait whose object is met is told.
- A proposal's delivery is certain, and its silence has an end where the city's
  settings say so.
- A piece whose session is gone does not stay held in silence.

**Not carried, and left for that change**

- *An acknowledgement that goes back to the sender.* A turn taken is not a letter
  understood. Only the reader can say that it took a thing up, so it belongs in
  what sessions write and not in a watcher.
- *Mail to a hand or a worker.* The watcher sees one that stops while it holds
  work. It does not see a letter that was read and passed over.
- *An end for a wait on another bead.* A piece may wait on a bead that nobody
  ever finishes. The watcher tells when the wait is met, never that it has lasted
  too long, since only whoever set the wait knows what is too long.
- *An end for a wait on the operator.* By their decision of 19 December a
  question only they can answer has no deadline.

## What each run costs

| | Today, seconds of each hour | New |
| --- | --- | --- |
| Sweep, 12 runs of 17 s | 204 | |
| Watchdog, 12 runs of 15 s | 180 | |
| Benchmark's watch, 4 runs of 69 s | 276 | |
| Doctor, 2 runs of 14 s | 28 | |
| Watcher, 12 runs of about 10 s | | 120 |
| Wheel entry, 4 runs of about 2 s | | 8 |
| Alarm, 30 runs under 1 s | | under 30 |
| **Together** | **about 690** | **about 160** |

The figures of today are medians of the runs from 23 to 27 December. The
watcher's is an estimate: its ten store and session reads took 7.9 seconds one
after another on a machine at a load of 4, and reading 3 MB of the event log took
4 milliseconds. The Wheel's and the alarm's are estimates too. The check for
finished builds that the controller now runs at every pass also goes. The price
is that the end of a build is told up to five minutes later than now.

The alarm asks the stores nothing.

## Size

Lines of code with their comments, without tests. These are limits for the
building and not forecasts to be filled.

| Watcher | Lines | Why it is there |
| --- | --- | --- |
| Run, lock, state, settings | 120 | One order, one state file |
| Reads | 150 | Each input once, with its bound and its proof |
| Sessions | 230 | Lost, stopped, cannot start, stranded, prompts, uncharged. The hardest judging |
| Work | 120 | Ready, unlisted, blocked, nothing starts. The queue's rule is shared with the card |
| Builds that ended | 100 | What merged, closed or failed, from the log |
| Dates, items, other projects | 100 | |
| Proposals | 200 | Deliver, remind, pass, report |
| Guards | 110 | Checks, disks, orders, supervisor, slow controller |
| Letters and the list | 120 | Told once; what stands |
| **Watcher** | **1,250** | |
| **Alarm** | **300** | Tail 50, sessions 110, watcher and log 30, acts 50, ping and state 60 |

What goes: about 5,900 lines of the wake, the watchdog and the benchmark's
watch, and about 9,700 lines of their tests. What comes: 1,550 lines, and about
1,300 of tests. The Wheel's start (690 lines and its tests) and the prompt
command (310) move and are not made smaller here.

The shared readers stay: the event log's, the queue's and the rigs'. The queue's
rule lives in the capacity program, which is being designed anew. It is put to
that design to keep the rule as shared code.

Tests hold what a person relies on. Each row of the watcher's table is a small
city in files with the letter it must give, and one with the letter it must not.
Told once, a cut run, a lost state and an empty read have a test each. The alarm's
rules are tested on a written log and a false tmux.

## Changing over

The city is watched at every moment, and nothing old goes before the new has
taken its place in the open.

1. **Beside the four, silent.** The watcher runs as an order that writes its
   letters to a file and sends none, and leaves proposals alone. The alarm runs
   from its timer and writes what it would do. Neither nudges, restarts, mails or
   pings. This lasts at least 3 days with a build in them.
   *What proves it:* every letter the four sent has its line in the file, or a
   written reason why it was not news. The Mayor reads the watcher's file once a
   day and marks each line that was no news to it.
2. **The drills**, in a throwaway city where they would disturb this one: a hand
   killed at its work, a hand waiting on a long command, an order failing three
   times, a build failing, a proposal nobody delivers, a store that answers
   nothing, a watcher switched off, a Mayor that takes no turn. Each must be told
   once, to the right one, and the waiting hand must not be told of at all.
3. **The alarm rings.** It takes over the outside check in the same change that
   takes the ping's file from the watchdog, since two programs that ping one check
   hide each other's death. It watches the old sweep's order until step 4, and
   does not nudge or restart, because the wake still does.
4. **The swap**, in one edit of the city's settings: the five old orders are
   skipped, `watch` and `wheel-entry` send, and the alarm nudges and restarts. The
   overrides that name the old orders come out in the same edit. An override that
   names a skipped order makes Gas City pass over every override after it. The
   liaison is told, and takes its own watch down that day.
5. **The old goes.** After 7 days in which the Mayor and the liaison have relied
   on the two, each says so on the bead, and the old programs and their tests are
   removed.

**The way back**, until step 5, is the same edit reversed. The old programs are
still installed and keep their own state. Proposals carry their clock in their own
metadata, which both read, so none is sent or passed twice. The old wake tells
once what stands, in one letter.

## Choices

Each with the option not taken.

1. **The watcher stays Gas City's order.** On a systemd timer it would outlive
   the controller. But then it would watch a city that cannot act on what it
   says, and the alarm already tells of a dead controller.
2. **The alarm restarts the Mayor, and the watcher does not.** Today the wake
   does. Whoever judges that a session has stopped should also act on it, and so
   a stuck Mayor is restarted even when the watcher is dead.
3. **The alarm reads the event log and not the store.** The store knows mail
   better. But a store that hangs is one of the ways a Mayor gets stuck.
4. **Every five minutes, and no wake at each pass of the controller.** A build's
   end told within a minute would save a few minutes for each build. It costs a
   second order, a second state and a check at every pass.
5. **What stands is printed at a start, and not mailed again.** A Mayor that
   reads a letter and forgets it without a restart is not reminded. It can ask for
   the list, and a city where nothing starts for 3 hours is told of.
6. **The harness's own state decides whether a session has stopped.** It is a
   file of Claude Code's and may change its form. If it does, the state is
   unknown, and the limit of one hour applies. The builder first checks whether
   the harness offers the same state as a supported command.
7. **The proposals' clock is in the watcher.** A program of its own would be
   purer and would read the same beads again. If the watcher stops, the alarm's
   message says that proposals may be waiting.

## How to cut the building

Five parts. Parts 1, 2 and 3 do not wait for one another.

1. **The alarm**, with its unit for the host's configuration.
2. **The Wheel's order and the prompt command**, moved out of the wake.
3. **The watcher without proposals**, silent, with the list and the start hook.
4. **The proposals' clock**, after part 3.
5. **The change-over**, after all four: the drills, the swap, the texts, and at
   the end the removal.

Part 5 brings the record of this decision as an ADR. It takes the place of ADR
0068 and of ADR 0035, and amends 0024, 0037, 0041, 0049, 0053 and 0055. The texts
that name the old programs change with it: the Mayor's instructions, the
liaison's prompt, `docs/reference.md`, the ledger of departures and the doctor's
checks.
