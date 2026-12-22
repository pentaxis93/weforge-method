# operator-state: design

Date: 2026-12-22

Slug: operator-state

Home: weforge-method, with weforge-commons, the city's own files and
weforge-infra

Status: derived alone, on the pinch route, on 2026-12-22, by a hand of the
weforge-method rig on Claude Fable 5.2 (`claude-fable-5-2`), from the Mayor's
charge of 2026-12-22 19:32Z and the brief on the change's epic. The operator
was not in the chair, and the liaison held the operator's part: it answered
four questions on 2026-12-22 19:53Z, recorded below as the liaison's. Every
other answer that would have been the operator's is marked so under Answered
from silence.

Sources, read on 2026-12-22: weforge-method at `6443f104` (`main`), and its
branch `factory-definition-city` at `05a77f46`; weforge-commons at `5b70b5e`;
the city's own files at `224740d`; the city's store, for the operator's
decisions and the proposals of 2026-12-06 to 2026-12-22. The method is the
skill `weforge-method.derivation` at `6443f104`. The channel's, the
watchdog's and the wake's code were read by a delegated reader that gave a
file and line for each claim; the claims this design leans on were read again
by the designer. A claim that no source established is marked `[unverified]`.

## In short

No session can know what hour it is for the operator, whether they are at a
keyboard, what they are in the middle of, what they have read or how soon
they will answer. The city has kept guessing, and the guesses went wrong in
many small ways. This design stops the guessing by a single test and applies
it everywhere the city reaches the operator.

- **The test.** Whatever the city puts to the operator must be just as right
  if they read it now, tomorrow or in a week, at any hour and from any device.
  Where lateness changes something, the item says what, and by which date.
- **Four kinds, told apart by what silence does.** An account (the city
  acted, and says how to put it back), a word (a decision that is theirs), a
  hand (an act no session can do) and a sitting (their time in a session).
- **Every item is whole.** Its first screen says what is asked, what it needs
  of them (a word, or their hand at which device), about how many minutes,
  and why it is theirs. A word is answered to the liaison in a few words, on
  a phone.
- **An act of the hand is valid whenever it is run.** It checks the city's
  state itself, gives its own notice, reports its own result, and nothing is
  scheduled for the moment the operator might run it.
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
3. **A Mayor that is stuck is restarted even while a terminal is attached to
   it** (the liaison's answer, 3).
4. **How an item looks on the phone**: the need, the minutes and what silence
   does first, the body after (Answered from silence, 1).
5. **The liaison's notebook keeps no note of the operator's hours or
   whereabouts.** This is derived from the decision of 2026-12-22 and not
   answered from silence, but it narrows what the notebook may hold, so it is
   named here (Design, section 6).
6. **The older decision on a banked reset** asks the city to know the
   operator's waking hours. The later decision of 2026-12-22 carries the
   case, and the liaison takes the older wording to the operator (the
   liaison's answer, 4).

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
   read and answer on a phone.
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
   need something only the operator holds. Reason: their attention goes to
   what only they can give.
8. **2026-11-28, what may stop work.** Only a real dependency stops work, and
   every wait names something that can be checked: a merge, another bead, a
   machine reading, the operator's word.
9. **2026-12-12, the operator's answer to an open question in an envoy
   brainstorm.** The operator is not a gate on the city's work. Reason:
   waiting on them loses the work's time, and a choice that is a little off
   is fixed later at less cost than the wait.
10. **2026-12-14, a rule in the city's records that binds how work is done.**
    A rule binds only by a reason that carries weight, and reaches no further
    than that reason.
11. **2026-12-19, building internal machinery.** Less is better. New
    machinery is built only where what exists cannot carry the work, and the
    design says why. Reason: everything the city builds must be kept working
    by its own sessions for its whole life.
12. **2026-12-19, a question in a design that only the operator can answer.**
    It waits with no deadline, made ready in the queue with a recommendation.
    Reason: nothing is decided in the operator's name by their silence, and
    no clock runs on them.
13. **2026-12-21, agentic autonomy.** Agents act on their own judgment, and
    change their instructions only by the ways that already stand.
14. **2026-12-21 21:46Z, how a design is made, until 2026-12-25 14:00Z.**
    Designs are derived without the operator in the loop; an answer that would
    be theirs is labelled as answered from silence; a move that would change
    what the project is waits for them and never passes on silence.
15. **2026-12-22 19:31Z, on this change's epic.** This design opens now, with
    the liaison in the operator's part; the operator corrects it afterwards.

### The repositories' ground

- weforge-commons ADR 0016: a decision that needs the operator is a proposal
  that passes by lazy consensus, through three doors and nothing else; a
  proposal that waits on an act only a hand can do never passes by silence,
  and its reminder repeats every 72 hours.
- weforge-commons ADR 0028: the operator's conversation is the liaison's, a
  proposal reaches the liaison first, and no path to the operator depends on
  the liaison being alive.
- weforge-commons ADR 0031 (its status reads Proposed): whether silence
  passes a proposal is an autonomy setting of the city, `proposal_deadline`,
  which the operator alone holds. The branch `factory-definition-city`
  carries it into the liaison's and the Mayor's texts and the channel.
- weforge-method's liaison prompt already says that the operator is not a
  gate, that one reply carries one matter, and that the city does not wait
  for them. The Mayor's fragment already says that a session someone is
  attached to is not a present operator. This design builds on both.

### Decided by the operator in this session

None. The operator was not in the chair.

### Answered by the liaison, in the operator's part, in this session

The designer mailed the liaison four questions at 19:46Z and it answered at
19:53Z. The answers are the liaison's own, given under the operator's
decision of 2026-12-22 19:31Z, for the operator to correct. They are on the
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
2. **Something small, the operator's own and reversible.**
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
     machines, private records and other projects. What has been published or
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

### Proposed by this design

1. **One test** governs everything the city puts to the operator: it holds
   whenever it is read (section 1).
2. **Four kinds** of thing are put to the operator, told apart by what
   silence does (section 2).
3. **An item is whole**, and its first screen says what it needs of them
   (section 3).
4. **An act of the hand is valid whenever it is run** and reports itself
   (section 4).
5. **One queue, one ring.** The operator's queue is the liaison's items to
   the operator; an item rings once, and never to ask about their state
   (section 5).
6. **The city writes no time of theirs.** Times are UTC, read from a record
   in the turn they are written, and the notebook keeps none of the
   operator's hours (section 6).
7. **A session a person works in** is known by its charge's record and by
   their messages, and by nothing else (section 7).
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

**The test.** A text, a plan, a check or a step of a program that reaches the
operator passes when it would be just as right if they read it or acted on it
now, in an hour, tomorrow or in a week, at any hour and from any device. Where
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
The first that fits decides.

1. **A decision on record settles it.** The liaison or the Mayor answers from
   the record and cites it. Nothing is put to the operator.
2. **A session can see the truth of it.** It turns on what the system does,
   what each option costs and what can be undone. The liaison or the Mayor
   answers by its own judgment, records the answer as its own, and gives an
   account.
3. **It is inside the city's work, on the city's own things, and the city
   can put it back itself with nothing lost meanwhile.** It is done, recorded
   with how to put it back, and told as an account. ADR 0016's first door
   already leaves out a choice the Mayor can try and reverse. A thing of the
   operator's own, such as a branch a session of theirs made, is not covered:
   only they know whether they have finished with it. It is asked as a word,
   in one line, and the work is arranged so that nothing else waits on it.
   Whether the city may act on such a thing where it can see that nothing of
   theirs still uses it, and has kept it whole at a named place, waits for
   the operator (the liaison's answer, 2; For the operator, 1). Nothing
   outside the city's work is ever covered: their accounts, machines, private
   records and other projects. And what has been published or sent cannot be
   put back, so it is never an account.
4. **It is one of the kinds only they decide**: a trade-off of values, what
   the project is, their money, a public commitment in their name. It is a
   word.
5. **No session can do it.** It is a hand. Before it is put, the Mayor has
   seen why no session can, and the item says so.

A sitting is opened by the operator, the active pole, as the Mayor's fragment
already says. The city makes it ready and queues it, and never calls for one.

What waits for the operator, then, is what cannot be put back, what is of a
kind only they decide, and what is their own. That a matter concerns them, or
that they would like to know of it, is met by an account.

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
- For a hand: nothing is sent back. Where the city truly cannot read the
  result, the item says exactly what to paste and why the city cannot read
  it.

**What an item never holds**:

- A relative day or part of a day: today, tonight, tomorrow, yesterday, this
  morning, this evening. On another day the word is wrong.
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
the proposal, the position, the options, the reason, the deadline and a block
headed "How to answer" (`answer_section` in `src/channel/message.rs`). That
block tells the operator to attach to the Mayor's session on the city's host,
or to list the proposal and comment on it with store commands. Neither can be
done on a phone. The change to the program is small and is made in the one
renderer:

- A proposal gains five optional fields, on the `escalate` tool and the
  command alike:

  | Field | Value | Read by |
  | --- | --- | --- |
  | `needs` | `word` or `hand`; `hand` where `waits` is set and nothing is given, else `word` | the renderer; the reading of section 9 |
  | `takes_minutes` | a whole number of minutes | the renderer; the reading |
  | `cause` | a short tag in kebab case, written to the bead as the label `cause:<tag>` | the reading |
  | `lapses_at` | a UTC time in the future, written to the bead as its due date | the wake's dated case; the liaison's item list; the reading |
  | `send_back` | one line: what the operator must paste, and why the city cannot read it | the renderer; the reading |

  `needs: hand` requires `waits`, since ADR 0016 never lets silence pass an
  act of the hand. `needs: word` with `waits` is a decision that silence
  never passes, which the decisions of 2026-12-19 and 2026-12-21 require and
  which the tool cannot say today: its only text for `waits` is that the
  proposal "waits on a hand outside the city".
- The renderer puts the need, the minutes and the silence line directly
  under the preview, ahead of the body. The preview's tail names the need
  where it names the deadline or "waits on a hand" today.
- The "How to answer" block becomes the answer of this section: a few words
  to the liaison, or to the Mayor where the city's session list shows no
  liaison, which `escalate` already reads. The store commands leave the
  item.
- `escalate` and the liaison's `alert` refuse a text that holds a relative
  day (the first item of the list above), and say to write the date. This is
  the one rule of the list that a program can hold without judging prose, and
  it is the one the specimens show most: 16 of 39 proposals held such a word.
  A limit holds only where something checks it without anyone remembering.
- What is sent is rendered when it is sent. Today the watchdog's delivery and
  `alert` with a bead send the description stored when the bead was made
  (the delivery in `escalations`, `src/watchdog.rs`, and `alert_with` in
  `src/channel/mod.rs`), so a moved deadline and the count of open proposals
  are stale in them; the reminder already renders afresh.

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
operator's time goes. An act is a script or a short list of steps that the
operator runs or does at a device. Six rules hold for every act, in whatever
repository it is written.

1. **It is valid whenever it is run.** The act checks the city's state itself
   when it starts: that the commit it was tested at is still the one to
   deploy, that no reading or build it must not cross is running, that the
   city's own closed hours are not in force. Where the state forbids it, the
   act refuses, changes nothing, and says in the city's terms when it can be
   run again. The item carries no window. An act that would be wrong if run a
   day later is not ready.
2. **It prepares its own moment.** Whatever must be true just before the act
   is done by the act, counted from the moment it is run: the notice to the
   city's sessions, the mark of a planned restart, the suspension of an order.
   The Mayor arranges nothing in advance for a guessed time. Today the Mayor
   asks the liaison to set down its item before a deploy the operator will
   run at an unknown time, and the answer is stale by then; under this rule
   the act's own notice reaches the liaison and the Mayor as it reaches every
   session, and they write their records on it. The rule in one line: whoever
   controls the moment gives the notice.
3. **It says what it will interrupt, and asks once.** Before it changes
   anything, the act lists what it will stop, read at that moment: the builds
   that run, and each open session whose charge says a person works in it.
   Then it asks for one yes. The operator is at the keyboard by the fact of
   running it, and they alone know whether one of those sessions holds
   something of theirs.
4. **It reports itself.** The act's result reaches the city without the
   operator: its last step writes the outcome where the city reads it, such
   as a mail to the Mayor sent from the act, or the city reads the result
   from the machines itself. After an act that restarts the city's host, the
   city's own report of its start is that reading. A stop at a failed step is
   reported the same way, since the city is still up then. The operator
   carries nothing back. On 2026-12-22 an act asked for its closing lines to
   be given to the liaison, and the Mayor then closed the proposal on its own
   reading of both machines, noting that the lines were not needed.
5. **Its follow-up hangs on its report.** What the Mayor does next waits for
   the act's report or the city's reading, a wait that names something that
   can be checked. No check is dated to the time the operator is expected to
   have acted (section 8).
6. **One version is live.** When the city's state moves on and a newer act
   replaces an older one, the Mayor closes the older item in the same turn,
   with the reason that it is replaced and by what. The queue never holds two
   versions of one act, and the operator never has to work out which is
   current (library record, 7).

A seventh rule is the Mayor's and not the act's: **nothing waits on the act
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
the command and the ordering exist (`gc weforge-method item`). Nothing is
added but the form of section 3 for the liaison's own items, in their titles
and first lines.

**When they come.** The operator comes by speaking. The liaison answers what
they said, as its prompt has it. Then:

- It names the head of the queue in one line, the ask and the need, when the
  head is new since its last reply to them, and whenever they ask what waits.
  It does not repeat the line on every reply.
- The head is chosen by the order the prompt already gives: an item whose
  deadline or lapse would otherwise pass, then an item the city is stopped
  on, then the rest. The prompt's second place, "the thing the operator is in
  the middle of", becomes the matter of their latest message where a new
  message continues it. What they are in the middle of outside the
  conversation is not the liaison's to know.
- Asked what waits, it gives the whole queue at phone width: one item to two
  lines, the ask, the need and the minutes, and how long it has waited.
- Not taking an item changes nothing. Nothing in the queue is moved, pressed
  or asked again because it was passed over.

**Nothing is held back.** An item is queued when it is ready. It is not kept
for a moment thought better: after a session of theirs, in their morning,
when they seem free. The specimen of 2026-12-18, an act held "until after" a
session of the operator's, is the case.

**The ring.** ADR 0028 has every proposal that is the operator's reach their
phone, and the decision of 2026-12-22 has alerts go out when they are ready.
Inside that:

1. A proposal the liaison takes as the operator's rings once, in the turn the
   liaison takes it, through `alert` with the bead. The one exception is a
   turn that answers a message of the operator's: there the liaison names the
   item in the reply's last line and records it with `in_conversation`, since
   the reply is what they are reading. Whether a conversation is "under way"
   at any other time is not judged. Of the 39 proposals, 25 were recorded as
   put in conversation; this rule keeps that path for the one case a session
   can observe.
2. An item is never rung twice by the liaison. The program holds this
   already. The watchdog's reminders are ADR 0016's and are unchanged.
3. A ring that carries no proposal is for what the operator can act on and
   what costs more with each hour it waits (library record, 6). Everything
   else is a line in the conversation.
4. An account never rings.
5. Nothing rings, and nothing is written, to ask about the operator's state:
   whether they are there, when they will be, whether they saw an item.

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
   proposal, a mail or the conversation's memory. The specimen of 2026-12-18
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
states already.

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
   only notice (section 4, rule 2). The Mayor does not ask the liaison in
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
6. **A stuck Mayor is restarted whether or not a terminal is attached.** The
   wake's sweep restarts an idle Mayor that has left mail unread for 15
   minutes, unless the session is attached (`restart_mayor` in
   `src/wake.rs`). An attached terminal that nobody watches then leaves the
   city without its Mayor until the watchdog's outside check fails at an hour
   and the operator's phone rings. The attachment no longer stops the
   restart (the liaison's answer, 3). What stays: a Mayor that waits on a
   prompt is not restarted, and there is one restart for an owed mail. A
   person who writes to the Mayor in that pane is not cut off: mail counts as
   owed only if it came after the session's last activity (`owed` in
   `src/standing.rs`), so a message they send opens a turn and ends the
   condition `[unverified: that Gas City moves a session's last activity on
   a person's message; and it gives no sign of text typed and not yet
   sent]`. The change is for the Mayor alone. A hand a person works in and
   the liaison's conversation stay as they are.
7. **The briefing** is given at every start and whenever a person asks. "On
   attach" goes from the fragment, since the Mayor cannot see an attachment;
   the briefing given at the start is what a person who attaches later finds
   on the screen.

### 8. The Mayor's waits and checks

1. **A wait on the operator names the item.** A step that cannot go on until
   the operator has answered or acted waits on the proposal's bead: by a
   blocking edge in the city's scope, or by the wait record that
   lost-wakeup-alarm and design-desk define where the wait crosses scopes
   `[unverified]`. It never waits on a date.
2. **A dated check is for the city's facts and the world's.** A meter's
   reading, an expiry, a branch's end. A check is never placed at the time
   the operator is expected to have acted, and none reads "if they have not
   by then, ask again".
3. **A lapse is the item's due date.** Where an item is tied to the world's
   clock, `lapses_at` puts the date on the proposal's bead as its due date.
   The wake's dated case, which reads every open bead with a due date
   (`dated` in `src/wake.rs`), mails the Mayor on that date. The
   Mayor closes the item as lapsed, saying what was lost, or replaces it. The
   liaison's item list already reads a pointed bead's due date as the item's
   deadline and orders by it.
4. **Open proposals are read at each start.** The briefing already names the
   open proposals first. It names each with its age, and the Mayor closes or
   replaces one whose ground has moved. Age alone closes nothing.

### 9. The reading: what was asked of the operator

The operator's decision of 2026-12-21 asks that a direction say what it does
to their hours. The liaison's prompt already promises to show the operator
"how the crossings run, from the stores", and no command does it. One
read-only command is added, `gc weforge-method asked`, a subcommand of the
channel's program over the proposals in the city's store. Its form, with
invented figures:

```text
Asked of the operator · 7 days to Tue 29 Dec, 19:50Z (the 7 before)
Put          9 (17) · a word 1 (1) · your hand 8 (16)
Minutes      about 95 stated (—) · not stated 1
Rings        5 (6)
Sent back    0 (9)
Lapsing      0 inside a day (2)
Open now     2 · the oldest 3 days
Causes       workstation-deploy 4 · sign-in 3 · outside-account 1
City waited  half within 4 h · 9 in 10 within 31 h
```

- **Put** counts proposals made in the window, by `needs`.
- **Minutes** sums `takes_minutes`. It is the city's own estimate of the
  operator's time at the act, and the only figure here that is in their
  hours.
- **Rings** counts sends to the carrier for these beads. Each send adds one
  to a counter on the bead, which is new: today only the first delivery and
  the last reminder are stamped. A ring that carries no proposal leaves no
  record and is not counted.
- **Sent back** counts items with `send_back`, and **Lapsing** those whose
  lapse was nearer than 24 hours when they were put. Both should be rare, and
  each one is a workflow to redesign.
- **Causes** ranks the `cause` labels. It is the list from which the next
  redesign is chosen.
- **City waited** is the time from an item's making to its close, given as a
  half and a nine-in-ten mark and never as an average (library record, 11).
  It is the city's cost. It is not the operator's time, since it holds every
  hour they were elsewhere, which the city cannot see (library record, 3).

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
| Held a relative day word | 16 |
| Told to answer from a terminal | 39 |
| Recorded as put in conversation / rung by the watchdog, the liaison or the tool | 25 / 11 |
| By cause, read from the text | a deploy or restart from a workstation 15; a sign-in, token or key 11; another act at a workstation 4; an outside account 3; a decision 3; other 3 |
| Length of an item | half were over 2,350 characters |
| Time to close, for the hand | half within 4 hours; three were open, the oldest for 14 days |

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
| 2026-12-18, restart-batch | A deploy act was held, to be put to the operator "after" a session of theirs closed | Queued when ready. The act lists what it will interrupt and asks once (section 4, rule 3). The operator places it. |
| 2026-12-08, restart-1208 | "Run this before 23:30Z tonight, or else from 02:00Z" | No window in the item. The act refuses the city's own closed hours by itself (rule 1). First screen: your hand at a workstation, about so many minutes; what stands still until then. |
| 2026-12-07 and 2026-12-09, two sign-ins | Asked "before tomorrow's session" and "before today's session", for grants that last about an hour | The Mayor ended these on 2026-12-09: the session's own opening names what is signed out and goes on with what it can. That is the decision's second form, a late answer that degrades, and it is the model for a credential that cannot be kept live a day ahead. |
| 2026-11-30, device-keys | "By 17:30Z today if you can, so that it can ride tonight's restart", ending with lines to send back although the act read its own result back | No clock. "If it waits: it rides the first restart after it is done." Nothing sent back (rule 4). |
| 2026-12-22, restart-batch | The item asked for the act's closing lines to be given to the liaison; the Mayor closed it on its own reading | Rule 4. The same item did one thing right, and the form keeps it: it said the act cannot see a session of the operator's own, "so that one is yours to keep clear". It named what only they know and left it with them. |
| 2026-12-22, a capacity check | A one-time reset is worth most pressed when a meter nears its wall. A check was dated for the evening the operator would press, and moved as the meter moved | Put once, when the reset becomes available and at least 24 hours before the earliest time it could lapse: your hand, about a minute; it lapses on a stated date and is lost unused; pressed early it clears less. The Mayor's next reading waits on the word that it is pressed, and on the lapse date, which is the world's (section 8). When the meter reaches its wall first, the city routes around it, as it does for any wall. |
| 2026-12-22, a mirror of escapewheel.org | A branch a session of the operator's own had made stood in the way of the mirror's update. Its content was safe elsewhere; the liaison and the Mayor agreed; it waited for the operator's yes because it was theirs | A word, in one line, since only they know whether their session had finished with it: what is asked, where the content is kept, yes or no (section 2, test 3). If the operator gives the rule that waits for them, it becomes an account where the city can see that nothing of theirs still uses the thing. |
| Three proposals open on 2026-12-22, from 2026-12-08, 2026-12-11 and 2026-12-21 | One opens "asked today because" | Read again by the Mayor once the texts land (section 12), and closed, or put again in the form. |
| All 39 | "Attach to the Mayor's session", or list and comment with store commands | A few words to the liaison (section 3). |

### 11. What changes, text by text

Sections are named by their headings, since `factory-definition-city` edits
the same files and line numbers will move.

**weforge-method, the liaison's prompt** (`agents/liaison/prompt.template.md`):

- The opening: "on the operator's clock" becomes their pace.
- A new section after "The operator's part", holding section 1's test and its
  four usable things, and section 6's rules.
- "What you answer and what you bring": test 3 of section 2 as it stands,
  with a thing of the operator's own asked in one line.
- "A prompt you are told of": the two reasons that speak of overnight and
  morning are restated (section 7, item 1).
- "Your mail", the paragraph on a delivery or planned restart: the line is
  left in every case, and a restart the operator's hand controls needs no
  answer in advance (section 7, items 2 and 3).
- "When a proposal reaches you": the ring's five rules (section 5), and how a
  few words from the operator become the answer on the bead.
- "With the operator": the head of the queue, the reworded second place, the
  queue at phone width, accounts given together (sections 2 and 5).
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
  operator's hand controls. The broadcast "sent at least 5 minutes before"
  stays for a restart the Mayor controls.

**weforge-method, skills and documents**:

- `skills/derivation/SKILL.md`: the pinch route is described as taken when
  the operator's "time will not come before the design holds up work", which
  asks for a forecast of their time. It becomes: when a question is theirs
  and ready work already waits on the design, which is the decision of
  2026-12-19 as it was given and is something the store shows.
- `skills/fresh-start/SKILL.md`: the line in every case.
- `skills/notebook/SKILL.md`, "What a note holds": section 6, rule 5.
- `docs/delivery.md`, step 2, the paragraph on a deploy that restarts the
  city's host: the liaison is not asked first, and the operator does not read
  the outcome in a log; the act reports it (section 4).
- `commands/escalate/help.md` and `docs/reference.md`: the fields and the
  refusal.
- A new `commands/asked/`.

**weforge-method, programs**: `src/channel/` (the fields, the renderer, the
refusal, rendering at send time, the ring counter, the reading),
`src/bin/channel.rs`, `src/watchdog.rs` (the counter, rendering at delivery)
and `src/wake.rs` (the attachment).

**weforge-commons**: a new ADR; a line under ADR 0016's Status; one sentence
in `CONTRIBUTING.md` where it speaks of a decision that needs the operator.

**The city's own files**, which are the Mayor's: the Mayor's prompt where it
speaks of a restart of the city's host, the reminders of a due handoff in
`city.toml`, and `AGENTS.md` where it restates any of this.

**weforge-infra**: the restart act and the document that describes it follow
section 4 `[unverified: which files hold them]`.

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
   skill, order or decision.
2. **The record first.** The ADR in weforge-commons, so that the texts can
   cite it.
3. **The texts.** One part of weforge-method that changes no program, so the
   pin carries it to the city at its merge. From its delivery the liaison and
   the Mayor write items in the new form by hand, while the tool still prints
   the old answer block beneath them.
4. **One reading of the open queue.** At the first start after that delivery
   the Mayor reads each open proposal against the test and closes it or puts
   it again.
5. **The program.** The fields, the renderer and the reading, with the lines
   of the texts that name them. It reaches the city with the next deploy of
   the pack's programs.
6. **The city's own files and weforge-infra's act**, each when its owner next
   touches it, and no later than the first act written after step 3.
7. **Seven days after step 5**, the Mayor reads `gc weforge-method asked` and
   writes its lines on this change's epic beside the baseline. Small fixes
   found in using the new form go to the Mayor and are dispatched without
   delay, by the standing decision of 2026-11-16 on a quick fix to something
   that has just landed.

One piece waits for the operator and holds nothing else: whether the city
may act on a thing of the operator's own (For the operator, 1). The texts
land with section 2's test 3 as written, under which such a thing is asked.
If the operator gives the rule, it is added by a small change to the two
texts and the record.

The way back at any step is a revert of that part's merge. The fields are
optional, so a text reverted to the old form still sends.

One effect to watch in the first week: the ring's rule may raise the count of
rings, since an item that arrives outside a reply to the operator now always
rings, where before the liaison sometimes placed it in the conversation. The
reading shows it. If it does, that is the operator's to weigh against their
phone's own settings.

### 13. Beside the changes in flight

- **factory-definition, part 4** (branch `factory-definition-city`, building).
  It adds `agents/mayor/prompt.template.md` to the pack and edits the Mayor's
  fragment in place, under its present path and name, and the liaison's
  prompt. It makes a proposal's deadline depend on `proposal_deadline`, in
  both texts, in `src/channel/` and `src/watchdog.rs`, in
  `commands/escalate/help.md` and in `docs/delivery.md`. Every part of this
  change that touches those files is written against `main` as it stands when
  the part starts. This design's wording holds either way: "what silence
  does" reads the deadline where the city sets one and says it never passes
  where the city sets none. The rule for a restart of the city's host is this
  city's own fact; it sits in the city's own prompt today and moves to the
  slot for a city's facts under that change's plan, and this change's part
  for the city edits whichever holds it then. The Mayor owns the order of the
  two.
- **workflow-deep-dive.** Its section 8 has a piece that should
  wait record what it waits for, "the operator's word on a bead" among the
  forms; section 8 here says which bead. It owns the card's head; this change
  adds nothing to the card.
- **lost-wakeup-alarm.** Its case C counts an escalation as a
  named wait. A step that waits on a proposal by a blocking edge is therefore
  named, and nothing is added to its record.
- **design-desk.** A design that waits for the operator is a
  sitting or a word in this design's terms, queued in the form of section 3.
  Its queue and its record are its own.
- **change-path** and **merged-is-running.** They remove the largest cause
  of acts, a deploy from a workstation. Section 4 holds for the acts that
  remain, and this design does not depend on any of them going.
- **liaison-record.** It owns the liaison's card and the order that asks
  for it. That order's comments and the notebook's skill speak of
  "the operator's morning" for an hour that is a schedule in UTC. The card
  passes the test as it is, since it carries its own date; the wording is
  that change's to correct when it next touches those files, and the Mayor
  tells its hand.
- **city-move.** It keeps a reading of the time to an answer on the
  phone `[unverified]`. The reading here does not time the operator, and the
  two stay apart.

### 14. What was weighed and left

- **A reminder for the whole queue in place of one for each waiting item.**
  ADR 0016 has a waiting proposal remind every 72 hours, each on its own. One
  reminder for all would ring less as the queue grows. It is left: ADR 0016
  is settled ground, three items wait today, and the reading will show
  whether rings are a cost (For the operator, 3).
- **A face of its own for the queue.** The liaison gives the queue in the
  conversation, which is where the operator already is. A page would be
  machinery to keep.
- **A limit on how many items may wait** (library record, 13). Nothing is
  gained by refusing an item that is ready; the reading shows the count.
- **Refusing more than relative days in the tool.** "Now" and "as soon as"
  are too common in honest prose to refuse by pattern. They stay rules of the
  text.
- **Required fields.** An old caller would then fail to send, and a proposal
  that cannot be sent is worse than one that lacks a line.
- **Rewriting open proposals in place.** Their text is a record of what was
  put. One whose ground has moved is closed and put again.

## Tests

For the program, in weforge-method's existing test suites, run by
`nix flake check`:

- A proposal with each new field parses from the tool's arguments and from
  the command's, and one without them parses as before.
- `needs: hand` without `waits` is refused; `needs: word` with `waits` is
  accepted and renders as a decision that silence never passes.
- The rendering carries the need, the minutes and the silence line before the
  body, and ends with an answer that names no terminal command as the first
  way. With a liaison in the session list it names the liaison, and without
  one the Mayor.
- A text with a relative day is refused by `escalate` and by `alert`, with a
  message that says to write the date; the same text with a date passes.
- `lapses_at` sets the bead's due date, and one in the past is refused.
- An open proposal made before the change is still found as the same
  proposal when it is asked for again, so that no second bead is made for it.
- A delivery by the watchdog and an `alert` with a bead send what the
  proposal reads at that moment: a moved deadline shows.
- Each send to the carrier adds one to the bead's counter.
- `asked` over a fixture store gives the counts, the sum, the ranking and the
  two marks; a proposal with no fields is counted as not stated.
- The sweep restarts an idle Mayor with owed mail past the limit whether or
  not the session is attached, and still not while it waits on a prompt.

For the texts, the checks that render the prompts and lint the pack run as
they do. No test asserts the wording of a rule.

What no test may freeze: the words of any rule, the list of causes, the
figures in the reading's example, and the rendering beyond the order and the
presence of the lines named above.

## The records

- **weforge-commons, a new ADR**, the next free number at its merge
  `[unverified: 0051 on 2026-12-22]`: what the city puts to the operator
  holds whatever the operator's state is. It holds the test, the four kinds,
  the item's form and the act's rules, and says that it renders the
  operator's decisions of 2026-12-18 and 2026-12-22. ADR 0016 gains a line
  under Status that the form of a proposal is extended by it; its doors, its
  window and its reminders are untouched.
- **weforge-method, a new ADR**, the next free number at its merge
  `[unverified: 0054, since a branch in flight holds 0053]`: the channel's
  proposal carries what it needs of the operator, is rendered for a phone,
  and is counted by one reading. It records why fields were added to the
  proposal and why the count is a command and not a mail. ADR 0021 and
  ADR 0029 each gain a line under Status.
- **The operator's standing decisions.** None is written by this change. One
  is named for the operator to replace (For the operator, 1).

## The parts, in order

1. **weforge-commons: the record.** The new ADR, the line on ADR 0016 and the
   sentence in `CONTRIBUTING.md`. It waits on nothing but approval.
2. **weforge-method: the texts.** The liaison's prompt, the Mayor's fragment,
   the three skills, `docs/delivery.md` and weforge-method's ADR. It changes
   no program. It waits on part 1, whose ADR it cites, and is written against
   `main` as it then stands. At its delivery the Mayor reads the open queue
   (section 12, step 4).
3. **weforge-method: the program.** The fields, the renderer, the refusal,
   rendering at send time, the counter, `asked` and the sweep's attachment,
   with the help, the reference and the lines of part 2's texts that name the
   fields. It waits on part 2. Where factory-definition's part 4 has not yet
   merged, the Mayor orders the two, since both edit `src/channel/`. It needs
   a deploy of the pack's programs.
4. **The city's own files.** The Mayor's, after part 2 is delivered.
5. **weforge-infra: the act.** The restart act and its document follow
   section 4, by the hand that writes the next act after part 1, whose charge
   names the record.

## Completion

- Parts 1 to 5 are merged at their homes, and parts 2 and 3 are delivered to
  the city by the pin.
- The Mayor has read each proposal that was open at part 2's delivery against
  the test, and closed it or put it again.
- A proposal sent after part 3 shows its need and minutes on its first
  screen, and can be answered in a few words to the liaison.
- `gc weforge-method asked` has been read seven days after part 3's delivery,
  and its lines are on the change's epic beside the baseline.

## Answered from silence

Each was answered by the designer, with no one in the chair. The one marked
*the operator's* is an answer the operator would have given, and is theirs to
correct. The liaison's four answers are not here: they are recorded as the
liaison's under Decided and proposed.

1. *The operator's.* **The look of an item on the phone**: the ask, the
   need, the minutes, why it is theirs, what stands still and what silence
   does on the first screen, in that order; the body after. Reason: the
   decision of 2026-12-21 that a question is one they can read and answer on
   a phone, and the first screen is what a phone shows.
2. **An account is given for an act inside the city's work, on the city's
   own things, that the city can put back.** Reason: ADR 0016's first door
   leaves out what the Mayor can try and reverse, and the liaison's answer 2
   confirms that the reasons of the decisions of 2026-11-16 and 2026-12-12
   reach this far.
3. **The way in when no session answers is written in the pack's reference
   and the city's own instructions.** Reason: the liaison's answer 1 asks
   that it be written once where the operator can find it, and those are the
   two places a person reads for how the city is reached.
4. **Five fields, optional in the program and required by the text.** Reason:
   section 3.
5. **The tool refuses a relative day and nothing else by pattern.** Reason:
   it is wrong on any other day, whatever the sentence, and it is the most
   frequent fault in the specimens.
6. **A lapse is the bead's due date.** Reason: the dated case and the item
   list already read it, so no reader is added.
7. **The ring's exception is a reply to the operator's own message, and no
   other moment.** Reason: it is the only moment at which a session can
   observe that they are reading.
8. **The head of the queue is named once when it is new, and when asked.**
   Reason: a line on every reply would be the pressing that the queue is
   meant to end.
9. **Accounts are given together, one line each, and never ring.**
10. **The reading is a command that nobody is mailed**, read by the liaison
    on request and by the Mayor weekly. Reason: a mailed report is one more
    thing that arrives on the city's clock.
11. **The reading counts proposals and not sittings or the liaison's own
    questions.** Reason: section 9.
12. **The time to close is given as the city's cost, by a half and a
    nine-in-ten mark.**
13. **The act's rules live in weforge-commons** and are named by the Mayor's
    charge for an act. Reason: acts are written in several repositories.
14. **Open proposals are closed and put again, and not edited.**
15. **The texts land before the program.** Reason: the rules do not depend on
    the fields, and a part with no program reaches the city at its merge.
16. **"The operator's morning" in the card's order and the notebook's skill
    is left to liaison-record.** Reason: the card passes the test as it is,
    and that change holds those files now.
17. **The waiting proposal's reminder every 72 hours stays.** Reason:
    ADR 0016 is settled ground.
18. **What the operator declares of their availability is used only as a
    dated decision of theirs.** Reason: it is then a record with an end, and
    no model of the operator is kept.

## Non-goals

- Which decisions are the operator's. The liaison's and the Mayor's texts and
  the operator's decisions say that, and this design moves no line there.
- When silence passes a proposal. That is ADR 0016, ADR 0031's setting and
  the operator's decisions.
- Removing acts of the hand. Each goes when its cause goes, by a change of
  its own; this design makes the causes visible.
- How a deploy runs. Section 4 holds for whatever act remains.
- The operator's own tools and record, and anything in a private pack.
- A page, a dashboard or an app for the queue.
- A sitting's own conduct: how a design session or a session the operator
  runs is carried out.

## Constraints

- No live workflow changes before this spec is approved.
- ADR 0016's three doors, its window, its floor of 24 hours and its reminders
  stand. ADR 0028 stands: no path to the operator depends on the liaison
  being alive.
- A proposal made before the change must still send, be found again and pass
  or wait as it would have.
- No session changes its own instructions. Every text here changes by a
  change to its repository.
- Public text says nothing of the operator's hours, whereabouts or habits.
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
The design's own judgment rests on its passages 1, 3, 4, 6, 7, 11 and 13
where the text above says so. The library held nothing adequate on reminder
design for one person, on silence as consent beyond one passage, or on what
a system does when a person never answers; the record lists the terms
searched. The record lists six corrections to the catalogue.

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
2. **A standing decision whose wording is overtaken.** The decision of
   2026-12-02 on a banked reset asks the city to place the press inside the
   operator's waking hours. The decision of 2026-12-22 has the city not know
   those hours, and it is the later one. Section 10 shows the case under the
   new form. The liaison takes the older wording to the operator.
3. **An observation on the 72-hour reminder.** ADR 0016 has each waiting
   proposal remind on its own every 72 hours, without end. With the queue
   given whenever the operator comes, the designer believes one reminder for
   the whole queue would serve better as the queue grows, and more so in a
   city that sets no deadline, where every proposal waits. It is designed on
   as it stands. The reading's count of rings is the evidence to decide it
   by.
4. **Answers given in the operator's part**: the liaison's four answers
   under Decided and proposed, and Answered from silence, 1.

## Unverified repository claims (for the plan)

- The wait record that lost-wakeup-alarm and design-desk define can name a
  proposal in another scope, and how.
- Which files in weforge-infra hold the restart act and the document that
  describes it.
- The next free ADR number in weforge-commons is 0051.
- The next free ADR number in weforge-method is 0054.
- city-move keeps a reading of the time to an answer on the phone.
- Gas City moves a session's last activity when a person sends it a message,
  and gives no sign of text typed and not yet sent.

## Mid-session asks

- Which change today's third specimen was, a branch that waits for the
  operator's yes. Asked of the Mayor, and answered.

## Left to the plan

- The exact lines of the rendering, within the order section 3 gives, and the
  preview's tail within its 140 characters.
- The exact words of each text change in section 11, within the rule each
  carries.
- The reading's name for each line and its exact layout at phone width.
- How the act's last step mails the Mayor from a workstation, and what the
  city reads after its own restart.
- Whether the bead's ring counter is one key or a stamp for each send.
- The tags of `cause` that the Mayor starts with. They are the Mayor's words
  and no program fixes them.
- The order of this change's parts 2 and 3 against factory-definition's
  part 4.
