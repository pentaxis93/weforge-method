# The liaison: a standing session the operator talks with, which carries their word to the Mayor

Date: 2026-11-15. Status: written from the brainstorm of 2026-11-14 and
2026-11-15, and revised in one round after its outside review; approved by
the operator's word on 2026-11-15. The points it gave its plan's spike, and
the order the Mayor set, are stated as that plan settled them on
2026-11-15.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `liaison-agent`. Work beside the route to the factory release.

## Intent

The Mayor runs the city, and it is also the one session the operator talks
with. The two jobs run on different clocks. The city's work arrives in
minutes: a build ends, a hand goes quiet, a part is ready to sling. The
operator's thinking runs over hours and days: a plan talked through, a
priority reconsidered, an idea shaped until it is solid enough to build.

Read on Babbie on 2026-11-14, the two jobs cost each other:

- **Conversation fills the Mayor's context.** On the night this change was
  opened the Mayor spent seventy minutes talking it through with the
  operator and then wrote its handover, while a build ran and a second
  waited to be slung.
- **The conversation does not survive the Mayor.** The Mayor hands its
  context to a fresh Mayor about twice a day, at its advisory's line. What
  the stores hold survives; the thread of a conversation, and what the
  operator said in passing, do not.
- **The session made for shaping costs a desk.** The strategy session was
  made so that the operator could shape ideas without filling the Mayor's
  context. It is opened through the Mayor, each time, with a command and a
  line pasted at a terminal.
- **Context is carried by hand.** What surrounds a change, that it should be
  expedited or that it follows another, is said to the Mayor and then said
  again by the operator inside the brainstorm.

The operator's exigence, of 2026-11-14: let the Mayor run the city without
distraction, and give the operator a conversational partner for what runs on
another time frame and outlasts the Mayor's handoffs. The operator came to
it from a public thread on liaison agents, and stated its measure: "all of
this should really support the mayor's job."

This change gives every WeForge city a standing session, the liaison. The
operator talks with it at their own pace. It carries their word to the Mayor
by mail, tells them where the city stands from the stores, and is the first
to hear what the Mayor has to say to them.

## Terms

**The liaison** is the standing session named `liaison`, and the agent of
the WeForge pack it runs.

**A word** is anything the operator says that is to reach the city: a
priority, a decision about a change, a change to open, an answer to a
proposal.

**A standing word** is a word that answers a kind of question for the
future, such as "a deploy that restarts the host at a seam: yes".

**Routine policy** is a question whose answer is reversible, lies inside an
approved spec or the route the operator set, and is of a kind the operator
has answered the same way before, as the stores show: a standing word, or
their answer on an earlier bead. A liaison that has just started reads the
precedent there and remembers none.

**The positive and the negative pole** are the operator's names for the two
sides of an exchange: the positive pole brings the what, and the negative
pole holds the how. A pole is a role in one exchange, not a fixed party. The
operator is positive to the liaison, and the liaison is positive to the
Mayor. weforge-commons ADR 0018 calls the positive pole of the whole factory
the active pole.

**A handover** is the brief a brainstorm starts from. **The charge line** is
the one line the operator pastes into a new session to give it its charge.

**The button** is the liaison's tool that alerts the operator's phone.
**First refusal** is the liaison's chance to settle or to carry a proposal
before the channel delivers it. **The bound** is how long that chance lasts.

## Principles this change applies

**The what and the how.** weforge-commons ADR 0018 has WeForge serve "an
active pole that brings the what, and the factory's agents that hold the
how". This change applies it one boundary further in. At each crossing one
side says what must be true and what must not break, and the other owns the
path with its full judgment. The operator on the liaison's own instructions:
"we should declare the what ... We should let it decide the how because it's
best positioned to determine the how."

**One executive commits the city's resources.** The Mayor holds the meters,
the stores' topology and every act that starts or stops work
(weforge-commons ADR 0015). The liaison is staff to the operator and holds
none of them.

**Record first** (weforge-commons ADR 0018; this repository's ADR 0025).
What crosses between the operator and the factory is a record in the store
before it is acted on. A chat, a phone or a watch only shows it.

**The liaison is additive.** A city whose liaison is off, crashed or stuck
works as a city without one. No path to the operator depends on the liaison
being alive.

**It costs what it is used.** A standing session takes a turn only when
someone speaks to it or mail arrives. The operator: "we spin up the liaison
for free. It only ever costs exactly as much as how much it's used."

**A distribution supplies the minimum glue** (the city upgrade's
conventions). The liaison is made of what Gas City has: an agent, a named
session, mail, `gc handoff`, a named template and an agent's suspension.

## Goals

- The operator talks plans, questions and priorities through with one
  session, from their phone, at their own pace, across the Mayor's handoffs.
- The operator's word reaches the Mayor as mail the Mayor acts on, with the
  context the conversation gave, and is on the bead it concerns in the
  operator's words.
- The Mayor spends no context on conversation, and opens a change in a few
  calls from a handover it did not have to write.
- What the Mayor has to say to the operator reaches the liaison first, and a
  proposal that a standing word already answers never alerts the phone.
- The operator can see, from the record, how the crossings run: what a
  proposal held, how long it waited and how it was answered.
- A reset of the liaison, called or not, loses nothing that matters.
- A city with the liaison off alerts the operator exactly as it does today.
- The strategy session retires, and its work is the liaison's.

## Non-goals

- **A mail interface for the operator,** a phone or a watch app. The first
  version is a chat in the harness's own application. The app is the
  roadmap's remote work app.
- **A new carrier.** The button is the pack's present carrier. The operator:
  "We don't need to build a new carrier as part of this change."
- **A private home for the operator's own mail with the liaison.** It comes
  with the app.
- **The liaison serving the strategy hooks.** The Mayor serves them, as the
  change `personal-pack` approved.
- **The liaison opening a brainstorm,** or dispatching anything.
- **A context advisory for the liaison.** A person already manages a
  session's context in their own way. The operator: "I don't want to add a
  layer that's not needed."
- **One handoff text for the Mayor and the liaison.** The Mayor's handoff
  stays in its fragment, untouched.
- **A rule against talking with the Mayor.** The operator: "there's no
  reason to make that forbidden ... It's up to the user."
- **The re-pour of weforge-commons ADR 0018** in positive and negative
  poles. It is a small change of its own.
- **Remote Control for a hand a person works in.** It is a finding with a
  fix of its own, already placed by the Mayor.
- **A change to lazy consensus.** A proposal passes as weforge-commons ADR
  0016 says, and the Mayor never blocks on an answer.

## Anti-goals

- Dispatch by mail: a liaison with no tool to sling that mails the Mayor
  which part to sling and when.
- A liaison that invents the operator's decisions, or answers a proposal
  through the three doors on its own.
- A knowledge base of the liaison's own, beside the stores and the
  operator's own record.
- An alert that depends on the liaison being alive, or a phone that rings
  for what a standing word already answers.
- A Mayor that waits for the liaison, or complies in silence with a mail
  that the city's state contradicts.
- Progress mailed to the liaison. It reads the stores.
- Anything of the operator's own record, its content or its identifiers, in
  a mail or a bead; or a private rig's detail in the city's scope.
- A second configuration line that must agree with the off switch.
- A notification the operator did not need.

## Constraints

- **Gas City at the city's pin,** read in its documentation, its help and
  its source, and run in its plan's spike in scratch cities.
  - *A named session* is declared with a `name`, a `template` and a `mode`.
    `mode = "always"` keeps it running under the controller, and neither an
    idle timeout nor a maximum age applies to it.
  - *`gc handoff`* mails the session a note and, for a session the
    controller keeps running, restarts it as a fresh conversation. For a
    session declared on demand it sends the note and restarts nothing. Its
    two halves can be run apart: `gc handoff --auto` sends the note and asks
    for no restart, and `gc runtime request-restart` asks the controller to
    restart the session it is run in. The note `--auto` sends is marked read
    as soon as a hook injects it into the same conversation's next prompt,
    so it serves a compaction and not a later start.
  - *A harness's own clear is not a start.* This brainstorm's hand, whose
    conversation was cleared, kept nothing of its prompt. A restart asked
    for from inside the session gives the same session a first start, as
    Gas City's source reads: its whole prompt, and its start command with
    its arguments, Remote Control's name among them, again, after a
    controller's patrol tick, half a minute at most by default, and the
    harness's own start. The city's drill times it.
  - *Mail* is a bead. `gc mail send --notify` asks for a turn of the
    recipient. A hook delivers unread mail at the recipient's next turn and
    never into a turn in progress.
  - *A notified mail to a session in a turn is queued.* Gas City waits half
    a minute for the recipient to be idle, then queues the notice and starts
    the session's poller, which types it into the pane once the pane has
    been quiet for three seconds and so opens a turn. A hook carries a
    queued notice only into a turn someone else opens. The open finding of
    2026-11-12, when a wake's mail waited one hour and fifty minutes before
    it reached the Mayor, is not explained by that path, and a poller is
    started only when a notice is queued.
  - *An agent's patch may set `suspended`,* and a named session of a
    suspended agent, in `always` mode, is no longer kept running; the city
    loads and runs, as a scratch city showed with the patch in its owner's
    fragment, and today's city loads the same patch in `city.toml`. A mail to a suspended session is accepted and waits; a
    notified one makes a session bead for it and asks the controller to
    start it.
  - *A prompt's templates:* `templateFirst` renders a named template when a
    pack defines it and nothing otherwise, as the Mayor's charter is
    rendered.
  - *A pack's agent* is named by its import's binding,
    `weforge-method.liaison`. A named session's `name` gives the session
    its public name and its mail address, `liaison`; the template's name is
    not an address.
- **The city's scope is public,** published to the forge and replicated
  beyond it, mail included. A rig may be private.
- **Nothing public points at the operator's private tools** (weforge-commons
  ADRs 0007 and 0013, and the reading the operator settled in
  `personal-pack`'s brainstorm). This spec names no tool.
- **The channel today** (this repository's ADR 0021). The Mayor's tool
  `escalate` writes the proposal's bead and then delivers it through the
  carrier, a check whose alert reaches the operator's phone. The watchdog
  runs the proposal's clock every five minutes: it delivers a proposal whose
  delivery failed, reminds at two thirds of the window, mails the Mayor
  every comment and close, and mails the Mayor when a proposal passes. It
  alarms directly when the city cannot act.
- **`personal-pack` is approved and its first part is not yet built.** It
  renders `mayor-charter` and `strategy-tool` in the Mayor's prompt alone,
  and has the Mayor serve the strategy hooks at its seams.
- **`factory-definition` is in flight.** It moves the Mayor's agent and
  prompt into the pack and the Mayor's session into the factory's defaults,
  and leaves a city only its owner's choices. Remote Control for the Mayor
  is one of WeForge's own city's choices.
- **The operator's strategy tool is reached through a connector that only
  one provider's sessions have,** and a session whose connector failed at
  its start lacks it for its life.
- **Public text names a change by its slug.** Bead IDs stay in the store.

## Approaches

Each was laid out in the brainstorm as positions with their trade-offs, and
the operator chose.

**What crosses directly between the operator and the Mayor.** *The liaison
one way,* with the briefing and the proposals as they are: the operator
keeps two conversations. *One conversation, with the alert kept apart:*
chosen first, and then revised by the next decision. *One channel entire:*
chosen in the end, in the form of first refusal.

**Who alerts the operator.** *The Mayor, always:* the phone rings for every
proposal a standing word already answers. *The liaison alone:* the off
switch would turn off the only route to the operator. *First refusal:*
chosen. The Mayor's every word goes to the liaison, and the channel delivers
what the liaison has not settled or carried within the bound. The operator:
"if the liaison is off, that can automatically be overridden to 0 minutes.
And that way, the same machinery handles everything elegantly, and the
liaison is truly just a configuration."

**What the liaison may answer.** *The operator's word only:* the operator is
asked the most. *The operator's delegate,* proposals included: it moves the
costly trade-off of weforge-commons ADR 0016 to an agent. *The operator's
word, and routine policy by its own judgment:* chosen. The operator named a
second gain: "Is it really helping to have this plus one for deploy gate, or
is it actually maybe confusing or distorting the timing of the system?
That's a question I'd like to be able to answer based on ... some real
visibility, which I don't have, but the liaison agent will have it."

**Who serves the strategy hooks.** *The liaison:* proposed by this session
and withdrawn. The stores hold what a server needs, so the liaison could;
but the Mayor has seams and a context held under its advisory, and opening a
change from its source is operational. The operator: "I think that it's
important for the mayor to be plugged in directly ... because that's
operational context." *The Mayor, as approved:* chosen.

**Who writes a change's handover.** *The Mayor, from the liaison's mail:* a
brief composed from a conversation it did not have. *The liaison:* chosen.
The operator: "many times there's context around a change request ... I've
been hand carrying those bits of context into the brainstorming sessions ...
it would be much cleaner simply for the liaison to message the mayor
directly."

**Who opens a brainstorm.** *The liaison:* it would need the capacity
judgment, the making of beads and the starting of a session, three
operational powers in a session designed to hold none. *The Mayor, at the
liaison's mail:* chosen. The cost taken is one mail's round trip before the
charge line.

**What the liaison leaves at a reset.** *Nothing:* an open thread and every
spoken standing word are lost. *A note of everything:* a chain of notes
becomes a knowledge base beside the record. *Placed as it goes, and a short
note:* chosen.

**The note and the fresh start: one act or two.** *One,* as the Mayor's
handoff is: an operator who hands off before walking away comes back to a
closed conversation, and one who wants only a fresh start waits for a note
to be written. *A command that carries a capture, a handoff after an idle
spell, a note rewritten at every turn:* each is machinery for a rare case,
or closes a window the operator meant to leave open. *Two commands, each
the operator's to call, and neither required:* chosen. The operator: "I
would rather just agree by convention that I take responsibility", and of
what that asks of them: knowing "when is the right time to restart the
context window, but also explicitly when is this context worth explicitly
handing off."

**One handoff text or two.** *One, for the Mayor and the liaison:* the two
share a sentence and almost no procedure, since what each holds and where
each thing goes is the procedure. *Two texts under one decision:* chosen.

**Whose the liaison is.** *WeForge's own city's:* built into the files
`factory-definition` empties, and built again for the factory. *The
factory's, switched on by each city:* a conditional passage in the Mayor's
instructions and a second configuration to test. *The factory's, on in every
city, with a switch to turn it off:* chosen.

**Where the rule of the what and the how lives.** *The operator's charter
alone:* the rule is what makes "never dispatches" hold, for any owner.
*The pack, in plain words, with the operator's own formulation in their
charter:* chosen. The operator: "that approach to work has objective
benefits that go far beyond my personal preference."

## Design

### The seat

The pack declares an agent, `liaison`, for the city alone, in a directory
of its own. A city declares a named session of it, `liaison`, in `always`
mode, where it declares the Mayor's: WeForge's own city in its own files,
until `factory-definition` carries both sessions into the factory's
defaults. It runs the city's default model and has no patch of its own.

The liaison takes a turn when the operator speaks or when mail arrives. It
does nothing on a timer.

### What the liaison does

- **Talks with the operator:** plans, questions and priorities, and shaping
  in the operator's own record, as the strategy session did. The operator
  may shape there with other tools as well, and nothing here prevents it.
- **Says where the city stands:** the briefing and the capacity card, read
  from the stores when the operator asks.
- **Carries the operator's word to the Mayor,** by mail, in its own words or
  the operator's as it judges.
- **Writes a change's handover** when an item is solid, and mails the Mayor
  that the change is ready to open.
- **Answers the Mayor** from the operator's word, and on routine policy by
  its own judgment.
- **Takes a proposal first:** it settles it under a standing word, or
  carries it to the operator with a line of its own, and writes the
  operator's answer on the proposal's bead.
- **Shows the operator how the crossings run,** from the stores: what a
  proposal held, how long it waited, how it was answered, and how long an
  opening took.

### What the liaison writes

- **The operator's word, on the bead it concerns,** in the operator's words,
  when it is said. Where nothing in the store yet concerns it, work not yet
  filed or a change not yet opened, the liaison's mail to the Mayor is the
  record: mail is a bead, and that mail holds the operator's words. A
  thought the operator is still shaping is not yet a word, and its place is
  their own record.
- **A standing word, in the store,** before the liaison first applies it.
  The city's scope holds one standing bead for them, as it holds capacity's
  state on one. Each word is written there in the operator's words, with its
  date and the kind of question it answers. A word the operator withdraws is
  marked withdrawn there and is not removed. The Mayor reads the same bead
  for what it tells of the operator's intent. A standing word replaces no
  proposal: what goes through the three doors still goes through `escalate`,
  so that its record exists and its wait can be read, and the liaison
  settles it. A standing word the operator wants private belongs in their
  own record or their charter, and the liaison applies it from there. On a
  bead it then says that it answers under a standing word the operator keeps
  privately, names the kind, gives its reason in public terms, and quotes
  nothing.
- **Its own answers to the Mayor,** each on the bead it concerns, named as
  the liaison's, with its reason.
- **Mail to the Mayor.**
- **The operator's own record,** with the operator, by the tool's own
  instructions.

### What the liaison never does

- It dispatches nothing: it slings nothing, starts and closes no session,
  and stops and resumes no build.
- It files no work. Work the operator names reaches the store through the
  Mayor, so that one session knows what was added to the plan.
- It closes no bead that is the Mayor's or another session's to close.
- It answers no proposal through the three doors except in the operator's
  words, or under a standing word that names the kind.
- It serves no strategy hook.
- It sends nothing to `human`, and has no `escalate` tool.
- It puts nothing of the operator's own record into a mail or a bead: no
  word of its content and no identifier of its own.

### What the liaison brings to the operator

The liaison answers the Mayor itself when the operator's word settles the
question, a standing word included, and cites that word. It also answers
what is routine policy, records the answer as its own with its reason, and
tells the operator at the next natural point of the conversation.

It always brings to the operator: a proposal through the three doors that no
standing word names; a change to the route or to what is opened next;
anything that commits the operator publicly or costs money; and anything it
is unsure of.

### The crossings

**The operator's word to the Mayor.** The liaison writes the word on the
bead it concerns, then mails the Mayor with `--notify`. The mail names the
change by its slug and says what must be true, what must not break, and what
surrounds it: an urgency, an order, the operator's own words where they
serve. Which rig, when, on what model, held or lifted, is the Mayor's. The
Mayor acts, and answers only when it has something to say.

**Opening a change.** When an item is solid the liaison writes its handover
and mails the Mayor that the change is ready. The mail carries the change's
brief as the epic will hold it, in public terms: the slug, the charge, the
proposed home, and the urgency and order that surround it. The Mayor opens
the change from that mail alone: the brainstorm's gate, the epic and its
phase beads, and the brainstorm's hand. Where it serves strategy hooks it
serves `change-opened` at its next seam, as for a change that has its epic
already, so that no opening waits on a tool the Mayor may not reach. It
mails the liaison that the hand is ready and the name the operator reaches
it by, or that there is no room and when there will be. The liaison tells
the operator, and gives that name and the charge line, the line in a fenced
block so that it is pasted in one motion. Where the handover is kept in a
strategy tool the charge line names its place there, so the line is
composed in the chat and never written in mail.

**A proposal.** See First refusal, below.

**A question from the Mayor.** The Mayor mails the liaison a question about
the operator's intent, and never waits on the answer. The liaison answers
it, or holds it for the operator and tells the Mayor so. Whether a held
question is worth a notification is the liaison's judgment.

**The briefing.** The operator asks, and the liaison reads the card and the
stores. The Mayor mails no progress.

**A direct word to the Mayor** stays possible. The Mayor's own record-first
rule covers it, as now.

### First refusal

The Mayor's tool does not change for the Mayor: `escalate` writes the
proposal's bead first, as now. What changes is where the proposal goes next.

- **Where a liaison is running,** `escalate` mails it the proposal with
  `--notify` and alerts no one.
- **Where no liaison is running,** switched off, crashed or closed,
  `escalate` delivers through the carrier at once, as today.

The channel reads whether a liaison is running from Gas City, as the
watchdog reads the Mayor's session. No setting says it, and a reading that
fails is no liaison. Nothing mails a liaison it has not read as running,
since a notified mail to a suspended session asks for its start.

A running liaison then does one of two things. It settles the proposal: it
writes the +1 on the proposal's bead under the standing word that names the
kind, citing that word, and tells the operator at the next natural point. Or
it pushes the button: the proposal is delivered to the operator's phone
through the carrier, with a line of the liaison's own that says what is
asked and why it needs them.

A proposal's mail reaches a liaison in conversation at the operator's next
message, so the operator is there when it arrives. The liaison then puts
the proposal to them in the conversation and records on its bead that it
did. That record counts as the proposal's delivery, and the phone does not
ring for what the operator has just read.

A proposal's delivery is a record on its bead. Whichever delivers,
`escalate`, the button or the watchdog, writes it there and reads it first,
and a proposal already delivered is not delivered again. The button, pushed
for a proposal the watchdog has just delivered, sends no second alert and
tells the liaison so.

The watchdog stands behind the liaison. On each run it delivers through the
carrier any proposal that is older than the bound and is neither answered
nor delivered. The bound is a setting of the city, fifteen minutes by
default. It covers a liaison that is alive and stuck.

The bound is longer than the wake's bound, below, by enough for a turn of
the liaison: at the defaults, fifteen minutes against ten. A liaison that
was in a turn when a proposal came so has its own turn before the watchdog
acts. Where a turn runs long enough to pass the bound, the watchdog
delivers a proposal the liaison might have settled; the cost is one alert,
and the delivery's record keeps it from sounding twice. The wake's owed
turn narrows that gap: the proposal's mail, left unread, opens the
liaison's turn within the wake's bound of its falling idle. A city that sets the
bound under the wake's is alerted before its liaison could act, and the
setting's documentation says so.

The rest of the proposal's lifecycle is unchanged: the reminder at two
thirds of the window, the pass at the deadline, the mail to the Mayor for
every comment and close, and the exception for an act only a hand can do.
The watchdog's alarm for a city that cannot act is not a proposal and stays
direct and immediate.

The operator answers a proposal by talking with the liaison, which reads its
bead. The liaison writes the answer on the bead in the operator's words, and
the watchdog's mail carries it to the Mayor at its next run, as it carries
the operator's own comment today. A comment by the liaison on a proposal's
bead says whether it is the operator's answer or the liaison's own under a
standing word, and the Mayor acts on either as the operator's.

**The button** is the liaison's alone, as `escalate` is the Mayor's alone.
It uses the carrier the pack has and the check that carrier already drives,
so it needs no new secret. The liaison also uses it for what is not a
proposal and is worth the operator's attention: a brainstorm's hand is
ready, or a held question will not keep. The harness's own notification is
the liaison's to use as well, and the design does not rest on it.

### The wake

Three crossings rest on a notified mail opening a turn: the liaison's word
to the Mayor, the Mayor's answer to the liaison, and a proposal's mail to
the liaison.

A notified mail to a standing session, the Mayor or the liaison, opens a
turn of that session whether it arrived while the session was idle or during
one of its turns. For a mail that arrived during a turn, the turn opens
within ten minutes of the session falling idle. The wake's sweep gives it:
when a running standing session is idle and has left mail from others
unread past a short grace, it nudges that session once, typed into its idle
pane, which opens a turn; a busy session waits for the sweep's next run.
It does not rest on Gas City's queue, whose part in the open finding of
2026-11-12 the spike could not settle, and it is this change's first part
and that finding's disposition.

The backstops exist already. The watchdog alarms when mail to the Mayor
stays unread past an hour, which covers a word the Mayor never took. The
bound covers a proposal the liaison never took.

### The handoff

The liaison keeps nothing that matters only in its conversation. Two duties
stand in its prompt, since an end nobody called, a restart of the host, a
crash or a cleared conversation, gives no warning: the operator's word is on
its bead when it is said, and a standing word is in the store before it is
first applied.

Beyond those duties the operator has two commands, each a skill of the pack
called by a slash command. Neither is required, and neither depends on the
other.

**The handoff** makes a conversation ready to be left. It takes whatever
time it takes, and the operator need not stay for it. The skill has the
liaison:

1. make a record of whatever is not yet one: a word not yet on its bead, a
   word it was carrying to the Mayor and has not mailed;
2. mark its handled mail read, an earlier note of its own included, so that
   one note stands;
3. write the note, with its time, which holds only what is in motion and
   where its record is: the threads open with the operator, what it
   promised to bring back, and mail awaiting the Mayor's answer.

The conversation stays open and as it was. The operator may come back to it
and go on, or start afresh.

**The fresh start** is quick. It asks the controller to restart the session
and does nothing else: it places nothing and writes no note. The controller
starts a new liaison with its whole prompt. The new liaison reads the note
that stands, if one does, and what it points at, marks it read, and waits
for the operator.

The two are the operator's judgment, in two parts: when a conversation is
at a seam, and whether what it holds is worth handing off. The use the
pack's documents teach is the operator's own example. After heavy planning,
and before putting the phone away, call the handoff. On coming back, go on
in the same conversation, or call the fresh start and take up the threads
from the note.

What follows from that is the operator's to weigh, and the documents say
it:

- A fresh start with no handoff begins from the stores and the operator's
  own record alone. That is right for a conversation not worth handing off.
- A conversation that went on after its handoff has a note older than its
  last exchange. The note carries its time, the records it points at are
  current, and what was said since is on its beads where it was a word;
  the thread since is not carried unless the handoff is called again.
- A conversation that is never handed off or started afresh loses nothing
  that the two duties placed. It grows, which the operator manages as they
  manage any session, and Gas City's own hook writes a note before the
  provider compacts a full window.
- An item half shaped in the operator's own record stays there as it is.

The Mayor's handoff stays in its fragment, one act that ends in a restart.
The procedures answer to one sentence, which this change's record states:
before a standing session's conversation is given up, what is not yet a
record becomes one, and its note holds only what is in motion and where its
record is.

### The handover

A handover is one session writing another's charge, so it is where the rule
of the what and the how is most easily broken. The pack gains a skill for
writing one, read when one is written, which the liaison uses and which the
Mayor uses for a change that begins in its own session.

The skill says what a handover holds: the charge; where the conversation
arrived, as what the operator decided and what is left open for the
brainstorm; what the writer saw that the brainstorm will need; the slug and
the proposed home; what to read, whole, before asking anything; the outputs
in their order; and what is not that session's. It gives one test for every
line: is this a condition on the outcome, or a choice of path? And it names
the ways a handover goes wrong:

- a path written as the charge, the design walked in advance;
- the conversation's journey told where its decisions belong;
- a condition the operator never stated, invented by the writer;
- content copied in where a pointer to its home belongs;
- a question declared settled while it is open, where the honest form is a
  list of what is left for the brainstorm.

The liaison's mail to the Mayor carries the change's brief in every case.
Where the city has a strategy tool and the liaison can reach it, the
handover is written there by the tool's own instructions, and the brief in
the mail stands on its own beside it, with nothing of the tool in it. Where
the city has none, or the liaison cannot reach it, the handover is the body
of the mail whole. Either way the Mayor carries what the mail holds into the
epic's brief and needs no tool to open the change.

### The liaison's prompt

The prompt opens with the charter's line:

```
{{- with templateFirst . "liaison-charter" }}{{ . }}{{ "\n\n" }}{{- end -}}
```

After it the prompt declares, and prescribes no procedure:

- the liaison's purpose, which is the Mayor's job, and whom it serves;
- what it does, what it writes and what it never does, as above;
- what it answers itself and what it always brings to the operator;
- the two standing duties of The handoff;
- the rule for its mail: the what to the Mayor, the path left to it;
- that it reads the stores and the card for where the city stands, and the
  loop in weforge-commons' `CONTRIBUTING.md`, which it does not restate;
- that public text names a change by its slug, and that nothing of the
  operator's own record goes into mail or a bead.

How it converses, when it quotes the operator, how it words a mail and when
a notification is worth sending are its own. The operator: "let it use its
judgment on how to do its job best."

One passage renders only where a pack defines `strategy-tool`. It gives the
pack's entry, and says four things. This is where the operator shapes.
Shaping there with them is your conversation itself, done in your own
session by the tool's own instructions. What the entry says of serving
strategy hooks is for the Mayor, and you serve none. And where you are given
this entry and cannot reach the tool, say so to the operator when the
conversation begins, since a fresh start is the remedy.

### The Mayor's fragment

The fragment gains one section. Its text, which the builder may tighten and
may not extend in meaning:

> ### The liaison
>
> The operator talks with the city through a standing session, `liaison`.
> What it mails you is your positive pole's word. Act on it as on the
> operator's, whether the words are the operator's or the liaison's own. It
> has already written the operator's words on the bead they concern.
>
> Its mail gives you the what: what must be true, what must not break, and
> what surrounds it. The how stays yours, with your full judgment. Where a
> mail names a path, or asks for what the city's state does not allow, do
> not comply in silence: answer by mail, with what you will do and why.
>
> Mail the liaison, with `--notify`, an answer to what it asked; a question
> about the operator's intent, which you never wait on; that a brainstorm's
> hand is ready and the name the operator reaches it by, or that there is
> no room and when there will be; and a conflict between its word and the
> city's state. Mail it no progress. It reads the stores.
>
> A change it asks you to open comes with its brief in the mail. Make the
> epic from that brief. Where you serve strategy hooks, serve
> `change-opened` for it at your next seam, as for a change that has its
> epic already.
>
> A proposal goes through `escalate` as before. Where a liaison runs it
> reaches the liaison first, which settles it under a standing word of the
> operator's or carries it to the operator. A comment by the liaison on a
> proposal's bead says whether it is the operator's answer or its own under
> a standing word, and you act on either as the operator's. The standing
> bead tells you the operator's intent and replaces no proposal: what goes
> through the three doors goes through `escalate`.
>
> A word the operator gives you directly is still theirs, under Record
> first. Where no liaison runs, a proposal reaches the operator as before.

Four sentences elsewhere in the fragment change with it, and one is added.
The change and its phase beads has the Mayor make a change's epic when its
handover is written, by the liaison's mail or in its own session.
Escalation says that `escalate` is the tool by which a proposal reaches the
operator, through the liaison where one runs. The brainstorm's gate has the
Mayor say that there is no room to whoever asked, the liaison or the
operator. Capacity's order names the liaison among the operator's sessions,
which come second on the Mayor's provider. Hands and work that stops gains a
sentence naming the handover skill for a change that begins in the Mayor's
session.

The Mayor's handoff, its briefing and the strategy tool's section are not
changed.

### The off switch and the bound

An owner turns the liaison off with one line in their own fragment of the
city's configuration: a patch of the agent that sets it suspended. No
upgrade rewrites it. With it set there is no liaison session, `escalate`
alerts at once, and the Mayor's section on the liaison describes a session
that sends it nothing.

The bound is one setting, read by the watchdog where the pack's programs
read the city's settings. It applies only while a liaison is running.

### The surface and its versions

This change adds to the factory's public surface: the agent and the session
named `liaison`; the template name `liaison-charter` and the place it is
rendered; a second place where `strategy-tool` is rendered, the liaison's
prompt; the names of the three skills; and the setting of the bound. The rules
of this repository's ADR 0028 hold for them: a name, once released, keeps
its meaning.

### The records

A record in this repository's series, proposed beside this spec, decides the
liaison, first refusal, the rule of the what and the how at each crossing,
and the handoff's sentence. It amends ADR 0021, whose channel delivered
straight to the carrier, and ADR 0028, whose two templates were rendered in
the Mayor's prompt alone.

A record in weforge-commons, proposed on a branch of this change's name,
decides what binds more than this repository: that the operator's
conversation with the factory is the liaison's, that a change's handover is
written by the liaison or by the Mayor, and that a proposal reaches the
operator through the liaison where one runs. It cites ADRs 0015, 0016 and
0018 and changes none of them. `CONTRIBUTING.md` is re-poured where the loop
says who writes the handover.

### WeForge's own city and the operator's charter

WeForge's city adds Remote Control for the liaison, by name, as it has for
the Mayor, so the operator's phone finds each new liaison after a handoff.

The city's `AGENTS.md` is rewritten where it describes sessions the operator
works in. The strategy session retires. A brainstorm begins in the
operator's conversation with the liaison and is opened by the Mayor at the
liaison's mail.

The operator's private pack gains the liaison's charter beside the Mayor's.
It holds what is the operator's own: their formulation of the what and the
how, their principles as the liaison's reference, and how they like a
decision put to them. It is drafted for the operator in their own record,
and they adopt or change it there. It is not in this repository.

### The checks

In `nix flake check`, but where they need Gas City itself:

- The pack's tests: the agent is declared for the city in its own
  directory, with its channel; its prompt opens with the charter's slot and
  renders the passage on a strategy tool only with the entry; and the
  Mayor's fragment holds the section on the liaison.
- In a scratch copy of WeForge's city, which the city's part makes, since
  Gas City is not yet in this repository's flake: the session `liaison` is
  declared; its prompt opens with the charter and holds the passage only
  where the owner's pack defines the entry; and with the one line that
  suspends the agent the city's configuration loads with the agent
  suspended, and no liaison session is wanted. `factory-definition`'s check of the template and
  `personal-pack`'s doctor check and example pack carry the same into
  `nix flake check` as they land.
- `escalate`, against a store and a carrier's double: with a liaison running
  it writes the bead and mails the liaison and delivers nothing; with none
  running it delivers at once.
- The watchdog: a proposal past the bound, unanswered and undelivered, is
  delivered once; one the liaison answered, delivered or recorded as put to
  the operator in conversation is not; a proposal is never delivered twice.
- The button: it delivers through the carrier's double, records the delivery
  on a proposal's bead, and is offered to the liaison's session alone.
  Pushed for a proposal already delivered, it sends nothing and says so.
- The capacity card, for a city with a running liaison and its standing
  bead: the liaison is counted as no hand and no brainstorm, and the
  standing bead is no line of the pipeline.
- The wake: an idle standing session with mail from others left unread
  past the grace is nudged once; a read mail, a mail already covered, its
  own mail, a busy session and a session that is not running are not.
- The fragment's tests hold the new section and the four changed sentences,
  and the three skills are present under their names.
- The test of what the template is free of passes over the new text.

No check shows that a liaison serves an operator well, or that a Mayor reads
its mail as the what. That is the proof on Babbie.

## Findings this change takes

| Finding | Disposition |
| --- | --- |
| A mail that arrives while the Mayor is in a turn opens no turn when the Mayor goes idle (2026-11-12) | Taken, in its general form, as part 1: any standing session, a turn within the bound |
| A hand the operator works in starts without Remote Control, so a brainstorm is reached only from a terminal (2026-11-14) | Not taken. It is a small fix the Mayor has placed. Until it lands the Mayor turns Remote Control on in a new hand's pane, as it did for this brainstorm |
| The wake's orders wait several controller ticks, so a wake's mail comes minutes late (2026-11-12) | Not taken. It is not on a notified mail's path, and stays with `loop-in-city` |
| The city's `AGENTS.md` describes a strategy session opened through the Mayor with a pasted line | Rewritten in the city's part |
| weforge-commons' `CONTRIBUTING.md` has the Mayor write every handover | Re-poured in weforge-commons' part |

## Parts, in order

1. *weforge-method, the wake.* A notified mail to a standing session opens a
   turn within the bound, with its test. Dispatched.
2. *weforge-method, the liaison.* The agent, its prompt and its channel;
   the three skills; the fragment's section and its five sentences;
   `escalate`'s delivery, the button and the watchdog's bound; the checks;
   the README, `docs/roadmap.md` and `docs/delivery.md`; and the record.
   Dispatched.
3. *weforge-commons.* The record and `CONTRIBUTING.md`. Dispatched.
4. *weforge-internal.* The liaison's charter beside the Mayor's, copied
   whole from the text the operator adopted. A hand, since the repository is
   not a rig.
5. *The operator's own record.* The operator adopts the charter's draft. It
   is the operator's, and it has a line on the change's epic and no bead.
6. *weforge, the city.* The liaison's named session, Remote Control for it,
   its channel's file and the bound's setting; `AGENTS.md`; the pin; then
   the drill; then the strategy session retires. The Mayor, with a hand for
   the files.

This change goes ahead of `factory-definition` and `personal-pack`, at the
operator's word that it be expedited. Part 1 waits on nothing. Part 2
follows part 1 and lands on the pack and the city as they are. Parts 3, 4
and 5 wait on nothing but each other's texts and run beside parts 1 and 2.
Part 6 follows parts 1 to 4 and the delivery of the programs to Babbie by
hand, and not `factory-definition`'s cutover.

## Completion

The change is complete when, on Babbie's city:

- **The word.** From the phone the operator gives the liaison a word, and
  the Mayor acts on it through the liaison's mail alone, with the word on
  its bead in the operator's words. It is done twice, once with the Mayor
  idle and once during a Mayor's turn, each timed from the mail to the
  Mayor's turn.
- **A change opened.** The liaison writes a handover and mails the Mayor;
  the Mayor opens the change from that mail alone; the liaison gives the
  hand's name and the charge line; and the operator starts the brainstorm
  from them.
- **A proposal, three ways.** One is settled under a standing word and the
  phone stays quiet. One is delivered by the liaison's button with its line.
  And with the liaison switched off, one is delivered at once by the
  channel.
- **The handoff and the fresh start.** The operator calls the handoff and
  leaves; on coming back the conversation is open as it was, and they go on
  in it. They then call the fresh start: a new liaison appears on the phone
  by name, takes up an open thread from the note, and applies a standing
  word given before it. Each command is timed.
- **The what and the how.** The handover and the mails to the Mayor of
  these drills are read against the handover skill's test by a session
  other than the liaison. They hold no path written as the charge and no
  condition the operator did not state.
- **The records** are in both series, the checks pass, and the city's
  `AGENTS.md` describes no strategy session.

The follow-up, dated in the operator's own record two weeks after
completion: the operator says whether they still attach to the Mayor and for
what, and the liaison reports from the stores how the crossings ran, the
waits of the proposals and of the openings among them. The liaison's
handovers and mails of those two weeks are read as the drills' were, against
the five ways a handover goes wrong. The follow-up tests the operator's
hypothesis, "that it is going to be a cleaner and better experience when the
user communicates with the liaison", and gives the first data on whether a
+1 for a deploy helps.

## Left to the Mayor

- **The seams with `factory-definition`,** which its plan takes at its
  sling: the liaison's session and the bound's setting carried into the
  factory's defaults and its settings file beside the Mayor's, and the
  liaison's channel reading the escalation check's file as the Mayor's
  does there.
- **The seams with `personal-pack`,** which lands second: its doctor check
  extended to the liaison's prompt, and the placeholder charter for the
  liaison in its example pack.
- **The delivery of the programs to Babbie,** by the procedure of the day.
- **The route audit** that part 2's merge opens, since it changes the
  fragment.
- **The hand** for weforge-internal's part, charged once the operator has
  adopted the charter's text.
- **The capability's wording in the operator's own record,** and the
  strategy session's place in it.

## Left to the builder

The drill on Babbie measures what the plan's spike read and could not
run: the time from a Mayor's turn ending to the owed turn of a mail that
arrived during it, against the wake's ten minutes; and the fresh start's
time, from the command to the new liaison's first answer.

The builder also decides: the names of the three skills, which must not be
mistaken for one another by ear or on a phone's keyboard; the form of the
button, a tool of the channel's server or a command, and how a notification
that is no proposal uses the carrier without disturbing the lifecycle's
reading of the check; how the watchdog reads that a proposal is answered,
delivered or put to the operator in conversation, and a liaison's comment as
the operator's; the standing bead's label and the form of a word on it; the
directory the liaison works in; the setting's name and its place; the
wording of the liaison's prompt, from the declarations above and by the
pack's documentation skill; and the records' numbers.

## Inputs

- The handover brief, in the operator's own record beneath the capability's
  item, and the brainstorm's exchange of 2026-11-14 and 2026-11-15 with the
  operator, whose nine decisions this spec states and which the
  brainstorm's phase bead holds in the operator's words.
- A public thread on liaison agents, from which the operator came to the
  idea: `https://www.reddit.com/r/ClaudeAI/comments/1xw85tj/has_anyone_else_added_a_liaison_agent_to_their/`.
- weforge-commons: `CONTRIBUTING.md`; ADRs 0007, 0013, 0015, 0016, 0018,
  0024 and 0025.
- This repository: the Mayor's fragment and the hand's prompt; the README; the
  specs of `factory-definition`, of `personal-pack` and, at commit
  `34ecf013f2b1` in this repository's history, of `loop-in-city`; and ADRs 0021,
  0024, 0025 and 0028.
- The city: `pack.toml`, `city.toml`, its copy of the Mayor's prompt and
  `AGENTS.md`; the closed proposals in its scope; and the open findings
  under `loop-in-city`.
- Gas City's documentation at the city's pin: the communication tutorial,
  how Gas City works, the configuration reference on named sessions, agents
  and patches, and the help of `gc handoff` and `gc mail send`.
- The operator's statement of the principle of the what and the how, and
  the craft built on it for writing a unit of work as an end-state, both
  kept outside WeForge's repositories.
