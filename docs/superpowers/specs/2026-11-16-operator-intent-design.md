# Operator intent: a session carries what the operator means and records what the operator decides

Date: 2026-11-16. Status: written from the brainstorm of 2026-11-15 and
2026-11-16, each section approved by the operator as it was put, and revised
in one round after its outside review; the operator's approval of the whole
is still to come.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Slug: `operator-intent`. Work on the route, ahead of the queue.

## Intent

WeForge's sessions were told to carry "the operator's word" and to record it
"in the operator's words". The liaison's prompt, the Mayor's fragment, two
skills and three decision records all say so. A session that reads those
sentences treats everything the operator says as text to pass on.

The liaison's second drill showed it on 2026-11-15. The operator gave a
playful cue to start the drill, a count to three, and the liaison mailed the
Mayor that cue word for word, headed as the operator's word in their words.
The operator has seen the Mayor do the same. Two things go wrong when this
happens:

- **The record fills with what was never meant for it.** The operator
  cannot think aloud or be playful with a session without that talk
  reaching a bead in a public scope.
- **The receiving session gets a quotation where it needed a meaning.** A
  Mayor handed the operator's sentences has to work out what they were for,
  without the conversation that surrounded them.

The operator named the cause as the phrasing itself, and noted that people
rarely speak of passing down someone's word outside religious settings. The
operator also named what must not be lost: sessions work better when it is
clear who owns what and who answers for it.

This change re-pours the method's text around two things that cross from
the operator to the city: the operator's intent and the operator's
decisions. It states, in each prompt, what that session owns. When it is
done, a session the operator talks with carries what they mean, records what
they decide with the reason, and leaves the rest of the conversation where
it was said.

## Terms

**The operator's intent** is what the operator wants achieved: the goal, the
constraints and the reason. A session carries it in its own words.

**A decision** is a choice of the operator's that binds the city: a
priority, the route among changes, a change to open, an answer to a
proposal, an approval, or a choice among options put to them. It is recorded
with its reason on the bead it concerns.

**A standing decision** is a decision the operator says holds for the
future, for a kind of question, such as whether a deploy may restart the
host at a seam.

**Conversation** is everything else the operator says: thinking aloud, play,
a reaction, an idea still being shaped. It is neither carried nor recorded.

**The quoting rule:** a session quotes the operator only where the words are
themselves the constraint. That is a name, a figure, a text to be used as
written, or a phrase the operator says must stand as said.

**The shared rule** is the passage, written once in the pack, that says what
crosses from the operator's conversation and how a decision is recorded. It
is rendered in the prompt of every session the operator talks with.

**Live text** is text a session reads in order to act: a prompt, a skill, a
help text, a step's prompt, a README, a decision record that still holds,
and the tests that assert them. Past specs, plans, builds and evidence are
history.

**The retired sense.** After this change no live text uses "word" or "words"
for an instruction, a decision or a say-so that carries authority: the
operator's, an owner's or a caller's, or one session's to another, as in the
liaison's word or the Mayor's. "Standing word" goes with it. Three other
uses are not that sense and stay:

- the capacity card's word for a meter, such as `ahead`;
- words as text, as in a session's own words or a program's;
- a file's word, as weforge-commons' ADR 0021 speaks of what a project's
  configuration says.

## Principles this change applies

**The what and the how** (weforge-commons ADR 0018; this repository's ADR
0029). At each crossing one side brings the what and the other holds the
how. This change names what each side owns, in the prompt of each.

**A rule is written with its purpose and its scope.** A model provider's
published guidance on prompting says that recent models read a bare absolute
as total, that an exception written beside such a rule often fails to cancel
it, and that a statement of what a session owns changes its behaviour
strongly. So each rule here says what it is for and how far it reaches, and
each statement of ownership names its remit.

**Purpose and end state travel; exact words travel only where they bind.**
This is the practice of commander's intent in mission command.

**A record holds decisions and their reasons, not the debate.** This is the
practice of minutes and of decision records. A decision that is replaced is
kept, and the later record supersedes it.

**One owner per thing, who also holds the authority.** Handing a class of
future answers to another is therefore the owner's act.

**A text states what holds now.** A document that a session acts from says
what is true, and the history of how it came to be true is kept in the
change's spec and its commits.

No study covers how a person's intent is best passed to an agent, so these
principles are design reasoning from neighbouring practice, not proven
method. The proof is the operator's experience on Babbie.

## Goals

- The operator talks loosely with any session, and only what they mean and
  what they decide reaches the city.
- A session that was not in a conversation can act on its outcome: it reads
  the intent in plain terms and each decision with its reason.
- Each prompt says what its session owns, so that ownership and
  accountability are as clear as they were.
- A decision the operator did not make does not stand on record as theirs:
  the operator sees each record when it is made, and their correction
  replaces it.
- No live text in weforge-method, weforge-commons or the city uses the
  retired sense.

## Non-goals

- **The liaison's charter and the Mayor's,** which open their prompts. They
  are the operator's own and live in the operator's private pack. No use of
  the retired sense was found in them.
- **A tag on everything carried,** such as said, interpreted or chatter. The
  liaison advised against it and the operator's choice of shape leaves it
  out.
- **The failure of the connector to the operator's own record.** It is a
  separate matter.
- **A change to any program's behaviour.** The channel, the alert tool, its
  delivery records and the watchdog work as they do.
- **A change to lazy consensus, to the three doors or to routine policy.**
- **Rewriting past specs, plans, builds, evidence or the comments on
  existing beads.**
- **A test of the skills' prose.** No test asserts the text of `leave-note`
  or `fresh-start` today, and this change adds none.

## Anti-goals

- A rule and its exception side by side: "the operator's word, except what
  is only conversation".
- A decision record whose job is to announce that a term was retired, or
  that other records were rewritten.
- A test that searches the texts for the retired sense, which would keep
  its phrasing in the tests.
- A reason invented for a decision the operator gave without one.
- A session that turns one answer into a standing decision by its own
  judgment.
- A confirmation the operator must give before a decision is recorded.
- A transcript of the operator on a bead.

## Constraints

- **The city's scope is public,** mail included. A session's misjudgment
  about what the operator decided is therefore published until it is
  corrected.
- **This repository's ADR 0001** has a record revised in place while it is
  Proposed. ADRs 0017, 0025, 0028 and 0029 are all Proposed. The same record
  asks a change that makes a significant decision to add its ADR in the
  same change.
- **weforge-commons' ADR 0028 is Accepted** and still holds. That series
  has amended and corrected records in place before, each with a dated note
  in its Status (its ADRs 0007 and 0013).
- **weforge-commons' ADR 0013 uses the retired sense** in its priority
  table and one sentence. Its ADR 0027 says those no longer hold and
  replaces them, and names them in saying so.
- **The watchdog reads a proposal's bead.** It takes any comment there
  whose author is neither the Mayor nor an order as an answer to the
  proposal, and mails that comment's text to the Mayor.
- **The tests read the prompts as written,** not as rendered: they assert
  phrases in the template files. The hand's tests also hold its prompt
  under sixty lines and allow the word "Mayor" in it once. The fragment's
  tests split it at its `###` headings and require the section on the
  liaison to be its last.
- **Gas City's templates.** A fragment a pack defines is rendered wherever a
  prompt names it, as the city's Mayor prompt renders the Mayor's fragment.
  Whether a pack's own agent prompts, and a fragment inside another
  fragment, render one the same way is not yet read at the city's pin.
- **No bead labelled `standing-word` exists** in the city's scope today, so
  no standing word has been recorded. `liaison-agent`'s remaining drill
  would make one if it ran before the city takes this change. No program
  reads that label or the bead's title; the liaison's prompt and the tests
  name them.
- **A pin's move that changes a step's prompt is an act** under the Mayor's
  standing proofs, and opens a route audit. This change alters three steps'
  prompts on the publish route. Such audits are routine at the pin's moves.
- **The liaison's fresh start is the operator's command.** The Mayor takes
  its own handoff at a seam.
- **The city's `AGENTS.md` is edited by other changes in flight:**
  `clean-close`, `personal-pack` and `factory-definition` each have a part
  that touches it, and `personal-pack`'s plan has an unbuilt task that would
  write the retired sense into it.
- **`liaison-agent` is still open.** Its remaining work is the city's drill
  and the strategy session's retirement.
- **Public text names a change by its slug.**

## Approaches

Each was put to the operator as positions with their trade-offs, and the
operator chose.

**The shape of the change,** decided in the operator's conversation with
the liaison before this brainstorm. *Keep "the word", narrowed to
decisions:* it leaves the phrasing that causes the trouble. *Hold the change
until the liaison's drills are done:* declined. *Re-pour the text around
intent and decisions, with ownership stated in each prompt:* chosen.

**How something said becomes a recorded decision.** *The session reads back
first and records on a yes:* every decision takes a confirmation, which is a
small gate of the kind the method has removed, and a decision made on
leaving goes unrecorded. *The session records silently:* a misjudged remark
surfaces only when someone acts on it. *The session records, and says so in
one line:* chosen. The operator is then free to talk loosely, which improves
what they give, because they can trust the session to take the essence; and
the session's judgment is visible when it is made.

**Which sessions the rule binds.** *The liaison and the Mayor:* the habit of
quoting would continue in a brainstorm, where the operator thinks aloud the
most, and new specs would go on showing the retired sense to every session
that reads them. *Every session the operator talks with, a hand a person
works in included:* chosen.

**When a decision becomes standing.** *The liaison judges that it stands,
and says so:* one answer, over-generalised, goes on quietly answering
proposals. *Only on the operator's say:* chosen. A standing decision hands
the liaison the operator's authority for a class of questions, and
delegating authority is the owner's act.

**Which documents are re-poured.** *Live text re-poured, and the decision
records amended by a new record that each points to:* the records sessions
cite would keep the retired sense in their bodies. *Everything rewritten,
past specs and plans included:* the specs would no longer show what was
approved, and the evidence quotes them. *Live text re-poured, with this
repository's ADR 0029 and weforge-commons' ADR 0028 re-poured in place:*
chosen. The operator gave no reason beyond the choice; as the option was
put, the two records are a day old and sessions cite them.

**Whether a new decision record is written.** *One in each series, stating
the new rule:* it would repeat the re-poured records, announce that a term
was retired, and note that records were rewritten, and the last two are
traces of the change and not decisions. *None:* chosen. The history is in
this spec and the commits.

## Design

### Who owns what

Each prompt states its session's ownership in that session's own terms.

| Owner | Owns |
| --- | --- |
| The operator | What the city is to achieve and why, and the decisions that are theirs: a priority, the route among changes, a proposal through the three doors, a public commitment, a cost |
| The Mayor | How and when: which rig, which model, the order of the work along the route the operator set, a hold or a lift, and whatever the plans did not foresee |
| The liaison | The conversation with the operator, and carrying their intent faithfully: what reaches the Mayor is what the operator meant, with no condition added and none dropped, and each decision is on record with its reason |
| A hand | The work its charge names. Whoever gives the charge owns what it asks and why. In a brainstorm that is the operator, and the hand owns the design that meets their intent |

The liaison's ownership is also its accountability. Where a mail of the
liaison's misstates what the operator meant, the liaison answers for it and
corrects it.

### The shared rule

The pack holds one passage that every session the operator talks with
renders: the liaison, the Mayor and the hand. Its text, which the builder
may tighten and may not extend in meaning:

> The operator owns what the city is to achieve and why. When they talk
> with you, most of what they say is conversation: thinking aloud, play, a
> reaction, an idea still taking shape. They talk freely because you take
> from it only what they mean. Two things cross from that conversation to
> the city.
>
> **Their intent** is what they want achieved: the goal, the constraints
> and the reason. Carry it in your own words, so that a session that was
> not in the conversation can act on it.
>
> **Their decisions** are the choices that bind the city: a priority, the
> route among changes, a change to open, an answer to a proposal, an
> approval, a choice among options put to them. When you judge that the
> operator has decided, write the decision on the bead it concerns: what
> was decided, the reason, that it is the operator's, and the date. Then
> tell the operator in one line what you recorded, so that they can correct
> you. A correction is a later comment that says what it replaces; it is
> the one that holds, and the first stays. Where they gave no reason, say
> so and supply none. Where you are unsure whether they decided, ask them
> then, in the conversation.
>
> Quote the operator only where the words are themselves the constraint: a
> name, a figure, a text to be used as written, or a phrase they say must
> stand as said.

The passage has no heading of its own, so it sits inside a section of each
prompt. It is the pack's own, rendered by the pack's texts, and is not
offered to a city as interface.

It has one source, so that the three prompts cannot drift apart. The plan
reads at the city's pin, before it writes part 1's tasks, whether Gas City
renders one fragment in a pack agent's prompt and inside the Mayor's
fragment. Where it does, the tests assert the passage on its source and the
call to it in each of the three prompts. Where it does not, the text is
repeated in each and a test holds the copies equal.

The rule's reach is the conversation with the operator. A session the
operator is not talking with, such as a hand charged by mail, records no
decision as the operator's and tells the operator nothing.

### The liaison's prompt

The prompt is re-poured whole. It keeps what the liaison does, what it never
does, what it brings to the operator, its mail, its tool and its two
commands. What changes:

- **Its opening** states the ownership above, and says that the liaison
  carries the operator's intent to the Mayor.
- **The shared rule** is rendered in it.
- **Where no bead yet concerns a decision,** the liaison's mail to the
  Mayor is its record, as mail is now.
- **Its mail to the Mayor** states the operator's intent in the liaison's
  words: what must be true, what must not break, what surrounds it and the
  reason. It quotes by the quoting rule. The path stays the Mayor's.
- **A correction after the mail.** Where the operator corrects a decision
  or an intent that the liaison has already mailed, the liaison mails the
  Mayor the correction.
- **Standing decisions** are kept on one open task in the city's scope,
  labelled `standing-decision`, which the liaison makes once before it
  records the first. Each is one comment: a first line
  `kind: <the kind of question> · given <YYYY-MM-DD>`, then the decision
  and its reason. The liaison records one only when the operator says the
  decision holds for the future, and before it first applies it. Where the
  operator answers a kind of question the same way repeatedly, the liaison
  may ask whether the answer should stand; it never makes one stand by its
  own judgment. A withdrawal is a later comment
  `withdrawn: <the kind> · <YYYY-MM-DD>`, a replacement is a later comment
  of the first form, and the earlier comments stay: the newest comment for
  a kind says what holds. A standing decision the operator keeps privately
  is applied from their own record: on a bead the liaison says that it
  answers under one the operator keeps privately, names the kind, gives its
  reason in public terms and quotes nothing.
- **A proposal through the three doors** is answered only with the
  operator's decision on it, or under a standing decision that names its
  kind. The liaison's comment on the proposal's bead says whose answer it
  is, what was chosen and why. The watchdog takes every comment of the
  liaison's there as an answer and mails its text to the Mayor, so the
  liaison writes on a proposal's bead only an answer or the correction of
  one, each complete in itself.
- **Routine policy** stays as it is and is told apart from a standing
  decision. It is the liaison's own answer to an ordinary question of the
  Mayor's, recorded as the liaison's with its reason: reversible, inside an
  approved spec or the route the operator set, and of a kind the operator
  has decided the same way before, as the stores show. It never answers a
  proposal through the three doors. A standing decision is the operator's
  own, and can.
- **Its two standing duties:** a decision is on its bead when it is made,
  and a standing decision is on the standing bead before it is first
  applied.

The agent's description in `agent.toml` says that the liaison carries the
operator's intent to the Mayor.

### The Mayor's fragment

Four passages change, and the rest of the fragment stands. The section on
the liaison stays its last.

- **Its opening** states the ownership above. "No step waits for the
  operator's word" becomes a rule with its purpose: no step waits for the
  operator, because an approval is never a gate and the operator enters
  when they can; what only the operator can decide reaches them as a
  proposal.
- **Record first.** A decision the operator gives the Mayor is recorded on
  the bead it concerns, with its reason, before the Mayor acts on it, and
  an answer to a proposal goes onto the proposal's bead before the Mayor
  closes it. The passage says what the rule is for: a session that was not
  in the conversation can read what binds the city. It says how far the
  rule reaches: the operator's decisions and the intent that crosses, never
  the conversation.
- **The shared rule** is rendered inside Record first, for the operator who
  talks with the Mayor directly. The fragment says that a question put to
  the operator in a conversation holds no work that is running.
- **The liaison.** What the liaison mails is the operator's intent, as the
  liaison carries it, and the Mayor acts on it as on the operator's own.
  Where a mail leaves the operator's meaning unclear, the Mayor asks the
  liaison and does not wait. A decision of the operator's that the liaison
  has recorded is on the bead it concerns, with its reason. A proposal is
  settled by the liaison under a standing decision of the operator's or
  carried to the operator, and a comment by the liaison on its bead says
  whether it is the operator's decision or the liaison's own under a
  standing decision. The bead of the operator's standing decisions tells
  the Mayor the operator's intent and replaces no proposal. A decision the
  operator gives the Mayor directly is still theirs, under Record first.

### The hand's prompt

The hand's prompt gains two things.

- **Its ownership,** stated by the charge and without naming who gives it:
  whoever gives the charge owns what it asks and why, and the hand owns how
  the work is done and its record.
- **The shared rule,** with one sentence of the hand's own: it holds where
  a person works in the session, and a decision made in a brainstorm goes
  on the brainstorm's phase bead as it is made.

A spec the hand writes states the operator's decisions and their reasons,
and quotes by the quoting rule.

The hand's tests on its prompt's length and on the one mention of the Mayor
stand. The ownership sentence is written to keep the second. Where the
shared rule has to be repeated in the prompt, the length the test allows
grows by the rule's own length and no more.

### The skills

- **`leave-note`.** Its first step has the liaison look for a decision of
  the operator's that is not yet on its bead, and for intent it was
  carrying to the Mayor and has not mailed, and place each. What follows
  the note says that what was decided since is on its beads.
- **`fresh-start`.** The same sentence about what was decided since.
- **`handover`.** A handover states the operator's intent and what the
  operator decided, and quotes by the quoting rule. The skill's five ways a
  handover goes wrong stand.

### Other live text in weforge-method

| Text | What changes |
| --- | --- |
| `README.md`, the paragraph on the liaison | The liaison carries the operator's intent, and settles a proposal under a standing decision |
| `docs/roadmap.md`, the Mayor's instruction layers and the liaison | Record first covers the operator's decisions and the Mayor's; the liaison carries the operator's intent |
| `commands/escalate/help.md`; and in `src/bin/channel.rs` the long help and the flag's own line | `--deadline-minutes` is used only by the operator's decision |
| `assets/workflows/publish/preflight.md`, `propose.md`, `merge.md` | Delivery runs without waiting for the operator |
| `methodologies/superpowers/README.md`, the staged contributions | What is not staged is so by the operator's decision |

The channel program's help is the only text in a program that changes.

The tests that assert these texts, and the fixtures that use the retired
sense or the old label, change with them: `tests/fragment.rs`,
`tests/liaison.rs`, `tests/channel_command.rs`, `tests/channel_mcp.rs`,
`tests/capacity_pipeline.rs` and `tests/watchdog_lifecycle.rs`. The last
holds tests that `nix flake check` does not run; their fixtures change all
the same.

### The records in weforge-method

Four records are revised in place, as ADR 0001 provides for a Proposed
record. None gains a note of the revision, and each keeps its date.

- **ADR 0029** is re-poured whole: its context, its decision and its
  consequences. Its decision then says that the Mayor acts on the liaison's
  mail as on the operator's intent; that the liaison answers the Mayor from
  the operator's decisions, a standing decision included; and that Record
  first holds in this form for every session the operator talks with: a
  decision of the operator's is on the bead it concerns, with its reason,
  when it is made, the operator is told what was recorded, and a standing
  decision is on the standing bead, on the operator's say, before it is
  first applied. It says what each of the operator, the Mayor and the
  liaison owns. It calls a charter the owner's own instructions to the
  session it opens.
- **ADR 0025**'s one sentence on the operator's words: the operator's
  decisions go on the bead they concern, each with its reason, before the
  Mayor acts.
- **ADR 0028**'s description of the Mayor's charter, in the same terms as
  ADR 0029's.
- **ADR 0017**'s one phrase on a caller's word: the change moves when the
  caller says so.

ADR 0001's test for a new record is met by ADR 0029 as revised. The
decision this change makes is a revision of the one that record holds, and
it is recorded there.

### weforge-commons

ADR 0028 is re-poured whole, in place, and retitled: the operator's
conversation with the factory is the liaison's, and the Mayor's proposals
reach the operator through it. Its file is renamed to match. Its decision
then says that the liaison carries the operator's intent to the Mayor; that
the Mayor acts on the liaison's mail as on the operator's intent; that a
decision of the operator's is on the bead it concerns, with its reason,
before that mail is sent; that the liaison answers a proposal under a
standing decision of the operator's that names its kind, or carries it to
the operator, and writes the operator's decision on the proposal's bead;
and that the same holds for whichever session the operator talks with.

The record is Accepted and the substance of one of its sentences changes,
so its Status gains one dated line, as that series' amended records carry:
that it was amended on the date of its patch by the change
`operator-intent`, to record the operator's decisions with their reasons.
The README's row and `CONTRIBUTING.md`'s link follow the new title and file
name, and weforge-commons' own checks pass. A build record of
`liaison-agent` cites the old path and is history.

ADR 0013's priority table and its sentence on a slot are left as they are,
and so is ADR 0027's sentence that names them. ADR 0027 already says they
no longer hold, and a session reads the priorities from its table and from
`CONTRIBUTING.md`.

### The city

`AGENTS.md` has two sentences to re-pour: the Mayor's charter is the
operator's own instructions to the Mayor, and the liaison carries the
operator's intent to the Mayor. The Mayor's prompt has the first of those
sentences again, and `city.toml` has one comment that dates a decision of
the operator's.

The pin then moves to the pack's new commit. Where a bead labelled
`standing-word` exists by then, the Mayor relabels and retitles it, and it
goes on as the bead of the operator's standing decisions; its earlier
comments keep their form. The Mayor takes a handoff at its next seam and
the operator calls the liaison's fresh start, so that both run the new
text.

### Beside other changes

- **`liaison-agent`.** Its completion has a proposal settled under a
  standing word. Run after the city takes this change, that drill is a
  proposal settled under a standing decision, and makes its bead under the
  new label. Run before, it makes the bead the Mayor then relabels. The
  order is the Mayor's. None of that change's history is rewritten; its two
  decision records are the ones this change re-pours.
- **The city's `AGENTS.md`.** Parts of `clean-close`, `personal-pack` and
  `factory-definition` edit the same file. The Mayor orders the patches,
  and each is written on the file as it then stands.
- **Unbuilt tasks of `personal-pack` and `factory-definition`** write
  their texts in the terms of this spec. The Mayor notes it on each epic.
- **An open change whose title uses the retired sense** is the Mayor's to
  retitle.

### The checks

In `nix flake check`:

- Each of the three prompts holds its own statement of ownership.
- The shared rule is asserted on its one source, with the call to it in
  each of the three prompts; or, where it is repeated, the three copies are
  equal.
- The liaison's prompt names the label `standing-decision`.
- The fragment's tests hold its four changed passages, with the section on
  the liaison still its last.
- The hand's tests stand, as The hand's prompt says.
- The two help texts for `escalate` agree, as they do now.

No test searches for the retired sense. The Mayor's notes on the changes in
flight and each patch's review are what keep it from returning.

No check shows that a session carries the operator's intent well. That is
the proof on Babbie.

## Parts, in order

1. *weforge-method.* The shared rule and the three prompts; the two liaison
   skills and `handover`; the other live text, the tests and their
   fixtures; and ADRs 0017, 0025, 0028 and 0029 revised in place.
2. *weforge-commons.* ADR 0028 re-poured and retitled, the README's row and
   `CONTRIBUTING.md`'s link.
3. *weforge, the city.* Its four lines; the pin, and the standing bead's
   label where one exists; then the Mayor's handoff and the liaison's fresh
   start.

Part 2 waits on nothing and runs beside part 1. Part 3 follows part 1's
merge and the delivery of the pack's programs.

## Completion

The change is complete when, on Babbie's city:

- **The new text runs.** The Mayor and the liaison have each started on the
  new pin.
- **A loose conversation.** The operator talks with the liaison, with play
  in it and one real decision, and the liaison mails the Mayor.
- **A second reader.** A session other than the liaison reads that mail and
  the decision's record, and finds each of these: the mail states the goal,
  the constraints and the reason in the liaison's words; it quotes the
  operator nowhere but by the quoting rule, and carries none of the play;
  the decision's record says what was decided, the reason or that none was
  given, that it is the operator's, and the date. The operator says whether
  they were told in one line what was recorded.
- **The texts.** The checks pass in weforge-method and weforge-commons. One
  search of the three repositories for "word" and "words", outside their
  past specs, plans, builds and evidence, is read hit by hit against The
  retired sense, and finds no live use but the three that stay and
  weforge-commons' ADRs 0013 and 0027. The search and its reading are
  recorded with the change's evidence.

The drill of a standing decision is `liaison-agent`'s, and is not repeated
here.

## Left to the Mayor

- The order of this change beside the others in flight, and how part 1 is
  built.
- The order of `liaison-agent`'s remaining drill against the city's part of
  this change, and the standing bead's label where the drill ran first.
- The delivery of the pack's programs to Babbie, by the procedure of the
  day.
- The route audit that the pin's move opens, since three steps' prompts
  change.
- The notes on `liaison-agent`'s, `personal-pack`'s and
  `factory-definition`'s epics, the order of the patches to the city's
  `AGENTS.md`, and the title of its own open change.
- The hand for the city's files.

## Left to the planner and the builder

- The reading of Gas City's templates at the city's pin, before part 1's
  tasks are written, and with it how the shared rule's one source is
  rendered in the three prompts.
- The wording of every text, from the declarations above and by the pack's
  documentation skill. The shared rule's text may be tightened and may not
  be extended in meaning.
- The title of the bead of the operator's standing decisions.
- The form of the tests.

## Inputs

- The handover, written by the liaison and mailed to the Mayor on
  2026-11-15, from which the Mayor opened this change; and the mail of the
  liaison's second drill of the same day.
- The brainstorm's exchange with the operator of 2026-11-15 and 2026-11-16,
  whose five decisions this spec states and the brainstorm's phase bead
  holds with their reasons.
- The outside review of 2026-11-16, taken in one round.
- A model provider's published guidance on prompting:
  `https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices`.
- This repository: the liaison's prompt and description, the hand's prompt
  and the Mayor's fragment; the skills `leave-note`, `fresh-start` and
  `handover`; the README, the roadmap and the escalate command's help; the
  watchdog and the tests of the prompts; the spec of `liaison-agent`; and
  ADRs 0001, 0017, 0025, 0028 and 0029.
- weforge-commons: `CONTRIBUTING.md`, its checks, and ADRs 0007, 0013,
  0015, 0016, 0018, 0027 and 0028.
- The city: `AGENTS.md`, the Mayor's prompt and `city.toml`.
