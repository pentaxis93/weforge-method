# 48. A packet is cut by hand from one short text

Date: 2026-12-19

## Status

Proposed

## Context

A design question, or a morning formulation, goes to a designer in an app that
cannot read the city's repositories. What the designer reads is a plain-text
packet of their files, so the packet is the designer's eyes: a design drifts
where the packet left out what it had to obey. What is sent cannot be
recalled, and it may land in public text.

This record first put a program in front of that: it scanned the repositories,
gated each file by default-deny, had one confined model select what to read,
and assembled the packet with a manifest and a ledger. The program was built
and never did real work, and packets went on being cut by hand. On 2026-12-27
the operator decided to take it out. Their reason: bundles are made by hand
today, so even a failed trial of the connector that may replace them would not
need the program, and the history keeps it.

These alternatives were declined:

- **Keeping the program, or a smaller one.** Every part of it has to be kept
  working, its configuration and ledger among them, for packets that are few.
- **Waiting for the connector's trial.** The trial's result would not change
  whether the program is needed.

## Decision

A packet is cut by hand, and the skill `weforge-method.packet` is the one text
it is cut from. It says what the reader must have in front of it, and has
whoever cuts the packet see for themselves, before it leaves, that an outsider
may read all of it. It names no repository.

A packet names what it leaves out, both where the reader's size does not take a
file and where a file may not go, so that the designer does not take the packet
for the whole.

## Consequences

Cutting a packet costs the context of whoever cuts it, or of a subagent. No
gate refuses a file: the privacy boundary holds only as well as the check the
skill asks for, and no ledger says what was sent. The bead that the desk notes
a design's packet on is the record of it.
