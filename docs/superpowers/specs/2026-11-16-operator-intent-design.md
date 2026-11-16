# Operator intent: a session carries what the operator means and records what the operator decides

Date: 2026-11-16. Status: written from the brainstorm of 2026-11-15 and
2026-11-16, each section approved by the operator as it was put; its outside
review and the operator's approval of the whole are still to come.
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

**A decision** is a choice of the operator's that binds the city: a priority
or an order, a change to open, an answer to a proposal, an approval, or a
choice among options put to them. It is recorded with its reason on the bead
it concerns.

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
help text, a step's prompt, a README, a current decision record. Past specs,
plans and evidence are history.

"Word" and "standing word" are used in none of these senses after this
change, whether the word is the operator's, the liaison's or the Mayor's.
The capacity card's word for a meter, such as `ahead`, is a literal word on
a card and stays.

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
- A decision the operator did not make is never on record as theirs, and a
  misjudged one is corrected in the conversation where it was made.
- No live text in weforge-method, weforge-commons or the city uses the
  retired phrasing.

## Non-goals

- **The liaison's charter and the Mayor's,** which open their prompts. They
  are the operator's own and live in the operator's private pack. No use of
  the retired phrasing was found in them.
- **A tag on everything carried,** such as said, interpreted or chatter. The
  liaison advised against it and the operator's choice of shape leaves it
  out.
- **The failure of the connector to the operator's own record.** It is a
  separate matter.
- **A change to any program's behaviour.** The channel, the alert tool, its
  delivery records and the watchdog work as they do. The watchdog reads who
  commented on a proposal's bead and never the comment's text.
- **A change to lazy consensus or to the three doors.**
- **Rewriting past specs, plans, evidence or the comments on existing
  beads.**

## Anti-goals

- A rule and its exception side by side: "the operator's word, except what
  is only conversation".
- A decision record whose job is to announce that a term was retired, or
  that other records were rewritten.
- A test that searches the texts for the retired phrasing, which would keep
  the phrasing in the tests.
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
  Proposed, which ADR 0029 and ADR 0025 both are.
- **weforge-commons' ADR 0028 is Accepted.** That series keeps a superseded
  record as written and marks it. ADR 0028 is current, not superseded.
- **Gas City's templates.** A fragment a pack defines is rendered wherever a
  prompt names it, as the city's Mayor prompt renders the Mayor's fragment.
  Whether a pack's own agent prompts, and a fragment inside another
  fragment, render one the same way is for the plan to confirm at the
  city's pin.
- **No bead labelled `standing-word` exists** in the city's scope, so no
  standing word was ever recorded and nothing is carried over. No program
  reads that label or the bead's title; the liaison's prompt and the tests
  name them.
- **A pin's move that changes a step's prompt is an act** under the Mayor's
  standing proofs, and opens a route audit. This change alters three steps'
  prompts.
- **The liaison's fresh start is the operator's command.** The Mayor takes
  its own handoff at a seam.
- **`personal-pack` and `factory-definition` are approved and not fully
  built.** `personal-pack`'s plan has unbuilt tasks that would write the
  retired phrasing into the city's files.
- **`liaison-agent` is still open.** Its remaining work is the city's drill
  and the strategy session's retirement, which edit none of the texts named
  here.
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
most, and new specs would go on showing the retired phrasing to every
session that reads them. *Every session the operator talks with, a hand a
person works in included:* chosen.

**When a decision becomes standing.** *The liaison judges that it stands,
and says so:* one answer, over-generalised, goes on quietly answering
proposals. *Only on the operator's say:* chosen. A standing decision hands
the liaison the operator's authority for a class of questions, and
delegating authority is the owner's act.

**Which documents are re-poured.** *Live text re-poured, and the decision
records amended by a new record that each points to:* the records sessions
cite would keep the retired phrasing in their bodies. *Everything rewritten,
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
| The operator | What the city is to achieve and why, and the decisions that are theirs: a proposal through the three doors, the route, a public commitment, a cost |
| The Mayor | How and when: which rig, which model, the order, a hold or a lift, and whatever the plans did not foresee |
| The liaison | The conversation with the operator, and carrying their intent faithfully: what reaches the Mayor is what the operator meant, with no condition added and none dropped, and each decision is on record with its reason |
| A hand | The work its charge names. Whoever gives the charge owns what it asks and why. In a brainstorm that is the operator, and the hand owns the design that meets their intent |

The liaison's ownership is also its accountability. Where a mail of the
liaison's misstates what the operator meant, the liaison answers for it and
corrects it.

### The shared rule

The pack holds one passage that every session the operator talks with
renders: the liaison, the Mayor and the hand. Its text, which the builder
may tighten and may not extend in meaning:

> The operator owns what the city is to achieve and why. Most of what they
> say to you is conversation: thinking aloud, play, a reaction, an idea
> still taking shape. They talk freely because you take from it only what
> they mean. Two things cross from that conversation to the city.
>
> **Their intent** is what they want achieved: the goal, the constraints
> and the reason. Carry it in your own words, so that a session that was
> not in the conversation can act on it.
>
> **Their decisions** are the choices that bind the city: a priority or an
> order, a change to open, an answer to a proposal, an approval, a choice
> among options put to them. When you judge that the operator has decided,
> write the decision on the bead it concerns: what was decided, the reason,
> that it is the operator's, and the date. Then tell the operator in one
> line what you recorded, so that they can correct you. A correction is a
> later comment, and the first one stays. Where they gave no reason, say so
> and supply none. Where you are unsure whether they decided, ask.
>
> Quote the operator only where the words are themselves the constraint: a
> name, a figure, a text to be used as written, or a phrase they say must
> stand as said.

The passage has one source, so that the three prompts cannot drift apart.
It is the pack's own, rendered by the pack's texts, and is not offered to a
city as interface. Where Gas City cannot render one fragment in all three
places, the text is repeated and a test holds the copies equal.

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
  a kind says what holds. A standing decision the
  operator keeps privately is applied from their own record: on a bead the
  liaison says that it answers under one the operator keeps privately,
  names the kind, gives its reason in public terms and quotes nothing.
- **A proposal through the three doors** is answered only with the
  operator's decision on it, or under a standing decision that names its
  kind. The liaison's comment on the proposal's bead says whose answer it
  is, what was chosen and why.
- **What it answers itself** is what the operator's decisions settle, a
  standing decision included, which it cites; and routine policy, which is
  reversible, inside an approved spec or the route the operator set, and of
  a kind the operator has decided the same way before, as the stores show.
- **Its two standing duties:** a decision is on its bead when it is made,
  and a standing decision is on the standing bead before it is first
  applied.

The agent's description in `agent.toml` says that the liaison carries the
operator's intent to the Mayor.

### The Mayor's fragment

Four passages change, and the rest of the fragment stands.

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
- **The shared rule** is rendered in it, for the operator who talks with
  the Mayor directly.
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

The hand's prompt gains two things. It states the hand's ownership: whoever
gives its charge owns what the charge asks and why, and the hand owns how
the work is done and its record. And it renders the shared rule for a hand
a person works in, with the place a decision goes: in a brainstorm, on the
brainstorm's phase bead as it is made. A spec the hand writes states the
operator's decisions and their reasons, and quotes by the quoting rule.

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
| `commands/escalate/help.md` and the channel program's help | `--deadline-minutes` is used only by the operator's decision |
| `assets/workflows/publish/preflight.md`, `propose.md`, `merge.md` | Delivery runs without waiting for the operator |
| `methodologies/superpowers/README.md`, the staged contributions | What is not staged is so by the operator's decision |
| The tests that assert these texts, and their fixtures | They hold the new text |

The channel program's help is the only text in a program that changes.

### The records in weforge-method

ADR 0029 is revised in place, as ADR 0001 provides for a Proposed record.
Its decision then says that the Mayor acts on the liaison's mail as on the
operator's intent; that the liaison answers the Mayor from the operator's
decisions, a standing decision included; and that Record first holds for
the liaison in this form: a decision of the operator's is on the bead it
concerns, with its reason, when it is made, and a standing decision is on
the standing bead, on the operator's say, before it is first applied. Its
context states the declined courses in the same terms. ADR 0025's one
sentence on the operator's words is revised the same way: the operator's
decisions go on the bead they concern, each with its reason, before the
Mayor acts. Neither record gains a note of the revision.

### weforge-commons

ADR 0028 is re-poured in place and retitled: the operator's conversation
with the factory is the liaison's, and the Mayor's proposals reach the
operator through it. Its file is renamed to match. Its decision then says
that the liaison carries the operator's intent to the Mayor; that the Mayor
acts on the liaison's mail as on the operator's intent; that a decision of
the operator's is on the bead it concerns, with its reason, before that
mail is sent; that the liaison answers a proposal under a standing decision
of the operator's that names its kind, or carries it to the operator, and
writes the operator's decision on the proposal's bead; and that the same
holds for whichever session the operator talks with.

The record is Accepted and the substance of one of its sentences changes,
so its Status gains one line: that it was amended, on the date of its
patch, by the change `operator-intent`. The README's row and
`CONTRIBUTING.md`'s link follow the new title and file name. A build record
of `liaison-agent` cites the old path and is history.

### The city

`AGENTS.md` has two sentences to re-pour: the Mayor's charter is the
operator's own instructions to the Mayor, and the liaison carries the
operator's intent to the Mayor. The Mayor's prompt has the first of those
sentences again, and `city.toml` has one comment that dates a decision of
the operator's.

The pin then moves to the pack's new commit. The Mayor takes a handoff at
its next seam and the operator calls the liaison's fresh start, so that
both run the new text.

### Beside other changes

- **`liaison-agent`.** Its completion has a proposal settled under a
  standing word. Once the pin has moved, that drill is run and read as a
  proposal settled under a standing decision. None of its history is
  rewritten; its two decision records are the ones this change re-pours.
- **`personal-pack` and `factory-definition`.** The Mayor notes on each
  epic that tasks not yet built write their texts in the terms of this
  spec.
- **An open change whose title uses the retired phrasing** is the Mayor's
  to retitle.

### The checks

In `nix flake check`:

- Each of the three prompts holds its own statement of ownership and the
  shared rule, and the shared rule has one source.
- The liaison's prompt names the label `standing-decision`.
- The fragment's tests hold its four changed passages, and the skills'
  tests hold theirs.
- The two help texts for `escalate` agree, as they do now.

No test searches for the retired phrasing. The Mayor's notes on the
in-flight changes and each patch's review are what keep it from returning.

No check shows that a session carries the operator's intent well. That is
the proof on Babbie.

## Parts, in order

1. *weforge-method.* The shared rule and the three prompts; the two liaison
   skills and `handover`; the other live text and its tests; and ADRs 0029
   and 0025 revised in place.
2. *weforge-commons.* ADR 0028 re-poured and retitled, the README's row and
   `CONTRIBUTING.md`'s link.
3. *weforge, the city.* Its four lines; the pin; then the Mayor's handoff
   and the liaison's fresh start.

Part 2 waits on nothing and runs beside part 1. Part 3 follows part 1's
merge and the delivery of the pack's programs.

## Completion

The change is complete when, on Babbie's city:

- **The new text runs.** The Mayor and the liaison have each started on the
  new pin.
- **A loose conversation.** The operator talks with the liaison, with play
  in it and one real decision. The liaison's mail to the Mayor carries the
  operator's intent in the liaison's words and quotes none of the play. The
  decision is on the bead it concerns with its reason, and the operator was
  told in one line what was recorded.
- **A second reader.** A session other than the liaison reads that mail and
  that record against the shared rule and the quoting rule, and finds them
  kept.
- **The texts.** The checks pass, and one reading of weforge-method,
  weforge-commons and the city finds no live text that uses the retired
  phrasing.

The drill of a standing decision is `liaison-agent`'s, and is not repeated
here.

## Left to the Mayor

- The order of this change beside the others in flight, and how part 1 is
  built.
- The delivery of the pack's programs to Babbie, by the procedure of the
  day.
- The route audit that the pin's move opens, since three steps' prompts
  change.
- The notes on `personal-pack`'s and `factory-definition`'s epics, and the
  title of its own open change.
- The hand for the city's files.

## Left to the builder

- The wording of every text, from the declarations above and by the pack's
  documentation skill. The shared rule's text may be tightened and may not
  be extended in meaning.
- How the shared rule's one source is rendered in the three prompts, and
  the fallback where Gas City cannot.
- The title of the bead of the operator's standing decisions.
- The form of the tests.

## Inputs

- The handover, written by the liaison and mailed to the Mayor on
  2026-11-15, from which the Mayor opened this change; and the mail of the
  liaison's second drill of the same day.
- The brainstorm's exchange with the operator of 2026-11-15 and 2026-11-16,
  whose five decisions this spec states and the brainstorm's phase bead
  holds with their reasons.
- A model provider's published guidance on prompting:
  `https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices`.
- This repository: the liaison's prompt and description, the hand's prompt
  and the Mayor's fragment; the skills `leave-note`, `fresh-start` and
  `handover`; the README, the roadmap and the escalate command's help; the
  spec of `liaison-agent`; and ADRs 0001, 0025 and 0029.
- weforge-commons: `CONTRIBUTING.md`, and ADRs 0015, 0016, 0018 and 0028.
- The city: `AGENTS.md`, the Mayor's prompt and `city.toml`.
