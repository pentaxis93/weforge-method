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

weforge-commons' ADR 0018 has WeForge serve an active pole that brings the
what and agents that hold the how. The operator names the two sides of any
one exchange the positive and the negative pole, and holds that a pole is a
role in an exchange and not a fixed party.

For each decision the other course was weighed and declined:

- *The liaison carries the operator's word one way,* and the Mayor still
  briefs and proposes to the operator directly. The operator keeps two
  conversations, and the Mayor still spends its context on one of them.
- *The Mayor alerts the operator for every proposal,* and the liaison is
  only where the answer is given. The phone rings for what the operator has
  already answered for good.
- *The liaison is the only route to the operator.* Turning the liaison off
  would turn off the alert, and a crashed liaison would hold a proposal.
- *The liaison answers only in the operator's own words,* or *answers
  everything as the operator's delegate.* The first asks the operator the
  most; the second moves a costly trade-off, which weforge-commons' ADR 0016
  keeps for the operator, to an agent.
- *The liaison opens a brainstorm, or serves the strategy tool.* Each needs
  what is the Mayor's: the meters, the making of a change's beads, the start
  of a session, and seams at which to serve.
- *One handoff text for the Mayor and the liaison.* What each session holds,
  and where each thing goes, is the procedure, and the two share one
  sentence of it.
- *A context advisory for the liaison,* as the Mayor has. A person already
  manages a session's context in their own way.
- *The rule of the what and the how kept in one owner's charter.* The rule
  is what keeps a session with no tool to dispatch from dispatching by mail,
  for any owner.

## Decision

The pack declares an agent, `liaison`, and a city declares a standing
session of it by that name, kept running as the Mayor's is and declared
where the Mayor's is: in WeForge's own city its own files, until the
factory's defaults carry both. The operator talks with it. It takes a turn
only when the operator speaks or mail arrives.

**At each crossing one side brings the what and the other holds the how.**
The operator is the liaison's positive pole, and the liaison is the Mayor's.
The liaison's mail to the Mayor says what must be true, what must not break
and what surrounds it; the path is the Mayor's, with its full judgment. The
Mayor acts on that mail as on the operator's word, and where a mail names a
path or asks for what the city's state does not allow, it answers by mail
and does not comply in silence. The liaison's own instructions are written
the same way: they declare what it is for and what it never does, and leave
it the manner.

**The liaison holds no operational power.** It dispatches nothing, files no
work, starts no session, serves no strategy hook and sends nothing to
`human`. The Mayor opens every change, the brainstorm included, at the
liaison's mail.

**The liaison answers the Mayor** from the operator's word, a standing word
included, and on routine policy by its own judgment: what is reversible,
inside an approved spec or the route the operator set, and of a kind the
operator has answered the same way before, as the stores show. It records
each such answer as its own with its reason. It brings to the operator a
proposal through the three doors that no standing word names, a change to
the route, a public commitment or a cost, and whatever it is unsure of.

**Record first holds for the liaison.** The operator's word is on the bead
it concerns, in the operator's words, when it is said. Where nothing in the
store yet concerns a word, the liaison's mail to the Mayor is its record. A
standing word is in the store before the liaison first applies it, on one
standing bead of the city's scope that the Mayor reads too. A standing word
replaces no proposal: what goes through the three doors goes through the
Mayor's tool, and the liaison settles it. Where the operator keeps a
standing word privately, the liaison says on the bead that it answers under
one, names the kind and gives its reason, and quotes nothing.

**A proposal reaches the liaison first.** The Mayor's tool writes the
proposal's bead and, where a liaison is running, mails it to the liaison and
alerts no one. The liaison settles it under a standing word, or delivers it
to the operator through the carrier with a line of its own, by a tool that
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
the test of the what and the how for one session writing another's charge.
The liaison's mail to the Mayor carries the change's brief as the epic will
hold it, and the Mayor opens the change from that mail alone.

**A person's own pack is offered a third template,** `liaison-charter`, the
owner's words to the liaison, rendered first in the liaison's prompt. The
strategy tool's entry, `strategy-tool`, is also rendered in the liaison's
prompt, where it says where the operator shapes, that shaping there is the
liaison's own conversation, and that the liaison serves no strategy hook.
The Mayor serves the strategy hooks, as ADR 0028 decides.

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
operator may still talk with the Mayor, and a word given there is recorded
by the Mayor as before.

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
