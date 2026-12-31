# One watcher and one small alarm

Date: 2026-12-27

Slug: one-watcher

Home: weforge-method

Status: approved by the Mayor on 2026-12-27 at 23:56Z. Derived in the city by the
hand one-watcher, on Claude Opus 5.6 (`claude-opus-5-6`), from the operator's
decision of 2026-12-27 12:46Z and the Mayor's charge of the same day. Codex, on
`gpt-6.2-sol`, reviewed it; [what that changed](#what-the-review-changed) is at
the end, and the last verdict stands on the patch that brought this file. The
building of part 3 changed it on 28 December
([what the building changed](#what-the-building-changed)).

Sources: weforge-method at `90f68e1c`; the city's event log from 23 to 27
December; its mail from 20 December; the machine and its sessions on 27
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
| Reads | the stores, the session list, the event log, the harness's state files | the event log's file, the harness's state files, the watcher's record |
| Tells | the Mayor or the liaison, by mail | the other of the two by mail, then the operator's phone |
| Acts | delivers, reminds of and passes proposals | nudges the two; restarts the Mayor |
| Installed by | the pack | the host's configuration, at its own version |

The alarm imports nothing from the rest of the crate, so that a fault in a
shared reader cannot blind both. To judge, it needs neither the store, the
supervisor nor the controller. It does need `gc` to nudge, mail and restart.
Where a mail or a restart fails or does not answer in time, it rings the phone,
which needs only `curl`. One failed nudge does not ring, since a loaded host can
cost a nudge its 40 seconds: that run pings nothing, so a nudge that goes on
failing is paged by the outside check's grace.

What the two still share is the machine, the event log's file and the harness's
state files. The outside check covers the machine: it pages when no ping comes.
It rests on its own provider. If that provider fails, nothing pages, and a
second provider is not worth its upkeep.

## The watcher

One order, `watch`, every five minutes. It carries `no_work_gate = true`, as the
sweep does today, so that Gas City starts it even when a store does not answer. A
run has four steps: read, judge, tell, keep. No case waits on another case.

### What it reads

Each once, one after another, so that the controller is not slowed by many
programs asking at the same moment:

1. the event log, from where the last run stopped;
2. the session list and the open session records;
3. the open beads of every scope, and the proposals closed since the last run;
4. the open mail;
5. the harness's own word on each session's state;
6. the small rest: prompts that wait, Healthchecks, disks, the controller's
   trace, the liaison's due items, the messages of the operator's other
   projects.

A list that held something at the last run and is empty now is taken as unread,
and is believed when the next run finds it empty too.

### The run's record

A run that ends well is no proof that it saw anything. Gas City writes
`order.completed` for a run that skipped, and only beside it `order.skipped`. So
the watcher keeps a record of its own, one small file that the alarm reads:

- when the last useful run ended;
- the time of the last event it read;
- each case that could not be judged or carried out, and since when.

A run is useful when reads 1 to 4 succeeded in every scope, its letters are sent
and the proposals were attended to. A run that skips because the city is not
ready, or that finds another run holding the lock, leaves the record as it was.
Any other failed case that has stood for 15 minutes is told to the Mayor once,
since the Mayor can mend it. The phone is not rung for it. A letter that cannot
be sent stands among these cases, so that the alarm can say why no useful run
ends. It is not told by letter: that letter could only arrive once letters go
again.

A run has 150 seconds. The last 40 are kept for the letters and the record. Each
call to another program has its own limit within that.

### What it tells

"To" is the Mayor unless it says otherwise.

| What | When it is told | From |
| --- | --- | --- |
| A build ended | It merged, closed unmerged or failed. One end is one line, whatever closes beneath it | event log |
| Work can start | A piece is found startable with nobody on it at two runs in a row, whether its last wait was met or it was filed so | beads |
| Nothing starts | At every run for 3 hours work was startable and no working session started. Once, until one starts or nothing is left to start | event log, beads |
| Work no list shows | An open part that the queue ties to no open feature; a feature or part set aside that names no wait that can end; a part with no recorded order | beads |
| A step is blocked | No open mail of its own lane says so | beads, mail |
| A session cannot start | Quarantined, held for a rate limit, stopped on a provider's error, or failing to start twice | session records |
| A piece lost its session | See below | beads, sessions |
| A session stopped | See below | harness, beads |
| A prompt waits | To the liaison where a person works in the session or it is the Mayor's | supervisor |
| A hand cannot be read | It has no charge's record | beads |
| A hand waits on the liaison | For 2 hours, with or without a session | beads |
| A date came | A dated bead of any scope, or a proposal's lapse | beads |
| An item's date came | To the liaison | the liaison's store |
| The operator answered | A comment on a proposal, or its close, by neither the Mayor nor an order, under the same rules of author and time as the proposals' clock | beads |
| A proposal passed | The proposals' clock has passed it and recorded so. A deadline that goes by while the clock may not pass it is no pass | beads |
| A check is down | Any check but the alarm's own and the proposals' | Healthchecks |
| A disk fills | 70 percent, on each path the city's settings name; over when it is under 65 | the disk |
| An order keeps failing | Three runs in a row that failed or declared a part or a skip, outside ten minutes after a controller start. A completion and the declaration beside it are one run, judged by the declaration | event log |
| A public output is overdue | The mark its job leaves is older than the settings allow, or was never made in that time since the setting was first read | the mark's file |
| The controller is slow | The tick's p95 over the last hour is above 90 seconds, today's guard | the controller's trace |
| Mail no session will take | To an address no open session answers | mail |
| Another project wrote | To the liaison. See below | a private file |

**Which work is checked for a list.** The feature that lay ready from 17 to 22
December was missed because the queue finds a part by its labels, and one was
missing. The queue wants two: `member:` and the feature's slug. So this case asks
the queue's own rule which epics in the rigs' scopes it ties to an open feature,
and tells each open one that is left over, whichever label it lacks. On 27
December all 25 open parts had both, so the rule is quiet when things are in
order. It does not tell of findings and tasks filed on their own. There are about
340 of those lying free with no wait, and naming them is a choice about the
backlog and not a waking.

**One stop, one notice.** Several rules can see the same stop. The watcher tells
one line for a piece, by the first that holds in this order: the session cannot
start, the piece lost its session, the session stopped.

**A piece lost its session.** The session that held it is closed, or not in the
list, or its process is dead, at two runs in a row, and the piece's bead is still
open. It is told once, whatever the piece waits for, and the line names the wait:
a hand that is gone and waits on its owner or on the liaison needs a session for
the answer. The watcher settles nothing. It names the piece, and the program of
the change `piece-end-clear` clears it when the Mayor runs that with the bead.

A session suspended on purpose is not gone. Its piece is told of when the last
wait it names is met, or at once if it names none, and the words say that it can
be woken. A list that calls a session asleep while its process runs is not
believed, here or in any case: Gas City calls every session asleep when it
cannot reach tmux.

**A pool worker's piece** is told of when no worker runs it and its claim's
lease has also run out, at two runs. Gas City brings a dead worker back by
itself: it restarts a session that holds work, and reopens pool work whose
session is gone. The lease runs five minutes from the claim unless a heartbeat
renews it, so it shields a new claim and says nothing more. Where no session is
on record, only a workflow's step is taken for a pool worker's piece, since a
person may have claimed any other bead.

**A session stopped.** A session that holds work, and for which the store records
no unmet wait, is told of in one of two cases:

- its harness has called it idle for 15 minutes, no prompt waits in it, and it
  is a pool worker or a hand charged to work alone: a hand a person works in
  rests while the person does;
- it has been in one unbroken `busy` or `shell` state for 12 hours. The words
  say that it may well be a long test. The longest healthy turn on record took 6
  hours and 39 minutes.

Claude Code writes that state itself, in a file for each process, with the time
it last changed and the name of the terminal. Seen on version 2.1.354: `busy` in
a turn, a command it waits for in the foreground included; `shell` when the turn
is over and a command it started still runs in the background; `idle` when the
turn is over and nothing runs. So a hand that waits for a test is known to be
waiting, and nothing is guessed from silence.

A hand on Codex is read from Codex's own record. The session's process holds that
file open and carries the terminal's name in its environment, and each turn puts
a line in the file when it begins and when it ends. Seen on 30 December: a
session in a turn is `busy`, one whose turn ended or was broken off is `idle`,
each since that line's time. Codex does not say whether a command it started
still runs once the turn is over, so such a session reads as `idle`. The records
of its subagents, and of runs with a prompt and no terminal, say nothing of the
session.

Nothing the watcher can read tells a long test from one that hangs, so before the
12 hours it says nothing of either. The Mayor chose that limit: a session that
hangs for ever must not go unnoticed, and nobody reads the standing list between
starts. The list shows how long each session has been in its state.

A state that is missing or in a form the program does not know is *unknown*, and
an unknown session is never called stopped. If its process is gone, the piece is
told of as having lost its session. A live Codex session that holds work, and
whose record no longer says how it was started or tells of no turn, leaves this
case unjudged, and the Mayor is told so. One whose process holds no record open
is unknown. The city's hands run on
Claude Code and on Codex. A hand on a harness without a reader that stops with
its process alive goes unnoticed, and the standing list shows its session as
unknown.

Unread mail alone tells of nothing. A session waiting on a long check may leave
mail unread, and the note a session writes itself at a compaction is no mail
from anyone.

**Another project wrote.** The place is read from a private file that only the
program opens. For each message there it needs three things: an identity, whether
the liaison wrote it, and whether the liaison has marked it read.

- Each message that the liaison neither wrote nor has read is a thing that
  stands, under a key that is a digest of its identity, and is told and
  forgotten as any such thing is.
- Equal lines fall together, so several new ones make one line. One still unread
  6 hours after it was first found is told once more.
- If the place could not be read for an hour by the clock, the liaison is told
  once.

No name, place or word of a message stands in a mail, a log, an error or the
state. This part goes when each project has its own door.

### Told once, and nothing lost

A thing found has a key: what it is, what it concerns, and whatever counts as a
change of it, such as the date that came or the time a state began. The watcher
tells a key once. How long it is remembered depends on what it is:

| Kind | Remembered until |
| --- | --- |
| Something that stands: startable work, a session that stopped idle, a check that is down | it is not found at two runs in a row. A disk has its lower line |
| A session in one state for 12 hours | that state ends, whatever waits come and go meanwhile |
| Something with a date: a bead's date, an item's | the date changes or the bead closes |
| Something that happened: a build's end, an answer | something follows it: the piece it concerns, a feature's part in that rig, is closed, taken up or built again; the answer is acknowledged |

What a run could not judge is neither told nor forgotten.

**The order of writing.** The run first saves its state in one step: the place
in the event log and the letters still to send. Then it sends, and marks each as
sent. If it dies before the first save, the next run reads the same events
again. If it dies between a send and its mark, or the nudge that follows a letter
outlasts its bound, as it can while the reader stands at a prompt, the next run
sends that letter again. It carries a key, and Gas City takes no second copy
under a key until the reader has archived the first.

**Where the log has a gap**, the watcher asks the stores for what closed since
the last event it read, and judges it by the same rules as an event: a root that
closed, a step that failed beneath an open root, and a publish helper that
passed after its build had failed.

[ADR 0068](../../adr/0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md)
named everything again every six hours, because a letter that was read can be
lost at a restart or a compaction before it is acted on. That reason holds. The
remedy moves to where the loss happens: **when the Mayor or the liaison starts,
or its context is compacted, its start hook prints what is still remembered for
it.** The pack's own start hook already runs at each of the two. So a build that
failed is in the list a day later or a week later, until its piece is taken up.
The same list is there at any time as `gc weforge-method watch`.

One run sends at most one letter to each reader. The letter names features and
aliases and no store ID, as public text here must. The list gives the bead IDs.
That is how the Mayor gets the bead to hand to the program that clears a piece.
If the state is lost, everything that stands is told once more, in one letter.

### Proposals

The watcher already reads every open bead, proposals among them, so it is also
their clock. **Today's rules and today's metadata move as they are**, each with
its gate: delivery, lapse, hold, renewal, reminder and pass.

- A proposal that nobody has delivered or answered goes to the operator's phone
  once it is 15 minutes old, or at once where no liaison runs.
- A proposal that waits is brought to mind every 72 hours, and any other once,
  at two thirds of its time.
- Where the city's settings let silence pass a proposal, it passes at its
  deadline, unless an answer the Mayor has not yet acknowledged stands on it.
- Proposals closed since the last run are read as today, with an overlap, so an
  answer that came with the close between two runs is told.
- An answer is a comment by neither the Mayor nor an order, known by its own ID.
  An order's own comment never holds a proposal back.

Three things are made firmer than today:

1. **One delivers at a time.** The watcher, the liaison's button and `escalate`
   all send. Each takes the same lock around three steps: read the bead and its
   comments again and hold every gate against them, send, mark. If a sender dies
   between the send and the mark, the phone rings a second time. That is chosen
   over the chance that it never rang.
2. **A pass reads afresh.** Straight before it passes a proposal the watcher
   reads the bead and its comments again. An answer that comes after that is
   told as an answer, and the Mayor reads the bead before acting on a pass, as
   now.
3. **A broken settings file stops consent and not delivery.** The watcher keeps
   the path of the proposals' ping file from the last settings it could read,
   and does not go live before it has rung once by that path. With a
   `weforge.toml` that does not parse it still delivers by that path, lets
   nothing pass, and tells the Mayor.

## The alarm

A timer of the account's systemd starts it every two minutes. It reads the end of
the event log's file, the state files the harness writes, and the watcher's
record. It keeps a few times in a file of its own. It does not look at what a
terminal shows.

**What it knows of each of the two.**

- *Which process it is:* the harness's file whose terminal bears the session's
  name and whose process is alive, the youngest where there are two.
- *Mail:* the log's `mail.sent` and `mail.replied` name the letter and its
  reader. `mail.read`, `mail.marked_read` and `mail.archived` name the letter
  that was taken. A letter with none of these is unread. One that the session
  itself sent does not count: it writes itself a note at each compaction. The
  alarm's own letter counts as any other: Gas City lets it be sent only as the
  controller's, and one who leaves it unread is stuck too. A letter is forgotten
  once a turn has followed its nudge, read or not: the log is archived from time
  to time, and a reading it never shows must not stay for good.
- *In a turn:* the file says `busy`. A command of 25 minutes that the session
  waits for is part of the turn. With `idle` and `shell` the turn is over.
  `shell` must count so: the liaison shows it all day, since its own watch runs
  in the background, and it could otherwise never be nudged.
- *A turn since the nudge:* the file's last change of state is later than the
  nudge, in a process that was running when the nudge came. A process that
  started since is a new session, and is nudged anew before anything else. So a
  short turn between two looks is seen. The time of the last prompt in the same
  file does not serve, since a turn that a finished command began leaves it as
  it was. One change is no turn: a background command that ends turns `shell`
  into `idle`. So where the session was in `shell` at the nudge, is `idle` now
  and the letter still lies unread, the alarm nudges once more and judges by
  that second nudge.
- *An act:* any event in the log whose actor is that session.
- *Gone:* tmux has no session of that name, or it has one and no process of the
  harness lives beneath its terminal.

**When it calls one of them stuck.**

| Case | Evidence | Told after |
| --- | --- | --- |
| It does not take its mail | It is in no turn, a letter lies unread, and no turn has begun since the alarm's nudge | 15 minutes |
| It hangs in a turn | It is in a turn, and has made no act of its own | 45 minutes |
| It is gone | As above, at every look | 15 minutes |

The nudge comes once a letter has lain unread for 2 minutes with the session in
no turn. It comes once for each letter, but for the two cases above: a new
process, and a `shell` that became `idle`. Gas City watches 17 seconds for the
turn to begin, and calls a nudge failed when it typed it and saw none. A stuck
session answers so, and the alarm counts that nudge as made. No nudge is made to
a session that is due to be called stuck.

**What it then does.** It mails the other of the two. A Mayor that does not take
its mail or is gone, it also restarts, once for that case. If the case still
stands 30 minutes later, it rings the phone. It rings at once where the other is
stuck too or the mail cannot be sent.

A session in a turn is never restarted, however quiet it is. Straight before a
restart the alarm looks again. For mail not taken it needs a nudge on record for
that letter and that process, and stops if the letter was taken or a turn has
begun. For a Mayor that is gone it needs no nudge, and stops if a process lives
after all. A living Mayor is not restarted while a prompt waits in its session,
or while the supervisor cannot say whether one does. No Mayor, living or gone,
is restarted while someone has pressed a key at its terminal in the last 15
minutes, since they may be mending it there. A restart that fails counts as mail
that could not be sent.

If a process of the harness lives beneath the terminal and its file is missing
or unreadable, its state is unknown. The alarm then restarts nothing. It mails
the other of the two when a letter has lain unread for 45 minutes with no act,
and rings 30 minutes later.

**When it calls the watcher stopped.** It rings the phone when the record shows:

- no useful run for 20 minutes. A controller that has stopped shows here as well;
- a last event read that is 20 minutes older than the log's last.

A run that could not attend to the proposals was not useful, so the first case
covers them. The ring gives the reason the record holds.

**The phone.** Each run pings an outside check of the alarm's own: a success, or
a failure with one plain sentence for each reason. A run that cannot save its
state fails too. If the alarm itself stops, no ping comes and the outside check
pages after its grace. The unit names the ping's file, not `weforge.toml`, so a
settings file that does not parse cannot silence it.

A run has one limit of 100 seconds. A nudge may take 40 of them, a mail 20 and a
restart 60, each only while that much is left; a restart that has no time left is
made at the next run. The alarm's letter goes without Gas City's own nudge, which
took it past 30 seconds in a drill: the alarm nudges for it after 2 minutes. The
last 15 seconds are kept for saving the state and for the ping, which comes last
and so tells how the actions went.

**Tested against the record.** Over 4.8 days the Mayor was sent 1,854 mails and
the liaison 510. Their longest time to the next act was 26 and 39 minutes. The
longest silence inside one of the Mayor's turns was 28 minutes. So neither the 45
minutes in a turn nor the 45 for an unknown state would have told anything.
What the log cannot show is whether a turn began after a nudge. The silent days
of the change-over test that.

**What it does not see at once.** A turn that ends in an error, with no mail
waiting, looks like rest. The next mail finds it and the nudge at 2 minutes sets
it going. The longest wait for a next mail was 1.3 hours for the Mayor and 3.4
for the liaison. Telling such an end from rest would mean judging what a turn
meant to do, which costs more than the gap.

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
| The Mayor or the liaison stopped in the middle of a turn | Alarm: it hangs in a turn; it is gone |
| Something public that should have gone out and did not | Watcher. See below |
| Either program has stopped | Alarm for the watcher; the outside check for the alarm |
| Being woken when mail arrives | Alarm: the nudge at 2 minutes |
| Being woken when a date on its list comes | Watcher: an item's date came |

**What is public** is watched by one of three routes. The first two are told to
the Mayor, who watches the machines since the operator's decision of 28 December:

- *what a job puts out by itself:* the settings name a file that the job touches
  after each run, and how old that file may grow. The job that puts the Wheel's
  songs on YouTube is the one that has no other sign of having stopped;
- *what an outside check guards:* any check that is down is told;
- *what goes out once:* the liaison keeps an item with a date for it.

The liaison gave the list of the public outputs before the swap. A one-time
publication that nobody recorded is not noticed, because no program can miss what
the city never wrote down. The Mayor accepted that.

## What the four do that neither list names

| Today | Where it goes |
| --- | --- |
| Starting the hand of a Wheel entry | An order of its own, `wheel-entry`, every 15 minutes, with its code moved as it is. It is an act and no watch. It goes on sending its own letters, which come on runs that end well: to the Mayor of a sealing it cannot place, to the liaison of an entry that waits on a close. It keeps what it told in a state of its own. If it fails three times the watcher says so |
| The clock of the proposals | The watcher |
| Telling of an order that keeps failing | The watcher; for the watcher's own order, the alarm |
| A newer release of a model, and the hourly look at the meters | The model programs' design (`model-programs`), as the Mayor settled on 27 December. The present orders `wake-doctor` and `capacity-meter` go on telling both until that program is in force and its release check has told of a release in a drill |
| `gc weforge-method prompt` | Stays, as a command with its own file. The watcher uses its reading of who owns a prompt |
| `gc weforge-method lost`, with `--json` | Becomes `gc weforge-method watch`, with `--json` and the same fields for letters, but the recipient's new alias. Its listing of waits that name nothing goes, and with it what the Mayor's instructions say of them, in the change that takes `lost` away |
| `weforge-benchmark watch --planned-restart` | Nothing needs the mark once the benchmark's watch is gone. The restart procedure stops at a command that is missing, so the line leaves `docs/delivery.md` and weforge-infra's `docs/operations.md` before the command does |

**What this design lets go.** The Mayor agreed to each on 27 December:

1. *The run of `gc doctor` every 30 minutes.* From 23 to 27 December it sent 16
   letters: 10 on the scratch share, which the watcher keeps, and 6 that an order
   was not firing on time. For orders that publish, the watcher keeps a narrower
   form of that check.
2. *A letter for each hook that timed out.* There were 294 in 4.8 days. A slow
   controller is told of instead.
3. *The benchmark's stop rules*: the count of supervisor exits, the usage files
   in the spool, and the mark of a planned restart. The work they guarded has
   ended. The guard on the controller's speed stays.
4. *A letter when the paid credit pool refuses calls.* The model programs let it
   go too: no kind of work runs there, its gate refuses by itself, and whoever
   meets the refusal tells the Mayor.
5. *Setting the watchdog's and the wake's limits.* The city sets each to its
   default. They become constants with their reasons beside them.

The liaison lets go of three of its own: the calls for idle machines, for the
host's memory and load, and the hourly look round. It said so on 27 December.

## The six gaps

| Gap | Does the watcher need it, and why |
| --- | --- |
| 1. Nine of thirteen cases can fail without the watchdog noticing | Partly. The reads everything rests on, the letters and the proposals decide whether a run was useful. Any other goes to the Mayor after 15 minutes. Ringing the operator for those would wake them for what the Mayor can mend |
| 2. A lasting 404 from the supervisor makes the orders skip quietly | Yes, and it ends: a run that skips leaves the record as it was, and the alarm reads only the record |
| 3. A `weforge.toml` that does not parse | Yes: it would silently keep proposals from the operator. The watcher tells the Mayor, still delivers and lets nothing pass. The alarm's ping does not depend on the file |
| 4. A stopped liaison with no unread mail | The alarm tells the Mayor of a dead process after 15 minutes and of one that hangs in a turn after 45. A turn that ended in an error is found by the next mail, at a cost of some hours in which nobody had written to it |
| 5. A hand that waits on the liaison and has no session | Yes, by the liaison's own word: such a hand is a sign that the liaison is stuck. Told after 2 hours |
| 6. Disks other than scratch | Yes, because it costs one line in the settings for each path. The host's own check at 80 percent stays the guard |

## What it carries of acknowledged-crossings

The operator's change asks that every crossing between sessions is acknowledged
and every wait has an end. **This design acknowledges nothing and ends no wait.**
It notices some crossings that failed and some waits that lasted, and says so.

**What it notices**

- Mail to the Mayor or the liaison that gets no turn: nudged at 2 minutes, told
  at 15, rung at 45. These two are where most crossings end.
- A hand that has waited on the liaison for 2 hours. It is told, and the hand may
  still wait.
- A wait that names nothing, and a wait whose object is met.
- A proposal that did not reach the operator. Its silence has an end only where
  the city's settings say so.
- A piece whose session is gone.

**What is left for that change**

- *An acknowledgement that goes back to the sender.* A turn taken is not a letter
  understood. Only the reader can say that it took a thing up, so it belongs in
  what sessions write and not in a watcher.
- *Mail to a hand or a worker.* The watcher sees one that stops while it holds
  work. It does not see a letter that was read and passed over.
- *An end for a wait on another bead.* A piece may wait on a bead that nobody
  ever finishes. The watcher tells when the wait is met, never that it has lasted
  too long, since only whoever set the wait knows what is too long.
- *An end for a wait on the liaison*, after the notice at 2 hours.
- *A letter still unread after the phone has rung.* Nothing follows the ring.
- *A wait on the operator* has no end by their own decision of 19 December, for
  a question only they can answer.

## What each run costs

| | Today, seconds of each hour | New |
| --- | --- | --- |
| Sweep, 12 runs of 17 s | 204 | |
| Watchdog, 12 runs of 15 s | 180 | |
| Benchmark's watch, 4 runs of 69 s | 276 | |
| Doctor, 2 runs of 14 s | 28 | |
| Watcher, 12 runs of about 12 s | | 144 |
| Wheel entry, 4 runs of about 2 s | | 8 |
| Alarm, 30 runs under 1 s | | under 30 |
| **Together** | **about 690** | **about 180** |

The figures of today are medians of the runs from 23 to 27 December. The
watcher's is an estimate from its parts: ten store and session reads took 7.9
seconds one after another at a load of 4, the tick's p95 over an hour took 1.1,
and 3 MB of the event log took 4 milliseconds. The closed proposals and a
delivery add to it. The Wheel's and the alarm's are estimates too. During the
silent days the builder measures a run under a build's load and a run whose store
does not answer. A median above 30 seconds goes back to the Mayor.

The check for finished builds that the controller now runs at every pass also
goes. The price is that the end of a build is told up to five minutes later than
now. The alarm asks the stores nothing.

## Size

Lines of code with their comments, without tests.

| Watcher | Why it is there |
| --- | --- |
| Run, lock, state, record | One order, one state file, and what the alarm reads |
| Reads | Each input once, with its limit |
| Work and builds | What ended, what can start, what no list shows. The queue's rule is shared with the card |
| Sessions | Lost, stopped, cannot start, prompts, uncharged. The hardest judging |
| Dates, items, other projects | What has a time of its own, and what comes from outside the city |
| Proposals | Deliver, remind, pass, report. Its estimate of 200 lines is untried: today's gates take about 540 |
| Guards | Checks, disks, orders, slow controller |
| Letters and the list | Told once; what stands |

The design first set the watcher 1,000 lines. No draft had tried that figure,
and it goes. The watcher has no number: it is what part 3 came to once the
elegance gate had read it, about 2,300 lines in its own files, and it grows only
to mend a fault. Its `src/watch.rs` shows the whole run in its order and each
case by the name the table above gives it, so that the other files are read as
that table's rows.

The alarm is read in one sitting. The first limit of 200 lines was an estimate
no draft had tried, and a program that stands apart carries its own readers.

What goes: about 5,900 lines of the wake, the watchdog and the benchmark's
watch, and about 9,700 lines of their tests. The Wheel's start (690 lines and
its tests) and the prompt command (310) move and are not made smaller here.

The shared readers stay: the event log's, the queue's, the rigs' and the
controller's trace. The queue's rule moves out of `src/capacity/` to a place of
its own when that directory goes, as agreed with the model programs' hand.

Tests hold what a person relies on. Each row of the watcher's table is a small
city in files with the letter it must give, and one with the letter it must not.
These have a test each besides:

- a letter that could not be sent, which goes at the next run;
- a failed build told, and a restart of the Mayor a day later;
- a gap in the log; a lost state; a list that is empty once;
- a failed step and a passed helper in a gap;
- a Mayor whose process died with no letter unread: with its terminal gone, with
  it left standing, and with someone typing there;
- a lasting 404; one scope that fails; proposals that fail while the log is
  read;
- two deliverers at once; an answer at the deadline; broken settings with a
  proposal waiting;
- a part without its feature's label, and one without `member:`; a hand on an
  unknown harness that is silent for hours; a test of 9 hours, and one of 13; a
  hand that is gone and waits on its owner;
- an order's comment on a proposal nobody delivered;
- three runs of an order that each complete and declare a skip; a success mark
  that was never made;
- reading one of two messages, and an arrival while one is unread.

The alarm's rules are tested on a written log and written state files. Among them
are a quiet command of 25 minutes with mail waiting, a session at rest for hours
with a command in the background, a reply as the only mail, a session's own
compaction note as the only mail, a process that started after the nudge, a
turn begun and ended between two looks, and a restart that does not return.

## Changing over

The city is watched at every moment, and nothing old goes before the new has
taken its place in the open. **Each effect has one owner at each step:**

| Effect | 1 and 2, silent | 3, the pause | 4, live |
| --- | --- | --- | --- |
| Letters to the Mayor and the liaison | the four | nobody | the watcher |
| Proposals: deliver, remind, pass | the watchdog | the liaison's button alone | the watcher |
| Nudge and restart | the wake | nobody | the alarm |
| The present outside check | the watchdog | nobody; its owner pauses it | removed at step 5 |
| The alarm's own outside check | the alarm | the alarm | the alarm |
| Wheel entries | the wake | nobody | `wheel-entry` |
| Another project wrote | the liaison's watch | the liaison's watch | the watcher, once the liaison says its own is down |

1. **Silent, beside the four.** The watcher runs as an order and writes its
   letters to a file. It sends none and leaves proposals alone. The alarm runs
   from its timer, pings a new outside check of its own and writes what it would
   do. This lasts at least 3 days with a build in them.
   *What proves it:* every letter the four sent has its line in the file, or a
   written reason why it was not news. The Mayor reads the file once a day and
   marks each line that was no news to it.
2. **The drills**, in a throwaway city where they would disturb this one: a hand
   killed at its work, a hand waiting on a long command, a part without its
   label, an order failing three times, a build failing, a proposal nobody
   delivers, a lasting 404, a watcher switched off, a Mayor that takes no turn.
   The waiting hand, whose command runs for less than 12 hours, must not be told
   of at all; everything else once, to the right one. The silent days show only
   that the new sees what the old saw. The drills show that it sees what the old
   did not, and that a letter, a restart and a ring arrive, the ring by the
   proposals' path and by the alarm's. They also show that the standing list is
   printed at a restart and at a compaction. The operator is told before the
   rings.
3. **The pause.** It is not begun while a proposal is undelivered. One edit of
   the city's settings skips `wake-sweep`, `wake-closed`, `watchdog` and
   `benchmark`, takes out the overrides that name them, and adds `wheel-entry`,
   still silent, with the Wheel's two settings moved to it. `wake-doctor` is
   skipped only once the model programs are in force and their release check has
   told of a release in a drill. Until then it runs on, and a full scratch share
   may be told twice. An override that names a skipped order makes Gas City pass
   over every override after it. After a reload the outgoing dispatcher may
   finish the pass it is in, and the new one is put in place at the next pass,
   once the old has drained. So the first run of `wheel-entry` proves that the
   new dispatcher is in place. The run must say that it looked through the
   Wheel's record, since without its settings it would end well and have looked
   at nothing. The pause ends when it has said so and no old program is still
   running. That takes some minutes. The watcher goes on reading meanwhile and
   keeps what it finds.
   *What is accepted:* letters and nudges come some minutes late, and so does a
   proposal that falls due just then and that the liaison does not deliver
   itself. Two owners at once would ring, nudge and restart twice.
4. **Live.** A second edit lets the watcher, the alarm and `wheel-entry` act. A
   line in the silent file was seen by the program and by nobody it was meant
   for. So the first letter to each reader holds all that stands, and every
   answer that came since the pause began. A build that ended stands until
   something follows it, so the letter holds those that nothing has followed,
   and one already followed is no news. Those that the old reader had told are a
   repeat, and that is accepted, because nothing that only the new watcher saw
   is lost. `wheel-entry` takes over the Wheel's keys from the sweep's state,
   since the sweep did send those. The liaison is told and takes its own watch
   down that day. Then that case is switched on, and its first call covers every
   message the liaison has not marked read.
5. **The old goes.** After 7 days in which the Mayor and the liaison have relied
   on the two, each says so on the bead. `wake-doctor` and `capacity-meter` go
   only when the model programs are in force, their release check proven as
   above. The lines that name the old commands leave the procedures and
   instructions first, then the programs and their tests are removed.

**The way back**, until step 5, is the same in reverse with the same pause: the
new stop acting and end their runs, then the old orders are let run.

- *Finished builds:* the old reader's place in the log is set to the last event
  the watcher had told, which the watcher's state holds. So no build that
  ended meanwhile is lost, and none is told twice but in one case, which stays
  open: the old reader does not know which failures were told, so a build whose
  step had failed is told again when its root closes.
- *What stands:* the other old programs tell it once more, in one letter. That
  repeat is accepted, since the way back is taken only when something is wrong.
- *Proposals* carry their clock in their own metadata, which both read.
- *The liaison's watch* is started again before the watcher's case is switched
  off.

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
   reads a letter and forgets it without a restart is not reminded. It can ask
   for the list, and a city where nothing starts for 3 hours is told of.
6. **The harness's own state decides whether a session has stopped.** It is a
   file of Claude Code's or of Codex's and may change its form. Then the state is unknown: the
   watcher calls nobody stopped, the alarm restarts nobody, and the Mayor is
   told that this case cannot be judged. The builder first checks whether the
   harness offers the same state as a supported command.
7. **The proposals' clock is in the watcher.** A program of its own would be
   purer and would read the same beads again.
8. **A pause of some minutes at the swap, and no overlap.** Two owners at once
   would nudge, ring and tell twice.

## How to cut the building

Five parts. Parts 1, 2 and 3 do not wait for one another.

1. **The alarm**, with its unit and its outside check for the host's
   configuration. It is built against the form of the watcher's record above.
2. **The Wheel's order and the prompt command**, moved out of the wake.
3. **The watcher without proposals**, silent, with its record, the list and the
   start hook.
4. **The proposals' clock and the shared lock**, after part 3.
5. **The change-over**, after all four: the drills, the pause, the swap, the
   texts, and at the end the removal.

Part 5 brings the record of this decision as an ADR. It takes the place of ADR
0068 and of ADR 0035, and amends 0024, 0037, 0041, 0049, 0053 and 0055. The texts
that name the old programs change with it: the Mayor's instructions, the
liaison's prompt, `docs/reference.md`, `docs/delivery.md`, the ledger of
departures and the doctor's checks.

## What the review changed

Codex, on `gpt-6.2-sol`, read the design on 27 December, read-only. Its first
reading had twelve findings. The second found four of them settled, narrowed
eight and added two. The third found four of those ten settled, narrowed six and
added two. A fourth and a fifth took the answers and the Mayor's limit of 12
hours, and left small corrections. All were taken. The verdict on the final text
stands on the patch.

| Finding | What changed |
| --- | --- |
| 1. A skipped or blind watcher can look healthy | The alarm reads the watcher's own record and no longer `order.completed`. The log showed the finding true. An empty list is believed at the second run |
| 2. The alarm can restart a working Mayor and miss a stopped liaison | The harness's state replaces the terminal's picture. No restart in a turn, which a command the session waits for is part of; none for unread mail before a nudge has failed; none while someone types at the terminal; replies count as mail; the evidence is read again before a restart. The other of the two is told before the phone, unless it is stuck too or the mail fails |
| 3. The notice record can send twice or lose | The order of writing; memory by kind in place of one hour; and the gap, read by the same rules |
| 4. The proposals' clock omits inputs and leaves races | Closed proposals, today's rule of who answers, one lock for every sender, a fresh read before a send and a pass, and delivery with broken settings |
| 5. No single owner at the swap | The table of owners, a pause that ends on proof, an outside check of the alarm's own, and what crosses each way |
| 6. The quiet hand comes back | An unknown state is never called stopped, and a long turn or command only after 12 hours, as the Mayor chose. A piece whose session is gone is told whatever it waits for. One stop, one notice |
| 7. Readiness can miss its own incident | Every part the queue does not tie to a feature is told. A piece filed startable is told |
| 8. A public output can fail silently | Three routes to the liaison, and a success mark for what the bridge publishes |
| 9. The liaison's arrivals | An identity for each message, and times by the clock |
| 10. Live interfaces and measurable guards | `--json` stays, the restart procedure changes first, the guard of 90 seconds stays as it is, and the alarm has one limit with the ping last |
| 11. Acknowledged-crossings overstated | The section says that it acknowledges nothing |
| 12. The outside provider can fail | Said in the line between the two |
| 13. The Wheel's own letters had no owner | `wheel-entry` sends them |
| 14. The watcher's order could be held back by a slow store | `no_work_gate = true` |
| 15. The Wheel's settings could be lost at the swap | They move with the order, and its first run must say that it looked |
| 16. The swap would have ended the telling of new models | `wake-doctor` stays until the model programs are in force and their release check is proven |

Of its cuts, four were taken: the terminal's picture, any event as proof of a
living controller, the new measure of late orders, and a separate limit for
proposals in the alarm. The fifth, never to call a long turn or command stopped,
was taken in part. Its smaller budget was not, and the watcher has none now
([Size](#size)).

## What the building changed

The hand that built part 3 brought the Mayor its size, and on 28 December the
Mayor dropped demands that cost many lines and guarded little, confirmed two
readings and withdrew the watcher's limit: four demands before the elegance gate
was held, and five that the gate named.

- **Nothing starts** no longer asks for room on an account: that cost one more
  input and the city's table of models, to spare a letter in a spell that the
  Mayor sees on the card.
- **A letter is not proven to have gone out** before it is sent again: the worst
  it saves is one repeat after a crash.
- **The other projects' messages keep no state of their own:** what stands is
  already told once and forgotten when over.
- **Pool work has one rule for a lost piece, not two:** the second found almost
  nothing that the first did not, and Gas City brings a dead worker back by
  itself.
- **A letter to a closed session** no longer gets the recipient's new alias
  beside it: whoever reads the letter looks it up.
- **The listing of waits that name nothing** goes: a feature or part set aside so
  is told as work no list shows, and for a loose task a list by status answers at
  the weekly review.
- **One public output has a mark:** a second job that publishes brings its own
  change.
- **A supervisor that systemd restarted** is not told: it needs no act and the
  journal keeps the crash, while one that stays down stops the watcher and the
  alarm rings.
- **The free findings are not counted:** nobody acted on the number.
- **A hand a person works in** is not called stopped for being idle: it rests
  while the person does.
- **A build already followed** is not told when the watcher goes live: it is no
  news to its reader.
- **The watcher's size** has no limit: the figure was an estimate that no draft
  had tried.

The hand that carried the change-over brought two points to the Mayor, who
decided both on 30 December.

- **The mark of a public output is the song job's** and no longer the bridge's.
  It says that the job ran to its end: a run that stops on a fault mails the
  Mayor itself.
- **A run may take longer than 20 seconds** at the median, up to 30, for as long
  as the operator's other projects need the liaison's program: the limit protects
  the city's stores, and that program asks them nothing.

By the operator's decision of 28 December the Mayor watches the machines, so a
check that is down and a public output that is overdue go to the Mayor, and the
setting that listed the public checks is gone.
