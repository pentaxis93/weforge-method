# 46. The derivation method has one home, a skill of the pack, and what carries a design to its designer carries it whole

Date: 2026-12-18

## Status

Proposed

## Context

Since 2026-12-16, by the operator's standing decision on how a design is
made, a design whose principles are settled is derived in one session, with
the operator answering only the questions that are theirs, and its spec is
reviewed by a model of another family against the live repositories before
the liaison approves it. The designer works in an app that cannot read the
city's repositories, so the liaison sends it a packet: the brief, the
sources, and the instruction to derive what can be derived and to list every
answer that rests on no decision. In a pinch the same session runs in the
city as a hand.

The method existed only inside those packets. The liaison wrote it afresh
into each one, so each run's designer read a different text, and what one
run taught (a claim asserted without a source, a settled design reopened from
a snapshot, a session called where no question was the operator's) reached
the next run only if the liaison remembered to write it in. A text rewritten
for every use has no version to review and nowhere for a lesson to stay.

On 2026-12-18 the operator decided that no brainstorming skill is built inside
the designer's app, that the method gets one home in a repository, and that the
packet carries it until a mirror lets the designer read repositories itself.
The reason is the operator's: the method lasts, while the packet is a
stopgap transport the mirror will replace, so a skill inside the app would
tie the method to the transport being replaced.

The home had to be a repository that the read-only mirrors of
weforge-commons ADR 0036 carry, so that a designer reading the mirrors later
finds the same text. Four forms were weighed:

- **A document in `docs/`.** Readable by a packet, but `docs/` holds what is
  about this repository, and the city's sessions that prepare, run and review
  a derivation would not meet it when they act.
- **A record in weforge-commons.** Commons records decisions that bind its
  members; the method is a practice the pack carries out, as its other
  skills are, and the decisions it rests on are recorded already.
- **A copy kept by whatever builds the packet.** The packet builder's
  approved design declined this: a second text would drift from the first.
- **A skill of this pack.** The pack's skills are its practices, read at the
  moment someone acts on them, and the city gives every session the pack's
  skills.

## Decision

The derivation method is the skill `weforge-method.derivation`, at
`skills/derivation/SKILL.md`, and that file is its one text. Whatever carries
a design's context to its designer (a packet, a reader of the mirrors, a
hand on the pinch route) carries this file whole, as committed in this
repository, and records the commit it carried, so that a spec can be traced
to the method its designer was given. No other text restates the
method; a text that needs it points here.

The skill holds the whole method, for each of its parts: the readiness test
before a design goes to derivation, the derivation itself, the spec's form,
the review by another family, and the triage and approval. It names no model,
since the operator chooses the designer's model and may change it.

The skill's name and path are public interface under
[ADR 0002](0002-release-with-semantic-versioning.md), since a city's
configuration names the file and its packets carry it.

## Consequences

- A packet builder that cuts design packets reads the method from this file
  and records its commit; a spec's header carries the commit where the
  carrier gives it.
- A lesson from a derivation run becomes a change to this skill, reviewed as
  any change is, and reaches every later run.
- Specs derived by the method share one form, including the `Mid-session
  asks` list that the packet builder reads to count what its packets missed.
- The liaison's packets stop carrying their own rewrite of the method once a
  packet builder carries this file, which this change leaves to that
  builder.
