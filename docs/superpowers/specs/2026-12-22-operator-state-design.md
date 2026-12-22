# operator-state: design

Date: 2026-12-22

Slug: operator-state

Home: weforge-method, with weforge-commons, the city's own files, and
weforge-infra

Status: derived alone, on the pinch route, on 2026-12-22, by a hand of the
weforge-method rig on Claude Fable 5.2 (`claude-fable-5-2`), from the Mayor's
charge of 2026-12-22 19:32Z and the brief on the change's epic. The operator
was not in the chair, and the liaison held the operator's part: it answered
four questions on 2026-12-22 19:53Z, recorded below as the liaison's. Every
other answer that would have been the operator's is marked so under Answered
from silence. Reviewed on 2026-12-22 by Gemini 4 Neon (High), a model of
another family, as the run's own record shows it, and revised to the triage
of that review by the designer (The outside review). Approved by the liaison
on 2026-12-22, in the operator's part (its mail of 20:21Z, which is on the
change's epic as well), read at `a6d9acba`, with two answers and four
changes, which are written into this text and recorded under Decided and
proposed. That commit is `cfb4972d` since a rebase onto `main` that changed
no line of it.

Sources, read on 2026-12-22: weforge-method at `6443f104` (`main`), and its
branch `factory-definition-city` at `05a77f46`; weforge-commons at `5b70b5e`;
the city's own files at `224740d`; the city's store, for the operator's
decisions and the proposals of 2026-12-06 to 2026-12-22. The method is the
skill `weforge-method.derivation` at `6443f104`. The channel's, the
watchdog's, and the wake's code were read by a delegated reader that gave a
file and line for each claim; the claims this design leans on were read again
by the designer. For the triage, weforge-commons was read again at `e26ac39`,
where a record merged on 2026-12-22 says what comes to the operator. During
the session weforge-method's `main` moved to `7d7147f0` and took in the
program side of factory-definition's work on a proposal's deadline; sections
3 and 13 were read again there, and the branch `factory-definition-city` at
`45833a8b`. A claim that no source established is marked `[unverified]`.

## In short

No session can know what hour it is for the operator, whether they are at a
keyboard, what they are in the middle of, what they have read, or how soon
they will answer. The city has kept guessing, and the guesses went wrong in
many small ways. This design stops the guessing by a single test and applies
it everywhere the city reaches the operator.

- **The test.** Whatever the city puts to the operator must be just as right
  if they read it now, tomorrow, or in a week, at any hour and from any device.
  Where lateness changes something, the item says what, and by which date.
- **Four kinds, told apart by what silence does.** An account (the city
  acted, and says how to put it back), a word (a decision that is theirs), a
  hand (an act no session can do), and a sitting (their time in a session).
- **Every item is whole.** Its first screen says what is asked, what it needs
  of them (a word, or their hand at which device), about how many minutes,
  and why it is theirs. A word is answered to the liaison in a few words, on
  a phone.
- **An act of the hand is valid whenever it is run.** Nothing is scheduled
  for the moment the operator might do it, and nothing is carried back that
  the city can read itself. An act that is a script checks the city's state,
  gives its own notice, and reports its own result.
- **The operator chooses the moment; the city never does.** Nothing asks them
  for a time, nothing is held back for a better moment, and no time of day
  appears in what the city writes to them.
- **It is counted.** One reading shows what was asked of the operator in a
  week: how many items, of which kind, about how many minutes, how many
  rings, and which causes produce the most asks, so that the next redesign
  removes the largest cause.

Of the 39 proposals the city put to the operator in the 16 days to
2026-12-22, 36 were acts for their hand, 21 asked for something to be sent
back, 16 used a word such as "today" or "tonight", and all 39 told them to
answer from a terminal.

## The choices that are the operator's

One waits for the operator's word. The rest were made without them, by the
liaison in their part or by the designer, and the operator corrects any of
them when they can.

1. **Waits for the operator, and does not pass on silence: may the city act
   on a thing of the operator's own without asking,** where it can see that
   nothing of theirs still uses the thing and has kept it whole at a named
   place? Until they say, such a thing is asked in one line and nothing else
   waits on it (For the operator, 1).
2. **A question is answered to the liaison in a few words**, and the block
   that sends the operator to a terminal goes (the liaison's answer, 1).
3. **When the phone rings.** An item rings once where it carries a date or
   where work of the city stands still on it. Every other item waits in the
   queue without a ring and takes its turn at the end of the liaison's latest
   message. This is the liaison's answer at approval, in the operator's part
   (the liaison at approval, 1; For the operator, 2).
4. **A Mayor that is stuck is restarted even while a terminal is attached to
   it**, unless a key was pressed in that terminal within the last 15
   minutes (the liaison's answer, 3, and the liaison at approval, 2).
5. **How an item looks on the phone**: the need, the minutes, and what
   silence does first, the body after (Answered from silence, 1).
6. **The liaison's notebook keeps no note of the operator's hours or
   whereabouts.** This is derived from the decision of 2026-12-22 and not
   answered from silence, but it narrows what the notebook may hold, so it is
   named here (Design, section 6; For the operator, 3).
7. **Two older decisions are read by their reasons.** The decision of
   2026-12-02 on a banked reset asks the city to know the operator's waking
   hours, and the decisions of 2026-11-29 and 2026-11-30 have an act end by
   printing lines to send back. The later decision of 2026-12-22 carries the
   first case, and the second is kept wherever the city cannot read the
   result itself (For the operator, 4 and 5).

## Intent

The city reaches the operator in a few ways: a proposal on their phone, a
line in the liaison's conversation, an act to run at a workstation, a session
made ready for them. Each of these has been written with some picture of the
operator in mind: that it is their evening, that they have just left a
session, that they will be free after it, that they are still reading, that
they remember last week's proposal. No session can check that picture. It is
built from old messages, and it drifts. The hour of a recurring session was
taken from old proposals after a decision had moved it. An act was held back
until a session of the operator's was thought to be over. A
deploy was written to be run "before 23:30Z tonight". A check was dated for
the evening on which the operator was expected to press a button.

The operator's answer to the whole class, given on 2026-12-18, is that the
queue is the buffer between the city's clock and theirs: what needs them is
made ready, whole, and queued, and they take it when they come. This design
renders that principle into the texts and the one program that put things to
the operator, so that:

- nothing the city writes to the operator depends on a fact about them that
  it cannot read;
- an item can be read and, where it needs only a word, answered on a phone;
- an act of their hand costs them the act and nothing around it: no window
  to hit, nothing to carry back, nothing to redo because the moment passed;
- the city's own work is arranged around what waits for them, so that only
  the piece that truly needs them stands still;
- what the city costs the operator is read from the store, by cause.

It changes no rule about which decisions are the operator's and none about
when silence passes a proposal. Those stand as they are.

## Decided and proposed

### Decided by the operator before this session

Each is on the city's record of the operator's standing decisions or on this
change's epic, with the date and reason given there.

1. **2026-12-18, about 11:35Z, the go for this change.** Queue it as a brief
   and design it properly, and do not decide it on the spot. Reason: changing
   how the operator and the city work together is risky.
2. **2026-12-18 13:28Z, a principle for this design.** The queue is the
   buffer between the city's clock and the operator's. What needs the
   operator (a decision, an act of their hand, a design sitting) is made
   ready, whole, and queued; they take it from the queue when they come, one
   thing at a time; nothing asks them for a window or a time, and nothing is
   planned around when they will be free. Reason: their timing cannot be
   predicted, so a workflow that depends on it breaks; a queue used as a
   buffer removes the dependency, and ends timing problems as a category.
3. **2026-12-22 08:51Z, how the city treats the operator's time.** It
   replaces the decision of 2026-12-09 of this kind and keeps what that one
   held. The city does not track the operator's time zone or their hours.
   Where a workflow seems to need to know them, that is a signal to redesign
   the workflow so that a buffer takes the dependency away. Nothing the city
   asks of them needs an answer sooner than 24 hours; what is tied to a time
   is asked at least that far ahead, or arranged so that a late answer
   degrades the work and does not stop it; alerts go out whenever they are
   ready, since the operator's phone decides what sounds. Reason: people and
   agents work on different time frames, and that is fundamental.
4. **2026-12-21, the faces the city builds, on a phone first.** It covers how
   the city reaches the operator: a question or a proposal is one they can
   read and answer on a phone. Its recorded reason is the operator's own
   preference and is not restated here; what it means for this design is
   that the phone is the device an item is written for.
5. **2026-12-21, what WeForge puts first next quarter.** The city costs the
   operator less of their time and attention. A direction for WeForge says
   what it does to the operator's hours.
6. **2026-11-16, a deploy, including one that restarts the city's host.**
   Deploys run on demand under standing orders and are not gated on the
   operator. Reason: a per-deploy approval gates the system without
   protecting it; the operator's part is the policy and an environment that
   makes mistakes cheap.
7. **2026-11-16 22:46Z, with its scope of 2026-11-17, a question the liaison
   or the Mayor can settle with confidence.** Before a question goes to the
   operator it passes two tests: is the asker unsure, and does the answer
   need something only the operator holds. The scope of 2026-11-17 keeps out
   what the liaison's prompt says always goes to the operator: a change to
   the route, and anything that commits them publicly or costs money. Those
   go to them even where they pass the two tests. Reason: their attention
   goes to what only they can give.
8. **2026-11-28, what may stop work.** Only a real dependency stops work, and
   every wait names something that can be checked: a merge, another bead, a
   machine reading, the operator's word.
9. **2026-12-12, the operator's answer to an open question in an envoy
   brainstorm.** The operator is not a gate on the city's work. Reason:
   waiting on them loses the work's time, and a choice that is a little off
   is fixed later at less cost than the wait. The decision of 2026-12-19
   below (13) sets apart a question in a design that only they can answer.
10. **2026-12-14, a rule in the city's records that binds how work is done.**
    A rule binds only by a reason that carries weight, and reaches no further
    than that reason.
11. **2026-11-29 and 2026-11-30, an act of the hand on the operator's
    devices.** It comes as one run and never as numbered steps in separate
    blocks: a file on the city's host that they fetch and run with one short
    line. It stops at its first failure, checks itself, and ends by printing
    the lines to send back. Reason: pasting several blocks breaks their work,
    and a long pasted block lost characters.
12. **2026-12-19, building internal machinery.** The operator holds it as a
    principle and not a decision, weighed by its reason and not applied as an
    absolute rule: less is better. New machinery is built only where what
    exists cannot carry the work, and the design says why. Reason: everything
    the city builds must be kept working by its own sessions for its whole
    life.
13. **2026-12-19 23:15Z, a question in a design that only the operator can
    answer.** It waits with no deadline, made ready in the queue with a
    recommendation. Only that design holds, and where it holds up waiting
    work the pinch route releases it. Reason: nothing is decided in the
    operator's name by their silence, and no clock runs on them.
14. **2026-12-21, agentic autonomy.** Agents act on their own judgment, and
    change their instructions only by the ways that already stand.
15. **2026-12-21 21:46Z, how a design is made, until 2026-12-25 14:00Z.**
    Designs are derived without the operator in the loop; an answer that would
    be theirs is labeled as answered from silence; a move that would change
    what the project is waits for them and never passes on silence.
16. **2026-12-22 19:31Z, on this change's epic.** This design opens now, with
    the liaison in the operator's part. The operator is brought only the
    questions that are truly theirs, and corrects the design afterwards.
    Reason: design needs little of the capacity that limits the rest of the
    work this week. The cost was put and accepted: they shape the design
    after the fact and not live.
17. **2026-12-02, pressing a banked reset.** It is pressed when its meter is
    nearly spent or before it would expire, whichever comes first, and is not
    put to the operator anew each time. The reset is never lost because the
    moment fell while the operator could not press, so the city places the
    press inside the hours they can. Reason: a banked reset is free and
    expires, and one was lost to a guessed deadline. The decision of
    2026-12-22 (3) is later and has the city not know those hours (the
    liaison's answer, 4).

### The repositories' ground

- weforge-commons ADR 0016: a decision that needs the operator is a proposal
  that passes by lazy consensus, through three doors and nothing else; a
  proposal that waits on an act only a hand can do never passes by silence,
  and its reminder repeats every 72 hours.
- weforge-commons ADR 0028: the operator's conversation is the liaison's, a
  proposal reaches the liaison first, and no path to the operator depends on
  the liaison being alive.
- weforge-commons' record of 2026-12-22 that a question of the Mayor's is
  answered by whoever can see its truth best. It lists what comes to the
  operator where no decision of theirs settles it: a real trade-off of
  values, what the project is, their money, a public commitment in their
  name, an act only their hand can do, an answer that would change what they
  asked for, and a question whose answer needs a fact only they hold.
- weforge-commons ADR 0031 (its status reads Proposed): whether silence
  passes a proposal is an autonomy setting of the city, `proposal_deadline`,
  which the operator alone holds. weforge-method's `main` carries it in the
  liaison's and the Mayor's texts and the channel since 2026-12-22.
- weforge-method's liaison prompt already says that the operator is not a
  gate, that one reply carries one matter, and that the city does not wait
  for them. The Mayor's fragment already says that a session someone is
  attached to is not a present operator. This design builds on both.

### Decided by the operator in this session

None. The operator was not in the chair.

### Answered by the liaison, in the operator's part, in this session

The designer mailed the liaison four questions at 19:46Z and it answered at
19:53Z. The answers are the liaison's own, given under the operator's
decision of 2026-12-22 19:31Z (16), for the operator to correct. They are on the
change's epic as well.

1. **Where the operator answers.**
   - Question put: is the liaison's conversation the place they answer from a
     phone, so that a question may end with "answer the liaison in a few
     words (yes, the option's number, no with why, or later)", and the block
     that tells them to attach to the Mayor or write a store command goes?
   - Choice: yes, in the liaison's conversation, in a few words or by an
     option's number, and the block goes from every question. Three things
     must hold. A number approves only what the text it answers says. An
     answer in other words is always as good as a number. A no needs no
     reason to count: the liaison asks for the reason, and the no holds
     without it. The way in when the liaison itself is down is written down
     once, where the operator can find it, and not in each question.
   - Reason: none further was given.
2. **Something small, the operator's own, and reversible.**
   - Question put: do the reasons of the decisions of 2026-11-16 (the two
     tests) and 2026-12-12 reach a rule that a reversible act on something of
     the operator's, within the city's work, is done, recorded with how to
     put it back, and told afterwards?
   - Choice: in part. They reach every choice inside the city's work, and the
     city's own things. For a thing of the operator's, the rule holds only
     where the city can see for itself that nothing of theirs still uses the
     thing, and where the thing is kept whole at a named place before it is
     removed. Otherwise they are asked, in one line, and nothing else waits.
     It never reaches what is outside the city's work: their accounts,
     machines, private records, and other projects. What has been published or
     sent is not reversible. Because the rule would let the city act on the
     operator's own things without asking, the liaison puts it to the
     operator itself, and it does not go live on their silence. The design
     goes on, and only this rule waits.
   - Reason: the test of 2026-11-16 asks whether the answer needs something
     only the operator holds, and whether they have finished with a thing of
     theirs is often exactly that.
3. **A stuck Mayor with a terminal attached.**
   - Question put: may the attachment no longer stop the restart of an idle
     Mayor that has left mail unread for 15 minutes, at the cost that a
     person who is in fact reading that pane loses the screen?
   - Choice: yes. What must hold: the guard for a Mayor waiting on a prompt
     stays; one restart for an owed mail stays; and someone typing in that
     pane counts as activity, so that they are not cut off, which the liaison
     had not checked and asked the design to check. It is for the Mayor only:
     a hand a person works in and the liaison's conversation stay as they
     are.
   - Since the answer: the designer checked. The sweep reads only whether a
     terminal is attached and when the session was last active, and neither
     shows text typed and not yet sent. So the design does not remove the
     guard outright. It narrows it to a terminal in which a key was pressed
     within the limit, which the city's terminal server reports for each
     attached client (section 7, item 6). The change is the designer's, made
     to hold the liaison's third condition, and the liaison approves or
     corrects it with the spec.
   - Reason: the guard was there so that a restart would not end what a
     person is holding open, and an attached terminal does not show that a
     person is there. The Mayor's work is in the stores, and a stopped Mayor
     stops the city's judgment.
4. **The banked reset.**
   - Question put: none; the designer told the liaison that the decision of
     2026-12-02 asks the city to place a press inside the operator's waking
     hours, which the decision of 2026-12-22 no longer lets it know.
   - Choice: the decision of 2026-12-22 carries the case, being the later
     one. The new form applies, with the request made at least 24 hours
     before the earliest time the reset could lapse. What the decision of
     2026-12-02 protects stays: a reset is never lost to a guessed deadline
     or to the operator's absence. The liaison takes the older wording to the
     operator, and the design does not wait for it.

### Answered and changed by the liaison at approval

The liaison approved the spec on 2026-12-22 at 20:21Z, in the operator's
part, with two answers and four changes. They are the liaison's, for the
operator to correct, and the text below is written to them.

1. **When the phone rings.** The designer put two courses: every item rings
   once when it is ready, or only an item with a date rings. The liaison
   chose neither as put. An item rings when it carries a date, or when city
   work stands still on it. Every other item does not ring; it waits in the
   queue and stands at the end of the liaison's latest message. What stands:
   the 72-hour reminder, the watchdog's direct delivery of what the liaison
   has not taken, and no second ring. Reason: the decision of 2026-12-22
   says that an alert is not timed to the operator, because their phone
   decides what sounds, and does not say that every item is an alert; the
   decision of 2026-12-21 puts the operator's attention first; and the
   liaison's prompt already puts a line in the conversation where an alert
   would otherwise ring. It judges nobody's presence, since both tests are
   facts of the item. The reading's count of rings shows whether it is right.
2. **The stuck Mayor.** The narrowed guard is right, and so is leaving the
   guard as it is today if the plan cannot establish the reading.
3. **Change: the head of the queue stands at the end of the liaison's latest
   message, whole, whatever opened the turn.** The design had it named in one
   line, once when new. The liaison reports that the operator asked for this
   in its conversation. Reason: they see the last message when they come, so
   one prepared decision there is one they can answer at once, and a mail
   that opens a turn would otherwise bury it. It is checked against the
   stores each time it is given, and an answered one is replaced by the next.
   One item stands there, never two.
4. **Change: the item that stands there is one the operator can answer on a
   phone.** An act that needs a workstation is told once, and then waits in
   the queue without holding that place, unless its date is near. Reason: the
   phone is the device an item is written for, by the decision of
   2026-12-21, so this assumes nothing about where they are.
5. **Change: no order, and no other work, is suspended from the time an act
   is queued until it is done.** The design had the Mayor set such a thing at
   the queueing. Reason: an item may wait for weeks, and a suspension that
   lasts as long parks the city's work on the operator's timing, which the
   decision of 2026-11-28 on what may stop work and this design's own
   principle both exclude. What must hold: while an act waits, the city runs
   as if it were not there, and what the act must not cross is settled when
   it starts. If the plan finds a case where that cannot be done, the item
   says what stands still because of it, and its cause is counted.
6. **Change: factory-definition's change to the proposal is on `main`**, and
   the text is brought up to it (sections 3 and 13).

### Proposed by this design

1. **One test** governs everything the city puts to the operator: it holds
   whenever it is read (section 1).
2. **Four kinds** of thing are put to the operator, told apart by what
   silence does (section 2).
3. **An item is whole**, and its first screen says what it needs of them
   (section 3).
4. **An act of the hand is valid whenever it is done**, and the city reads
   its result itself (section 4).
5. **One queue, and a ring only for what has a date or stops the city.**
   The operator's queue is the liaison's items to the operator; an item rings
   at most once, and nothing rings to ask about their state (section 5).
6. **The city writes no time of theirs.** Times are UTC, read from a record
   in the turn they are written, and the notebook keeps none of the
   operator's hours (section 6).
7. **A session a person works in** is known by its charge's record and by
   what they send it, and by nothing else (section 7).
8. **A wait on the operator names the item**, and a check is never dated to
   their expected act (section 8).
9. **One reading counts what was asked** (section 9).

## Design

### 1. The operator's state, and the test

The operator's state is every fact about them at a moment that only they can
know at that moment:

| Fact | Examples of the guess it invites |
| --- | --- |
| Their clock | the hour, the zone, whether it is their day or night |
| Their place and tools | whether a workstation is at hand, what they are signed in to |
| Their presence | whether they are reading a conversation, whether "an exchange is under way" |
| Their occupation | whether another session of theirs is running or over |
| Their latency | when they will next come, how soon they will answer |
| Their knowledge | what they have read, and what they remember of an earlier item |

The city's own state is what a record or a machine reading gives at the time
it is read: the clock in UTC, a bead, a session's list entry, a meter, an
order's schedule.

Four things about the operator the city may use, because each is an event or
a record and none is a guess:

1. **A message from them, as an event.** A message in a conversation or a
   comment on a bead has arrived, and the turn it opens may answer it.
   Nothing lasting follows from it: not that they are still there after the
   reply, and not that they will be there again at the same hour.
2. **A decision of theirs, as a record.** A standing decision, a setting such
   as `proposal_deadline`, the hour at which the city has a recurring session
   ready. The city reads the record in the turn it uses it, and reads it as
   its own schedule: when the city has things ready, and never where the
   person is.
3. **What they declare of their own availability, as a dated decision.**
   Where the operator says that for a time some kind of act cannot be done,
   the liaison records what the city is to do differently and until when, in
   public terms, on the bead it concerns. It lapses by its own date. The city
   keeps no model built from such statements.
4. **Their device's own settings.** Whether an alert sounds is the phone's to
   decide. The city sends when an item is ready.

**The test.** A text, a plan, a check, or a step of a program that reaches the
operator passes when it would be just as right if they read it or acted on it
now, in an hour, tomorrow, or in a week, at any hour and from any device. Where
lateness does change something, the item says what changes and gives the date,
as a fact of the world and in UTC.

The decision of 2026-12-22 says that a workflow which seems to need the
operator's time is to be redesigned. The test is how a session notices that it
is in such a workflow: the moment it reaches for one of the six facts in the
table, it has found the place to redesign.

**The few cases that do need their state.** Each has one form.

| Case | Why their state is needed | Its form |
| --- | --- | --- |
| A session they work in live | It exists only with them in it | The city has it ready and they start it. Their presence is read from their messages in it. A recurring one is ready from a recorded hour, which is the city's schedule (section 6). |
| An act whose worth depends on the world's clock | An expiry, a renewal, a credential that lapses | The item carries the date it lapses and what is lost then. It is asked at least 24 hours ahead, or the work is arranged so that lateness degrades it (section 3). |
| An act that needs a device only they reach | A workstation, an account of theirs | The item says which, on its first screen. The operator matches it to where they are; the city does not. |
| Unsaved work of theirs in a session | Only they know whether they are in the middle of a thought | Nothing answers a prompt in a session a person works in, and an act that would end such a session names it before it asks for their yes (sections 4 and 7). |

### 2. Four kinds, told apart by what silence does

| Kind | What it is | What silence does | What it costs the operator |
| --- | --- | --- | --- |
| An account | The city decided or acted within its work, and says what it did and how to put it back | Nothing waits on it | A reading, and a correction if they want one |
| A word | A decision that is theirs | It passes the default at the deadline where the city sets `proposal_deadline` and no decision of theirs says this kind never passes; otherwise it waits | A few words, on a phone |
| A hand | An act no session of the city can do | It never passes | The act, at a device |
| A sitting | Their time in a session: a design with them, a session they run | It never passes; the session stays ready | The session |

Which kind a matter is follows from tests that already stand, in this order.
The first that fits decides. The order is that of weforge-commons' record of
2026-12-22: a decision on record first, then what is the operator's, and only
then what a session settles.

1. **A decision on record settles it.** The liaison or the Mayor answers from
   the record and cites it. Nothing is put to the operator.
2. **It is of a kind that comes to the operator**, as that record lists them:
   a real trade-off of values, what the project is, their money, a public
   commitment in their name, an answer that would change what they asked for
   (a goal, a constraint, or the route), or a question whose answer needs a
   fact only they hold. It is a word, however easily it could be put back. A
   thing of the operator's own, such as a branch a session of theirs made,
   belongs here: whether they have finished with it is a fact only they hold.
   It is asked in one line, and the work is arranged so that nothing else
   waits on it. Whether the city may act on such a thing where it can see
   that nothing of theirs still uses it, and has kept it whole at a named
   place, waits for the operator (the liaison's answer, 2; For the operator,
   1).
3. **No session can do it.** It is a hand. Before it is put, the Mayor has
   seen why no session can, and the item says so.
4. **A session can see the truth of it.** It turns on what the system does,
   what each option costs, and what can be undone. The liaison or the Mayor
   answers by its own judgment, records the answer as its own, and gives an
   account.
5. **It is the city's own act, inside its work and on its own things, and
   the city can put it back itself with nothing lost meanwhile.** It is done,
   recorded with how to put it back, and told as an account. ADR 0016's
   first door already leaves out a choice the Mayor can try and reverse.
   Nothing outside the city's work is ever covered: the operator's accounts,
   machines, private records, and other projects. And what has been
   published or sent cannot be put back, so it is never an account.

A sitting is opened by the operator, the active pole, as the Mayor's fragment
already says. The city makes it ready and queues it, and never calls for one.

What waits for the operator, then, is what is of a kind only they decide,
what only their hand can do, and what is their own. That a matter concerns
them, or that they would like to know of it, is met by an account.

**Accounts are given together and never ring.** The liaison gives the
accounts that gathered since the operator's last message as one short list in
its first reply after they speak, one line each: what was done, the date, how
to put it back. The detail is on the bead. An account asks nothing, so it
does not enter the queue.

### 3. The item: made ready, whole

An item put to the operator is read cold: on a phone, days later, by a person
who has forgotten the last item and is in the middle of something else. So it
stands on its own, and its first screen lets them decide whether it fits the
moment they are in.

The form holds for a proposal the Mayor sends and for an item the liaison
puts to the operator itself.

**The first screen**, in this order:

1. **The ask**, in one line: the act or the question, in plain words.
2. **What it needs**: `a word`, or `your hand` with the device or the place
   (a workstation, an account's site, the phone), and about how many minutes.
3. **Why it is yours**: one line. For a hand, what stops a session doing it
   (a credential, a device, a path the city may not change). For a word, which
   of the kinds it is.
4. **If it waits**: what stands still until it is done, and what goes on
   regardless.
5. **If it lapses**, only where the world's clock bears on it: the date in
   UTC and what is lost then.
6. **What silence does**: never passes it, or passes the first option at a
   stated time.

**The body**:

- For a word: the options, the proposed one first, each with its trade-off,
  and why the first is the default. This is ADR 0016's form, kept.
- For a hand: the act (section 4), what it does, what it interrupts and for
  how long, what it refuses by itself, and what to do if it stops.
- Where the change stands, with dates and no relative day.

**The answer**:

- For a word: answer the liaison in a few words, `yes`, the option's number,
  `no`, or `later`. The liaison writes the answer on the proposal's bead as
  the operator's, which is its duty already. Three things hold, by the
  liaison's answer 1. A number approves only what the text it answers says,
  so the liaison writes on the bead the option's text and not its number. An
  answer in other words is always as good as a number. And a no counts
  without its reason: the liaison asks for the reason, as ADR 0016 asks of a
  veto, and the no holds meanwhile. Where no liaison runs, the same words go
  to the Mayor. How a session is reached, and the store's own way in for
  when neither answers, is written once in the pack's reference and in the
  city's own instructions, and not in each item.
- For a hand: nothing is sent back that the city can read itself. Where the
  city truly cannot read the result, the item says exactly what to paste and
  why the city cannot read it (section 4, rule 2).

**What an item never holds**:

- A relative day or part of a day: today, tonight, tomorrow, yesterday, this
  morning, this afternoon, this evening. On another day the word is wrong.
- A time by which the operator should act that comes from the city's
  convenience: "before 23:30Z", "by 17:30Z if you can", "now", "as soon as you
  can". A date appears only as a fact of the world: when something lapses.
- A word about their state: "when you are back", "after your session",
  "whenever you are at one", "at a time that suits you". The line on what it
  needs says all that such phrases try to say.
- A reference to what they are assumed to remember: "as before", "the same as
  the last batch", "as discussed".
- A request for a time or a window: "when could you", "do you have half an
  hour".

**In the program.** Today the channel renders a proposal as: a preview line,
the proposal, the position, the options, the reason, the deadline, and a block
headed "How to answer" (`answer_section` in `src/channel/message.rs`). That
block tells the operator to attach to the Mayor's session on the city's host,
or to list the proposal and comment on it with store commands. Neither can be
done on a phone. The change to the program is small and is made in the one
renderer:

- A proposal gains five optional fields, on the `escalate` tool and the
  command alike:

  | Field | Value | Read by |
  | --- | --- | --- |
  | `needs` | `word` or `hand` | the renderer; the reading of section 9 |
  | `takes_minutes` | a whole number of minutes, the Mayor's estimate | the renderer; the reading |
  | `cause` | a short tag in kebab case, from the list the command's help gives | the reading |
  | `lapses_at` | a UTC time in the future, written to the bead as its due date as well | the renderer; the wake's dated case; the liaison's item list; the reading |
  | `send_back` | one line: what the operator must paste, and why the city cannot read it | the renderer; the reading |

  All five are kept in the proposal's record on the bead and nowhere else,
  but for the due date. `cause` is not a label: the watchdog takes a
  proposal's slug to be its one label that is not `escalation` (`slug_of` in
  `src/watchdog.rs`), so a second label would be read as the slug.
- **An older proposal reads and is found as before.** The watchdog parses
  the record on every open bead, and `escalate` finds a proposal that is
  already open by comparing the record's text exactly (`is_this_proposal` in
  `src/channel/mod.rs`). So a field that is not given is not written, and a
  record without the fields parses. Where `needs` is not given it is read as
  `hand` where `waits` is set and `word` otherwise, at the time it is read,
  and that reading is never written back.
- `needs: hand` requires `waits`, since ADR 0016 never lets silence pass an
  act of the hand. `needs: word` with `waits` is a decision that silence
  never passes, which the decisions of 2026-12-19 and 2026-12-21 require.
  At `6443f104` the tool's only text for `waits` was that the proposal
  "waits on a hand outside the city". `main` has since gained a second text,
  "waits for your answer", held by a field of its own (`unclocked`) that is
  set where the city has no `proposal_deadline`. The two fields would say one
  thing twice, so this change makes them one (section 13).
- A deadline and a lapse are two things, and the program keeps them apart.
  The deadline is ADR 0016's: silence passes the proposal then, and the
  watchdog's clock runs on it alone. The lapse is the world's: after it the
  act is worth nothing. Where both are given, a deadline later than the
  lapse is refused. The watchdog does nothing at a lapse; the Mayor is told
  by the wake (section 8) and closes the item.
- The renderer puts the need, the minutes, and the silence line directly
  under the preview, ahead of the body. The preview's tail names the need
  where it names the deadline or "waits on a hand" today.
- The "How to answer" block becomes the answer of this section: a few words
  to the liaison, or to the Mayor where the city's session list shows no
  liaison. `send_with` reads whether a liaison runs only after it has
  rendered, so the reading moves ahead of the rendering. The store commands
  leave the item.
- `escalate` refuses a relative day in the ask, the field `proposal`, and
  the liaison's `alert` refuses one in a text that carries no proposal. The
  refusal says to write the date. It matches the seven words of the list
  above as whole words, with or without a possessive, in any case. The
  caller is a session that reads the refusal and sends again, so nothing is
  lost by it. This is the one rule of the list that a program can hold
  without judging prose: read on another day, the word is wrong whatever the
  sentence. It is held to the ask because the ask is what the operator acts
  on. The other fields tell where a change stands, where "today" can mean "at
  present"; there the rule stays the text's, and the reading counts what
  slips through. Of the 39 proposals, 16 held such a word: 8 in the ask and
  13 in the position.
- What is sent is rendered when it is sent. Today the watchdog's delivery and
  `alert` with a bead send the description stored when the bead was made
  (the delivery in `escalations`, `src/watchdog.rs`, and `alert_with` in
  `src/channel/mod.rs`), so a moved deadline and the count of open proposals
  are stale in them; the reminder already renders afresh. A bead whose
  record cannot be parsed is sent as its stored description, as today.

The fields are optional in the program and required by the Mayor's text. A
proposal made before the change keeps working, and one that lacks a field
shows in the reading as not stated, so an omission is seen and not refused.

Why fields and not prose alone: the first screen's order is what makes an
item readable on a phone, and only the renderer can hold an order; and the
reading of section 9 needs values a program can count. Why no more than five:
why it is theirs and what stands still are sentences, which no program reads,
so they stay in the proposal's own text, where the Mayor's fragment asks for
them first.

### 4. An act of the hand

Thirty-six of the 39 proposals were acts of the hand, so this is where the
operator's time goes. Some acts are a script the operator fetches and runs at
a workstation, in the form their decisions of 2026-11-29 and 2026-11-30 set:
one run, which stops at its first failure and checks itself. Others are a few
steps at a site or a device that no script can take, such as a sign-in or a
setting in an account. Four rules hold for every act, and three more for an
act that is a script.

**For every act:**

1. **It is valid whenever it is done.** The item carries no window. An act
   that would be wrong if done a day later is not ready.
2. **Nothing is carried back that the city can read.** The city reads the
   result itself: from the machines, from a session's start, from the service
   the act touched. Where it truly cannot, the item's `send_back` says
   exactly what to paste and why, and a script still prints those lines at
   its end, as the decision of 2026-11-30 has it. On 2026-12-22 an act asked
   for its closing lines to be given to the liaison, and the Mayor then
   closed the proposal on its own reading of both machines, noting that the
   lines were not needed.
3. **Its follow-up hangs on the city's reading of it.** What the Mayor does
   next waits for the act's report or the city's reading, a wait that names
   something that can be checked. No check is dated to the time the operator
   is expected to have acted (section 8).
4. **One version is live.** When the city's state moves on and a newer act
   replaces an older one, the Mayor closes the older item in the same turn,
   with the reason that it is replaced and by what. The queue never holds two
   versions of one act, and the operator never has to work out which is
   current (library record, 7).

**For an act that is a script**, three more:

5. **It checks the city's state itself when it starts**: that the commit it
   was tested at is still the one to deploy, that no reading or build it must
   not cross holds its lock, and that it is clear of the city's own scheduled
   work that it must not cross. Acts already do this: one of 2026-12-14
   started only where it was clear of two recorded schedules. Where the
   state forbids it, the act refuses, changes nothing, and says in the city's
   terms when it can be run again. So the item names no hours.
6. **It gives its own notice, and nothing is arranged or suspended ahead of
   it.** An act that restarts the city's host already sends the broadcast
   itself and starts five minutes after it, in one command
   (`docs/delivery.md`, step 2). That stays. What goes is the Mayor asking
   the liaison beforehand to set down its item, for a restart the operator
   will run at a time nobody knows: the answer is stale when the act runs.
   The act's broadcast asks each recipient for a turn as it is sent, and the
   liaison writes its item records in every turn, so a restart costs it at
   most the turn in flight, as the Mayor's fragment already says of any
   restart. And while an act waits in the queue, the city runs as if it were
   not there: no order and no other work is suspended from the queueing on,
   since an item may wait for weeks (the liaison at approval, 5). What the
   act must not cross is settled when it starts, by rule 5 and by what the
   act itself can mark, as it marks a planned restart today. Today's
   procedure has the Mayor suspend an order by a change to the city's
   configuration before a deploy; how an act the operator runs settles that
   at its start is for the plan. If the plan finds a case where it cannot be
   done, the item says what stands still because of it, and its cause is
   counted. Whoever controls the moment gives the notice.
7. **It says what it will interrupt before it changes anything.** At its
   start the act prints what it will stop, read at that moment: the builds
   that hold a lock, and the sessions open on the host. It changes nothing
   until its notice has run, and stopping it before then leaves everything as
   it was. No prompt is added. The operator is at the keyboard by the fact of
   running it, and they alone know whether one of those sessions holds
   something of theirs. Whether the list can mark the sessions whose charge
   says a person works in them depends on a reading the act can call
   `[unverified: that a command gives a session's charge; the wake reads it
   inside the program]`; without one the act lists every open hand.

Its report is the city's reading under rule 2. After an act that restarts the
city's host, the city's own report of its start is that reading. A stop at a
failed step is read the same way where the city is still up, and is printed
for the operator in any case.

One more rule is the Mayor's and not the act's: **nothing waits on the act
that need not.** The item says what stands still. Where an act of the hand
holds up work that has nothing to do with it, that is the signal the decision
of 2026-12-22 names. The Mayor records the cause on the item (section 3's
`cause`), and the reading of section 9 ranks the causes, so that the workflow
with the most asks is the one redesigned next. Waiting on a queue is still
waiting (library record, 4): the queue takes the operator's time out of the
dependency, and only arranging the work around the item takes the city's.

These rules are written once, in weforge-commons, since acts are written by
hands in several repositories, and the Mayor's charge for an act names that
record.

### 5. The queue and the ring

**One queue.** The operator's queue is the liaison's items whose party is the
operator: the proposals the liaison has taken as theirs, each pointed at by an
item, and what the liaison itself has for them, a sitting among it. The store,
the command, and the ordering exist (`gc weforge-method item`). Nothing is
added but the form of section 3 for the liaison's own items, in their titles
and first lines.

**The head of the queue stands at the end of the liaison's latest message**
(the liaison at approval, 3 and 4). Whatever opened the turn, a message of
the operator's or a mail, the liaison's message ends with the one item at the
head, whole. The operator sees the last message when they come, so one
prepared decision there is one they can answer at once.

- One item stands there, never two. It is checked against the stores each
  time it is given, and an answered one is replaced by the next.
- The item that stands there is one the operator can answer on a phone. An
  act that needs a workstation is told once, when it is queued, and then
  waits in the queue without holding that place, unless its date is within a
  day.
- The head is chosen by the order the prompt already gives: an item whose
  deadline or lapse would otherwise pass, then an item the city is stopped
  on, then the rest. The prompt's second place, "the thing the operator is in
  the middle of", becomes the matter of their latest message where a new
  message continues it. What they are in the middle of outside the
  conversation is not the liaison's to know.
- Asked what waits, it gives the whole queue at phone width: one item to two
  lines, the ask, the need, the minutes, and how long it has waited.
- Not taking an item changes nothing. Nothing in the queue is moved, pressed,
  or reworded because it was passed over. The item at the end is a place and
  not a reminder.

**Nothing is held back.** An item is queued when it is ready. It is not kept
for a moment thought better: after a session of theirs, in their morning,
when they seem free. The specimen of 2026-12-18, an act held "until after" a
session of the operator's, is the case.

**The ring** (the liaison at approval, 1). ADR 0028 has every proposal that
is the operator's reach them, and the decision of 2026-12-22 has an alert go
out when it is ready and not at a time chosen for the operator. Neither says
that every item is an alert. Whether an item rings is read from the item:

1. A proposal the liaison takes as the operator's rings once, in the turn the
   liaison takes it, through `alert` with the bead, where it carries a date,
   a deadline or a lapse, or where its own line on what stands still names
   work of the city that stands still until it is done.
2. Every other item does not ring. The liaison records it as put in the
   conversation, with `in_conversation` as today, and it waits in the queue
   and takes its turn at the end of the liaison's latest message.
3. An item is never rung twice by the liaison. The program holds this
   already. The watchdog's reminders and its direct delivery of a proposal
   the liaison has not taken are ADR 0016's and ADR 0028's and are unchanged.
4. A ring that carries no proposal is for what the operator can act on and
   what costs more with each hour it waits (library record, 6). Everything
   else is a line in the conversation.
5. An account never rings.
6. Nothing rings, and nothing is written, to ask about the operator's state:
   whether they are there, when they will be, whether they saw an item.

Both tests of rule 1 are facts of the item, so no session judges whether the
operator is reading. Of the 39 proposals, 11 rang and 25 were placed in the
conversation, each on a judgment that the operator was reading, which is the
guess this change ends. How many will ring under the rule depends on how many
carry a date or stop the city's work, and the reading of section 9 counts it
from the first week.

A queued item is never treated as seen (library record, 1). Its delivery is a
record of the ring or the line, and says nothing about a reading.

### 6. Times and schedules in what the city writes

1. **A time is in UTC, with its date, copied in the turn it is written.** The
   liaison's prompt already has exact facts copied from a tool in the turn
   they are written. This adds the zone: the city converts no time to a zone
   it supposes to be the operator's. Where the operator asks for a conversion
   and names the zone, that is their message and the liaison answers it.
2. **A fact about a scheduled event is read from its record, in that turn.**
   The hour of a recurring session is in the newest standing decision of its
   kind, and an order's hour is in the order. Neither is taken from an older
   proposal, a mail, or the conversation's memory. The specimen of 2026-12-18
   took an hour from old proposals after a standing decision had moved it.
3. **A recorded schedule is the city's, and three things hold for it.** The
   city prepares for it, as a capacity kept or a session made ready. Nothing
   fails and nothing is asked if the person does not appear. And no other
   work is timed "before" or "after" it as a stand-in for when the operator
   is free.
4. **The city states nothing about the operator's state.** No greeting by
   time of day, no "after your session", no "when you are back".
5. **The notebook keeps none of it.** The liaison's notebook is the liaison's
   memory, and so the city's. It holds no note of when the operator is awake,
   where they are, or when they are free, and no note is used to time what is
   put to them. Something of that kind said in a conversation is used in that
   conversation and not kept. The notebook's skill says today that no subject
   is off limits; the decision of 2026-12-22, that the city does not track
   the operator's hours, makes this one subject the exception, and for the
   notebook's own stated reason for keeping anything: a note is kept so that
   a later liaison works from it, and this is the one thing a later liaison
   must not work from.

The liaison's prompt says today that the liaison works "on the operator's
clock", meaning their pace. The sentence is reworded to say pace, since the
liaison does not know their clock.

### 7. A session a person works in

Whether a person works in a session is read from two records and nothing
else: the charge's record, `Works: with a person`, and a message of theirs in
the turn at hand. An attached terminal says nothing, as the Mayor's fragment
states already. In the one case of item 6, a key pressed in an attached
terminal is read as an event of the same kind as a message.

1. **A prompt in a person's session waits for them.** The rule stands. Its
   reason is restated without a story about nights and mornings: the session
   is theirs, and a change they did not make would surprise them whenever
   they return. The liaison queues it as a word.
2. **A restart the city controls.** For a delivery or a planned restart the
   Mayor mails the liaison and goes ahead on its answer, as today. The
   liaison leaves one line in the conversation in every case and does not
   judge whether anyone is reading, then sets down its item and answers. The
   same holds before a fresh start. The line is a record in the conversation,
   and it is there when they next read.
3. **A restart the operator's hand controls.** The act's own notice is the
   only notice (section 4, rule 6). The Mayor does not ask the liaison in
   advance. From the time such an act is queued, the Mayor keeps its records
   current, as its fragment already asks while a build runs whose merge will
   restart it.
4. **The Mayor's handoff.** The fragment forbids a handoff "in the middle of
   an exchange with the operator" and has the Mayor take it "when the
   exchange ends", which the Mayor cannot see. It becomes: never between a
   person's message and the reply to it. The Mayor gives the reply, says in
   it that a handoff follows, and takes the seam. The city's own reminders of
   a due handoff say the same.
5. **A further bead for a hand a person works in** is not given by a restart
   from outside. It is queued for the person as a word, and they start the
   hand afresh.
6. **A stuck Mayor is restarted unless someone is typing to it.** The
   wake's sweep restarts an idle Mayor that has left mail unread for 15
   minutes, unless the session is attached (`restart_mayor` in
   `src/wake.rs`). An attached terminal that nobody watches then leaves the
   city without its Mayor until the watchdog's outside check fails at an hour
   and the operator's phone rings. The liaison's answer 3 lets the
   attachment go on three conditions, and the third does not hold today: the
   sweep cannot see text typed and not yet sent, so a person in the middle of
   a line could lose the pane. The guard is therefore narrowed and not
   removed. An attached session holds the restart only where a key was
   pressed in one of its attached terminals within the same 15 minutes. The
   city's sessions run under a terminal server that reports each attached
   client's last activity as a time `[unverified: that this time moves on a
   key pressed and not on the session's output; the server answers the query
   on the city's host, and no client was attached when it was read]`. A key
   pressed is an event from the person, like a message, and says nothing
   lasting about them (section 1). What stays: a Mayor that waits on a prompt
   is not restarted, and there is one restart for an owed mail. Where the
   plan cannot establish the reading, the guard stays as it is and this item
   is not built. The change is for the Mayor alone. A hand a person works in
   and the liaison's conversation stay as they are.
7. **The briefing** is given at every start and whenever a person asks. "On
   attach" goes from the fragment, since the Mayor cannot see an attachment;
   the briefing given at the start is what a person who attaches later finds
   on the screen.

### 8. The Mayor's waits and checks

1. **A wait on the operator names the item.** A step that cannot go on until
   the operator has answered or acted waits on the proposal's bead: by a
   blocking edge in the city's scope. Across scopes, workflow-deep-dive's
   design gives the wait record a key that names a bead and its close
   (`weforge.wait.for`), which no program reads yet; until it does, the
   waiting bead's note names the proposal. A wait on the operator is never a
   date.
2. **A dated check is for the city's facts and the world's.** A meter's
   reading, an expiry, a branch's end. A check is never placed at the time
   the operator is expected to have acted, and none reads "if they have not
   by then, ask again".
3. **A lapse is the item's due date.** Where an item is tied to the world's
   clock, `lapses_at` puts the date on the proposal's bead as its due date.
   The wake's dated case reads every open or blocked bead with a due date
   (`dated` in `src/wake.rs`) and mails the Mayor on that date. The Mayor
   closes the item as lapsed, saying what was lost, or replaces it. Two
   things in that case are fitted to a proposal: it names a change only from
   a workflow's record, so its mail would not name the proposal's change, and
   it takes the slug from the proposal's label where it finds no workflow;
   and it passes over a bead in progress, which the channel counts as an open
   proposal, so it reads that state too. The liaison's item list already
   reads a pointed bead's due date as the item's deadline, and puts the item
   first once the date is within a day.
4. **Open proposals are read at each start.** The briefing already names the
   open proposals first. It names each with its age, and the Mayor closes or
   replaces one whose ground has moved. Age alone closes nothing.

### 9. The reading: what was asked of the operator

The operator's decision of 2026-12-21 asks that a direction say what it does
to their hours. The liaison's prompt already promises to show the operator
"how the crossings run, from the stores", and no command does it. One
read-only command is added, `gc weforge-method asked`, a subcommand of the
channel's program over the proposals in the city's store. It writes nothing
and adds no stamp: it reads the proposal's record and the times the channel
already writes on each bead. Its form, with invented figures:

```text
Asked of the operator · 7 days to Tue 29 Dec, 19:50Z (the 7 before)
Put          9 (17) · a word 1 (1) · your hand 8 (16)
Minutes      about 95, the city's estimate (—) · not stated 1
Rings        5 (6) · in conversation 4 (11)
Sent back    0 (9)
Day words    1 (7)
Lapsing      0 inside a day (2)
Open now     2 · the oldest 3 days
Causes       workstation-deploy 4 · sign-in 3 · outside-account 1
City waited  half within 4 h · 9 in 10 within 31 h · of 8 closed
```

- **The window** is the seven days to the time it is run, and the figure in
  brackets is the seven days before that. `--days <n>` sets another length.
  A proposal belongs to the window in which it was made.
- **Put** counts proposals made in the window, by `needs`.
- **Minutes** sums `takes_minutes`. It is the Mayor's estimate, checked
  against nothing, and the line says so. It is the only figure here that is
  about the operator's own time.
- **Rings** counts, for the window's proposals, a first delivery that went to
  the carrier and a reminder, from the two times the channel stamps for them.
  A bead keeps only its latest reminder's time, so a proposal reminded more
  than once counts one reminder: the figure is a floor. **In conversation**
  counts those recorded as put there. A ring that carries no proposal leaves
  no record and is not counted.
- **Sent back** counts items with `send_back`, **Day words** those with a
  relative day in a field the tool does not refuse, and **Lapsing** those
  whose `lapses_at` was nearer than 24 hours to the time they were sent. Each
  should be rare, and each one is a workflow or a text to correct.
- **Causes** ranks the `cause` values. It is the list from which the next
  redesign is chosen. The command's help gives the tags to choose from,
  starting from the baseline's own: a deploy from a workstation, a sign-in or
  key, another act at a workstation, an outside account, a decision. A tag
  outside the list is accepted and counted under its own name.
- **City waited** is the time from a proposal's making to its close, over the
  window's proposals that have closed, with their count. It is given as a
  half and a nine-in-ten mark and never as an average (library record, 11);
  with fewer than five closed it gives the count and the longest wait. It is
  the city's cost. It is not the operator's time, since it holds every hour
  they were elsewhere, which the city cannot see (library record, 3).

Who reads it: the liaison, when the operator asks how the crossings run, and
the Mayor, once a week, with one line on the weekly review's record. Nothing
mails it. The numbers are not targets, and no check fails on them: a count
made into a target is met by asking less of what should be asked.

It does not count the liaison's own questions in conversation or a sitting.
Those are the operator's own work with the city, which they open, and not a
cost the city puts on them.

**The baseline**, read from the city's store on 2026-12-22 for the proposals
made from 2026-12-06:

| | |
| --- | --- |
| Proposals put | 39 in 16 days: 36 for the hand, 3 with a deadline |
| Asked for something to be sent back | 21 |
| Held a relative day word | 16: 8 in the ask, 13 in the position |
| Told to answer from a terminal | 39 |
| Recorded as put in conversation / rung by the watchdog, the liaison, or the tool | 25 / 11 |
| By cause, read from the text | a deploy or restart from a workstation 15; a sign-in, token, or key 11; another act at a workstation 4; an outside account 3; a decision 3; other 3 |
| Length of an item | half were over 2,350 characters |
| Time to close, for the hand | half of the 33 closed within 4 hours; three were open, the oldest for 14 days |

**What the design does to the operator's hours.** It does not remove an act:
an act goes when its cause goes, and the largest cause, a deploy from a
workstation, is already being removed by other changes. What it removes is
what surrounds each act and each question: the carrying back (21 of 39), the
window to hit and the redoing when it is missed, the reading of a long item
to find what is asked, and the terminal for a one-word answer. It also makes
the causes countable, so that the changes which do remove acts are chosen by
the count. This design gives no figure for hours saved, because none can be
read today; the reading is how one is had from the first week on.

### 10. The specimens under the new form

| Specimen | As it was | Under the new form |
| --- | --- | --- |
| 2026-12-18, in the liaison's conversation | A recurring session's hour was taken from old proposals after a standing decision had moved it, and a time was given that was not in UTC | Section 6, rules 1 and 2. More to the point, the item it was written for carries no hour of theirs at all. |
| 2026-12-18, restart-batch | A deploy act was held, to be put to the operator "after" a session of theirs closed | Queued when ready. The act prints what it will interrupt and changes nothing until its notice has run (section 4, rule 7). The operator places it. |
| 2026-12-08, restart-1208 | "Run this before 23:30Z tonight, or else from 02:00Z" | No window in the item. The act itself refuses to start across the scheduled work the window stood for (section 4, rule 5). First screen: your hand at a workstation, about so many minutes; what stands still until then. |
| 2026-12-07 and 2026-12-09, two sign-ins | Asked "before tomorrow's session" and "before today's session", for grants that last about an hour | The Mayor ended these on 2026-12-09: the session's own opening names what is signed out and goes on with what it can. That is the decision's second form, a late answer that degrades, and it is the model for a credential that cannot be kept live a day ahead. |
| 2026-11-30, device-keys | "By 17:30Z today if you can, so that it can ride tonight's restart", ending with lines to send back although the act read its own result back | No clock. "If it waits: it rides the first restart after it is done." Nothing sent back that the city can read (section 4, rule 2). |
| 2026-12-22, restart-batch | The item asked for the act's closing lines to be given to the liaison; the Mayor closed it on its own reading | Section 4, rule 2. The same item did one thing right, and the form keeps it: it said the act cannot see a session of the operator's own, "so that one is yours to keep clear". It named what only they know and left it with them. |
| 2026-12-22, a capacity check | A one-time reset is worth most pressed when a meter nears its wall. A check was dated for the evening the operator would press, and moved as the meter moved | Put once, when the reset becomes available and at least 24 hours before the earliest time it could lapse: your hand, about a minute; it lapses on a stated date and is lost unused; pressed early it clears less. The Mayor's next reading waits on the meter, which shows the press, and on the lapse date, which is the world's (section 8). workflow-deep-dive's design already has the press asked a day ahead and the pool owe nothing until it is made; where the wall comes first on the Mayor's own pool, the way into the city closes until the press, and the item's line on what stands still says so. |
| 2026-12-22, a mirror of one of the city's projects | A branch a session of the operator's own had made stood in the way of the mirror's update. Its content was safe elsewhere; the liaison and the Mayor agreed; it waited for the operator's yes because it was theirs | A word, in one line, since only they know whether their session had finished with it: what is asked, where the content is kept, yes or no (section 2, test 2). If the operator gives the rule that waits for them, it becomes an account where the city can see that nothing of theirs still uses the thing. |
| Three proposals open on 2026-12-22, from 2026-12-08, 2026-12-11, and 2026-12-21 | One opens "asked today because" | Read again by the Mayor once the texts land (section 12), and closed, or put again in the form. |
| All 39 | "Attach to the Mayor's session", or list and comment with store commands | A few words to the liaison (section 3). |

### 11. What changes, text by text

Sections are named by their headings, since other changes edit the same
files and line numbers move.

**weforge-method, the liaison's prompt** (`agents/liaison/prompt.template.md`):

- The opening: "on the operator's clock" becomes their pace.
- A new section after "The operator's part", holding section 1's test and its
  four usable things, and section 6's rules.
- "What you answer and what you bring": a thing of the operator's own is
  asked in one line (section 2, test 2). The section's list of what comes to
  the operator stands as it is.
- "A prompt you are told of": the two reasons that speak of overnight and
  morning are restated (section 7, item 1).
- "Your mail", the paragraph on a delivery or planned restart: the line is
  left in every case, and a restart the operator's hand controls needs no
  answer in advance (section 7, items 2 and 3).
- "When a proposal reaches you": the ring's rules (section 5), and how a
  few words from the operator become the answer on the bead.
- "With the operator": the head of the queue at the end of the latest
  message, the reworded second place, the queue at phone width, accounts
  given together (sections 2 and 5).
- "Fresh starts": the line in every case.

**weforge-method, the Mayor's fragment**
(`template-fragments/weforge-method-mayor.template.md`):

- "Your WeForge role": the test in two sentences, with a pointer to the
  record in weforge-commons.
- "Record first": a scheduled fact is read from its record in the turn it is
  used.
- "Hands and work that stops": a further bead for a person's hand; the
  restated reason for a person's prompt; under "A dated check", section 8's
  rule 2.
- "The handoff": section 7, item 4.
- "The briefing": "on attach" goes; open proposals are named with their age.
- "Escalation": the four kinds and the order of tests; the form and its
  fields; the act's rules by pointer; replacing an older item; the lapse.
- "The liaison", its last two paragraphs: sections 4 and 7 for a restart the
  operator's hand controls. The broadcast, its `--notify`, and its five
  minutes stay as they are, for both kinds of restart.

**weforge-method, skills and documents**:

- `skills/fresh-start/SKILL.md`: the line in every case.
- `skills/notebook/SKILL.md`, "What a note holds": section 6, rule 5.
- `docs/delivery.md`, step 2, the paragraph on a deploy that restarts the
  city's host: the liaison is not asked first, and the operator does not read
  the outcome in a log; the city reads it (section 4). The command the step
  gives is not changed.
- `commands/escalate/help.md` and `docs/reference.md`: the fields, the list
  of causes, the refusal, and, written once, how a session is reached and the
  store's own way in for when none answers.
- A new `commands/asked/`.

**weforge-method, programs**: `src/channel/message.rs` (the fields, the
renderer, the refusal), `src/channel/mod.rs` (rendering at send time, the
liaison read ahead of the rendering, the reading), `src/channel/store.rs`
(a due date at the bead's making, and the made and due times the reading and
the renderer need), `src/bin/channel.rs` (the subcommand), `src/watchdog.rs`
(rendering at delivery), and `src/wake.rs` (the guard of item 6 in section 7,
and the dated case's two fittings in section 8).

**weforge-method, tests that quote what changes.** These assert the present
words or behavior and change in the same part as what they quote. The list is
the review's and is a floor for the plan.

- `tests/fragment.rs`: the paragraphs of "The handoff" and "The briefing" are
  asserted whole, and the restart's command in `docs/delivery.md`, step 2, is
  parsed and run.
- `tests/liaison.rs`: phrases of "What you answer and what you bring" and
  "When a proposal reaches you".
- `tests/channel_message.rs`, `tests/channel_send.rs`, `tests/channel_mcp.rs`,
  `tests/channel_command.rs`, and `tests/watchdog_lifecycle.rs`: the "How to
  answer" block, the preview's tail, the reminder's opening, that an `alert`
  and a delivery send the stored description, and the command's help.
- `tests/wake.rs`: that an attached Mayor is not reset.

**weforge-commons**: a new record; a line under ADR 0016's Status; the
`README.md` index, which lists every record; one sentence in
`CONTRIBUTING.md` where it speaks of a decision that needs the operator.

**The city's own files**, which are the Mayor's: the Mayor's prompt where it
speaks of a restart of the city's host and of the workstations; the
reminders of a due handoff and of a due fresh start in `city.toml`, the
Mayor's and the liaison's, which both say "never in the middle of an
exchange with the operator"; and `AGENTS.md` where it restates any of this.

**Acts.** An act is written by the hand of the change it serves and is kept
on the city's host. Each act written after the record lands follows section
4, and its charge names the record. Whether weforge-infra holds a shared act
or a document that describes one is for the plan to read `[unverified]`.

**What only a private pack can hold.** A city's charters for its liaison and
its Mayor are private and may restate a rule about presence or time. Their
owner reads them against the test. This change names that seam and edits
nothing there.

### 12. How it rolls out

The operator's reason for designing this properly was that changing how they
and the city work together is risky. So it lands in steps, each of which can
be read before the next, and nothing about which decisions are theirs or when
silence passes changes at any step.

1. **Nothing live changes before approval.** This spec changes no prompt,
   skill, order, or decision.
2. **The record first.** The ADR in weforge-commons, so that the texts can
   cite it.
3. **The texts.** One part of weforge-method that changes no program, only
   texts and the tests that quote them, so the pin carries it to the city at
   its merge. From its delivery the liaison and
   the Mayor write items in the new form by hand, while the tool still prints
   the old answer block beneath them.
4. **One reading of the open queue.** At the first start after that delivery
   the Mayor reads each open proposal against the test and closes it or puts
   it again.
5. **The program.** The fields, the renderer, and the reading, with the lines
   of the texts that name them. It reaches the city with the next deploy of
   the pack's programs.
6. **The city's own files**, by the Mayor after step 3. Each act written
   after step 2 follows the record.
7. **Seven days after step 5**, the Mayor reads `gc weforge-method asked` and
   writes its lines on this change's epic beside the baseline. Small fixes
   found in using the new form go to the Mayor and are dispatched without
   delay, by the standing decision of 2026-11-16 on a quick fix to something
   that has just landed.

One piece waits for the operator and holds nothing else: whether the city
may act on a thing of the operator's own (For the operator, 1). The texts
land with section 2's test 2 as written, under which such a thing is asked.
If the operator gives the rule, it is added by a small change to the two
texts and the record.

The way back at any step is a revert of that part's merge. The fields are
optional, so a text reverted to the old form still sends.

One figure to read in the first week is the count of rings (section 5). The
rule for the ring is the liaison's answer in the operator's part, and the
count shows whether it is right.

### 13. Beside the changes in flight

- **factory-definition.** Its work on a proposal's deadline merged to `main`
  on 2026-12-22, after this design's first reading. It makes the deadline
  depend on `proposal_deadline`, in the liaison's prompt, the Mayor's
  fragment, `src/channel/`, `src/watchdog.rs`, `commands/escalate/help.md`,
  and `docs/delivery.md`. Three things in its program meet this design:
  - It adds a field to the proposal, `unclocked`, for one that waits for the
    operator's answer because the city sets no deadline, and renders it as
    "waits for your answer". That is this design's `needs: word` with `waits`.
    One fact has one field. This change's part 3 builds second, so it makes
    them one: `needs` is the field that is written, and a record that holds
    `unclocked` and no `needs` reads as a word. The rendering says the same
    thing as today's, on the first screen's silence line.
  - Where the city sets no deadline it turns every proposal into one that
    waits (`Proposal::under`). The fields of this design pass through that
    unchanged.
  - It adds a delivery that is recorded and rings nothing, for a city with no
    carrier. The reading counts such a delivery as no ring.

  What remains on the branch `factory-definition-city` adds
  `agents/mayor/prompt.template.md` to the pack, with the defaults and the
  template a city is made from, and touches `src/channel/` and
  `src/watchdog.rs` again in a few lines. Every part of this change is
  written against `main` as it stands when the part starts. This design's
  wording holds either way: "what silence does" reads the deadline where the
  city sets one and says it never passes where the city sets none. The rule
  for a restart of the city's host is this city's own fact; it sits in the
  city's own prompt today and moves to the slot for a city's facts under that
  change's plan, and this change's part for the city edits whichever holds it
  then. The Mayor owns the order of the two.
- **workflow-deep-dive.** Its design gives the wait record a key that names
  what a step waits for, a bead and its close among the forms; section 8
  here says which bead. Its design for a banked reset already has the press
  asked a day ahead, and section 10 shows that item under this form. It owns
  the card's head; this change adds nothing to the card.
- **lost-wakeup-alarm.** Its case C counts an escalation as a
  named wait. A step that waits on a proposal by a blocking edge is therefore
  named, and nothing is added to its record.
- **design-desk.** A design that waits for the operator is a
  sitting or a word in this design's terms, queued in the form of section 3.
  Its queue and its record are its own. Its decision on when the pinch route
  is taken stands, and the wording is not edited here (For the operator, 7).
- **change-path** and **merged-is-running.** They remove the largest cause
  of acts, a deploy from a workstation. Section 4 holds for the acts that
  remain, and this design does not depend on any of them going.
- **liaison-record.** It owns the liaison's card and the order that asks
  for it. That order's mail and its comments, the reference, and the
  notebook's skill speak of the operator's "morning" for an hour that is a
  schedule in UTC. The card passes the test as it is, since it carries its
  own date; the wording is that change's to correct when it next touches
  those files, and the Mayor tells its hand.

### 14. What was weighed and left

- **A reminder for the whole queue in place of one for each waiting item.**
  ADR 0016 has a waiting proposal remind every 72 hours, each on its own. One
  reminder for all would ring less as the queue grows. It is left: ADR 0016
  is settled ground, three items wait today, and the reading will show
  whether rings are a cost (For the operator, 6).
- **A face of its own for the queue.** The liaison gives the queue in the
  conversation, which is where the operator already is. A page would be
  machinery to keep.
- **A limit on how many items may wait** (library record, 13). Nothing is
  gained by refusing an item that is ready; the reading shows the count.
- **Refusing more than relative days in the tool, or in more than the ask.**
  "Now" and "as soon as" are too common in honest prose to refuse by pattern,
  and in the fields that tell where a change stands a day word can be honest.
  They stay rules of the text, and the reading counts the day words.
- **Ringing every item once when it is ready, or only an item with a date.**
  The designer put both. The liaison chose a rule between them at approval
  (section 5).
- **A yes asked by the act before it starts.** The notice an act already
  gives is the time in which it can be stopped, so a prompt would add a step
  and no safety.
- **A counter of rings on each bead, and the cause as a label.** The times
  the channel already stamps give the count within one reminder, and a second
  label would be read as the proposal's slug. Both were in this design's
  first draft and were taken out at the review.
- **Required fields.** An old caller would then fail to send, and a proposal
  that cannot be sent is worse than one that lacks a line.
- **Rewriting open proposals in place.** Their text is a record of what was
  put. One whose ground has moved is closed and put again.

## Tests

For the program, in weforge-method's existing test suites, run by
`nix flake check`:

- A proposal with each new field parses from the tool's arguments and from
  the command's, and one without them parses as before.
- A proposal given no new field is recorded in the same text as before the
  change, so an open proposal made before it is found as the same proposal
  when it is asked for again, and no second bead is made for it. The
  watchdog reads such a record on an open bead.
- `needs: hand` without `waits` is refused; `needs: word` with `waits` is
  accepted and renders as a decision that silence never passes. A record
  with no `needs` reads as a hand where it waits and as a word otherwise.
- No label is added to a proposal's bead, and the watchdog names the slug of
  a proposal that carries a cause.
- The rendering carries the need, the minutes, and the silence line before
  the body, and ends with an answer that names no terminal command. With a
  liaison in the session list it names the liaison, and without one the
  Mayor.
- A relative day in the ask is refused by `escalate`, and one in a text that
  carries no proposal by `alert`, with a message that says to write the
  date; the same text with a date passes, and so does a day word in the
  position.
- `lapses_at` sets the bead's due date; one in the past is refused, and so is
  a deadline later than the lapse.
- A delivery by the watchdog and an `alert` with a bead send what the
  proposal reads at that moment: a moved deadline shows. A bead whose record
  cannot be parsed is sent as its stored description.
- The wake's dated case names a proposal's change in its mail, and reads a
  proposal that is in progress.
- `asked` over a fixture store, at a clock the test sets by the suite's own
  means, gives the counts, the sum, the ranking, and the two marks; a
  proposal with no fields is counted as not stated, and fewer than five
  closed give the count and the longest wait.
- The sweep restarts an idle Mayor with owed mail past the limit while a
  terminal is attached in which no key was pressed within the limit. It does
  not restart one in which a key was, and still not one that waits on a
  prompt.

For the texts, the checks that render the prompts and lint the pack run as
they do. The tests that quote a paragraph this change rewrites (section 11)
are changed with it, and each keeps the fewest words that still prove the
rule is present. No new test asserts the wording of a rule.

What no test may freeze: the words of any rule, the list of causes, the
figures in the reading's example, and the rendering beyond the order and the
presence of the lines named above.

## The records

A record is named here by its title and takes the next free number when its
part is built, as weforge-commons' `CONTRIBUTING.md` has it since 2026-12-22.

- **weforge-commons, a new record**: what the city puts to the operator
  holds whatever the operator's state is. It holds the test, the four kinds,
  the item's form, and the act's rules, and says that it renders the
  operator's decisions of 2026-12-18 and 2026-12-22. ADR 0016 gains a line
  under Status that says two things: the form of a proposal is extended by
  the new record; and a no holds from the moment it is given, with its
  reason asked for afterwards, where ADR 0016 speaks of a no with a reason
  (the liaison's answer, 1). ADR 0016's doors, its window, and its reminders
  are untouched.
- **weforge-method, a new record**: the channel's proposal carries what it
  needs of the operator, is rendered for a phone, and is counted by one
  reading. It records why fields were added to the proposal, why the cause
  is not a label, and why the count is a command and not a mail. ADR 0021
  and ADR 0029 each gain a line under Status.
- **The operator's standing decisions.** None is written by this change.
  Two are named for the operator to read again (For the operator, 4 and 5).

## The parts, in order

1. **weforge-commons: the record.** The new record, the line on ADR 0016, the
   index in `README.md`, and the sentence in `CONTRIBUTING.md`. It waits on
   nothing but approval. Done when it is merged there.
2. **weforge-method: the texts.** The liaison's prompt, the Mayor's fragment,
   the two skills, `docs/delivery.md`, the way in written once in
   `docs/reference.md`, weforge-method's record, and the tests that quote
   those texts. It changes no program. It waits on part 1, whose record it
   cites, and is written against `main` as it then stands. Done when it is
   merged, the pin has carried it to the city, and the Mayor has read the
   open queue against it (section 12, step 4).
3. **weforge-method: the program.** The fields, the renderer, the refusal,
   rendering at send time, the dated case's fittings, `asked`, and the
   sweep's guard, with the help, the reference, the tests, and the lines of
   part 2's texts that name the fields. It waits on part 2. It makes `needs`
   and `unclocked` one. Where what remains of factory-definition's city part
   has not yet merged, the Mayor orders the two, since both edit
   `src/channel/`. Its programs reach the city by a deploy, which the Mayor
   dispatches as `docs/delivery.md` has it. Done when it is merged and
   deployed, and a proposal sent in the city shows the first screen.
4. **The city's own files.** The Mayor's, after part 2 is delivered. Done
   when the Mayor's change to them is merged in the city's repository.

No part is in weforge-infra. The act's rules reach each act through its
charge, from part 1 on. If the plan finds a shared act or its document there
(section 11), that is a fifth part for that rig's hand, and Completion counts
it.

## Completion

- Parts 1 to 4 are merged at their homes, part 2 is delivered to the city by
  the pin, and part 3 by its deploy.
- The Mayor has read each proposal that was open at part 2's delivery against
  the test, and closed it or put it again.
- A proposal sent after part 3 shows its need and minutes on its first
  screen, and can be answered in a few words to the liaison.
- `gc weforge-method asked` has been read seven days after part 3's delivery,
  and its lines are on the change's epic beside the baseline.

## The outside review

The spec at `915e4115`, which is `2c829e18` since a rebase onto `main` that
changed no line of it, was reviewed on 2026-12-22 by Gemini 4 Neon (High),
run through the Antigravity CLI in its read-only mode. The run's transcript
names `gemini-4-neon-high` as the model of each of its 34 model records and
names no other. It read weforge-method at `6443f104` and the branch
`factory-definition-city` at `05a77f46`, weforge-commons at `e26ac39`, and
the city's own files at `224740d`. Its verdict was approvable after revision.
The designer checked each finding against the live files before deciding it.

1. **A `cause` label would be read as the proposal's slug** (blocking).
   Confirmed in `slug_of`. Taken another way: the cause is kept in the
   proposal's record and is no label (section 3).
2. **New fields would stop an old proposal from being found or parsed**
   (blocking). Confirmed: the record's text is compared exactly. Taken: a
   field not given is not written, and `needs` is read and never written back
   (section 3; Tests).
3. **Removing the attached guard breaks the liaison's third condition**
   (blocking). Confirmed: the sweep cannot see unsent typing. Taken another
   way: the guard is narrowed to a key pressed within the limit, marked
   unverified, and is not built if the plan cannot establish the reading
   (section 7, item 6). The liaison is told with the approval request.
4. **The order of the tests let a reversible act pass ahead of what is the
   operator's, and left out two kinds** (blocking). Confirmed against
   weforge-commons' record of 2026-12-22, which merged after the designer's
   reading. Taken: the operator's kinds stand second, in that record's own
   list (section 2).
5. **The branch in flight already models a proposal that waits for a word**
   (blocking). Confirmed in the branch, and it merged to `main` while the
   triage ran. Taken: one fact has one field, and this change's part 3 makes
   them one (sections 3 and 13).
6. **The act's rules** (blocking), in four parts. That a script cannot
   suspend an order, which is a change to the city's configuration:
   confirmed and taken, and then changed by the liaison at approval: nothing
   is suspended while an act waits, and what it must not cross is settled
   when it starts. That no command lists the sessions a person works in:
   confirmed and taken, the act lists what it can read and the mark is
   unverified. That
   many acts are steps at a site and no script: confirmed and taken, the
   rules are split. That the act's notice may not wake the liaison in five
   minutes: declined. The broadcast, its notify, and its five minutes are
   the present design and are not changed; the notify asks for a turn as it
   is sent; and the Mayor's advance ask, which is what goes, was answered
   for a time nobody knew.
7. **Readers the design missed** (should fix). Confirmed for the tests, the
   liaison's reminder in the city's configuration, weforge-commons' index,
   the order's mail, and the store's functions. Taken as a floor for the plan
   (section 11).
8. **Claims that had drifted** (should fix). The count of 16 day words needed
   "this afternoon" in the list: taken. The dated case's two gaps for a
   proposal: taken (section 8). The wait record across scopes is
   workflow-deep-dive's: taken. The claim about city-move was wrong and is
   removed. Records are named by title: taken. A wrong cross-reference:
   corrected.
9. **Decision records** (should fix). The decisions of 2026-11-29 and
   2026-11-30 on an act's form were missing: added, and read by their reason
   (For the operator, 5). The edit to the derivation skill reopened a
   decision made with the operator in the chair: removed, and left as an
   observation (For the operator, 7). Dropped conditions in five records:
   restored. The banked reset beside workflow-deep-dive: corrected (section
   10). The bare no against ADR 0016: recorded (The records).
10. **Answers from silence that were not listed** (should fix). Taken: the
    ring is marked the operator's and named at the top, and the list gains
    the items the finding names. The yes asked by an act is taken out
    instead of listed (section 14).
11. **Buildability** (should fix). Taken: the refusal's field and words, the
    reading's window, cohort, and small counts, a completion for each part,
    the deploy and its owner, and the part in weforge-infra, which is no
    longer one.
12. **Spelling and the serial comma** (minor). Taken, in a pass over the
    whole text.
13. **Ringing every item makes the queue a push channel** (design). The
    designer kept the rule and named the choice as the operator's. The
    liaison settled it at approval, in the operator's part: an item rings
    where it carries a date or the city's work stands still on it (section
    5).
14. **Refusing day words is brittle** (design). Taken another way: the
    refusal is held to the ask, where the word is wrong on any other day, and
    the other fields are counted and not refused. It stays a refusal because
    the caller is a session that reads it and sends again.
15. **The measurement is over-built** (design). Taken in part: the counter
    of rings and the label are gone, the list of causes is given by the
    help, and the minutes are called an estimate. The five fields and the due
    date stay, each for a reader that exists.

The reviewer could not read the private repositories, the upstream program
that runs the sessions, or the library's record, and ran no command of the
city.

## Answered from silence

Each was answered by the designer, with no one in the chair. The one marked
*the operator's* is an answer the operator would have given, and is theirs to
correct. The liaison's answers are not here: they are recorded as the
liaison's under Decided and proposed, and an item the liaison answered or
changed at approval says so in its place.

1. *The operator's.* **The look of an item on the phone**: the ask, the
   need, the minutes, why it is theirs, what stands still, and what silence
   does on the first screen, in that order; the body after. Reason: the
   decision of 2026-12-21 that a question is one they can read and answer on
   a phone, and the first screen is what a phone shows.
2. **An account is given for the city's own act, inside its work and on its
   own things, that the city can put back.** Reason: ADR 0016's first door
   leaves out what the Mayor can try and reverse, and the liaison's answer 2
   confirms that the reasons of the decisions of 2026-11-16 and 2026-12-12
   reach this far.
3. **The way in when no session answers is written in the pack's reference
   and the city's own instructions.** Reason: the liaison's answer 1 asks
   that it be written once where the operator can find it, and those are the
   two places a person reads for how the city is reached.
4. **Five fields, optional in the program and required by the text**, kept in
   the proposal's record, with the cause no label. Reason: section 3.
5. **The tool refuses a relative day in the ask and nothing else by
   pattern.** Reason: in the ask it is wrong on any other day, whatever the
   sentence, and the caller reads the refusal and sends again.
6. **A lapse is the bead's due date, apart from the deadline.** Reason: the
   dated case and the item list already read it, so no reader is added.
7. **When the phone rings** is no longer answered from silence: the liaison
   answered it at approval (the liaison at approval, 1).
8. **Where the head of the queue is given** is no longer answered from
   silence: the liaison changed it at approval (the liaison at approval, 3
   and 4).
9. **Accounts are given together, one line each, and never ring.**
10. **The reading is a command that nobody is mailed**, read by the liaison
    on request and by the Mayor weekly. Reason: a mailed report is one more
    thing that arrives on the city's clock.
11. **The reading counts proposals and not sittings or the liaison's own
    questions**, and counts rings from the times already stamped. Reason:
    section 9.
12. **The time to close is given as the city's cost, by a half and a
    nine-in-ten mark.**
13. **The act's rules live in weforge-commons** and are named by the Mayor's
    charge for an act. Reason: acts are written in several repositories.
14. **Open proposals are closed and put again, and not edited.**
15. **The texts land before the program.** Reason: the rules do not depend on
    the fields, and a part with no program reaches the city at its merge.
16. **The operator's "morning" in the card's order and the notebook's skill
    is left to liaison-record.** Reason: the card passes the test as it is,
    and that change holds those files now.
17. **The waiting proposal's reminder every 72 hours stays.** Reason:
    ADR 0016 is settled ground.
18. **What the operator declares of their availability is used only as a
    dated decision of theirs.** Reason: it is then a record with an end, and
    no model of the operator is kept.
19. **A lapse nearer than 24 hours is accepted by the tool and counted by the
    reading.** Reason: a refusal would leave the thing to lapse unasked, and
    the count shows the workflow to redesign.
20. **Before a restart the city controls and before a fresh start, the
    liaison leaves one line in the conversation in every case.** Reason: it
    cannot see whether anyone reads, and a line costs a reader nothing.
21. **The second place in the liaison's order becomes the matter of the
    operator's latest message, and the queue is given at one item to two
    lines.** Reason: what they are in the middle of outside the conversation
    is not the liaison's to know, and two lines is what a phone shows of an
    item.
22. **A further bead for a hand a person works in is queued for that person
    and not given by a restart.** Reason: the restart would end a session
    whose state only they know.
23. **The Mayor's handoff is never taken between a person's message and the
    reply to it**, in place of never in the middle of an exchange. Reason:
    the Mayor can see a message and cannot see an exchange.
24. **An act that restarts the city's host prints what it will interrupt and
    is stopped within its notice; no prompt is added.** Reason: section 4,
    rule 7.
25. **What an act must not cross** is no longer answered from silence: the
    liaison changed it at approval (the liaison at approval, 5).
26. **The stuck Mayor's guard is narrowed to a key pressed within the
    limit.** Reason: it is the one reading that holds the liaison's third
    condition (section 7, item 6). The liaison confirmed it at approval.
27. **The operator's word on a wait across scopes is named in the waiting
    bead's note until the wait record's key is built.** Reason: the key is
    another change's.

## Non-goals

- Which decisions are the operator's. The liaison's and the Mayor's texts and
  the operator's decisions say that, and this design moves no line there.
- When silence passes a proposal. That is ADR 0016, ADR 0031's setting, and
  the operator's decisions.
- Removing acts of the hand. Each goes when its cause goes, by a change of
  its own; this design makes the causes visible.
- How a deploy runs. Section 4 holds for whatever act remains.
- The operator's own tools and record, and anything in a private pack.
- A page, a dashboard, or an app for the queue.
- A sitting's own conduct: how a design session or a session the operator
  runs is carried out.

## Constraints

- No live workflow changes before this spec is approved.
- ADR 0016's three doors, its window, its floor of 24 hours, and its reminders
  stand. ADR 0028 stands: no path to the operator depends on the liaison
  being alive.
- A proposal made before the change must still send, be found again, and pass
  or wait as it would have.
- No session changes its own instructions. Every text here changes by a
  change to its repository.
- Public text says nothing of the operator's hours, whereabouts, or habits.
  The fields added to a proposal describe the act and not the person: what it
  needs, about how long it takes, what causes it.
- Nothing the city sends tells the operator to answer sooner than 24 hours.

## Library

The need: how a system of autonomous agents hands decisions and manual acts
to one person whose availability it cannot observe, as a decision among
techniques, to settle the form of an item, what replaces a time for an act of
the hand, when the system rings, and what measure shows the person's time.

Form: citations. The record is
`pentaxis93-library: citations/weforge-method/2026-12-22-operator-state-design.md`.
The design's own judgment rests on its passages 1, 3, 4, 6, 7, 11, and 13
where the text above says so. The library held nothing adequate on reminder
design for one person, on silence as consent beyond one passage, or on what
a system does when a person never answers; the record lists the terms
searched. The record lists six corrections to the library's catalog.

## For the operator

1. **The one rule that waits for the operator, and does not pass on their
   silence.** May the city act on a thing of the operator's own without
   asking, where it can see for itself that nothing of theirs still uses the
   thing, and has kept it whole at a named place before removing or changing
   it? The designer's recommendation is yes, within those two conditions and
   never outside the city's work: the wait for a yes costs time of unknown
   length for something kept whole. The case against is that only the
   operator knows whether they have finished with a thing of theirs, and the
   city's view of what still uses it can be wrong. The liaison puts it to the
   operator. Until they answer, such a thing is asked as a word, in one line,
   and nothing else waits on it.
2. **When the phone rings.** Answered by the liaison in the operator's part:
   an item rings once where it carries a date or where work of the city
   stands still on it, and every other item waits in the queue and stands at
   the end of the liaison's latest message when its turn comes. The designer
   had put two other courses, every item once or only an item with a date.
   The reading's count of rings is the evidence to correct it by.
3. **The notebook keeps no note of the operator's hours or whereabouts.** It
   is derived from the decision of 2026-12-22, and it narrows a notebook
   that today may hold any subject, so it is named for the operator to see.
4. **A standing decision whose wording is overtaken.** The decision of
   2026-12-02 on a banked reset asks the city to place the press inside the
   operator's waking hours. The decision of 2026-12-22 has the city not know
   those hours, and it is the later one. Section 10 shows the case under the
   new form. The liaison takes the older wording to the operator.
5. **Two decisions read by their reason.** The decisions of 2026-11-29 and
   2026-11-30 have an act end by printing the lines to send back. This
   design keeps their form, one run that stops at its first failure and
   checks itself, and has nothing sent back that the city can read itself,
   so the lines are printed only where it cannot. The reason those decisions
   give is the cost of pasting, which this lowers. If the operator wants the
   lines in every case, section 4's rule 2 is the place to correct.
6. **An observation on the 72-hour reminder.** ADR 0016 has each waiting
   proposal remind on its own every 72 hours, without end. With the queue
   given whenever the operator comes, the designer believes one reminder for
   the whole queue would serve better as the queue grows, and more so in a
   city that sets no deadline, where every proposal waits. It is designed on
   as it stands. The reading's count of rings is the evidence to decide it
   by.
7. **An observation on the pinch route's wording.** The derivation skill
   takes the pinch route when the operator's time "will not come before the
   design holds up work", which asks for a forecast of their time. A wording
   the store can show is: when a question is theirs and ready work already
   waits on the design. The present wording was kept by a decision made with
   the operator in the chair, in design-desk, so this design leaves it.
8. **Answers given in the operator's part**: the liaison's four answers in
   the session and its answers and changes at approval, both under Decided
   and proposed, and Answered from silence, 1.

## Unverified repository claims (for the plan)

- A command an act can call gives the charge's record of each open session,
  so that the act can mark the sessions a person works in.
- The terminal server's time of a client's last activity moves on a key
  pressed and not on the session's output.
- Whether weforge-infra holds a shared act or a document that describes one.

## Mid-session asks

- Which change today's third specimen was, a branch that waits for the
  operator's yes. Asked of the Mayor, and answered.

## Left to the plan

- The exact lines of the rendering, within the order section 3 gives, and the
  preview's tail within its 140 characters.
- The exact words of each text change in section 11, within the rule each
  carries.
- The reading's name for each line and its exact layout at phone width.
- How the city reads an act's result after its own restart, and what an act
  prints where it stops.
- The tags of `cause` that the help starts with, from the baseline's own.
- How the sweep asks the terminal server, and what it does where the server
  does not answer: the guard then holds as it does today.
- Which of `needs` and `unclocked` is kept in the program's own types, given
  that one field is written.
- The order of this change's parts 2 and 3 against what remains of
  factory-definition's city part.
