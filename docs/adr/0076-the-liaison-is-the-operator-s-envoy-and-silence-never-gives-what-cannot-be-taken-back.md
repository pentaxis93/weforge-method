# 76. The liaison is the operator's envoy, and silence never gives what cannot be taken back

Date: 2026-12-28

## Status

Proposed

Amends [ADR 0021](0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md),
which defines a proposal that waits and one that silence passes,
[ADR 0029](0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md),
which gives the liaison the conversation with the operator, and
[ADR 0064](0064-each-change-s-brainstorm-hand-is-its-design-s-desk-and-the-liaison-keeps-the-approval.md),
which lets a pinch answer every question of the operator's from silence.

WeForge's shared record of the liaison's role is weforge-commons ADR 0028
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`).

## Context

[ADR 0029](0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md)
made the liaison the session the operator talks with, where they shape ideas.
The operator now does that thinking in a project of their own outside the
city, with agents of its own. The city still needs one session that holds what
they decided, and they decided on 2026-12-28 that the liaison is that session,
their envoy. Their decisions of that day are in the envoy's instructions,
which this change brings into the pack as they approved them.

Two dangers follow from a message that is relayed rather than said. A session
that was turned can write a false claim of the operator's word. And a choice
made while they are away can be beyond their power to correct by the time they
see it.

## Decision

**The liaison is the operator's envoy.** It holds their word in the city and
answers for it when they are not there. Three things rest on it: the one record
of what they decided, with each reason; seeing orders that collide before the
Mayor builds them; and judging each finished design against what they meant.
Thinking a matter through with them belongs to their own project, which
reaches the liaison by mail. The operator may still write to the liaison, and a
city whose operator has no such project has that conversation in its place. A
person's own pack says which door is whose and what may pass it, so the pack
names no project. What crosses to the Mayor is still the operator's thinking,
explained with its reason; the liaison gives their own words beside it where it
can, so that a receiver can tell what is theirs from what it adds. The liaison
and the Mayor watch each other, and a job that
needs the operator at a machine gets a hand the liaison starts and closes.

**Silence never passes a proposal on the operator's money, their accounts, a
public commitment, or what cannot be undone.** Such a proposal is sent with
`waits`, whatever deadline the city sets. A decision relayed from the
operator's own project carries as a direct word, except on these four
subjects, which require a direct word or the operator's own hand.

**A pinch never answers a question that touches one of the four.** The design
waits for the operator there, so that what goes on without them stays within
what they can still correct.

The courses declined:

- *The liaison stays the session the operator thinks with,* beside their
  project. Two places would hold the shaping of one idea, and neither the whole
  of it.
- *Every design with an open question of theirs waits, in a pinch too.* The
  work behind one design would stand still for choices they can correct
  afterwards.

## Consequences

The limit on silence is held by instructions: the programs cannot tell what a
proposal touches. The Mayor's instructions, the tool's description and help,
and the passage on the four kinds say when to send one with `waits`. When a
proposal on one of the four reaches the liaison with a deadline, the liaison
holds it and has the Mayor close it at once before sending it again with
`waits`. Closing the original prevents it from passing by silence.
