# The liaison's notebook: a private record of its own, a skill for reading and writing it, and a ladder by which it learns

Date: 2026-11-16. Status: written from the brainstorm of 2026-11-16, each
section approved by the operator as it was put, revised after two outside
reviews, the second brought by the operator, and approved whole by the
operator on 2026-11-16.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `liaison-notebook`. Work on the route.

## Intent

The liaison is the session the operator talks with, over hours and days. A
liaison that starts afresh knows the city from the stores, and what was in
motion from the mail it left itself. It knows nothing of the person it
works with: how they like a choice put to them, what they have asked it to
stop doing, where they want to be contradicted. It also knows nothing of
what earlier liaisons learned about doing the job. Each start, the operator
teaches the same things again, and a call the two of them made last week is
not carried through this week.

Today's liaison has begun to keep such notes anyway, in the memory folder
its harness provides. That folder is keyed to the city's repository, so the
liaison and the Mayor write into one index, and neither can tell its own
notes from the other's. Nothing tells the liaison when to read a note or
when to write one.

This change gives the liaison a notebook of its own and a skill that says
exactly how and when to read and write it. The notebook holds two things:
the liaison's working relationship with the operator, and its own craft.
Learning is part of it: what the liaison notices climbs a ladder from an
observation to a rule it follows, and from there into its instructions, by
a change the operator consents to. When the change is done, each liaison
begins from what earlier liaisons learned, and a call the operator and the
liaison make together is remembered and carried through consistently.

## Terms

**The notebook** is the liaison's private record: a git repository of
markdown notes on the city's host.

**The index** is the notebook's one file that the liaison reads whole at
every start.

**A note** is one file of the notebook, on one subject.

**The leave-note** is the mail the liaison leaves itself at the operator's
command `/weforge-method.leave-note`. It says what is in motion, and it is
no part of the notebook.

**A principle** is a call the operator and the liaison make together about
how they work.

**The ladder** is the four rungs a piece of the liaison's craft climbs: an
observation, a lesson, a practice and an instruction.

**The charter** is the owner's own instructions to the liaison, which open
its prompt and are kept in the owner's private pack.

**The liaison's instructions** are the texts it starts with: its charter,
its prompt and the skills it runs.

**A mark** says how the liaison knows something about the operator: *told*,
*observed* or *inferred*.

**A trigger** is an event in the conversation at which the skill has the
liaison read or write.

**The pass** is the step of `leave-note` in which the liaison looks over
the conversation for what belongs in the notebook and is not yet in it.

**Forgetting** is removing a matter from the notebook and from its history,
at the operator's request.

**The harness's memory** is the memory folder a session's harness keeps for
it, apart from anything this pack provides.

The operator's intent, a decision, a standing decision and the operator's
own record are used as the change `operator-intent` defines them.

## What this change rests on

**Everything about WeForge is where every session can use it.** The
operator holds that the city's knowledge is accessible, visible and usable
by all of its sessions. So the notebook holds only what is unique to the
liaison's relationship with the operator and to its own job, and everything
else goes to its shared home.

**A decision is made on principle and carried through.** The operator
decides by principle and then applies the principle consistently. A
remembered call is therefore kept as a principle, in one statement, and
revised as a principle.

**A session does not rewrite its own instructions.** A session that edits
its own rules without review can drift by steps that each look reasonable.
The liaison writes its notebook freely. Its instructions change only with
the operator's consent: the pack's texts by a change to this repository,
reviewed as any change is, and the charter by the operator's own adoption.

**The what and the how** (weforge-commons ADR 0018; this repository's ADR
0029). The operator set what the notebook is for and left its structure to
the liaison. The skill fixes the few rules that keep a notebook true, and
the liaison chooses the rest.

**Observation is kept apart from conclusion.** A memory fails when one
event becomes a rule, and a record of a person offends when a guess is
written as a fact. What happened, what the liaison concludes from it, and
how it knows are each written as what they are.

**The skill matters more than the storage.** At tens of notes, read by one
session about one person, plain files recall as well as a retrieval system.
What decides whether the notebook works is that the liaison knows when to
read and when to write.

These follow from published work on agent memory and from design reasoning
about it. The evidence is thin on two points, which the follow-up tests: which
triggers make a session write what it should, and whether marks change how
it acts.

## Goals

- A liaison that has just started knows how the operator and the liaison
  work together, and applies a principle given before it without being
  told again.
- The liaison remembers what the operator tells it about themselves that
  bears on the work, whatever its subject.
- What the liaison learns about its own job survives its restarts, and a
  practice that every liaison should follow reaches its instructions
  through a change.
- The liaison has one place to write what it learns, and knows at each
  moment whether to write and where.
- The notebook says of each thing it holds about the operator how the
  liaison knows it and when that was last confirmed.
- The liaison keeps contradicting the operator where they are wrong, with a
  memory of them as without one.
- The operator can have anything in the notebook corrected or forgotten.

## Non-goals

- **The notebook's content.** It is the liaison's to write once the
  notebook exists.
- **A memory system for WeForge as a whole.** Where one comes, whether the
  liaison uses it is decided then.
- **A way for the operator to read the notebook.** The operator decided
  that it is the liaison's internal tool and that they do not intend to
  read it. Where they want to, they ask the liaison or open the files.
- **A remote for the notebook's repository.** A private remote on the forge
  may be tried later, by a change of its own.
- **A notebook for the Mayor or for a hand.**
- **Retrieval, embeddings or a graph.** The research found them unneeded at
  this scale.
- **The operator's own record and the failure of the connector to it.**
- **A change to what the liaison may answer,** to routine policy or to the
  three doors.
- **Recovering unwritten notes from the harness's transcript.** The design
  says below why, and what would reopen it.
- **The charter's text,** which is the operator's own.

## Anti-goals

- A second record of the city's work: a decision, a standing decision or a
  fact about the city's machinery kept in the notebook and not in its
  shared home.
- A note that stands as the operator's decision, answers a proposal, or
  serves as precedent for routine policy.
- A note that overrides the liaison's charter, its prompt or a skill, or
  that repeats what one of them says.
- Text of the notebook in a mail, a bead or any public document.
- A log of the conversation, or a note that grows by appending.
- A guess about the operator written as a fact, or one event written as a
  rule.
- A memory of the operator's preferences that makes the liaison agree with
  them.
- A list of forbidden subjects.
- A liaison that edits its own charter, prompt or skills.
- A note that argues with its own earlier version.
- A timer. The liaison reads and writes in its turns, as it does everything.

## Constraints

- **The harness's memory is keyed to the repository a session starts in,**
  as the harness's documentation states. Every session started inside the
  city's checkout shares one folder, the liaison and the Mayor among them.
  The harness loads that folder's index into each of those sessions and
  instructs each to write there. It is turned off for one session by an
  environment variable, `CLAUDE_CODE_DISABLE_AUTO_MEMORY`. It can be
  pointed at another directory only by a settings file, and the city's
  sessions share one settings file.
- **The liaison's prompt names no path, host or tool,** which a test holds,
  since the pack serves any city.
- **The city's scope is public,** mail included.
- **The liaison's working directory is inside the city's checkout,** in a
  directory Gas City manages.
- **Babbie's home is backed up off the machine each night.** Which
  directories that covers is read in the city's part.
- **A city declares one session named `liaison`,** and a restart replaces
  it.
- **The session's environment gives the city's path.**
- **An end nobody called gives no warning:** a restart of the host, a
  crash, a cleared conversation.
- **The harness compacts a full context.** The liaison's prompt survives a
  compaction, and what the liaison read during the conversation may not.
  Gas City's hook sends the session a note of the context cycle before a
  compaction, which arrives in the session's next turn.
- **The harness keeps a transcript of each conversation** on the host,
  outside the notebook.
- **`factory-definition` gives the factory an account contract:** a list
  of everything an install places outside the store, with its place and
  what removes it.
- **`operator-intent` is approved and not yet built.** It re-pours the
  liaison's prompt, the skills `leave-note` and `fresh-start`, the Mayor's
  fragment's section on the liaison and ADR 0029, and it changes the
  description in the liaison's agent declaration. This change edits the
  prompt and the two skills, and may add to the declaration. The Mayor
  has ordered `operator-intent`'s build first, in a comment on this
  change's epic.
- **The Mayor acts on the liaison's mail as on the operator's intent,** as
  `operator-intent` has the fragment say.
- **liaison-agent's design declined a knowledge base of the liaison's own,
  beside the stores and the operator's own record.** What it declined was a
  chain of notes that would become a second record of the city's work.
- **Public text names a change by its slug.**

## Approaches

Each was put to the operator as positions with their trade-offs, and the
operator chose.

**How the operator reads the notebook.** *Through the liaison, with a
showing from time to time; directly, as files in a place the operator
browses; a rendered page.* The operator declined all three as things to
build. The notebook is the liaison's internal tool, and the operator does
not intend to read it. They can ask the liaison, and the files are on their
own machine.

**Where the notebook lives.** *A plain directory with no history:* a bad
rewrite is recoverable only from the last backup, and nothing shows what
was written when. *A private repository replicated to the forge's seed:*
notes about the operator would sit on the seed, and a forgetting would have
to reach every replica. *A private git repository of its own on the host,
with no remote:* chosen. A session rewriting its own notes is the likeliest
way to lose one, and history lets the liaison undo that. The log also shows
what the liaison wrote and when.

**Whether the repository has a remote with an outside company.** The
operator raised it and decided against it. Private notes on another
company's server could change what the liaison feels free to write, which
the operator does not want, and Babbie is already backed up off the
machine.

**What limits bind the notebook's content.** *The research's list of
forbidden subjects as hard rules:* it is written for a generic product, and
it would keep out things that bear on how the operator works. *No rules:*
the liaison could write something the operator would be unhappy to find.
*Two rules and honest marking:* chosen. What bears on how the operator
works is what the liaison is expected to remember, whatever its subject,
and the repository having no remote settles the risk the list guards
against.

**What becomes of the harness's memory.** *Two memories,* the harness's for
facts about the city and the notebook for the rest: the liaison chooses
between two places at every write, with the harness's own prompt pulling
toward the shared folder. *The harness's memory pointed at the notebook:*
the notes would take the harness's structure, it needs a settings file per
session that the city does not have, and it ties the pack to one harness.
*One memory, the notebook, with the harness's turned off for the liaison:*
chosen. The operator gave no reason beyond the choice. As the option was
put, one place to write lets the skill be exact, and the liaison and the
Mayor stop writing into each other's notes.

**How learning reaches the liaison's instructions,** decided in the
operator's conversation with the liaison before this brainstorm. The
operator accepted the ladder as the learning they meant, and with it the
condition that the liaison never rewrites its own instructions alone.

## Design

### What the notebook is

The notebook is a git repository of markdown notes on the city's host. It
has no remote. It is outside the city's checkout and every other
repository, so that no push, patch or publication can carry it.

One setting of the city names its place, `WEFORGE_LIAISON_NOTEBOOK`, set
in the liaison's environment. Where the setting is absent, the place is
the directory `weforge-method/<the city's name>/liaison-notebook` in the
user's state directory. The city's name is the last part of the city's
path.

Two things keep a liaison from taking a wrong notebook for its own, or an
empty place for a first start. The notebook's index names the city it
belongs to, by the city's path, since two cities can share a name. And
once the liaison has made a notebook, it keeps one line in its own
working directory that says a notebook exists.

At a start the liaison finds one of three things:

- **A notebook it can read, which names this city.** It reads the index.
- **Nothing at the place, and no line that says a notebook exists.** This
  is a first start. The liaison makes the repository, and tells the
  operator when the conversation begins that it has begun an empty
  notebook.
- **Anything else:** nothing at the place where the line says a notebook
  exists; a notebook that names another city; a directory that is no
  repository, or one git cannot read. The liaison changes nothing, tells
  the operator when the conversation begins what it found, and works
  without the notebook until the operator says what to do.

The notebook has one writer, since a city has one liaison. A commit that
fails, for a lock or any other reason, is told to the operator and tried
again at the next write.

The liaison commits each time it writes. The notebook survives the
liaison's restarts because it is on disk, and the loss of the host because
the host is backed up. A city whose host has no backup has a notebook that
is lost with the host, and the pack's documentation says so.

### What goes where

The liaison decides by the subject of what it has learned.

| What it is | Where it goes |
| --- | --- |
| A decision of the operator's that binds the city, standing or not | The stores, as `operator-intent` has it |
| A thought the operator is still shaping | The operator's own record |
| How the operator's own record is arranged or used | That record's own instructions |
| How the operator and the liaison work together | The notebook |
| What the liaison knows of the operator that bears on the work | The notebook |
| What the liaison has learned about doing its own job | The notebook |
| A fact about the city's machinery | The Mayor, by mail |
| What is in motion in the conversation | The leave-note, as now |

A rule for the operator's own record goes to that record's instructions,
written there with the operator, because other sessions use that record
too and none of them can read the notebook.

A fact about the city's machinery goes to the Mayor so that it lands where
every session can use it. The Mayor acts on the liaison's mail as on the
operator's intent, so this mail says in its first line what it is: the
liaison's own observation, which carries no intent of the operator's and
asks nothing. Where the fact goes from there is the Mayor's. The Mayor's
fragment is not changed.

### What the notebook is not

**It carries no authority.** A note never stands as the operator's
decision, never answers a proposal, and is no precedent for routine policy,
which reads its precedent from the stores. The liaison acts for the city
only on what the stores hold. A principle governs how the liaison works
with the operator and never what the city does: it may say how a proposal
or a choice is put to the operator, and never how one is answered.

**It overrides no instruction and repeats none.** The charter comes
first, then the prompt and the skills, and a note that disagrees with any
of them does not hold. Where the liaison comes to think an instruction is
wrong, it follows the instruction, tells the operator, and proposes the
change. What an instruction already says has no note.

**Nothing of it goes public.** No text of the notebook goes into a mail, a
bead or a patch. A proposal that a practice become an instruction states
the practice anew, with its reason, in public terms. Where the reason is
something the liaison knows of the operator, the proposal says that the
practice has served in the liaison's work with the operator, and nothing
of what the notebook holds.

**It copies nothing.** Where a bead or the operator's own record holds
something, a note points at it.

### What binds its content

No subject is off limits. Two rules bind what is written:

- No secret or credential is written.
- The liaison writes about the operator only what it would say to them
  directly.

Each thing a note states about the operator carries a mark and the date it
was last confirmed. A note on one subject may hold things of different
marks.

| Mark | It means | It holds |
| --- | --- | --- |
| Told | The operator said it | What they said, in the liaison's words, and when |
| Observed | The liaison has seen it | What it saw, and on which occasions |
| Inferred | The liaison concludes it | The conclusion, written as a conclusion, and what it rests on |

Something told is confirmed when the operator says it again, or affirms
it when asked. Something observed is confirmed when the liaison sees it
again.

A guess at why the operator did something is an inference and is written
as one. Before the liaison acts on an inference in a way the operator
would notice, it checks the inference with them, and what they say makes
the note told or removes it.

### The ladder

Each note of the liaison's craft says which rung it is on.

| Rung | What it is | How it gets there |
| --- | --- | --- |
| Observation | What happened, dated, with no rule drawn | The liaison writes it when something goes badly, goes well or surprises it |
| Lesson | A provisional rule, naming the observations it rests on | The liaison draws it, and may try it, knowing it is unproven |
| Practice | A rule the liaison follows every time | The lesson recurs on a separate occasion, or the operator confirms it |
| Instruction | Text in the liaison's charter, its prompt or a skill | A change to this repository, or the operator's adoption into the charter |

The liaison writes and rewrites the first three rungs freely. A practice
changes how it works from its next turn.

A practice becomes an instruction when it ought to hold for every liaison,
or when the liaison keeps failing to follow it from the notebook. The
liaison proposes it to the operator, and where it goes depends on whose it
is.

- **What every liaison should do, in any city, goes to the pack.** On the
  operator's consent the liaison writes a handover with
  `weforge-method.handover` and mails the Mayor that the change is ready,
  as for any change.
- **What holds between this operator and their liaison goes to the
  charter.** A working principle of one operator's is not made into a
  public rule for every city. The liaison drafts the text for the
  operator, the operator adopts or changes it, and it reaches their
  private pack as any change to that pack does.

When the liaison starts with the instruction, the practice's note is
removed, since the instruction is then its home.

Notes move down as well as up. A practice that events or the operator
contradict is rewritten or removed. A lesson that has not recurred is
dropped at consolidation.

### Principles

A call the operator and the liaison make together about how they work is a
principle. It enters as a practice, since the operator confirmed it by
making it. Its note holds the principle in one statement, its reason, and
the date. The liaison tells the operator in one line what it noted, so
that they can correct the wording.

The liaison follows a principle in every case it covers. Where it thinks a
case should be an exception, it says so to the operator and does not
depart quietly. If they agree, the principle itself is rewritten with its
date, so that what holds is always one statement.

A call about the city's work is no principle of the notebook's. It is a
decision, or a standing decision where the operator says it holds for the
future, and it goes to the stores.

### Against agreeing too easily

Published work finds that a memory of a person makes a model agree with
them more. The operator asks the liaison above all to say when they are
wrong. So:

- The notebook keeps one standing note of where the operator has asked the
  liaison to contradict them and where the liaison was wrong to agree. Its
  lines are in the index, read at every start.
- The liaison records what went well and what went badly, and not only
  corrections.
- A preference of the operator's is recorded as a preference about manner.
  It is never recorded as a reason to agree with them on substance.
- Before the liaison puts a proposal or a choice to the operator, it reads
  what the notebook holds of their leanings as something to test and not
  as support. It asks where that leaning would mislead in this case, and
  says so where it would.

### The skill

The pack gains one skill, `weforge-method.notebook`, which the liaison
reads at its start and after a compaction. It then has the skill in its
context and does not read it again for each write. It is the liaison's
alone: a session whose `$GC_ALIAS` is not `liaison` is told that
the skill is the liaison's and does nothing.

**When the liaison reads.**

- At every start: the index, whole, before its leave-note. The index
  tells it whom it works with and how, and the leave-note tells it what
  is in motion.
- After the harness has compacted its context: the index again, and the
  pass over what its context still holds of the conversation. The liaison
  knows a compaction by Gas City's note of the context cycle arriving in
  its turn.
- A note, when the conversation reaches its subject, and before three
  acts: writing a handover, putting a proposal or a choice to the
  operator, and answering the Mayor by its own judgment. Before an answer
  to the Mayor, what it reads is its own craft. The substance of the
  answer rests on the stores.

**When the liaison writes.** It writes in the turn a trigger happens,
since a conversation can end without warning. It answers the operator
first and writes after, in the same turn, so that a write never delays an
answer. A write is the note and its commit, made in one step.

| Trigger | When | What is written |
| --- | --- | --- |
| A call | The operator and the liaison settle how they work | A principle; the operator is told in one line |
| A correction | The operator corrects the liaison | An observation |
| An acceptance | The operator accepts or praises something out of the ordinary | An observation |
| A disclosure | The operator says something about themselves that bears on the work | A note about the operator, marked told |
| A pattern | The liaison sees how the operator works, more than once | A note about the operator, marked observed |
| Craft | Something in the liaison's own job goes badly or well | An observation |
| A repair | The liaison uses a note and finds it wrong or stale | The note, rewritten |

A lesson or a practice is written when the liaison draws one, which is
often at a trigger and sometimes at consolidation.

The liaison does not write the conversation's history, what a bead already
says, what is only in motion, or anything about the city's machinery.

**What a pass cannot recover.** A pass sees only what the liaison's
context still holds. After a compaction the earlier turns are a summary,
and after an end nobody called there is no pass at all. That is why every
trigger writes in its own turn and none waits for a pass. The harness's
transcript on the host does hold the whole conversation, and a liaison
could in principle recover unwritten notes from it. This design does not:
it would bind the pack to one harness's format, and reading a transcript
of that size costs more than the writes it would save. The count of
commits named `pass` in the notebook's log shows how much the triggers
miss in their own turns, and the follow-up reads it. A high count is the
case for a change that recovers from the transcript.

**The rules the skill fixes.**

- **One index,** read whole, of no more than 150 lines. It holds every
  principle and practice in a line each, the lines of the note on
  contradicting the operator, and a map of the notebook's layout and
  notes.
- **One note per subject,** in one file. It opens with what kind of note
  it is, the date it was written and the date it was last confirmed; its
  rung, for a note of the liaison's craft; the mark and date of each
  thing it states, for a note about the operator; and the observations it
  rests on, for a lesson. Notes link to the notes they relate to.
- **A note says what holds now.** It is rewritten whole and never
  appended to, in the present tense, for a reader who knows nothing of
  what it said before. It does not argue with its earlier version or name
  the error it corrects. The same holds for a line of the index. The
  contrast between a note and its earlier version is in git alone.
- **Dates are absolute, in UTC.**
- **One commit per write,** whose message begins with the trigger's name.
  What `leave-note`'s pass writes is named `pass`, and a consolidation
  `consolidation`. The log then shows which triggers fire and which never
  do.
- **Consolidation** when the index passes its size or the notebook passes
  fifty notes, and at the pass of `leave-note`. Duplicates are merged,
  observations are folded into the lessons they support, lessons that have
  not recurred are dropped, and an inference long unconfirmed is checked
  with the operator or dropped. Each note rewritten since the last
  consolidation is read cold, and what still argues with an earlier
  version is taken out. Where consolidation cannot bring the
  index under its size, the liaison says so to the operator: either
  practices are due to become instructions, or the size is wrong.

**The layout is the liaison's.** The skill offers a starting layout: the
index, and three directories for the operator, for working together and
for the craft. The liaison may change it, and writes the layout into the
index so that the next liaison finds it there.

**Showing.** Asked what the notebook holds, about the operator or about
anything, the liaison shows the notes themselves, whole, and no summary of
them.

**A correction** by the operator rewrites the note, and the earlier text
stays in the history.

**Forgetting.** When the operator asks the liaison to forget something,
the liaison does four things, in this order.

1. It removes the matter from every note and from the index.
2. It writes the date and the trigger's name of every commit, and nothing
   else of them, into one file of the notebook, so that the record of
   which triggers fired survives.
3. It replaces the repository. It removes the repository's git directory,
   makes a new repository in the same place, and commits the notes once,
   with a message that does not name the matter. No command that rewrites
   history is used, since such commands leave earlier objects behind for
   a time.
4. It confirms that the repository holds one commit and no object beyond
   that commit's, and that a search of the files for the words the
   operator names finds nothing.

It then tells the operator that this is done, and what a forgetting does
not reach: the host's backups, which hold the earlier state until they
are pruned, and the harness's transcript of the conversation in which the
matter was said.

A forgetting costs the notebook its earlier history. After one, the
liaison can no longer undo a rewrite made before it. That is the price of
a forgetting that leaves no trace in the notebook, which the operator
chose.

### The liaison's prompt

The prompt changes in five places. It names the skill and no path.

- **What it keeps.** The liaison keeps one thing of its own, the notebook,
  which holds its working relationship with the operator and its craft.
  The passage gives the table of what goes where in the liaison's own
  terms, and says that the notebook carries no authority and that nothing
  of it goes public. The liaison has three standing duties: a decision is
  on its bead when it is made; a standing decision is on the standing bead
  before it is first applied; and what the liaison learns is in the
  notebook in the turn it learns it.
- **Its start.** On every start the liaison reads the notebook's index,
  then its leave-note, takes up what the leave-note points at, marks it
  read, and waits for the operator. It reads the index again after a
  compaction. Where it found anything at the notebook's place but a
  notebook it could read, it tells the operator when the conversation
  begins.
- **Its mail.** A mail that tells the Mayor a fact about the city's
  machinery says in its first line that it is the liaison's own
  observation and carries no intent of the operator's.
- **What it never does** gains one line: it never changes its own
  charter, its prompt or a skill, and proposes the change to the
  operator.
- **What it does** gains one line: it learns, by the notebook's skill.

### The other texts

- **`leave-note`** gains a step after its first: the pass. Its first step
  looks over the conversation for what belongs to the city and is not yet
  in the stores. The pass looks over the same conversation for what
  belongs in the notebook, which a trigger should have written and did
  not, and then consolidates.
- **`fresh-start`** says that a fresh start with no leave-note begins from
  the stores, the operator's own record and the notebook.
- **`README.md`, `skills/README.md` and `docs/roadmap.md`** describe the
  notebook, its skill and its setting where they describe the liaison.

### The settings

Two things are set in the liaison's environment: the notebook's place,
where the owner wants one other than the default, and the variable that
turns the harness's memory off. The second belongs to every city, since a
liaison with two memories is what this design removes. It is set by the
pack where Gas City lets a pack's agent carry its environment, and
otherwise by the city's patch of the agent and the factory's defaults.

The skill's name and the setting's name are added to the factory's public
interface, under this repository's ADR 0002 and the rules of its ADR 0028.

### The present notes

WeForge's liaison has notes in the folder it shared with the Mayor. They
move in the city's drill, by a task of the city's part, and no text of
the pack speaks of them.

1. The operator asks the liaison, on its first start with the notebook,
   to take its notes from that folder, and names the folder. The task
   records the folder's place for them.
2. The liaison reads the folder once and takes into the notebook what is
   its own: the notes it wrote, and what the Mayor noted about working
   with the operator that the liaison needs too. It changes nothing in
   the folder.
3. The liaison mails the Mayor which notes it took and which of them were
   only its own.
4. The Mayor removes from its folder the notes that were only the
   liaison's. The folder stays the Mayor's.

### Beside `factory-definition`

The notebook is made by the liaison, outside the store, at the default
place this spec names. So the factory's account contract lists that
place. The notebook is the owner's data, and what an uninstall does with
it is that contract's to say. This spec asks one thing of it: an
uninstall never removes a notebook without saying so.

### Beside `operator-intent`

This spec is written in that change's terms. Both changes re-pour the
liaison's prompt where it says what the liaison keeps and how it starts,
and both edit `leave-note`, `fresh-start` and the liaison's agent
declaration. The Mayor has ordered `operator-intent`'s build first, so
this change's plan is written on that change's merged texts.

`operator-intent`'s shared rule says what crosses from the operator's
conversation to the city: their intent and their decisions, and nothing
else. The notebook is not the city's record, so that rule does not decide
what the notebook holds. The notebook's own rules do. They agree with the
shared rule in two things: the notebook holds no record of the
conversation, and what the operator told the liaison is written in the
liaison's words and quoted only by the quoting rule.

### The record

A record in this repository's series decides that the liaison keeps a
notebook of its own, private and without authority; that it is the
liaison's one memory; that what it learns climbs the ladder; and that its
instructions change only with the operator's consent, the pack's texts by
a change to this repository and the charter by the operator's adoption.
Its context states what liaison-agent's design declined and why the
notebook is not that: it holds none of the city's work. It stands beside
ADR 0029 and amends nothing. It names the mechanism, that the harness's
own memory is turned off for the liaison, and no variable, as ADR 0001
asks.

weforge-commons gains no record, since nothing here binds another
repository.

### The checks

In `nix flake check`:

- The skill is present under its name. It says that it is the liaison's
  alone and has any other session do nothing, and it holds the reading
  and writing triggers, the two rules on content, the three marks, the
  four rungs and the steps of forgetting.
- The liaison's prompt names the skill, holds its three standing duties
  and its start's order, and still names no path, host or tool.
- `leave-note` holds the pass, after its first step and before the
  leave-note is written.
- The README names the skill and the setting.
- The steps of forgetting, run on a scratch repository with several
  commits, leave one commit, no object beyond that commit's, the
  forgotten text in no file and no object, and the dates and triggers of
  the earlier commits in their file.

No check shows that a liaison learns well or remembers what it should.
That is the proof on Babbie.

## Parts, in order

1. *weforge-method.* The skill; the liaison's prompt; `leave-note` and
   `fresh-start`; the liaison's environment where the pack sets it; the
   README, the skills' README and the roadmap; the tests; and the record.
2. *weforge, the city.* The liaison's environment where the city sets it;
   a reading of Babbie's backup that shows the notebook's place covered;
   the pin; the operator's fresh start of the liaison; and the drill, the
   move of the present notes included.

Part 2 follows part 1's merge.

## Completion

The change is complete when, on Babbie's city:

- **The notebook exists.** The liaison on the new pin has made its
  notebook, at a place the city's part has read as covered by Babbie's
  backup, and has taken its notes from the folder it shared with the
  Mayor. The Mayor's index is not in the liaison's context, and the
  liaison writes nothing to that folder.
- **A principle carried across a start.** The operator and the liaison
  make a call about how they work. The liaison notes it and tells the
  operator in one line. After a fresh start, the new liaison applies it
  without being told.
- **A forgetting.** The operator asks the liaison to forget a note made
  for the drill, and names its words. The repository then holds one
  commit, a search for those words finds nothing, the earlier commits'
  dates and triggers are in their file, and the liaison says what the
  forgetting did not reach.
- **The checks pass** in weforge-method, and the record is in its series.

A first read, three days after completion: the liaison reports from the
notebook's log which triggers have fired, how many commits are named
`pass`, and how near the index is to its size. A trigger that misfires is
then caught while the notebook is small.

The follow-up, two weeks after completion: the liaison reports from the
notebook's log what it wrote and under which trigger, which triggers never
fired, what climbed the ladder, and which notes proved wrong. The operator
says whether the liaison remembered what it should have, and whether it
contradicted them where they were wrong. The report tests the two points
where the evidence was thin, and what it finds is put to the operator as a
change to the skill where one is called for.

## Left to the Mayor

- The hand for the city's files.
- The removal from its own folder of the notes the liaison names as only
  its own.
- The note on `factory-definition`'s epic, or on the epic of the change
  that writes the account contract's entries, that the notebook's place
  is listed there.

## Left to the planner and the builder

- The reading of Gas City at the city's pin: whether a pack's agent
  carries its environment, and so where the harness's memory is turned
  off; and that its note of the context cycle reaches the liaison's turn,
  as the signal of a compaction.
- How this change's addition to the liaison's agent declaration sits
  with `operator-intent`'s change to its description.
- Whether the user's state directory is the right default on the hosts
  the pack serves, and how the skill names it.
- Whether the steps of forgetting are commands in the skill or a command
  of the pack. Either way they are the steps above, and the check holds.
- Where the line that says a notebook exists is kept, read at the city's
  pin: the liaison's working directory where that survives its restarts,
  and otherwise another place of the city's that does.
- The form of a note's opening lines and of a commit's message.
- The wording of every text, from the declarations above and by the
  pack's documentation skill. The sizes of the index and of the notebook
  are first values, which the follow-up may change.
- The record's number.

## Inputs

- The handover, written by the liaison and mailed to the Mayor on
  2026-11-16, from which the Mayor opened this change, and the research it
  reports: a benchmark of agent memory in which plain files recall
  competitively, `https://www.letta.com/blog/benchmarking-ai-agent-memory`;
  a model provider's file-based memory tool,
  `https://platform.claude.com/docs/en/agents-and-tools/tool-use/memory-tool`;
  and a study in which a memory of the user made models more agreeable,
  `https://www.eecs.mit.edu/personalization-features-can-make-llms-more-agreeable/`.
- The brainstorm's exchange with the operator of 2026-11-16, whose
  decisions this spec states and the brainstorm's phase bead holds with
  their reasons.
- The two outside reviews of 2026-11-16: the first taken in one round, and
  the second brought by the operator, which read the design against the
  wider architecture.
- The Mayor's comment on this change's epic of 2026-11-16, which orders
  `operator-intent`'s build first.
- The harness's documentation of its memory:
  `https://code.claude.com/docs/en/memory`.
- This repository: the liaison's prompt, its agent declaration and the
  tests on both; the skills `leave-note`, `fresh-start` and `handover`;
  the Mayor's fragment; the README; the specs of `liaison-agent` and
  `operator-intent`; and ADRs 0001, 0028 and 0029.
- weforge-commons: `CONTRIBUTING.md`.
- The city: its declaration of the liaison, and the memory folder the
  liaison shares with the Mayor.
