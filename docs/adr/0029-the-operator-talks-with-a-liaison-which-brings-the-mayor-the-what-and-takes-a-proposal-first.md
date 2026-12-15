# 29. The operator talks with a liaison, which brings the Mayor the what and takes a proposal first

Date: 2026-11-15

## Status

Proposed

Amended 2026-12-14 by [ADR 0044](0044-the-liaison-s-items-are-beads-of-a-store-of-its-own-behind-one-command-and-its-note-is-removed.md): The liaison chooses and takes its own fresh starts at a boundary, and leave-note captures work in motion as items.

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
which a session explains so that a session that was not in the conversation
can understand it and act from the same ground, and their decisions, which are
recorded with their reasons on the beads they concern. The spec is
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

The operator decided on 2026-12-02, for the change `reasons-not-rules`, who
answers a question and what their own part in the city is. They hold no
privileged position among the city's decisions and want engineering truth to
answer: a question is answered by whoever can see the truth of it best, and
what comes to them is what no reading of the system settles. Their reasons: a
liaison that cannot make a standing decision of its own cannot grow;
weforge-commons' ADR 0016, as its ADR 0018 amends it, already lets the pole
that answers a proposal be a human or an agent; and their part is the
environment that lets the city run by itself, not a gate on it, as their
standing decision on deploys has said since 2026-11-16. A review of the city's
records that day found eight places where their part had grown into a gate or
an act of their hand that they never asked for. Each had grown from a decision
whose reason was missing, read afterwards as a rule.

The operator decided on 2026-12-07, for the change `thinking-crosses`, that
what crosses is their thinking: the idea, the reasoning behind it, and what
it is for. Their reason: a passage that points a session at their words
anchors it to wording, so that it carries and guards phrases and stops
thinking. The change `operator-intent` had moved attention to a session's own
words with a quoting rule beside it, which kept it on words. The city does
its best work from the operator's reasons and purpose, which a session can
rethink and improve on. Understanding lets the receiver find a better way to
say a thing, a better path, or a flaw in the thought. The thinking on how work
crosses between sessions is the operator's to approve; the passage's wording
serves it and is improved like any text.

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
  *answers everything as the operator's delegate.* The first makes the
  operator a gate on questions the system itself answers, and adds a wait
  and no knowledge; the second takes from them what no reading of the system
  settles: a trade-off of values, what the project is, their money and their
  name.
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
priority, the route among changes, a real trade-off of values, what the
project is, a public commitment in their name, a cost. Their part in the
city's work is its environment: its purpose, its policy, and the conditions
that let the city run by itself and make a mistake cheap. They are not a gate
on the work, so an approval, a review, a gate or an act of their hand is put
on them only where they asked for it, and then in the cheapest form that
serves its purpose. The Mayor owns how and when: which rig, which model, the
order of the work along the route the operator set, a hold or a lift, and
whatever the plans did not foresee. The liaison owns the
conversation with the operator and carrying their intent faithfully: what
reaches the Mayor is what the operator meant, with no condition added and none
dropped, and each decision is on record with its reason. That ownership is
also its accountability: where a mail of the liaison's misstates what the
operator meant, the liaison answers for it and corrects it. Each prompt states
its session's ownership in that session's own terms.

**The liaison brings the Mayor the what,** by the rule of the what and the
how stated once below. The operator is the liaison's positive pole, and the
liaison is the Mayor's. The liaison's mail explains the operator's intent so
that the Mayor can think from the same ground, and the Mayor acts on it as on
the operator's intent; where a mail names a path or asks for what the city's
state does not allow, it answers by mail and does not comply in silence. The
liaison's own instructions are written the same way:
they declare what it is for and what is not its own, each rule with its
reason and none absolute but where its reason makes it so, and leave it the
manner. A decision and a rule are both read by their reasons: each reaches the
cases its reason reaches, and carried past them it binds as a rule nobody
decided.

**The rule of the what and the how is stated once,** in one passage of the
pack, `The Sovereignty Boundary`, that the liaison's prompt and the Mayor's
both render, since those are the two sessions that write charges for others.
It sets out the operator's thinking, approved by them on 2026-11-19. A change
to that thinking is theirs to approve. Its wording serves the thinking and is
improved like any text. It holds the division and its reason, that the receiver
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
seams. A proposal is how the Mayor asks for an answer it cannot give itself,
and the liaison, which it reaches first, is in the operator's conversation
already. Instead the liaison mails the Mayor what the operator wants, and the
Mayor opens every change at that mail. Of these, one rule is absolute, by its
reason: the liaison sends nothing to `human`, an inbox no session reads,
because what is sent there reaches no one in any case.

**A question of the Mayor's, a proposal among them, is answered by whoever
can see the truth of it best.** Where a decision on record settles a
question of any kind, the liaison answers from it and cites it, so that the
Mayor reads what the answer rests on. Most other questions turn on
engineering truth, which the stores, the records and the Mayor's own account
show the liaison as they would the operator, and the liaison answers such a
question by its own judgment, the surer the costlier a wrong answer is to
undo. It records each answer of its own as its own with its reason and tells
the operator, so that the Mayor and the operator tell its judgment from the
operator's decision and the operator can correct it. What comes to the
operator is what is theirs and no decision of theirs yet settles: a real
trade-off of values, what the project is, their money, a public commitment in
their name, an act only their hand can do, an answer that would change what
they asked for, and a question whose answer needs a fact only they hold. The
three doors of weforge-commons' ADR 0016 still say what a proposal is. That
record has the active pole answer one, its ADR 0018 lets that pole be a human
or an agent, and the liaison is the Mayor's positive pole.

**Record first holds in this form for every session the operator talks
with,** by the one passage the pack writes for them. A decision of the
operator's is on the bead it concerns, with its reason, when it is made, and
the operator is told what was recorded, so that they can correct it. Where
nothing in the store yet concerns a decision, the liaison's mail to the Mayor
is its record. Where the operator gives a decision without its reason, the
session asks for the reason in the same exchange and supplies none of its
own, since a decision recorded without its reason is read afterwards as a
rule. A standing decision is a decision that holds for a kind of question: the
operator's, where they say a decision of theirs holds for the future, or the
liaison's own, for a kind of question that is the liaison's to answer. It is
on the bead of the operator's standing decisions before it is first applied;
the bead is one open task of the city's scope, labelled `standing-decision`,
which the Mayor reads too, and each standing decision on it is one comment
that says whose it is. One is recorded as the operator's only on their say. A
standing decision
replaces no proposal: what goes through the three doors goes through the
Mayor's tool, and the liaison settles it. Where the operator keeps a standing
decision privately, the liaison says on the bead that it answers under one,
names the kind and gives its reason, and quotes nothing.

**A proposal reaches the liaison first.** The Mayor's tool writes the
proposal's bead and, where a liaison is running, mails it to the liaison and
alerts no one. The liaison answers it, or delivers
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

weforge-commons' ADR 0028 says of the liaison that it answers a proposal
under a standing decision of the operator's or carries it to the operator,
and that a real trade-off that is costly to undo stays the operator's. That
account is narrower than this record's, and a change to weforge-commons
brings it into line.

A liaison whose connector to a person's strategy tool failed at its start
lacks it until a fresh start, which the operator can call, and says so to
the operator when the conversation begins.

The cost taken is a second place where judgment is exercised, bounded by
what comes to the operator and visible in the record; one mail's round trip before a brainstorm opens; and
a delay of the bound before the alert for a proposal that a running liaison
failed to take.
