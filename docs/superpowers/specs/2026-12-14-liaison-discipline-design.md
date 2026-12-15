# Liaison discipline: design

Date: 2026-12-14. Slug: `liaison-discipline`. Home: weforge-method, the WeForge
pack, which holds the liaison's prompt, its skills, the Mayor's text and the
pack's commands. How this spec was made, reviewed and approved is in
[The record](#the-record), at the end.

An approver can check the design from six parts: the three that open it,
[The nine losses](#the-nine-losses),
[What the operator decided](#what-the-operator-decided) and
[Answered from silence](#answered-from-silence). The sections between are the
planner's detail.

## The problem

The liaison generates instructions, proposals and the state of the work from
whatever its context happens to hold. That context goes wrong in two ways.

It is **thin** when too little has been read: a name stands in for the thing, a
summary for the source. It is **fragmented** when too much has been read and
much of it is not needed, so that a nearby thing is taken for the one in hand.

The liaison cannot feel either state, so what it produces reads as sound to it
and to its reader. Under load the context thins further, and the liaison
narrows to one thing instead of holding the whole.

Three forms are on record: instructions given on things that were never
opened; proposals generated on thin context; and threads lost when orders came
fast, where "one thing at a time" was kept as a rule and its premise, that the
liaison holds the whole, was dropped.

## Intent

The liaison works so that what it produces rests on context it has checked, and
the whole of what is in motion lives outside its context.

The operator's resolution names four things the design must deliver: a check of
the liaison's own context before it produces anything; first-class task
management for the liaison, where an item ends only by being closed and never by
a rewrite; each thread taken up singly from its record; and fresh starts used
strategically, which are the liaison's to choose.

## The logic

The liaison cannot feel thin or fragmented context. So a remedy that asks it to
notice its own state is carried out by the same context that failed. The remedy
here changes what a product is made from: a record opened for it now, in place
of what the session happens to hold. The four parts of the resolution are then
one mechanism:

1. **The whole lives in a store, as items.** Whatever is in motion and will
   outlast the turn is an item in a store of the liaison's own. An item ends
   only by a
   close that says why, so no rewrite can drop one.
2. **Taking an item up is the check.** A product is made by opening the item's
   record and the things it points at, as they stand now. The check is one
   question, "what does this rest on, and have I opened it now?", and it is
   answered by an act whose result can be seen: what was opened, and what could
   not be.
3. **A fresh start is cheap and narrow.** Because the whole is in the store and
   a take-up reads one item, a new session begins from one item and not from a
   restatement of everything. So a fresh start can be chosen wherever the
   evidence shows load.
4. **What a session reliably gets wrong comes from a tool.** The count of what
   is in motion, the evidence of the session's own load and every stamp reach
   the session from a command, shown to it at each prompt or written by the
   command itself.

The fourth point rests on an observation made during this brainstorm. The
liaison and the hand that wrote this spec each put times of their own invention
at the head of their records, repeatedly, while the current time was shown to
each at every prompt. Information shown to a session helps it hold the whole. It
is not enough for an exact fact, which a session generates past.

### What the mechanism does not do

The mechanism moves four things out of the session: holding the whole, opening
what the stores hold when a product is made from it and naming what it could
not open, the evidence of load, and the stamps. It leaves these to the
liaison's judgment, and a loss can still begin at any of them:

- seeing that an arrival will outlast the turn, and capturing it;
- pointing an item at the right things, and matching a later arrival to the
  item it belongs to;
- opening what the command named as not opened, and judging that what was
  opened is enough and still current;
- deciding that a product rests on nothing outside the conversation;
- closing an item only when it has ended;
- choosing when to start afresh.

The programs this change adds are tested. The passages it adds to the prompt
direct the liaison and are checked only by their wording; whether a running
liaison follows them is not something this change can test.

[The nine losses](#the-nine-losses) shows where each recorded loss falls
against this line.

## Terms

- **Item:** one thing in motion that is the liaison's to carry to its end. A
  bead in the liaison's store.
- **The liaison's store:** a store of beads that is the liaison's own, with its
  own prefix, separate from the city's store and from every rig's. "The store",
  unqualified, means this one.
- **The item command:** the pack's one command for items, and the one way the
  liaison reads and writes its store.
- **Take up:** to put an item in hand, which opens its record and what it
  points at.
- **In hand:** the item being worked now.
- **The status line:** one line of information shown to the liaison's session
  at each prompt.
- **Product:** anything of the liaison's that crosses to another or stands as a
  record, and rests on a thing outside the conversation.
- **Opened:** read as the thing itself in the take-up a product is made from,
  identified exactly, with what it was for still holding.
  [The check](#the-check-is-the-take-up) gives the three senses.
- **The note:** the mail the liaison now sends itself at each pause, which a
  start reads. This design removes it. The notebook and its notes are another
  thing and stay as they are.

## The design

### The item

An item is a bead in a store of the liaison's own, which has its own prefix
and is separate from the city's store and from every rig's. This is the
operator's decision of 2026-12-14, a correction to the first form of this
design, which kept items in the city's store under a label. Their reason:
separation by construction in place of a filter that three programs must each
keep, and a task manager that is the liaison's own.

**An item is never taken for the city's work**, because nothing that reads the
city's work reads the liaison's store. Three programs read the city's and the
rigs' stores for work: the capacity card, the wake's sweep, and the hook by
which a session claims a bead. None of them is given the liaison's store, and
a test holds each. Two programs read it: the item command, and the one case of
the sweep described next. An item is not the plan. The Mayor files the plan's
work so that one session knows what was added to the plan; the liaison's items
are outside that rule by its reason, and the prompt says so.

**The fallback.** Every store in the city today belongs to a rig with a
repository. Where the plan finds that a store of the liaison's own cannot be
made, items are beads of the city's store under one label that marks them as
the liaison's. Each of the three programs then leaves an item out, in the shape
it is actually stored in, and a test holds each. Everything else in this design
is the same in either case.

**An item's own due time opens a turn.** The liaison takes turns only when the
operator speaks or mail arrives, so without a call an item can pass its due
time unseen. As the pack stands, the wake's sweep tells the Mayor of any open
or blocked bead of the city's or a rig's whose due date has come. The sweep
gains one case that reads the liaison's store: for an item that is queued or
waiting on another and whose due time has come, it mails the liaison, with a
notification, by the
path and within the bounds its dated checks already have: the mail is keyed by
the item and its due time in the liaison's mailbox, it may be sent a run or
more after the due time, and a repeat is suppressed as that path suppresses
one. An item in hand or closed is mailed to no one. The mail names the item by
its title alone. A due time is therefore the moment from which the liaison is
called, and is set ahead of any hard deadline. The mail opens a turn; the item
then takes its place in [the order](#with-the-operator) by rule 3 where it
comes to the operator, and is the liaison's own work where it does not. Where
no liaison runs, the sweep tells the Mayor, as for any dated check. Every
dated check of the city's and the rigs' goes to the Mayor as before. The sweep calls only for an item's own
due time: a deadline the item reads from a bead it points at is shown in the
list and the status line, and the program that already watches that bead goes
on watching it.

An item holds only what the order and the take-up need:

- a title in public terms;
- whom it comes to: the operator, or the liaison alone;
- a priority;
- a due time of its own, only where nothing the item points at already holds
  one. Where it points at a bead that carries a deadline, the item command
  reads the deadline from that bead, at the place the pack's programs read it,
  whenever the item is listed or taken up. The item then carries no copy that
  can go stale. Where more than one deadline applies, the earliest governs;
- what it points at: the beads, mails, changes, files or sessions that are the
  thing itself, by exact identity copied from a tool's output and never by a
  name of the liaison's for them. A file is pointed at by its path and the
  version it had;
- its record, the bead's comments: what arrived and from whom, and each change
  in where the item stands for the liaison.

An item points and does not restate. The substance stays on what it points at,
so that the item does not become a second record of the bead it serves.

**An item whose subject is private** holds less. The city's store is public,
and this design does not rest on the liaison's store being read by no one else.
A pointer, a comment or a close reason can disclose a subject as surely as a
title. So such an item holds a neutral handle as its title (a word that says
nothing of the matter), whom it comes to, a priority, its state, and a due time
where the time itself discloses nothing. It holds nothing else: no pointer, and
no line of record beyond that it was taken up, set down, waiting or closed. The
handle is coined for the item and then written into the operator's own record;
it is never an identifier taken from that record. The matter, its pointers, on
whom the item waits, why it closed and the operator's words live in that record
under the handle.

That limit holds for every act of the item command on such an item. A wait is
recorded as waiting, without on whom. A close is recorded as closed, with no
reason beyond that it ended. An arrival is recorded as an arrival and nothing
of what arrived, and that line is what allows the mail to be marked read.

Where a session cannot reach that record, or the city has none, the store
guarantees only that something of the operator's is open. The liaison then
tells the operator that it holds an item it cannot open, and takes it up from
them; what they no longer hold is lost, and the design says so and does not
cover it. The liaison produces nothing on such an item from memory.

An item is in one of four states: **queued**, waiting its turn; **in hand**;
**waiting on another**, which says on whom and since when; and **closed**, with
a reason. An item that is not closed is open. An item is never deleted and
never ends by being reworded. At most one item that comes to the operator is in
hand at a time, and at most one of the liaison's own.

The kinds of thing the liaison carries (a thread the operator is shaping,
something owed to them, an account owed, something out with the Mayor or a
hand, a proposal with a deadline, a session of the operator's to follow) are
not encoded. They differ in whom the item comes to, whether it waits on
another, and what it points at, and those are what an item holds.

### The item command

| Act | What it does |
| --- | --- |
| Capture | Makes an item from a title and what it points at. |
| Take up | Puts the item in hand and prints its record whole. It opens what the item points at where the city's or a rig's store holds it (a bead, a mail) as it stands now, reports a file whose content differs from the version recorded, and names each thing it did not open, which the liaison then opens itself. |
| Note | Adds a line to the item's record. |
| Change | Adds or removes something the item points at, changes its priority, its due time or whom it comes to, or returns a waiting item to queued, and records the change. |
| Set down | Returns the item in hand to queued or to waiting on another, with a line of where it stands. |
| Close | Ends the item with a reason. |
| List | Prints every open item: those in hand, then those queued, then those waiting on another with how long each has waited. For each it prints the title, whom it comes to, the priority, the due time and the state, and nothing of the item's record. It marks the item that comes to the operator and was most recently in hand, which at a start is the thing the operator was in the middle of. An item that waits on a bead which has since closed is marked, listed among the queued and may be taken up as one of them. It ends with the session's load. |

The list puts first the queued items that are overdue or due within a day, by
due time, and then the remaining queued items by priority and age. That is the part of
[the order](#with-the-operator) the store can know. The rest of the order is
the liaison's, from the conversation.

Every stamp the command writes (when an item was captured, taken up, set down,
changed or closed) is read from the clock by the command. A time the liaison
supplies, such as a due time, is a fact about something else and follows
[the rule for exact facts](#the-check-is-the-take-up).

An act that fails before it writes says so, exits with an error and changes
nothing. An act that wrote and whose result never reached the session is
settled by running it again: the second run finds the first's effect and
repeats none of it. The liaison runs a failed act again before the turn ends,
and tells the operator where the store cannot be reached.
An item's guarantees hold for what the item command does. The store's own
commands can still alter a bead, and the liaison uses the item command alone
for its items.

The Mayor and the operator can read the same items in the liaison's store that
the command shows; there is one place an item lives. The operator is never asked to tend the list. They can read it whenever
they like, and they can always say that a thing is now.

### The status line

At each prompt that opens a turn in the liaison's session, whether the operator
spoke, mail arrived or a nudge came, one line says:

- what is in hand;
- how many items are queued and how many wait on another;
- which items are due within a day, and when: the titles of at most three,
  then a count of the rest;
- the session's load: when the session began, how many different items it has
  taken up since, and how many times it has been compacted since.

The status line holds counts, what is in hand and the titles of what is due,
never the matter of the other items. Printing the list each turn would put
every thread into the context each turn, which is the fragmented context the
problem names. The line is information. It asks for nothing and adds no act to
a turn. It is printed in no other session.

Where the store cannot be read in the time the line is allowed, the line says
that the items could not be read, and where the load cannot be read it says
that of the load. It never prints an empty count for something it did not read,
since that would look like a whole with nothing in it.

The load it shows is partial evidence. A count of items taken up misses one
large reading done outside any item, and it is still a reading the session
cannot make of itself.

### Working with items

The prompt gains one section that states the logic and these five passages,
each with its reason. The item command's use is in a skill. No passage is a
list to walk each turn: capture and the end-of-turn record apply only when
something will outlast the turn or has moved, and the check only when a product
rests on a thing.

#### Capture

Before a turn ends, whatever will outlast it is an item. An arrival that needs
nothing of the liaison is read and makes no item, and so does one finished in
the turn it arrived. Otherwise the store would fill with closed items that were
never in motion, and the list would stop being the whole.

A mail that leaves something in motion is marked read only after that arrival
is on an item's record, a new item's or an existing one's, since unread mail is
shown again at each prompt and is the one record of the arrival until then.

When the operator's own message opens more than one thread, the threads that
will wait are captured before the one taken up is answered, so that their
capture does not depend on a context the answer has since filled. The reply
then answers one thread and ends with one line naming where each of the others
landed. That line names and asks nothing, so the reply still carries one
thread. It appears in no other case: mail and the liaison's own work are not
the operator's to track.

#### The check is the take-up

Whatever crosses or stands as a record, and rests on a thing outside the
conversation, is made from that thing opened, with the one exception given
below for a thing that cannot be opened. That covers a mail, a handover or
brief, a record on a bead, a proposal or choice put to the operator, an account
of where the work stands, and a reply to the operator that names a thing,
offers it or says it is done.

Opened means three things:

- the thing itself is read in the take-up the product is made from. Its name, a
  summary of it, and a reading earlier in the session are not the thing;
- it is the one meant, by its exact identity;
- what it was for still holds: who made it, when, and what the operator last
  said of it.

For an item, taking it up does the first for what the stores hold and names
the rest; the liaison opens what was named. The second and third are read from
the item's record and from the thing. Where another session holds the thing, a
hand with the live system in front of it, that session's answer to a question
put now is the thing opened, for what that session can see.

Where a thing cannot be opened, what follows depends on what the product asks
of its reader:

- A product that asks another to act, or answers them, is not made on a thing
  that was not opened: an instruction or an answer to the city (a mail that
  asks the Mayor to act, a handover, a brief, an answer on a proposal's bead),
  and whatever the operator is asked to choose or to do. The liaison opens the
  thing, asks the session that holds it, or waits. These are the products acted
  on before anyone checks them.
- A product that reports and asks nothing (an account of where the work
  stands, a mail of a fact the liaison noticed) may go, and says what it rests
  on in place of the thing: a name, a summary, another session's reading. A
  subagent's report of what it read is such a reading and not the thing
  opened.

A product that rests on things opened says nothing about it.

Conversation that rests on nothing outside it (thinking with the operator, a
question, an agreement) is not held to the check, and the question costs
nothing there. That exception holds for the conversation the session actually
has. After a compaction, what came before is a summary. So the item in hand is
taken up again, and a reply or record that rests on what the operator said
before the compaction reads their words where they were recorded. Where their
words were recorded nowhere, the summary is what the product rests on, and the
rule above applies to it: a product that asks another to act waits for the
operator's answer to the question put again.

An exact fact (a time, a date, an id, a count) is copied from a tool's output
in the turn it is written, and never written from the session's sense of it.
Where a record's form asks for a date, as a standing decision's first line
does, the date is copied from the clock. The liaison adds no time of its own to
the head of a record its store already stamps.

#### With the operator

A reply to the operator carries one thread. This is the operator's decision of
2026-12-13: a reply that carries two things asks for two responses at once.
Which thread comes next is the liaison's choice, in this order:

1. what the operator says is now;
2. the thing the operator is in the middle of;
3. an item whose deadline would otherwise pass;
4. an item the city is stopped on that only the operator can clear;
5. the rest, by what unblocks most, then priority, then age.

Rules 1, 2 and 4 and "what unblocks most" are read from the conversation and
are the liaison's judgment. The list gives rule 3, where a deadline that would
otherwise pass is one within a day, and the rest of rule 5.

Asked where things stand, the liaison prints the list and answers from it. That
account is the reply's one thread.

#### The liaison's own work

The liaison is a single server. It serves one item at a time and makes each
product, whether a mail, a record or a choice put to the operator, from the
opened record of that item. Threads that share one context thin and fragment
it, and the resulting errors are costly to those who act on its products.

The liaison is work-conserving. When it closes or sets down an item, it takes
up the next one it can act on. A turn ends only when every remaining item
waits for something that will wake the liaison: the operator's reply, a mail
or an item's due time. The liaison runs when the operator speaks or mail
arrives, and the sweep mails it when an item comes due. Leaving actionable
work for another turn leaves it stalled until something outside wakes it.
The operator is answered first, one matter per reply, because their attention
is serial. The liaison handles its own items separately from that reply.

Where such an item needs the reading of a matter other than the one in hand, it
may be done in a context of its own, so that its matter does not enter the
session that is with the operator. A subagent reads and drafts. It writes
nothing to any store and sends nothing. What it returns names what it opened,
and that list is the subagent's own report, so a product sent on its return
says that it rests on that reading. A product that asks another to act is
held to the rule above: the liaison first opens the thing itself, or asks the
session that holds it.

#### The record at the end of a turn

At the end of a turn in which an item moved, its record says where it stands,
by a note, a change, a set down or a close. This takes the place of the note at
each pause and keeps its bound: an end nobody called costs at most the turn in
flight, where the writes of the turns before it succeeded. An item waiting on
another shows how long it has waited, so that a wait gone stale is seen in the
list.

### Fresh starts

A fresh start is the liaison's to choose and to take without asking. This is
the operator's standing decision of 2026-12-14: choosing the moment belongs to
the one who can see its own context, and asking would put a gate on the
operator. The operator may still call the command.

The prompt reserves the start and close of a session to the Mayor. The
liaison's request to the controller that its own session restart is not a
dispatch: it starts no work and closes no other session. The prompt says so,
and the exception reaches nothing else.

A fresh start is taken only at a boundary, with no item in hand. The item in
hand is closed or set down first, its record saying where it stands. The
`fresh-start` skill's one command line runs the item command's check that
nothing is in hand and requests the restart only when that check passes. The
check fails where the store cannot be read. A start in the middle of an item is
where a thread is lost.

The liaison chooses from the evidence the status line shows: the session has
been compacted; it has taken up several items since it began; or a heavy
product comes next, such as a handover or a proposal to the operator, after
other work. The evidence informs a choice and fires nothing.

Where a conversation with the operator is under way, the liaison tells them in
one line before it goes.

**The charter.** A person's own pack may give the liaison a charter, which
opens its prompt and comes before it. The charter is outside this change. A
charter that says the liaison asks before a fresh start stands against the
prompt this change writes until its owner brings it into line. In the city this
change is made for, the operator adopted new charter wording on fresh starts on
2026-12-14, to be delivered with or before this change, so that there is no
interval in which the charter says the liaison asks and the prompt says it
takes.

### A start

A start reads the notebook's index, as now, and then the list. A city has one
liaison, so an item found in hand at a start was left by a session that has
ended. The start returns each such item to queued, with a line that it was left
in hand, since what the ended session held of it is gone. It then takes up one
item, by the order, where one is queued, and waits for the operator where none
is. Where the list cannot be read, the start says so to the operator and takes
up nothing. Its first line to the operator says that it is back and what it
took up. It reads no note and writes none.

A fresh start helps only when what it begins from is narrow. In the heaviest
stretch on record, six liaison sessions each began from a note that by then
restated about fifteen threads, and losses went on across those starts. The
record does not show which starts helped. The liaison's reading is that each
start emptied the context and the note carried the whole load back into it.
The list gives a start the titles and states of what is open, and the take-up
gives it the matter of one item.

### Before a delivery or a planned restart

The Mayor mails the liaison before a delivery or a restart that will restart
it, and goes ahead on the liaison's answer. The liaison sets down the item in
hand and answers. Where a conversation with the operator is under way, it tells
them first, as now. A turn that opens between the answer and the restart is
covered by the bound every turn has: its items' records are written before it
ends, and an end inside it costs that turn. This is the Mayor's direct exchange
with the liaison before the act; its broadcast to every session, which waits on
no answer, is as it was. The Mayor's text and the liaison's prompt both say this in place of the
wait for the note to be current.

## What changes in the texts

**What goes.**

- In `agents/liaison/prompt.template.md`: the passage on the note at each
  pause; the row of the table that sends what is in motion to the note; the
  sentence that the two commands are the operator's to call; the reading of the
  note and the writing of a first note at a start, with the first line that says
  the last session left nothing; and the wait for the note to be current before
  a delivery or a planned restart.
- In `skills/leave-note/SKILL.md`: the sections `Keeping the note` and `When
  the note stands`, with the file that holds the note's id, and every sentence
  of the introduction and of step 4 that refers to them.
- In `template-fragments/weforge-method-mayor.template.md`, which this
  repository holds: the Mayor's wait for the liaison's answer that its note is
  current.
- In `docs/upstream/departures.md`: the entry for the liaison's note, rewritten
  to what still departs from upstream, which is that the liaison's fresh start
  is a command of its own, with the reason and the retirement that belong to
  that departure.

**What stays, changed.**

- `leave-note` stays the operator's command for the longer goodbye and keeps
  its name, since it is a command they know. Its guard on the session's alias,
  its record of decisions and intent and the notebook's pass stay. Its look
  over the conversation for anything in motion that is not yet an item comes
  before the marking of handled mail, which comes last.
- `fresh-start` becomes the liaison's to take, with its check that no item is
  in hand, and stays a command the operator may call.
- `skills/notebook/SKILL.md` changes only where it names the leave-note as the
  place for what is in motion, and where it orders the reading at a start. Its
  reading after a compaction, its reading before three acts and what it tells
  the operator at a start all stay.
- `skills/handover/SKILL.md` does not change.

**What comes.**

- One section of the liaison's prompt: the logic, the five passages under
  [Working with items](#working-with-items), the passage on fresh starts with
  its exception, and one sentence that the liaison's items are not the plan.
- One skill for the item command.
- The liaison's store, the item command with its help, and the status line.
- The sweep's new case for an item's due time.
- An ADR for the decision that the liaison's items are beads of a store of its
  own behind one command, that the sweep reads that store to call the liaison,
  and that the note is removed. It says how it stands beside ADR 0029, which gives both
  of the liaison's commands to the operator and has one of them write the note,
  ADR 0033 on a session's continuity and ADR 0037 on dated checks, and amends
  or supersedes what it changes in them. The lines of `README.md`, `skills/README.md` and `docs/roadmap.md` that
  describe the two commands and the note, and the description in the sweep's
  order.

## Delivery

The charter wording the operator adopted is delivered with or before this
change. That delivery is not this change's to make.

When the change is delivered, every thread of the liaison's last note is an
item or is closed, once, and nothing in the prompt or a skill refers to the
note. The deploy's record lists each thread of that note beside the item made
for it or the reason none was made, so that the move can be checked and run
again without making an item twice. The note moved is the one that stood when
the last session on the old text ended. A thread whose subject is private is
given a handle at the move where it has none, and the record lists it by that
handle alone. How the move
is done belongs to the deploy.

## The nine losses

The liaison named nine losses from the record of 2026-12-13 and 2026-12-14. Each
is set against the mechanism, so that the design can be checked by reading nine
cases. One is caught by the mechanism alone. Five are caught only where the
liaison did its part, which the table names and which the mechanism does not
force. Two are not caught. One is caught in part.

| Loss | Where its record was | Against the mechanism |
| --- | --- | --- |
| 1. A draft the operator had rejected was put to them as one they had liked, and published. | The note carried the draft by a name; the rejection was only in the conversation. | **On a condition.** The item points at the draft by path and version, and a choice put to the operator is not sent on a thing that was not opened, so the offer is made by taking the item up. That shows the rejection only where it was recorded, on the item or on something the item points at, in the turn it was said. A changed file is reported at take-up, which shows neither approval nor rejection; the liaison then reads the file and judges which version the rejection was of. |
| 2. A workshop's finished output never reached the operator. | The output on disk; nothing in the liaison's tracking. | **On a condition.** Work sent out is an item waiting on another, counted at every prompt and listed with how long it has waited, and it ends only by a close. Nothing discovers the output by itself: the liaison must match the hand's mail to the item when it arrives, and close the item only when the result has been brought to the operator. |
| 3. A hand's "done" was carried as the operator's, and their session was closed while they worked in it. | The hand's mail; that the operator was in the session was recorded nowhere. | **On a condition.** Where the liaison knows the operator is working in a session, that is an item pointing at the session, open until the operator says they have left it. A mail that asks the Mayor to close the session is an instruction to the city, so it is made by taking that item up, which is the record that the operator is in the session, and by opening the hand's report, which shows who wrote "done". The liaison must then act on both. Not caught where the operator enters a session the liaison was never told of, or where the "done" is passed on as a fact with no request. |
| 4. Hows the operator spoke were carried into a brief as requirements. | The conversation only. | **Not caught.** This is a matter of what crosses, which the boundary's test and `crossing-discipline` govern. Opening a source does not decide which of its words bind. |
| 5. The operator was pointed back to a session by a name of the liaison's, and went to another. | Nowhere; the session's identity was never written. | **On a condition.** Where the item was captured with the session's exact identity, copied from a tool's output, the reply that points the operator back asks them to do something, so it is made by taking the item up, and the identity in the reply is copied from the item's record in that turn. The item command opens no session, so the identity is as good as its capture, and nothing checks that the operator reaches the session meant. |
| 6. A setting made for one brainstorm stood past its reason. | The setting and its bead; the end of its reason was in nobody's tracking. | **On a condition.** Where the liaison saw at capture that the decision had an end, "undo this when the brainstorm ends" is an item waiting on the brainstorm's bead, and the list marks it and lists it with the queued once that bead has closed. Not caught where nobody saw then that it had an end, and the mark is seen only at a turn in which the list is read. |
| 7. An item of the note was dropped by a rewrite, and cannot now be named. | The note, which a rewrite emptied. | **Caught**, for whatever was captured. The item command ends an item only by a close, and deletes none. |
| 8. The operator's delegation of fresh starts was not followed for four days. | A place that carries no authority, which the prompt outranked. | **Not caught.** A decision of the operator's was kept where it does not bind, which the existing rule on standing decisions governs. This change removes the prompt's sentence to the contrary; a charter that says otherwise is its owner's to bring into line. |
| 9. Times the liaison guessed went onto a bead as a record. | The bead, wrong when written. | **In part.** The item command writes its own stamps from the clock. Every other time, on an item or elsewhere, is held by a rule and not a mechanism: an exact fact is copied from a tool's output in the turn it is written. |

## Tests

- The item command, against a store in a fixture: each act; the list's
  sections and sort; one item of the operator's and one of the liaison's in
  hand at a time; no deletion; a deadline read from the bead pointed at; a
  changed file reported at take-up; each thing not opened named; an item
  waiting on a closed bead marked; every stamp taken from an injected clock; a
  failed act changing nothing and safe to run again.
- A private item: after each act, a wait, an arrival and a close among them,
  the stored bead holds only the fields a private item may hold, with no
  pointer, no party waited on and no reason, and the sweep's mail names it by
  the handle.
- Isolation: with items of every state in the liaison's store, some with due
  times, the capacity card, the sweep's cases for the city's work and a
  session's claim each see none of them. Under the fallback, the same three
  against an item in its stored shape in the city's store.
- The sweep's case for the liaison's store: it mails the liaison when a queued
  or waiting item's due time comes, no one for an item in hand or closed, and
  the Mayor where no liaison runs; over repeated runs it sends no second mail
  while the first is open; and every dated check of the city's goes to the
  Mayor as before.
- The status line: printed in the liaison's session alone; at most three due
  titles; nothing of any other item's matter; an unreadable store and an
  unreadable load each said as unreadable; the load reset at a new session.
- The `fresh-start` command line: no restart requested while an item is in
  hand, or while the store cannot be read.
- The item command at a start, in four cases, each with its outcome: nothing
  queued (nothing to take up); only items waiting on another (nothing to take
  up, except one whose bead has closed, which is listed among the queued); one
  or two
  items left in hand (each returned to queued with its line); and a store that
  cannot be read (an error, and nothing changed).
- An act that fails before it writes: nothing changed. A capture and a note
  each run again after a lost result: one item, one line.
- The texts: the prompt and each skill this change alters or adds, by the
  phrases they must and must not hold. The assertions in `tests/skills.rs` and
  `tests/liaison.rs` that require the note are replaced; those on the alias
  guard, the notebook's pass and the commands' names stay.
- `nix flake check` passes.

## Approaches

Three approaches were weighed. They differ in how much is held outside the
liaison's context.

1. **Words and the store.** The prompt gains the logic, and a skill gives the
   store's own commands for an item. Nothing else is built. The liaison orders
   the list and reads its own load itself, at the moment the problem says it
   narrows. Not chosen for that reason.
2. **One command over a store, and the status shown each turn.** Chosen. The
   list's sort, the session's load and every stamp are produced by the command,
   and the count of what is in motion reaches the session at each prompt
   without being asked for. It costs a command, a line per prompt and a change
   to the sweep, and adds no act to a turn.
3. **A context for each item.** Every item, the operator's threads included, is
   worked by a subagent started from the item's record. No context ever holds
   two threads, but every reply to the operator would rest on a subagent's
   summary in place of the source, which is the thin context the problem names.
   Not chosen.

Four places for the items were weighed. The city's store under a label gives
open and close, priority and due times without building anything, but every
program that reads the city's work must then be kept from taking an item for
work. A store of the liaison's own gives the same machinery with the
separation made by construction, and is the operator's choice. A private store
of files beside the notebook would let an item say anything, but its open and
close, priority and due times would have to be built. The operator's own record
would let the operator reorder the items where they work, but a city need not
have such a tool, a session cannot always reach it, and it is the operator's
place for shaping.

## What the operator decided

- The problem and the four parts of its resolution, agreed with the liaison on
  2026-12-14.
- Fresh starts are the liaison's to choose and take without asking (standing
  decision, 2026-12-14). Reason: choosing the moment belongs to the one who can
  see its own context, and asking would put a gate on the operator.
- One thread to a reply, the liaison choosing which comes next (2026-12-13).
  Reason: a reply that carries two things asks for two responses at once.
- The liaison is to have a queue of its own, sensitive to priority and run by a
  few simple rules (the principles of this change's brief, 2026-12-14). Reason:
  so that the liaison queues threads instead of juggling them.
- The liaison tells the operator in one line before it goes (charter wording
  approved 2026-12-14). No reason is on the record this spec was written from.
- The operator approves this spec, in place of the liaison's approval. Reason:
  the change rewrites the liaison's own rules, so their approval is the review
  against drift.
- The liaison's items live in a store of the liaison's own, with its own
  prefix, separate from the city's store; the label in the city's store is the
  fallback where the plan finds such a store cannot be made (2026-12-14, with
  their approval of this spec). Reason: separation by construction in place of
  a filter that three programs must each keep, so that nothing that reads the
  city's work sees an item and only the sweep that calls the liaison reads its
  store; and it is the liaison's own task manager.
- The charter wording on fresh starts is adopted, to be delivered with or
  before this change (2026-12-14). Reason: so that there is no interval in
  which the charter says the liaison asks and the prompt says it takes.

## Answered from silence

The operator said nothing on these points. Each answer is the liaison's as
envoy unless marked otherwise. Those the operator is likeliest to want to
correct come first.

1. "Before it produces anything" is reconciled with "no checklist each turn" by
   making the check one question that costs nothing where a reply rests on
   nothing outside the conversation. The operator's word was "anything".
2. The one line naming where each thread landed appears only when the
   operator's own message opened more than one thread.
3. In the order, rule 4 is narrowed to what only the operator can clear, and
   rule 5 goes by what unblocks most, then priority, then age.
4. Only what will outlast the turn is captured as an item.
5. An item whose subject is private carries a neutral handle, and its matter
   lives in the operator's own record under the same handle. From the review:
   such an item holds no pointer and no record beyond its state, and where the
   record cannot be reached the liaison takes the item up from the operator.
6. The liaison serves one item at a time and makes each product from that
   item's opened record, because threads sharing a context raise the rate of
   costly errors. It keeps taking up actionable items within the turn, because
   only an outside event opens another turn. It answers the operator one
   matter per reply, because their attention is serial (2026-12-14).
7. From the review: a product that asks another to act, or answers them (an
   instruction or an answer to the city, and whatever the operator is asked to
   choose or to do), is not made on a thing that was not opened. A product
   that reports and asks nothing may say what it rests on instead.
8. From the review: the wake's sweep mails the liaison when an item's own due
   time comes, so that a due time opens a turn.
9. The list is the liaison's to keep and order. The operator is not asked to
   tend it and can read it at will.
10. "Opened" includes the thing's state now: that it is the one meant, and that
    what it was for still holds.
11. Thin context and load are read from evidence outside the session, and that
    evidence informs a choice of fresh start and fires nothing.
12. A fresh start is never taken inside an item, and the new session's first
    line says that it is back and what it took up.
13. The liaison's items are outside the rule that the Mayor files work, and its
    own restart is outside the rule that a session's start is the Mayor's, each
    by that rule's reason.
14. The status line carries counts and what is in hand and never the list.
15. A subagent may read and draft, and what it returns names what it opened.
    From the review: it writes nothing to any store and sends nothing, and its
    report is a reading and not the thing opened.
16. A file is pointed at by path and version; a deadline is read from the bead
    that holds it; an item points and does not restate.
17. After a compaction, the item in hand is taken up again and the operator's
    earlier words are read where they were recorded.
18. The nine losses are this spec's test, with a loss not caught said plainly.
19. The hand's: an exact fact is copied from a tool's output in the turn it is
    written, and the command writes its own stamps.
20. The hand's: `leave-note` keeps its name, and the `fresh-start` command line
    requests no restart while an item is in hand.
21. From the review: a start returns every item it finds in hand to queued.
22. The hand's: the limit on an item whose subject is private holds in the
    liaison's own store as it would in the city's, since the design does not
    rest on that store being read by no one else.

## Open

One thing is the operator's to say, and the design does not rest on the answer.
What their window does when the liaison restarts is not known: whether it
carries on into the new session or must be opened again. The liaison has asked
them. Where a conversation with them is under way, the line before a fresh
start is given in either case. If the window must be opened again, that line is
where the liaison says so, and nothing else in the design changes.

## Left to the plan

How the liaison's store is made: where it lives, its prefix, how the item
command and the sweep reach it, whether it is published anywhere, and whether
the city's machinery can hold a store that belongs to no rig; and, where it
cannot, the fallback. How an item's fields and four states are stored on a
bead. The names and flags of the item command's
acts and of its skill. How the session's start and its compactions are read.
How the status line reaches the liaison's session under each harness the pack
supports, the time it is allowed, and what is shown when the harness's own hook
runs out of time. How an act that ended without a result is made safe to run
again. How long a title may be. The ADR's
number. Whether a text of weforge-commons describes the note, in which case the
change cites the record there or proposes one.

## Non-goals

The wording of `crossing-discipline`, which governs what crosses. The charter
of a person's own pack. Any change to how the Mayor files or dispatches work.

## The record

Written on 2026-12-14 by the hand `liaison-discipline`, from an envoy
brainstorm. The liaison sat in the operator's chair and approved the design in
three parts. The problem and the four parts of its resolution are the
operator's.

Reviewed three times on 2026-12-14 by a model of another family: Codex, in
read-only mode, whose own record of each run shows the model `gpt-6.2-sol`, at
medium reasoning effort for the first two and high for the third. The first review found the design's central claim
overstated, five of the nine verdicts stronger than the mechanism supported,
and gaps in the private item, in failed writes, in the restart's authority, in
the item's isolation from the city's work, in the status line's behavior on
failure and in the queue's states. The second, of the revision, found each of
those partly settled and asked for firmer contracts on the same points: what
makes an arrival recorded, what a private item's acts may write, which
instruction governs a fresh start before the charter is adopted, what counts
as opened and for which products, whom the sweep calls and when, how the list
and the order agree, and which texts and ADRs the change touches.

The third review was narrow, of the revision to the second alone. It found
that revision's new passages at odds with older ones in eight places: a private
item's acts, the two classes of product, the sweep's timing, what a start may
take up, the charter in the interval, three of the verdicts, the tests'
outcomes, and the texts and ADRs named.

This text was revised to all three. The limits are stated under
[What the mechanism does not do](#what-the-mechanism-does-not-do), the verdicts
are restated, and what a review raised is answered in the section it concerns
or named under [Open](#open) or [Left to the plan](#left-to-the-plan). The
revision to the third review has not itself been reviewed. The points the
reviews added that no word of the operator's covers are marked "From the
review" under [Answered from silence](#answered-from-silence).

The operator approved this spec on 2026-12-14, as it stood after the second
review, with one correction: the liaison's items live in a store of the
liaison's own. The same day they adopted the charter wording on fresh starts.
This text carries that correction and that adoption, and the changes made to
the third review, which they had not yet read when they approved. The liaison
reads this text against the correction and shows the operator what changed.
