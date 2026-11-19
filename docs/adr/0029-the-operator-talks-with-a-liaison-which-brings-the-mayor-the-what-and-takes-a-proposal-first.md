# 29. The operator talks with a liaison, which brings the Mayor the what and takes a proposal first

Date: 2026-11-15

## Status

Proposed

Amends [ADR 0021](0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md):
a proposal reaches the liaison before the carrier where a liaison is
running. Amends
[ADR 0028](0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md):
the factory offers a person's own pack a third template, and renders the
strategy tool's entry in a second prompt.

## Context

The Mayor runs a city and was also the one session its operator talked
with. The two jobs run on different clocks. The city's work arrives in
minutes; the operator's thinking runs over hours and days. Conversation
filled the Mayor's context while builds waited on it, and the thread of a
conversation did not survive the Mayor's handoff to a fresh Mayor, which
[ADR 0025](0025-the-mayor-reads-three-layers-and-a-part-s-beads-and-build-inputs-are-derived-from-the-approved-plan.md)
has it make at a seam. A session made for the operator to shape ideas in was
opened through the Mayor each time, from a terminal, and the context that
surrounds a change was carried into its brainstorm by the operator's hand.

The operator decided on 2026-11-14 and 2026-11-15, in the brainstorm of the
change `liaison-agent`, that every city has a standing session beside the
Mayor for the operator to talk with. The spec is
`docs/superpowers/specs/2026-11-15-liaison-agent-design.md`. It is recorded
here because it adds to the pack's public interface, changes how the Mayor's
channel delivers, and sets a rule for how one session directs another.

The operator decided on 2026-11-16, in the brainstorm of the change
`operator-intent`, what crosses from that conversation to the city. Most of
what the operator says is conversation, which they can say freely only if a
session takes from it just what they mean. Two things cross: their intent,
which a session carries in its own words so that a session that was not in the
conversation can act on it, and their decisions, which are recorded with their
reasons on the beads they concern. The spec is
`docs/superpowers/specs/2026-11-16-operator-intent-design.md`. It is recorded
here, beside the decision it refines, because the liaison is the session where
it matters most.

The operator decided on 2026-11-17, for the change `sovereignty-boundary`, that
the rule of the what and the how is stated once, in one short passage that the
liaison's prompt and the Mayor's both render, and that it holds at every
crossing between sessions, a mail and a bead as much as a handover. Their
reason: a solid discipline at that boundary multiplies the force of a system
with many handoffs, since an error at one crossing stays there instead of
compounding down the chain. The rule had been written in six places, each in
its own words, and its one test ran only on a handover, so a how could cross in
an ordinary mail unchecked.

weforge-commons' ADR 0018 has WeForge serve an active pole that brings the
what and agents that hold the how. The operator names the two sides of any
one exchange the positive and the negative pole, and holds that a pole is a
role in an exchange and not a fixed party.

For each decision the other course was weighed and declined:

- *The liaison carries the operator's intent one way,* and the Mayor still
  briefs and proposes to the operator directly. The operator keeps two
  conversations, and the Mayor still spends its context on one of them.
- *The Mayor alerts the operator for every proposal,* and the liaison is
  only where the answer is given. The phone rings for what the operator has
  already answered for good.
- *The liaison is the only route to the operator.* Turning the liaison off
  would turn off the alert, and a crashed liaison would hold a proposal.
- *The liaison answers only with decisions the operator has given,* or
  *answers everything as the operator's delegate.* The first asks the
  operator the most; the second moves a costly trade-off, which
  weforge-commons' ADR 0016 keeps for the operator, to an agent.
- *The liaison opens a brainstorm, or serves the strategy tool.* Each needs
  what is the Mayor's: the meters, the making of a change's beads, the start
  of a session and seams at which to serve.
- *One handoff text for the Mayor and the liaison.* What each session holds,
  and where each thing goes, is the procedure, and the two share one
  sentence of it.
- *A context advisory for the liaison,* as the Mayor has. A person already
  manages a session's context in their own way.
- *The rule of the what and the how kept in one owner's charter.* The rule
  is what keeps a session with no tool to dispatch from dispatching by mail,
  for any owner.
- *The test of the what and the how kept in the handover skill alone.* It
  runs only when a handover is written, and every other crossing goes
  unchecked.
- *The rule carried with the apparatus of the operator's older governance
  system,* its catalogue of failure modes and its corpus of principles. The
  rule's essence is light, and the apparatus made that system cumbersome.

## Decision

The pack declares an agent, `liaison`, and a city declares a standing
session of it by that name, kept running as the Mayor's is and declared
where the Mayor's is: in WeForge's own city its own files, until the
factory's defaults carry both. The operator talks with it. It takes a turn
only when the operator speaks or mail arrives.

**The operator, the Mayor and the liaison each own one thing.** The operator
owns what the city is to achieve and why, and the decisions that are theirs: a
priority, the route among changes, a proposal through the three doors, a
public commitment, a cost. The Mayor owns how and when: which rig, which
model, the order of the work along the route the operator set, a hold or a
lift, and whatever the plans did not foresee. The liaison owns the
conversation with the operator and carrying their intent faithfully: what
reaches the Mayor is what the operator meant, with no condition added and none
dropped, and each decision is on record with its reason. That ownership is
also its accountability: where a mail of the liaison's misstates what the
operator meant, the liaison answers for it and corrects it. Each prompt states
its session's ownership in that session's own terms.

**At each crossing one side brings the what and the other holds the how.**
The operator is the liaison's positive pole, and the liaison is the Mayor's.
The liaison's mail to the Mayor states the operator's intent in the liaison's
own words: what must be true, what must not break, what surrounds it and the
reason; the path is the Mayor's, with its full judgment. The Mayor acts on
that mail as on the operator's intent, and where a mail names a path or asks
for what the city's state does not allow, it answers by mail and does not
comply in silence. The liaison's own instructions are written the same way:
they declare what it is for and what is not its own, each rule with its
reason and none absolute but where its reason makes it so, and leave it the
manner.

**The rule of the what and the how is stated once,** in one passage of the
pack, `The Sovereignty Boundary`, that the liaison's prompt and the Mayor's
both render, since those are the two sessions that write charges for others.
Its words are the operator's, approved by them on 2026-11-19, and change only
with their approval. It holds the division and its reason, that the receiver
plans the path when it does the work, with the live system in front of it,
and that the what includes the facts the sender sees and the receiver cannot;
that it recurs at every crossing and every scale, the operator's with an
agent as much as one session's with another; how each side works across it,
the sender testing each line by cutting it, the receiver planning from the
live system, and either bringing a collision with the what back to its owner;
and that it breaks by intrusion or by abdication, on either side. Each prompt
keeps only what is particular to its session and puts the sender's test to
every line it sends.

**Operational power is the Mayor's.** The liaison dispatches nothing, files no
work, starts no session, serves no strategy hook and has no `escalate` tool.
Each of these is the Mayor's for a reason. Dispatch, the start of a session
and the opening of a change, the brainstorm included, need what the Mayor
alone holds: the meters, the making of a change's beads, the start of a
session and its own seams. The Mayor files work so that one session knows
what was added to the plan. The strategy hooks are served at the Mayor's
seams. A proposal is how the Mayor reaches the operator, and the liaison is in
the operator's conversation already. Instead the liaison mails the Mayor what
the operator wants, and the Mayor opens every change at that mail. One rule
stays absolute, by its reason: the liaison sends nothing to `human`, an inbox
no session reads, because what is sent there reaches no one in any case.

**The liaison answers the Mayor** from the operator's decisions, a standing
decision included, and cites the decision, so that the Mayor reads what the
answer rests on. On routine policy it answers by its own judgment: what is
reversible, inside an approved spec or the route the operator set, and of a
kind the operator has decided the same way before, as the stores show. It
records each such answer as its own with its reason, so that the Mayor and
the operator tell its judgment from the operator's decision. Routine policy
answers no proposal. The three doors are the decisions that weforge-commons'
ADR 0016 keeps for the operator, so a proposal through them is answered only
with the operator's decision on it, or under a standing decision that names
its kind. The liaison brings to the operator a proposal through the three
doors that no standing decision names, a change to the route, a public
commitment or a cost, and whatever it is unsure of.

**Record first holds in this form for every session the operator talks
with,** by the one passage the pack writes for them. A decision of the
operator's is on the bead it concerns, with its reason, when it is made, and
the operator is told what was recorded, so that they can correct it. Where
nothing in the store yet concerns a decision, the liaison's mail to the Mayor
is its record. A standing decision is a decision the operator says holds for a
kind of question. It is on the bead of the operator's standing decisions, on
the operator's say, before the liaison first applies it; the bead is one open
task of the city's scope, labelled `standing-decision`, which the Mayor reads
too, and each standing decision on it is one comment. A standing decision
replaces no proposal: what goes through the three doors goes through the
Mayor's tool, and the liaison settles it. Where the operator keeps a standing
decision privately, the liaison says on the bead that it answers under one,
names the kind and gives its reason, and quotes nothing.

**A proposal reaches the liaison first.** The Mayor's tool writes the
proposal's bead and, where a liaison is running, mails it to the liaison and
alerts no one. The liaison settles it under a standing decision, or delivers
it to the operator through the carrier with a line of its own, by a tool that
is the liaison's alone, or puts it to an operator who is in the conversation
and records on the bead that it did. A proposal's delivery is a record on
its bead, read before any delivery, so that none is made twice. The watchdog
delivers any proposal that is neither answered nor delivered after a bound,
which is a setting of the city. Where no liaison is running the tool
delivers at once. The channel reads whether a liaison is running from Gas
City; no setting says it, a reading that fails is no liaison, and nothing
mails a liaison it has not read as running, since a notified mail to a
suspended session asks for its start. The rest of a proposal's lifecycle, and the
watchdog's alarm for a city that cannot act, are as ADR 0021 and
weforge-commons' ADR 0016 have them.

**A notified mail to a standing session opens a turn,** whether it arrived
while the session was idle or during one of its turns, within ten minutes of
the session falling idle: the wake's sweep nudges an idle standing session
once for the mail from others it has left unread past a short grace. Every crossing by
mail rests on it.

**A standing session's handoff answers to one sentence:** before its
conversation is given up, what is not yet a record becomes one, and its note
holds only what is in motion and where its record is. The Mayor takes its
handoff at a seam of its own choosing, as one act that ends in a restart, by
ADR 0025. The liaison's is the operator's to call and is in two parts, each
a skill of the pack and neither required: one writes the note and leaves the
conversation open, and the other starts the session afresh. The liaison has
no context advisory.

**A handover is written by a skill of the pack,** which the liaison uses,
and the Mayor for a change that begins in its own session. The skill holds
what is particular to one session writing another's charge, the ways a
handover goes wrong, and points at the rule of the what and the how, which
its users' prompts render.
The liaison's mail to the Mayor carries the change's brief as the epic will
hold it, and the Mayor opens the change from that mail alone.

**A person's own pack is offered a third template,** `liaison-charter`,
rendered first in the liaison's prompt. A charter is the owner's own
instructions to the session it opens: `liaison-charter` to the liaison, as
`mayor-charter` is to the Mayor. The strategy tool's entry, `strategy-tool`,
is also rendered in the liaison's prompt, where it says where the operator
shapes, that shaping there is the liaison's own conversation, and that the
liaison serves no strategy hook. The Mayor serves the strategy hooks, as ADR
0028 decides.

The agent's and the session's name, the template's name and the two places
the entry is rendered, the three skills' names and the bound's setting are
public interface under
[ADR 0002](0002-release-with-semantic-versioning.md) and ADR 0028's rules.

## Consequences

An owner turns the liaison off with one line of their own configuration that
suspends the agent, which no upgrade rewrites. A city with the liaison off,
crashed or stuck alerts its operator as a city without one does: at once
where none is running, and after the bound where one is running and has
done nothing.

The Mayor's fragment gains a section on the liaison, four of its sentences
change and one is added: when the Mayor makes a change's epic, how a
proposal reaches the operator, whom the Mayor tells that a brainstorm has no
room, where the liaison stands in capacity's order, and the skill by which
the Mayor writes a handover. Its handoff, its
briefing and the strategy tool's section are as they were.

The channel's tool gains a second delivery and the liaison's tool; the
watchdog gains one condition; and the wake gains the turn for a mail that
arrived during one.

As built, the button is the channel's tool `alert`, offered to the liaison
alone: the Mayor's tool list does not carry it, and a call from any other
session is refused. A proposal's delivery is recorded on its bead as
`pinged_at` with `delivered_by`, the liaison's button recording itself as
`liaison` when it sends, and as `conversation` when the liaison put the
proposal to the operator in the conversation and nothing was sent; a bead with
`pinged_at` and no `delivered_by` was delivered before the field existed, by
the channel or the watchdog. The bound is
`WEFORGE_WATCHDOG_LIAISON_BOUND`, a setting of the city. The liaison works in
its own directory, `.gc/agents/liaison`, where its channel reaches it. The
wake's sweep opens an owed turn: a standing session idle past a short grace
with mail from others unread is nudged once for it.

A session the operator opened only to shape ideas is no longer needed. The
operator may still talk with the Mayor, and a decision the operator gives the
Mayor is recorded by the Mayor under Record first.

The liaison lags the city by nothing it has to be told: it reads the stores,
and the Mayor mails it no progress.

A liaison whose connector to a person's strategy tool failed at its start
lacks it until a fresh start, which the operator can call, and says so to
the operator when the conversation begins.

The cost taken is a second place where judgment is exercised on the
operator's behalf, bounded by what the liaison always brings to them and
visible in the record; one mail's round trip before a brainstorm opens; and
a delay of the bound before the alert for a proposal that a running liaison
failed to take.
