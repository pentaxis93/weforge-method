---
name: handover
description: Use when writing a feature's handover, the charge one session gives another to begin the feature, whether you are the liaison or the Mayor, before the mail to the Mayor that the feature is ready to open.
---

# Write a handover

A handover is one session writing another's charge. It is where the rule of the
what and the how is most easily broken, because the writer has been thinking
about the feature and wants to pass the thinking on. The rule is stated once,
with both of the sender's tests, under `The Sovereignty Boundary` in your
prompt, the liaison's and the Mayor's alike. A handover is held to both: the cut
to each line, and the silence to the whole. The handover gives the receiving
session what it needs to begin, and what must be true when it is done.

The liaison writes a handover for a feature the operator brings, through their
own project or to it directly. The Mayor writes one for a feature that begins in its own session.

## What a handover holds

- The charge: what the feature is to achieve.
- Where the conversation arrived: the operator's intent; what the operator
  decided, with the reason for each decision; and what is left open for the
  brainstorm.
- What the writer saw that the brainstorm will need.
- The slug, and the proposed home of the feature.
- What to read, whole, before asking anything.
- The outputs, in their order.
- What is not that session's.

## How a handover goes wrong

- A path written as the charge: the design walked in advance, so that the
  receiving session carries out a plan and cannot shape one.
- The conversation's journey told where its decisions belong: the order in which
  the writer got there is what is left out. What was weighed, and why, stays in,
  since the receiving session judges its own choices by it.
- The thin handover: conclusions given without the ground they stand on, so that
  the receiving session can repeat them but cannot think from them.
- A condition the operator never stated, invented by the writer: a preference of
  the writer's, placed as if it bound the feature.
- Content copied in where a pointer to its home belongs: a copy goes stale, and
  the receiving session reads the home anyway. That holds where the session can
  reach the home. Where it cannot, the brief says what the session needs in
  public terms of its own, or the charge goes with the person, as
  `Where it is written` gives both. Nothing of a private home is copied, and no
  pointer names it.
- A question declared settled while it is open, where the honest form is a list
  of what is left for the brainstorm.

## Where it is written

Where the city has a strategy tool and you can reach it, write the handover
there, by the tool's own instructions. Where the city has none, or you cannot
reach it, the handover is the body of the mail to the Mayor, whole.

The mail to the Mayor carries the feature's brief in every case. The brief names
the feature by its slug and says what the feature must achieve, in public terms:
it holds nothing of the operator's own record and nothing of the strategy tool.
When the handover is in the tool, the brief stands on its own beside it. Either
way the Mayor carries what the mail holds into the epic's brief and needs no tool to
open the feature.

The handover reaches the hand that begins the feature as the hand's charge,
through the charge's record on the bead the work belongs to, which the Mayor
writes when it opens the feature.

A design's brainstorm is charged `Works: alone` and `Charge: below`: its
principles are settled, and its hand derives the design by
`weforge-method.design-desk`, whether or not the operator ever enters its
session. The charge's text is:

```text
Design-desk brainstorm for <slug> (home: <repo>). Follow `weforge-method.design-desk`.
The feature's public brief and the operator's decisions are on the feature's epic in the city's scope.
```

`Works: with a person` stays for a hand where the operator shapes principles
not yet settled. Where that handover is in the strategy tool, the record's
third line is `Charge: with the person`; otherwise the brief the mail carries
is the charge, and the third line is `Charge: below`. The operator opens the
hand by its name in Remote Control and speaks, and needs no line from the Mayor
to begin it.

The record's form, as the pack states it once:

<!-- the charge's record, as weforge-method-charge-record states it -->
The charge's record is a comment on the bead the work belongs to. It tells a
hand what it is charged with and whether it works alone. It has this form:

```text
Charge for <alias>
Works: alone | with a person
Charge: at <path> | below | with the person
```

The first line is fixed, so that a reader finds the record among the notes a
bead collects; `<alias>` is the alias of the hand that is charged.

The second line says who drives, in one of two fixed phrases: `Works: alone`
means the hand carries the charge out by itself, and `Works: with a person`
means a person works in the hand with it.

The third line says where the charge is, in one of three phrases.
`Charge: at <path>` names a file on the city's host. `Charge: below` means the
charge's text follows, from the next line to the comment's end.
`Charge: with the person` means the charge is held where public text cannot
point, and the person who works in the hand brings it.

The comment holds nothing private. A store can be published with its whole history.

The newest comment that opens with `Charge for` and the hand's own alias
governs. A hand that finds no such comment, or one it cannot read by this form,
does not guess: it says so in one line and waits.
<!-- end of the charge's record -->
